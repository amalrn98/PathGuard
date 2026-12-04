//! Protocol over real TCP sockets on loopback: honest delivery, a hostile relay in each mode,
//! multi-path with one hostile path, and a receiver that must survive garbage input.
//! No namespaces or privileges needed.

use pathguard::relay::{self, RelayMode, RelayStats};
use pathguard::sender::SendError;
use pathguard::transport::{self, read_frame, write_frame, ServeConfig, MAX_FRAME};
use pathguard::{Identity, Path, Policy, PublicIdentity, Receiver, ReceiverConfig, Sender, TcpPath};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

struct Running {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

struct Rig {
    addr: SocketAddr,
    public: PublicIdentity,
    delivered: Arc<Mutex<Vec<Vec<u8>>>>,
    receiver: Arc<Mutex<Receiver>>,
    _server: Running,
}

fn start_receiver() -> Rig {
    // These tests share one loopback address, so the per-IP limit is off unless a test turns it on.
    start_receiver_with(ServeConfig { per_ip_hellos_per_window: 0, ..ServeConfig::default() })
}

fn start_receiver_with(serve_cfg: ServeConfig) -> Rig {
    start_receiver_full(serve_cfg, ReceiverConfig::default(), None)
}

/// A receiver with its own config; `allowed` set means an allow-list with that one sender.
fn start_receiver_full(serve_cfg: ServeConfig, recv_cfg: ReceiverConfig, allowed: Option<PublicIdentity>) -> Rig {
    let mut receiver = Receiver::new(Identity::generate()).with_config(recv_cfg).unwrap();
    match allowed {
        Some(id) => receiver.allow_sender(id),
        None => receiver.allow_any_authenticated_sender(),
    }
    let public = receiver.public();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let delivered = Arc::new(Mutex::new(Vec::new()));
    let sink = delivered.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();
    let receiver = Arc::new(Mutex::new(receiver));
    let served = receiver.clone();
    let handle = thread::spawn(move || {
        let _ = transport::serve(served, listener, stopping, serve_cfg, move |p| {
            sink.lock().unwrap().push(p);
        });
    });
    Rig { addr, public, delivered, receiver, _server: Running { stop, handle: Some(handle) } }
}

fn start_relay(upstream: SocketAddr, mode: RelayMode) -> (SocketAddr, Running) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();
    let handle = thread::spawn(move || {
        let _ = relay::run(
            listener,
            upstream.to_string(),
            mode,
            stopping,
            Arc::new(RelayStats::default()),
            Arc::new(|_| {}),
        );
    });
    (addr, Running { stop, handle: Some(handle) })
}

fn path(id: &str, addr: SocketAddr, hops: &[&str]) -> Box<dyn Path> {
    let hops = hops.iter().map(|h| h.to_string()).collect();
    Box::new(
        TcpPath::new(id, addr.to_string(), hops)
            .with_timeouts(Duration::from_secs(2), Duration::from_secs(2))
            .with_extra_reply_window(Duration::from_millis(60)),
    )
}

fn send(rig: &Rig, policy: Policy, payload: &[u8], mut paths: Vec<Box<dyn Path>>) -> Result<(), SendError> {
    Sender::new(Identity::generate(), rig.public, policy).send(payload, &mut paths).map(|_| ())
}

#[test]
fn honest_delivery_over_tcp_under_every_preset() {
    for policy in [Policy::baseline(), Policy::balanced(), Policy::paranoid()] {
        let rig = start_receiver();
        let paths = vec![path("p1", rig.addr, &["a"]), path("p2", rig.addr, &["b"])];
        let msg = format!("hello over tcp ({})", policy.name);
        send(&rig, policy, msg.as_bytes(), paths).expect("honest delivery");
        assert_eq!(*rig.delivered.lock().unwrap(), vec![msg.into_bytes()]);
    }
}

#[test]
fn transparent_relay_does_not_break_delivery() {
    let rig = start_receiver();
    let (relay_addr, _relay) = start_relay(rig.addr, RelayMode::Transparent);
    send(&rig, Policy::balanced(), b"through a relay", vec![path("r", relay_addr, &["x"])]).unwrap();
    assert_eq!(rig.delivered.lock().unwrap().len(), 1);
}

#[test]
fn payload_altered_by_relay_is_rejected_and_never_delivered() {
    let rig = start_receiver();
    let (relay_addr, _relay) = start_relay(rig.addr, RelayMode::TamperPayload);
    let err = send(&rig, Policy::baseline(), b"must not arrive modified", vec![path("r", relay_addr, &["x"])])
        .expect_err("altered payload must not be acknowledged");
    assert!(matches!(err, SendError::DeliveryUnconfirmed(_)), "got {err}");
    assert!(rig.delivered.lock().unwrap().is_empty(), "altered payload reached the application");
}

#[test]
fn hostile_probe_handling_withholds_the_payload_on_a_single_path() {
    for mode in [RelayMode::TamperProbe, RelayMode::ForgeReply, RelayMode::ReplayProbeReply] {
        let rig = start_receiver();
        let (relay_addr, _relay) = start_relay(rig.addr, mode);
        let err = send(&rig, Policy::balanced(), b"never released", vec![path("r", relay_addr, &["x"])])
            .expect_err("payload must be withheld");
        assert!(matches!(err, SendError::Withheld(_)), "{mode:?}: got {err}");
        assert!(rig.delivered.lock().unwrap().is_empty(), "{mode:?}: payload released through a hostile path");
    }
}

#[test]
fn one_hostile_path_among_two_does_not_stop_a_verified_delivery() {
    let rig = start_receiver();
    let (hostile, _relay) = start_relay(rig.addr, RelayMode::ForgeReply);
    let paths = vec![path("hostile", hostile, &["as-m"]), path("clean", rig.addr, &["as-d"])];
    send(&rig, Policy::balanced(), b"second path saves it", paths).expect("delivery over the clean path");
    assert_eq!(rig.delivered.lock().unwrap().len(), 1);
}

#[test]
fn receiver_survives_garbage_and_oversized_frames() {
    let rig = start_receiver();
    // Raw garbage, a zero-length frame, an oversized length prefix, and a truncated frame.
    for bytes in [
        vec![0xde, 0xad, 0xbe, 0xef, 1, 2, 3],
        0u32.to_be_bytes().to_vec(),
        ((MAX_FRAME as u32) + 1).to_be_bytes().to_vec(),
        {
            let mut v = 100u32.to_be_bytes().to_vec();
            v.extend_from_slice(&[7; 10]);
            v
        },
    ] {
        let mut s = TcpStream::connect(rig.addr).unwrap();
        s.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        s.write_all(&bytes).unwrap();
        let mut sink = [0u8; 16];
        let _ = s.read(&mut sink);
    }
    // A well-framed but meaningless message gets a rejection, not a crash.
    let mut s = TcpStream::connect(rig.addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    write_frame(&mut s, &[0xff; 40]).unwrap();
    assert!(read_frame(&mut s).is_ok());
    send(&rig, Policy::balanced(), b"still works", vec![path("p", rig.addr, &["a"])]).unwrap();
    assert_eq!(rig.delivered.lock().unwrap().len(), 1);
}

#[test]
fn frame_limits_are_enforced_before_allocation() {
    let mut huge = std::io::Cursor::new(((MAX_FRAME as u32) + 1).to_be_bytes().to_vec());
    assert!(read_frame(&mut huge).is_err());
    let mut zero = std::io::Cursor::new(0u32.to_be_bytes().to_vec());
    assert!(read_frame(&mut zero).is_err());
    assert!(write_frame(&mut Vec::new(), &[]).is_err());
    assert!(write_frame(&mut Vec::new(), &vec![0u8; MAX_FRAME + 1]).is_err());
}

#[test]
fn allow_any_receiver_flood_can_still_exhaust_the_global_cap() {
    // Documents the residual of #26: with no allow-list, every random identity passes authorization,
    // so a flood above the global cap locks out first-contact senders. Small cap so the test is quick.
    let no_ip_limit = ServeConfig { per_ip_hellos_per_window: 0, ..ServeConfig::default() };
    let rig = start_receiver_full(
        no_ip_limit,
        ReceiverConfig { max_handshakes_per_window: 256, ..ReceiverConfig::default() },
        None,
    );
    let report = relay::flood(&rig.addr.to_string(), rig.public.0, 600, 1);
    assert!(report.sent > 300, "flood too slow to be meaningful: {report:?}");
    assert!(rig.receiver.lock().unwrap().stats().rejected_rate_limited > 0, "global cap was never reached");
    let err = send(&rig, Policy::baseline(), b"locked out", vec![path("p", rig.addr, &["a"])])
        .expect_err("a first-contact sender is refused while the global cap is exhausted");
    assert!(matches!(err, SendError::Busy(_)), "must see Busy, not an authentication failure: got {err}");
    assert!(rig.delivered.lock().unwrap().is_empty());
}

#[test]
fn allow_list_receiver_is_not_locked_out_by_an_unauthorized_flood() {
    // The same flood against an allow-list receiver: every flood hello names an identity that is not
    // permitted, so it is refused before any signature check and uses no budget (#26).
    let sender = Identity::generate();
    let no_ip_limit = ServeConfig { per_ip_hellos_per_window: 0, ..ServeConfig::default() };
    let rig = start_receiver_full(
        no_ip_limit,
        ReceiverConfig { max_handshakes_per_window: 256, ..ReceiverConfig::default() },
        Some(sender.public()),
    );
    let report = relay::flood(&rig.addr.to_string(), rig.public.0, 600, 1);
    assert!(report.sent > 300, "flood too slow to be meaningful: {report:?}");
    let stats = rig.receiver.lock().unwrap().stats().clone();
    assert_eq!(stats.rejected_rate_limited, 0, "{stats:?}");
    assert!(stats.rejected_unauthorized as usize >= 300, "{stats:?}");
    assert_eq!(stats.rejected_bad_signature, 0, "no signature work for strangers: {stats:?}");
    let mut paths = vec![path("p", rig.addr, &["a"])];
    Sender::new(sender, rig.public, Policy::baseline()).send(b"not locked out", &mut paths).expect("delivered");
    assert_eq!(rig.delivered.lock().unwrap().len(), 1);
}

#[test]
fn per_ip_limit_keeps_one_source_from_exhausting_the_global_handshake_budget() {
    let rig = start_receiver_with(ServeConfig { per_ip_hellos_per_window: 20, ..ServeConfig::default() });
    let report = relay::flood(&rig.addr.to_string(), rig.public.0, 600, 1);
    assert!(report.sent > 300, "flood too slow to be meaningful: {report:?}");
    assert!(report.busy > 250, "transport did not shed the flood: {report:?}");
    let stats = rig.receiver.lock().unwrap().stats().clone();
    assert_eq!(stats.rejected_rate_limited, 0, "the flood reached the receiver's global limit: {stats:?}");
}

/// A relay that terminates TCP answers the handshake itself, so the sender sees a gap between its
/// connect time and its request/reply time (docs/research/08-cross-layer-study.md). The sender reports
/// it as a path-quality note, never as an alert, and delivery is not affected.
#[test]
fn tcp_terminating_relay_is_reported_as_a_transport_split_note() {
    use pathguard::detect::FindingKind;
    let rig = start_receiver();
    let (relay_addr, _relay) = start_relay(rig.addr, RelayMode::Delay(30));
    // Off by default in balanced; switched on here as a user would in a policy file.
    let mut on = Policy::balanced();
    on.verification.cross_layer_gap_ms = 5.0;
    assert_eq!(Policy::balanced().verification.cross_layer_gap_ms, 0.0);
    assert_eq!(Policy::paranoid().verification.cross_layer_gap_ms, 5.0);
    let mut paths = vec![path("r", relay_addr, &["x"])];
    let report = Sender::new(Identity::generate(), rig.public, on.clone())
        .send(b"through a slow relay", &mut paths)
        .expect("delivered");
    let split: Vec<_> = report.findings.iter().filter(|f| f.kind == FindingKind::TransportSplit).collect();
    assert!(!split.is_empty(), "no TransportSplit note: {}", report.render());
    assert!(split.iter().all(|f| !f.is_alert()));
    assert_eq!(report.alerts(), 0, "{}", report.render());
    let p = &report.paths[0];
    assert!(p.median_gap_ms.unwrap() >= 25.0, "gap {:?}", p.median_gap_ms);
    // Timing probes top the gap samples up to cross_layer_min_probes but do not count toward verification.
    assert_eq!((p.probes_sent, p.probes_ok), (3, 3));
    assert_eq!(p.gap_samples_ms.len(), Policy::balanced().verification.cross_layer_min_probes as usize);
    assert!(p.split_threshold_ms.unwrap() >= 5.0);

    // Diagnostic off: no timing probes, no decision.
    let mut off = Policy::balanced();
    off.verification.cross_layer_gap_ms = 0.0;
    let mut paths = vec![path("r", relay_addr, &["x"])];
    let report = Sender::new(Identity::generate(), rig.public, off).send(b"diagnostic off", &mut paths).unwrap();
    assert_eq!(report.paths[0].gap_samples_ms.len(), 3);
    assert!(report.paths[0].split_threshold_ms.is_none());
    assert!(report.findings.iter().all(|f| f.kind != FindingKind::TransportSplit));

    // Direct to the receiver, the gap is only the receiver's processing time.
    let mut direct = vec![path("d", rig.addr, &["y"])];
    let report = Sender::new(Identity::generate(), rig.public, on).send(b"direct", &mut direct).unwrap();
    let g = report.paths[0].median_gap_ms.unwrap();
    assert!(g < 25.0, "direct gap {g} ms");
}

/// The blocking accept hands connections over at once and still returns promptly when asked to stop.
#[test]
fn accept_until_returns_after_stop() {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(AtomicUsize::new(0));
    let (s, n) = (stop.clone(), seen.clone());
    let t = std::thread::spawn(move || {
        transport::accept_until(&listener, &s, |_, _| {
            n.fetch_add(1, Ordering::Relaxed);
        })
    });
    for _ in 0..3 {
        drop(std::net::TcpStream::connect(addr).unwrap());
    }
    let started = std::time::Instant::now();
    while seen.load(Ordering::Relaxed) < 3 && started.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(seen.load(Ordering::Relaxed), 3);
    stop.store(true, Ordering::Relaxed);
    let stopped = std::time::Instant::now();
    t.join().unwrap().unwrap();
    assert!(stopped.elapsed() < std::time::Duration::from_secs(2), "took {:?}", stopped.elapsed());
    assert_eq!(seen.load(Ordering::Relaxed), 3, "the wake-up connection must not be handed over");
}

/// A frame goes out in one write, so with TCP_NODELAY a small frame is one segment (two segments made every
/// exchange wait for the later of two jittered packets, a bias the TransportSplit diagnostic read as a relay).
#[test]
fn a_frame_is_written_in_one_call() {
    struct Count(Vec<usize>);
    impl Write for Count {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.push(b.len());
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut w = Count(Vec::new());
    write_frame(&mut w, &[7u8; 300]).unwrap();
    assert_eq!(w.0, vec![304]);
}
