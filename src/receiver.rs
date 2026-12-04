//! Receiver state machine.
//!
//! The receiver never panics on network input. Every malformed or
//! unauthenticated request yields a `Reject`.

use crate::clock::{Clock, SystemClock};
use crate::crypto::{
    self, derive_session_keys, mac, mac_verify, sha256, Ephemeral, Identity, PublicIdentity, PublicKeys, SessionKeys,
    PUBLIC_KEYS_LEN,
};
use crate::error::{Error, Result};
use crate::extensions::Extensions;
use crate::handshake::{ack_input, hello_input, transcript, HelloFields};
use crate::limits::{AEAD_TAG_LEN, MAX_PAYLOAD_BYTES, MAX_PROBES_PER_SESSION};
use crate::message::{Message, ProbeId, ProbeKind, RejectCode, SessionId};
use crate::padding;
use crate::source::SourceGroup;
use crate::version;
use std::collections::{HashMap, HashSet, VecDeque};
use std::net::IpAddr;
use std::sync::Arc;
use zeroize::Zeroize;

/// Resource and freshness limits of a receiver.
///
/// Most (identity, source group) pairs whose hello counts are tracked in one window. A new pair
/// beyond this gets `Busy`; the map is cleared when the window rolls.
const MAX_TRACKED_PAIRS: usize = 65_536;

/// The defaults are the safe values. Every field can be **lowered** freely, but
/// `validate` rejects values above a hard ceiling, so configuration cannot
/// weaken the receiver beyond what the protocol allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiverConfig {
    /// Accepted difference between a hello timestamp and the receiver clock.
    pub max_clock_skew_secs: u64,
    /// Absolute lifetime of a session. Expired sessions are reclaimed.
    pub session_ttl_secs: u64,
    /// Concurrent sessions across all senders.
    pub max_sessions: usize,
    /// Concurrent sessions per sender identity.
    pub max_sessions_per_sender: usize,
    /// Length of the handshake rate-limit window.
    pub handshake_window_secs: u64,
    /// Global cap: hellos per window that reach signature verification without a known-good
    /// (identity, source) pair. Further such hellos get `Busy` until the window rolls. Sized for CPU:
    /// an unauthenticated hello costs about 60 us (assets/tests/handshake-cost-47277848506).
    pub max_handshakes_per_window: u32,
    /// Hellos per window for one (claimed identity, source group) pair that is not known-good.
    /// Source groups are IPv4 addresses and IPv6 /56 prefixes (`source::SourceGroup`).
    pub max_handshakes_per_pair: u32,
    /// How long a pair that completed a signed handshake stays known-good. Known-good pairs are not
    /// counted against the global cap, so a flood cannot lock out senders that have succeeded before.
    pub known_good_ttl_secs: u64,
    /// Most known-good pairs remembered. Only written after a valid signature from an authorized identity.
    pub known_good_capacity: usize,
    /// Accepted hellos remembered to stop replay inside the freshness window.
    pub replay_cache_capacity: usize,
    /// Largest plaintext payload accepted. Can be lowered, never raised past the
    /// protocol limit `MAX_PAYLOAD_BYTES`.
    pub max_payload_bytes: usize,
    /// Payload messages accepted per session.
    pub max_payloads_per_session: usize,
    /// Probes accepted per session.
    pub max_probes_per_session: usize,
    /// Delivered payloads held until the application calls `take_delivered`.
    /// When full the receiver answers `Busy` (backpressure) and keeps nothing new.
    pub max_delivered_items: usize,
    /// Total delivered plaintext bytes held until taken.
    pub max_delivered_bytes: usize,
    /// Lowest protocol version accepted. Raising it retires older versions.
    pub min_version: u8,
}

impl Default for ReceiverConfig {
    fn default() -> Self {
        Self {
            max_clock_skew_secs: 120,
            session_ttl_secs: 300,
            max_sessions: 1024,
            max_sessions_per_sender: 16,
            handshake_window_secs: 10,
            max_handshakes_per_window: 2048,
            max_handshakes_per_pair: 16,
            known_good_ttl_secs: 600,
            known_good_capacity: 4096,
            replay_cache_capacity: 16_384,
            max_payload_bytes: MAX_PAYLOAD_BYTES,
            max_payloads_per_session: 16,
            max_probes_per_session: MAX_PROBES_PER_SESSION,
            max_delivered_items: 64,
            max_delivered_bytes: 8 * 1024 * 1024,
            min_version: version::DEFAULT_MIN,
        }
    }
}

impl ReceiverConfig {
    /// Hard ceilings. A configuration above any of these is invalid.
    pub const SKEW_CEILING: u64 = 300;
    /// Hard ceiling for `session_ttl_secs`.
    pub const TTL_CEILING: u64 = 3_600;
    /// Hard ceiling for `max_sessions`.
    pub const SESSIONS_CEILING: usize = 65_536;
    /// Hard ceiling for `replay_cache_capacity`.
    pub const REPLAY_CEILING: usize = 1 << 20;
    /// Hard ceiling for `max_payloads_per_session`.
    pub const PAYLOADS_PER_SESSION_CEILING: usize = 1_024;
    /// Hard ceiling for `max_delivered_items`.
    pub const DELIVERED_ITEMS_CEILING: usize = 4_096;
    /// Hard ceiling for `max_delivered_bytes`.
    pub const DELIVERED_BYTES_CEILING: usize = 64 * 1024 * 1024;

    /// Check every field against its floor (1) and ceiling.
    pub fn validate(&self) -> Result<()> {
        let bad = |m: &str| Err(Error::Policy(format!("receiver config: {m}")));
        if self.max_clock_skew_secs == 0 || self.max_clock_skew_secs > Self::SKEW_CEILING {
            return bad("max_clock_skew_secs must be 1..=300");
        }
        if self.session_ttl_secs == 0 || self.session_ttl_secs > Self::TTL_CEILING {
            return bad("session_ttl_secs must be 1..=3600");
        }
        if self.max_sessions == 0 || self.max_sessions > Self::SESSIONS_CEILING {
            return bad("max_sessions must be 1..=65536");
        }
        if self.max_sessions_per_sender == 0 || self.max_sessions_per_sender > self.max_sessions {
            return bad("max_sessions_per_sender must be 1..=max_sessions");
        }
        if self.handshake_window_secs == 0 || self.handshake_window_secs > 3_600 {
            return bad("handshake_window_secs must be 1..=3600");
        }
        if self.max_handshakes_per_window == 0 {
            return bad("max_handshakes_per_window must be at least 1");
        }
        if self.max_handshakes_per_pair == 0 {
            return bad("max_handshakes_per_pair must be at least 1");
        }
        if self.known_good_ttl_secs > 86_400 {
            return bad("known_good_ttl_secs must be 0..=86400 (0 disables the known-good bypass)");
        }
        if self.known_good_capacity > 65_536 {
            return bad("known_good_capacity must be 0..=65536");
        }
        if self.replay_cache_capacity == 0 || self.replay_cache_capacity > Self::REPLAY_CEILING {
            return bad("replay_cache_capacity must be 1..=1048576");
        }
        if self.max_payload_bytes == 0 || self.max_payload_bytes > MAX_PAYLOAD_BYTES {
            return bad("max_payload_bytes must be 1..=262144");
        }
        if self.max_payloads_per_session == 0 || self.max_payloads_per_session > Self::PAYLOADS_PER_SESSION_CEILING {
            return bad("max_payloads_per_session must be 1..=1024");
        }
        if self.max_probes_per_session == 0 || self.max_probes_per_session > MAX_PROBES_PER_SESSION {
            return bad("max_probes_per_session must be 1..=1024");
        }
        if self.max_delivered_items == 0 || self.max_delivered_items > Self::DELIVERED_ITEMS_CEILING {
            return bad("max_delivered_items must be 1..=4096");
        }
        if self.max_delivered_bytes < self.max_payload_bytes || self.max_delivered_bytes > Self::DELIVERED_BYTES_CEILING
        {
            return bad("max_delivered_bytes must be max_payload_bytes..=67108864");
        }
        if version::accepted(self.min_version).is_empty() {
            return bad("min_version must name an implemented protocol version");
        }
        Ok(())
    }
}

struct RecvSession {
    created_at: u64,
    sender: [u8; 32],
    keys: SessionKeys,
    last_seq: u64,
    payloads: usize,
    seen_probes: HashSet<ProbeId>,
}

/// AAD binding a payload to its session, receiver and sequence number.
pub fn payload_aad(session_id: &SessionId, recipient: &[u8; 32], seq: u64) -> Vec<u8> {
    let mut v = b"pathguard/v1/payload".to_vec();
    v.extend_from_slice(session_id);
    v.extend_from_slice(recipient);
    v.extend_from_slice(&seq.to_be_bytes());
    v
}

/// Who may open sessions with a receiver.
///
/// Authentication (a valid Ed25519 signature) proves which key signed the hello.
/// Authorization decides whether that key is allowed to send to this receiver.
/// They are separate checks, and a receiver is **deny-by-default**: until a
/// policy is configured, no sender is accepted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SenderPolicy {
    /// Accept nobody. The default.
    #[default]
    DenyAll,
    /// Accept only these sender identities.
    AllowList(HashSet<[u8; 32]>),
    /// Accept any sender that proves possession of its key. Only appropriate for
    /// public services or tests, because it provides authentication without
    /// authorization.
    AllowAnyAuthenticated,
}

impl SenderPolicy {
    /// Is this sender identity authorized?
    pub fn permits(&self, sender: &[u8; 32]) -> bool {
        match self {
            SenderPolicy::DenyAll => false,
            SenderPolicy::AllowList(set) => set.contains(sender),
            SenderPolicy::AllowAnyAuthenticated => true,
        }
    }
}

/// Counters describing what the receiver has refused. Local only: nothing here
/// is sent over the network, so it does not give a remote attacker an oracle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceiverStats {
    /// Hellos claiming an identity the policy does not permit. Checked before the signature, so
    /// these cost one hash and no budget (changed in #26; before, only signed hellos were counted).
    pub rejected_unauthorized: u64,
    /// Hellos in a version this receiver does not accept (answered with `VersionReject`).
    pub rejected_version: u64,
    /// Hellos refused by the downgrade check.
    pub rejected_downgrade: u64,
    /// Hellos outside the freshness window.
    pub rejected_stale: u64,
    /// Hellos replayed inside the freshness window.
    pub rejected_replayed_hello: u64,
    /// Hellos from a permitted identity whose signature did not verify.
    pub rejected_bad_signature: u64,
    /// Hellos admitted past the global cap because their (identity, source) pair is known-good.
    pub admitted_known_good: u64,
    /// Hellos refused by a handshake budget (per pair or global).
    pub rejected_rate_limited: u64,
    /// Hellos refused because a session or replay-cache cap was reached.
    pub rejected_capacity: u64,
    /// Sessions reclaimed after their lifetime ended.
    pub sessions_expired: u64,
}

/// Receiver endpoint.
pub struct Receiver {
    identity: Identity,
    /// Own public keys in wire form, and their id, computed once.
    my_pk: Box<[u8; PUBLIC_KEYS_LEN]>,
    my_id: PublicIdentity,
    policy: SenderPolicy,
    config: ReceiverConfig,
    clock: Arc<dyn Clock>,
    stats: ReceiverStats,
    /// Digest of each accepted hello, with the time after which it is stale anyway.
    replay_cache: HashMap<[u8; 32], u64>,
    window_start: u64,
    window_count: u32,
    /// Hellos this window per (claimed identity, source group). Cleared when the window rolls.
    pair_counts: HashMap<([u8; 32], SourceGroup), u32>,
    /// Pairs that completed a signed handshake, with the time they stop being known-good.
    known_good: HashMap<([u8; 32], SourceGroup), u64>,
    last_sweep: u64,
    sessions: HashMap<SessionId, RecvSession>,
    delivered: VecDeque<Vec<u8>>,
    delivered_bytes: usize,
}

impl Receiver {
    /// New receiver. It is **deny-by-default**: configure who may send with
    /// [`Receiver::allow_sender`] or [`Receiver::set_sender_policy`].
    pub fn new(identity: Identity) -> Self {
        let keys = identity.public_keys();
        Self {
            my_pk: keys.to_bytes(),
            my_id: keys.id(),
            identity,
            policy: SenderPolicy::DenyAll,
            config: ReceiverConfig::default(),
            clock: Arc::new(SystemClock),
            stats: ReceiverStats::default(),
            replay_cache: HashMap::new(),
            window_start: 0,
            window_count: 0,
            pair_counts: HashMap::new(),
            known_good: HashMap::new(),
            last_sweep: 0,
            sessions: HashMap::new(),
            delivered: VecDeque::new(),
            delivered_bytes: 0,
        }
    }
    /// Use a specific clock (tests and simulation).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }
    /// Use explicit limits. Fails if any value is outside its allowed range.
    pub fn with_config(mut self, config: ReceiverConfig) -> Result<Self> {
        config.validate()?;
        self.config = config;
        Ok(self)
    }
    /// Active limits.
    pub fn config(&self) -> &ReceiverConfig {
        &self.config
    }
    /// Reclaim expired sessions and stale replay-cache entries now. Called
    /// automatically (at most once per second) on every request.
    pub fn maintain(&mut self) {
        let now = self.clock.unix_secs();
        self.sweep(now);
    }
    fn remember_known_good(&mut self, pair: ([u8; 32], SourceGroup), now: u64) {
        let ttl = self.config.known_good_ttl_secs;
        let cap = self.config.known_good_capacity;
        if ttl == 0 || cap == 0 {
            return;
        }
        if self.known_good.len() >= cap && !self.known_good.contains_key(&pair) {
            self.known_good.retain(|_, until| *until > now);
            if self.known_good.len() >= cap {
                // Evict the entry closest to expiry. Only signed handshakes reach this point.
                if let Some(oldest) = self.known_good.iter().min_by_key(|(_, until)| **until).map(|(k, _)| *k) {
                    self.known_good.remove(&oldest);
                }
            }
        }
        self.known_good.insert(pair, now.saturating_add(ttl));
    }

    fn sweep(&mut self, now: u64) {
        if now == self.last_sweep {
            return;
        }
        self.last_sweep = now;
        let ttl = self.config.session_ttl_secs;
        let before = self.sessions.len();
        self.sessions.retain(|_, s| s.created_at.saturating_add(ttl) > now);
        self.stats.sessions_expired += (before - self.sessions.len()) as u64;
        self.replay_cache.retain(|_, expires| *expires > now);
        self.known_good.retain(|_, until| *until > now);
    }
    /// Replace the authorization policy. Sessions of senders the new policy no
    /// longer permits are closed immediately.
    pub fn set_sender_policy(&mut self, policy: SenderPolicy) {
        self.policy = policy;
        let policy = &self.policy;
        self.sessions.retain(|_, s| policy.permits(&s.sender));
    }
    /// Permit one sender identity. If the current policy is not an allow-list
    /// (deny-all, or allow-any-authenticated), it becomes an allow-list
    /// containing just this identity, so calling this never widens access.
    pub fn allow_sender(&mut self, sender: PublicIdentity) {
        match &mut self.policy {
            SenderPolicy::AllowList(set) => {
                set.insert(sender.0);
            }
            other => *other = SenderPolicy::AllowList(HashSet::from([sender.0])),
        }
    }
    /// Remove a sender from the allow-list (key revocation or rotation) and
    /// close its live sessions. Returns false if the identity was not listed.
    pub fn revoke_sender(&mut self, sender: &PublicIdentity) -> bool {
        let removed = match &mut self.policy {
            SenderPolicy::AllowList(set) => set.remove(&sender.0),
            _ => false,
        };
        self.sessions.retain(|_, s| s.sender != sender.0);
        removed
    }
    /// Accept any sender that proves possession of its key. Explicit opt-out of
    /// authorization; see [`SenderPolicy::AllowAnyAuthenticated`].
    pub fn allow_any_authenticated_sender(&mut self) {
        self.policy = SenderPolicy::AllowAnyAuthenticated;
    }
    /// Current authorization policy.
    pub fn sender_policy(&self) -> &SenderPolicy {
        &self.policy
    }
    /// Accepted hellos currently remembered for replay protection.
    pub fn replay_cache_len(&self) -> usize {
        self.replay_cache.len()
    }
    /// Refusal counters.
    pub fn stats(&self) -> &ReceiverStats {
        &self.stats
    }
    /// Receiver public identity.
    pub fn public(&self) -> PublicIdentity {
        self.my_id
    }
    /// Take payloads delivered so far. This is the consumer side of the bounded
    /// delivery queue: until it is called, the queue keeps filling up to its limit.
    pub fn take_delivered(&mut self) -> Vec<Vec<u8>> {
        self.delivered_bytes = 0;
        std::mem::take(&mut self.delivered).into()
    }
    /// Payloads currently waiting to be taken.
    pub fn delivered_len(&self) -> usize {
        self.delivered.len()
    }
    /// Plaintext bytes currently waiting to be taken.
    pub fn delivered_bytes(&self) -> usize {
        self.delivered_bytes
    }
    /// Number of live sessions.
    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    /// Handle one request and return the encoded response. The source is unknown, so every request
    /// shares one source group; transports should call [`Receiver::handle_from`].
    pub fn handle(&mut self, request: &[u8]) -> Vec<u8> {
        self.handle_from(request, None)
    }

    /// Handle one request from `source` and return the encoded response.
    pub fn handle_from(&mut self, request: &[u8], source: Option<IpAddr>) -> Vec<u8> {
        let now = self.clock.unix_secs();
        self.sweep(now);
        let group = SourceGroup::of_opt(source);
        let reply = match Message::decode(request) {
            Ok(m) => match self.dispatch(m, now, group) {
                Ok(r) => r,
                Err(code) => Message::Reject { code },
            },
            Err(Error::TooLarge) => Message::Reject { code: RejectCode::TooLarge },
            Err(Error::UnsupportedVersion(_)) => {
                self.stats.rejected_version += 1;
                Message::VersionReject { versions: version::accepted(self.config.min_version) }
            }
            Err(_) => Message::Reject { code: RejectCode::BadRequest },
        };
        reply.encode()
    }

    fn dispatch(&mut self, msg: Message, now: u64, group: SourceGroup) -> std::result::Result<Message, RejectCode> {
        match msg {
            Message::Hello {
                version,
                max_version,
                session_id,
                timestamp,
                sender_eph,
                kem_ek,
                sender_pk,
                recipient,
                extensions,
                sig,
            } => {
                let me = self.my_id.0;
                if recipient != me {
                    return Err(RejectCode::AuthFailed);
                }
                // 0. Version. Both bytes are signed, so a hello that passes the signature check
                //    below carries the versions its sender chose (see `version`).
                let accepted = version::accepted(self.config.min_version);
                match version::check_hello(version, max_version, &accepted) {
                    Ok(()) => {}
                    Err(version::Refusal::Inconsistent) => return Err(RejectCode::BadRequest),
                    Err(version::Refusal::Unsupported) => {
                        self.stats.rejected_version += 1;
                        return Ok(Message::VersionReject { versions: accepted });
                    }
                    Err(version::Refusal::Downgrade) => {
                        self.stats.rejected_downgrade += 1;
                        return Err(RejectCode::Downgrade);
                    }
                }
                //    Extensions: a critical one this build does not know refuses the hello (`extensions`).
                if extensions.unknown_critical(crate::extensions::KNOWN).is_some() {
                    return Err(RejectCode::UnsupportedExtension);
                }
                // Cheap checks first, so unauthenticated traffic costs little.
                // 1. Freshness: the timestamp is signed, so a captured hello is only
                //    replayable inside this window.
                if timestamp.abs_diff(now) > self.config.max_clock_skew_secs {
                    self.stats.rejected_stale += 1;
                    return Err(RejectCode::Stale);
                }
                // 2. Authorization by identity id, before any signature work or budget use. The id
                //    is a hash of the claimed public keys, so a hello from an identity the policy
                //    does not permit costs one SHA-256 and nothing else. A hello that copies a
                //    permitted identity's public keys passes here and fails the signature check.
                let sender_keys = PublicKeys::from_bytes(&sender_pk);
                let sender_id = sender_keys.id().0;
                if !self.policy.permits(&sender_id) {
                    self.stats.rejected_unauthorized += 1;
                    return Err(RejectCode::AuthFailed);
                }
                // 3. Budgets (fixed window): per (identity, source group), then the global cap, which
                //    pairs that completed a signed handshake recently do not count against.
                if now.saturating_sub(self.window_start) >= self.config.handshake_window_secs {
                    self.window_start = now;
                    self.window_count = 0;
                    self.pair_counts.clear();
                }
                //    Known-good pairs skip both: their rate is bounded by the transport's per-source limit,
                //    as before #26 (bench run 47286893390 showed a per-pair cap of 16 throttling a
                //    legitimate sender that sent more than 16 messages per window).
                let pair = (sender_id, group);
                let known_good = self.known_good.get(&pair).is_some_and(|&until| until > now);
                if known_good {
                    self.stats.admitted_known_good += 1;
                } else {
                    let used = self.pair_counts.get(&pair).copied().unwrap_or(0);
                    if used >= self.config.max_handshakes_per_pair
                        || (used == 0 && self.pair_counts.len() >= MAX_TRACKED_PAIRS)
                    {
                        self.stats.rejected_rate_limited += 1;
                        return Err(RejectCode::Busy);
                    }
                    if self.window_count >= self.config.max_handshakes_per_window {
                        self.stats.rejected_rate_limited += 1;
                        return Err(RejectCode::Busy);
                    }
                    self.window_count += 1;
                    *self.pair_counts.entry(pair).or_insert(0) += 1;
                }
                // 4. Replay: a hello that was already accepted stays rejected for as
                //    long as its timestamp is still fresh, even after its session closed.
                let hi = hello_input(&HelloFields {
                    version,
                    max_version,
                    session_id: &session_id,
                    timestamp,
                    sender_eph: &sender_eph,
                    kem_ek: &kem_ek[..],
                    sender_pk: &sender_pk[..],
                    recipient: &recipient,
                    extensions: &extensions,
                });
                let digest = sha256(&[&hi]);
                if self.sessions.contains_key(&session_id) || self.replay_cache.contains_key(&digest) {
                    self.stats.rejected_replayed_hello += 1;
                    return Err(RejectCode::Replay);
                }
                // 5. Capacity. Fail closed: refuse new sessions rather than evict
                //    live ones, so a flood cannot push out legitimate sessions.
                if self.sessions.len() >= self.config.max_sessions
                    || self.replay_cache.len() >= self.config.replay_cache_capacity
                {
                    self.stats.rejected_capacity += 1;
                    return Err(RejectCode::Busy);
                }
                // 6. Authentication before any key agreement. The hybrid signature checks Ed25519
                //    first, so ML-DSA work is spent only on hellos signed with the sender's Ed25519 key.
                if !sender_keys.verify(&hi, &sig) {
                    self.stats.rejected_bad_signature += 1;
                    return Err(RejectCode::AuthFailed);
                }
                if self.sessions.values().filter(|s| s.sender == sender_id).count()
                    >= self.config.max_sessions_per_sender
                {
                    self.stats.rejected_capacity += 1;
                    return Err(RejectCode::Busy);
                }
                // Encapsulate to the sender's ML-KEM key. Done only after authentication and
                // authorization, so unauthenticated hellos cost no lattice arithmetic.
                let (kem_ct, mut kem_ss) = crypto::kem_encapsulate(&kem_ek).map_err(|_| RejectCode::BadRequest)?;
                let kem_ct = Box::new(kem_ct);
                let eph = Ephemeral::generate();
                let recv_eph = eph.public;
                let ack_ext = Extensions::none();
                let ai =
                    ack_input(version, &sha256(&[&hi]), &session_id, &recv_eph, &kem_ct[..], &self.my_pk[..], &ack_ext);
                let ack_sig = self.identity.sign(&ai);
                let mut dh = eph.agree(&sender_eph).map_err(|_| RejectCode::AuthFailed)?;
                let mut shared = Vec::with_capacity(64);
                shared.extend_from_slice(&dh);
                shared.extend_from_slice(&kem_ss);
                dh.zeroize();
                kem_ss.zeroize();
                let keys = derive_session_keys(&shared, &transcript(&hi, &ai));
                shared.zeroize();
                // A signed handshake from a permitted identity: this pair is known-good for a while.
                self.remember_known_good(pair, now);
                // Remember the hello until it would be rejected as stale anyway.
                self.replay_cache
                    .insert(digest, timestamp.saturating_add(self.config.max_clock_skew_secs).saturating_add(1));
                self.sessions.insert(
                    session_id,
                    RecvSession {
                        created_at: now,
                        sender: sender_id,
                        keys,
                        last_seq: 0,
                        payloads: 0,
                        seen_probes: HashSet::new(),
                    },
                );
                Ok(Message::HelloAck {
                    version,
                    session_id,
                    recv_eph,
                    kem_ct,
                    recv_pk: self.my_pk.clone(),
                    extensions: ack_ext,
                    sig: ack_sig,
                })
            }
            Message::Probe { session_id, probe_id, kind, seq, body, mac: tag } => {
                let s = self.sessions.get_mut(&session_id).ok_or(RejectCode::UnknownSession)?;
                if s.seen_probes.len() >= self.config.max_probes_per_session {
                    return Err(RejectCode::Busy);
                }
                let parts: [&[u8]; 6] = [b"probe", &session_id, &probe_id, &[kind as u8], &seq.to_be_bytes(), &body];
                if !mac_verify(&s.keys.probe, &parts, &tag) {
                    return Err(RejectCode::AuthFailed);
                }
                if !s.seen_probes.insert(probe_id) {
                    return Err(RejectCode::Replay);
                }
                let content = if kind == ProbeKind::PayloadLike {
                    let nonce = decoy_nonce(&probe_id);
                    crypto::open(&s.keys.decoy, &nonce, &session_id, &body).map_err(|_| RejectCode::AuthFailed)?
                } else {
                    body
                };
                let reply = reply_mac(&s.keys.probe, &session_id, &probe_id, seq, &content);
                Ok(Message::ProbeReply { session_id, probe_id, seq, mac: reply })
            }
            Message::Payload { session_id, seq, ciphertext } => {
                let me = self.my_id.0;
                let s = self.sessions.get_mut(&session_id).ok_or(RejectCode::UnknownSession)?;
                // Size first: reject before spending any crypto work or memory on it.
                // The plaintext is the data (padded or not) plus one marker byte (`padding`). The limit applies
                // to the padded length: the real length is only known after decryption.
                let plain_len = ciphertext.len().saturating_sub(AEAD_TAG_LEN + 1);
                if ciphertext.len() < AEAD_TAG_LEN + 1 || plain_len > self.config.max_payload_bytes {
                    return Err(RejectCode::TooLarge);
                }
                if seq == 0 || seq <= s.last_seq {
                    return Err(RejectCode::Replay);
                }
                if s.payloads >= self.config.max_payloads_per_session {
                    return Err(RejectCode::Busy);
                }
                // Backpressure: refuse, and keep nothing, while the delivery queue is
                // full. Checked before decryption so a refused payload does not consume
                // its sequence number and can be retried after the consumer catches up.
                if self.delivered.len() >= self.config.max_delivered_items
                    || self.delivered_bytes + plain_len > self.config.max_delivered_bytes
                {
                    return Err(RejectCode::Busy);
                }
                let aad = payload_aad(&session_id, &me, seq);
                let inner = crypto::open(&s.keys.payload, &crypto::seq_nonce(seq), &aad, &ciphertext)
                    .map_err(|_| RejectCode::AuthFailed)?;
                // Authentic but without a marker: a broken sender. Refused without consuming the sequence number.
                let plain = padding::unframe(&inner).map_err(|_| RejectCode::BadRequest)?.to_vec();
                s.last_seq = seq;
                s.payloads += 1;
                let ack = ack_mac(&s.keys.probe, &session_id, seq, &ciphertext);
                self.delivered_bytes += plain.len();
                self.delivered.push_back(plain);
                Ok(Message::PayloadAck { session_id, seq, mac: ack })
            }
            Message::Close { session_id, mac: tag } => {
                let s = self.sessions.get(&session_id).ok_or(RejectCode::UnknownSession)?;
                if !mac_verify(&s.keys.probe, &[b"close", &session_id], &tag) {
                    return Err(RejectCode::AuthFailed);
                }
                self.sessions.remove(&session_id);
                Ok(Message::Close { session_id, mac: [0; 32] })
            }
            _ => Err(RejectCode::BadRequest),
        }
    }
}

/// Nonce for payload-like decoys: the first 12 bytes of the unique probe id.
pub fn decoy_nonce(probe_id: &ProbeId) -> [u8; 12] {
    let mut n = [0u8; 12];
    n.copy_from_slice(&probe_id[..12]);
    n
}

/// MAC a receiver returns for a probe.
pub fn reply_mac(key: &[u8; 32], session_id: &SessionId, probe_id: &ProbeId, seq: u64, content: &[u8]) -> [u8; 32] {
    mac(key, &[b"reply", session_id, probe_id, &seq.to_be_bytes(), &sha256(&[content])])
}

/// MAC a receiver returns for a delivered payload.
pub fn ack_mac(key: &[u8; 32], session_id: &SessionId, seq: u64, ciphertext: &[u8]) -> [u8; 32] {
    mac(key, &[b"ack", session_id, &seq.to_be_bytes(), &sha256(&[ciphertext])])
}

/// MAC authorizing a session close.
pub fn close_mac(key: &[u8; 32], session_id: &SessionId) -> [u8; 32] {
    mac(key, &[b"close", session_id])
}
