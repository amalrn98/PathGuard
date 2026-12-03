# PathGuard handoff (2026-12-03, updated during session 2)

Written so a fresh session can continue without the earlier conversation. Read this first, then `05-gap-analysis.md`.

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

- Clone with push access through the session's repo tool, then `git fetch origin` all branches above.
- Build: `cargo build --release --locked`; tests: `cargo test --release --locked` (122 pass); lint: `cargo clippy --all-targets --locked -- -D warnings`;
  `bash scripts/check-pinned-actions.sh` must pass (all actions pinned to SHAs). MSRV 1.88 is tested in `ci.yml`; benches pin 1.97.0.
- The sandbox has no `ip`, `tc` or Docker: namespace experiments only run in GitHub Actions (`sudo` in the workflow).
- Pushing to `operational-prototype` cancels a running bench (concurrency group). Research workflows trigger on pushes to the research branch for their own paths only.
- No PAT is needed: the session's own GitHub access has admin rights on the repo (REST API; GraphQL is blocked, so use `gh api` routes, not `gh pr`).
- Results reach the sandbox only through result branches; job logs through `gh api repos/amalrn98/pathguard/actions/jobs/<id>/logs` (may 404 while running).
- Bench scripts delete `receiver.key` on exit; check no key files are copied into the repo.
- A PAT was pasted in the first conversation and another in session 2; neither was used (the session's own GitHub access was). Both should be treated as exposed and revoked.
- `pathguard rtt --connect` prints the TCP connect time as an extra column (session 2).
- tc u32: use absolute offsets for TCP fields (flags at 33 for a 20-byte IP header); `nexthdr+N` silently resolves to N without a declared offset.
