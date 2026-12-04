//! What a passive observer of one TCP path sees, with and without payload padding (issue #23).
//!
//! Run with: `cargo run --release --example traffic_shape -- OUT_DIR [REPS]`
//!
//! Starts a receiver on 127.0.0.1 and sends payloads of several sizes under two policies (`baseline`: no probes;
//! `balanced`: interception probes with canary tokens), each with padding off and on. Every request and reply is
//! recorded as the observer would see it: message tag (plaintext on the wire), frame size (4-byte length prefix plus
//! message), start time and round-trip time. Writes `trace.csv` (one row per message) and `summary.csv` (one row
//! per policy, padding and payload size: payload ciphertext length, bytes on the wire, send latency).
//! Test bed: loopback only. Sizes are exact; latencies are indicative of CPU cost, not of any network.

use pathguard::message::Message;
use pathguard::path::{Path, PathError, PathResponse};
use pathguard::policy::Padding;
use pathguard::transport::{self, ServeConfig};
use pathguard::{Identity, Policy, Receiver, Sender, TcpPath};
use std::fmt::Write as _;
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SIZES: [usize; 9] = [0, 100, 255, 1000, 4097, 20_000, 65_536, 100_000, 262_144];

#[derive(Clone)]
struct Row {
    req_tag: &'static str,
    req_bytes: usize,
    reply_bytes: usize,
    payload_ct: Option<usize>,
    t_ms: f64,
    rtt_ms: f64,
}

struct Observer {
    inner: TcpPath,
    start: Instant,
    rows: Arc<Mutex<Vec<Row>>>,
}

fn tag_name(m: &[u8]) -> &'static str {
    match m.first() {
        Some(1) => "hello",
        Some(2) => "hello_ack",
        Some(3) => "probe",
        Some(4) => "probe_reply",
        Some(5) => "payload",
        Some(6) => "payload_ack",
        Some(7) => "close",
        Some(8) => "reject",
        Some(9) => "version_reject",
        _ => "other",
    }
}

impl Path for Observer {
    fn id(&self) -> &str {
        self.inner.id()
    }
    fn hops(&self) -> &[String] {
        self.inner.hops()
    }
    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        let t = self.start.elapsed().as_secs_f64() * 1e3;
        let r = self.inner.exchange(request);
        let payload_ct = match Message::decode(request) {
            Ok(Message::Payload { ciphertext, .. }) => Some(ciphertext.len()),
            _ => None,
        };
        let (reply_bytes, rtt_ms) = match &r {
            Ok(resp) => (resp.replies.iter().map(|x| x.len() + 4).sum(), resp.rtt.as_secs_f64() * 1e3),
            Err(_) => (0, f64::NAN),
        };
        self.rows.lock().unwrap().push(Row {
            req_tag: tag_name(request),
            req_bytes: request.len() + 4,
            reply_bytes,
            payload_ct,
            t_ms: t,
            rtt_ms,
        });
        r
    }
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = std::path::PathBuf::from(args.get(1).expect("usage: traffic_shape OUT_DIR [REPS]"));
    let reps: usize = args.get(2).map(|s| s.parse().expect("REPS must be a number")).unwrap_or(20);
    std::fs::create_dir_all(&out).unwrap();

    let mut receiver = Receiver::new(Identity::generate());
    receiver.allow_any_authenticated_sender();
    let public = receiver.public();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let stop = Arc::new(AtomicBool::new(false));
    let receiver = Arc::new(Mutex::new(receiver));
    {
        let (r, s) = (receiver.clone(), stop.clone());
        let cfg = ServeConfig { per_ip_hellos_per_window: 0, ..ServeConfig::default() };
        std::thread::spawn(move || transport::serve(r, listener, s, cfg, |_| {}));
    }

    let mut trace = String::from("policy,padding,payload_len,rep,idx,req_tag,req_bytes,reply_bytes,t_ms,rtt_ms\n");
    let mut summary = String::from(
        "policy,padding,payload_len,reps,delivered,payload_ct_len,messages,wire_bytes_up,wire_bytes_down,median_send_ms\n",
    );
    for preset in ["baseline", "balanced"] {
        for pad in [false, true] {
            let policy = Policy {
                name: preset.into(),
                padding: Padding { enabled: pad, ..Padding::default() },
                ..Policy::preset(preset).unwrap()
            };
            let sender = Sender::new(Identity::generate(), public, policy);
            for len in SIZES {
                let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
                let (mut times, mut delivered, mut ct, mut msgs, mut up, mut down) = (vec![], 0, 0, 0, 0, 0);
                for rep in 0..reps {
                    let rows = Arc::new(Mutex::new(Vec::new()));
                    let start = Instant::now();
                    let path = TcpPath::new("loopback", addr.clone(), vec!["lo".into()])
                        .with_timeouts(Duration::from_secs(2), Duration::from_secs(5));
                    let mut paths: Vec<Box<dyn Path>> =
                        vec![Box::new(Observer { inner: path, start, rows: rows.clone() })];
                    let rep_ok = sender.send(&data, &mut paths).map(|r| r.delivered).unwrap_or(false);
                    times.push(start.elapsed().as_secs_f64() * 1e3);
                    delivered += rep_ok as usize;
                    let rows = rows.lock().unwrap().clone();
                    for (i, r) in rows.iter().enumerate() {
                        let pad_s = if pad { "on" } else { "off" };
                        writeln!(
                            trace,
                            "{preset},{pad_s},{len},{rep},{i},{},{},{},{:.3},{:.3}",
                            r.req_tag, r.req_bytes, r.reply_bytes, r.t_ms, r.rtt_ms
                        )
                        .unwrap();
                        if let Some(c) = r.payload_ct {
                            ct = c;
                        }
                    }
                    if rep == 0 {
                        msgs = rows.len();
                        up = rows.iter().map(|r| r.req_bytes).sum::<usize>();
                        down = rows.iter().map(|r| r.reply_bytes).sum::<usize>();
                    }
                }
                let m = median(&mut times);
                let pad_s = if pad { "on" } else { "off" };
                writeln!(summary, "{preset},{pad_s},{len},{reps},{delivered},{ct},{msgs},{up},{down},{m:.3}").unwrap();
                eprintln!(
                    "{preset} padding={pad_s} len={len}: delivered {delivered}/{reps}, ct {ct}, median {m:.2} ms"
                );
            }
        }
    }
    std::fs::write(out.join("trace.csv"), trace).unwrap();
    std::fs::write(out.join("summary.csv"), summary).unwrap();
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
}
