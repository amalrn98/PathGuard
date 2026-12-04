# Changelog

All notable changes are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/), and the project follows [Semantic Versioning](https://semver.org/) once it has stable releases.

## [Unreleased]

## [0.2.0-beta.1] - 2026-12-04

First published release, labelled **beta** by the owner (session 8). Not audited: the independent review (#21) is
the gate to stable. Everything since the operational prototype is listed below:
protocol version 2 (hybrid post-quantum handshake, frozen wire format), DoS hardening, key management, payload
padding, the receiver service with config file, JSON logs, metrics and health checks, systemd and container
packaging, and the release process. Evidence for each claim: `assets/CLAIMS.md`.

### Beta label (2026-12-04, session 8)

- Version `0.2.0-beta.1`. Label moved to beta by the owner after stage 2 of `docs/DEPLOYMENT_CHECKPOINT.md`. README,
  `SECURITY.md`, `docs/DEPLOYMENT.md`, the help text, the Dockerfile and the systemd unit now say beta.

### Release process (2026-12-04, session 8)

- `.github/workflows/release.yml`: dispatched on `main` with the version. Checks it against `Cargo.toml` and the
  changelog, builds Linux x86_64 and aarch64 binaries twice each on separate runners in `rust:1.97.1-slim-bookworm`
  (pinned by digest, fixed path, remapped Cargo home) and fails unless both builds are identical; writes `SHA256SUMS`.
  With `publish=true` it creates the tag `v<version>`, a GitHub release (pre-release for versions with a pre-release
  part) with the binaries, sums and the changelog section as notes, and puts the version tag on the image that
  `package.yml` built and tested for that commit. `scripts/release-notes.sh`.
- `package.yml` no longer runs on `v*` tags; release images are always the tested image of the released commit.
- `docs/RELEASE.md`: versions, release steps, how to rebuild a binary and compare it, security response steps and
  target times. `SECURITY.md`: supported versions (latest release and `main`) and handling point to it.
- `assets/CLAIMS.md`: every factual README claim with its evidence and test bed (stage 2 exit check). The README's
  mechanism D row overstated payload-like decoys (they can be told apart from the payload by tag and size, per
  `docs/TRAFFIC_ANALYSIS.md`); corrected.

### Deployment packaging (2026-12-04, session 8)

- `docs/DEPLOYMENT.md`: a deployment guide for someone outside the project (keys, systemd, container, configuration
  reference, logs, metrics, health, senders, operations, what is tested).
- `packaging/systemd/pathguard-recv.service`: dynamic unprivileged user, no capabilities, read-only system, system
  call filter and the other hardening options; identity (and passphrase) handed over with `LoadCredential`; reload
  re-reads the allow-list; memory and task ceilings. `packaging/systemd/recv.toml` to go with it.
- `Dockerfile`: Rust 1.97.1 build stage, distroless `cc-debian12:nonroot` runtime (uid 65532), both pinned by digest;
  `HEALTHCHECK` through `pathguard health`. `packaging/container/recv.toml`. Dependabot watches the base images.
- `.github/workflows/package.yml`: installs and tests the systemd unit on a runner (`packaging/test/systemd-smoke.sh`)
  and builds and tests the image on amd64 and arm64 (`packaging/test/container-smoke.sh`); on pushes to `main` and
  `v*` tags it pushes the tested images to `ghcr.io/amalrn98/pathguard` (per-architecture tags, then one
  multi-architecture tag per commit plus `main` or the version).
- CI: `test (aarch64)` on `ubuntu-24.04-arm`, part of `ci-success`.
- `save_dir` files are now `payload-<unix secs>-<n>-<sha256 prefix>.bin`, written to a temporary file and renamed,
  mode 0600, never overwritten. Before, the counter restarted at 1 after a restart and overwrote earlier payloads.
  Write failures are logged (`save-failed`) instead of ignored; each save is logged (`saved`).

### Receiver service: config file, JSON logs, metrics and health (2026-12-04, session 8)

- `recv --config FILE`: a TOML file with every `recv` option and every receiver and transport limit (`[limits]`),
  checked against the same ceilings as the library; unknown keys are refused; relative paths are taken from the
  file's directory. Only `--passphrase-file` may be given next to `--config`. `service::RecvFile`.
- `recv --log-format json` (or `log_format = "json"`): one JSON object per line (`ts`, `event`, `msg`, fields). The
  text format is unchanged, including the `delivered n= bytes= sha256=` line the bench scripts parse.
- `recv --admin ADDR` (or `[admin] listen`): `GET /metrics` in the Prometheus text format (sessions, deliveries,
  connections, hello rejections by reason) and `GET /healthz` (503 if the receiver lock is not free within 1 s);
  8 connections, 2 s per request, no authentication, so keep it on loopback. `transport::serve_counted` and
  `ServeCounters` add transport counters. New command `pathguard health [ADDR]` for container health checks.
- `tests/service.rs` (6 tests, including the real binary with an encrypted identity and JSON logs). 261 tests.
- `assets/branch-archive.md`: `docs/session8-decisions` (PR #75). Session 8 decisions (PR #75): image on GHCR, a
  GitHub release with binaries for beta.

### Operational limits (2026-12-04, session 7)

- `docs/OPERATIONS.md`: supported platforms (Linux x86_64 and aarch64; aarch64 not yet built in CI), TCP only, size
  limits, receiver defaults and ceilings, canary service limits, a computed (not measured) memory budget, and what a
  deployment must provide. README and ROADMAP link it. Handoff "Start here" and the session 8 prompt rewritten.
- `assets/branch-archive.md`: `feat/key-management` (PR #72) and `docs/operational-limits` (PR #73); checkpoint status
  table row for operational limits (PR #74).

### Key management (2026-12-04, session 7)

- Optional passphrase-encrypted identity file: `keygen FILE --passphrase-file PASS` (Argon2id with the RFC 9106 second
  recommended parameters, 64 MiB, 3 passes, 4 lanes; ChaCha20-Poly1305 with the header as associated data; hostile
  parameters refused before any work). `key-encrypt` and `key-decrypt` convert; the plain file stays. `recv`, `send`
  and `revoke` take `--passphrase-file`. Plain files readable by other users get a warning.
- Sender pin sets: `send --receiver PRIMARY --receiver-backup HEX` (up to 4 keys). A hello refused as `AuthFailed`
  moves to the next pinned key; the key that worked is tried first next time. `Sender::with_pins`, `pinning::PinSet`.
- Signed revocation statements as files: `keygen --revocation-out FILE`, `revoke --identity FILE --out FILE [--key HEX]
  [--reason R]`, `send --revocation FILE`. Accepted only for a pinned key and a signer in the same pin set; revocation
  only removes trust. `send` stops before any network use when every pin is revoked.
- `recv --allow-file FILE`, re-read on SIGHUP: removed senders lose their live sessions; a file that does not parse
  keeps the current list. New dependencies: `argon2`, `signal-hook` (Unix).
- New fuzz target `key_files` (identity, revocation and allow-list parsers) with seeds; `docs/KEY_MANAGEMENT.md`;
  THREAT_MODEL, KEYS_AND_AUTHORIZATION, README, ROADMAP and TESTING updated. 252 tests.
- `assets/branch-archive.md`: `feat/wire-freeze` (PR #71).

### Wire-format freeze: protocol version 2 frozen (2026-12-04, session 7)

- **Wire change, last one inside version 2:** Hello and HelloAck carry a signed extension block before the signature
  (`count u8`, up to 8 entries of `type u16, len u16, value`, strictly increasing types, at most 1024 value bytes; the
  block is part of `hello_input` and `ack_input`). Types with the high bit set are critical: unknown critical types get
  the new reject code 9 (`UnsupportedExtension`) at the receiver and fail the handshake at the sender; unknown
  non-critical types are ignored. Version 2 defines none. Hello 6633 bytes, ack 6496 (one byte more each).
- Version 2 frozen: 45 golden vectors in `tests/vectors/wire_v2.txt` (every message type, signed inputs, transcript,
  key schedule, MACs, payload AAD and ciphertext with the padding frame, decoy ciphertext, canary token) checked byte for
  byte by `tests/wire_vectors.rs`, plus one hello with a real signature that every later build must accept.
- Compatibility tests (`tests/compat.rs`): a later version's hello gets `VersionReject [2]`; non-critical extensions
  ignored with matching session keys; critical ones refused; the block is signed; a critical extension in an ack fails
  the sender's handshake.
- Freeze rules and the deprecation window (owner decision: current and previous version accepted, set by
  `min_version`) in `docs/PROTOCOL.md` section 2.2. Fuzz seed corpus regenerated. README, FORMAL, THREAT_MODEL,
  EVALUATION and TRAFFIC_ANALYSIS updated for the new sizes and status. 234 tests.
- `assets/branch-archive.md`: `evidence/traffic-shape-47406656326` (PR #70).

### Traffic-shape evidence on GitHub Actions; #23 done (2026-12-04, session 7)

- Run 47406656326 of `traffic-shape.yml` (GitHub-hosted runner, loopback, 1,800 sends) archived in
  `assets/tests/traffic-shape-47406656326/` (5 files blob-identical). Frame sizes identical to the container run;
  padding 100,000 B to 262,144 B adds about 1 ms; other latency differences within about 0.8 ms either way.
  `docs/TRAFFIC_ANALYSIS.md` updated with these figures. Stage 2: 1 of 6.
- `assets/branch-archive.md`: `feat/payload-padding-23` (PR #69) and the result branch `traffic-shape-47406656326`.

### Payload padding and traffic analysis (issue #23, 2026-12-04, session 7)

- **Wire change inside protocol version 2 (before the freeze):** the payload plaintext is now
  `data || 0x01 || zeros` (TLS 1.3 inner-plaintext layout). Receivers strip the zeros and require the marker; an
  authentic plaintext without it gets `BadRequest`. Peers built before this change cannot exchange payloads with
  peers built after it. Payload ciphertext limit is now 256 KiB + 17; the data limit stays 256 KiB.
- New policy section `[padding]` (`enabled`, `buckets`; 1 to 16 strictly increasing sizes, 16 to 262144 bytes; default
  256, 1024, 4096, 16384, 65536). Off in `baseline` and `balanced`, on in `paranoid`. Preset files updated, and a test
  now checks that `policies/*.toml` equal the built-in presets.
- `docs/TRAFFIC_ANALYSIS.md`: observer model, what each message reveals, padding design and cost, residual leakage,
  prior-art comparison (TLS 1.3, RFC 8467, Padmé). Threat model, protocol section 7, README and roadmap updated.
- Measurement harness `examples/traffic_shape.rs`, `testing/traffic/analyze_shape.py`, workflow `traffic-shape.yml`.
  Container run (loopback, 1,800 sends) archived in `assets/tests/traffic-shape-container-1/`: padded payloads show
  only bucket sizes; bandwidth overhead +0% to +1.9% up to 1 KiB, up to +143% just above a bucket; latency difference
  within the test bed's noise.
- 8 new integration tests (`tests/padding.rs`) and 4 unit tests (`src/padding.rs`).
- `assets/branch-archive.md`: branch `docs/stage2-decisions` (PR #68) recorded.

### Stage 2 decisions (2026-12-04, session 7)

- The owner answered the 13 stage 2 questions (all as recommended); recorded under "Standing decisions" in
  `docs/DEPLOYMENT_CHECKPOINT.md`. Stage 2 order: #23 (opt-in length padding), wire-format freeze (extension mechanism,
  current and previous version accepted), key management (passphrase file, pin sets, signed revocation file, SIGHUP
  allow-list), operational limits (Linux x86_64 and aarch64, TCP only), packaging (systemd and container, JSON logs,
  Prometheus), release process. The independent review (#21) gates stable, not beta.
- README and `docs/ROADMAP.md`: UDP and QUIC marked not planned; the review's place settled; the formal-model roadmap
  item ticked (done in session 6).
- `assets/branch-archive.md`: branch `docs/branch-archive-65-66` (PR #67) recorded.

### Alpha label, issue audit and session 7 handoff (2026-12-04, end of session 6)

- Status label moved from research prototype to **alpha** (owner decision). Maturity levels redefined to follow the
  deployment checkpoint: alpha after stage 1, beta after stage 2, stable after final checks; release or package
  publication decided at the end. README badge and status table, `docs/ROADMAP.md`, `SECURITY.md`, crate docs and CLI
  help updated. UDP or QUIC transports and the place of the independent review (#21) are recorded as open questions.
- Issues #24 (post-quantum) and #26 (DoS) audited against their acceptance criteria and closed. Fixes found by the audit:
  `docs/PQ_PLAN.md` status brought up to date and now states the hybrid handshake is supported and mandatory;
  `docs/THREAT_MODEL.md` no longer cites the old global cap of 256 and records the stateless-cookie decision.
- Checkpoint gains "Open questions for stage 2"; the handoff's "Start here" is rewritten for session 7, with a prompt
  to paste into the next session and the options for each stage 2 question.

### Long fuzzing (2026-12-04, session 6)

- Fuzz run 47335213266 archived in `assets/tests/fuzz-47335213266/` (blob-hash checked): all five targets ran 5.5 h
  each on GitHub-hosted runners, 4.1 million (`receiver_handle`) to 4.1 billion (`message_decode`) executions; no
  crashes, leaks, timeouts or OOMs. Stage 1 checklist complete (7 of 7); progress estimate 54% by items, about 60% by
  effort, 4 to 5 sessions left.

### Documentation (2026-12-04, session 6 wrap-up)

- Checkpoint header and progress estimate updated (stage 1: 6 of 7; about 55% by effort; 4 to 6 sessions left),
  README limitations updated (wide-area runs via relay, canary state directory, formal model), handoff "Start here"
  rewritten for session 6.

### Canary service restarts (2026-12-04, session 6, issue #25)

- `canary-serve --state-dir DIR`: registrations and stored events go to an append-only journal (`canary.journal`,
  synced per record, one checksummed text line each) and are restored on start, so a restart no longer turns a real
  touch into an authenticated "no events" answer. Replay skips damaged or torn lines, drops expired records and applies
  the run-time limits; the journal is compacted from the live state (temporary file, sync, rename). A lock file refuses
  a second process on the same directory. A registration that cannot be written answers `503` (fail closed).
- Key rotation: `--previous-key-file` (repeatable, up to 3) accepts older reporting keys; `/events` answers carry one tag
  per key and `RemoteCanary` accepts any tag that verifies under its key.
- New counters: `journal_restored`, `journal_bad_records`, `journal_write_errors`, `journal_compactions`.
  Tests: `tests/canary_persistence.rs` (9). Single instance only; see `docs/CANARY_SERVICE.md`.

### Formal model (2026-12-04, session 6)

- ProVerif model of the version 2 handshake (`formal/`, `docs/FORMAL.md`, workflow `proverif.yml`): eight scenarios
  covering each primitive broken alone, both signature schemes or both key agreements broken (sanity checks that must
  find attacks), and forward secrecy. All 32 query results as expected (run 47342646320). No protocol change.

### Test bed (2026-12-04, session 6)

- Geographic test bed on Vercel Sandbox (`docs/GEO.md`): `testbed-bin.yml` publishes a checked binary,
  `testing/geo/` runs receiver, canary and per-region senders, `geo-collect.yml` brings results back through GitHub.
  Budget: 80% of the Hobby allowance (90% ceiling), ledger in `assets/vercel-usage.md`. Probe (fra1): root and network
  namespaces yes, `tc netem` no, raw outbound TCP yes.
- Geographic run 1 (via relay, Vercel Sandbox): receiver and canary service in iad1, senders in fra1, sin1, gru1 and
  syd1; 312 sends; V1 to V3 and V5 pass; honest security alerts 0 of 140; attacks withheld 100%; 16 of 16 immediately
  snooped sends withheld, 0 delivered over a tainted path; late detection median 1,079 ms. `testing/geo/arrange.py`
  splits the shared receiver log per region with a global stray check. Used 0.7% of the monthly CPU allowance.
- WAN CSV gains `tainted` and `via` columns; `analyze_wan.py` reports snooped sends delivered over a tainted path (#54),
  reading the fields from saved sender logs for earlier runs.

### CI (2026-12-04, session 6, long fuzzing)

- `fuzz.yml`: manual runs take up to 19,800 seconds per target (job timeout 6 h) and publish each target's log excerpt,
  libFuzzer final stats, corpus size and any crashing inputs to a `fuzz-<run>-<target>` branch for archiving.

### Fixed (2026-12-04, session 6, issue #54)

- A canary alert no longer lets the automatic retry release the payload. Each canary token records the path that carried
  it; a touch taints that path for the rest of the send, later attempts leave it out of the handshake, probing and
  release, and the send is withheld when fewer clean paths remain than the policy needs (owner decision: option 2).
  Every poll covers all tokens of the send, so a touch of an earlier attempt's bait also counts. Taint lasts one send
  (owner decision); late events name the path. `SendReport` gains `tainted_paths` and `released_via`; the CLI `RESULT`
  line prints `tainted=` and `via=`; `LateCanaryEvent` gains `path`; duplicate path ids are refused. Scenario matrix:
  `paranoid` now delivers `snooping-primary` and `snooping-secondary` over the two clean paths. 8 new tests
  (`tests/canary_taint.rs`), 199 in total.
- WAN re-run `wan-47333799602` on the fix (all four profiles, 1,946 sends, via relay): 48 of 48 immediately snooped
  sends withheld on attempt 1, 0 delivered over a tainted path; 0 false alerts in 60 honest canary sends. Archived in
  `assets/tests/wan-47333799602/`.

### Docs (2026-12-04, end of session 5)

- Owner decisions recorded: #22 closed; #54 to be fixed with option 2 (retries avoid paths that carried touched bait).
  Handoff, deployment checkpoint and a new `CLAUDE.md` set out the session 6 working agreement for Claude Code: PR details
  posted before each merge, branch recording and deletion by the agent, GitHub Actions as default and fallback test bed with
  free local alternatives allowed.

### Measured (2026-12-04, session 5, issue #22: WAN results)

- Four `wan-measure.yml` runs archived (`assets/tests/wan-README.md`, combined report in `assets/tests/wan-combined/`),
  all via relay: 7,443 sends; safety invariants pass (V4 not valid in run 1); honest security alerts 0 of 3,420; tamper,
  forge, replay and duplicate attacks withheld 100%; tampered payloads never delivered; route changes raise no alerts;
  canary false alerts 0 of 165; late canary detection 758 ms median (500 ms polling).
- Finding #54: a canary alert withholds the attempt, but the automatic retry then releases the payload (198 of 198 snooped
  sends seen before release were delivered). Payload stays encrypted; fix is an owner decision.
- Harness fixes from the runs: Pinggy host key checked from ssh's own record (`ssh-keyscan` gets no answer); Cloudflare
  quick tunnels retried (HTTP 429 after about four); plaintext capture includes loopback; void rounds stop early; delayed
  snoop 30 s so late detection is measured.

### Added (2026-12-04, session 5, issue #22: WAN measurement harness)

- `wan-measure.yml` and `testing/wan/`: PathGuard between GitHub-hosted runners on different machines, joined by free
  Pinggy TCP tunnels (no account). Per round: receiver, canary service and sender on three runners; an impairment
  profile on the sender's egress (none, 1% loss, jitter, 2 Mbit/s bottleneck with a competing flow); hostile relay modes in
  front of the tunnel; a planned tunnel restart between two phases (route change); snooping and honest canary cells.
  Rendezvous through artifacts of the run; Pinggy host key pinned to its published fingerprint; Cloudflare quick tunnel as
  an untested fallback. Every result is labelled "via relay". Method, free-tier limits and sources: `docs/WAN.md`.
- `pathguard relay --mode snoop-bait[:MS]` (test tool): forwards unchanged, fetches the bait URLs it reads in probe bodies.
- `pathguard send --canary ADDR --canary-key FILE [--bait-base URL] [--late-poll-secs S]`: remote canary service from the
  command line; `LATE` lines for touches after the send. `RESULT` gains `canary=`, `canary_hits=`, `canary_fail=`.
- Tests `tests/snoop_relay.rs` (4).

### Docs (2026-12-04, end of session 4)

- README, roadmap, deployment checkpoint, handoff, testing, evaluation, network bench and security policy brought up to
  date with the post-quantum handshake (#24) and the DoS work (#26). `SECURITY.md`: post-quantum attacks are now in scope;
  only volumetric denial of service stays out. Handoff rewritten to start session 5 on #22 (real-network measurements).

### Fixed (2026-12-04, issue #26: found by the distributed-flood bench)

- The per-(identity, source) budget of 16 hellos per window also applied to known-good pairs, so a legitimate sender
  sending more than 16 messages per 10 s from one address got `Busy` (bench run 47286893390, clean profile, every variant).
  Known-good pairs now skip the per-pair budget as well as the global cap; their rate is bounded by the transport's
  per-source limit, as before #26. Regression test `a_returning_sender_is_not_throttled_by_the_pair_budget`.
- `pathguard send --bind ADDR` and `TcpPath::with_bind` choose the local source address.
- Distributed-flood results archived (`assets/tests/dflood-README.md`): returning senders 180 of 180 delivered under
  every flood; first contact 100% against an allow-list flood of strangers, 33 to 87% in the documented residual cases.

### Changed (2026-12-04, issue #26: canary service under load, distributed-flood bench)

- Fixed: the canary service applied its 3 s timeout per read, so a peer dripping one byte at a time could hold a
  connection slot indefinitely (64 such peers blocked bait hits and polls). Requests now have a 5 s whole-request deadline.
- Canary service: at most 8 concurrent connections per source group (IPv4 address, IPv6 /56) within the 64; at most 8
  stored events per token, so flooding one known token cannot evict other sessions' events; blocking accept
  (`transport::accept_until`) instead of 10 ms polling; new stats `connections_refused`, `hits_collapsed`.
- New `transport::connect_from` (bind a source address; `socket2 0.6`, new dependency). Flood tool: `--sources FIRST-LAST`
  rotates source addresses, `--claim-identity FILE` copies a sender's public keys, `--stop-file FILE` ends cleanly.
- New bench stage `testing/bench/dflood.sh` and workflow `dflood.yml`: 200-source hello floods against allow-list and
  allow-any receivers with a returning and a first-contact sender.
- Tests: `tests/canary_load.rs`.

### Changed (2026-12-04, issue #26: handshake fairness under distributed floods)

- The receiver checks authorization by identity id **before** any signature work, so hellos naming identities it does
  not permit cost one SHA-256 and use no handshake budget. `rejected_unauthorized` now counts these, signed or not; new
  `rejected_bad_signature` and `admitted_known_good` stats.
- Handshake budgets per (identity, source group): `max_handshakes_per_pair` (default 16 per window). Source groups are
  IPv4 addresses and IPv6 /56 prefixes (new `source::SourceGroup`), also used by the transport's per-IP limit.
- Known-good pairs: an (identity, source group) that completed a signed handshake within `known_good_ttl_secs`
  (default 600 s, up to `known_good_capacity` = 4096 pairs) does not count against the global cap, so a flood cannot lock
  out returning senders. The global cap `max_handshakes_per_window` rises from 256 to 2048 (sized for CPU, run 47277848506).
- New `Receiver::handle_from(request, source)`; the TCP transport passes the peer address. CLI: `recv
  --max-handshakes-per-pair N --known-good-ttl-secs S`.
- Tests: `tests/fairness.rs` (unauthorized floods, distributed floods with copied keys, per-pair budgets, IPv6 /56
  rotation, known-good expiry, documented residuals); `tests/tcp_transport.rs` flood tests split into the allow-any
  residual and the allow-list case.

### Added (2026-12-04, issue #26: budget re-check after the post-quantum handshake)

- `.github/workflows/handshake-cost.yml` run 47277848506 archived in `assets/tests/handshake-cost-47277848506/`:
  unauthenticated hello at most about 60 us, accepted hello about 1.5 ms (p90 about 3 ms) on a GitHub runner. No limit
  default changed; `docs/THREAT_MODEL.md` updated.

### Changed (2026-12-04, issue #24 step 3: hybrid identities)

- Identities are hybrid: Ed25519 + ML-DSA-65 (FIPS 204) from one 64-byte seed. Signatures are `Ed25519 || ML-DSA-65`
  (3373 bytes; ML-DSA context `"pathguard/v2"`, hedged); both must verify, Ed25519 is checked first so a forger without
  the Ed25519 key costs no ML-DSA work.
- The public identity that receivers pin and allow-list is now the 32-byte identity id, SHA-256 of both public keys,
  so one 64-hex value still covers the whole identity. Hellos carry `sender_pk` (1984 bytes), acks `recv_pk`.
- Breaking: identity files hold 128 hex characters; old 64-character Ed25519 files are refused with a message to run
  `pathguard keygen`. Existing pins and allow-lists must be re-provisioned.
- Version 1 (classical) is retired: its layout cannot carry a hybrid identity. Version 2 is the only implemented version.
- Sizes: hello 6632 bytes, ack 6495 bytes. New dependency `ml-dsa =0.1.2` (RustCrypto, pinned exactly).
- API: `Identity::public_keys`, `PublicKeys` (`id`, `verify`, `to_bytes`), `PublicIdentity` no longer verifies
  (it is a hash); `Message::Hello` has `sender_pk`, `HelloAck` has `recv_pk`; signatures are `HybridSig`.
- Tests: `tests/identity.rs` with NIST ACVP ML-DSA-65 keyGen and sigVer cases and all 210 Wycheproof
  `mldsa_65_verify` cases (`tests/vectors/mldsa65.txt`). New `examples/handshake_cost.rs` (receiver work per hello).

### Changed (2026-12-04, issue #24 step 2: hybrid key agreement, protocol version 2)

- Protocol version 2 (now the default and the minimum on both sides): the hello carries a one-shot ML-KEM-768
  encapsulation key (1184 bytes) and the ack an ML-KEM ciphertext (1088 bytes), both inside the signed inputs. Session
  keys come from HKDF over `X25519 secret || ML-KEM secret` with the transcript hash as salt, so they stay secret if
  either algorithm holds. The receiver checks the encapsulation key (FIPS 203) and encapsulates only after
  authentication and authorization. Hello 1371 bytes, ack 1234 bytes (were 187 and 146).
- A classical-only (version 1) hello is refused with `VersionReject [2]` unless an operator sets `min_version` to 1.
- New dependency `libcrux-ml-kem =0.0.12` (pinned exactly; choice and sources in `docs/PQ_PLAN.md`). Minimum Rust version
  raised from 1.88 to 1.97 (libcrux needs 1.95; owner decision).
- API: `handshake::hello_input` takes `HelloFields`; `ack_input` takes the optional ciphertext; `derive_session_keys`
  takes a byte slice; new `crypto::KemEphemeral`, `kem_encapsulate`, `kem_validate`.
- Tests: `tests/hybrid.rs`, including all 70 NIST ACVP ML-KEM-768 cases (`tests/vectors/mlkem768_acvp.txt`, source
  commit and file hashes in its header).

### Changed (2026-12-04, issue #24 step 1: protocol versions)

- Wire format: `Hello` carries `version` and `max_version` (both inside the signed hello input) before its other fields;
  `HelloAck` carries `version` (inside the signed ack input). New message `VersionReject` (tag 9) lists the versions a
  receiver accepts; new reject code `Downgrade` (8). Old hellos no longer parse; nothing was released, so no shim.
- Negotiation: the sender tries its latest version and, after a `VersionReject`, retries once with the highest common
  version at or above its minimum. A receiver refuses a hello whose `max_version` shows that both sides accept a newer
  version (downgrade check). New `ReceiverConfig::min_version`, `Sender::with_min_version`, `ReceiverStats::rejected_version`
  and `rejected_downgrade`, module `pathguard::version`. Only version 1 exists; the post-quantum hybrid will be version 2.
- Fuzz seeds regenerated (the hello seeds for the new layout; the policy seeds had not been refreshed after PR #37).

### Operational prototype (merged into `main` on 2026-12-03)

- TCP transport, `pathguard recv` and `send`, and test tools `relay` (hostile relay modes) and `flood`.
- Network bench in Linux network namespaces with `tc netem`, run on GitHub Actions; first results archived in `assets/tests/test-2/`.
- Fixed: the receiver's global handshake limit counted unauthenticated hellos, so one source could lock out honest senders.
  The transport now applies a per-source-IP hello limit first (`--per-ip-hellos`, default 64 per 10 s) and answers `Busy`;
  the sender reports `SendError::Busy` (CLI exit code 6). Limits and trade-offs in `docs/THREAT_MODEL.md`.
- Docs: mechanism A is described as active-tampering detection; the measured timing limit for relay detection is cited.

### Changed (2026-12-04)

- Repository: `main` is the only branch. `dev`, `operational-prototype` and all result branches were checked against
  `main` and `assets/` and deleted (record in `assets/branch-archive.md`). Bench and research workflows run only by
  `workflow_dispatch` on a short branch off `main` (PR #38).

- `TransportSplit` threshold scales with the measured jitter: the note is recorded when the median gap reaches
  `max(cross_layer_gap_ms, cross_layer_z * 1.2533 * spread / sqrt(n))`, spread being 1.4826 times the median absolute
  deviation of the gaps, and only with at least `cross_layer_min_probes` samples. New policy settings `cross_layer_min_probes`
  (default 10) and `cross_layer_z` (default 4); `cross_layer_gap_ms` is now the floor. When `probes_per_path` is smaller,
  timing probes (built like ordinary probes) top up the samples; their loss is ignored and they do not count toward
  verification or the RTT detector. The diagnostic is now **off by default** (`cross_layer_gap_ms = 0` in `baseline` and
  `balanced`) and on in `paranoid` (5 ms), because the timing probes about double send latency (test-5). Reason for the change: 7.5 to 60% false notes on direct links with 5 to 8 ms jitter in test-4.
  `PathReport` gains `gap_spread_ms`, `split_threshold_ms`, `gap_samples_ms`, `connect_samples_ms`; new
  `sender::transport_split_test`. The CLI prints one `PATHSTAT` line per path.
- Fixed: the receiver and the test relay accepted connections by polling every 2 ms, which delayed each request by up to 2 ms
  after the TCP handshake and added a gap of about 2 ms to every direct path. Both now use a blocking accept
  (`transport::accept_until`), woken at shutdown by a connection to the listener.
- Fixed: `write_frame` wrote the length and the body in two calls, so with `TCP_NODELAY` every frame was two segments and
  each exchange waited for the later of two independently delayed packets per direction. On a jittered link this added a
  median 3.5 ms to request/reply time over a direct path (bench run 47183850741, netem uniform 5 ms jitter), which the
  TransportSplit diagnostic took for a relay. Frames are now written in one call. Bytes on the wire are unchanged.
- Bench: each profile runs as six parallel jobs (topology times two halves of the relay modes), result branches are `bench-results-<run>-<profile>-<topology>-<half>`, merged for analysis by `merge_parts.sh`; every
  cell writes the raw gap and connect samples to `gapstats.csv`; a new split stage sends honest traffic with no flood over the
  direct link and through the relay; `testing/bench/split_analysis.py` recomputes the decision for other parameters.

### Changed (dev, 2026-12-03)

- Findings are classified as security evidence or path-quality notes (`Finding::class`, `is_alert`). Only security findings
  are alerts and count toward the suspicion score. Lost or slow probes, a lost hello, `Busy`, an unacknowledged payload and a
  canary-source outage are notes. Reason: 12 to 25% false alerts at 5% loss in the network bench, which an attacker who drops
  packets could exploit to cause alert fatigue. `SendReport::alerts()` and `quality_notes()`; the CLI `RESULT` line adds
  `alerts=` and `quality=`.
- A hello that gets no answer is recorded as a lost hello (`NoReply`, path quality), not as a critical handshake failure.
- Probe round-trip times exclude TCP connection set-up, which is measured separately (`PathResponse::connect`). Breaking for custom `Path` implementations: set `connect: None` when the transport has no connection set-up.
- New `TransportSplit` diagnostic and `cross_layer_gap_ms` policy setting (default 5 ms, 0 disables): flags a path whose
  request/reply time exceeds its TCP connect time by the threshold, as a relay that terminates TCP produces. Never an alert.
  `PathReport` gains `median_connect_ms` and `median_gap_ms`.
- Bench: each flood-stage receiver writes its own log (a shared log let one receiver overwrite another's lines and failed
  invariant V3 spuriously in run 47131782284); results record alerts, quality notes and TransportSplit per send; Wilson
  bounds are clamped to [0, 100].

### Changed (breaking, draft protocol)

- Receivers are deny-by-default: a sender must be allowed explicitly (`allow_sender`, `set_sender_policy`) or the receiver must opt out with `allow_any_authenticated_sender` (#10).
- The hello message carries a signed timestamp. Receivers reject stale or future hellos, replayed hellos (bounded replay cache), expired sessions, and enforce handshake rate and session caps (#9). New reject codes `Stale` (6) and `TooLarge` (7).
- Protocol size and count limits live in one module and are enforced before allocation. Delivered payloads sit in a bounded queue with backpressure. Per-session probe and payload caps (#15).
- Canary events are session-scoped: polling removes only the polling session's hits, so concurrent senders no longer consume each other's events. Late touches are collected with `collect_late_events` and mark the session compromised (#11).
- Separately deployable canary service (`pathguard canary-serve`) with authenticated registration and signed answers, plus `RemoteCanary`. Outages are reported as `Unchecked`, never as clean; `canary_required` makes them blocking (#13).
- Simulator splits response attacks into `tampered-hello-ack`, `forged-reply-mac`, `replayed-reply`, `rewritten-reply-ids` and `duplicate-replies`, each asserted to fail at its own check (#12). Adds `payload-only-tamper` and payload-failure classification (`PayloadRejected`, `PayloadAckInvalid`, `PayloadUnacknowledged`); a failed payload invalidates the session without automatic retry (#14).
- Property-based tests (including a receiver state-machine model), a deterministic mutation fuzzer with allocation tracking, and `cargo-fuzz` targets with a scheduled fuzz workflow (#16).
- CI: actions pinned to commit SHAs with a check that enforces it, MSRV 1.88 and stable, `ci-success` aggregate check, fuzz targets build check, documented branch protection recommendations (#17).

### Added

- Reference implementation in Rust: Ed25519 pinned-identity handshake, X25519 key agreement, HKDF key schedule, ChaCha20-Poly1305 payload encryption.
- Sender and receiver state machines with replay protection, authenticated probe replies, authenticated close.
- Mechanisms A to E: interception detection, active decoys, multi-path verification, payload-like decoys, canary invalidation.
- TOML policies with `baseline`, `balanced` and `paranoid` presets and validation.
- Deterministic network simulator with 13 adversary and network scenarios.
- `pathguard` CLI: `demo`, `scenarios`, `matrix`, `policy`, `keygen`.
- Protocol specification, threat model, architecture, evaluation and roadmap documents.

### Changed

- Upgraded the cryptography and randomness stack together: `chacha20poly1305` 0.11, `hmac` 0.13, `hkdf` 0.13, `sha2` 0.11, `ed25519-dalek` 3, `x25519-dalek` 3, `rand` 0.10, `toml` 1.2.
- Minimum supported Rust version raised from 1.85 to 1.88.
- CI uses `actions/checkout@v7`.

### Fixed

- Repository URL typo (`PathGaurd`) in the README, `Cargo.toml`, `CITATION.cff`, `NOTICE`, `CONTRIBUTING.md` and issue template config.
