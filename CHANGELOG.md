# Changelog

Notable changes per version. The format follows [Keep a Changelog](https://keepachangelog.com/). Versions follow
[Semantic Versioning](https://semver.org/); before 1.0.0 a minor version may break compatibility. The protocol version
is separate from the software version ([docs/RELEASE.md](docs/RELEASE.md)).

## [Unreleased]

### Added

- `docs/REVIEW.md`: scope and package for the independent review (#21): target commit, claims to test, priorities,
  assumptions, known limits, open questions, evidence, how to report findings.
- Criteria for a stable release (`docs/RELEASE.md` section 1).
- Result of a security advisory dry run (`docs/RELEASE.md` section 5): the form's required fields, and that closing an
  advisory keeps its private fork, which must be deleted from the advisory page before closing.

### Changed

- Dependabot version updates are monthly and grouped; CI also runs weekly on `main`, so a new RustSec advisory shows
  up without a pull request. Fuzz crash artifacts are kept 30 days.
- Container image and release binaries are built with Rust 1.100.1 (was 1.97.1). The minimum supported Rust version
  stays 1.97. CI checks that the container build and the release builds use the same pinned image.
- Each release build job runs its binary's `version` on the native runner, so the aarch64 binary is executed
  before release, not only checked with `file`.

## [0.2.0-beta.1] - 2026-12-04

First published release, labelled beta. Everything since the 0.1.0 prototype. Protocol version 1 is retired: version 2 peers do not talk to 0.1.0.

### Added

- **Hybrid post-quantum handshake, protocol version 2** (#24). Key agreement X25519 + ML-KEM-768
  (`libcrux-ml-kem`), identities Ed25519 + ML-DSA-65 (RustCrypto `ml-dsa`); both signatures must verify, and the pin is
  the SHA-256 of both public keys. Checked against NIST ACVP and Wycheproof vectors. No classical mode.
- **Protocol versioning**: signed version fields, `VersionReject`, a downgrade check, `min_version` on both sides.
- **Frozen wire format**: a signed extension block in hello and ack, 45 golden vectors (`tests/vectors/wire_v2.txt`),
  compatibility tests, and a deprecation window of one protocol version (`docs/PROTOCOL.md` section 2.2).
- **Key management** (`docs/KEY_MANAGEMENT.md`): passphrase-encrypted identity files (Argon2id, ChaCha20-Poly1305;
  `key-encrypt`, `key-decrypt`); sender pin sets with up to three backup keys; signed revocation files (`revoke`,
  `send --revocation`); `recv --allow-file`, re-read on SIGHUP.
- **Payload padding** to fixed buckets inside the encryption, opt-in (`[padding]`, on in `paranoid`). Hides the exact
  length within a bucket and nothing else (`docs/TRAFFIC_ANALYSIS.md`).
- **Receiver service**: `recv --config` (TOML), `--log-format json`, Prometheus metrics and `/healthz` on a separate
  `--admin` address, `pathguard health`, received payloads saved without overwriting (`--save-dir`).
- **Packaging**: a hardened systemd unit and a distroless container image `ghcr.io/amalrn98/pathguard` for amd64 and
  arm64, both tested in CI (`docs/DEPLOYMENT.md`).
- **Release process**: `release.yml` builds each Linux target twice and publishes only if both builds are identical,
  with `SHA256SUMS` (`docs/RELEASE.md`).
- **Canary service persistence**: `canary-serve --state-dir` keeps registrations and events in a checksummed journal
  across restarts; key rotation with `--previous-key-file` (#25).
- **DoS hardening** (#26): authorization before signature work, handshake budgets per identity and source group (IPv6
  /56), a fast path for known-good pairs, a global cap sized for CPU; canary service request deadline and per-source and
  per-token caps.
- **TransportSplit** diagnostic: reports a path whose request time exceeds its TCP connect time by a jitter-scaled
  threshold, as a TCP-terminating relay produces. A note, never an alert; off by default, on in `paranoid`.
- Formal model of the handshake in ProVerif (`formal/`, `docs/FORMAL.md`).
- Fuzz target `key_files`; CI tests on aarch64 Linux.

### Changed

- Findings are either security alerts or path-quality notes. Only alerts can block release; loss, delay, `Busy` and
  canary outages are notes. Honest false alerts at 5% loss went from up to 49.5% to 0%.
- A canary touch taints the path that carried the bait; retries avoid it, and the send is withheld when too few clean
  paths remain (#54).
- Minimum supported Rust version: 1.97.
- Identity files hold a 64-byte hybrid seed (128 hex characters); 0.1.0 identity files are refused.

### Fixed

- A single source could exhaust the receiver's handshake budget with unauthenticated hellos; a per-IP limit now applies
  first.
- Receiver and test relay polled `accept` every 2 ms, adding up to 2 ms per request.
- Frames were written in two calls, so each frame took two TCP segments and added delay on jittered links.

## [0.1.0] - 2026-12-03

Prototype; not published as a release.

### Added

- Reference implementation: Ed25519 pinned-identity handshake, X25519, HKDF, ChaCha20-Poly1305; sender and receiver
  state machines with replay protection, authenticated probe replies and authenticated close.
- Five optional mechanisms: tampering detection, canary bait, multi-path verification, payload-like decoys, session
  invalidation. TOML policies with `baseline`, `balanced` and `paranoid` presets.
- Deny-by-default receivers, signed timestamps, bounded replay cache, size limits enforced before allocation.
- A separately deployable canary service with authenticated registration.
- Deterministic network simulator with attack scenarios; property tests and `cargo-fuzz` targets.
- TCP transport (`recv`, `send`) and test tools `relay` (hostile relay modes) and `flood`.
- CLI: `demo`, `scenarios`, `matrix`, `policy`, `keygen`.
