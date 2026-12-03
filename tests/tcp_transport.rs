//! Protocol over real TCP sockets on loopback: honest delivery, a hostile relay in each mode,
//! multi-path with one hostile path, and a receiver that must survive garbage input.
//! No namespaces or privileges needed.

use pathguard::relay::{self, RelayMode, RelayStats};
use pathguard::sender::SendError;
use pathguard::transport::{self, read_frame, write_frame, ServeConfig, MAX_FRAME};
use pathguard::{Identity, Path, Policy, PublicIdentity, Receiver, Sender, TcpPath};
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
    _server: Running,
}

fn start_receiver() -> Rig {
    let mut receiver = Receiver::new(Identity::generate());
    receiver.allow_any_authenticated_sender();
    let public = receiver.public();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let delivered = Arc::new(Mutex::new(Vec::new()));
    let sink = delivered.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();
    let receiver = Arc::new(Mutex::new(receiver));
    let handle = thread::spawn(move || {
        let _ = transport::serve(receiver, listener, stopping, ServeConfig::default(), move |p| {
            sink.lock().unwrap().push(p);
        });
    });
    Rig { addr, public, delivered, _server: Running { stop, handle: Some(handle) } }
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
