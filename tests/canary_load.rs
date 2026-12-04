//! Canary service under adversarial load (issue #26): slow-drip connections, connection floods
//! from many sources, and event floods on one known token. Sources are distinct loopback
//! addresses (127.0.0.x), bound with `transport::connect_from`.

use pathguard::canary_service::{CanaryService, ServiceConfig};
use pathguard::clock::{Clock, ManualClock};
use pathguard::crypto::mac;
use pathguard::transport::connect_from;
use pathguard::util;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const KEY: [u8; 32] = [42; 32];

struct Running {
    addr: SocketAddr,
    svc: Arc<CanaryService>,
    stop: Arc<AtomicBool>,
}
impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn start() -> Running {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let svc = Arc::new(CanaryService::new(ServiceConfig::new(KEY), Arc::new(ManualClock::new(1_700_000_000))));
    let stop = Arc::new(AtomicBool::new(false));
    let (s, st) = (svc.clone(), stop.clone());
    std::thread::spawn(move || {
        let _ = s.serve(listener, st);
    });
    Running { addr, svc, stop }
}

fn src(n: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(127, 0, 0, n))
}

/// A connection that has sent half a request and keeps it open.
fn slow(r: &Running, from: u8) -> TcpStream {
    let mut s = connect_from(Some(src(from)), r.addr, Duration::from_secs(2)).unwrap();
    s.write_all(b"GET /healthz HTTP/1.1\r\nHo").unwrap();
    s
}

/// Status of a full health-check request from `from`.
fn health(r: &Running, from: u8) -> u16 {
    let mut s = connect_from(Some(src(from)), r.addr, Duration::from_secs(2)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    s.write_all(b"GET /healthz HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").unwrap();
    let mut buf = Vec::new();
    let _ = s.read_to_end(&mut buf);
    String::from_utf8_lossy(&buf).split(' ').nth(1).and_then(|c| c.parse().ok()).unwrap_or(0)
}

fn wait_until(mut f: impl FnMut() -> bool, secs: u64) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn one_source_cannot_hold_more_than_eight_connections() {
    let r = start();
    let _held: Vec<TcpStream> = (0..8).map(|_| slow(&r, 2)).collect();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(health(&r, 2), 503, "a ninth connection from the same source is refused");
    assert_eq!(health(&r, 3), 200, "another source is served");
    assert!(r.svc.stats().connections_refused >= 1);
}

#[test]
fn slow_drip_connections_are_cut_at_the_request_deadline() {
    let r = start();
    let started = Instant::now();
    let mut s = slow(&r, 4);
    // Drip one byte every 500 ms: each read succeeds within its own timeout, so only the
    // whole-request deadline (5 s) can end this.
    let closed_at = loop {
        std::thread::sleep(Duration::from_millis(500));
        if s.write_all(b"x").is_err() || started.elapsed() > Duration::from_secs(15) {
            break started.elapsed();
        }
        let mut probe = [0u8; 64];
        s.set_read_timeout(Some(Duration::from_millis(10))).unwrap();
        match s.read(&mut probe) {
            Ok(0) => break started.elapsed(),
            Ok(_) => break started.elapsed(), // an error response also ends the connection
            Err(_) => {}
        }
    };
    assert!(closed_at < Duration::from_secs(8), "connection held for {closed_at:?}");
}

#[test]
fn distributed_slow_connections_fill_the_service_only_until_the_deadline() {
    // 8 sources x 8 connections = every slot. This is the documented residual: new clients get 503
    // until the held connections reach their deadline, then the service recovers by itself.
    let r = start();
    let held: Vec<TcpStream> = (10..18).flat_map(|n| (0..8).map(move |_| n)).map(|n| slow(&r, n)).collect();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(health(&r, 30), 503);
    assert!(wait_until(|| health(&r, 30) == 200, 10), "service did not recover after the deadline");
    drop(held);
}

#[test]
fn event_flood_on_one_token_cannot_evict_other_events() {
    let clock = ManualClock::new(1_700_000_000);
    let cfg = ServiceConfig { max_events: 100, ..ServiceConfig::new(KEY) };
    let svc = CanaryService::new(cfg, Arc::new(clock.clone()));
    let tok = |n: u8| format!("pg-canary-{}", util::hex(&[n; 12]));
    let (victim, known) = (tok(1), tok(2));
    let nonce = util::hex(&util::random::<16>());
    let now = clock.unix_secs();
    let toks = [victim.clone(), known.clone()];
    let tag = mac(&KEY, &[b"canary-register", nonce.as_bytes(), &now.to_be_bytes(), toks.join("\n").as_bytes()]);
    let body = format!("nonce {nonce}\nnow {now}\ntoken {victim}\ntoken {known}\ntag {}\n", util::hex(&tag));
    let req = |m: &str, t: &str, b: &str| {
        format!("{m} {t} HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{b}", b.len()).into_bytes()
    };
    svc.handle_request(&req("POST", "/register", &body), None);
    // The victim's token is touched once; then someone holding the other token floods it.
    svc.handle_request(&req("GET", &format!("/c/{victim}"), ""), None);
    for _ in 0..10_000 {
        svc.handle_request(&req("GET", &format!("/c/{known}"), ""), None);
    }
    let st = svc.stats();
    assert_eq!(st.hits_recorded, 1 + 8, "8 events per token are stored");
    assert_eq!(st.hits_collapsed, 10_000 - 8);
    // The victim's event is still there for its sender to find.
    let q = util::hex(&util::random::<16>());
    let resp = svc.handle_request(&req("GET", &format!("/events?nonce={q}&tokens={victim}"), ""), None);
    let text = String::from_utf8_lossy(&resp);
    assert!(text.contains(&format!("event {victim}")), "{text}");
}
