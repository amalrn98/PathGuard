# PathGuard handoff (end of session 5, 2026-12-04)

Written so a fresh session can continue without the earlier conversation. For the big picture (status, engineering
work to deployment-ready, every workflow), read `docs/DEPLOYMENT_CHECKPOINT.md`. Then read **Start here** below;
everything after it is the detailed record. For research context, read `07-c1-outline.md` next.

## Start here: end of session 7, for session 8 (2026-12-04)

**Repository.** `main` (PR #73 or later); protected (PR, `ci-success`, up to date). One branch besides `main` remains:
`traffic-shape-47406656326`, already archived (`assets/branch-archive.md`, files in
`assets/tests/traffic-shape-47406656326/`); the session could not delete it, so the owner runs
`git push origin --delete traffic-shape-47406656326`. Open issue: #21 (independent review, gate to stable).
Label: **alpha**. Tests: 252, all passing.

**Done in session 7.**
1. **Stage 2 decisions (PR #68).** The owner answered all 13 questions (all recommended options); recorded under
   "Standing decisions" in `docs/DEPLOYMENT_CHECKPOINT.md`. UDP and QUIC not planned; #21 gates stable.
2. **#23 traffic analysis (PRs #69, #70), issue closed.** Opt-in payload padding to buckets inside the encryption
   (TLS 1.3 inner-plaintext layout), on in `paranoid`; `docs/TRAFFIC_ANALYSIS.md`; Actions run 47406656326 (loopback):
   about +1 ms worst case. Timing and the probe marker stay visible (owner decision).
3. **Wire-format freeze (PR #71).** Signed extension block in hello and ack (critical bit, reject code 9); protocol
   version 2 frozen by 45 golden vectors (`tests/vectors/wire_v2.txt`, including a recorded signed hello every build
   must accept) and `tests/compat.rs`; freeze rules and deprecation window in `docs/PROTOCOL.md` 2.2. Hello and ack grew
   by one byte, so builds before PR #71 do not interoperate with later ones; the version stays 2 (no deployed peers).
4. **Key management (PR #72).** Encrypted identity file (Argon2id, ChaCha20-Poly1305), sender pin sets with backups,
   signed revocation files, `recv --allow-file` re-read on SIGHUP; `docs/KEY_MANAGEMENT.md`; new fuzz target
   `key_files` (not yet in a long run).
5. **Operational limits (PR #73).** `docs/OPERATIONS.md`: platforms, size and receiver limits with ceilings, computed
   memory budget, what the deployment must provide. aarch64 is decided but not yet built or tested in CI.

Stage 2 is 4 of 6. Remaining: deployment packaging, release process.

**Next steps.**
1. **Deployment packaging** (decided: systemd unit with config file, container image on GitHub Container Registry,
   JSON logs, Prometheus text metrics endpoint, health checks, Linux x86_64 and aarch64). Suggested order: a receiver
   config file (TOML, the `recv` flags plus `--allow-file`, `--passphrase-file`); JSON log lines behind a flag; a
   metrics and health listener on a separate local port (`Receiver::stats()` already has the counters); aarch64 build
   and test job in CI (a GitHub-hosted arm64 runner, free for public repositories; check first); systemd unit with
   hardening options and `LoadCredential=` for the passphrase; Dockerfile and a workflow that builds the image. Pushing
   the image to GHCR publishes a package: the owner deferred publication decisions to the end of stage 2, so build the
   image in CI but ask before the first push.
2. **Release process.** Versioned releases with the changelog, reproducible builds (check two builds give identical
   binaries), and a tested response process for `SECURITY.md` (advisory draft, fix release dry run). Ask the owner
   before publishing any release.
3. Then the end-of-stage-2 questions: beta label, and whether and how to publish releases and packages.
4. A long fuzz run including `key_files` (dispatch `fuzz.yml`; about 5.5 h per target).

### Session 8 prompt (the owner pastes this into a fresh session)

```text
PathGuard session 8. Repository amalrn98/PathGuard. Follow CLAUDE.md. Read, in order:
docs/DEPLOYMENT_CHECKPOINT.md (whole file), docs/research/HANDOFF.md from "Start here" to the next "##" heading and
"Practical notes for the next session", then issue #21 with its comments.

State: alpha since 2026-12-04. Stage 1 is complete (7 of 7). Stage 2 (exit: beta) is 4 of 6: #23 padding, the
wire-format freeze, key management and operational limits are done. Remaining: deployment packaging, then the release
process, as decided in "Standing decisions". Before pushing any container image or publishing any release, ask me.

Working agreement, unchanged: you decide implementation details; I decide strategy. Zero cost, ask before any signup.
Short branch off freshly fetched origin/main per change, PR opened as ready, CI must pass. Before merging, post the PR
number and link, what changed, every check and its result, workflow runs and their status, anything left open; then
merge. Branch hygiene after each merge (archive, record in assets/branch-archive.md, delete; if refused, give me the
one-line delete command). Evidence in assets/ with a README, blob-hash checked, negative and void runs kept. Label
every result by test bed. No novelty claims without a prior-art comparison; use Firecrawl alongside native search.
Keep the checkpoint (with the progress estimate), the handoff and CHANGELOG current, and rewrite the handoff's
"Start here" and the next session's prompt at the end of the session.
```

## Session 7 start-here (kept for the record)

**Repository.** `main` (PR #66 or later) is the only branch; protected (PR, `ci-success`, up to date). No result
branches remain. Open issues: #21 (independent review, external gate) and #23 (traffic analysis, stage 2).
Label: **alpha**. Tests: 209, all passing.

**Done in session 6.**
1. **#54 fixed (PR #57), confirmed (PR #60), issue closed.** Option 2: a touched canary token taints the path that carried
   it for the rest of the send; retries avoid tainted paths; withheld when too few clean paths remain (owner: taint lasts
   one send). WAN run 47333799602 (via relay): 48 of 48 immediately snooped sends withheld on attempt 1, 0 delivered over a
   tainted path, honest canary sends 0 of 60 false alerts.
2. **Geographic test bed (PRs #59, #62)** on Vercel Sandbox (owner-approved, Hobby plan, budget 80%, ceiling 90%, ledger
   `assets/vercel-usage.md`): receiver and canary in iad1, senders in fra1, sin1, gru1, syd1. Run geo1 (via relay): 312
   sends, invariants pass, honest security alerts 0 of 140, attacks withheld 100%, snooped 16 of 16 withheld, late
   detection median 1,079 ms. Used 0.7% CPU, 0.96% memory, 1.44% transfer of the month.
3. **Formal model (PR #61, owner chose ProVerif).** `formal/`, `docs/FORMAL.md`, workflow `proverif.yml` (runs on PRs
   touching `formal/`). 8 scenarios, 32 queries, all as expected; no flaw found. Symbolic only. Prior art compared:
   PQXDH, iMessage PQ3, KEMTLS.
4. **#25 canary persistence (PR #63, owner chose single instance with an on-disk journal), issue closed.**
   `canary-serve --state-dir`, checksummed journal synced per record, compaction, lock file, `503` on a failed
   registration write, key rotation with `--previous-key-file`. 9 tests in `tests/canary_persistence.rs`.
5. **Long fuzzing (PRs #58, #65).** `fuzz.yml` takes up to 19,800 s per target and publishes `fuzz-<run>-<target>`
   branches. Run 47335213266: all five targets 5.5 h each, 4.1 million to 4.1 billion executions, no crashes, leaks,
   timeouts or OOMs (`assets/tests/fuzz-47335213266/`). Stage 1 is 7 of 7.

6. **Label moved to alpha (owner, 2026-12-04).** Levels: alpha after stage 1 (now), beta after stage 2, stable after
   final checks; release or package publication discussed at the end. README, ROADMAP, SECURITY.md, crate docs and CLI
   help updated (PR #66). The old README criteria put UDP or QUIC under alpha and the review under beta; both are now
   listed as open scope questions.
7. **#24 and #26 audited and closed (PR #66).** Every acceptance criterion checked against code, tests and docs.
   Stale lines fixed: `docs/PQ_PLAN.md` status (now states the hybrid is supported and mandatory), `docs/THREAT_MODEL.md`
   (global cap 2048, not 256; the stateless-cookie decision written down where it belongs).

**Session 7 progress (2026-12-04).** The owner answered all 13 stage 2 questions (every answer was the recommended
option); recorded under "Standing decisions" in `docs/DEPLOYMENT_CHECKPOINT.md` (branch `docs/stage2-decisions`).
Work order: #23, freeze, key management, operational limits, packaging, release process. #21 gates stable.

**Next steps.**
1. (Done in session 7.) Session 7 starts by asking the owner the stage 2 questions below (with `AskUserQuestion`, at most 4 questions per
   call, 4 options each; the owner can always answer "Other"). Record every answer under "Standing decisions" in
   `docs/DEPLOYMENT_CHECKPOINT.md` before starting work.
2. Then stage 2 in the order the owner picks. Each item: plan, PR, evidence in `assets/`, docs, checkpoint estimate.

### Session 7 prompt (kept for the record)

```text
PathGuard session 7. Repository amalrn98/PathGuard. Follow CLAUDE.md. Read, in order:
docs/DEPLOYMENT_CHECKPOINT.md (whole file), docs/research/HANDOFF.md from "Start here" to the next "##" heading and
"Practical notes for the next session", then the open issues #21 and #23 with their comments.

State: alpha since 2026-12-04. Stage 1 is complete (7 of 7). Stage 2 (exit: beta) has six items: wire-format freeze,
key management, traffic-analysis options (#23), deployment packaging, release process, operational limits.

Before any code, ask me the stage 2 questions listed in the handoff section "Stage 2 questions and options", using
AskUserQuestion (batches of up to 4). Put your recommended option first in each question and say why in one line.
Record my answers under "Standing decisions" in docs/DEPLOYMENT_CHECKPOINT.md in your first PR. Do not ask about
publishing releases or packages; that is decided at the end of stage 2.

Working agreement, unchanged: you decide implementation details; I decide strategy. Zero cost, ask before any signup.
Short branch off freshly fetched origin/main per change, PR opened as ready, CI must pass. Before merging, post the PR
number and link, what changed, every check and its result, workflow runs and their status, anything left open; then
merge. Branch hygiene after each merge (archive, record in assets/branch-archive.md, delete; if refused, give me the
one-line delete command). Evidence in assets/ with a README, blob-hash checked, negative and void runs kept. Label
every result by test bed. No novelty claims without a prior-art comparison; use Firecrawl alongside native search.
Keep the checkpoint (with the progress estimate), the handoff and CHANGELOG current, and rewrite the handoff's
"Start here" and the next session's prompt at the end of the session.
```

### Stage 2 questions and options

Recommendations are the session 6 agent's; the owner decides.

1. **Order of stage 2 work.**
   * A (recommended): #23 decision, then wire-format freeze, key management, operational limits, packaging, release
     process. #23 may add a padding field, so it must be settled before the freeze.
   * B: freeze the format now; if #23 needs wire changes later, they become protocol version 3.
   * C: packaging and operations first (usable sooner), protocol work after.
2. **Traffic analysis (#23).**
   * A: document the residual only; no wire change. Cheapest; observers still see sizes, timing and probe shape.
   * B (recommended): opt-in length padding to fixed buckets (for example 256 B, 1 KiB, 4 KiB, 16 KiB, then the maximum),
     padding inside the encryption; a padding field reserved in the frozen format. Costs bandwidth only.
   * C: B plus timing options (send jitter, a constant-rate mode). Adds latency and test work.
   * D: B or C, and also make probes look like payload (drop the plaintext `pgprobe:` marker). Changes the decoy design
     that the WAN results measured, so those measurements would need re-running.
3. **Wire-format freeze: scope.**
   * A: freeze every version 2 message exactly as it is; any change becomes version 3.
   * B (recommended): first add a small extension mechanism (optional, signed, length-prefixed fields) and the padding
     field from question 2, then freeze every message. Byte-exact golden vectors and compatibility tests either way.
   * C: freeze only the handshake (hello, ack); data and probe messages may change until beta.
4. **Wire-format freeze: versions at once.**
   * A: one version at a time (today: version 2 only).
   * B (recommended): a receiver accepts the current and the previous version during a deprecation window set by
     `min_version`; the downgrade check stays.
   * C: the operator configures any set of versions.
5. **Identity storage at rest.**
   * A: plain hex seed file, mode 0600 (today), with hardening documented.
   * B (recommended): optional passphrase-encrypted identity file (Argon2id key derivation, ChaCha20-Poly1305); the plain
     file stays available for automation.
   * C: B plus OS keystore or hardware key hooks (more platform work).
6. **Receiver key rotation: how senders learn the new key.**
   * A: manual re-pin out of band (today), with a documented overlap procedure.
   * B: a rotation statement signed by the old key; senders follow it automatically. Risk: whoever steals the old key
     can rotate senders to their own key.
   * C (recommended): pin sets. Senders pin a primary and a backup key (backup kept offline); switching to the backup
     needs no new distribution. Similar to SSH host key lists and backup pins.
   * D: B and C together.
7. **Revocation.**
   * A: local only (today): receivers drop senders; after a receiver compromise, senders re-pin by hand. Documented.
   * B (recommended): a signed revocation statement for a receiver key, handed to senders as a file; senders refuse a
     revoked pin. No online service.
   * C: an online revocation or status service. Needs hosting and becomes an availability dependency.
8. **Allow-list management.**
   * A: CLI flags only, restart to change (today).
   * B (recommended): an allow-list file reloaded on SIGHUP; removals close live sessions, as `revoke_sender` does.
   * C: B plus a local admin socket.
9. **Service form.**
   * A: systemd unit and config file.
   * B: container image (GitHub Container Registry, free for this public repository).
   * C (recommended): both.
10. **Observability.**
    * A: JSON logs only.
    * B (recommended): JSON logs and a Prometheus text metrics endpoint (counters already exist in `Receiver::stats`).
    * C: B plus OpenTelemetry export.
11. **Supported platforms.**
    * A: Linux x86_64 only.
    * B (recommended): Linux x86_64 and aarch64 (both testable free on GitHub Actions).
    * C: B plus macOS. D: C plus Windows.
12. **Scope checks.**
    * UDP or QUIC transports: A (recommended) not planned, TCP only and documented; B after beta; C before beta (reopens
      stateless cookies and the freeze).
    * Independent review (#21): A (recommended) gate to stable; B gate to beta; C not planned, with the unaudited label
      kept.

## Session 6 start-here (kept for the record)


**Repository.** `main` at the merge of PR #65 or later is the only long-lived branch; protected (PR, `ci-success`, up to
date). The five `fuzz-47335213266-<target>` result branches are archived (blob-hash checked) and recorded in
`assets/branch-archive.md`; the session's deletes are refused (HTTP 403), so the owner deletes them if they remain.

**Done in session 6.**
1. **#54 fixed (PR #57), confirmed (PR #60), issue closed.** Option 2: a touched canary token taints the path that carried
   it for the rest of the send; retries avoid tainted paths; withheld when too few clean paths remain (owner: taint lasts
   one send). WAN run 47333799602 (via relay): 48 of 48 immediately snooped sends withheld on attempt 1, 0 delivered over a
   tainted path, honest canary sends 0 of 60 false alerts.
2. **Geographic test bed (PRs #59, #62)** on Vercel Sandbox (owner-approved, Hobby plan, budget 80%, ceiling 90%, ledger
   `assets/vercel-usage.md`): receiver and canary in iad1, senders in fra1, sin1, gru1, syd1. Run geo1 (via relay): 312
   sends, invariants pass, honest security alerts 0 of 140, attacks withheld 100%, snooped 16 of 16 withheld, late
   detection median 1,079 ms. Used 0.7% CPU, 0.96% memory, 1.44% transfer of the month.
3. **Formal model (PR #61, owner chose ProVerif).** `formal/`, `docs/FORMAL.md`, workflow `proverif.yml` (runs on PRs
   touching `formal/`). 8 scenarios, 32 queries, all as expected; no flaw found. Symbolic only. Prior art compared:
   PQXDH, iMessage PQ3, KEMTLS.
4. **#25 canary persistence (PR #63, owner chose single instance with an on-disk journal), issue closed.**
   `canary-serve --state-dir`, checksummed journal synced per record, compaction, lock file, `503` on a failed
   registration write, key rotation with `--previous-key-file`. 9 tests in `tests/canary_persistence.rs`.
5. **Long fuzzing (PRs #58, #65).** `fuzz.yml` takes up to 19,800 s per target and publishes `fuzz-<run>-<target>`
   branches. Run 47335213266: all five targets 5.5 h each, 4.1 million to 4.1 billion executions, no crashes, leaks,
   timeouts or OOMs (`assets/tests/fuzz-47335213266/`). Stage 1 is 7 of 7; the owner decides the label change.

**Next steps.**
1. Owner: decide the label change now that stage 1 is complete; consider closing #24 and #26, which the checkpoint lists
   as done but are still open.
2. Stage 2, in the checkpoint's order. Strategic questions for the owner before starting: wire-format freeze scope
   (what is frozen, how versions coexist) and key-management model (revocation and pin updates).
3. Optional: profile `receiver_handle` (205 exec/s, likely per-input key derivation) and reuse one identity across
   inputs so later fuzz runs reach more executions.

## Session 5 start-here (kept for the record)

**Repository.** `main` (at the merge of PR #56 or later) is the only long-lived branch; protected (PR, `ci-success`, up
to date). Result branches still on the remote, already archived and recorded in `assets/branch-archive.md` (safe to
delete): `wan-47313257032`, `wan-47318526389`, `wan-47318655055`, `wan-47324211903`. The claude.ai session could not
delete branches (HTTP 403); from Claude Code with the owner's own git credentials, deletion is expected to work (see
"Working agreement from session 6" below). #22 is closed (owner, 2026-12-04).

**Done in session 5: #22, real-network measurements** (PRs #50 to #53 code and harness, #55 archive).
1. `wan-measure.yml` + `testing/wan/` (`docs/WAN.md`): per round, receiver, canary service and sender on three runners,
   joined by free tunnels (Pinggy, host key pinned from ssh's own record; Cloudflare quick tunnel as fallback). Rounds are
   impairment profiles on the sender's egress (none, 1% loss, jitter, 2 Mbit/s plus a competing flow). Phase 1: honest and
   hostile-relay cells; tunnel restart with a re-published address (route change); phase 2: honest, snooping and canary
   cells. Rendezvous through artifacts of the run. Every result labelled "via relay".
2. New test tools: `pathguard relay --mode snoop-bait[:MS]`; `pathguard send --canary ADDR --canary-key FILE
   [--bait-base URL] [--late-poll-secs S]`; `RESULT` gains `canary=`, `canary_hits=`, `canary_fail=`. 191 tests.
3. Results (`assets/tests/wan-README.md`, 4 runs, 7,443 sends): invariants pass; honest security alerts 0 of 3,420; attacks
   withheld 100%; tampered payloads never delivered; route changes no alerts; canary false alerts 0 of 165; late detection
   758 ms median. Run 1 partly void (Pinggy refused by a broken key check, Cloudflare 429), run 2 with a DNS outage; kept.
4. **Finding #54, owner decision 2026-12-04: option 2.** A canary alert withholds the attempt, but the automatic retry
   releases the payload (198 of 198). Fix: retries avoid every path that carried touched bait; the send completes over
   clean paths or is withheld when none remain. Not implemented yet: first task of session 6.

**Free tunnel facts learned:** Pinggy free: 60-minute tunnels, new address each start, unlimited data, 12 concurrent
tunnels from 12 runners worked; `ssh-keyscan` gets no answer on 443. Cloudflare quick tunnels: carry TCP via
`cloudflared access tcp`, HTTP 429 after about four at once, new hostnames take about a minute to resolve. The sandbox
cannot download workflow artifacts (blob storage blocked); read results from the `wan-<run>` branch or the job log.

**Next session (session 6, in Claude Code):**
1. **#54, option 2.** Design notes: today `CanaryIssuer` maps token to label (`probe`/`bait`) only, and every attempt issues
   fresh tokens; add the path id to each issued token (`Sender::probe_path` knows the path), keep a per-send set of
   "tainted" paths across attempts, exclude them from later attempts (handshake path, probing and release), and withhold
   with a clear finding when fewer verified clean paths remain than `min_verified_paths`. Also decide whether a late event
   (after release) taints the path for later sends of the same `Sender` (record it; owner call if unclear). Tests: extend
   `tests/snoop_relay.rs` (single path: withheld; two paths, one snooping: delivered via the clean path only, never via the
   tainted one; both snooping: withheld). Then re-run the snoop cells over the WAN (`wan-measure.yml`, or a local
   alternative, see below) and archive as a new run; expected: no snooped send delivered over a tainted path.
2. Then stage 1's remaining items: long fuzzing, formal model of the hybrid handshake (Tamarin or ProVerif), #25 canary
   persistence.

**Working agreement from session 6 (owner, 2026-12-04).** Work continues in Claude Code.
- Implementation details: decide yourself. Ask the owner only for strategic decisions.
- Every change: a short branch off freshly fetched `origin/main`, a PR opened as ready (not draft), CI must pass
  (`ci-success`). Before merging, post the details in the session: PR number, what changed, every check and its result,
  workflow runs and their status. Then merge (the owner reviews afterwards at their own pace and asks for changes if needed).
- Branch hygiene: after a merge, check every branch other than `main` (`git ls-remote --heads origin`); record each one
  that is not yet in `assets/branch-archive.md` (tip commit, where its contents went, blob-hash check for result
  branches), then delete it (`git push origin --delete <branch>`). Never delete a branch whose contents are not archived or
  merged. If deletion is refused, give the owner one `git push origin --delete ...` line instead.
- Test beds: GitHub Actions stays the default and fallback. You may also explore other free ways to run protocol tests,
  for example local VMs or containers on the machine Claude Code runs on (network namespaces with netem, two VMs with a
  real link between them), or any free option that needs no account or card. Ask before any signup. Label every result by
  what it is (namespace, local VM, via relay) and never claim a probe success proves a route is interception-free.
- Evidence: copy logs and results into `assets/` with a README, blob-hash checked, negative and void runs included. No
  novelty claims without a documented prior-art comparison; use Firecrawl alongside native search.
- Keep `docs/DEPLOYMENT_CHECKPOINT.md` (including the progress estimate), this file and `CHANGELOG.md` current as items
  finish. `CLAUDE.md` at the repository root repeats these rules for Claude Code.

## Session 4 start-here (kept for the record)

**Repository.** `main` (at the merge of PR #48 or later) is the only branch; the owner deleted every other branch on
2026-12-04 after each was recorded in `assets/branch-archive.md`. `main` is protected (PR required, `ci-success`, branch
up to date). The session's GitHub access cannot delete branches, push tags, change settings or take PRs out of draft
(HTTP 403): open PRs as ready, record branches, give the owner one `git push origin --delete ...` line. GitHub deletes PR
branches automatically on merge. The session can merge a PR when the owner says "merge PR N" (REST `PUT .../pulls/N/merge`).

**Done in session 4** (PRs #41 to #47, all merged):
1. **#24 post-quantum, complete apart from the formal model.** Protocol version 2 is the only version: hybrid key
   agreement X25519 + ML-KEM-768 (`libcrux-ml-kem =0.0.12`) and hybrid identities Ed25519 + ML-DSA-65 (RustCrypto
   `ml-dsa =0.1.2`), both signatures required. Pins and allow-lists hold a 32-byte identity id (SHA-256 of both public
   keys). Identity files are 128 hex characters (old 64-character files are refused). Signed `version`/`max_version`,
   `VersionReject`, downgrade check. Hello 6632 bytes, ack 6495 bytes. NIST ACVP vectors (ML-KEM-768, ML-DSA-65) and all
   210 Wycheproof ML-DSA-65 cases pass (`tests/vectors/`). MSRV raised to 1.97 (owner). Crate choice and sources:
   `docs/PQ_PLAN.md`.
2. **#26 DoS, no engineering item left** (closing is the owner's call). Authorization by identity id before any
   signature work; budgets per (identity, source group) with IPv4 address or IPv6 /56 groups; known-good pairs skip the
   per-pair and global budgets; global cap 2048 per 10 s, sized from measured cost (run 47277848506). Stateless cookies
   dropped: TCP already proves the source address (owner). Canary service: 5 s request deadline (fixed a slow-drip bug),
   8 connections per source group, 8 stored events per token. Distributed-flood bench (`dflood.yml`, 200 addresses):
   returning senders 180/180 delivered; residual numbers in `docs/THREAT_MODEL.md` and `assets/tests/dflood-README.md`.
   The first bench run found a regression from #45 (per-pair cap throttled known-good senders), fixed in #47.
3. New tools: `examples/handshake_cost.rs` + `handshake-cost.yml`; `pathguard flood --sources --claim-identity
   --stop-file`; `pathguard send --bind`; `transport::connect_from` (`socket2`).

**Tests:** 187 pass (`cargo test --release --locked`), clippy clean, fuzz targets build, CI green on `main`.

**Owner decisions in session 4:** crates `libcrux-ml-kem` (KEM) and RustCrypto `ml-dsa` (signatures); MSRV to the
latest toolchain the session can test (1.97); #26 fixed by authorization-first budgets and known-good pairs, not by
cookies; only `main` is kept as a branch.

**Next session: #22, real-network measurements** (the owner starts it as a new session).
1. Read issue #22 (acceptance: scenarios and parameters documented, benign loss, jitter, congestion, route changes and
   legitimate relays, probe tampering, replay, interception, canary access and payload tampering, confidence intervals,
   no claim that probe success proves a route is interception-free).
2. Path: two GitHub-hosted runners on different machines, joined by Pinggy's free TCP tunnel (feasibility run
   47148112256 in `wan-probe.yml`, median echo RTT 70 ms). Direct inbound is blocked. The tunnel terminates TCP, so every
   result is labelled **"via relay"**, and TransportSplit notes there are expected, not false positives. Check Pinggy's
   free-tier session limit before designing long runs.
3. Things that changed since the WAN probe and matter for #22: hellos are 6.6 KB (about five segments); `pathguard recv`
   needs `--allow-sender <id>` or `--allow-any`; identity files are the new format; `pathguard relay` (hostile modes)
   and the bench's `send_one.sh` CSV format can be reused on the sender side; the per-IP limit (64 per 10 s) applies
   to all traffic arriving through the tunnel from one address, so either pace sends or raise `--per-ip-hellos`.
4. Evidence goes to `assets/tests/` with a README, blob-hash checked, including negative and void runs.

**Later (stage 1):** formal model of the hybrid handshake (Tamarin or ProVerif), long fuzzing, #25 canary persistence,
#23 padding. Research track: proofs for S1, S3b, S6; paper sections 1 to 3; Exp. 1 re-run (RTT probes are now
multi-segment, so new timing runs are not comparable with earlier ones). NLnet NGI Zero proposal deadline 3 January 2027.

**Working agreement.** The assistant handles implementation and asks only for strategic decisions. Copy logs and results into
`assets/` as public evidence, including negative and void runs. No novelty claims without a documented prior-art comparison.
Use Firecrawl alongside native search for papers and prior art. Commits end with the Co-Authored-By and session lines.

## Session 3 start-here, with session 4 progress notes (kept for the record)

**Repository.** `main` is protected (PR required, `ci-success`, up to date, admins included, no force push or deletion).
Session 3's work was merged in **PR #37** (TransportSplit fix, two endpoint timing bugs, bench changes, test-5 evidence,
C1 comparison table) and **PR #38** (main-only branch model). All old result branches were deleted by the owner. Since 2026-12-04 `main` is the only long-lived branch: `dev` and `operational-prototype` were fully contained in `main` and retired at the owner's request, and every workflow is started by hand on a branch off `main`.

**What this session cannot do** (HTTP 403 from the session's GitHub proxy): delete branches, push or create tags, change
settings, take a PR out of draft (GraphQL is blocked; open PRs as ready, not draft). Do not work around this. Branch
deletion: the agent checks each branch (result branch: every file blob-identical to `assets/`; other branch: tip in `main`'s
history), records it in `assets/branch-archive.md`, and the owner runs one `git push origin --delete ...`. On 2026-12-04 all
69 remaining branches were checked, recorded and deleted; only `main` exists.

**Owner decisions** (unchanged from session 2): two tracks, research first; zero cost, GitHub Actions only, owner on a
phone; post-quantum hybrid before the wire freeze (`docs/PQ_PLAN.md`); TransportSplit is a diagnostic, never an alert;
loss and delay never alert; TransportSplit off by default, on in `paranoid` (session 3, latency cost); NLnet NGI Zero proposal to draft (deadline 3 January 2027); label stays "research prototype";
WAN tests via Pinggy, labelled "via relay"; keep `docs/DEPLOYMENT_CHECKPOINT.md` current.

**Session 3 results.**
1. TransportSplit: threshold `max(cross_layer_gap_ms, cross_layer_z * 1.2533 * spread / sqrt(n))`, spread = 1.4826 MAD,
   at least `cross_layer_min_probes` samples (defaults 5 ms, z 4, 10). Timing probes top up samples, look like ordinary
   probes, do not count toward verification. Function `sender::transport_split_test`.
2. Bug: receiver and relay polled `accept` every 2 ms (up to 2 ms added per request). Now `transport::accept_until`.
3. Bug: `write_frame` sent length and body as two TCP segments; on jittered links each exchange waited for the later of
   two packets per direction (+3.5 ms median gap on a direct wan link, run 47183850741). Now one write. Wire bytes unchanged.
4. Bench run 47186394300 (three jobs per profile) and split-stage run 47186479291 archived as `assets/tests/test-5/`;
   superseded runs 47180138931 (old framing, partial) and 47183850741 (shows the framing bias) kept under `superseded/`.
5. Exp. 3 replicate 47180144274 (`assets/research-runs/`): conclusions hold; dated notes in `03`, `07`, `08` record what
   the two bugs did to earlier absolute numbers.
6. C1 outline section 6 (comparison table) filled from `01-prior-art.md`.

**Session 4 (2026-12-04), in progress.** #24 step 1 done on branch `feat/pq-version-negotiation`: hello carries signed
`version` and `max_version`, ack carries signed `version`, `VersionReject` (tag 9) lists accepted versions, `Downgrade`
reject code (8), sender retries once, `min_version` on both sides (`src/version.rs`, `tests/version.rs`, `docs/PROTOCOL.md` 3.1).
152 tests; PR #41 merged 2026-12-04 (merge `5ec545c`), branch deleted automatically on merge. Crate re-check recorded in `docs/PQ_PLAN.md` (versions, advisories, sources; libcrux-ml-dsa had
two verification bypasses in 2026; libcrux MSRV 1.95 per its README). Owner decided 2026-12-04: `libcrux-ml-kem` (KEM) +
RustCrypto `ml-dsa` (signatures), MSRV raised to 1.97.
#24 step 2 done, PR #42 merged 2026-12-04 (`c7de408`): protocol version 2 (X25519 + ML-KEM-768, default and minimum on both
sides), all 70 NIST ACVP ML-KEM-768 vectors pass, MSRV 1.97, 166 tests. Hello 1371 bytes, ack 1234 bytes: re-check the
DoS budgets (#26) against these sizes. Note for research runs: `pathguard rtt` hellos are now 1371 bytes (were 187),
still one TCP segment, so RTT numbers from before and after this change are not strictly comparable.
#24 step 3 done, PR #43 merged 2026-12-04 (`f1c9f9f`): hybrid identities Ed25519 + ML-DSA-65,
pin and allow-list = 32-byte identity id (SHA-256 of both public keys), identity files 128 hex characters (old ones refused),
version 1 retired, all ACVP and 210 Wycheproof ML-DSA-65 vectors pass, 172 tests, CLI send over TCP checked by hand.
Hello now 6632 bytes, ack 6495 bytes (five TCP segments each): `pathguard rtt` probes are now multi-segment, so timing
experiments after this change are not comparable with earlier runs. Indicative sandbox costs (shared CPU, not archived):
accepted hello about 1.2 ms (ML-DSA sign about 1 ms), unauthenticated hello about 60 us.

**Next, in order.**
1. Done: PRs #41, #42, #43 merged (#24 complete apart from the formal model and the freeze). #26 budget re-check done on
   branch `chore/dos-budget-26` (run 47277848506 archived in `assets/tests/handshake-cost-47277848506/`; no default changed).
2. #26 fairness fix on branch `fix/handshake-fairness-26` (PR #45; #44 merged 2026-12-04 as `c2e0c34`): authorization before signature work,
   budgets per (identity, source group), IPv6 /56 grouping, known-good pairs. Owner chose this over cookies, which add
   nothing over TCP. PR #45 merged (`b3b16d3`).
3. #26 canary load and distributed-flood bench: PR #46 merged (`3d14044`). Four `dflood.yml` runs on branch
   `chore/dflood-run-26` (PR #47): the first found a regression (per-pair cap throttled known-good senders; fixed), two had a
   bench flaw (honest classes on one address; fixed with `send --bind`), the fourth (47290039294) is valid. All archived with
   a README (`assets/tests/dflood-README.md`). 187 tests. #26 has no open engineering item; closing it is the owner's call. Earlier note, kept: start `handshake-cost.yml` on a branch off `main` (it can only be dispatched once it is on `main`), archive the output in `assets/`, re-check the per-IP and
   global hello budgets and the frame limit against 6.6 KB hellos and about 1 ms of receiver signing per accepted hello.
2. #26 DoS, #22 real-WAN runs over Pinggy, #25 canary persistence, #23 padding. #21 stays open until an audit.
3. Research: proofs for S1, S3b, S6; draft paper sections 1 to 3; manual proceedings search before any novelty claim.
   Exp. 1 could be re-run with single-segment frames for clean absolute numbers (not needed for its conclusions).

**Working agreement.** The assistant handles implementation and asks only for strategic decisions. Copy logs and results into
`assets/` as public evidence, including negative and void runs. No novelty claims without a documented prior-art comparison.
Use Firecrawl alongside native search for papers and prior art. Commits end with the Co-Authored-By and session lines.

## Session 2 start-here (kept for the record)


**Repository.** Everything is on `main` (PRs #30, #31, #32). `main` is protected: pull request required, `ci-success`
must pass, branch up to date, rules apply to admins, no force push or deletion. So every change goes through a branch
and a PR; direct pushes to `main` are refused. Working branch: `dev` (3 commits behind `main` at handoff; bring it up to
date first, `git merge origin/main` into `dev`, once no bench is running on it). Evidence lives in `assets/`
(see `assets/README.md`); every old branch is recorded in `assets/branch-archive.md`.

**What this session cannot do** (refused by the session's GitHub proxy, HTTP 403): delete branches, push or create tags,
change repository settings. Do not work around this (no workflows or browsers acting for the owner, no pasted tokens).
The owner deletes branches himself. No personal access token is needed for anything else: the session's own access
pushes, opens and merges PRs (use `gh api` REST routes; GraphQL and `gh pr` are blocked), and comments on issues.
Merging a PR may be stopped by the session's safety check unless the owner names the PR explicitly ("merge PR 31").

**Owner decisions so far.**
- Two tracks: research (higher priority, C1 characterisation) and operational (make PathGuard deployable).
- Zero cost, no cards anywhere; GitHub Actions is the test bed. The owner is travelling with only an Android phone.
- Post-quantum hybrid (X25519 + ML-KEM-768, Ed25519 + ML-DSA-65) **before** the wire format is frozen (`docs/PQ_PLAN.md`).
- TransportSplit cross-layer check ships as a diagnostic, never an alert.
- Loss and delay must never raise alerts (alert-fatigue attack surface): done in #31.
- Free audit route: draft an NLnet NGI Zero proposal (deadline shown on their site: 3 January 2027) for the owner to submit.
- Keep the "research prototype" label until the evidence supports more; the owner decides label changes.
- Oracle Cloud free VMs declined (signup needs a card); WAN tests use the Pinggy tunnel and are labelled "via relay".
- Keep `docs/DEPLOYMENT_CHECKPOINT.md` current: tick items as their PRs merge and update the "Where we are" table.

**In flight at handoff (check first).**
1. Bench run 47131782284: **done**, archived as `assets/tests/test-3/` (flood stage: per-IP limit gives 100% honest
   delivery under a single-source flood; V3 failures traced to the shared-log harness bug). Replicates
   `crosslayer-47136952637` and `rtt-study-47136952797` archived under `assets/research-runs/`.
2. Bench run 47136952750: **done**, archived as `assets/tests/test-4/`. All invariants pass. Honest false alerts 0% in wan and
   lossy for every policy (were up to 49.5%); attacks still withheld. TransportSplit false notes on the direct link: 7.5 to 35%
   (wan), 20 to 60% (lossy); missed on clean because the relay adds only about 2 ms.
3. **New finding to act on: TransportSplit false positives on jittery paths.** On the flood stage's direct link (no relay),
   the diagnostic fired on 7.5% (flood-nolimit) and 35% (flood-perip) of wan sends, 0% on clean. Causes: a fixed 5 ms threshold
   is below the gap noise of a path with 5 ms jitter per direction (connect and request/reply each cross two jittered queues),
   and a receiver busy with a flood answers more slowly. It is a note, not an alert, but it should not be noisy. Fix idea:
   threshold relative to the observed connect-time spread (for example max(5 ms, 3 times the median absolute deviation of the
   connect times)), more probes before noting, or both; then re-run the bench. Do this before or with #24.
4. Also expected and by design: `drop-probes` no longer raises alerts (dropping looks exactly like loss); it still prevents
   release when most probes fail.
5. Result branches still on GitHub after archiving: `bench-results-47131782284-*`, `crosslayer-47136952637-*`,
   `rtt-study-47136952797-*` and `bench-results-47136952750-*`: all archived, can be deleted. The owner was given one list
   (session 2 end). "Automatically delete head branches" is on since 2026-12-03, so merged PR branches go by themselves.

**Open issues and order of work** (status comment on each):
1. #24 post-quantum: version field and negotiation first, then hybrid KEM, then hybrid signatures; check crate status
   (`docs/PQ_PLAN.md`: RustCrypto `ml-kem`/`ml-dsa` are unaudited; libcrux ML-KEM is formally verified).
2. #26 DoS: distributed floods (4 or more sources can exhaust the global budget), IPv6 prefix grouping, stateless cookies,
   load tests; re-check budgets after PQ makes the hello larger.
3. #22 detection accuracy: real-WAN runs. Free path found: GitHub runners land in different clouds and regions; direct inbound
   is blocked; **Pinggy's free TCP tunnel works** (`.github/workflows/wan-probe.yml`, run 47148112256, median echo RTT 70 ms).
   The tunnel terminates TCP, so label WAN results "via relay". Check Pinggy's free-tier time limit.
4. #25 canary service persistence. 5. #23 traffic-analysis padding. #21 (external review) stays open until an audit happens.

**Research track next steps.** Proofs for S1, S3b, S6; fill the comparison table in `07-c1-outline.md`; draft paper
sections 1 to 3; a manual proceedings search (ACM DL, IEEE Xplore, USENIX, NDSS) before any novelty claim. Experiment 3
can be repeated over the Pinggy WAN path, where the tunnel itself is a real TCP-terminating relay.

**Working agreement.** The assistant handles implementation and asks only for strategic decisions. Copy logs and results into
`assets/` as public evidence, including negative and void runs. No novelty claims without a documented prior-art comparison.
Use Firecrawl alongside native search for papers and prior art. Commits end with the Co-Authored-By and session lines.

## History (session 1 and session 2 detail)


## Owner and working agreement

- Owner: Amal Nair (GitHub `amalrn98`). Repository: https://github.com/amalrn98/PathGuard (public, open source).
- Split of work: the assistant handles implementation details on its own and asks the owner only for strategic decisions
  (maturity label, merge to main, release, paid or external infrastructure, research direction).
- Never modify `main` without the owner's explicit sign-off after he has seen results (consolidation of 2026-12-03 was signed off). Goal for the operational track:
  one `main` branch with code usable by anyone, labelled only as mature as the evidence supports.
- Zero cost: no cards are attached to any service. Hugging Face sandboxes returned 402. GitHub Actions is the test bed.
- Copy logs and results into the repo as public evidence. Record negative findings too.
- Do not claim novelty without a documented prior-art comparison. Do not confuse passing tests with security guarantees.

## Two tracks

1. **Operational track**: make the current design a solid, honestly documented tool.
2. **Research track (higher priority)**: the owner's question is whether endpoints can get meaningful, defensible evidence
   about a communication path before releasing sensitive data. The architecture may be replaced entirely.

## Branch map (after consolidation, 2026-12-03 session 2)

| Branch | Role |
|---|---|
| `main` | Everything: code, docs, research write-ups, and all evidence under `assets/` |
| `dev` | Working branch. Bench and research workflows run on pushes to it (path-filtered) or by hand. Merged into `main` after the owner has seen results |
| `bench-results-*`, `rtt-study-*`, `independence-*`, `crosslayer-*` | Temporary result branches written by CI; copy into `assets/`, verify, delete |

Every branch that existed before consolidation is listed in `assets/branch-archive.md` with its tip commit.
The owner approved this consolidation on 2026-12-03 (after seeing the session 2 report). The rule still holds for new
work: changes reach `main` only after the owner has seen the results.

## Operational track: status

Bench run **47103485067** (commit 7f16148, N=40 per cell, three netem profiles; receiver handshake limit raised so it is not what is measured):

| Profile | Status | Safety invariants V1 to V5 | Honest false alerts (balanced) |
|---|---|---|---|
| clean | done | all PASS, 3480 sends | 0% (Wilson upper bound 2.0%) |
| wan (20 ms +/- 5 ms, 0.5% loss) | done | all PASS | 1.1 to 3.7%; paranoid multi-path 14.7% |
| lossy (20 ms +/- 8 ms, 5% loss) | still running at 19:30 IST, timeout 340 min | unknown | unknown |

Findings from the bench:
- No relay-altered payload reached the application; no plaintext marker in packet captures (positive control works).
- Under `baseline` policy (no probes) every attack except payload tampering is delivered undetected. Detection of tamper, replay,
  forged and duplicated replies comes only from the probe layer (`balanced`, `paranoid`).
- `paranoid` cannot succeed on a single path or on paths that share declared hops: unsatisfiable by design.
- Multi-path "diversity" is computed from hops the user declares, so it measures nothing.
- **Real vulnerability found**: the receiver's global handshake limit (256 hellos per 10 s) is counted before authentication, so an
  unauthenticated flood locks out honest senders. Fixed on the pending branch with a per-IP hello limit (default 64 per 10 s); trade-offs
  (NAT, distributed attackers) still to be written into `docs/THREAT_MODEL.md`.
- A first clean run (47100584069) was polluted by that rate limit; keep it as evidence of the finding, labelled as polluted (results were in /tmp of session 1 and are lost; the branch `bench-results-47100584069-clean` may still exist).

Remaining operational tasks:
1. When 47103485067 finishes: fetch `bench-results-47103485067-{clean,wan,lossy}`, copy into `assets/tests/test-2/` with a README, update
   `assets/tests/README.md`, `docs/EVALUATION.md`, `docs/THREAT_MODEL.md` (flood finding, per-IP limit trade-offs), `docs/ROADMAP.md`, `CHANGELOG.md`.
2. Fast-forward `operational-prototype` to `operational-prototype-pending` and push. This starts a new bench run that includes the flood stage
   (`flood-nolimit` vs `flood-perip`) and the Busy change. Review it.
3. Keep the "research prototype" label until the owner decides otherwise. Ask him before merging PR #29.

## Research track: findings so far

Docs on `research/endpoint-path-evidence` under `docs/research/`:

| File | Content |
|---|---|
| 01-prior-art.md | Prior-art table. VERIFIED rows: ICRP (full text), Alibi Routing, Symphony (excerpt), path validation survey (abstract), shared-bottleneck detection, Bowen 2010, honeywords, Tripwire. Still LISTED only: ICING, QUIC, PrivNPV, EPIC. VALNET not located (ask owner for a link) |
| 02-assumption-map.md | Adversary classes A0 to A3, statements S1 to S5, assumption-to-property map, hypotheses H1 to H3 with status |
| 03-rtt-study.md | Experiment 1 |
| 04-independence-study.md | Experiment 2 |
| 05-gap-analysis.md | Evidence summary and candidate directions C1 to C4 |
| 06-c2-decoy-release.md | C2 prior art, exposure model, simulation |

Key results:
- **S1**: a relay that forwards without delay leaves both endpoints' views identical, so no endpoint-only protocol can detect it.
- **Experiment 1** (run 47110662166): with a kernel IP forwarder, 90% detection at about 1% false positives needs an added RTT of about
  0.5 ms at 0.5 ms RTT jitter, about 1 ms at 1.6 ms jitter, about 2 ms at 4.8 ms jitter, with 100 probes. 50 to 100 microseconds is undetectable.
  Required probes scale as ((z_a + z_b) sigma / d)^2.
- **ICRP** (Arfaoui et al. 2022) already does timing-based relay detection with a trusted reference RTT sample and a percentile-count
  decision rule; it works for large detours. Our result covers the small-delay region it does not.
- **Experiment 2** (run 47116806993): delay correlation between two paths detects a shared queue (Pearson about 0.99, AUC 1.0) but a shared
  node with separate queues looks like disjoint paths (AUC 0.58). So measured independence cannot show that no single party sees both paths.
  Hypothesis H1 is refuted for security use.
- **C2** (decoy units interleaved in the payload with staged release): core idea is prior art (Bowen et al. WiSec 2010; honeywords).
  Exposure bound about (1-q)/q + r*L*(1-q) real units for a prompt adversary; defeated by patient or purely passive readers; depends on
  decoys being indistinguishable. Folded into C1 as the A3 entry, not a standalone contribution.
- The user-space test relay adds about 2 ms by itself, so it is not a model of a strong transparent relay for timing questions.

Owner's decision (2026-12-03): **C1 + C2**. In practice, C1 (characterisation of what endpoints can and cannot establish, with measurements)
is the main deliverable and C2 is one bounded entry inside it.

Next research steps:
1. Read in full: ICING, EPIC, PrivNPV, Symphony, the path validation survey (arXiv 1804.03385), Alibi Routing; mark rows VERIFIED.
2. Search for prior systematisation papers on endpoint-only path verification limits, to check C1's novelty before drafting.
3. Draft the C1 paper outline (`docs/research/07-c1-outline.md`): problem, model, S1 to S5 with tightened proofs, the three measurements, assumption map, comparison table against ICING, QUIC, PrivNPV, EPIC, Symphony, ICRP, Alibi Routing.
4. Strengthen the experiments: heavy-tailed cross traffic for Experiment 1; a shared single link (not whole path) for Experiment 2 case B;
   an adaptive adversary. Later, real separate hosts: needs a decision from the owner (free cloud VMs or his own machines).

## Session 2, part 3 (2026-12-03, about 22:00 IST)

- Owner decisions: post-quantum hybrid before the wire-format freeze (plan in `docs/PQ_PLAN.md`); look into NLnet NGI Zero
  (next deadline shown as 3 January 2027) for a free audit route; WAN testing must be zero cost and run without the owner's computer.
- Issues: #18 and #27 fixed on `main` (#32); #20 closed as done; status comments on #19, #21 to #26.
- PR #31 merge was blocked twice by the session's safety check; the owner merges it himself or says "merge PR 31".
- WAN probe (`.github/workflows/wan-probe.yml`): GitHub-hosted runners can land in different clouds and regions (Azure Texas and
  AWS Oregon in run 47146636459; Azure in run 47148112256). Direct inbound connections time out. bore.pub was unreachable and
  Serveo printed no address. **Pinggy's free TCP tunnel worked**: median echo RTT 70 ms over 60 samples (run 47148112256). The
  tunnel server terminates TCP, so every WAN test through it has a relay in the path; label results accordingly. Next: run the
  bench's honest and attack cells over Pinggy, and check its free-tier time limit.

## Session 2, part 2 (2026-12-03 evening): consolidation and dev work

- Owner decisions: consolidate onto `main` (done, PR #30; PR #29 closed as superseded); ship the cross-layer check as a
  diagnostic; fix false alerts on lossy links (treated as an alert-fatigue attack surface); no PAT needed.
- Branch and tag deletion and tag pushes are refused for this session (HTTP 403 from the proxy). The owner deletes old
  branches; the list is in `assets/branch-archive.md`.
- `dev` (PR #31, draft): alert classes (security vs path quality), TransportSplit diagnostic, bench log fix, per-send
  alert/quality/split columns. Bench run 47136952750 on `dev` measures it.
- Bench run 47131782284 (operational-prototype, before the fix): flood stage works (honest sends reaching the receiver:
  5% without the per-IP limit, 100% with it). Its V3 failure is a harness artefact: two receivers shared one log and a
  `delivered` line was overwritten (the receiver's own counter shows n=2 and n=3 after it). Archive it as test-3 with that note.
- Next: archive 47131782284 as test-3 and 47136952750 as test-4, compare false-alert rates at 5% loss, report to the owner,
  and merge PR #31 only after he has seen them.

## Session 2 (2026-12-03) results, operational track

- Bench run 47103485067 finished (lossy at 14:47 UTC). Archived with the polluted run 47100584069 as `assets/tests/test-2/` on
  `operational-prototype` (commit 7f3e2d4), with README. All safety invariants pass in all profiles. New finding: at 5% loss the
  probe layer gives 12 to 25% honest false alerts (balanced) and about 50% (paranoid multi-path); duplicate-reply detection on a
  single path weakens (2 of 40 delivered with alerts).
- THREAT_MODEL (flood finding, per-IP trade-offs), EVALUATION, ROADMAP, CHANGELOG, testing/README updated.
- `operational-prototype` fast-forwarded to `operational-prototype-pending` (7f3e2d4). New bench run **47131782284** started
  15:05 UTC (includes the flood stage). Review it, archive as `testing/test-3/`, then report to the owner. PR #29 not merged.

## Session 2 (2026-12-03) results, research track

- Prior art read in full or by named sections and marked VERIFIED: ICING, EPIC, PrivNPV, Symphony, Alibi Routing, QUIC section 8.2,
  Bu et al. 2018 survey, Chagnon et al. 2025 survey, Rai and Modiano 2019, Xue et al. NDSS 2025, Benton and Bross 2013. VALNET still
  not located. All path-validation systems need router participation and put copying out of scope; no survey treats endpoint-only
  evidence as a category. No systematisation of C1's question found (searches listed in `07-c1-outline.md` section 9).
- `07-c1-outline.md`: the C1 outline (statements S1 to S7, measurements, assumption map, comparison plan, novelty position).
- **Experiment 3** (`08-cross-layer-study.md`, run 47125694776; first run 47124448792 kept, its adaptive case void): a TCP-terminating
  relay shows up as a gap between connect time and application RTT with no stored baseline (detected with 5 probes in 5 of 6
  conditions); a relay that delays its own SYN-ACKs removes it completely (0 of 6). S3 is now S3a and S3b in `02-assumption-map.md`.
- **Experiment 2 extension** (run 47124448494): a shared last link is detected (AUC 1.00); the shared-node blind spot replicated twice
  more (0.53, 0.53); an adversary on two disjoint paths can fake dependence (Spearman AUC 1.00 against disjoint). Measured independence
  is adversary-controllable in both directions.
- **Experiment 1 extension** (run 47124448465): Pareto jitter and a replicate. Order of magnitude unchanged; the min statistic becomes
  competitive under heavy tails. Calibration drift (held-out false positive rate up to 4 to 7% in some cells) is documented.
- Candidate operational follow-up from Experiment 3 (not done, needs the owner's agreement because it touches the shipped tool): a free
  cross-layer gap diagnostic in the sender, documented as a careless-relay diagnostic, not a security control.

Next research steps after session 2:
1. Turn S1, S3b and S6 into stated propositions with proofs (view-equivalence for S1; constructive evasion for S3b and S6).
2. Fill the comparison table (section 6 of the outline) and draft sections 1 to 3 of the paper.
3. Manual venue-proceedings search (ACM DL, IEEE Xplore, USENIX, NDSS) for an existing SoK before drafting the introduction.
4. Real-host replication still needs the owner's decision.

## Practical notes for the next session

- (Session 7) Golden vectors: `tests/vectors/wire_v2.txt` is frozen; never regenerate it for version 2. A version 3
  gets its own file (`PATHGUARD_WRITE_VECTORS=1` writes; see `tests/wire_vectors.rs`).
- (Session 7) `cargo run --release --example gen_fuzz_seeds` rewrites every seed; hello seeds carry hedged signatures,
  so restore unrelated corpus files with `git checkout` if only one target changed. `fuzz/Cargo.lock` must be updated
  (`cargo check --manifest-path fuzz/Cargo.toml`) whenever the main dependencies change; CI checks it with `--locked`.
- (Session 7) GitHub deletes merged PR branches itself, sometimes a few seconds after the merge; the session's own
  deletes are refused (403), so result branches (for example `traffic-shape-<run>`) need the owner's delete command.
- (Session 7) Tests: 252. The CLI tests in `tests/key_management.rs` run the real binary and send it SIGHUP with `kill`.
- (Session 6) The container cannot download workflow artifacts (blob storage blocked) or install ProVerif (opam and
  inria blocked); print results to the job log and read them with `gh api .../actions/jobs/<id>/logs`, or publish a
  result branch. Foreground `sleep` is blocked; wait with background until-loops.
- (Session 6) Merge with `gh api -X PUT repos/amalrn98/PathGuard/pulls/<n>/merge -f merge_method=merge`. Branch deletes
  by the session are refused (403); PR branches are deleted by GitHub on merge.
- (Session 6) Vercel Sandbox: team `team_VQ0YOfHQsnfktZq5dQNJrWEN`, project `prj_5gXo6mLLxFm9mVs2gq2t7VOcA8rD`;
  stop every sandbox after a run and log usage in `assets/vercel-usage.md`. Runbook in `docs/GEO.md`.
- Clone with push access through the session's repo tool (`add_repo` with push access), shallow clone, then fetch the branches you need.
- Build: `cargo build --release --locked`; tests: `cargo test --release --locked` (209 pass); lint: `cargo clippy --all-targets --locked -- -D warnings`;
  `bash scripts/check-pinned-actions.sh` must pass (all actions pinned to SHAs). MSRV 1.97 is tested in `ci.yml` (raised from 1.88 for libcrux, 2026-12-04); benches pin 1.97.0.
- The sandbox has no `ip`, `tc` or Docker: namespace experiments only run in GitHub Actions (`sudo` in the workflow).
- All bench and research workflows are `workflow_dispatch` only (PR #38): start them on the working branch with
  `gh api -X POST repos/amalrn98/pathguard/actions/workflows/<file>/dispatches -f ref=<branch>`; bench takes
  `-f 'inputs[only_split]=true'` for the TransportSplit stage alone. A second full bench run on the same branch cancels the first.
- The bench runs as 18 jobs (profile x topology x half); each publishes `bench-results-<run>-<profile>-<topology>-<half>`.
  Archive with a blob-hash check, then merge parts with `testing/bench/merge_parts.sh` and run `analyze.py` and
  `split_analysis.py` on the merged directory (see `assets/tests/test-5/` for the layout).
- Lossy profile is the slow one (5% loss stalls TCP: 1 s SYN retry, 200 ms data retransmit); expect about an hour.
- No PAT is needed: the session's own GitHub access has admin rights on the repo (REST API; GraphQL is blocked, so use `gh api` routes, not `gh pr`).
- Results reach the sandbox only through result branches; job logs through `gh api repos/amalrn98/pathguard/actions/jobs/<id>/logs` (may 404 while running).
- Bench scripts delete `receiver.key` on exit; check no key files are copied into the repo.
- A PAT was pasted in the first conversation and another in session 2; neither was used (the session's own GitHub access was). Both should be treated as exposed and revoked.
- `pathguard rtt --connect` prints the TCP connect time as an extra column (session 2).
- tc u32: use absolute offsets for TCP fields (flags at 33 for a 20-byte IP header); `nexthdr+N` silently resolves to N without a declared offset.
- (Session 4) GitHub dispatches a workflow only if its file is on `main`: a new workflow needs one merge before its first run.
- (Session 4) Workflows added: `handshake-cost.yml` (receiver cost per hello, publishes `handshake-cost-<run>`) and
  `dflood.yml` (200-source hello floods, publishes `dflood-<run>-<profile>`). Both archived runs have READMEs in `assets/tests/`.
- (Session 4) The sandbox cannot download other Rust toolchains (static.rust-lang.org is blocked); CI's `test (1.97)` job is
  the MSRV check. crates.io, GitHub raw files and RustSec/OSV pages are reachable (Firecrawl's crates-io provider gives exact
  versions).
- (Session 4) Loopback tests can act as many sources by binding 127.0.0.x (`transport::connect_from`); the bench adds
  addresses to a namespace (`dflood.sh`). Hybrid signing costs about 1 ms, so tests that need thousands of hellos build one
  and resend it (see `tests/fairness.rs`).
- (Session 5) `wan-measure.yml` takes input `profiles` (JSON list); about 50 minutes; publishes `wan-<run>`. Archive with
  `git archive FETCH_HEAD | tar -x` and compare `git ls-tree -r` hashes; `analyze_wan.py assets/tests OUT` pools every run.
  A dispatch on `main` cancels a running one on `main` (concurrency group per ref).
- (Session 4) Test vectors: `tests/vectors/mlkem768_acvp.txt` and `mldsa65.txt` record source commits and file hashes in
  their headers; regenerate from the same sources if a crate is upgraded.
