//! Test relay: a deliberately hostile (or transparent) on-path node.
//!
//! **This is a test tool.** It plays the attacker or a faulty network element between a
//! sender and a receiver so the protocol can be exercised on real sockets. Do not run
//! it in production.
//!
//! The relay forwards length-prefixed frames to an upstream receiver and can alter
//! them according to a [`RelayMode`]. It never sees plaintext payloads: it only holds
//! the bytes the network would carry.

use crate::message::Message;
use crate::transport::{read_frame, write_frame};
use crate::util;
use std::io;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// What the relay does to traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayMode {
    /// Forward everything unchanged.
    Transparent,
    /// Flip one bit of every payload ciphertext.
    TamperPayload,
    /// Flip one bit of every probe (body, or MAC if the body is empty).
    TamperProbe,
    /// Flip one bit of the MAC of every probe reply.
    ForgeReply,
    /// Answer every probe after the first with the first captured probe reply.
    ReplayProbeReply,
    /// Drop this percentage of probes (the connection is closed without an answer).
    DropProbes(u8),
    /// Send every probe reply twice.
    DuplicateReply,
    /// Delay every forwarded request by this many milliseconds.
    Delay(u64),
    /// Delay every forwarded request by this many microseconds. Sub-millisecond delays are spun, not slept,
    /// so the added delay is accurate enough for timing-detection experiments.
    DelayUs(u64),
    /// Forward everything unchanged, but read the bait in probe bodies and fetch each bait URL
    /// (`url=http://...`) this many milliseconds later: a snooping node that tries stolen credentials.
    /// Every fetch is logged as `action=touch token=... unix_ms=... status=...`.
    SnoopBait(u64),
}

impl RelayMode {
    /// Parse a mode name: `transparent`, `tamper-payload`, `tamper-probe`, `forge-reply`,
    /// `replay-probe-reply`, `drop-probes:PERCENT`, `duplicate-reply`, `delay:MS`, `snoop-bait[:MS]`.
    pub fn parse(s: &str) -> Option<Self> {
        let (name, arg) = match s.split_once(':') {
            Some((n, a)) => (n, Some(a)),
            None => (s, None),
        };
        match (name, arg) {
            ("transparent", None) => Some(Self::Transparent),
            ("tamper-payload", None) => Some(Self::TamperPayload),
            ("tamper-probe", None) => Some(Self::TamperProbe),
            ("forge-reply", None) => Some(Self::ForgeReply),
            ("replay-probe-reply", None) => Some(Self::ReplayProbeReply),
            ("duplicate-reply", None) => Some(Self::DuplicateReply),
            ("drop-probes", Some(a)) => a.parse::<u8>().ok().filter(|p| *p <= 100).map(Self::DropProbes),
            ("delay", Some(a)) => a.parse::<u64>().ok().map(Self::Delay),
            ("delay-us", Some(a)) => a.parse::<u64>().ok().map(Self::DelayUs),
            ("snoop-bait", None) => Some(Self::SnoopBait(0)),
            ("snoop-bait", Some(a)) => a.parse::<u64>().ok().map(Self::SnoopBait),
            _ => None,
        }
    }
}

/// Counters, readable while the relay runs.
#[derive(Debug, Default)]
pub struct RelayStats {
    /// Frames received from clients.
    pub requests: AtomicU64,
    /// Frames altered, replaced, duplicated or dropped.
    pub altered: AtomicU64,
    /// Requests forwarded upstream.
    pub forwarded: AtomicU64,
}

fn flip_bit(b: &mut [u8]) {
    if let Some(first) = b.first_mut() {
        *first ^= 0x01;
    }
}

/// Run the relay until `stop` is set. `log` receives one line per event.
pub fn run(
    listener: TcpListener,
    upstream: String,
    mode: RelayMode,
    stop: Arc<AtomicBool>,
    stats: Arc<RelayStats>,
    log: Arc<dyn Fn(String) + Send + Sync>,
) -> io::Result<()> {
    let captured: Arc<Mutex<Option<Vec<u8>>>> = Arc::new(Mutex::new(None));
    // Blocking accept: no added delay between the client's TCP handshake and the relay reading the request.
    crate::transport::accept_until(&listener, &stop, |client, _| {
        let (upstream, captured, stats, log) = (upstream.clone(), captured.clone(), stats.clone(), log.clone());
        thread::spawn(move || {
            let _ = relay_connection(client, &upstream, mode, &captured, &stats, &log);
        });
    })
}

fn relay_connection(
    mut client: TcpStream,
    upstream_addr: &str,
    mode: RelayMode,
    captured: &Mutex<Option<Vec<u8>>>,
    stats: &RelayStats,
    log: &Arc<dyn Fn(String) + Send + Sync>,
) -> io::Result<()> {
    let _ = client.set_nonblocking(false);
    let _ = client.set_nodelay(true);
    client.set_read_timeout(Some(Duration::from_secs(8)))?;
    let mut upstream: Option<TcpStream> = None;
    loop {
        let mut request = read_frame(&mut client)?;
        stats.requests.fetch_add(1, Ordering::Relaxed);
        let decoded = Message::decode(&request).ok();
        let is_probe = matches!(decoded, Some(Message::Probe { .. }));

        if let RelayMode::DropProbes(pct) = mode {
            let roll = u16::from_be_bytes(util::random::<2>()) % 100;
            if is_probe && roll < u16::from(pct) {
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=drop kind=Probe".into());
                return Ok(());
            }
        }
        if let (RelayMode::SnoopBait(ms), Some(Message::Probe { body, .. })) = (mode, decoded.as_ref()) {
            for url in bait_urls(body) {
                let log = log.clone();
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(ms));
                    let token = url.rsplit('/').next().unwrap_or("").to_string();
                    let at = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    let status = http_get(&url).map_or_else(|e| format!("error:{}", e.kind()), |c| c.to_string());
                    log(format!("action=touch token={token} unix_ms={at} status={status}"));
                });
            }
        }
        if let RelayMode::Delay(ms) = mode {
            thread::sleep(Duration::from_millis(ms));
        }
        if let RelayMode::DelayUs(us) = mode {
            let until = std::time::Instant::now() + Duration::from_micros(us);
            if us >= 1000 {
                thread::sleep(Duration::from_micros(us));
            } else {
                while std::time::Instant::now() < until {
                    std::hint::spin_loop();
                }
            }
        }
        match (&mode, decoded) {
            (RelayMode::TamperPayload, Some(Message::Payload { session_id, seq, mut ciphertext })) => {
                flip_bit(&mut ciphertext);
                request = Message::Payload { session_id, seq, ciphertext }.encode();
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=tamper kind=Payload".into());
            }
            (RelayMode::TamperProbe, Some(Message::Probe { session_id, probe_id, kind, seq, mut body, mut mac })) => {
                if body.is_empty() {
                    flip_bit(&mut mac);
                } else {
                    flip_bit(&mut body);
                }
                request = Message::Probe { session_id, probe_id, kind, seq, body, mac }.encode();
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=tamper kind=Probe".into());
            }
            _ => {}
        }

        if upstream.is_none() {
            let s = TcpStream::connect_timeout(
                &std::net::ToSocketAddrs::to_socket_addrs(upstream_addr)?
                    .next()
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "upstream address"))?,
                Duration::from_secs(5),
            )?;
            let _ = s.set_nodelay(true);
            s.set_read_timeout(Some(Duration::from_secs(8)))?;
            upstream = Some(s);
        }
        let up = upstream.as_mut().expect("upstream connected");
        write_frame(up, &request)?;
        stats.forwarded.fetch_add(1, Ordering::Relaxed);
        let mut response = read_frame(up)?;

        let mut send_twice = false;
        match (&mode, Message::decode(&response).ok()) {
            (RelayMode::ForgeReply, Some(Message::ProbeReply { session_id, probe_id, seq, mut mac })) => {
                flip_bit(&mut mac);
                response = Message::ProbeReply { session_id, probe_id, seq, mac }.encode();
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=forge kind=ProbeReply".into());
            }
            (RelayMode::ReplayProbeReply, Some(Message::ProbeReply { .. })) => {
                let mut slot = captured.lock().unwrap_or_else(|e| e.into_inner());
                match slot.as_ref() {
                    Some(old) => {
                        response = old.clone();
                        stats.altered.fetch_add(1, Ordering::Relaxed);
                        log("action=replay kind=ProbeReply".into());
                    }
                    None => *slot = Some(response.clone()),
                }
            }
            (RelayMode::DuplicateReply, Some(Message::ProbeReply { .. })) => {
                send_twice = true;
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=duplicate kind=ProbeReply".into());
            }
            _ => {}
        }
        write_frame(&mut client, &response)?;
        if send_twice {
            write_frame(&mut client, &response)?;
        }
    }
}

/// Bait URLs (`url=http://host:port/c/TOKEN`) found in a probe body.
pub fn bait_urls(body: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(body);
    text.split_whitespace()
        .filter_map(|w| w.strip_prefix("url="))
        .filter(|u| u.starts_with("http://") && u.contains("/c/") && u.len() <= 512)
        .map(String::from)
        .collect()
}

/// Minimal HTTP/1.1 GET of an `http://host:port/path` URL; returns the status code.
fn http_get(url: &str) -> io::Result<u16> {
    use std::io::{Read, Write};
    let bad = || io::Error::new(io::ErrorKind::InvalidInput, "unsupported URL");
    let rest = url.strip_prefix("http://").ok_or_else(bad)?;
    let (host, path) = rest.split_once('/').map(|(h, p)| (h, format!("/{p}"))).ok_or_else(bad)?;
    let addr = std::net::ToSocketAddrs::to_socket_addrs(host)?.next().ok_or_else(bad)?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    let name = host.rsplit_once(':').map_or(host, |(h, _)| h);
    write!(s, "GET {path} HTTP/1.1\r\nHost: {name}\r\nConnection: close\r\n\r\n")?;
    let mut head = [0u8; 64];
    let n = s.read(&mut head)?;
    let line = String::from_utf8_lossy(&head[..n]);
    line.split_whitespace().nth(1).and_then(|c| c.parse().ok()).ok_or_else(|| io::Error::other("no status line"))
}

/// Outcome counters of [`flood`].
#[derive(Debug, Default, Clone, Copy)]
pub struct FloodReport {
    /// Hello frames sent.
    pub sent: u64,
    /// Answered `Busy` (rate limited, by the transport or the receiver).
    pub busy: u64,
    /// Answered with any other rejection, such as an authentication failure.
    pub other_reject: u64,
    /// No answer (connection failed or timed out).
    pub no_answer: u64,
}

/// **Test tool.** Send unsigned hello messages addressed to `recipient` at about `rate` per second for
/// `secs` seconds, to measure how a receiver's handshake limit behaves under an unauthenticated flood.
/// Each hello carries a current timestamp and random keys and signature, so it passes the cheap checks
/// and fails authentication. Several worker threads are used so added network delay does not cap the rate.
pub fn flood(target: &str, recipient: [u8; 32], rate: u32, secs: u64) -> FloodReport {
    flood_with(target, recipient, rate, secs, &FloodOptions::default())
}

/// Options for [`flood_with`].
#[derive(Default, Clone)]
pub struct FloodOptions {
    /// Local source addresses to rotate through, one per connection (a distributed flood from one
    /// host; the addresses must be configured on it). Empty: the kernel picks the source.
    pub sources: Vec<std::net::IpAddr>,
    /// Public keys (wire form) to claim in every hello instead of random ones: a flood that copies a
    /// permitted sender's public identity. The signature stays random, so every hello fails authentication.
    pub claim: Option<Box<[u8; crate::crypto::PUBLIC_KEYS_LEN]>>,
    /// Stop early (and still report) once this file exists, checked about every 100 ms.
    pub stop_file: Option<std::path::PathBuf>,
}

/// [`flood`] with source rotation and an optional claimed identity (issue #26 bench stage).
pub fn flood_with(target: &str, recipient: [u8; 32], rate: u32, secs: u64, opts: &FloodOptions) -> FloodReport {
    use crate::message::Message as M;
    let next_source = AtomicU64::new(0);
    let workers = (rate / 25).clamp(1, 64);
    let gap = Duration::from_secs_f64(f64::from(workers) / f64::from(rate.max(1)));
    let addr = std::net::ToSocketAddrs::to_socket_addrs(target).ok().and_then(|mut a| a.next());
    let (sent, busy, other, none) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    let started = std::time::Instant::now();
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let mut next = std::time::Instant::now();
                let mut checked = std::time::Instant::now();
                while started.elapsed() < Duration::from_secs(secs) {
                    if let Some(f) = &opts.stop_file {
                        if checked.elapsed() >= Duration::from_millis(100) {
                            checked = std::time::Instant::now();
                            if f.exists() {
                                break;
                            }
                        }
                    }
                    let sig = Box::new(util::random::<{ crate::crypto::HYBRID_SIG_LEN }>());
                    let hello = M::Hello {
                        version: crate::version::LATEST,
                        max_version: crate::version::LATEST,
                        session_id: util::random::<16>(),
                        timestamp: crate::clock::Clock::unix_secs(&crate::clock::SystemClock),
                        sender_eph: util::random::<32>(),
                        kem_ek: Box::new(util::random::<{ crate::crypto::KEM_EK_LEN }>()),
                        sender_pk: opts
                            .claim
                            .clone()
                            .unwrap_or_else(|| Box::new(util::random::<{ crate::crypto::PUBLIC_KEYS_LEN }>())),
                        recipient,
                        extensions: crate::extensions::Extensions::none(),
                        sig,
                    }
                    .encode();
                    sent.fetch_add(1, Ordering::Relaxed);
                    let source = (!opts.sources.is_empty()).then(|| {
                        let i = next_source.fetch_add(1, Ordering::Relaxed) as usize;
                        opts.sources[i % opts.sources.len()]
                    });
                    let answer = addr
                        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "target address"))
                        .and_then(|a| crate::transport::connect_from(source, a, Duration::from_secs(2)))
                        .and_then(|mut s| {
                            s.set_read_timeout(Some(Duration::from_secs(2)))?;
                            write_frame(&mut s, &hello)?;
                            read_frame(&mut s)
                        });
                    match answer.ok().and_then(|b| M::decode(&b).ok()) {
                        Some(M::Reject { code: crate::message::RejectCode::Busy }) => {
                            busy.fetch_add(1, Ordering::Relaxed)
                        }
                        Some(_) => other.fetch_add(1, Ordering::Relaxed),
                        None => none.fetch_add(1, Ordering::Relaxed),
                    };
                    next += gap;
                    if let Some(wait) = next.checked_duration_since(std::time::Instant::now()) {
                        thread::sleep(wait);
                    }
                }
            });
        }
    });
    FloodReport {
        sent: sent.load(Ordering::Relaxed),
        busy: busy.load(Ordering::Relaxed),
        other_reject: other.load(Ordering::Relaxed),
        no_answer: none.load(Ordering::Relaxed),
    }
}

/// Collect `n` round-trip times (microseconds) of a minimal request/reply exchange with `target`.
/// The request is an unsigned hello that the receiver rejects cheaply, so the sample reflects network
/// and transport time, not cryptographic work. The timer starts after the TCP connection is open and
/// stops when the reply frame has been read. Test tool for the timing experiments in docs/research.
pub fn rtt_samples(target: &str, recipient: [u8; 32], n: u32, gap: Duration) -> Vec<(u64, u64)> {
    let mut out = Vec::with_capacity(n as usize);
    rtt_stream(target, recipient, n, gap, |t, r, _c| out.push((t, r)));
    out
}

/// Like [`rtt_samples`], but hands each sample to `emit` as soon as it is taken, so a caller that is
/// stopped early still keeps what it measured. `emit` receives (time since start, application RTT,
/// TCP connect time), all in microseconds. The connect time is a transport-layer round trip to whichever
/// host completes the TCP handshake: the receiver, or a relay that terminates TCP. Comparing the two
/// round trips is the cross-layer test of `docs/research/08-cross-layer-study.md`.
pub fn rtt_stream(target: &str, recipient: [u8; 32], n: u32, gap: Duration, mut emit: impl FnMut(u64, u64, u64)) {
    use crate::message::Message as M;
    let epoch = std::time::Instant::now();
    let Some(addr) = std::net::ToSocketAddrs::to_socket_addrs(target).ok().and_then(|mut a| a.next()) else {
        return;
    };
    for _ in 0..n {
        let hello = M::Hello {
            version: crate::version::LATEST,
            max_version: crate::version::LATEST,
            session_id: util::random::<16>(),
            timestamp: crate::clock::Clock::unix_secs(&crate::clock::SystemClock),
            sender_eph: util::random::<32>(),
            kem_ek: Box::new(util::random::<{ crate::crypto::KEM_EK_LEN }>()),
            sender_pk: Box::new(util::random::<{ crate::crypto::PUBLIC_KEYS_LEN }>()),
            recipient,
            extensions: crate::extensions::Extensions::none(),
            sig: Box::new([0u8; crate::crypto::HYBRID_SIG_LEN]),
        }
        .encode();
        let c0 = std::time::Instant::now();
        if let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_secs(2)) {
            let connect_us = u64::try_from(c0.elapsed().as_micros()).unwrap_or(u64::MAX);
            let _ = s.set_nodelay(true);
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let t = std::time::Instant::now();
            if write_frame(&mut s, &hello).is_ok() && read_frame(&mut s).is_ok() {
                let rtt = u64::try_from(t.elapsed().as_micros()).unwrap_or(u64::MAX);
                emit(u64::try_from(t.duration_since(epoch).as_micros()).unwrap_or(u64::MAX), rtt, connect_us);
            }
        }
        thread::sleep(gap);
    }
}
