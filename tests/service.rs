//! Deployment packaging: the receiver configuration file, JSON log lines, the metrics and health
//! listener, and `pathguard recv --config` / `pathguard health` as real processes.

use pathguard::service::{self, admin_response, LimitsFile, RecvFile};
use pathguard::transport::{self, ServeConfig, ServeCounters, TcpPath};
use pathguard::{Identity, Path, Policy, PublicIdentity, Receiver, ReceiverConfig, Sender};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path as FsPath;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_pathguard");

fn tmp() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pg-svc-{}", pathguard::util::hex(&pathguard::util::random::<6>())));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn config_file_full_example_parses() {
    let text = r#"
identity = "keys/receiver.key"
passphrase_file = "/run/credentials/pathguard-recv.service/passphrase"
listen = "0.0.0.0:9100"
allow_file = "allow.txt"
save_dir = "/var/lib/pathguard/inbox"
log_format = "json"
stats_secs = 60

[admin]
listen = "127.0.0.1:9101"

[limits]
max_sessions = 2048
max_handshakes_per_window = 1024
per_ip_hellos = 32
max_connections = 512
read_timeout_secs = 5
min_version = 2
"#;
    let f = RecvFile::parse(text, FsPath::new("/etc/pathguard")).unwrap();
    assert_eq!(f.identity.as_deref(), Some(FsPath::new("/etc/pathguard/keys/receiver.key")));
    assert_eq!(f.allow_file.as_deref(), Some(FsPath::new("/etc/pathguard/allow.txt")));
    assert_eq!(f.passphrase_file.as_deref(), Some(FsPath::new("/run/credentials/pathguard-recv.service/passphrase")));
    assert_eq!(f.admin.listen.as_deref(), Some("127.0.0.1:9101"));
    let (r, s) = f.limits.apply().unwrap();
    assert_eq!(r.max_sessions, 2048);
    assert_eq!(r.max_handshakes_per_window, 1024);
    assert_eq!(r.session_ttl_secs, ReceiverConfig::default().session_ttl_secs);
    assert_eq!(s.per_ip_hellos_per_window, 32);
    assert_eq!(s.max_connections, 512);
    assert_eq!(s.read_timeout, Duration::from_secs(5));
}

#[test]
fn config_file_mistakes_are_refused() {
    let base = FsPath::new("/etc/pathguard");
    let ok = "identity = \"id\"\nallow_any = true\n";
    assert!(RecvFile::parse(ok, base).is_ok());
    let cases = [
        ("allow_any = true\n", "identity"),
        ("identity = \"id\"\n", "exactly one"),
        ("identity = \"id\"\nallow_any = true\nallow_file = \"a\"\n", "exactly one"),
        ("identity = \"id\"\nallow_any = true\nlisten_addr = \"x\"\n", "unknown field"),
        ("identity = \"id\"\nallow_any = true\n[limits]\nmax_sesions = 3\n", "unknown field"),
        ("identity = \"id\"\nallow_any = true\nlog_format = \"xml\"\n", "text or json"),
        ("identity = \"id\"\nallow_any = true\n[limits]\nmax_sessions = 70000\n", "max_sessions"),
        ("identity = \"id\"\nallow_any = true\n[limits]\nmax_clock_skew_secs = 301\n", "max_clock_skew_secs"),
        ("identity = \"id\"\nallow_any = true\n[limits]\nmax_connections = 0\n", "max_connections"),
        ("identity = \"id\"\nallow_any = true\n[limits]\nmax_connections = 5000\n", "max_connections"),
        ("identity = \"id\"\nallow_any = true\n[limits]\nread_timeout_secs = 0\n", "read_timeout_secs"),
        ("identity = \"id\"\nallow_any = true\n[limits]\nmax_payload_bytes = 999999999\n", "max_payload_bytes"),
    ];
    for (text, needle) in cases {
        let e = RecvFile::parse(text, base).unwrap_err();
        assert!(e.contains(needle), "{text:?}: {e}");
    }
    assert_eq!(LimitsFile::default().apply().unwrap().0, ReceiverConfig::default());
}

fn get(raw: &str, r: &Mutex<Receiver>, c: &ServeCounters) -> String {
    String::from_utf8(admin_response(raw.as_bytes(), r, c, Instant::now())).unwrap()
}

#[test]
fn admin_endpoints() {
    let r = Mutex::new(Receiver::new(Identity::generate()));
    let c = ServeCounters::default();
    let h = get("GET /healthz HTTP/1.1\r\n\r\n", &r, &c);
    assert!(h.starts_with("HTTP/1.1 200 OK\r\n") && h.ends_with("\r\n\r\nok\n"), "{h}");
    let m = get("GET /metrics HTTP/1.1\r\n\r\n", &r, &c);
    assert!(m.starts_with("HTTP/1.1 200 OK\r\nContent-Type: text/plain; version=0.0.4\r\n"), "{m}");
    for line in [
        "pathguard_sessions 0",
        "pathguard_payloads_delivered_total 0",
        "pathguard_hellos_rejected_total{reason=\"unauthorized\"} 0",
        "# TYPE pathguard_connections_refused_total counter",
    ] {
        assert!(m.contains(line), "missing {line}\n{m}");
    }
    assert!(get("GET /nope HTTP/1.1\r\n\r\n", &r, &c).starts_with("HTTP/1.1 404"));
    assert!(get("POST /metrics HTTP/1.1\r\n\r\n", &r, &c).starts_with("HTTP/1.1 405"));
    assert!(get("garbage", &r, &c).starts_with("HTTP/1.1 405"));
    let head = get("HEAD /healthz HTTP/1.1\r\n\r\n", &r, &c);
    assert!(head.starts_with("HTTP/1.1 200") && head.ends_with("\r\n\r\n"), "{head}");
    // A receiver that stays locked is reported unhealthy, not waited on forever.
    let g = r.lock().unwrap();
    let t = Instant::now();
    let h = std::thread::scope(|s| s.spawn(|| get("GET /healthz HTTP/1.1\r\n\r\n", &r, &c)).join().unwrap());
    drop(g);
    assert!(h.starts_with("HTTP/1.1 503"), "{h}");
    assert!(t.elapsed() < Duration::from_secs(3));
}

/// Every metric line is `name{labels} value` or a `# HELP` / `# TYPE` comment, and each name has one TYPE.
fn check_exposition(body: &str) {
    let mut typed = std::collections::HashSet::new();
    for line in body.lines() {
        if let Some(rest) = line.strip_prefix("# TYPE ") {
            let name = rest.split_whitespace().next().unwrap();
            assert!(typed.insert(name.to_string()), "duplicate TYPE {name}");
            continue;
        }
        if line.starts_with("# HELP ") {
            continue;
        }
        let (name, value) = line.rsplit_once(' ').unwrap();
        let base = name.split('{').next().unwrap();
        assert!(base.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'), "{line}");
        assert!(typed.contains(base), "no TYPE for {base}");
        value.parse::<f64>().unwrap();
    }
}

#[test]
fn counters_follow_real_traffic() {
    let mut receiver = Receiver::new(Identity::generate());
    receiver.allow_any_authenticated_sender();
    let public = receiver.public();
    let receiver = Arc::new(Mutex::new(receiver));
    let counters = Arc::new(ServeCounters::default());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let admin = TcpListener::bind("127.0.0.1:0").unwrap();
    let admin_addr = admin.local_addr().unwrap().to_string();
    let stop = Arc::new(AtomicBool::new(false));
    let cfg = ServeConfig { per_ip_hellos_per_window: 0, ..ServeConfig::default() };
    let (r, c, s) = (receiver.clone(), counters.clone(), stop.clone());
    let t1 = std::thread::spawn(move || transport::serve_counted(r, listener, s, cfg, c, |_| {}).unwrap());
    let (r, c, s) = (receiver.clone(), counters.clone(), stop.clone());
    let t2 = std::thread::spawn(move || service::serve_admin(admin, r, c, s).unwrap());
    for _ in 0..2 {
        let sender = Sender::new(Identity::generate(), public, Policy::baseline());
        let mut paths: Vec<Box<dyn Path>> = vec![Box::new(TcpPath::new("a", addr.clone(), vec!["x".into()]))];
        assert!(sender.send(b"twelve bytes", &mut paths).unwrap().delivered);
    }
    service::check_health(&admin_addr, Duration::from_secs(3)).unwrap();
    let mut s = TcpStream::connect(&admin_addr).unwrap();
    s.write_all(b"GET /metrics HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    let mut body = String::new();
    s.read_to_string(&mut body).unwrap();
    let body = body.split_once("\r\n\r\n").unwrap().1;
    check_exposition(body);
    assert!(body.contains("pathguard_payloads_delivered_total 2\n"), "{body}");
    assert!(body.contains("pathguard_payload_bytes_delivered_total 24\n"), "{body}");
    assert!(counters.connections_accepted.load(Ordering::Relaxed) >= 2);
    stop.store(true, Ordering::Relaxed);
    t1.join().unwrap();
    t2.join().unwrap();
}

struct Proc {
    child: Child,
    lines: mpsc::Receiver<String>,
}

impl Proc {
    fn spawn(args: &[&str]) -> Proc {
        let mut child = Command::new(BIN).args(args).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let (tx, lines) = mpsc::channel();
        let out = child.stdout.take().unwrap();
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        Proc { child, lines }
    }
    fn wait_for(&self, needle: &str) -> String {
        loop {
            let l = self.lines.recv_timeout(Duration::from_secs(20)).expect("receiver output");
            if l.contains(needle) {
                return l;
            }
        }
    }
}

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn run(args: &[&str]) -> (bool, String) {
    let o = Command::new(BIN).args(args).output().unwrap();
    (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

#[test]
fn recv_with_config_file_json_logs_and_health() {
    let d = tmp();
    let p = |n: &str| d.join(n).to_str().unwrap().to_string();
    std::fs::write(p("pass"), "correct horse battery staple\n").unwrap();
    let (ok, out) = run(&["keygen", &p("recv.key"), "--passphrase-file", &p("pass")]);
    assert!(ok, "{out}");
    let sender = Identity::generate();
    std::fs::write(p("allow.txt"), format!("{}\n", sender.public().to_hex())).unwrap();
    let (port, admin_port) = (free_port(), free_port());
    let addr = format!("127.0.0.1:{port}");
    let admin = format!("127.0.0.1:{admin_port}");
    // Relative paths resolve against the config file's directory.
    std::fs::write(
        p("recv.toml"),
        format!(
            "identity = \"recv.key\"\nlisten = \"{addr}\"\nallow_file = \"allow.txt\"\nsave_dir = \"inbox\"\n\
             log_format = \"json\"\n[admin]\nlisten = \"{admin}\"\n[limits]\nper_ip_hellos = 0\n"
        ),
    )
    .unwrap();
    // Flags that belong in the file are refused next to --config.
    let (ok, out) = run(&["recv", "--config", &p("recv.toml"), "--listen", "127.0.0.1:1"]);
    assert!(!ok && out.contains("--listen cannot be combined with --config"), "{out}");
    // The identity is encrypted: without the passphrase it does not start.
    let (ok, out) = run(&["recv", "--config", &p("recv.toml")]);
    assert!(!ok && out.contains("encrypted"), "{out}");
    let r = Proc::spawn(&["recv", "--config", &p("recv.toml"), "--passphrase-file", &p("pass")]);
    // Every line is one JSON object.
    let mut seen = Vec::new();
    while seen.len() < 4 {
        let l = r.lines.recv_timeout(Duration::from_secs(20)).expect("receiver output");
        assert!(l.starts_with("{\"ts\":") && l.ends_with('}'), "{l}");
        seen.push(l);
    }
    let event = |e: &str| seen.iter().find(|l| l.contains(&format!("\"event\":\"{e}\""))).unwrap().clone();
    assert!(event("allow-list").contains("\"loaded\":1"));
    let id_line = event("identity");
    let hex = id_line.split("\"public_identity\":\"").nth(1).unwrap()[..64].to_string();
    let recv_id = PublicIdentity::from_hex(&hex).unwrap();
    event("listening");
    event("admin");
    let (ok, out) = run(&["health", &admin]);
    assert!(ok && out.contains("healthy"), "{out}");
    let s = Sender::new(Identity::from_seed(sender.seed_bytes()), recv_id, Policy::baseline());
    let mut paths: Vec<Box<dyn Path>> = vec![Box::new(TcpPath::new("a", addr.clone(), vec!["x".into()]))];
    assert!(s.send(b"hello service", &mut paths).unwrap().delivered);
    let line = r.wait_for("\"event\":\"delivered\"");
    assert!(line.starts_with("{\"ts\":") && line.ends_with('}'), "{line}");
    assert!(line.contains("\"n\":1,\"bytes\":13,\"sha256\":\""), "{line}");
    let saved = r.wait_for("\"event\":\"saved\"");
    let name = saved.split("\"file\":\"").nth(1).unwrap().split('"').next().unwrap().to_string();
    assert!(name.starts_with("payload-") && name.contains("-000001-") && name.ends_with(".bin"), "{name}");
    assert_eq!(std::fs::read(d.join("inbox").join(&name)).unwrap(), b"hello service");
    drop(r);
    // Once the receiver is gone the health check fails.
    let (ok, out) = run(&["health", &admin, "--timeout-secs", "1"]);
    assert!(!ok && out.contains("cannot connect"), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn recv_flags_keep_text_logs() {
    let d = tmp();
    let p = |n: &str| d.join(n).to_str().unwrap().to_string();
    let (ok, out) = run(&["keygen", &p("recv.key")]);
    assert!(ok, "{out}");
    let addr = format!("127.0.0.1:{}", free_port());
    let r = Proc::spawn(&["recv", "--identity", &p("recv.key"), "--listen", &addr, "--allow-any"]);
    let l = r.wait_for("listening");
    let (ts, rest) = l.split_once(' ').unwrap();
    ts.parse::<u64>().unwrap();
    assert_eq!(rest, format!("listening {addr}"));
    let (ok, out) = run(&["recv", "--identity", &p("recv.key"), "--allow-any", "--log-format", "yaml"]);
    assert!(!ok && out.contains("text or json"), "{out}");
    let _ = std::fs::remove_dir_all(&d);
}
