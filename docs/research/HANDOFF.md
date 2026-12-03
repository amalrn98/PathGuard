# PathGuard handoff (2026-12-03, end of session 1)

Written so a fresh session can continue without the earlier conversation. Read this first, then `05-gap-analysis.md`.

## Owner and working agreement

- Owner: Amal Nair (GitHub `amalrn98`). Repository: https://github.com/amalrn98/PathGuard (public, open source).
- Split of work: the assistant handles implementation details on its own and asks the owner only for strategic decisions
  (maturity label, merge to main, release, paid or external infrastructure, research direction).
- Never modify `main` without the owner's explicit sign-off after he has seen results. Goal for the operational track:
  one `main` branch with code usable by anyone, labelled only as mature as the evidence supports.
- Zero cost: no cards are attached to any service. Hugging Face sandboxes returned 402. GitHub Actions is the test bed.
- Copy logs and results into the repo as public evidence. Record negative findings too.
- Do not claim novelty without a documented prior-art comparison. Do not confuse passing tests with security guarantees.

## Two tracks

1. **Operational track**: make the current design a solid, honestly documented tool.
2. **Research track (higher priority)**: the owner's question is whether endpoints can get meaningful, defensible evidence
   about a communication path before releasing sensitive data. The architecture may be replaced entirely.

## Branch map

| Branch | Contents | State |
|---|---|---|
| `main` | Original research prototype | Untouched. Do not change without sign-off |
| `operational-prototype` | TCP transport, test relay, CLI `recv/send/relay/flood`, netns bench, CI workflow `bench.yml`. Pushed up to commit 7f16148 | Draft PR #29 open against main |
| `operational-prototype-pending` | `operational-prototype` plus 3 commits not yet on it: e799122 (per-IP hello limit in transport, flood tool), 1c08c41 (`SendError::Busy`, exit code 6), aa3a2ce (docs: mechanism A renamed "active-tampering detection", timing limit cited) | Held back only so a push would not cancel bench run 47103485067. Fast-forward `operational-prototype` to it once that run ends |
| `research/endpoint-path-evidence` | Branched from 1c08c41. Research docs `docs/research/01..06`, scripts `testing/research/`, archived results `testing/research/results/`, workflows `rtt-study.yml` and `independence-study.yml`, `pathguard rtt` tool, relay mode `delay-us:N` | Pushed, current |
| `bench-results-<run>-<profile>`, `rtt-study-<run>-j<jitter>`, `independence-<run>` | Raw results published by CI (artifact downloads are blocked from the sandbox, so workflows push results to branches) | Fetch with `git fetch --depth=1 origin <branch>` |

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
1. When 47103485067 finishes: fetch `bench-results-47103485067-{clean,wan,lossy}`, copy into `testing/test-2/` with a README, update
   `testing/README.md`, `docs/EVALUATION.md`, `docs/THREAT_MODEL.md` (flood finding, per-IP limit trade-offs), `docs/ROADMAP.md`, `CHANGELOG.md`.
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

## Practical notes for the next session

- Clone with push access through the session's repo tool, then `git fetch origin` all branches above.
- Build: `cargo build --release --locked`; tests: `cargo test --release --locked` (122 pass); lint: `cargo clippy --all-targets --locked -- -D warnings`;
  `bash scripts/check-pinned-actions.sh` must pass (all actions pinned to SHAs). MSRV 1.88 is tested in `ci.yml`; benches pin 1.97.0.
- The sandbox has no `ip`, `tc` or Docker: namespace experiments only run in GitHub Actions (`sudo` in the workflow).
- Pushing to `operational-prototype` cancels a running bench (concurrency group). Research workflows trigger on pushes to the research branch for their own paths only.
- Results reach the sandbox only through result branches; job logs through `gh api repos/amalrn98/pathguard/actions/jobs/<id>/logs` (may 404 while running).
- Bench scripts delete `receiver.key` on exit; check no key files are copied into the repo.
- A PAT was pasted in the first conversation; it was never used and should be treated as exposed. Suggest the owner revoke it if not already done.
