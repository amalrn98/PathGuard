# Threat model

## Assets

1. Confidentiality and integrity of the payload.
2. Correct identification of the receiver.
3. Visibility into manipulation of the path (a detection goal, not a guarantee).

## Adversaries

| Adversary | Capability |
|---|---|
| Passive observer | Reads all traffic on one or more paths |
| Active on-path attacker | Drops, delays, duplicates, modifies, replays, injects |
| Impersonator | Answers on behalf of the receiver with its own keys |
| Relay attacker | Forwards every message verbatim between sender and the real receiver |
| Snooper | Reads plaintext it sees and acts on it (for example by using bait credentials) |
| Multi-path attacker | Controls some, but not all, independent paths |

Out of scope: compromise of either endpoint, theft of private keys, denial of service by a network attacker, global passive adversaries.

## What defends what

| Threat | Defence | Strength |
|---|---|---|
| Destination spoofing | Pinned receiver identity, signed ack | Cryptographic |
| Man in the middle | Authenticated ephemeral key agreement | Cryptographic |
| Payload modification | AEAD with identity-bound AAD | Cryptographic |
| Payload replay | Strictly increasing sequence, per-session keys | Cryptographic |
| Probe replay | Unique probe ids remembered by the receiver | Cryptographic |
| Hello replay to another receiver | Recipient inside the signed hello | Cryptographic |
| Hello replay to the same receiver | Signed timestamp, replay cache until the hello is stale | Cryptographic plus bounded state |
| Abandoned or exhausted sessions | Absolute session lifetime, session caps, fail-closed capacity | Resource bound |
| Handshake flood | Per-source-IP hello limit in the transport, then a global fixed-window limit in the receiver | Mitigation only, see below |
| Tampering with probes or replies | Probe and reply MACs | Cryptographic detection |
| Packet duplication | Duplicate reply finding (frame-level, so TCP retransmission cannot cause it) | Heuristic, weak; an alert |
| Timing manipulation | RTT baseline z-score | Path-quality note only, never an alert (see Alert classes) |
| Relay that terminates TCP | TransportSplit diagnostic: connect time against request/reply time | Diagnostic only; evaded by a relay that delays its own handshake replies |
| Snooping | Canary tokens in bait, honeypot polling; a touched token taints its path for the rest of the send, retries avoid it (#54) | Fires only if the attacker acts on it; a touch after release cannot undo the delivery |
| Single bad path | Multi-path verification and retry on another path | Depends on real path independence |
| Session exposure | Close, key discard, fresh handshake on retry | Procedural |

## Alert classes

Every finding is either **security evidence** or a **path-quality note** (`Finding::class()`).

* Security evidence needs an active party or a key holder: a MAC or signature that does not verify, an altered or
  unparseable reply, a rejected probe or payload, a duplicated reply frame, a touched canary, an untrusted canary answer.
  Only these are alerts, and only these count toward `max_suspicion_score`.
* Path-quality notes are what loss, delay and congestion produce without any attacker: a lost probe or hello, a slow
  reply, an unacknowledged payload, a `Busy` answer, a canary-source outage, the TransportSplit diagnostic.

Why: the network bench measured 12 to 25% false alerts (balanced) and about 50% (paranoid, multi-path) at 5% packet loss
when every finding counted (`assets/tests/test-2/`). An attacker who can only drop or delay packets could then raise
alerts at will and teach users to ignore them before a real attack. With the split, dropping and delaying can still
deny service (a path whose probes mostly fail is not verified, and nothing is released over it), but they cannot
produce an alert. Dropping probes is not detectable as an attack in any case: on its own it looks exactly like loss.
Measured after the change (`assets/tests/test-4/`): 0% honest false alerts at 0.5% and 5% loss in every policy, while
tampered, forged and replayed replies are still withheld 100%.

## Relay attacks

A relay forwards the handshake and every probe unchanged. All MACs verify, because the real receiver produced them. PathGuard cannot, and does not claim to, detect this. The relay still cannot read or alter the payload: it has no ephemeral secret, so it cannot derive the session keys. The only observable effect is extra latency, which is indistinguishable from a slow route. The scenario `passive-relay` encodes this expectation and its test asserts both facts.

Measured limit (research branch `research/endpoint-path-evidence`, `docs/research/03-rtt-study.md`): with a kernel IP forwarder in a network namespace, 90% detection at about 1% false positives needed an added round trip of about 0.5 ms at 0.5 ms RTT jitter and about 1 ms at 1.6 ms jitter, with 100 probes. PathGuard sends a few probes per path and keeps no trusted baseline, so its timing check should be read as a sanity check, not as relay detection. The name `interception_detection` in policy files is kept for compatibility; the property it provides is detection of active tampering.

A relay that **terminates TCP** (a user-space proxy) is different: it answers the TCP handshake itself, so the sender's connect
time ends at the relay while its request/reply time runs to the receiver. The sender records the gap per probe and adds a
`TransportSplit` note when the median gap reaches `max(cross_layer_gap_ms, cross_layer_z` standard errors of the median`)`,
from at least `cross_layer_min_probes` samples (defaults 5 ms, z = 4, 10 samples; timing probes top up the ordinary probes and
look the same on the wire). Scaling to the measured spread replaced a fixed 5 ms threshold that gave 7.5 to 60% false notes on
jittery direct links (`assets/tests/test-4/`). **Off by default** in `baseline` and `balanced`, on in `paranoid`: its timing
probes about double send latency (`assets/tests/test-5/`), which is too high a price for a note that a careful relay can
remove. Turn it on in a policy file with `cross_layer_gap_ms = 5.0`. In the research measurement (`docs/research/08-cross-layer-study.md`)
this caught a non-adaptive TCP-terminating relay with five probes in five of six conditions. It is a **diagnostic, never an alert**:
a relay that delays its own SYN-ACKs removes the gap completely (0 of 6 in the same study), a relay next to the receiver leaves only a
small gap, and a slow receiver can produce a gap with no relay at all. Kernel-level forwarders that do not terminate TCP leave no gap.

## Time of check, time of use

Verification and release are separate steps, so a path that passed every probe can still change behaviour before the payload crosses it. An attacker who behaves honestly toward probes and modifies only the payload defeats the *detection* layer completely. That is expected: probes never protected the payload.

The protection is cryptographic and independent of verification. The payload is sealed with ChaCha20-Poly1305 under a key only the authenticated receiver holds, with the session id, receiver identity and sequence number as associated data. Any modification, in any bit of ciphertext or tag, fails authentication at the receiver (`tests/toctou.rs` flips every bit of a ciphertext). The receiver delivers nothing and answers `Reject(AuthFailed)`.

What PathGuard does about it, by policy:

* **Classification:** the sender records `PayloadRejected` (Critical) against the path.
* **Session:** invalidated. The sender closes it and drops the keys. The receiver also does not burn the sequence number on a failed authentication, so forged ciphertexts cannot make it reject the real one.
* **No automatic retry.** A `Reject` is unauthenticated: an attacker can forge one after dropping a genuine acknowledgement, which would otherwise trick the sender into resending data the receiver already holds. The result is `DeliveryUnconfirmed`, and the application decides whether to resend.
* **Residual exposure:** the attacker can still deny service on that path. Confidentiality and integrity hold.

## Route changes

A new route with correct authentication is not an attack. PathGuard never treats a changed path, hop list or latency baseline as compromise on its own. Hop changes only matter for the diversity requirement.

## Known gaps

* **Traffic analysis (issue #23, `docs/TRAFFIC_ANALYSIS.md`):** opt-in payload padding (`[padding]`, on in `paranoid`) hides the exact payload length within a bucket; nothing else is hidden. Message tags, handshake sizes, public keys and identity ids, session ids, probe count and content (`pgprobe:` marker and bait, kept by owner decision), and timing (no jitter or cover traffic, by owner decision) stay visible, and so do withheld sends and retries. Payload-like decoys carry the probe tag and a fixed size, so they do not hide which message is the payload. PathGuard does not claim traffic-analysis resistance.
* **Probe confidentiality:** kinds 0 and 1 are intentionally readable (they are bait). An observer can tell a verification phase is happening.
* **Key management (`docs/KEY_MANAGEMENT.md`):** the encrypted identity file protects a copied file, not a running
  process or a weak passphrase. Revocation statements only remove trust, so a holder of a stolen pinned key can at worst
  revoke every pin (denial of service); revocations reach senders only as files the operator distributes, with no
  freshness check. The pin-set fallback after an unauthenticated `AuthFailed` can be forced by an on-path attacker, but
  only towards another pinned key.
* **Honeypot:** the in-process honeypot is for the simulator. Real deployments use the [canary service](CANARY_SERVICE.md). It is a small single-instance service with a shared symmetric key, and an outage lowers confidence (or withholds, with `canary_required`) rather than being treated as clean. Load limits (issue #26): 8 connections per source group, a 5 s whole-request deadline, 8 stored events per token; about 8 reconnecting sources can still keep it busy, so a public deployment needs a proxy in front (`docs/CANARY_SERVICE.md`).
* **Handshake flood (found by the network bench, run 47100584069).** The receiver's global handshake limit (then 256 hellos
  per 10 s; 2048 since issue #26) counted hellos before they are authenticated. One unauthenticated source could use up that budget and lock out every
  honest sender. The TCP transport now applies a per-source-IP limit first (`--per-ip-hellos`, default 64 per 10 s) and answers
  `Busy` itself; the sender reports this as `SendError::Busy` (CLI exit code 6), not as a handshake failure. What this does and
  does not fix:
  * It stops a **single source** from locking out others. Measured in bench run 47131782284 (`assets/tests/test-3/`):
    during a 400-per-second hello flood, 5% (clean), 20% (wan) and 58% (lossy) of honest sends reached the receiver
    without the limit, and 100% with it in every profile.
  * **Distributed floods (issue #26, fixed for allow-list receivers).** Until 2026-12-04 the global budget (256 per 10 s)
    counted every hello before authentication, so 4 or more source addresses could exhaust it. Now:
    * Authorization by identity id runs before any signature work, so hellos naming identities the receiver does not
      permit use no budget at all (`tests/fairness.rs`, `tests/tcp_transport.rs`).
    * Hellos that copy a permitted identity's public keys are limited to 16 per (identity, source group) per window and
      count against a global cap of 2048, sized for CPU (2048 x 60 us = 0.12 s per 10 s; run 47277848506).
    * Pairs that completed a signed handshake in the last 600 s are known-good and skip the global cap, so a flood of any
      size cannot lock out a sender from an address it has used before. Only the key holder can create such a pair.
    * **Residual 1:** a permitted sender making **first contact** from a new address while an attacker exhausts the global
      cap with copied public keys from more than 128 addresses (2048 / 16) gets `Busy` until the window rolls.
      Measured (run 47290039294, 600 hellos/s from 200 addresses): 10 of 30 first-contact sends delivered on clean, 25 of 30
      on wan; returning senders 30 of 30 in every variant (`assets/tests/dflood-README.md`).
    * **Residual 2:** a receiver running **`--allow-any`** has no allow-list, so random identities pass authorization;
      a flood above the global cap locks out first-contact senders (measured: 11 of 30 on clean, 26 of 30 on wan; returning
      senders unaffected). Use an allow-list where availability matters: with one, the same flood of strangers locked out
      nobody (30 of 30 for both classes on both profiles).
    * Deployments still need upstream protection for volumes the receiver should not see at all: firewall or provider
      filtering, connection limits in front of the listener. The receiver bounds its own CPU and memory, not link capacity.
  * Senders **behind one NAT address share** one budget, so a busy NAT can be throttled by its own honest users. Raise the limit
    or set it to 0 where many senders share an address.
  * Sources are grouped: one IPv4 address, or one IPv6 /56 prefix (issue #26), so rotating through the addresses of one
    IPv6 site does not multiply the budget. Past 65,536 tracked groups new groups are not tracked by the per-IP limit and
    only the receiver's budgets apply (memory is bounded on purpose).
  * `Busy` is unauthenticated, like every pre-handshake answer, so an on-path attacker can forge it. That is denial of service,
    which an on-path attacker can do anyway by dropping packets.
* **Clock dependence:** hello freshness needs loosely synchronized clocks (default window 120 s). An attacker who can move the receiver's clock can widen the replay window. Within the window, replay is blocked by the replay cache.
* **Replay cache is in memory:** a receiver restart forgets it. Hellos older than the skew window are still rejected as stale, so after a restart a captured hello is replayable only for the remaining part of its window if the receiver restarts inside it.
* **Post-quantum:** protocol version 2 uses hybrid key agreement (X25519 + ML-KEM-768) and hybrid identities
  (Ed25519 + ML-DSA-65). Recorded sessions stay confidential if either KEM holds, and impersonation needs forgeries
  of both signature schemes. The post-quantum code is young: `libcrux-ml-kem 0.0.12` is pre-release, RustCrypto
  `ml-dsa 0.1.2` has never been independently audited and had two advisories in 2026 (fixed). NIST ACVP and
  Wycheproof vectors are checked in `tests/hybrid.rs` and `tests/identity.rs`; the hybrid construction means a bug in
  one of them alone does not break a session.
* **Handshake cost (measured, run 47277848506, `assets/tests/handshake-cost-47277848506/`):** the hybrid hello was 6632
  bytes then (6633 since the freeze added the extension block). An unauthenticated hello costs the receiver at most about 60 us (it stops at the Ed25519 check); an accepted
  hello about 1.5 ms (p90 about 3 ms), mostly the ML-DSA signature of the ack, under the receiver lock. At the global
  cap of 2048 hellos per 10 s (raised from 256 under issue #26, sized from this measurement) that is at most about 0.12 s
  of CPU per window for unauthenticated traffic. There is no amplification: unauthenticated hellos get 2-byte answers.
* **Stateless cookies: considered, not used (issue #26, owner decision 2026-12-04).** Cookies defer state until a client
  proves it can receive at its source address. Over TCP the handshake already proves that, and the expensive step
  (signature work) is deferred instead by authorizing the identity id first and by the per-pair and global budgets
  above. A UDP or QUIC transport would need this decision revisited.
* **No audit:** protocol and code have not been reviewed by third parties.

## Assumptions

* The sender has the correct receiver public key out of band.
* The OS random number generator is sound.
* The RustCrypto and dalek implementations are correct.
