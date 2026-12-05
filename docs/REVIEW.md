# Independent review: scope and package

This page is for a reviewer of PathGuard's protocol and code (issue
[#21](https://github.com/amalrn98/PathGuard/issues/21)). It says what to review, which claims to test, what is assumed,
what is already known, and how to report findings. It points to the documents and code rather than repeating them.

PathGuard has not been reviewed by anyone outside the project. Nothing in this repository has been audited.

## 1. Target

| | |
|---|---|
| Release | `v0.2.0-beta.1` (https://github.com/amalrn98/PathGuard/releases/tag/v0.2.0-beta.1) |
| Commit | `a56b47bd4e1600b7c83986c529064a6d2ca53d1a` |
| Protocol | version 2, wire format frozen ([PROTOCOL.md](PROTOCOL.md) section 2.2) |
| Language | Rust 2021, MSRV 1.97; the library sets `#![deny(unsafe_code)]`, and `src/` contains no `unsafe` |
| Size | `src/`: 9,248 lines including unit tests (section 4 splits them by priority) |

A review of a later commit is fine; record the commit in the report. `src/`, `tests/`, `fuzz/`, `formal/`,
`Cargo.toml` and `Cargo.lock` on `main` were identical to the release commit when this page was written (2026-12-05).

## 2. What PathGuard is

A fail-closed transfer tool for small messages (at most 256 KiB) over TCP. The sender pins the receiver's identity,
runs a hybrid post-quantum handshake, checks the path with authenticated probes (and optionally canary bait and several
paths), and releases the payload only if its policy is met. Otherwise it withholds the payload and retries with a fresh
handshake.

It is **not** an interception detector: a relay that only forwards traffic is invisible to the endpoints
([THREAT_MODEL.md](THREAT_MODEL.md), "Relay attacks"). Confidentiality and integrity come from the handshake and the
AEAD alone. The probes, decoys and canaries are detection signals, not protection.

## 3. Claims to test

Each claim names where it is stated and where it is enforced. A finding is anything that breaks a claim under the
assumptions in section 5, or any way the documents and the code disagree.

| # | Claim | Stated in | Enforced in |
|---|---|---|---|
| C1 | The sender releases a payload only to a receiver that holds the pinned identity (both the Ed25519 and the ML-DSA-65 key) | PROTOCOL 1, 3; THREAT_MODEL "What defends what" | `src/sender.rs`, `src/handshake.rs`, `src/crypto.rs`, `src/pinning.rs` |
| C2 | Forging a handshake needs forgeries of both signature schemes | PROTOCOL 1 | `src/crypto.rs` (hybrid sign and verify) |
| C3 | Session keys stay secret while either X25519 or ML-KEM-768 holds, and past sessions stay secret after long-term keys leak (forward secrecy) | PROTOCOL 1, 4; FORMAL (s4, s5, s7) | `src/crypto.rs`, `src/handshake.rs` |
| C4 | Any change to the payload ciphertext is detected and nothing is delivered; a payload cannot be replayed or redirected to another receiver | PROTOCOL 7; THREAT_MODEL "Time of check, time of use" | `src/receiver.rs`, `src/padding.rs`, `src/crypto.rs` |
| C5 | A hello cannot be replayed to the same receiver (inside the freshness window) or to another receiver | PROTOCOL 3 steps 1, 2, 4 | `src/receiver.rs` |
| C6 | Tampered, forged, replayed or duplicated probe replies are detected and block release; loss and delay never raise an alert | PROTOCOL 5, 6, 9; THREAT_MODEL "Alert classes" | `src/sender.rs`, `src/detect.rs`, `src/policy.rs` |
| C7 | No downgrade: no classical-only mode, and a forged `VersionReject` cannot move two version 2 peers to an older version | PROTOCOL 3.1 | `src/version.rs`, `src/sender.rs`, `src/receiver.rs` |
| C8 | The receiver never panics on network input, does no signature or KEM work for unauthorized identities, keeps no state for an unauthenticated hello beyond bounded per-window counters, and keeps memory within its configured limits | PROTOCOL 2, 3, 10; ARCHITECTURE | `src/message.rs`, `src/codec.rs`, `src/receiver.rs`, `src/limits.rs`, `src/transport.rs`, `src/source.rs` |
| C9 | Decoys and probes carry no payload key material; secrets are zeroized on drop | PROTOCOL 4, 6 | `src/crypto.rs`, `src/sender.rs` |
| C10 | Canary service answers are authenticated: a forged, trimmed, replayed or stale answer is detected | CANARY_SERVICE "What the authentication buys" | `src/canary_service.rs`, `src/canary.rs` |
| C11 | An encrypted identity file reveals nothing without the passphrase, any change to it makes loading fail, and a hostile file cannot force unbounded work | KEY_MANAGEMENT 1 | `src/identity_file.rs` |
| C12 | A revocation statement only removes trust, and only a key in the sender's pin set can sign one | KEY_MANAGEMENT 3 | `src/pinning.rs` |

## 4. Scope and priorities

Line counts include unit tests. If time is short, cover the tiers in order.

**Tier 1: protocol (specification level).** [PROTOCOL.md](PROTOCOL.md) (270 lines), the ProVerif model in `formal/`
with [FORMAL.md](FORMAL.md), and [THREAT_MODEL.md](THREAT_MODEL.md). Claims C1 to C7.

**Tier 2: security-critical code, about 4,000 lines.**

| File | Lines | What it does |
|---|---|---|
| `src/crypto.rs` | 449 | Every call to a cryptographic primitive: hybrid identities and signatures, X25519, ML-KEM-768, HKDF, HMAC, AEAD |
| `src/handshake.rs` | 74 | Signed byte layouts (`hello_input`, `ack_input`) and the transcript |
| `src/message.rs`, `src/codec.rs` | 454, 130 | Wire format; decoding must be total and canonical |
| `src/extensions.rs`, `src/version.rs` | 148, 129 | Signed extension block; version negotiation and the downgrade check |
| `src/receiver.rs` | 693 | Receiver state machine: check order, budgets, replay cache, sessions, payload acceptance |
| `src/sender.rs` | 1,402 | Handshake, probes, decision, release, retry, pin-set fallback, taint |
| `src/padding.rs` | 114 | Payload framing inside the AEAD |
| `src/pinning.rs` | 297 | Pin sets and revocation statements |
| `src/limits.rs`, `src/util.rs`, `src/clock.rs` | 31, 34, 70 | Shared limits, randomness and constant-time comparison, time source |

**Tier 3: supporting code, about 3,300 lines.**

| File | Lines | What it does |
|---|---|---|
| `src/identity_file.rs`, `src/allowlist.rs` | 305, 56 | Identity file formats (Argon2id, ChaCha20-Poly1305); allow-list file |
| `src/transport.rs`, `src/source.rs`, `src/service.rs` | 384, 59, 582 | TCP framing, per-source limits and grouping, receiver service (config, logs, metrics, health) |
| `src/canary.rs`, `src/canary_service.rs`, `src/canary_journal.rs` | 243, 724, 243 | Canary tokens, the HTTP canary service and its client, the restart journal |
| `src/detect.rs`, `src/policy.rs`, `src/multipath.rs`, `src/path.rs`, `src/error.rs` | 282, 284, 58, 48, 29 | Findings and scoring, policy schema, path diversity, transport trait, errors |

**Out of scope, about 1,900 lines.** `src/sim.rs` (in-memory simulator), `src/relay.rs` (a hostile relay used as a
test tool) and `src/lib.rs` (module list). `src/main.rs` (905, the command line) is out of scope except where it reads key files, passphrase files and
the allow-list. The research documents under `docs/research/`, the measurements under `assets/`, and the CI and
release workflows are out of scope unless the reviewer wants to check the reproducible-build claim
([RELEASE.md](RELEASE.md) section 3).

**Dependencies.** Reviewing third-party crates is out of scope, but how PathGuard uses them is in scope. The two
post-quantum crates are young and pinned exactly: `libcrux-ml-kem 0.0.12` (a pre-release) and `ml-dsa 0.1.2` (not
independently audited; two advisories in 2026, both fixed) ([POST_QUANTUM.md](POST_QUANTUM.md)). The
others are RustCrypto and dalek crates (`chacha20poly1305`, `ed25519-dalek`, `x25519-dalek`, `hkdf`, `hmac`, `sha2`,
`argon2`, `subtle`, `zeroize`) and `rand` 0.10 using the operating system generator (`SysRng`).

## 5. Assumptions

From [THREAT_MODEL.md](THREAT_MODEL.md):

* The sender has the receiver's correct identity id, obtained out of band.
* The operating system's random number generator is sound. If it fails, PathGuard panics rather than continuing.
* The cryptographic libraries are correct.
* Both endpoints are uncompromised and their clocks are within the configured skew (default 120 s).

Out of scope by design: endpoint compromise, theft of private keys, volumetric denial of service, global passive
adversaries, and traffic analysis beyond what [TRAFFIC_ANALYSIS.md](TRAFFIC_ANALYSIS.md) documents.

## 6. Already known (not findings)

These are documented limits. Report one only if it is worse than documented.

* A relay that only forwards is undetectable; timing catches only relays that add more delay than the path's jitter.
  The TransportSplit diagnostic is a note, never an alert, and a careful relay can remove it.
* Traffic shape is visible: message types, sizes (except padded payload length), timing, probe content of kinds 0 and 1.
* Every pre-handshake answer (`Reject`, `VersionReject`, `Busy`) is unauthenticated, so an on-path attacker can deny
  service with them.
* Distributed hello floods can delay first-contact senders (two measured residuals in THREAT_MODEL, "Handshake
  flood").
* The replay cache is in memory: after a receiver restart, a captured hello is replayable for the rest of its
  freshness window.
* Revocations reach senders only as files the operator distributes; there is no freshness check.
* The canary service is a single instance with a shared symmetric key, plain HTTP (TLS belongs in a proxy in front), and
  about 8 reconnecting sources can keep it busy.
* The formal model is symbolic and written from the specification, not extracted from the code. It leaves out
  timestamps, the replay cache, budgets, version negotiation, probes and the decision rules ([FORMAL.md](FORMAL.md)).

## 7. Questions we would most like answered

Points where we are least sure, in no particular order.

1. **Combiner.** Is `HKDF-Extract(salt = transcript, ikm = X25519 output || ML-KEM shared secret)`, with the KEM
   encapsulation key and ciphertext inside the transcript, a sound hybrid combiner here (PROTOCOL 4)?
2. **Transcript and signatures.** `ack_input` binds the hello through `SHA256(hello_input)`, and the transcript hashes
   `hello_input` and `ack_input` without the signatures. The replay cache is keyed on `SHA256(hello_input)`, so a
   second valid signature over the same input does not bypass it. Is anything missing from either signed input?
3. **Labels.** Protocol version 2 keeps the labels `pathguard/v1/...`; the version is in the signed bytes. Is there any
   cross-version or cross-context confusion?
4. **Payload binding.** The AEAD associated data is the label, session id, receiver id and sequence number; the
   sender's identity is bound only through the session keys. The nonce is `0x00000000 || seq` under a per-session key.
   Is that sufficient?
5. **Decoy nonces.** Payload-like decoys use `nonce = probe_id[0..12]` under `decoy_key`, with random 16-byte probe ids
   and at most 1,024 probes per session. Any issue?
6. **ML-KEM handling.** The receiver checks `kem_ek` (FIPS 203 modulus check) only after authentication, and the
   sender relies on implicit rejection plus the ack signature covering `kem_ct`. Correct use of `libcrux-ml-kem`?
7. **Signature verification.** Ed25519 uses `verify_strict`; ML-DSA-65 uses a context string and hedged signing. Is the
   hybrid verify (both must pass, Ed25519 first) implemented without a bypass?
8. **Unauthenticated answers.** Can a forged `Reject`, `VersionReject` or `Busy` make the sender do anything worse than
   fail: release to the wrong key, retry with the payload already delivered, or fall back below its minimum version?
   The pin-set fallback after `AuthFailed` is the main case (KEY_MANAGEMENT 2).
9. **Receiver ordering.** PROTOCOL 3 lists the receiver's check order and says the replay cache and known-good table are
   written only after steps 6 and 7. Does the code match exactly, including the budget counters?
10. **Release decision.** Is there any path through `src/sender.rs` that releases the payload without an authenticated
    ack from the pinned key, or that retries after the payload may have been delivered?
11. **Canary service protocol.** Request and answer authentication (HMAC-SHA256 with nonce and timestamp), and whether
    "no events" can be forged ([CANARY_SERVICE.md](CANARY_SERVICE.md)).
12. **Identity file.** Argon2id parameter bounds, use of the line text as associated data, canonical parsing.

## 8. Evidence already available

| Kind | Where | Result |
|---|---|---|
| Unit, integration and property tests | `tests/`, [TESTING.md](TESTING.md) | 262 tests on 2026-12-05 (`cargo test`, Rust 1.97, all passing), run in CI on Rust 1.97 and stable, x86_64 and aarch64 |
| Known-answer vectors | `tests/vectors/` | NIST ACVP ML-KEM-768 and ML-DSA-65, all 210 Wycheproof ML-DSA-65 cases, 45 golden vectors that freeze the wire format |
| Coverage-guided fuzzing | `fuzz/`, `assets/tests/fuzz-47418488315/` | Six targets, 5.5 hours each, no crashes, leaks, timeouts or out-of-memory |
| Formal model | `formal/`, [FORMAL.md](FORMAL.md) | ProVerif, 8 scenarios, all 32 query results as expected, no attack found where none was expected |
| Measurements | [EVALUATION.md](EVALUATION.md), `assets/tests/` | Simulator matrix, network bench with netem, real-network runs, flood tests |
| Dependency audit | CI `audit` job (`cargo-deny`) | Advisories, bans, sources, licences on every pull request and weekly |

## 9. Build and run

```bash
git clone https://github.com/amalrn98/PathGuard && cd PathGuard
git checkout a56b47bd4e1600b7c83986c529064a6d2ca53d1a
cargo test --locked                       # all tests
cargo run -- matrix                       # every simulated attack under three policies
cargo +nightly fuzz list                  # fuzz targets (needs cargo-fuzz)
bash formal/run.sh                        # formal model (needs ProVerif 2.05)
```

The [README](../README.md) quick start runs a real receiver and sender. `pathguard relay --mode ...` provides a
hostile relay for experiments (tamper, forge, replay, drop, duplicate, delay).

## 10. Reporting findings

* Report each finding on its own, with a severity, the affected claim (section 3) if any, and evidence that
  reproduces it: a test, an input, or a precise argument.
* Severity: Critical, High, Medium, Low or Informational. CVSS 3.1 or 4.0 scores are welcome but not required.
* Send findings that could be exploited privately, through GitHub private vulnerability reporting (the repository's
  **Security** tab, **Report a vulnerability**), as [SECURITY.md](../SECURITY.md) describes. Informational and design
  remarks may be sent in the report alone.
* What happens next: each finding is tracked on its own; Critical and High findings are fixed with a regression test
  before any stable release; a summary of the review, including what remains unresolved, is published in this
  repository ([RELEASE.md](RELEASE.md) sections 1 and 4).

## 11. Rough effort

A guess, to help plan; it is not based on a quote. Tier 1 about 3 to 5 reviewer-days, tier 2 about 5 to 10, tier 3
about 3 to 5. A protocol-only review (tier 1 plus questions 1 to 8) is a useful smaller option.
