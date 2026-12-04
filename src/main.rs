//! `pathguard` command line: scenario demos, the scenario matrix, key generation
//! and policy presets.

use pathguard::canary_service::{CanaryService, ServiceConfig};
use pathguard::clock::{Clock, SystemClock};
use pathguard::detect::FindingKind;
use pathguard::relay::{self, RelayMode, RelayStats};
use pathguard::sender::SendError;
use pathguard::sim;
use pathguard::transport::{self, ServeConfig, TcpPath};
use pathguard::util;
use pathguard::{Identity, Path, Policy, PublicIdentity, Receiver, ReceiverConfig, Sender};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

const HELP: &str = "pathguard: decoy-assisted authenticated transmission (research prototype)

USAGE:
    pathguard <COMMAND> [OPTIONS]

COMMANDS:
    demo [--scenario NAME] [--policy NAME|FILE]   Run one simulated scenario and print the audit trail
    scenarios                                     List built-in scenarios
    matrix                                        Run every scenario under baseline, balanced and paranoid
    policy [baseline|balanced|paranoid]           Print a policy preset as TOML
    keygen <FILE>                                 Create a hybrid Ed25519 + ML-DSA-65 identity (seed written to FILE, mode 0600)
    canary-keygen <FILE>                          Create the shared reporting key for a canary service (mode 0600)
    canary-serve --listen ADDR --key-file FILE [--previous-key-file FILE ...] [--state-dir DIR]
                 [--log-source] [--ttl SECS]
                                                  Run the canary listener (bait URLs at /c/<token>)
    recv --identity FILE --listen ADDR (--allow-sender HEX ... | --allow-any) [--save-dir DIR] [--stats-secs N]
         [--max-handshakes N] [--handshake-window-secs S] [--per-ip-hellos N]
         [--max-handshakes-per-pair N] [--known-good-ttl-secs S]
                                                  Run a receiver on TCP. Prints its public identity at startup
    send --receiver HEX --path NAME=ADDR[@HOP,HOP] ... (--message TEXT | --file FILE)
         [--identity FILE] [--policy NAME|FILE] [--reply-window-ms N] [--bind ADDR]
         [--canary ADDR --canary-key FILE [--bait-base URL] [--late-poll-secs S]]
                                                  Verify the paths, then send. Exit 0 delivered, 3 withheld,
                                                  4 unconfirmed, 5 handshake failed, 6 receiver busy, 2 usage error.
                                                  --canary watches tokens through a canary service; --late-poll-secs
                                                  keeps polling after the send (until the first touch) and
                                                  prints LATE lines
    relay --listen ADDR --upstream ADDR [--mode MODE]
                                                  TEST TOOL: hostile or faulty on-path node. MODE is one of
                                                  transparent, tamper-payload, tamper-probe, forge-reply,
                                                  replay-probe-reply, drop-probes:PCT, duplicate-reply, delay:MS
    flood --target ADDR --recipient HEX [--rate N] [--secs S] [--sources FIRST-LAST] [--claim-identity FILE]
          [--stop-file FILE]
                                                  TEST TOOL: send unsigned hellos to measure rate-limit behaviour
    version                                       Print the version
    help                                          Print this help

This is an unaudited research prototype. Do not use it to protect real secrets.
";

fn load_policy(spec: &str) -> Result<Policy, String> {
    if let Some(p) = Policy::preset(spec) {
        return Ok(p);
    }
    let text = std::fs::read_to_string(spec).map_err(|e| format!("cannot read policy '{spec}': {e}"))?;
    Policy::from_toml_str(&text).map_err(|e| e.to_string())
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

fn cmd_demo(args: &[String]) -> Result<(), String> {
    let name = flag(args, "--scenario").unwrap_or_else(|| "honest".into());
    let policy = load_policy(&flag(args, "--policy").unwrap_or_else(|| "balanced".into()))?;
    let scn = sim::scenarios()
        .into_iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("unknown scenario '{name}' (see `pathguard scenarios`)"))?;
    println!("scenario: {} ({})", scn.name, scn.description);
    let o = sim::run(&scn, &policy);
    println!(
        "result:   {} (receiver got payload: {}, plaintext visible on path: {})",
        o.status, o.delivered, o.plaintext_leaked
    );
    if let Some(r) = &o.report {
        println!("{}", r.render());
    }
    Ok(())
}

fn cmd_matrix() {
    let outcomes = sim::matrix();
    let names = ["baseline", "balanced", "paranoid"];
    println!("{:<24} {:<14} {:<14} {:<14}", "scenario", names[0], names[1], names[2]);
    println!("{}", "-".repeat(68));
    let mut leaked = false;
    for scn in sim::scenarios() {
        let mut cells = Vec::new();
        for n in names {
            let o = outcomes.iter().find(|o| o.scenario == scn.name && o.policy == n).expect("matrix is complete");
            leaked |= o.plaintext_leaked;
            let alerts = o.report.as_ref().map_or(0, |r| r.alerts());
            let mut c = o.status.to_string();
            if o.attempts > 1 {
                c.push_str(&format!(" x{}", o.attempts));
            }
            if o.status == "delivered" && alerts > 0 {
                c.push('*');
            }
            cells.push(c);
        }
        println!("{:<24} {:<14} {:<14} {:<14}", scn.name, cells[0], cells[1], cells[2]);
    }
    println!();
    println!("xN = succeeded or ended after N attempts (fresh handshake and keys each time)");
    println!("*  = delivered, but security findings were recorded (alerts raised); path-quality notes do not count");
    println!("payload plaintext ever visible to an on-path observer: {leaked}");
}

fn cmd_keygen(args: &[String]) -> Result<(), String> {
    let file = args.first().ok_or("usage: pathguard keygen <FILE>")?;
    let id = Identity::generate();
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(file).map_err(|e| format!("cannot create '{file}': {e}"))?;
    writeln!(f, "{}", util::hex(&id.seed_bytes())).map_err(|e| e.to_string())?;
    let public = id.public();
    println!("public identity: {} (hash of the Ed25519 and ML-DSA-65 public keys)", public.to_hex());
    println!("fingerprint:     {}", public.fingerprint());
    println!("secret seed written to {file} (keep it private)");
    Ok(())
}

fn write_secret_file(file: &str, secret_hex: &str) -> Result<(), String> {
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(file).map_err(|e| format!("cannot create '{file}': {e}"))?;
    writeln!(f, "{secret_hex}").map_err(|e| e.to_string())
}

fn cmd_canary_keygen(args: &[String]) -> Result<(), String> {
    let file = args.first().ok_or("usage: pathguard canary-keygen <FILE>")?;
    write_secret_file(file, &util::hex(&util::random::<32>()))?;
    println!("reporting key written to {file}. Share it only with the canary service and the senders it serves.");
    Ok(())
}

fn cmd_canary_serve(args: &[String]) -> Result<(), String> {
    let listen = flag(args, "--listen").unwrap_or_else(|| "127.0.0.1:8099".into());
    let key_file = flag(args, "--key-file").ok_or("--key-file is required")?;
    let read_key = |f: &str| -> Result<[u8; 32], String> {
        let hex = std::fs::read_to_string(f).map_err(|e| format!("cannot read '{f}': {e}"))?;
        util::from_hex::<32>(hex.trim()).ok_or_else(|| format!("key file '{f}' must contain 64 hex characters"))
    };
    let mut cfg = ServiceConfig::new(read_key(&key_file)?);
    for f in flags(args, "--previous-key-file") {
        cfg.previous_keys.push(read_key(&f)?);
    }
    if cfg.previous_keys.len() >= pathguard::canary_service::MAX_KEYS {
        return Err(format!("at most {} previous keys", pathguard::canary_service::MAX_KEYS - 1));
    }
    cfg.log_source = args.iter().any(|a| a == "--log-source");
    if let Some(ttl) = flag(args, "--ttl") {
        cfg.event_ttl_secs = ttl.parse().map_err(|_| "--ttl must be a number of seconds")?;
    }
    let listener = std::net::TcpListener::bind(&listen).map_err(|e| format!("cannot listen on {listen}: {e}"))?;
    println!("canary service listening on {listen} (source logging: {})", cfg.log_source);
    let clock = std::sync::Arc::new(SystemClock);
    let svc = match flag(args, "--state-dir") {
        Some(dir) => {
            let svc = CanaryService::with_state_dir(cfg, clock, std::path::Path::new(&dir))
                .map_err(|e| format!("state directory '{dir}': {e}"))?;
            let st = svc.stats();
            println!(
                "state directory {dir}: restored {} records, skipped {} damaged",
                st.journal_restored, st.journal_bad_records
            );
            svc
        }
        None => CanaryService::new(cfg, clock),
    };
    let svc = std::sync::Arc::new(svc);
    svc.serve(listener, std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))).map_err(|e| e.to_string())
}

fn flags(args: &[String], name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            if let Some(v) = args.get(i + 1) {
                out.push(v.clone());
            }
            i += 1;
        }
        i += 1;
    }
    out
}

fn load_identity(file: &str) -> Result<Identity, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("cannot read identity '{file}': {e}"))?;
    let text = text.trim();
    if text.len() == 64 {
        return Err(format!(
            "identity '{file}' is an Ed25519-only identity from before protocol version 2; create a hybrid one with `pathguard keygen`"
        ));
    }
    let seed = util::from_hex::<64>(text).ok_or("identity file must contain 128 hex characters (hybrid seed)")?;
    Ok(Identity::from_seed(seed))
}

fn log_line(kind: &str, msg: &str) {
    println!("{} {kind} {msg}", SystemClock.unix_secs());
    let _ = std::io::stdout().flush();
}

fn cmd_recv(args: &[String]) -> Result<(), String> {
    let id_file = flag(args, "--identity").ok_or("--identity is required (create one with `pathguard keygen FILE`)")?;
    let listen = flag(args, "--listen").unwrap_or_else(|| "127.0.0.1:9100".into());
    let mut cfg = ReceiverConfig::default();
    if let Some(n) = flag(args, "--max-handshakes") {
        cfg.max_handshakes_per_window = n.parse().map_err(|_| "--max-handshakes must be a number")?;
    }
    if let Some(n) = flag(args, "--max-handshakes-per-pair") {
        cfg.max_handshakes_per_pair = n.parse().map_err(|_| "--max-handshakes-per-pair must be a number")?;
    }
    if let Some(n) = flag(args, "--known-good-ttl-secs") {
        cfg.known_good_ttl_secs = n.parse().map_err(|_| "--known-good-ttl-secs must be a number (0 disables)")?;
    }
    if let Some(n) = flag(args, "--handshake-window-secs") {
        cfg.handshake_window_secs = n.parse().map_err(|_| "--handshake-window-secs must be a number")?;
    }
    let mut serve_cfg = ServeConfig::default();
    if let Some(n) = flag(args, "--per-ip-hellos") {
        serve_cfg.per_ip_hellos_per_window = n.parse().map_err(|_| "--per-ip-hellos must be a number (0 disables)")?;
    }
    let mut receiver = Receiver::new(load_identity(&id_file)?).with_config(cfg).map_err(|e| e.to_string())?;
    let allowed = flags(args, "--allow-sender");
    if args.iter().any(|a| a == "--allow-any") {
        receiver.allow_any_authenticated_sender();
    } else if allowed.is_empty() {
        return Err("choose who may send: --allow-sender HEX (repeatable) or --allow-any".into());
    }
    for hex in &allowed {
        receiver.allow_sender(PublicIdentity::from_hex(hex).ok_or_else(|| format!("bad sender key '{hex}'"))?);
    }
    let public = receiver.public();
    let save_dir = flag(args, "--save-dir");
    if let Some(d) = &save_dir {
        std::fs::create_dir_all(d).map_err(|e| format!("cannot create '{d}': {e}"))?;
    }
    let listener = std::net::TcpListener::bind(&listen).map_err(|e| format!("cannot listen on {listen}: {e}"))?;
    println!("public identity: {} (hash of the Ed25519 and ML-DSA-65 public keys)", public.to_hex());
    println!("fingerprint:     {}", public.fingerprint());
    log_line("listening", &listen);
    let receiver = Arc::new(Mutex::new(receiver));
    if let Some(secs) = flag(args, "--stats-secs").and_then(|s| s.parse::<u64>().ok()).filter(|s| *s > 0) {
        let r = receiver.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(secs));
            let g = r.lock().unwrap_or_else(|e| e.into_inner());
            log_line(
                "stats",
                &format!("sessions={} delivered_waiting={} {:?}", g.session_count(), g.delivered_len(), g.stats()),
            );
        });
    }
    let counter = std::sync::atomic::AtomicU64::new(0);
    transport::serve(receiver, listener, Arc::new(AtomicBool::new(false)), serve_cfg, move |payload| {
        let n = counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        let digest = util::hex(&Sha256::digest(&payload));
        log_line("delivered", &format!("n={n} bytes={} sha256={digest}", payload.len()));
        if let Some(d) = &save_dir {
            let _ = std::fs::write(format!("{d}/payload-{n}.bin"), &payload);
        }
    })
    .map_err(|e| e.to_string())
}

fn cmd_send(args: &[String]) -> Result<ExitCode, String> {
    let receiver_hex = flag(args, "--receiver").ok_or("--receiver HEX is required (printed by `pathguard recv`)")?;
    let receiver = PublicIdentity::from_hex(&receiver_hex).ok_or("--receiver must be 64 hex characters")?;
    let identity = match flag(args, "--identity") {
        Some(f) => load_identity(&f)?,
        None => Identity::generate(),
    };
    let policy = load_policy(&flag(args, "--policy").unwrap_or_else(|| "balanced".into()))?;
    let payload = match (flag(args, "--message"), flag(args, "--file")) {
        (Some(m), None) => m.into_bytes(),
        (None, Some(f)) => std::fs::read(&f).map_err(|e| format!("cannot read '{f}': {e}"))?,
        _ => return Err("give exactly one of --message TEXT or --file FILE".into()),
    };
    let window = flag(args, "--reply-window-ms").and_then(|s| s.parse::<u64>().ok());
    let bind: Option<std::net::IpAddr> = match flag(args, "--bind") {
        Some(b) => Some(b.parse().map_err(|_| format!("--bind '{b}' must be an IP address"))?),
        None => None,
    };
    let mut paths: Vec<Box<dyn Path>> = Vec::new();
    for spec in flags(args, "--path") {
        let (name, rest) =
            spec.split_once('=').ok_or_else(|| format!("--path '{spec}' must look like NAME=ADDR[@HOP,HOP]"))?;
        let (addr, hops) = match rest.split_once('@') {
            Some((a, h)) => (a, h.split(',').filter(|s| !s.is_empty()).map(String::from).collect()),
            None => (rest, Vec::new()),
        };
        let mut p = TcpPath::new(name, addr, hops);
        if let Some(b) = bind {
            p = p.with_bind(b);
        }
        if let Some(ms) = window {
            p = p.with_extra_reply_window(std::time::Duration::from_millis(ms));
        }
        paths.push(Box::new(p));
    }
    if paths.is_empty() {
        return Err("give at least one --path NAME=ADDR".into());
    }
    let mut sender = Sender::new(identity, receiver, policy);
    let canary_addr = flag(args, "--canary");
    if let Some(addr) = &canary_addr {
        let key_file = flag(args, "--canary-key").ok_or("--canary needs --canary-key FILE")?;
        let key_hex = std::fs::read_to_string(&key_file).map_err(|e| format!("cannot read '{key_file}': {e}"))?;
        let key = util::from_hex::<32>(key_hex.trim()).ok_or("canary key file must contain 64 hex characters")?;
        let remote = pathguard::canary_service::RemoteCanary::new(addr.clone(), key, Arc::new(SystemClock));
        sender = sender.with_canary_source(Arc::new(remote));
    }
    if let Some(base) = flag(args, "--bait-base") {
        sender = sender.with_bait_base_url(base);
    }
    let late_secs: u64 = match flag(args, "--late-poll-secs") {
        Some(v) if canary_addr.is_some() => v.parse().map_err(|_| "--late-poll-secs must be a number")?,
        Some(_) => return Err("--late-poll-secs needs --canary".into()),
        None => 0,
    };
    let (status, code, report) = match sender.send(&payload, &mut paths) {
        Ok(r) => ("delivered", 0u8, Some(r)),
        Err(SendError::Policy(m)) => return Err(m),
        Err(e @ SendError::Withheld(_)) => ("withheld", 3, e.report().cloned()),
        Err(e @ SendError::DeliveryUnconfirmed(_)) => ("unconfirmed", 4, e.report().cloned()),
        Err(e @ SendError::Handshake(_)) => ("handshake-failed", 5, e.report().cloned()),
        Err(e @ SendError::Busy(_)) => ("busy", 6, e.report().cloned()),
    };
    if let Some(r) = &report {
        println!("{}", r.render());
        // One machine-readable line per path for the bench (raw gap and connect samples, in probe order).
        for p in &r.paths {
            let join = |v: &[f64]| v.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(";");
            let opt = |o: Option<f64>| o.map(|x| format!("{x:.3}")).unwrap_or_else(|| "-".into());
            let split = r.findings.iter().any(|f| f.kind == FindingKind::TransportSplit && f.path == p.path);
            println!(
                "PATHSTAT path={} ok={} sent={} n={} connect={} gap={} spread={} threshold={} split={} gaps={} connects={}",
                p.path,
                p.probes_ok,
                p.probes_sent,
                p.gap_samples_ms.len(),
                opt(p.median_connect_ms),
                opt(p.median_gap_ms),
                opt(p.gap_spread_ms),
                opt(p.split_threshold_ms),
                u8::from(split),
                join(&p.gap_samples_ms),
                join(&p.connect_samples_ms)
            );
        }
        let count = |k: FindingKind| r.findings.iter().filter(|f| f.kind == k).count();
        println!(
            "RESULT status={status} attempts={} released={} delivered={} findings={} score={:.2} alerts={} quality={} canary={:?} canary_hits={} canary_fail={} tainted={} via={}",
            r.attempts,
            r.released,
            r.delivered,
            r.findings.len(),
            r.score,
            r.alerts(),
            r.quality_notes(),
            r.canary_status,
            count(FindingKind::CanaryTriggered),
            count(FindingKind::CanarySourceFailure),
            if r.tainted_paths.is_empty() { "-".to_string() } else { r.tainted_paths.join(",") },
            r.released_via.as_deref().unwrap_or("-")
        );
    } else {
        println!("RESULT status={status}");
    }
    // Canary touches after the send: poll every 500 ms until the first event (or the time is up), print each event
    // once with the local time it was seen.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(late_secs);
    while std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let now_ms =
            || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        match sender.collect_late_events() {
            Ok(events) => {
                let seen = !events.is_empty();
                for e in events {
                    println!(
                        "LATE unix_ms={} token={} label={} path={} source={}",
                        now_ms(),
                        e.token,
                        e.label,
                        e.path,
                        e.source
                    );
                }
                if seen {
                    break;
                }
            }
            Err(e) => println!("LATE-ERROR unix_ms={} {e}", now_ms()),
        }
        let _ = std::io::stdout().flush();
    }
    Ok(ExitCode::from(code))
}

fn cmd_flood(args: &[String]) -> Result<(), String> {
    let target = flag(args, "--target").ok_or("--target ADDR is required")?;
    let recipient = util::from_hex::<32>(&flag(args, "--recipient").ok_or("--recipient HEX is required")?)
        .ok_or("--recipient must be 64 hex characters")?;
    let rate = flag(args, "--rate").and_then(|s| s.parse::<u32>().ok()).unwrap_or(100);
    let secs = flag(args, "--secs").and_then(|s| s.parse::<u64>().ok()).unwrap_or(10);
    let mut opts = relay::FloodOptions::default();
    if let Some(range) = flag(args, "--sources") {
        opts.sources = parse_v4_range(&range).ok_or("--sources must be FIRST-LAST, two IPv4 addresses")?;
    }
    if let Some(file) = flag(args, "--stop-file") {
        opts.stop_file = Some(file.into());
    }
    if let Some(file) = flag(args, "--claim-identity") {
        opts.claim = Some(load_identity(&file)?.public_keys().to_bytes());
    }
    log_line(
        "flood",
        &format!(
            "target={target} rate={rate}/s secs={secs} sources={} claim={} (TEST TOOL)",
            opts.sources.len().max(1),
            opts.claim.is_some()
        ),
    );
    let r = relay::flood_with(&target, recipient, rate, secs, &opts);
    log_line(
        "flood-result",
        &format!("sent={} busy={} other_reject={} no_answer={}", r.sent, r.busy, r.other_reject, r.no_answer),
    );
    Ok(())
}

/// `FIRST-LAST`, both IPv4, at most 65 536 addresses.
fn parse_v4_range(s: &str) -> Option<Vec<std::net::IpAddr>> {
    let (a, b) = s.split_once('-')?;
    let (a, b): (std::net::Ipv4Addr, std::net::Ipv4Addr) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    let (a, b) = (u32::from(a), u32::from(b));
    if b < a || b - a >= 65_536 {
        return None;
    }
    Some((a..=b).map(|n| std::net::IpAddr::V4(n.into())).collect())
}

fn cmd_rtt(args: &[String]) -> Result<(), String> {
    let target = flag(args, "--target").ok_or("--target ADDR is required")?;
    let recipient = util::from_hex::<32>(&flag(args, "--recipient").ok_or("--recipient HEX is required")?)
        .ok_or("--recipient must be 64 hex characters")?;
    let n: u32 = flag(args, "--n").and_then(|v| v.parse().ok()).unwrap_or(200);
    let gap_ms: u64 = flag(args, "--gap-ms").and_then(|v| v.parse().ok()).unwrap_or(5);
    let stamp = args.iter().any(|a| a == "--stamp");
    let connect = args.iter().any(|a| a == "--connect");
    use std::io::Write as _;
    let stdout = std::io::stdout();
    relay::rtt_stream(&target, recipient, n, std::time::Duration::from_millis(gap_ms), |t, us, c| {
        let mut o = stdout.lock();
        let _ = match (stamp, connect) {
            (true, true) => writeln!(o, "{t} {us} {c}"),
            (true, false) => writeln!(o, "{t} {us}"),
            (false, true) => writeln!(o, "{us} {c}"),
            (false, false) => writeln!(o, "{us}"),
        };
        let _ = o.flush();
    });
    Ok(())
}

fn cmd_relay(args: &[String]) -> Result<(), String> {
    let listen = flag(args, "--listen").ok_or("--listen ADDR is required")?;
    let upstream = flag(args, "--upstream").ok_or("--upstream ADDR is required")?;
    let mode_name = flag(args, "--mode").unwrap_or_else(|| "transparent".into());
    let mode = RelayMode::parse(&mode_name).ok_or_else(|| format!("unknown relay mode '{mode_name}'"))?;
    let listener = std::net::TcpListener::bind(&listen).map_err(|e| format!("cannot listen on {listen}: {e}"))?;
    log_line("relay", &format!("listening={listen} upstream={upstream} mode={mode_name} (TEST TOOL)"));
    let stats = Arc::new(RelayStats::default());
    let s = stats.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        log_line(
            "relay-stats",
            &format!(
                "requests={} forwarded={} altered={}",
                s.requests.load(std::sync::atomic::Ordering::Relaxed),
                s.forwarded.load(std::sync::atomic::Ordering::Relaxed),
                s.altered.load(std::sync::atomic::Ordering::Relaxed)
            ),
        );
    });
    relay::run(
        listener,
        upstream,
        mode,
        Arc::new(AtomicBool::new(false)),
        stats,
        Arc::new(|m| log_line("relay-event", &m)),
    )
    .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };
    let result = match cmd {
        "demo" => cmd_demo(rest),
        "scenarios" => {
            for s in sim::scenarios() {
                println!("{:<24} {}", s.name, s.description);
            }
            Ok(())
        }
        "matrix" => {
            cmd_matrix();
            Ok(())
        }
        "policy" => {
            let name = rest.first().map(String::as_str).unwrap_or("balanced");
            match Policy::preset(name) {
                Some(p) => {
                    print!("{}", p.to_toml());
                    Ok(())
                }
                None => Err(format!("unknown preset '{name}'")),
            }
        }
        "keygen" => cmd_keygen(rest),
        "canary-keygen" => cmd_canary_keygen(rest),
        "canary-serve" => cmd_canary_serve(rest),
        "recv" => cmd_recv(rest),
        "relay" => cmd_relay(rest),
        "flood" => cmd_flood(rest),
        "rtt" => cmd_rtt(rest),
        "send" => match cmd_send(rest) {
            Ok(code) => return code,
            Err(e) => Err(e),
        },
        "version" | "--version" | "-V" => {
            println!("pathguard {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        other => Err(format!("unknown command '{other}'\n\n{HELP}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
