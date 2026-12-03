# Test 5: TransportSplit fix (bench runs 47186394300 and 47186479291, 2026-12-04)

Code of PR #37 (commit ea6d37a): the TransportSplit threshold scales with the measured gap spread and needs 10 samples
(timing probes top up the 3 ordinary probes), and two endpoint timing bugs are fixed: a 2 ms polling `accept` in the
receiver and relay, and frames written as two TCP segments. Same profiles, cells and send counts as test-4, plus a
TransportSplit stage: 100 honest sends per profile on the direct link (no relay, no flood) and 100 through the test relay,
with a policy that collects 16 gap samples so other settings can be recomputed. Every cell writes the raw gap and connect
samples (`gapstats.csv`).

| Folder or file | What it is |
|---|---|
| `run-47186394300/<profile>-<topology>/` | Full bench, one GitHub job per profile and topology, copied from the result branches and checked file by file (blob hashes) |
| `split-run-47186479291/<profile>-single/` | Same code, TransportSplit stage only (`only_split` dispatch) |
| `report-combined.md`, `analysis-combined.txt` | `analyze.py` over all parts (merged with `testing/bench/merge_parts.sh`) |
| `split-combined.md` | `split_analysis.py` over all parts: decisions as recorded, and recomputed for n = 3 to 16, z = 3 to 5, floor 1 to 5 ms |
| `superseded/run-47180138931/` | First run of the fix (old two-segment framing). Only the clean parts finished; the split stage failed on a harness bug (flood stage overwrote the relay address). Cancelled |
| `superseded/split-run-47183850741/` | Split stage with the old framing. **Negative finding**: +3.5 ms median gap on a direct wan link with no relay, false notes 5 to 16% for every threshold setting. Led to the framing fix |

## Safety invariants

All 15 checks pass (V1 to V5 in clean, wan and lossy), 11,280 sends.

## TransportSplit: before and after

False notes on direct links (no relay; a note is a false positive):

| Profile | test-4 (fixed 5 ms, 3 probes) | **test-5** |
|---|---|---|
| wan, flood stage | 7.5% and 35% | **0% and 2.5%** (2.0% pooled, 1 of 49 paths) |
| lossy, flood stage | 20% and 60% | **2.5% and 0%** (1.5% pooled, 1 of 67) |
| wan, no flood (new cell) | not measured | **0 of 100** [0, 3.7] |
| lossy, no flood (new cell) | not measured | **0 of 100** [0, 3.7] |
| path B of honest multi-path sends (direct) | not measured | **0 of 190** per profile |

Notes through the test relay (TCP-terminating; a note is correct):

| Profile | test-4 | **test-5** (balanced / paranoid) |
|---|---|---|
| clean | 0% | 0% / 0%: the relay now adds only about 0.13 ms, below the 5 ms floor. Documented limit |
| wan | 100% | 100% / 100% |
| lossy | 92 to 100% | 81% / 92% (loss widens the relay path's gap spread to about 23 ms, which raises the threshold) |

Median gap with no relay: wan 3.31 ms with the old framing (superseded split run) and 0.07 ms after the fix; lossy -0.10 ms;
clean 0.04 ms (2.08 ms on loopback before the accept fix).

## Everything else

- Honest false alerts: 0% in every satisfiable cell of every profile, as in test-4.
- Attacks (single path, balanced, wan and lossy): tamper-probe, forge-reply, replay-probe-reply and duplicate-reply withheld
  100% (lossy duplicate-reply was 97.5%; the extra probes give more chances to see a duplicate); tamper-payload never
  delivered; drop-probes delivered without alerts, by design.

## Cost: send latency roughly doubles

| Cell | test-4 p50 / p95 ms | test-5 p50 / p95 ms |
|---|---|---|
| wan single balanced | 1025 / 2079 | 2129 / 3365 |
| wan single paranoid | 3292 / 4633 | 6767 / 8137 |
| lossy single balanced | 2395 / 5324 | 5484 / 9198 |
| lossy single paranoid | 8309 / 12981 | 15379 / 20905 |

Each timing probe is its own TCP connection. With the diagnostic off (`cross_layer_gap_ms = 0`) no timing probes are sent
and latency is as before. Recomputed on the split stage, 6 samples with z = 4 give 0% (wan) and 2% (lossy) false notes, so a
smaller default would cost little accuracy.

**Owner decision (2026-12-04):** the diagnostic is off by default (`baseline`, `balanced`) and on with 10 samples in
`paranoid`. The `balanced` rows above measure the setting switched on; with the shipped `balanced` policy no timing probes
are sent and latency is as in test-4.
