//! Running the receiver as a service (deployment packaging, stage 2).
//!
//! Three pieces, all used by `pathguard recv`:
//!
//! * [`RecvFile`]: the receiver's TOML configuration file (`recv --config FILE`). It holds every `recv`
//!   option and every receiver limit, and is checked against the same ceilings as the library
//!   ([`ReceiverConfig::validate`]).
//! * [`Logger`]: one log line per event, either the existing text form (`<unix secs> <event> <message>`)
//!   or one JSON object per line.
//! * [`serve_admin`]: a small HTTP listener, meant for a local port, with `GET /metrics` (Prometheus text
//!   format) and `GET /healthz`.
//!
//! None of this changes the protocol. See `docs/DEPLOYMENT.md`.

use crate::receiver::{Receiver, ReceiverConfig};
use crate::transport::{ServeConfig, ServeCounters};
use serde::Deserialize;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path as FsPath, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Largest configuration file accepted, in bytes.
pub const MAX_CONFIG_BYTES: u64 = 64 * 1024;

/// The receiver's configuration file. Unknown keys are an error, so a typo cannot silently fall back
/// to a default. Relative paths are taken relative to the directory of the configuration file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RecvFile {
    /// Identity file (plain or encrypted). Required.
    pub identity: Option<PathBuf>,
    /// File holding the passphrase of an encrypted identity file.
    pub passphrase_file: Option<PathBuf>,
    /// Address to listen on. Default `127.0.0.1:9100`.
    pub listen: Option<String>,
    /// Allow-list file, re-read on SIGHUP.
    pub allow_file: Option<PathBuf>,
    /// Sender identities allowed (64 hex characters each).
    pub allow_senders: Vec<String>,
    /// Accept any sender that completes a signed handshake.
    pub allow_any: bool,
    /// Directory where delivered payloads are written (`payload-<n>.bin`).
    pub save_dir: Option<PathBuf>,
    /// `text` (default) or `json`.
    pub log_format: Option<String>,
    /// Log the receiver counters every this many seconds (0 or absent: never).
    pub stats_secs: u64,
    /// Metrics and health listener.
    pub admin: AdminFile,
    /// Receiver and transport limits; absent fields keep their defaults.
    pub limits: LimitsFile,
}

/// The `[admin]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AdminFile {
    /// Address for `GET /metrics` and `GET /healthz`. Absent: no admin listener.
    pub listen: Option<String>,
}

/// The `[limits]` table: every field of [`ReceiverConfig`] and the tunable fields of [`ServeConfig`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[allow(missing_docs)]
pub struct LimitsFile {
    pub max_clock_skew_secs: Option<u64>,
    pub session_ttl_secs: Option<u64>,
    pub max_sessions: Option<usize>,
    pub max_sessions_per_sender: Option<usize>,
    pub handshake_window_secs: Option<u64>,
    pub max_handshakes_per_window: Option<u32>,
    pub max_handshakes_per_pair: Option<u32>,
    pub known_good_ttl_secs: Option<u64>,
    pub known_good_capacity: Option<usize>,
    pub replay_cache_capacity: Option<usize>,
    pub max_payload_bytes: Option<usize>,
    pub max_payloads_per_session: Option<usize>,
    pub max_probes_per_session: Option<usize>,
    pub max_delivered_items: Option<usize>,
    pub max_delivered_bytes: Option<usize>,
    pub min_version: Option<u8>,
    /// Hellos per source group per window before the transport answers `Busy` (0 disables).
    pub per_ip_hellos: Option<u32>,
    /// Length of the per-source window, in seconds.
    pub per_ip_window_secs: Option<u64>,
    /// Connections served at once.
    pub max_connections: Option<usize>,
    /// Idle read timeout per connection, in seconds.
    pub read_timeout_secs: Option<u64>,
}

/// Hard ceiling for `max_connections` (each connection may hold one frame of about 263 KiB).
pub const MAX_CONNECTIONS_CEILING: usize = 4096;

impl LimitsFile {
    /// Apply to the defaults and check the result. Errors name the offending key.
    pub fn apply(&self) -> Result<(ReceiverConfig, ServeConfig), String> {
        let mut r = ReceiverConfig::default();
        macro_rules! set {
            ($($f:ident),*) => { $( if let Some(v) = self.$f { r.$f = v; } )* };
        }
        set!(
            max_clock_skew_secs,
            session_ttl_secs,
            max_sessions,
            max_sessions_per_sender,
            handshake_window_secs,
            max_handshakes_per_window,
            max_handshakes_per_pair,
            known_good_ttl_secs,
            known_good_capacity,
            replay_cache_capacity,
            max_payload_bytes,
            max_payloads_per_session,
            max_probes_per_session,
            max_delivered_items,
            max_delivered_bytes,
            min_version
        );
        r.validate().map_err(|e| e.to_string())?;
        let mut s = ServeConfig::default();
        if let Some(v) = self.per_ip_hellos {
            s.per_ip_hellos_per_window = v;
        }
        if let Some(v) = self.per_ip_window_secs {
            if v == 0 || v > 3_600 {
                return Err("limits.per_ip_window_secs must be 1..=3600".into());
            }
            s.per_ip_window = Duration::from_secs(v);
        }
        if let Some(v) = self.max_connections {
            if v == 0 || v > MAX_CONNECTIONS_CEILING {
                return Err(format!("limits.max_connections must be 1..={MAX_CONNECTIONS_CEILING}"));
            }
            s.max_connections = v;
        }
        if let Some(v) = self.read_timeout_secs {
            if v == 0 || v > 300 {
                return Err("limits.read_timeout_secs must be 1..=300".into());
            }
            s.read_timeout = Duration::from_secs(v);
        }
        Ok((r, s))
    }
}

impl RecvFile {
    /// Parse a configuration file's text. `base` is the directory relative paths are taken from.
    pub fn parse(text: &str, base: &FsPath) -> Result<Self, String> {
        let mut f: RecvFile = toml::from_str(text).map_err(|e| e.to_string())?;
        for p in [&mut f.identity, &mut f.passphrase_file, &mut f.allow_file, &mut f.save_dir].into_iter().flatten() {
            if p.is_relative() {
                *p = base.join(&*p);
            }
        }
        if f.identity.is_none() {
            return Err("`identity` is required".into());
        }
        LogFormat::parse(f.log_format.as_deref().unwrap_or("text"))?;
        f.limits.apply()?;
        let modes =
            usize::from(f.allow_file.is_some()) + usize::from(!f.allow_senders.is_empty()) + usize::from(f.allow_any);
        if modes != 1 {
            return Err("choose exactly one of `allow_file`, `allow_senders`, `allow_any = true`".into());
        }
        Ok(f)
    }

    /// Read and parse a configuration file.
    pub fn load(path: &FsPath) -> Result<Self, String> {
        let meta = std::fs::metadata(path).map_err(|e| format!("cannot read config '{}': {e}", path.display()))?;
        if meta.len() > MAX_CONFIG_BYTES {
            return Err(format!("config '{}' is larger than {MAX_CONFIG_BYTES} bytes", path.display()));
        }
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("cannot read config '{}': {e}", path.display()))?;
        let base = path.parent().unwrap_or(FsPath::new("."));
        Self::parse(&text, base).map_err(|e| format!("config '{}': {e}", path.display()))
    }
}

/// Write a delivered payload into `dir` as `payload-<unix secs, 10 digits>-<n, 6 digits>-<first 16 hex of its
/// SHA-256>.bin` and return the file name. The data goes to a temporary file first and is renamed into place,
/// so a reader never sees a partial file; an existing file is never overwritten (the delivery counter starts
/// at 1 again after a restart, the time and hash keep names apart). Files are created with mode 0600.
pub fn save_payload(dir: &FsPath, unix_secs: u64, n: u64, sha256_hex: &str, payload: &[u8]) -> std::io::Result<String> {
    use std::fs::OpenOptions;
    let short = sha256_hex.get(..16).unwrap_or(sha256_hex);
    let name = format!("payload-{unix_secs:010}-{n:06}-{short}.bin");
    let tmp = dir.join(format!(".{name}.tmp"));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&tmp)?;
    let written = f.write_all(payload).and_then(|_| f.sync_all());
    drop(f);
    let finish = written.and_then(|_| {
        let dest = dir.join(&name);
        if dest.exists() {
            return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, format!("{name} exists")));
        }
        std::fs::rename(&tmp, &dest)
    });
    if let Err(e) = finish {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(name)
}

/// Log line format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogFormat {
    /// `<unix secs> <event> <message>`, as `recv` has always printed.
    #[default]
    Text,
    /// One JSON object per line: `ts`, `event`, `msg` and the event's fields.
    Json,
}

impl LogFormat {
    /// Parse `text` or `json`.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "text" => Ok(Self::Text),
            "json" => Ok(Self::Json),
            other => Err(format!("log format must be text or json, got '{other}'")),
        }
    }
}

/// A field value in a structured log line.
#[derive(Debug, Clone)]
pub enum Field {
    /// A string (JSON-escaped in JSON lines).
    Str(String),
    /// A whole number.
    Num(u64),
}

impl From<&str> for Field {
    fn from(s: &str) -> Self {
        Field::Str(s.to_string())
    }
}
impl From<String> for Field {
    fn from(s: String) -> Self {
        Field::Str(s)
    }
}
impl From<u64> for Field {
    fn from(n: u64) -> Self {
        Field::Num(n)
    }
}
impl From<usize> for Field {
    fn from(n: usize) -> Self {
        Field::Num(n as u64)
    }
}

/// Escape a string for a JSON string literal (without the quotes).
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Writes log lines to standard output, one per event, flushed at once.
#[derive(Debug, Clone, Copy, Default)]
pub struct Logger {
    /// Line format.
    pub format: LogFormat,
}

impl Logger {
    /// Render one event. `msg` is the human-readable text (the whole text line after the event name);
    /// `fields` are machine-readable values for JSON lines.
    pub fn render(&self, ts: u64, event: &str, msg: &str, fields: &[(&str, Field)]) -> String {
        match self.format {
            LogFormat::Text => format!("{ts} {event} {msg}"),
            LogFormat::Json => {
                let mut s =
                    format!("{{\"ts\":{ts},\"event\":\"{}\",\"msg\":\"{}\"", json_escape(event), json_escape(msg));
                for (k, v) in fields {
                    match v {
                        Field::Str(x) => s.push_str(&format!(",\"{}\":\"{}\"", json_escape(k), json_escape(x))),
                        Field::Num(n) => s.push_str(&format!(",\"{}\":{n}", json_escape(k))),
                    }
                }
                s.push('}');
                s
            }
        }
    }

    /// Print one event to standard output.
    pub fn event(&self, event: &str, msg: &str, fields: &[(&str, Field)]) {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let line = self.render(ts, event, msg, fields);
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}

/// Render the receiver's counters in the Prometheus text exposition format (version 0.0.4).
pub fn render_metrics(receiver: &Receiver, counters: &ServeCounters, uptime: Duration) -> String {
    let st = receiver.stats();
    let mut m = String::new();
    fn put(m: &mut String, name: &str, kind: &str, help: &str, value: u64) {
        m.push_str(&format!(
            "# HELP pathguard_{name} {help}\n# TYPE pathguard_{name} {kind}\npathguard_{name} {value}\n"
        ));
    }
    put(&mut m, "uptime_seconds", "gauge", "Seconds since the receiver started.", uptime.as_secs());
    put(&mut m, "sessions", "gauge", "Live sessions.", receiver.session_count() as u64);
    put(
        &mut m,
        "delivered_waiting",
        "gauge",
        "Delivered payloads not yet handed to the application.",
        receiver.delivered_len() as u64,
    );
    put(
        &mut m,
        "replay_cache_entries",
        "gauge",
        "Hellos held in the replay cache.",
        receiver.replay_cache_len() as u64,
    );
    let c = |a: &std::sync::atomic::AtomicU64| a.load(Ordering::Relaxed);
    put(
        &mut m,
        "connections_accepted_total",
        "counter",
        "TCP connections accepted.",
        c(&counters.connections_accepted),
    );
    put(
        &mut m,
        "connections_refused_total",
        "counter",
        "TCP connections dropped at the connection cap.",
        c(&counters.connections_refused),
    );
    put(
        &mut m,
        "hellos_busy_per_source_total",
        "counter",
        "Hellos answered Busy by the per-source limit.",
        c(&counters.hellos_busy_per_source),
    );
    put(&mut m, "payloads_delivered_total", "counter", "Payloads delivered.", c(&counters.payloads_delivered));
    put(
        &mut m,
        "payload_bytes_delivered_total",
        "counter",
        "Payload bytes delivered.",
        c(&counters.payload_bytes_delivered),
    );
    let rejects = [
        ("unauthorized", st.rejected_unauthorized),
        ("version", st.rejected_version),
        ("downgrade", st.rejected_downgrade),
        ("stale", st.rejected_stale),
        ("replayed_hello", st.rejected_replayed_hello),
        ("bad_signature", st.rejected_bad_signature),
        ("rate_limited", st.rejected_rate_limited),
        ("capacity", st.rejected_capacity),
    ];
    m.push_str("# HELP pathguard_hellos_rejected_total Hellos refused by the receiver, by reason.\n");
    m.push_str("# TYPE pathguard_hellos_rejected_total counter\n");
    for (reason, v) in rejects {
        m.push_str(&format!("pathguard_hellos_rejected_total{{reason=\"{reason}\"}} {v}\n"));
    }
    put(
        &mut m,
        "hellos_admitted_known_good_total",
        "counter",
        "Hellos admitted past the global cap as known-good pairs.",
        st.admitted_known_good,
    );
    put(&mut m, "sessions_expired_total", "counter", "Sessions reclaimed after their lifetime.", st.sessions_expired);
    m.push_str("# HELP pathguard_version_info Build version.\n# TYPE pathguard_version_info gauge\n");
    m.push_str(&format!("pathguard_version_info{{version=\"{}\"}} 1\n", env!("CARGO_PKG_VERSION")));
    m
}

/// Whole-request deadline on the admin listener.
pub const ADMIN_DEADLINE: Duration = Duration::from_secs(2);
/// Admin connections served at once; further ones are closed at once.
pub const ADMIN_MAX_CONNECTIONS: usize = 8;
/// Largest admin request head read.
const ADMIN_MAX_HEAD: usize = 4096;
/// How long `/healthz` waits for the receiver lock before it reports unhealthy.
pub const HEALTH_LOCK_WAIT: Duration = Duration::from_secs(1);

fn http(status: &str, ctype: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

/// Try to take the receiver lock for up to `wait`. `None` means the receiver did not answer in time.
fn lock_within(receiver: &Mutex<Receiver>, wait: Duration) -> Option<std::sync::MutexGuard<'_, Receiver>> {
    let until = Instant::now() + wait;
    loop {
        match receiver.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => {
                if Instant::now() >= until {
                    return None;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

/// Answer one admin request. Only `GET /metrics` and `GET /healthz` (and `HEAD` of both) are served.
pub fn admin_response(raw: &[u8], receiver: &Mutex<Receiver>, counters: &ServeCounters, started: Instant) -> Vec<u8> {
    let line = raw.split(|b| *b == b'\n').next().unwrap_or(&[]);
    let line = String::from_utf8_lossy(line);
    let mut parts = line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    if method != "GET" && method != "HEAD" {
        return http("405 Method Not Allowed", "text/plain", "method not allowed\n");
    }
    let path = target.split('?').next().unwrap_or("");
    let resp = match path {
        "/healthz" => match lock_within(receiver, HEALTH_LOCK_WAIT) {
            Some(_) => http("200 OK", "text/plain", "ok\n"),
            None => http("503 Service Unavailable", "text/plain", "receiver busy\n"),
        },
        "/metrics" => match lock_within(receiver, HEALTH_LOCK_WAIT) {
            Some(g) => {
                let body = render_metrics(&g, counters, started.elapsed());
                drop(g);
                http("200 OK", "text/plain; version=0.0.4", &body)
            }
            None => http("503 Service Unavailable", "text/plain", "receiver busy\n"),
        },
        _ => http("404 Not Found", "text/plain", "not found\n"),
    };
    if method == "HEAD" {
        let end = resp.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4).unwrap_or(resp.len());
        return resp[..end].to_vec();
    }
    resp
}

fn admin_one(mut stream: TcpStream, receiver: &Mutex<Receiver>, counters: &ServeCounters, started: Instant) {
    let _ = stream.set_write_timeout(Some(ADMIN_DEADLINE));
    let t0 = Instant::now();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() <= ADMIN_MAX_HEAD {
        let left = ADMIN_DEADLINE.saturating_sub(t0.elapsed());
        if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
            return;
        }
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    let _ = stream.write_all(&admin_response(&buf, receiver, counters, started));
}

/// Serve `/metrics` and `/healthz` on `listener` until `stop` is set. Meant for a loopback or otherwise
/// private address: the answers hold counts only, no keys or payloads, but the listener has no
/// authentication. At most [`ADMIN_MAX_CONNECTIONS`] at once, [`ADMIN_DEADLINE`] per request.
pub fn serve_admin(
    listener: TcpListener,
    receiver: Arc<Mutex<Receiver>>,
    counters: Arc<ServeCounters>,
    stop: Arc<AtomicBool>,
) -> std::io::Result<()> {
    let started = Instant::now();
    let active = Arc::new(AtomicUsize::new(0));
    crate::transport::accept_until(&listener, &stop, |stream, _peer| {
        if active.load(Ordering::SeqCst) >= ADMIN_MAX_CONNECTIONS {
            return;
        }
        active.fetch_add(1, Ordering::SeqCst);
        let (receiver, counters, active) = (receiver.clone(), counters.clone(), active.clone());
        std::thread::spawn(move || {
            admin_one(stream, &receiver, &counters, started);
            active.fetch_sub(1, Ordering::SeqCst);
        });
    })
}

/// `GET /healthz` against an admin listener at `addr`. `Ok(())` on HTTP 200.
pub fn check_health(addr: &str, timeout: Duration) -> Result<(), String> {
    use std::net::ToSocketAddrs;
    let target = addr
        .to_socket_addrs()
        .map_err(|e| format!("bad address '{addr}': {e}"))?
        .next()
        .ok_or_else(|| format!("bad address '{addr}'"))?;
    let mut s = TcpStream::connect_timeout(&target, timeout).map_err(|e| format!("cannot connect to {addr}: {e}"))?;
    let _ = s.set_read_timeout(Some(timeout));
    let _ = s.set_write_timeout(Some(timeout));
    s.write_all(b"GET /healthz HTTP/1.1\r\nHost: pathguard\r\nConnection: close\r\n\r\n").map_err(|e| e.to_string())?;
    let mut resp = Vec::new();
    let _ = s.take(4096).read_to_end(&mut resp);
    let first = String::from_utf8_lossy(resp.split(|b| *b == b'\n').next().unwrap_or(&[])).trim().to_string();
    if first.starts_with("HTTP/1.1 200") {
        Ok(())
    } else if first.is_empty() {
        Err(format!("no answer from {addr}"))
    } else {
        Err(format!("unhealthy: {first}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_payloads_are_never_overwritten() {
        let d = std::env::temp_dir().join(format!("pg-save-{}", crate::util::hex(&crate::util::random::<6>())));
        std::fs::create_dir_all(&d).unwrap();
        let sha = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let a = save_payload(&d, 1_700_000_000, 1, sha, b"first").unwrap();
        assert_eq!(a, "payload-1700000000-000001-0123456789abcdef.bin");
        assert!(save_payload(&d, 1_700_000_000, 1, sha, b"second").is_err());
        assert_eq!(std::fs::read(d.join(&a)).unwrap(), b"first");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(d.join(&a)).unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "no temporary file left behind");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn json_escape_controls() {
        assert_eq!(json_escape("a\"b\\c\n\u{1}"), "a\\\"b\\\\c\\n\\u0001");
    }

    #[test]
    fn text_lines_unchanged() {
        let l = Logger { format: LogFormat::Text };
        assert_eq!(
            l.render(7, "delivered", "n=1 bytes=2 sha256=ab", &[("n", 1u64.into())]),
            "7 delivered n=1 bytes=2 sha256=ab"
        );
    }

    #[test]
    fn json_lines() {
        let l = Logger { format: LogFormat::Json };
        let s = l.render(7, "delivered", "n=1", &[("n", 1u64.into()), ("sha256", "ab".into())]);
        assert_eq!(s, r#"{"ts":7,"event":"delivered","msg":"n=1","n":1,"sha256":"ab"}"#);
    }
}
