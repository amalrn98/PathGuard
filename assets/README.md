# Assets: evidence archive

Everything PathGuard's claims rest on, kept in the repository so it can be checked later: raw measurements, logs
and reports. Code that produced the data lives in `testing/` (harness scripts) and
`.github/workflows/`; the write-ups live in `docs/`.

| Folder | What it holds | Write-up |
|---|---|---|
| [`tests/`](tests/README.md) | Validation runs of the implementation: test-1 (simulator plus live TCP, 2026-12-02), test-2 to test-5 (network bench runs; test-5 is the TransportSplit fix) | Each test's README; `docs/EVALUATION.md`, `docs/NETWORK_BENCH.md` |
| [`research-runs/`](research-runs/) | Raw samples, reports and console logs of every research experiment run, one folder per GitHub Actions run id | `docs/research/03` (RTT), `04` (independence), `08` (cross-layer) |
| [`tests/handshake-cost-47277848506/`](tests/handshake-cost-47277848506/README.md) | Receiver cost per hello after the post-quantum handshake (#24), with the #26 budget check | Its README; `docs/THREAT_MODEL.md` |
| [`tests/dflood-README.md`](tests/dflood-README.md) | Distributed hello floods from 200 addresses (#26): four runs, one negative (found a regression), two void for one measure (bench flaw), one valid | Its README; `docs/THREAT_MODEL.md` |
| [`tests/proverif-47342646320/`](tests/proverif-47342646320/) | ProVerif run of the handshake model: all 32 query results as expected | `docs/FORMAL.md` |
| [`tests/fuzz-47418488315/`](tests/fuzz-47418488315/README.md) | Long fuzzing: 6 targets including `key_files`, 5.5 h each on GitHub-hosted runners, after the wire-format freeze; no crashes, leaks, timeouts or OOMs | `fuzz/`, `.github/workflows/fuzz.yml` |
| [`tests/fuzz-47335213266/`](tests/fuzz-47335213266/) | Long fuzzing: 5 targets, 5.5 h each on GitHub-hosted runners; no crashes, leaks, timeouts or OOMs | `fuzz/`, `.github/workflows/fuzz.yml` |
| [`tests/geo-README.md`](tests/geo-README.md) | Geographic run 1 on Vercel Sandbox (via relay): receiver and canary in iad1, senders in fra1, sin1, gru1, syd1; 312 sends, invariants pass, #54 fix holds | Its README; `docs/GEO.md` |
| [`tests/wan-README.md`](tests/wan-README.md) | WAN measurements (#22): four runs between GitHub runners over free tunnels (via relay), one partly void, with combined report in `tests/wan-combined/` | Its README; `docs/WAN.md` |
| [`tests/traffic-shape-47406656326/`](tests/traffic-shape-47406656326/README.md) | Traffic shape (#23) on a GitHub-hosted runner, loopback: frame sizes per message, payload padding off and on, bandwidth and latency; 1,800 sends | Its README; `docs/TRAFFIC_ANALYSIS.md` |
| [`tests/traffic-shape-container-1/`](tests/traffic-shape-container-1/README.md) | Traffic shape (#23): what a passive observer sees per message, payload padding off and on, 1,800 sends on loopback in a Linux development container | Its README; `docs/TRAFFIC_ANALYSIS.md` |
| [`tests/packaging-47422001019/`](tests/packaging-47422001019/README.md) | Packaging test on GitHub-hosted runners (loopback): systemd unit with an encrypted identity (exposure 1.1), container image on amd64 and arm64; all pass | Its README; `docs/DEPLOYMENT.md` |
| [`tests/release-47426341507/`](tests/release-47426341507/README.md) | Release dry run on main (no publish): both targets reproducible within the run and identical to run 47422764352 | Its README; `docs/RELEASE.md` |
| [`tests/release-47468628925/`](tests/release-47468628925/README.md) | Release of 0.2.0-beta.1: both targets reproducible within the run and identical to the PR #85 run 47467790438; image retagged; downloads and sums checked anonymously | Its README; `docs/RELEASE.md` |
| [`tests/release-47422764352/`](tests/release-47422764352/README.md) | Release build check: each target built twice on separate runners in a pinned image, identical (run triggered by a mistake in PR #77, kept and labelled) | Its README; `docs/RELEASE.md` |
| [`tests/ghcr-47424054391/`](tests/ghcr-47424054391/README.md) | First push of the image to GHCR: attempt 1 denied for amd64 (first-push race, kept), attempt 2 published `main` for amd64 and arm64 | Its README; `docs/DEPLOYMENT.md` |
| [`CLAIMS.md`](CLAIMS.md) | Every factual claim in the top-level README, with its evidence and test bed | |

Research runs:

| Run | Experiment | Status |
|---|---|---|
| rtt-study-47110662166 | Exp. 1, timing limit (jitter 0.2, 1, 3 ms) | Reported in `03-rtt-study.md` |
| rtt-study-47112999271, rtt-study-47116807023 | Exp. 1 replicates | Kept, not separately analysed |
| rtt-study-47124448465 | Exp. 1, normal and Pareto jitter | Reported in `03-rtt-study.md` (heavy-tailed jitter section) |
| independence-47112999732 | Exp. 2 | Void (empty sample files, tool bug fixed in 928cf21) |
| independence-47116806993, independence-47120282798 | Exp. 2 and replicate | Reported in `04-independence-study.md` |
| independence-47124448494 | Exp. 2 with shared-link and faked-dependence cases | Reported in `04-independence-study.md` (shared-link section) |
| crosslayer-47124448792 | Exp. 3, first run | K and T valid; adaptive case void (filter bug) |
| crosslayer-47125694776 | Exp. 3 | Reported in `08-cross-layer-study.md` |
| crosslayer-47136952637, rtt-study-47136952797 | Exp. 3 and Exp. 1 replicates (triggered by the alert-class code) | Kept; Exp. 3 replicate agrees |
| crosslayer-47180144274 | Exp. 3 replicate with blocking accept in receiver and relay | Agrees; K gap 0.15 to 0.7 ms lower (note in `08-cross-layer-study.md`) |

## How new evidence gets here

1. Work happens on a short branch off `main`. Bench and research workflows are started by hand (`workflow_dispatch`) on it.
2. Each workflow pushes its raw results to a temporary branch (`bench-results-<run>-<profile>-<part>`, `rtt-study-<run>-...`, and so on).
3. After review, the results are copied into `assets/` with a README, checked file by file, and the temporary branch is deleted.
4. Negative and void runs are kept and labelled, not dropped.

No private keys are stored: harness scripts delete `receiver.key` on exit and the copy step removes any `*.key` file.
