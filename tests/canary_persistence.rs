//! Issue #25: the canary service keeps registrations and events across restarts (journal in a state directory),
//! skips damaged journal lines, stays bounded, refuses a second process on the same directory, and accepts previous
//! reporting keys during a key rotation.

use pathguard::canary::HoneypotHit;
use pathguard::canary_service::{CanaryService, RemoteCanary, ServiceConfig};
use pathguard::clock::{Clock, ManualClock};
use pathguard::crypto::mac;
use pathguard::util;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const KEY: [u8; 32] = [42; 32];
const OLD: [u8; 32] = [7; 32];
const START: u64 = 1_700_000_000;

struct TempDir(PathBuf);
impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("pg-canary-{tag}-{}", util::hex(&util::random::<8>())));
        Self(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn token(n: u32) -> String {
    format!("pg-canary-{n:024x}")
}

fn raw(method: &str, target: &str, body: &str) -> Vec<u8> {
    format!("{method} {target} HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
}

fn split(resp: &[u8]) -> (u16, String) {
    let text = String::from_utf8_lossy(resp).into_owned();
    let status = text.split(' ').nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
    (status, text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default())
}

fn register(svc: &CanaryService, key: &[u8; 32], tokens: &[String], now: u64) -> u16 {
    let nonce = util::hex(&util::random::<16>());
    let tag = mac(key, &[b"canary-register", nonce.as_bytes(), &now.to_be_bytes(), tokens.join("\n").as_bytes()]);
    let mut b = format!("nonce {nonce}\nnow {now}\n");
    for t in tokens {
        b.push_str(&format!("token {t}\n"));
    }
    b.push_str(&format!("tag {}\n", util::hex(&tag)));
    split(&svc.handle_request(&raw("POST", "/register", &b), None)).0
}

fn touch(svc: &CanaryService, t: &str) {
    svc.handle_request(&raw("GET", &format!("/c/{t}"), ""), None);
}

/// Poll as a sender holding `key` would, and verify the answer.
fn poll(
    svc: &CanaryService,
    key: [u8; 32],
    clock: &ManualClock,
    tokens: &[String],
) -> Result<Vec<HoneypotHit>, String> {
    let nonce = util::hex(&util::random::<16>());
    let resp = svc.handle_request(&raw("GET", &format!("/events?nonce={nonce}&tokens={}", tokens.join(",")), ""), None);
    let (status, body) = split(&resp);
    assert_eq!(status, 200);
    RemoteCanary::new("unused:1", key, Arc::new(clock.clone()))
        .verify_events(body.as_bytes(), &nonce, tokens)
        .map_err(|e| format!("{e:?}"))
}

fn open(cfg: ServiceConfig, clock: &ManualClock, dir: &Path) -> CanaryService {
    CanaryService::with_state_dir(cfg, Arc::new(clock.clone()), dir).expect("open state directory")
}

fn journal_lines(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("canary.journal")).unwrap().lines().count()
}

#[test]
fn registrations_and_events_survive_a_restart() {
    let dir = TempDir::new("restart");
    let clock = ManualClock::new(START);
    let toks = vec![token(1), token(2)];
    {
        let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
        assert_eq!(register(&svc, &KEY, &toks, clock.unix_secs()), 200);
        touch(&svc, &toks[0]);
        assert_eq!(poll(&svc, KEY, &clock, &toks).unwrap().len(), 1);
    }
    clock.advance(60);
    let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
    assert_eq!(svc.stats().journal_restored, 3, "two registrations and one event");
    assert_eq!(svc.stats().journal_bad_records, 0);
    let hits = poll(&svc, KEY, &clock, &toks).unwrap();
    assert_eq!(hits.len(), 1, "the event from before the restart is still reported");
    assert_eq!(hits[0].token, toks[0]);
    // The registration survived too: a touch after the restart is recorded, not ignored.
    touch(&svc, &toks[1]);
    assert_eq!(poll(&svc, KEY, &clock, &toks).unwrap().len(), 2);
    assert_eq!(svc.stats().hits_ignored, 0);
}

#[test]
fn without_a_state_directory_a_restart_forgets_everything() {
    // Control for the test above: the in-memory service still behaves as before.
    let clock = ManualClock::new(START);
    let toks = vec![token(1)];
    let svc = CanaryService::new(ServiceConfig::new(KEY), Arc::new(clock.clone()));
    register(&svc, &KEY, &toks, clock.unix_secs());
    touch(&svc, &toks[0]);
    drop(svc);
    let svc = CanaryService::new(ServiceConfig::new(KEY), Arc::new(clock.clone()));
    assert!(poll(&svc, KEY, &clock, &toks).unwrap().is_empty());
}

#[test]
fn expired_records_are_not_restored() {
    let dir = TempDir::new("expiry");
    let clock = ManualClock::new(START);
    let cfg = ServiceConfig { event_ttl_secs: 100, ..ServiceConfig::new(KEY) };
    let toks = vec![token(1)];
    {
        let svc = open(cfg.clone(), &clock, &dir.0);
        register(&svc, &KEY, &toks, clock.unix_secs());
        touch(&svc, &toks[0]);
    }
    clock.advance(101);
    let svc = open(cfg, &clock, &dir.0);
    assert_eq!(svc.stats().journal_restored, 0);
    assert_eq!(svc.sizes(), (0, 0));
    assert!(poll(&svc, KEY, &clock, &toks).unwrap().is_empty());
    // Opening compacts: the expired records are gone from the file as well.
    assert_eq!(journal_lines(&dir.0), 0);
}

#[test]
fn damaged_journal_lines_are_skipped_and_counted() {
    let dir = TempDir::new("damage");
    let clock = ManualClock::new(START);
    let toks = vec![token(1), token(2), token(3)];
    {
        let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
        register(&svc, &KEY, &toks, clock.unix_secs());
        touch(&svc, &toks[0]);
    }
    // Flip one character of the second registration, then leave a record cut short (a crash mid-write).
    let path = dir.0.join("canary.journal");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    assert_eq!(lines.len(), 4);
    lines[1] = lines[1].replacen("R ", "R  ", 1);
    let mut damaged = lines.join("\n");
    damaged.push('\n');
    damaged.push_str("E pg-canary-0000000000");
    std::fs::write(&path, damaged).unwrap();

    let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
    assert_eq!(svc.stats().journal_bad_records, 2, "the altered line and the torn one");
    assert_eq!(svc.stats().journal_restored, 3);
    assert_eq!(svc.sizes(), (2, 1));
    // New records after the torn tail are read back correctly on the next start.
    touch(&svc, &toks[2]);
    drop(svc);
    let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
    assert_eq!(svc.stats().journal_bad_records, 0, "opening compacted the damage away");
    assert_eq!(poll(&svc, KEY, &clock, &toks).unwrap().len(), 2);
}

#[test]
fn appending_after_a_torn_tail_does_not_lose_the_next_record() {
    let dir = TempDir::new("torn");
    let clock = ManualClock::new(START);
    std::fs::create_dir_all(&dir.0).unwrap();
    // A journal that ends in half a line and that opening cannot compact away (no live records yet).
    let mut f = std::fs::File::create(dir.0.join("canary.journal")).unwrap();
    f.write_all(b"R pg-canary-00").unwrap();
    drop(f);
    let toks = vec![token(9)];
    {
        let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
        assert_eq!(svc.stats().journal_bad_records, 1);
        register(&svc, &KEY, &toks, clock.unix_secs());
    }
    let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
    assert_eq!(svc.sizes().0, 1, "the registration written after the torn line is intact");
}

#[test]
fn a_second_process_cannot_use_the_same_state_directory() {
    let dir = TempDir::new("lock");
    let clock = ManualClock::new(START);
    let first = open(ServiceConfig::new(KEY), &clock, &dir.0);
    let second = CanaryService::with_state_dir(ServiceConfig::new(KEY), Arc::new(clock.clone()), &dir.0);
    let err = second.err().expect("second instance refused");
    assert_eq!(err.kind(), std::io::ErrorKind::WouldBlock);
    drop(first);
    assert!(CanaryService::with_state_dir(ServiceConfig::new(KEY), Arc::new(clock), &dir.0).is_ok());
}

#[test]
fn the_journal_stays_proportional_to_the_live_state() {
    let dir = TempDir::new("compact");
    let clock = ManualClock::new(START);
    let cfg = ServiceConfig { event_ttl_secs: 10, ..ServiceConfig::new(KEY) };
    let svc = open(cfg, &clock, &dir.0);
    // 3,000 registrations, each expired before the next: at most one live token, thousands of records written.
    for i in 0..3000 {
        clock.advance(11);
        assert_eq!(register(&svc, &KEY, &[token(i)], clock.unix_secs()), 200);
    }
    let st = svc.stats();
    assert!(st.journal_compactions >= 2, "{st:?}");
    assert_eq!(st.journal_write_errors, 0);
    let lines = journal_lines(&dir.0);
    assert!(lines <= 2 * 2 + 1024 + 1, "journal has {lines} lines for at most 2 live records");
}

#[test]
fn replay_respects_the_configured_bounds() {
    let dir = TempDir::new("bounds");
    let clock = ManualClock::new(START);
    let toks: Vec<String> = (0..20).map(token).collect();
    {
        let svc = open(ServiceConfig::new(KEY), &clock, &dir.0);
        register(&svc, &KEY, &toks, clock.unix_secs());
        for t in &toks {
            for _ in 0..3 {
                touch(&svc, t);
            }
        }
    }
    // Restart with smaller limits: the restored state obeys them.
    let cfg = ServiceConfig { max_tokens: 5, max_events: 7, ..ServiceConfig::new(KEY) };
    let svc = open(cfg, &clock, &dir.0);
    let (tokens, events) = svc.sizes();
    assert_eq!(tokens, 5);
    assert_eq!(events, 7);
}

#[test]
fn key_rotation_accepts_the_previous_key_until_it_is_removed() {
    let clock = ManualClock::new(START);
    let toks_old = vec![token(1)];
    let toks_new = vec![token(2)];
    let rotating = ServiceConfig { previous_keys: vec![OLD], ..ServiceConfig::new(KEY) };
    let svc = CanaryService::new(rotating, Arc::new(clock.clone()));
    // A sender still on the old key and one already on the new key both work.
    assert_eq!(register(&svc, &OLD, &toks_old, clock.unix_secs()), 200);
    assert_eq!(register(&svc, &KEY, &toks_new, clock.unix_secs()), 200);
    touch(&svc, &toks_old[0]);
    touch(&svc, &toks_new[0]);
    assert_eq!(poll(&svc, OLD, &clock, &toks_old).unwrap().len(), 1);
    assert_eq!(poll(&svc, KEY, &clock, &toks_new).unwrap().len(), 1);
    // Any other key still fails, for registration and for answers.
    assert_eq!(register(&svc, &[9; 32], &[token(3)], clock.unix_secs()), 401);
    assert!(poll(&svc, [9; 32], &clock, &toks_new).is_err());
    // After the rotation the old key is refused.
    let done = CanaryService::new(ServiceConfig::new(KEY), Arc::new(clock.clone()));
    assert_eq!(register(&done, &OLD, &toks_old, clock.unix_secs()), 401);
    assert!(poll(&done, OLD, &clock, &toks_old).is_err());
}
