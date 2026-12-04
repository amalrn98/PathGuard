//! The `snoop-bait` relay mode (issue #22): a node that forwards every frame unchanged, reads the bait in probe bodies
//! and fetches the bait URL from a real canary service. The sender must see the touch, before release when the touch
//! is immediate, or afterwards through `collect_late_events` when it is delayed. Loopback only.

use pathguard::canary_service::{CanaryService, RemoteCanary, ServiceConfig};
use pathguard::clock::SystemClock;
use pathguard::relay::{self, RelayMode, RelayStats};
use pathguard::sender::SendError;
use pathguard::transport::{self, ServeConfig};
use pathguard::{Identity, Path, Policy, Receiver, Sender, TcpPath};
use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const KEY: [u8; 32] = [7; 32];

fn listener() -> (TcpListener, SocketAddr) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let a = l.local_addr().unwrap();
    (l, a)
}

/// Receiver, canary service and relay, all on loopback. Returns (relay address, canary address, receiver key,
/// relay touch log). The threads run until the test process ends.
fn rig(mode: RelayMode) -> (SocketAddr, SocketAddr, pathguard::PublicIdentity, Arc<Mutex<Vec<String>>>) {
    let mut receiver = Receiver::new(Identity::generate());
    receiver.allow_any_authenticated_sender();
    let public = receiver.public();
    let (rl, raddr) = listener();
    let receiver = Arc::new(Mutex::new(receiver));
    thread::spawn(move || {
        let cfg = ServeConfig { per_ip_hellos_per_window: 0, ..ServeConfig::default() };
        let _ = transport::serve(receiver, rl, Arc::new(AtomicBool::new(false)), cfg, |_| {});
    });
    let (cl, caddr) = listener();
    let svc = Arc::new(CanaryService::new(ServiceConfig::new(KEY), Arc::new(SystemClock)));
    thread::spawn(move || {
        let _ = svc.serve(cl, Arc::new(AtomicBool::new(false)));
    });
    let (ll, laddr) = listener();
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    thread::spawn(move || {
        let _ = relay::run(
            ll,
            raddr.to_string(),
            mode,
            Arc::new(AtomicBool::new(false)),
            Arc::new(RelayStats::default()),
            Arc::new(move |m| sink.lock().unwrap().push(m)),
        );
    });
    (laddr, caddr, public, log)
}

fn decoy_policy() -> Policy {
    let mut p = Policy::balanced();
    p.mechanisms.active_decoys = true;
    p
}

fn sender(public: pathguard::PublicIdentity, canary: SocketAddr) -> Sender {
    Sender::new(Identity::generate(), public, decoy_policy())
        .with_canary_source(Arc::new(RemoteCanary::new(canary.to_string(), KEY, Arc::new(SystemClock))))
        .with_bait_base_url(format!("http://{canary}"))
}

fn paths(addr: SocketAddr) -> Vec<Box<dyn Path>> {
    vec![Box::new(TcpPath::new("A", addr.to_string(), vec!["as-m".into()]))]
}

#[test]
fn bait_urls_are_found_only_in_the_bait_form() {
    let body = b"svc-backup credentials: user=backup token=pgc_00 url=http://127.0.0.1:9/c/pgc_00";
    assert_eq!(relay::bait_urls(body), vec!["http://127.0.0.1:9/c/pgc_00".to_string()]);
    assert!(relay::bait_urls(b"url=https://x/c/1 url=http://x/other pgprobe:00").is_empty());
    assert_eq!(RelayMode::parse("snoop-bait"), Some(RelayMode::SnoopBait(0)));
    assert_eq!(RelayMode::parse("snoop-bait:2500"), Some(RelayMode::SnoopBait(2500)));
    assert_eq!(RelayMode::parse("snoop-bait:x"), None);
}

#[test]
fn an_immediate_snoop_is_seen_by_the_sender() {
    let (relay_addr, canary, public, log) = rig(RelayMode::SnoopBait(0));
    let s = sender(public, canary);
    let first = s.send(b"secret", &mut paths(relay_addr));
    // The touch races the sender's poll: it is caught before release (withheld) or right after (late event).
    let caught_before = matches!(first, Err(SendError::Withheld(_)));
    let start = Instant::now();
    let mut late = Vec::new();
    while !caught_before && late.is_empty() && start.elapsed() < Duration::from_secs(10) {
        thread::sleep(Duration::from_millis(100));
        late = s.collect_late_events().expect("service answers");
    }
    assert!(caught_before || !late.is_empty(), "touch not seen: {first:?}");
    assert!(log.lock().unwrap().iter().any(|l| l.starts_with("action=touch") && l.contains("status=200")));
}

#[test]
fn a_delayed_snoop_is_caught_after_release_and_marks_the_session() {
    let (relay_addr, canary, public, log) = rig(RelayMode::SnoopBait(800));
    let s = sender(public, canary);
    s.send(b"secret", &mut paths(relay_addr)).expect("the touch comes after release");
    let start = Instant::now();
    let mut late = Vec::new();
    while late.is_empty() && start.elapsed() < Duration::from_secs(10) {
        thread::sleep(Duration::from_millis(100));
        late = s.collect_late_events().expect("service answers");
    }
    assert!(!late.is_empty(), "late touch not collected");
    assert!(late.iter().all(|e| e.label == "bait"));
    assert_eq!(s.compromised_sessions().len(), 1);
    assert!(log.lock().unwrap().iter().any(|l| l.starts_with("action=touch")));
}

#[test]
fn an_honest_relay_never_produces_a_canary_event() {
    let (relay_addr, canary, public, log) = rig(RelayMode::Transparent);
    let s = sender(public, canary);
    s.send(b"secret", &mut paths(relay_addr)).expect("honest delivery");
    thread::sleep(Duration::from_millis(500));
    assert!(s.collect_late_events().expect("service answers").is_empty());
    assert!(log.lock().unwrap().is_empty());
}
