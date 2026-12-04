//! Sender: verify the communication environment, then release the payload.
//!
//! Flow per attempt: authenticated handshake, verification probes (according to
//! the policy), policy decision, payload release only if the decision allows it.
//! A withheld attempt tears the session down and the next attempt performs a
//! fresh handshake with new ephemeral keys, starting from the next path.

use crate::canary::{CanaryError, CanaryIssuer, CanarySource, Honeypot};
use crate::clock::{Clock, SystemClock};
use crate::crypto::{
    self, derive_session_keys, sha256, Ephemeral, Identity, KemEphemeral, PublicIdentity, PublicKeys, SessionKeys,
};
use crate::detect::{security_score, summarize, Detector, Finding, FindingKind, Severity};
use crate::extensions::Extensions;
use crate::handshake::{ack_input, hello_input, transcript, HelloFields};
use crate::limits::{MAX_PATHS, MAX_PROBES_PER_PATH};
use crate::message::{Message, ProbeId, ProbeKind, RejectCode, SessionId};
use crate::multipath::min_pairwise_diversity;
use crate::padding;
use crate::path::Path;
use crate::pinning::PinSet;
use crate::policy::Policy;
use crate::receiver::{ack_mac, close_mac, decoy_nonce, payload_aad, reply_mac};
use crate::util;
use crate::version;
use rand::rngs::SysRng;
use rand::TryRng;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use zeroize::Zeroize;

pub use crate::limits::MAX_PAYLOAD_BYTES as MAX_PAYLOAD;

/// Per-path verification result.
#[derive(Debug, Clone)]
pub struct PathReport {
    /// Path id.
    pub path: String,
    /// Probes sent.
    pub probes_sent: u32,
    /// Probes that returned a valid authenticated reply.
    pub probes_ok: u32,
    /// A majority of probes valid and no critical finding (one lost probe is tolerated).
    pub verified: bool,
    /// Excluded from the decision (failing secondary path, when tolerated).
    pub excluded: bool,
    /// Mean round-trip time of valid probes in milliseconds (request/reply only, connection set-up excluded).
    pub mean_rtt_ms: f64,
    /// Median TCP connect time of valid probes in milliseconds, when the transport reports it.
    pub median_connect_ms: Option<f64>,
    /// Median of (request/reply time - connect time) over valid probes, in milliseconds. A large value is what
    /// a relay terminating TCP produces; see `FindingKind::TransportSplit`.
    pub median_gap_ms: Option<f64>,
    /// Robust spread of the gap samples (1.4826 times their median absolute deviation), in milliseconds,
    /// when the diagnostic had enough samples to decide.
    pub gap_spread_ms: Option<f64>,
    /// Threshold the median gap was compared against, in milliseconds, when the diagnostic decided.
    pub split_threshold_ms: Option<f64>,
    /// Every gap sample (request/reply time minus connect time), in probe order, timing probes included.
    pub gap_samples_ms: Vec<f64>,
    /// Every TCP connect time, in probe order, timing probes included.
    pub connect_samples_ms: Vec<f64>,
}

/// Whether the canary source gave a trustworthy answer during a send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanaryStatus {
    /// No canary or active-decoy mechanism was enabled.
    NotUsed,
    /// The source answered and the answer was authentic. "No events" is then meaningful.
    Checked,
    /// The source did not answer, or its answer was not trusted. Absence of events
    /// must **not** be read as a clean path.
    Unchecked,
}

/// Outcome and audit trail of `send`.
#[derive(Debug, Clone)]
pub struct SendReport {
    /// Policy name.
    pub policy: String,
    /// Id of the last session attempted.
    pub session_id: SessionId,
    /// The policy allowed release in the final attempt.
    pub released: bool,
    /// The receiver acknowledged the payload with a valid MAC.
    pub delivered: bool,
    /// Attempts made.
    pub attempts: u32,
    /// All findings across attempts.
    pub findings: Vec<Finding>,
    /// Suspicion score of the last decision.
    pub score: f64,
    /// Verification results of the last decision.
    pub paths: Vec<PathReport>,
    /// Minimum pairwise diversity of the verified paths, when computed.
    pub diversity: Option<f64>,
    /// Reasons the last decision withheld the payload.
    pub reasons: Vec<String>,
    /// Whether canary events could actually be observed.
    pub canary_status: CanaryStatus,
    /// Paths that carried a canary token that was touched during this send, in the order they were found. Attempts
    /// after the touch do not use them for the handshake, probing or release (issue #54).
    pub tainted_paths: Vec<String>,
    /// Path the payload was released on, when it was released.
    pub released_via: Option<String>,
    /// Chronological audit log.
    pub audit: Vec<String>,
}

impl SendReport {
    fn new(policy: &str) -> Self {
        Self {
            policy: policy.to_string(),
            session_id: [0; 16],
            released: false,
            delivered: false,
            attempts: 0,
            findings: Vec::new(),
            score: 0.0,
            paths: Vec::new(),
            diversity: None,
            reasons: Vec::new(),
            canary_status: CanaryStatus::NotUsed,
            tainted_paths: Vec::new(),
            released_via: None,
            audit: Vec::new(),
        }
    }
    fn log(&mut self, msg: impl Into<String>) {
        self.audit.push(msg.into());
    }
    /// Security findings across attempts (alerts). Path-quality findings are not counted.
    pub fn alerts(&self) -> usize {
        self.findings.iter().filter(|f| f.is_alert()).count()
    }

    /// Path-quality findings across attempts (loss, delay, busy, diagnostics).
    pub fn quality_notes(&self) -> usize {
        self.findings.len() - self.alerts()
    }

    /// Multi-line text rendering for terminals.
    pub fn render(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!(
            "policy={} attempts={} released={} delivered={} score={:.2}\n",
            self.policy, self.attempts, self.released, self.delivered, self.score
        ));
        for p in &self.paths {
            s.push_str(&format!(
                "  path {:<10} probes {}/{} verified={} excluded={} mean_rtt={:.1}ms",
                p.path, p.probes_ok, p.probes_sent, p.verified, p.excluded, p.mean_rtt_ms
            ));
            if let (Some(c), Some(g)) = (p.median_connect_ms, p.median_gap_ms) {
                s.push_str(&format!(" connect={c:.1}ms gap={g:.1}ms"));
            }
            if let (Some(sp), Some(t)) = (p.gap_spread_ms, p.split_threshold_ms) {
                s.push_str(&format!(" gap_n={} spread={sp:.1}ms split_threshold={t:.1}ms", p.gap_samples_ms.len()));
            }
            s.push('\n');
        }
        if let Some(d) = self.diversity {
            s.push_str(&format!("  min pairwise path diversity: {d:.2}\n"));
        }
        s.push_str(&format!("  canary source: {:?}\n", self.canary_status));
        if !self.tainted_paths.is_empty() {
            s.push_str(&format!(
                "  tainted paths (carried touched canary tokens): {}\n",
                self.tainted_paths.join(", ")
            ));
        }
        for (f, n) in summarize(&self.findings) {
            let label = if f.is_alert() { "ALERT" } else { "note " };
            if n > 1 {
                s.push_str(&format!("  {label} (x{n}) {f}\n"));
            } else {
                s.push_str(&format!("  {label} {f}\n"));
            }
        }
        for r in &self.reasons {
            s.push_str(&format!("  withheld because: {r}\n"));
        }
        s.push_str("  audit:\n");
        for (i, a) in self.audit.iter().enumerate() {
            s.push_str(&format!("    {:>2}. {a}\n", i + 1));
        }
        s
    }
}

/// Why `send` did not deliver.
#[derive(Debug, Clone)]
pub enum SendError {
    /// Invalid policy or arguments.
    Policy(String),
    /// No attempt completed a handshake with the expected receiver.
    Handshake(Box<SendReport>),
    /// Every attempt was answered `Busy`: the receiver is rate limiting or overloaded, or something
    /// on the path is pretending it is (the answer is not authenticated). Nothing was sent. Retry later.
    Busy(Box<SendReport>),
    /// The policy withheld the payload in every attempt. Nothing was sent.
    Withheld(Box<SendReport>),
    /// The payload was sent but no valid acknowledgement arrived. It is not
    /// retried automatically because the receiver may already have it.
    DeliveryUnconfirmed(Box<SendReport>),
}

impl SendError {
    /// The report, if there is one.
    pub fn report(&self) -> Option<&SendReport> {
        match self {
            SendError::Policy(_) => None,
            SendError::Handshake(r)
            | SendError::Busy(r)
            | SendError::Withheld(r)
            | SendError::DeliveryUnconfirmed(r) => Some(r),
        }
    }
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendError::Policy(m) => write!(f, "invalid request: {m}"),
            SendError::Handshake(_) => write!(f, "receiver could not be authenticated on any attempt"),
            SendError::Busy(_) => {
                write!(f, "receiver reported busy on every attempt (rate limited or overloaded); retry later")
            }
            SendError::Withheld(_) => write!(f, "payload withheld by policy; nothing was sent"),
            SendError::DeliveryUnconfirmed(_) => write!(f, "payload sent but not acknowledged"),
        }
    }
}

impl std::error::Error for SendError {}

enum HandshakeError {
    Busy,
    /// The hello or its answer was lost: an availability event, not evidence of an active party.
    Unreachable(String),
    Failed(String),
    /// The hello was refused as `AuthFailed`: the receiver does not hold the addressed key (or does not
    /// allow this sender). Unauthenticated, so it only ever leads to trying the next pinned key.
    Refused(String),
}

impl From<String> for HandshakeError {
    fn from(s: String) -> Self {
        HandshakeError::Failed(s)
    }
}

struct Session {
    id: SessionId,
    recipient: PublicIdentity,
    version: u8,
    keys: SessionKeys,
    probe_seq: u64,
}

struct Decision {
    allow: bool,
    reasons: Vec<String>,
    score: f64,
    diversity: Option<f64>,
}

enum AttemptResult {
    Delivered,
    Withheld,
    HandshakeFailed,
    Busy,
    DeliveryUnconfirmed,
}

/// A canary touch observed after the payload was released.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LateCanaryEvent {
    /// Session that carried the token.
    pub session_id: SessionId,
    /// The token that was touched.
    pub token: String,
    /// What the token was attached to (`probe` or `bait`).
    pub label: String,
    /// Id of the path that carried the token.
    pub path: String,
    /// Where the touch came from, as reported by the source.
    pub source: String,
}

/// What a canary token was attached to, and the path that carried it.
#[derive(Debug, Clone)]
struct TokenInfo {
    label: String,
    path: String,
}

/// Canary state of one `send`, kept across its attempts (issue #54). A touch of any token issued in this send
/// taints the path that carried it; later attempts leave tainted paths out.
#[derive(Default)]
struct SendCanaries {
    /// Every token issued in this send.
    tokens: HashMap<String, TokenInfo>,
    /// Paths that carried a touched token, in the order found.
    tainted: Vec<String>,
}

impl SendCanaries {
    fn taint(&mut self, path: &str) -> bool {
        if self.tainted.iter().any(|p| p == path) {
            return false;
        }
        self.tainted.push(path.to_string());
        true
    }
    fn is_tainted(&self, path: &str) -> bool {
        self.tainted.iter().any(|p| p == path)
    }
}

const REGISTRY_SESSIONS: usize = 256;

#[derive(Default)]
struct Registry {
    order: VecDeque<SessionId>,
    tokens: HashMap<SessionId, HashMap<String, TokenInfo>>,
    reported: HashSet<String>,
    compromised: Vec<SessionId>,
}

impl Registry {
    fn remember(&mut self, id: SessionId, tokens: HashMap<String, TokenInfo>) {
        if tokens.is_empty() {
            return;
        }
        if self.tokens.insert(id, tokens).is_none() {
            self.order.push_back(id);
        }
        while self.order.len() > REGISTRY_SESSIONS {
            if let Some(old) = self.order.pop_front() {
                if let Some(t) = self.tokens.remove(&old) {
                    for k in t.keys() {
                        self.reported.remove(k);
                    }
                }
            }
        }
    }
}

/// Sender endpoint.
pub struct Sender {
    canary: Arc<dyn CanarySource>,
    bait_base: String,
    registry: Mutex<Registry>,
    clock: Arc<dyn Clock>,
    identity: Identity,
    pins: PinSet,
    /// Index into `pins.pins()` of the key the last handshake succeeded with; tried first next time.
    last_pin: AtomicUsize,
    policy: Policy,
    honeypot: Honeypot,
    min_version: u8,
}

impl Sender {
    /// New sender pinned to one receiver identity.
    pub fn new(identity: Identity, recipient: PublicIdentity, policy: Policy) -> Self {
        let honeypot = Honeypot::new();
        Self {
            canary: Arc::new(honeypot.clone()),
            bait_base: "https://pg-honeypot.invalid".to_string(),
            registry: Mutex::new(Registry::default()),
            clock: Arc::new(SystemClock),
            identity,
            pins: PinSet::new(recipient),
            last_pin: AtomicUsize::new(0),
            policy,
            honeypot,
            min_version: version::DEFAULT_MIN,
        }
    }
    /// Trust a pin set (a primary receiver key and backups, some possibly revoked) instead of one key.
    /// See [`crate::pinning`].
    pub fn with_pins(mut self, pins: PinSet) -> Self {
        self.pins = pins;
        self.last_pin = AtomicUsize::new(0);
        self
    }
    /// The receiver keys this sender trusts.
    pub fn pins(&self) -> &PinSet {
        &self.pins
    }
    /// Lowest protocol version this sender accepts after a receiver's `VersionReject`.
    /// A value that names no implemented version makes every handshake fail (fail closed).
    pub fn with_min_version(mut self, min_version: u8) -> Self {
        self.min_version = min_version;
        self
    }
    /// Use a specific clock (tests and simulation).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }
    /// Use an existing honeypot, so the thing that watches your bait and this sender share one log.
    pub fn with_honeypot(mut self, honeypot: Honeypot) -> Self {
        self.canary = Arc::new(honeypot.clone());
        self.honeypot = honeypot;
        self
    }
    /// Base URL of your canary service, used to build bait URLs (`<base>/c/<token>`).
    /// The default points at a reserved, non-resolving name.
    pub fn with_bait_base_url(mut self, base: impl Into<String>) -> Self {
        self.bait_base = base.into().trim_end_matches('/').to_string();
        self
    }
    /// Observe canaries through another source, for example a remote canary service.
    pub fn with_canary_source(mut self, source: Arc<dyn CanarySource>) -> Self {
        self.canary = source;
        self
    }
    /// Collect canary touches that happened **after** release, for every session this
    /// sender still remembers (the most recent 256).
    ///
    /// Policy: a late touch cannot undo a delivery. It marks the session
    /// compromised (see [`Sender::compromised_sessions`]) and is returned here once
    /// so the application can start incident response. Sessions are single-use, so
    /// no later `send` ever reuses a compromised session's keys.
    pub fn collect_late_events(&self) -> Result<Vec<LateCanaryEvent>, CanaryError> {
        let all: HashSet<String> = {
            let reg = self.registry.lock().map_err(|_| CanaryError::Unavailable("registry poisoned".into()))?;
            reg.tokens.values().flat_map(|t| t.keys().cloned()).collect()
        };
        if all.is_empty() {
            return Ok(Vec::new());
        }
        let hits = self.canary.poll(&all)?;
        let mut reg = self.registry.lock().map_err(|_| CanaryError::Unavailable("registry poisoned".into()))?;
        let mut out = Vec::new();
        for hit in hits {
            if reg.reported.contains(&hit.token) {
                continue;
            }
            let found = reg.tokens.iter().find_map(|(sid, t)| t.get(&hit.token).map(|info| (*sid, info.clone())));
            if let Some((session_id, info)) = found {
                reg.reported.insert(hit.token.clone());
                if !reg.compromised.contains(&session_id) {
                    reg.compromised.push(session_id);
                }
                out.push(LateCanaryEvent {
                    session_id,
                    token: hit.token,
                    label: info.label,
                    path: info.path,
                    source: hit.source,
                });
            }
        }
        Ok(out)
    }
    /// Sessions in which a canary was touched.
    pub fn compromised_sessions(&self) -> Vec<SessionId> {
        self.registry.lock().map(|r| r.compromised.clone()).unwrap_or_default()
    }
    /// Shared honeypot handle. Whatever watches your bait must call `touch` on it.
    pub fn honeypot(&self) -> Honeypot {
        self.honeypot.clone()
    }
    /// Active policy.
    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    /// Verify, decide, and (only if allowed) release `payload` to the pinned receiver.
    pub fn send(&self, payload: &[u8], paths: &mut [Box<dyn Path>]) -> Result<SendReport, SendError> {
        self.policy.validate().map_err(|e| SendError::Policy(e.to_string()))?;
        if paths.is_empty() {
            return Err(SendError::Policy("at least one path is required".into()));
        }
        if paths.len() > MAX_PATHS {
            return Err(SendError::Policy(format!("at most {MAX_PATHS} paths are supported")));
        }
        if payload.len() > MAX_PAYLOAD {
            return Err(SendError::Policy(format!("payload exceeds the {MAX_PAYLOAD} byte protocol limit")));
        }
        if self.pins.active().is_empty() {
            return Err(SendError::Policy("every pinned receiver key is revoked".into()));
        }
        let mut ids = HashSet::new();
        if let Some(dup) = paths.iter().map(|p| p.id()).find(|id| !ids.insert(*id)) {
            return Err(SendError::Policy(format!("path ids must be unique ('{dup}' is used twice)")));
        }
        let mut rep = SendReport::new(&self.policy.name);
        let mut det = Detector::new(self.policy.verification.max_rtt_zscore);
        let mut sc = SendCanaries::default();
        let n = paths.len();
        // Clean paths an attempt needs: the policy's verified-path minimum with multipath, otherwise one.
        let needed = if self.policy.mechanisms.multipath { self.policy.verification.min_verified_paths } else { 1 };
        let mut reached_decision = false;
        let mut busy_attempts = 0u32;
        for attempt in 0..=self.policy.failure.max_retries {
            // Rotate the start path per attempt; leave out every path that carried a touched canary token (#54).
            let order: Vec<usize> =
                (0..n).map(|k| (attempt as usize + k) % n).filter(|&i| !sc.is_tainted(paths[i].id())).collect();
            if (order.len() as u32) < needed {
                let reason = format!(
                    "{} clean path(s) left after canary tokens carried on {} were touched; policy requires {needed}",
                    order.len(),
                    sc.tainted.iter().map(|p| format!("'{p}'")).collect::<Vec<_>>().join(", ")
                );
                rep.log(format!("WITHHELD, no attempt {}: {reason}", attempt + 1));
                rep.reasons.push(reason);
                rep.released = false;
                reached_decision = true;
                break;
            }
            rep.attempts = attempt + 1;
            rep.released = false;
            let result = self.attempt(payload, paths, &order, &mut det, &mut sc, &mut rep);
            rep.tainted_paths = sc.tainted.clone();
            match result {
                AttemptResult::Delivered => {
                    rep.delivered = true;
                    return Ok(rep);
                }
                AttemptResult::DeliveryUnconfirmed => return Err(SendError::DeliveryUnconfirmed(Box::new(rep))),
                AttemptResult::Withheld => reached_decision = true,
                AttemptResult::HandshakeFailed => {}
                AttemptResult::Busy => busy_attempts += 1,
            }
        }
        if reached_decision {
            Err(SendError::Withheld(Box::new(rep)))
        } else if busy_attempts == rep.attempts {
            Err(SendError::Busy(Box::new(rep)))
        } else {
            Err(SendError::Handshake(Box::new(rep)))
        }
    }

    fn kinds(&self) -> Vec<ProbeKind> {
        let m = &self.policy.mechanisms;
        let mut k = Vec::new();
        if m.interception_detection || m.canary || m.multipath {
            k.push(ProbeKind::Interception);
        }
        if m.active_decoys {
            k.push(ProbeKind::Bait);
        }
        if m.payload_like_decoys {
            k.push(ProbeKind::PayloadLike);
        }
        k
    }

    /// Handshake with the pinned keys that are not revoked, the one that last worked first. A hello refused as
    /// `AuthFailed` moves on to the next key; any other failure ends the attempt.
    fn handshake(&self, path: &mut dyn Path) -> Result<Session, HandshakeError> {
        let all = self.pins.pins();
        let mut order = self.pins.active();
        if let Some(last) = all.get(self.last_pin.load(Ordering::Relaxed)) {
            if let Some(i) = order.iter().position(|p| p == last) {
                order[..=i].rotate_right(1);
            }
        }
        let mut refusals = Vec::new();
        for pin in &order {
            match self.handshake_pinned(path, pin) {
                Ok(s) => {
                    if let Some(i) = all.iter().position(|p| p == pin) {
                        self.last_pin.store(i, Ordering::Relaxed);
                    }
                    return Ok(s);
                }
                Err(HandshakeError::Refused(m)) => refusals.push(format!("{}: {m}", pin.fingerprint())),
                Err(e) => return Err(e),
            }
        }
        Err(HandshakeError::Failed(format!("every pinned receiver key was refused ({})", refusals.join("; "))))
    }

    /// Handshake in the latest version; after a `VersionReject`, retry once in the highest
    /// version both sides accept (see `crate::version` for the downgrade check).
    fn handshake_pinned(&self, path: &mut dyn Path, recipient: &PublicIdentity) -> Result<Session, HandshakeError> {
        if version::accepted(self.min_version).is_empty() {
            return Err(format!("sender min_version {} names no implemented protocol version", self.min_version).into());
        }
        match self.handshake_in(path, version::LATEST, recipient)? {
            Ok(session) => Ok(session),
            Err(offered) => match version::fallback(&offered, self.min_version, version::LATEST) {
                Some(v) => match self.handshake_in(path, v, recipient)? {
                    Ok(session) => Ok(session),
                    Err(again) => Err(format!("receiver refused protocol version {v} after offering {again:?}").into()),
                },
                None => Err(format!(
                    "no common protocol version: receiver accepts {offered:?}, sender implements {:?} from {}",
                    version::IMPLEMENTED,
                    self.min_version
                )
                .into()),
            },
        }
    }

    /// One hello in `ver`. `Ok(Err(list))` is a `VersionReject` listing what the receiver accepts.
    fn handshake_in(
        &self,
        path: &mut dyn Path,
        ver: u8,
        recipient: &PublicIdentity,
    ) -> Result<Result<Session, Vec<u8>>, HandshakeError> {
        let session_id = util::random::<16>();
        let eph = Ephemeral::generate();
        let eph_pub = eph.public;
        let my_pk = self.identity.public_keys().to_bytes();
        let timestamp = self.clock.unix_secs();
        let max_version = version::LATEST;
        // One-shot ML-KEM-768 key pair next to the X25519 key (hybrid key agreement).
        let kem = KemEphemeral::generate();
        let kem_ek = Box::new(kem.public());
        let hello_ext = Extensions::none();
        let hi = hello_input(&HelloFields {
            version: ver,
            max_version,
            session_id: &session_id,
            timestamp,
            sender_eph: &eph_pub,
            kem_ek: &kem_ek[..],
            sender_pk: &my_pk[..],
            recipient: &recipient.0,
            extensions: &hello_ext,
        });
        let sig = self.identity.sign(&hi);
        let req = Message::Hello {
            version: ver,
            max_version,
            session_id,
            timestamp,
            sender_eph: eph_pub,
            kem_ek,
            sender_pk: my_pk,
            recipient: recipient.0,
            extensions: hello_ext,
            sig,
        }
        .encode();
        let resp = path.exchange(&req).map_err(|e| HandshakeError::Unreachable(format!("transport: {e}")))?;
        let first = resp.replies.first().ok_or_else(|| HandshakeError::Unreachable("no reply to hello".to_string()))?;
        match Message::decode(first) {
            Ok(Message::HelloAck { version: av, session_id: sid, recv_eph, kem_ct, recv_pk, extensions, sig }) => {
                if sid != session_id {
                    return Err("session id mismatch in hello ack".to_string().into());
                }
                if av != ver {
                    return Err(format!("hello ack in protocol version {av}, hello was in {ver}").into());
                }
                // The pin is the hash of both public keys, so it covers both halves.
                let recv_keys = PublicKeys::from_bytes(&recv_pk);
                let recv_id = recv_keys.id();
                if !util::ct_eq(&recv_id.0, &recipient.0) {
                    return Err(format!(
                        "receiver identity mismatch: got {}, expected {}",
                        recv_id.fingerprint(),
                        recipient.fingerprint()
                    )
                    .into());
                }
                let ai =
                    ack_input(ver, &sha256(&[&hi]), &session_id, &recv_eph, &kem_ct[..], &recv_pk[..], &extensions);
                if !recv_keys.verify(&ai, &sig) {
                    return Err("receiver signature invalid".to_string().into());
                }
                if let Some(t) = extensions.unknown_critical(crate::extensions::KNOWN) {
                    return Err(format!("hello ack carries unknown critical extension {t:#06x}").into());
                }
                let mut dh = eph.agree(&recv_eph).map_err(|e| HandshakeError::from(e.to_string()))?;
                let mut ss = kem.decapsulate(&kem_ct);
                let mut shared = Vec::with_capacity(64);
                shared.extend_from_slice(&dh);
                shared.extend_from_slice(&ss);
                dh.zeroize();
                ss.zeroize();
                let keys = derive_session_keys(&shared, &transcript(&hi, &ai));
                shared.zeroize();
                Ok(Ok(Session { id: session_id, recipient: *recipient, version: ver, keys, probe_seq: 0 }))
            }
            Ok(Message::VersionReject { versions }) => Ok(Err(versions)),
            Ok(Message::Reject { code: RejectCode::Busy }) => Err(HandshakeError::Busy),
            Ok(Message::Reject { code: RejectCode::AuthFailed }) => {
                Err(HandshakeError::Refused("receiver rejected hello: AuthFailed".to_string()))
            }
            Ok(Message::Reject { code }) => Err(format!("receiver rejected hello: {code:?}").into()),
            _ => Err("unexpected reply to hello".to_string().into()),
        }
    }

    fn build_body(
        &self,
        kind: ProbeKind,
        session: &Session,
        probe_id: &ProbeId,
        issuer: &mut CanaryIssuer,
        pid: &str,
    ) -> (Vec<u8>, Vec<u8>) {
        match kind {
            ProbeKind::Interception => {
                let mut s = format!("pgprobe:{}", util::hex(&util::random::<8>()));
                if self.policy.mechanisms.canary {
                    s.push(' ');
                    s.push_str(&issuer.issue_on("probe", pid));
                }
                let b = s.into_bytes();
                (b.clone(), b)
            }
            ProbeKind::Bait => {
                let t = issuer.issue_on("bait", pid);
                let b =
                    format!("svc-backup credentials: user=backup token={t} url={}/c/{t}", self.bait_base).into_bytes();
                (b.clone(), b)
            }
            ProbeKind::PayloadLike => {
                let mut plain = vec![0u8; self.policy.verification.payload_like_len as usize];
                SysRng.try_fill_bytes(&mut plain).expect("operating system CSPRNG unavailable");
                let body = crypto::seal(&session.keys.decoy, &decoy_nonce(probe_id), &session.id, &plain)
                    .expect("AEAD encryption of a bounded decoy cannot fail");
                (body, plain)
            }
        }
    }

    fn check_reply(
        raw: &[u8],
        session: &Session,
        probe_id: &ProbeId,
        seq: u64,
        content: &[u8],
        pid: &str,
    ) -> Option<Finding> {
        match Message::decode(raw) {
            Ok(Message::ProbeReply { session_id, probe_id: rp, seq: rs, mac: tag }) => {
                if session_id != session.id || rp != *probe_id || rs != seq {
                    return Some(Finding::new(
                        FindingKind::MalformedReply,
                        Severity::Critical,
                        pid,
                        "reply answers a different probe or session",
                    ));
                }
                let expect = reply_mac(&session.keys.probe, &session.id, probe_id, seq, content);
                if !util::ct_eq(&expect, &tag) {
                    return Some(Finding::new(
                        FindingKind::ReplyAuthFailure,
                        Severity::Critical,
                        pid,
                        "reply MAC invalid: responder lacks the session keys or the reply was altered",
                    ));
                }
                None
            }
            Ok(Message::Reject { code }) => Some(Finding::new(
                FindingKind::ProbeRejected,
                Severity::Critical,
                pid,
                format!("receiver rejected an authentic probe ({code:?}); it was altered in transit"),
            )),
            _ => Some(Finding::new(FindingKind::MalformedReply, Severity::Critical, pid, "unparseable reply")),
        }
    }

    fn probe_path(
        &self,
        path: &mut dyn Path,
        session: &mut Session,
        kinds: &[ProbeKind],
        issuer: &mut CanaryIssuer,
        det: &mut Detector,
    ) -> (PathReport, Vec<Finding>) {
        let pid = path.id().to_string();
        let intercept = self.policy.mechanisms.interception_detection;
        let v = &self.policy.verification;
        let (mut sent, mut ok) = (0u32, 0u32);
        let mut rtts: Vec<f64> = Vec::new();
        let mut connects: Vec<f64> = Vec::new();
        let mut gaps: Vec<f64> = Vec::new();
        let mut fs: Vec<Finding> = Vec::new();
        // Ordinary probes first. When the TransportSplit diagnostic is on and needs more gap samples than
        // that, timing probes follow: built exactly like ordinary probes (a relay cannot tell them apart),
        // but a lost one is ignored and they do not count toward verification or the RTT detector.
        // Security findings from their replies (bad MAC, rejection, duplicates) are kept: tampering is
        // tampering whichever probe reveals it.
        let split_on = v.cross_layer_gap_ms > 0.0;
        let target = if split_on { v.cross_layer_min_probes.max(v.probes_per_path) } else { v.probes_per_path };
        // Room for two lost timing probes, never above the per-path probe limit the receiver enforces.
        let max_total =
            if target > v.probes_per_path { (target + 2).min(MAX_PROBES_PER_PATH) } else { v.probes_per_path };
        for i in 0..max_total {
            let timing_only = i >= v.probes_per_path;
            if timing_only {
                let critical = fs.iter().any(|f| f.severity == Severity::Critical && f.is_alert());
                if gaps.len() as u32 >= target || ok == 0 || critical {
                    break;
                }
            }
            let kind = kinds[i as usize % kinds.len()];
            session.probe_seq += 1;
            let seq = session.probe_seq;
            let probe_id = util::random::<16>();
            let (body, content) = self.build_body(kind, session, &probe_id, issuer, &pid);
            let tag = crypto::mac(
                &session.keys.probe,
                &[b"probe", &session.id, &probe_id, &[kind as u8], &seq.to_be_bytes(), &body],
            );
            let req = Message::Probe { session_id: session.id, probe_id, kind, seq, body, mac: tag }.encode();
            if !timing_only {
                sent += 1;
            }
            match path.exchange(&req) {
                Err(e) => {
                    if !timing_only {
                        fs.push(Finding::new(FindingKind::NoReply, Severity::Medium, &pid, format!("no reply: {e}")))
                    }
                }
                Ok(resp) => {
                    if resp.replies.is_empty() {
                        if !timing_only {
                            fs.push(Finding::new(FindingKind::NoReply, Severity::Medium, &pid, "empty response"));
                        }
                        continue;
                    }
                    if resp.replies.len() > 1 && intercept {
                        fs.push(Finding::new(
                            FindingKind::DuplicateReply,
                            Severity::Medium,
                            &pid,
                            format!("{} replies to one probe", resp.replies.len()),
                        ));
                    }
                    match Self::check_reply(&resp.replies[0], session, &probe_id, seq, &content, &pid) {
                        None => {
                            let rtt_ms = resp.rtt.as_secs_f64() * 1000.0;
                            if let Some(c) = resp.connect {
                                let c_ms = c.as_secs_f64() * 1000.0;
                                connects.push(c_ms);
                                gaps.push(rtt_ms - c_ms);
                            }
                            if !timing_only {
                                ok += 1;
                                rtts.push(rtt_ms);
                                if intercept {
                                    if let Some(f) = det.observe_rtt(&pid, resp.rtt) {
                                        fs.push(f);
                                    }
                                }
                            }
                        }
                        Some(f) => fs.push(f),
                    }
                }
            }
        }
        let critical = fs.iter().any(|f| f.severity == Severity::Critical && f.is_alert());
        let mean = if rtts.is_empty() { 0.0 } else { rtts.iter().sum::<f64>() / rtts.len() as f64 };
        let gap_samples_ms = gaps.clone();
        let connect_samples_ms = connects.clone();
        let median_connect_ms = median(&mut connects);
        let median_gap_ms = median(&mut gaps);
        let split = if split_on {
            transport_split_test(
                &gap_samples_ms,
                v.cross_layer_gap_ms,
                v.cross_layer_z,
                v.cross_layer_min_probes as usize,
            )
        } else {
            None
        };
        if let (Some(t), Some(c)) = (split, median_connect_ms) {
            if t.noted {
                fs.push(Finding::new(
                    FindingKind::TransportSplit,
                    Severity::Low,
                    &pid,
                    format!(
                        "TCP handshake answered in {c:.1} ms but replies take {:.1} ms longer (threshold {:.1} ms from \
                         {} samples, gap spread {:.1} ms): consistent with a relay that terminates TCP (or a slow \
                         receiver); diagnostic only",
                        t.median_ms, t.threshold_ms, t.n, t.spread_ms
                    ),
                ));
            }
        }
        (
            PathReport {
                path: pid,
                probes_sent: sent,
                probes_ok: ok,
                verified: sent > 0 && ok >= sent.div_ceil(2) && !critical,
                excluded: false,
                mean_rtt_ms: mean,
                median_connect_ms,
                median_gap_ms,
                gap_spread_ms: split.map(|t| t.spread_ms),
                split_threshold_ms: split.map(|t| t.threshold_ms),
                gap_samples_ms,
                connect_samples_ms,
            },
            fs,
        )
    }

    fn decide(
        &self,
        primary_id: &str,
        reports: &mut [PathReport],
        hops: &[Vec<String>],
        findings: &[Finding],
    ) -> Decision {
        let v = &self.policy.verification;
        let m = &self.policy.mechanisms;
        let tolerate = m.multipath && v.tolerate_failed_secondary_paths;
        for r in reports.iter_mut() {
            let noisy = findings.iter().any(|f| f.path == r.path && f.is_alert() && f.severity >= Severity::Medium);
            r.excluded = tolerate && r.path != primary_id && (!r.verified || noisy);
        }
        let excluded: HashSet<&str> = reports.iter().filter(|r| r.excluded).map(|r| r.path.as_str()).collect();
        let relevant: Vec<&Finding> = findings.iter().filter(|f| !excluded.contains(f.path.as_str())).collect();
        let mut reasons: Vec<String> =
            summarize(relevant.iter().copied().filter(|f| f.severity == Severity::Critical && f.is_alert()))
                .into_iter()
                .map(
                    |(f, n)| {
                        if n > 1 {
                            format!("critical finding (x{n}): {f}")
                        } else {
                            format!("critical finding: {f}")
                        }
                    },
                )
                .collect();
        let sc = security_score(relevant.iter().copied());
        let any_critical = !reasons.is_empty();
        if !any_critical && sc > 0.0 && sc >= v.max_suspicion_score {
            reasons.push(format!("suspicion score {sc:.2} reached the limit {:.2}", v.max_suspicion_score));
        }
        let mut diversity = None;
        if !reports.is_empty() {
            if let Some(p) = reports.iter().find(|r| r.path == primary_id) {
                if !p.verified {
                    reasons.push(format!("primary path '{primary_id}' failed verification"));
                }
            }
            if m.multipath {
                let verified: Vec<usize> =
                    (0..reports.len()).filter(|&i| reports[i].verified && !reports[i].excluded).collect();
                if (verified.len() as u32) < v.min_verified_paths {
                    reasons.push(format!(
                        "{} verified path(s), policy requires {}",
                        verified.len(),
                        v.min_verified_paths
                    ));
                }
                if verified.len() >= 2 {
                    let hs: Vec<&[String]> = verified.iter().map(|&i| hops[i].as_slice()).collect();
                    diversity = min_pairwise_diversity(&hs);
                    if let Some(d) = diversity {
                        if v.min_verified_paths >= 2 && d < v.min_path_diversity {
                            reasons.push(format!(
                                "path diversity {d:.2} is below the required {:.2}",
                                v.min_path_diversity
                            ));
                        }
                    }
                }
            }
        }
        Decision { allow: reasons.is_empty(), reasons, score: sc, diversity }
    }

    fn close(&self, path: &mut dyn Path, session: &Session) {
        let tag = close_mac(&session.keys.probe, &session.id);
        let _ = path.exchange(&Message::Close { session_id: session.id, mac: tag }.encode());
    }

    fn canary_enabled(&self) -> bool {
        let m = &self.policy.mechanisms;
        m.canary || m.active_decoys
    }

    /// Ask the canary source about every token issued so far in this send (this attempt's and earlier ones'),
    /// nothing else. Each touch taints the path that carried the token. Returns the findings that bear on an attempt
    /// using the paths in `used`, and whether the answer can be trusted. Touches of tokens carried on paths outside
    /// `used` (earlier attempts) are recorded in the report directly.
    fn poll_canaries(
        &self,
        sc: &mut SendCanaries,
        used: &HashSet<String>,
        n: u32,
        rep: &mut SendReport,
    ) -> (Vec<Finding>, bool) {
        if !self.canary_enabled() || sc.tokens.is_empty() {
            return (Vec::new(), true);
        }
        let mine: HashSet<String> = sc.tokens.keys().cloned().collect();
        match self.canary.poll(&mine) {
            Ok(hits) => {
                let mut findings = Vec::new();
                for hit in hits {
                    let Some(info) = sc.tokens.get(&hit.token).cloned() else { continue };
                    let f = Finding::new(
                        FindingKind::CanaryTriggered,
                        Severity::Critical,
                        "session",
                        format!(
                            "{} token {} carried on path '{}' touched by {}",
                            info.label, hit.token, info.path, hit.source
                        ),
                    );
                    if sc.taint(&info.path) {
                        rep.log(format!(
                            "attempt {n}: path '{}' tainted (carried a touched canary token); later attempts leave it out",
                            info.path
                        ));
                    }
                    if used.contains(&info.path) {
                        findings.push(f);
                    } else {
                        rep.log(format!("attempt {n}: touch of an earlier attempt's token on a path not in use: {f}"));
                        rep.findings.push(f);
                    }
                }
                (findings, true)
            }
            Err(e) => (vec![self.canary_failure(&e)], false),
        }
    }

    fn canary_failure(&self, e: &CanaryError) -> Finding {
        // A bad signature is evidence of tampering. An outage is only blindness, which
        // becomes blocking when the policy requires canary visibility.
        let severity = match e {
            CanaryError::Untrusted(_) => Severity::Critical,
            CanaryError::Unavailable(_) if self.policy.verification.canary_required => Severity::Critical,
            CanaryError::Unavailable(_) => Severity::Medium,
        };
        Finding::new(FindingKind::CanarySourceFailure, severity, "session", e.to_string())
    }

    fn attempt(
        &self,
        payload: &[u8],
        paths: &mut [Box<dyn Path>],
        order: &[usize],
        det: &mut Detector,
        sc: &mut SendCanaries,
        rep: &mut SendReport,
    ) -> AttemptResult {
        let n = rep.attempts;
        let primary = order[0];
        let primary_id = paths[primary].id().to_string();
        rep.log(format!("attempt {n}: handshake via '{primary_id}'"));
        let mut session = match self.handshake(&mut *paths[primary]) {
            Ok(s) => s,
            Err(HandshakeError::Busy) => {
                rep.log(format!("attempt {n}: receiver answered Busy on '{primary_id}'"));
                rep.findings.push(Finding::new(
                    FindingKind::ReceiverBusy,
                    Severity::Low,
                    &primary_id,
                    "hello answered Busy (unauthenticated)",
                ));
                return AttemptResult::Busy;
            }
            Err(HandshakeError::Unreachable(e)) => {
                rep.log(format!("attempt {n}: hello got no answer on '{primary_id}': {e}"));
                rep.findings.push(Finding::new(
                    FindingKind::NoReply,
                    Severity::Medium,
                    &primary_id,
                    format!("hello: {e}"),
                ));
                return AttemptResult::HandshakeFailed;
            }
            Err(HandshakeError::Failed(e) | HandshakeError::Refused(e)) => {
                rep.log(format!("attempt {n}: handshake failed on '{primary_id}': {e}"));
                rep.findings.push(Finding::new(FindingKind::HandshakeFailure, Severity::Critical, &primary_id, e));
                return AttemptResult::HandshakeFailed;
            }
        };
        rep.session_id = session.id;
        rep.log(format!(
            "attempt {n}: receiver authenticated, fresh session keys derived (protocol version {})",
            session.version
        ));
        if self.pins.pins().len() > 1 {
            let which = if Some(&session.recipient) == self.pins.pins().first() { "primary" } else { "backup" };
            rep.log(format!("attempt {n}: receiver key {} ({which} pin)", session.recipient.fingerprint()));
        }

        let kinds = self.kinds();
        let mut issuer = CanaryIssuer::new(session.keys.canary);
        let mut reports: Vec<PathReport> = Vec::new();
        let mut hops: Vec<Vec<String>> = Vec::new();
        let mut findings: Vec<Finding> = Vec::new();
        let mut canary_ok = true;
        let mut register_error: Option<CanaryError> = None;
        let targets: Vec<usize> = if self.policy.mechanisms.multipath { order.to_vec() } else { vec![primary] };
        let used: HashSet<String> = targets.iter().map(|&i| paths[i].id().to_string()).collect();
        if !kinds.is_empty() {
            if self.canary_enabled() {
                // Register before any bait leaves, so an external service can ignore
                // tokens nobody asked it to watch.
                let planned = targets.len() * self.policy.verification.probes_per_path as usize;
                if let Err(e) = self.canary.register(&issuer.preview(planned)) {
                    canary_ok = false;
                    rep.log(format!("attempt {n}: canary registration failed: {e}"));
                    register_error = Some(e);
                }
            }
            for &pi in &targets {
                let (pr, fs) = self.probe_path(&mut *paths[pi], &mut session, &kinds, &mut issuer, det);
                rep.log(format!(
                    "attempt {n}: probed '{}': {}/{} valid, {} finding(s)",
                    pr.path,
                    pr.probes_ok,
                    pr.probes_sent,
                    fs.len()
                ));
                hops.push(paths[pi].hops().to_vec());
                reports.push(pr);
                findings.extend(fs);
            }
        } else {
            rep.log(format!("attempt {n}: no verification mechanisms enabled"));
        }
        let issued: HashMap<String, TokenInfo> = issuer
            .issued()
            .iter()
            .map(|(t, label)| {
                let path = issuer.path_of(t).unwrap_or(&primary_id).to_string();
                (t.clone(), TokenInfo { label: label.clone(), path })
            })
            .collect();
        sc.tokens.extend(issued.iter().map(|(t, i)| (t.clone(), i.clone())));
        if let Ok(mut reg) = self.registry.lock() {
            reg.remember(session.id, issued);
        }
        let (cf, polled_ok) = self.poll_canaries(sc, &used, n, rep);
        // One outage is one finding: a failed registration is only recorded separately
        // when the later poll worked (otherwise the poll failure already says it).
        if let (Some(e), true) = (&register_error, polled_ok) {
            findings.push(self.canary_failure(e));
        }
        findings.extend(cf);
        rep.canary_status = match (self.canary_enabled(), canary_ok && polled_ok) {
            (false, _) => CanaryStatus::NotUsed,
            (true, true) => CanaryStatus::Checked,
            (true, false) => CanaryStatus::Unchecked,
        };

        let decision = self.decide(&primary_id, &mut reports, &hops, &findings);
        rep.score = decision.score;
        rep.diversity = decision.diversity;
        rep.paths = reports;
        rep.findings.extend(findings);
        if !decision.allow {
            rep.reasons = decision.reasons.clone();
            for r in &decision.reasons {
                rep.log(format!("attempt {n}: WITHHELD: {r}"));
            }
            if self.policy.failure.close_session_on_failure {
                self.close(&mut *paths[primary], &session);
                rep.log(format!("attempt {n}: session closed, keys discarded"));
            }
            return AttemptResult::Withheld;
        }
        rep.reasons.clear();
        rep.released = true;
        rep.released_via = Some(primary_id.clone());
        rep.log(format!("attempt {n}: policy satisfied, releasing payload via '{primary_id}'"));

        let seq = 1u64;
        let aad = payload_aad(&session.id, &session.recipient.0, seq);
        let padded_len = if self.policy.padding.enabled {
            let t = padding::target_len(payload.len(), &self.policy.padding.buckets);
            rep.log(format!("attempt {n}: payload padded from {} to {t} bytes", payload.len()));
            t
        } else {
            payload.len()
        };
        let inner = padding::frame(payload, padded_len);
        let ct = match crypto::seal(&session.keys.payload, &crypto::seq_nonce(seq), &aad, &inner) {
            Ok(c) => c,
            Err(e) => {
                rep.log(format!("attempt {n}: encryption failed: {e}"));
                rep.released = false;
                return AttemptResult::Withheld;
            }
        };
        let req = Message::Payload { session_id: session.id, seq, ciphertext: ct.clone() }.encode();
        let ack = match paths[primary].exchange(&req) {
            Err(e) => Err(Finding::new(
                FindingKind::PayloadUnacknowledged,
                Severity::Medium,
                &primary_id,
                format!("no acknowledgement: {e}"),
            )),
            Ok(resp) => match resp.replies.first().map(|raw| Message::decode(raw)) {
                None => Err(Finding::new(
                    FindingKind::PayloadUnacknowledged,
                    Severity::Medium,
                    &primary_id,
                    "empty response",
                )),
                Some(Ok(Message::PayloadAck { session_id, seq: s, mac: tag })) => {
                    let valid = session_id == session.id
                        && s == seq
                        && util::ct_eq(&ack_mac(&session.keys.probe, &session.id, seq, &ct), &tag);
                    if valid {
                        Ok(())
                    } else {
                        Err(Finding::new(
                            FindingKind::PayloadAckInvalid,
                            Severity::Critical,
                            &primary_id,
                            "acknowledgement MAC invalid",
                        ))
                    }
                }
                // A Reject is not authenticated, so it proves nothing about whether the
                // receiver kept the payload. Report it, but never treat it as "safe to resend".
                Some(Ok(Message::Reject { code })) => Err(Finding::new(
                    FindingKind::PayloadRejected,
                    Severity::Critical,
                    &primary_id,
                    format!("receiver rejected the payload ({code:?}); it was altered in transit or refused"),
                )),
                Some(_) => Err(Finding::new(
                    FindingKind::PayloadAckInvalid,
                    Severity::Critical,
                    &primary_id,
                    "unparseable response to payload",
                )),
            },
        };
        let acked = ack.is_ok();
        let (late, _) = self.poll_canaries(sc, &used, n, rep);
        let mut exposed = false;
        for f in late.into_iter().filter(|f| f.kind == FindingKind::CanaryTriggered) {
            rep.log(format!("attempt {n}: canary triggered after release (session may be exposed): {f}"));
            rep.findings.push(f);
            exposed = true;
        }
        if exposed {
            if let Ok(mut reg) = self.registry.lock() {
                if !reg.compromised.contains(&session.id) {
                    reg.compromised.push(session.id);
                }
            }
        }
        if acked {
            rep.log(format!("attempt {n}: payload acknowledged by authenticated receiver"));
            self.close(&mut *paths[primary], &session);
            AttemptResult::Delivered
        } else {
            if let Err(f) = ack {
                rep.log(format!("attempt {n}: payload not acknowledged: {f}"));
                rep.findings.push(f);
            }
            // The session is invalidated: closed and its keys dropped. No automatic retry,
            // because the receiver may already hold the data.
            self.close(&mut *paths[primary], &session);
            rep.log(format!("attempt {n}: delivery unconfirmed; session closed, not retried"));
            AttemptResult::DeliveryUnconfirmed
        }
    }
}

/// Median of the values, or `None` when empty. Sorts in place.
/// Outcome of the `TransportSplit` decision for one path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitTest {
    /// Gap samples used.
    pub n: usize,
    /// Median gap in milliseconds.
    pub median_ms: f64,
    /// Robust spread of the gaps: 1.4826 times the median absolute deviation (estimates the standard
    /// deviation for normal noise), in milliseconds.
    pub spread_ms: f64,
    /// `max(floor, z * 1.2533 * spread / sqrt(n))`: the floor, or z standard errors of the median.
    pub threshold_ms: f64,
    /// The median gap reached the threshold.
    pub noted: bool,
}

/// Decide the `TransportSplit` diagnostic from gap samples (request/reply time minus connect time, in
/// milliseconds). Returns `None` when the diagnostic is off (`floor_ms <= 0`) or there are fewer than
/// `min_n` samples.
///
/// A fixed threshold is inside the noise on a jittery path: each gap is the difference of two round trips,
/// so its spread is about 1.4 times the per-round-trip jitter (test-4: 20 to 60% false notes on a direct
/// link at 5 to 8 ms jitter). Here the threshold grows with the measured spread of the gaps and shrinks
/// with more samples. Median and MAD keep one retransmitted segment or SYN from deciding the outcome.
pub fn transport_split_test(gaps_ms: &[f64], floor_ms: f64, z: f64, min_n: usize) -> Option<SplitTest> {
    if floor_ms <= 0.0 || gaps_ms.len() < min_n.max(2) {
        return None;
    }
    let mut g = gaps_ms.to_vec();
    let m = median(&mut g)?;
    let mut dev: Vec<f64> = g.iter().map(|x| (x - m).abs()).collect();
    let spread = 1.4826 * median(&mut dev)?;
    let n = g.len();
    let threshold = floor_ms.max(z * 1.2533 * spread / (n as f64).sqrt());
    Some(SplitTest { n, median_ms: m, spread_ms: spread, threshold_ms: threshold, noted: m >= threshold })
}

fn median(v: &mut [f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 })
}

#[cfg(test)]
mod split_tests {
    use super::transport_split_test;

    /// Deterministic normal samples (LCG plus Box-Muller), so the rates below do not flake.
    struct Noise(u64);
    impl Noise {
        fn uniform(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
        }
        fn normal(&mut self, mean: f64, sd: f64) -> f64 {
            let (u1, u2) = (self.uniform(), self.uniform());
            mean + sd * (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
        }
    }

    /// Share of trials noted, each trial being `n` gaps of `mean` ms with normal noise `sd`.
    fn rate(mean: f64, sd: f64, n: usize, floor: f64, z: f64, min_n: usize, seed: u64) -> f64 {
        let mut rng = Noise(seed);
        let trials = 4000;
        let noted = (0..trials)
            .filter(|_| {
                let g: Vec<f64> = (0..n).map(|_| rng.normal(mean, sd)).collect();
                transport_split_test(&g, floor, z, min_n).is_some_and(|t| t.noted)
            })
            .count();
        noted as f64 / trials as f64
    }

    #[test]
    fn off_or_too_few_samples_gives_no_decision() {
        assert!(transport_split_test(&[50.0; 8], 0.0, 3.0, 8).is_none());
        assert!(transport_split_test(&[50.0; 7], 5.0, 3.0, 8).is_none());
        assert!(transport_split_test(&[50.0], 5.0, 3.0, 1).is_none(), "one sample never decides");
    }

    #[test]
    fn steady_gap_above_the_floor_is_noted_and_below_is_not() {
        let t = transport_split_test(&[12.0; 8], 5.0, 3.0, 8).unwrap();
        assert!(t.noted && t.spread_ms == 0.0 && t.threshold_ms == 5.0, "{t:?}");
        assert!(!transport_split_test(&[1.0; 8], 5.0, 3.0, 8).unwrap().noted);
    }

    #[test]
    fn jitter_no_longer_produces_notes_on_a_direct_link() {
        // Defaults: 10 samples, z = 4, 5 ms floor. Direct link, wan-like profile: each gap is the difference of two round trips with about 7 ms
        // jitter each, so its noise is about 10 ms; true gap 0.3 ms of receiver processing.
        let old = rate(0.3, 10.0, 3, 5.0, 0.0001, 2, 1); // fixed 5 ms threshold, 3 probes (before this change)
        let new = rate(0.3, 10.0, 10, 5.0, 4.0, 10, 1);
        assert!(old > 0.15, "old rule should be noisy here: {old}");
        assert!(new < 0.01, "false notes {new}");
        // Lossy-like profile: 8 ms jitter per direction.
        assert!(rate(0.3, 16.0, 10, 5.0, 4.0, 10, 2) < 0.01);
    }

    #[test]
    fn a_tcp_terminating_relay_is_still_noted() {
        // Relay half way along a wan-like path: the gap is about one relay-to-receiver round trip (40 ms).
        assert!(rate(40.0, 10.0, 10, 5.0, 4.0, 10, 3) > 0.99);
        // Clean path, user-space relay adding 2 ms: below the 5 ms floor (documented limit), noted with a
        // 1 ms floor.
        assert_eq!(rate(2.0, 0.1, 10, 5.0, 4.0, 10, 4), 0.0);
        assert!(rate(2.0, 0.1, 10, 1.0, 4.0, 10, 4) > 0.99);
    }

    #[test]
    fn one_retransmission_does_not_decide() {
        let mut g = vec![0.4, 0.2, 0.5, 0.3, 0.6, 0.1, 0.4, 0.3, 0.5, 0.2];
        g[3] = 210.0; // one data segment retransmitted after a 200 ms timeout
        assert!(!transport_split_test(&g, 5.0, 4.0, 10).unwrap().noted);
        g[0] = -1000.0; // and one SYN retransmitted (connect 1 s longer, so the gap is negative)
        assert!(!transport_split_test(&g, 5.0, 4.0, 10).unwrap().noted);
    }
}
