# Test 4: network bench run 47136952750 (2026-12-03), after the alert-class change

Network bench on `dev` at the code merged in PR #31: findings are split into **alerts** (security evidence) and
**path-quality notes** (loss, delay, busy, diagnostics); probe RTTs exclude TCP set-up; the TransportSplit diagnostic
is added; flood-stage receivers log to their own files. Same profiles, cells and send counts as test-2 and test-3.
Raw data in `run-47136952750/`, checked file by file against the CI result branches.

## Safety invariants

All five pass in all three profiles, including V3 (the shared-log artefact of test-3 is gone).

## Honest false alerts: before and after

A send is clean when it is delivered with no alert. Rates are the share of honest sends that were not clean (95% Wilson
intervals in the reports).

| Profile, topology, policy | test-2 (before) | test-3 (before) | **test-4 (after)** |
|---|---|---|---|
| wan, single, balanced | 3.7% | 3.7% | **0%** [0, 2.0] |
| wan, multi, paranoid | 14.7% | 10.0% | **0%** [0, 2.0] |
| lossy, single, balanced | 23.2% | 15.8% | **0%** [0, 2.0] |
| lossy, multi, balanced | 11.6% | 22.1% | **0%** [0, 2.0] |
| lossy, multi-shared, balanced | 25.0% | 27.5% | **0%** [0, 8.8] |
| lossy, multi, paranoid | 49.5% | 48.4% | **0%** [0, 2.0] |

Loss still shows up, as path-quality notes: 188 of 190 lossy multi-path balanced sends carried at least one note. Notes
never block delivery or count toward the suspicion score. (`paranoid` on one path or on paths sharing declared hops is
still unsatisfiable by design.)

## Attacks still detected (lossy, single path, balanced)

| Relay behaviour | Outcome |
|---|---|
| tamper-probe, forge-reply, replay-probe-reply | withheld 100% |
| duplicate-reply | withheld 97.5%; 1 of 40 delivered with an alert (a lost duplicate looks like no duplicate) |
| tamper-payload | never delivered (100% unconfirmed) |
| drop-probes:30 | delivered without an alert 97.5%, withheld 2.5% (by design: dropping looks exactly like loss; release is still refused when most probes fail) |

## Flood stage

Per-IP limit on: 100% of honest sends reached the receiver in every profile. Without it: 7.5% (clean), 32.5% (wan),
57.5% (lossy). Consistent with test-3.

## TransportSplit diagnostic: needs fixing

| Path | clean | wan | lossy |
|---|---|---|---|
| Through the test relay (TCP-terminating; a note is correct) | 0% | 100% | 92 to 100% |
| Direct link, flood stage (no relay; a note is a false positive) | 0% | 7.5% and 35% | 20% and 60% |

On clean links the user-space relay adds only about 2 ms, below the 5 ms threshold, so it is missed. On jittery or lossy
links the fixed 5 ms threshold is inside the noise, and a receiver busy with a flood answers more slowly, so the note
fires without any relay. It is a note, never an alert, but it is not yet a useful signal. Fix planned: threshold scaled
to the measured spread of connect times, and more probes before noting.
