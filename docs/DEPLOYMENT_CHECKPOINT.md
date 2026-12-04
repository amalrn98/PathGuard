# Deployment checkpoint

The big picture for anyone picking up PathGuard: where it stands, the engineering work between here and
deployment-ready, and every automated workflow. Updated at each milestone. For session-level detail (runs in
flight, exact next steps) see `docs/research/HANDOFF.md`.

**Checkpoint: 2026-12-04, session 8.** Version 0.2.0-beta.1, labelled **beta** (owner, session 8). Stage 2 is
complete (6 of 6). Earlier record, session 7 (PRs up to #74): version 0.1.0, labelled **alpha**.
Stage 1 progress: 7 of 7 items done (TransportSplit fix, post-quantum hybrid, DoS hardening, real-network measurements,
long fuzzing, formal model, canary persistence); #54 fixed and confirmed over the WAN. Stage 1 is complete and the
label moved to alpha. Issues #24 and #26 were audited against their acceptance criteria and closed. Session 7: the owner
answered the stage 2 questions (see "Stage 2 decisions" and "Standing decisions"); stage 2 starts with #23. The
independent security review (issue #21) is the gate to stable, not to beta, and is left out of the counts on this page.

## What PathGuard is, on current evidence

A fail-closed data transfer tool with a pinned receiver key, authenticated encryption, and detection of active
tampering before release. It is **not** an interception detector: a relay that only forwards is invisible to the
endpoints, and timing can only catch relays that add delay above the path's jitter (`docs/research/02`, `03`).

## Where we are

| Area | State | Evidence |
|---|---|---|
| Protocol core: pinned-identity handshake (hybrid, protocol version 2), HKDF, ChaCha20-Poly1305, replay protection, fail-closed release | Done | `docs/PROTOCOL.md`, 252 tests |
| TCP transport, `pathguard recv` / `send` | Done | `tests/tcp_transport.rs`, issue #20 closed |
| Safety invariants under clean, 0.5% and 5% loss (no altered payload delivered, no plaintext on the wire) | Passing | `assets/tests/test-2/`, `test-3/` |
| Traffic analysis (#23): opt-in payload padding to buckets inside the encryption; observer view measured; residual leakage documented | Done (session 7); no traffic-analysis resistance claimed | `docs/TRAFFIC_ANALYSIS.md`, `tests/padding.rs`, `assets/tests/traffic-shape-47406656326/` |
| Active-tampering detection (tampered, forged, replayed, duplicated replies; payload tampering) | Done, measured | `assets/tests/test-2/` |
| Loss and delay never raise alerts (alert-fatigue resistance) | Done; 0% honest false alerts at 0.5% and 5% loss (were up to 49.5%) | `assets/tests/test-4/` |
| Single-source hello flood | Mitigated: per-IP limit, 100% honest delivery under flood | `assets/tests/test-3/` |
| Distributed hello flood (200 sources) | Mitigated: returning senders 180/180 delivered; first contact 100% with an allow-list against strangers, 33 to 87% with copied keys or `--allow-any` (documented residual) | `assets/tests/dflood-README.md` |
| TransportSplit diagnostic (TCP-terminating relay) | Fixed (PR #37): threshold scaled to measured jitter, 10 samples; two endpoint timing bugs fixed (2 ms polling accept, two-segment frames). Direct-link false notes 0% on wan (were 7.5 to 35%), 0 to 2.5% on lossy (were 20 to 60%); relay noted 100% on wan, 81 to 92% on lossy; costs about 2x send latency while on, so it is off by default and on in `paranoid` (owner decision 2026-12-04); a relay adding under the 5 ms floor (clean) is not noted | `assets/tests/test-5/`, `docs/research/08` |
| Canary alert stops retries over the snooping path (#54, option 2) | Done in code (session 6): touched tokens taint their path for the rest of the send; retries avoid it; withheld when too few clean paths remain. WAN re-run 47333799602 (via relay): 48 of 48 immediately snooped sends withheld on attempt 1, 0 delivered over a tainted path | `tests/canary_taint.rs`, `docs/PROTOCOL.md` section 8, `assets/tests/wan-README.md` |
| Canary service | Works, single instance; with `--state-dir` registrations and events survive restarts (checksummed journal, lock file, #25); key rotation with `--previous-key-file`; load limits (5 s request deadline, 8 connections per source, 8 events per token) | `docs/CANARY_SERVICE.md`, `tests/canary_persistence.rs`, `tests/canary_load.rs` |
| Handshake cost after post-quantum | Measured: unauthenticated hello at most about 60 us, accepted hello about 1.5 ms (p90 about 3 ms) | `assets/tests/handshake-cost-47277848506/` |
| Formal model of the version 2 handshake (ProVerif, symbolic) | Done: 8 scenarios, 32 queries as expected; authentication, payload secrecy and forward secrecy hold while at least one scheme of each pair holds; no flaw found | `docs/FORMAL.md`, `assets/tests/proverif-47342646320/` |
| Hybrid identities Ed25519 + ML-DSA-65 (both signatures required; pin = hash of both keys) | Done (issue #24 step 3) | `tests/identity.rs`, NIST ACVP and Wycheproof vectors |
| Hybrid key agreement X25519 + ML-KEM-768 (protocol version 2, default; classical hello refused) | Done (issue #24 step 2) | `tests/hybrid.rs`, NIST ACVP vectors |
| Protocol versioning: signed version bytes, `VersionReject`, downgrade check, `min_version` on both sides | Done (issue #24 step 1) | `docs/PROTOCOL.md` 3.1, `tests/version.rs` |
| Wire-format freeze: version 2 frozen, signed extension block, golden vectors, compatibility tests | Done (session 7) | `docs/PROTOCOL.md` 2.1 and 2.2, `tests/wire_vectors.rs`, `tests/compat.rs` |
| Key management: encrypted identity file, pin sets, revocation files, allow-list reload on SIGHUP | Done (session 7) | `docs/KEY_MANAGEMENT.md`, `tests/key_management.rs` |
| Operational limits: platforms, size and resource limits, deployment requirements | Done (session 7) | `docs/OPERATIONS.md` |
| CI: tests on MSRV and stable, lint, audit, fuzz build, pinned actions; `main` protected | Done | `docs/CI.md`, issue #19 closed |
| Real-network measurements (#22) | Done, via relay: 4 runs, 7,443 sends between runners on different machines over Pinggy (or Cloudflare) tunnels; invariants pass; honest security alerts 0 of 3,420; attacks withheld 100%, tampered payloads never delivered; route changes raise no alerts; canary false alerts 0 of 165, late detection 758 ms median. Finding: a canary alert did not stop the automatic retry (#54, fixed in #57). Geographic run 1 (Vercel Sandbox, via relay): senders in Frankfurt, Singapore, Sao Paulo and Sydney to a receiver in Washington, D.C.; 312 sends, invariants pass, honest alerts 0 of 140 | `assets/tests/wan-README.md`, `assets/tests/geo-README.md`, `docs/WAN.md`, `docs/GEO.md` |

## Engineering work to deployment-ready (excluding the external review)

Each item closes when its PR merges with evidence in `assets/`. Order matters where noted.

### Stage 1: alpha

- [x] **TransportSplit noise fix.** Scale the threshold to measured jitter, use more probes; bench shows a low false-positive rate on direct links. (PR #37, `assets/tests/test-5/`)
- [x] **Post-quantum hybrid (#24).** Done 2026-12-04: PRs #41 (version field and negotiation), #42 (X25519 + ML-KEM-768, NIST ACVP vectors), #43 (Ed25519 + ML-DSA-65 identities, pin = hash of both keys, ACVP and Wycheproof vectors). Protocol version 2 only (`docs/PQ_PLAN.md`). Formal model and wire-format freeze still to come.
- [x] **DoS hardening (#26).** Done 2026-12-04 (PRs #44 to #47): authorization before signature work, budgets per (identity, source group) with IPv6 /56 grouping, known-good pairs, global cap sized for CPU (run 47277848506); stateless cookies dropped (TCP already proves the source address; owner decision); canary service slow-drip deadline, per-source connection cap, per-token event cap (`tests/canary_load.rs`); distributed-flood bench: returning senders 180/180 delivered under 200-source floods, first contact 100% against strangers with an allow-list, 33 to 87% in the documented residual (`assets/tests/dflood-README.md`). Residuals in `docs/THREAT_MODEL.md`.
- [x] **Real-network measurements (#22).** Done 2026-12-04 (PRs #50 to #53, archive PR #55): four `wan-measure.yml` runs, all labelled via relay; honest, attack, route-change and canary cells under four impairment profiles, time to verdict and detection, Wilson intervals (`assets/tests/wan-README.md`). Run 1 partly void, run 2 with an outage, both kept. Follow-up: #54 (canary alert does not stop the retry); owner chose option 2. #22 closed by the owner's decision.
- [x] **Long fuzzing.** Done 2026-12-04 (run 47335213266, archive PR #65): all five targets (`message_decode`, `receiver_handle`, `policy_toml`, `canary_service_request`, `canary_scan`) ran 5.5 h each on GitHub-hosted runners, 4.1 million to 4.1 billion executions per target; no crashes, leaks, timeouts or OOMs, so nothing to triage (`assets/tests/fuzz-47335213266/`). No findings is evidence, not proof; the weekly 60-second schedule continues.
- [x] **Formal model of the handshake.** Done 2026-12-04 (PR #61; owner chose ProVerif): symbolic model of the version 2 handshake, key schedule and payload in `formal/`, eight scenarios (each signature scheme broken, each key agreement broken, both broken as sanity checks, forward secrecy); all 32 query results as expected, no flaw found (`docs/FORMAL.md`, `assets/tests/proverif-47342646320/`). Symbolic only; replay cache, timestamps and version negotiation are outside the model.
- [x] **Canary service (#25).** Done 2026-12-04: `canary-serve --state-dir` keeps registrations and events in a checksummed, synced, compacted journal and restores them on start; one process per directory (lock); key rotation with `--previous-key-file`. Single instance by design (owner decision). Tests: `tests/canary_persistence.rs`; operations in `docs/CANARY_SERVICE.md`.

Exit: all of the above merged, bench and WAN results archived, no open critical findings. The owner decides the label change.
**Met 2026-12-04; label moved to alpha.**

### Stage 2: deployment-ready (exit: beta)

In the owner's order (session 7). #23 comes first because it adds a padding field that must be in the frozen format.

- [x] **Traffic-analysis options (#23).** Done 2026-12-04, session 7 (PRs #69, #70): opt-in length padding to fixed buckets inside the encryption (`[padding]`, on in `paranoid`); observer view, cost and six residual leaks in `docs/TRAFFIC_ANALYSIS.md`; runs on a GitHub-hosted runner (47406656326) and in the session container, both loopback: padded payloads show only bucket sizes, bandwidth +0% to +1.9% up to 1 KiB and up to +143% just above a bucket, about +1 ms when padding adds 160 KB. No traffic-analysis resistance claimed.
- [x] **Wire-format freeze** with versioning. Done 2026-12-04, session 7: signed extension block in hello and ack (up to 8 typed, length-prefixed entries, 1024 bytes, critical bit; reject code 9); padding frame from #23; version 2 frozen by 45 golden vectors (`tests/vectors/wire_v2.txt`: every message, signed inputs, transcript, key schedule, MACs, payload and decoy ciphertext, canary token, and a recorded signed hello every build must accept); compatibility tests in `tests/compat.rs`; freeze rules and the deprecation window (current and previous version, `min_version`) in `docs/PROTOCOL.md` section 2.2.
- [x] **Key management.** Done 2026-12-04, session 7: optional passphrase-encrypted identity file (Argon2id, RFC 9106 second recommended parameters, ChaCha20-Poly1305; the plain file stays; `key-encrypt`, `key-decrypt`); sender pin sets (primary plus up to three backups, the sender moves on after `AuthFailed` and remembers the key that worked); signed revocation statements as files (`keygen --revocation-out`, `revoke`, `send --revocation`; signer must be in the pin set); `recv --allow-file` re-read on SIGHUP, a bad file keeps the current list. `docs/KEY_MANAGEMENT.md`, `tests/key_management.rs` (including the real binary and a real SIGHUP), new fuzz target `key_files`.
- [x] **Operational limits documented.** Done 2026-12-04, session 7: `docs/OPERATIONS.md` (supported platforms, Linux x86_64 and aarch64, with aarch64 not yet built in CI; TCP only; size limits; receiver defaults and ceilings; canary limits; computed memory budget; what the deployment must provide: firewalling, upstream rate limiting, time sync, secret storage, supervision, log handling). Sustained-load behaviour is not measured.
- [x] **Deployment packaging.** Done 2026-12-04, session 8 (PRs #76, #77): `recv --config` TOML file, JSON logs, Prometheus text metrics and `/healthz` on a separate admin address, `pathguard health`; hardened systemd unit (`systemd-analyze security` exposure 1.1) and a distroless container image on GHCR (`ghcr.io/amalrn98/pathguard`, amd64 and arm64), both smoke-tested on every pull request; aarch64 tests in CI; `docs/DEPLOYMENT.md`. Evidence: `assets/tests/packaging-47422001019/`, `assets/tests/ghcr-47424054391/`. The guide has been followed by CI scripts, not yet by a person outside the project.
- [x] **Release process.** Done 2026-12-04, session 8 (PRs #81, #82): `release.yml` builds each Linux target twice in a pinned image and fails unless the builds are identical, writes `SHA256SUMS` and notes from the changelog, and on `publish=true` creates the tag, the GitHub release and the image version tag; `docs/RELEASE.md` (versions, steps, rebuild recipe, security response with target times); `assets/CLAIMS.md` maps README claims to evidence. Evidence: `assets/tests/release-47422764352/`, `assets/tests/release-47426341507/` (same hashes in both runs). The security response steps have not been exercised with a real report.

Exit: a deployment guide someone outside the project can follow, every claim in the README backed by evidence in `assets/`.
The owner then moves the label to beta.
**Met 2026-12-04, session 8; label moved to beta by the owner; first release `v0.2.0-beta.1`.**

### After stage 2: stable

Final checks and the independent review (#21, owner decision 2026-12-04, session 7), then stable. Publication was
decided in session 8: container image on GHCR, and a GitHub release with binaries for beta (see "Standing decisions").

### Stage 2 decisions (owner, session 7, 2026-12-04)

The six questions listed here at the end of session 6 were asked at the start of session 7. Every answer is recorded
under "Standing decisions" below; the options offered are kept in `docs/research/HANDOFF.md` (session 6 start-here
record).

## Progress and estimate (2026-12-04, session 7)

These are estimates by the agent session, not measurements; revisit them at each checkpoint.

* **By item count:** 11 of 13 engineering items done (85%). Stage 1: 7 of 7. Stage 2: 4 of 6 (#23, wire-format freeze, key management, operational limits). The external review
  (#21, gate to stable) and the research track are not counted.
* **By effort (rough):** about 82%. The owner's stage 2 decisions removed the open design questions; what remains is
  defined work. The decisions add some scope: key management now includes pin sets, signed revocation files, an
  encrypted identity file and a reloadable allow-list; packaging includes a container image, a Prometheus endpoint and
  aarch64 builds.

| Remaining | Size | Sessions (rough) |
|---|---|---|
| Deployment packaging (config file, systemd, container, JSON logs, Prometheus, health checks, aarch64), release process | Medium, ordinary engineering | 1.5 to 2 |

* **Total:** about 1.5 to 2 sessions like session 6; 2 is a reasonable planning figure.
* **What could push it past that:** a crash found by fuzzing the new parsers (extension block, revocation and identity
  files), or reproducible builds needing more toolchain work than expected. Not included: the external review and its
  waiting time, and the research track.

## Workflows

| Workflow | File | Runs on | Purpose | Output |
|---|---|---|---|---|
| CI | `ci.yml` | Push to `main`, every pull request, manual | Tests (MSRV 1.97 and stable), lint (fmt, clippy), dependency audit, fuzz-target build, pinned-action check; aggregate `ci-success` is required to merge | Pass or fail on the PR |
| Fuzz | `fuzz.yml` | Weekly (Monday 03:17 UTC), manual with `seconds` (1 to 19800, 5.5 h per target) | Coverage-guided fuzzing of the decoder, receiver, policy parser, canary service and scanner | Crashing inputs as artifacts; a manual run also publishes `fuzz-<run>-<target>` (log excerpt, final stats, crashes), then archived in `assets/tests/` |
| Network bench | `bench.yml` | Manual, on a branch off `main` (input `only_split` runs only the TransportSplit stage) | Sender, hostile relay and receiver in network namespaces with netem (clean, wan, lossy), six jobs per profile (topology times two halves of the relay modes); safety invariants, false-alert rates, attack outcomes, flood stage, TransportSplit stage with raw gap samples | Branch `bench-results-<run>-<profile>-<part>`, then archived in `assets/tests/` |
| RTT study | `rtt-study.yml` | Manual, on a branch off `main` | Research Exp. 1: smallest relay delay timing can detect, normal and Pareto jitter | Branch `rtt-study-<run>-...`, then `assets/research-runs/` |
| Independence study | `independence-study.yml` | Manual, on a branch off `main` | Research Exp. 2: can delay correlation show two paths are independent | Branch `independence-<run>`, then `assets/research-runs/` |
| Cross-layer study | `crosslayer-study.yml` | Manual, on a branch off `main` | Research Exp. 3: TCP connect time against request/reply time, and a relay that hides the gap | Branch `crosslayer-<run>-...`, then `assets/research-runs/` |
| WAN measurements | `wan-measure.yml` | Manual, on `main` or a branch off it (input `profiles`; about 50 min) | Issue #22: receiver, canary service and sender on three runners per round, joined by Pinggy tunnels (via relay); impairment profiles, hostile relay modes, route change, canary snooping (`docs/WAN.md`) | Branch `wan-<run>`, then `assets/tests/` |
| WAN probe | `wan-probe.yml` | Manual, on a branch off `main` | Two runners on different machines: direct reachability and public TCP tunnels (Pinggy works) | Job log and step summary only |
| Handshake cost | `handshake-cost.yml` | Manual, on a branch off `main` | Issue #26: `examples/handshake_cost.rs` three times (receiver work per hello, signing, verification, ML-KEM) | Branch `handshake-cost-<run>`, then `assets/tests/` |
| Distributed flood | `dflood.yml` | Manual, on a branch off `main` | Issue #26: hello flood from 200 source addresses (random or copied identities) against allow-list and allow-any receivers, with a returning and a first-contact sender; clean and wan | Branch `dflood-<run>-<profile>`, then `assets/tests/` |
| ProVerif | `proverif.yml` | Push to `main` and pull requests touching `formal/`, manual | Runs every scenario of the formal model with ProVerif 2.05 and compares each query with `formal/expected.txt` | Job log summary; artifact `proverif-out` |
| Test bed binary | `testbed-bin.yml` | Manual | Builds the release binary and publishes it to the rolling pre-release `testbed-bin` with SHA256SUMS (for Vercel Sandbox test beds, `docs/GEO.md`) | Release asset |
| Traffic shape | `traffic-shape.yml` | Manual, on `main` or a branch off it (input `reps`, 1 to 200) | Issue #23: `examples/traffic_shape.rs` on loopback; what a passive observer sees per message, payload padding off and on, bandwidth and latency | Branch `traffic-shape-<run>`, then `assets/tests/` |
| Geo collect | `geo-collect.yml` | Manual (inputs `name`, `items`) | Fetches result tarballs that Vercel sandboxes serve, checks SHA-256, refuses key files | Branch `geo-<name>`, then `assets/tests/` |
| Dependabot | `.github/dependabot.yml` | Weekly | Dependency update PRs (cryptography crates grouped) | Pull requests |

Bench and study runs take 10 minutes (studies) to about 1 hour (bench, lossy profile, 18 parallel jobs). Starting a second
bench run on the same branch cancels the first (an `only_split` run has its own group and does not).

## How work moves

1. `main` is the only long-lived branch. Work happens on a short branch off `main`, one per change.
2. Bench and study workflows are started by hand (`workflow_dispatch`) on that branch (or on `main`); their result branches
   are reviewed, copied into `assets/` with a README, checked file by file, recorded in `assets/branch-archive.md`, and then
   deleted (by the agent where its credentials allow, otherwise by the owner from a one-line command).
3. A pull request to `main` must pass `ci-success`. From session 6 the agent posts the PR details (changes, every check,
   workflow runs) in the session before merging, then merges; the owner reviews afterwards.
4. Issues close only when the work is done; each open issue carries a status comment.

## Standing decisions (owner)

- Zero cost: no payment cards on any service. GitHub Actions is the test bed; WAN tests use free tunnels and are labelled
  "via relay". Oracle Cloud's free VMs were declined because signup needs a card.
- Post-quantum hybrid before the wire-format freeze, not as a later migration.
- Loss and delay must never produce alerts.
- `main` is the only long-lived branch (`dev` and `operational-prototype` retired 2026-12-04).
- TransportSplit diagnostic off by default, on in `paranoid` (latency cost; 2026-12-04).
- DoS (#26): no stateless cookies over TCP; fairness by authorization first, per-(identity, source) budgets and known-good
  pairs instead (2026-12-04).
- Post-quantum crates: `libcrux-ml-kem` for ML-KEM-768, RustCrypto `ml-dsa` for ML-DSA-65, pinned exactly; minimum Rust
  version raised to 1.97 (2026-12-04; evidence in `docs/PQ_PLAN.md`).
- Claims stay as narrow as the evidence; no novelty claims without a documented prior-art comparison.
- The maturity label changes only by the owner's decision. Levels (2026-12-04): alpha after stage 1, beta after
  stage 2 (now, session 8), stable after final checks; release or package publication discussed at the end.
- #54 (2026-12-04): a canary alert taints the paths that carried the touched bait; retries avoid them, and the send is
  withheld when too few clean paths remain (option 2).
- #54 follow-up (2026-12-04, session 6): taint lasts one send. A touch after release marks the session compromised and
  names the path, but does not block the path for later sends (a party that can cause touches could otherwise block it).
- Vercel Sandbox (owner's Hobby account, no card) may be used as a geographic test bed, in the project
  `pathguard-testbed`, within 80% of the monthly free allowance (90% ceiling); usage logged in `assets/vercel-usage.md`
  (2026-12-04, `docs/GEO.md`).
- From session 6 work continues in Claude Code; GitHub Actions stays the default and fallback test bed, and free local
  alternatives (namespaces, local VMs, containers) may be used, labelled as such. Signups need the owner's approval.
- WAN tests run over free, account-free tunnels (Pinggy first, Cloudflare quick tunnel as fallback); every result is
  labelled "via relay" (2026-12-04).
- Stage 2 decisions (session 7, 2026-12-04; the owner chose the option the agent recommended in each case):
  - Order: #23 first, then wire-format freeze, key management, operational limits, packaging, release process.
  - Traffic analysis (#23): opt-in length padding to fixed buckets (for example 256 B, 1 KiB, 4 KiB, 16 KiB, then the
    maximum), padded inside the encryption. No timing options, and the plaintext probe marker stays; both are documented
    as residual leakage.
  - Freeze scope: add a small extension mechanism (optional, signed, length-prefixed fields) and the padding field,
    then freeze every message with byte-exact golden vectors and compatibility tests.
  - Versions at once: a receiver accepts the current and the previous protocol version during a deprecation window set
    by `min_version`; the downgrade check stays.
  - Identity storage: optional passphrase-encrypted identity file (Argon2id, ChaCha20-Poly1305); the plain mode 0600
    file stays available for automation.
  - Receiver key rotation: pin sets. Senders pin a primary and a backup key (backup kept offline); no signed rotation
    statements.
  - Revocation: a signed revocation statement for a receiver key, handed to senders as a file; senders refuse a revoked
    pin. No online service.
  - Allow-list: a file reloaded on SIGHUP; removals close live sessions as `revoke_sender` does. No admin socket.
  - Service form: systemd unit with config file, and a container image on GitHub Container Registry.
  - Observability: JSON logs and a Prometheus text metrics endpoint; no OpenTelemetry.
  - Platforms: Linux x86_64 and aarch64.
  - UDP or QUIC: not planned; TCP only, documented as a limit.
  - Independent review (#21): the gate to stable, not to beta. Beta stays labelled unaudited. (Replaces the 2026-12-03
    comment on #21 that tied the review to any label above alpha.)
- Publication (session 8, 2026-12-04; the owner chose the option the agent recommended in each case):
  - Container image: the agent may push the receiver image to GitHub Container Registry as a public package under
    this repository (`ghcr.io/amalrn98/pathguard`) once the image build workflow passes.
  - Beta release: when stage 2 is done, beta comes with a published GitHub release: a tag, the changelog, binaries for
    Linux x86_64 and aarch64, and `SHA256SUMS`. It is marked as a pre-release and labelled unaudited.
  - Within these two answers the agent may push and publish without asking again; anything beyond them needs the
    owner.
  - Beta label (session 8, 2026-12-04): the owner approved moving the label to beta and publishing `v0.2.0-beta.1`
    in session 8, after the long fuzz run (47418488315) is archived.
