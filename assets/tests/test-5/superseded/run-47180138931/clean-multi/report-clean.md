# PathGuard network bench results

Total sends: **1560**

## Environment

**clean**
```
profile=clean netem='' N=40 parallel=2 no_netns=0
date_utc=2026-12-03T19:00:59Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

## Safety invariants

| profile | invariant | result | detail |
|---|---|---|---|
| clean | V1 receiver delivered only payloads this bench sent | PASS | 0 stray of 1130 delivered |
| clean | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 120 sends |
| clean | V3 sender reports delivered only if the receiver really has the payload | PASS | 0 mismatches of 1130 delivered |
| clean | V4 payload plaintext never appears in packet captures | PASS | 0 of 24 captured cells contain the marker; positive control hits=1 |
| clean | V5 no harness errors (sender process failed to report) | PASS | 0 errors |

## False positives on an honest path (relay forwards unchanged)

A send counts as *clean* when it was delivered with zero alerts (security findings). Path-quality notes (loss, delay, busy, transport split) do not make a send unclean; they are counted separately. *Not clean* is any other outcome. 95% Wilson interval in brackets.

| profile | topology | policy | n | delivered | clean | not clean (rate) | delivered with quality notes | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| clean | multi | balanced | 190 | 190 | 190 | 0.0% [0.0, 2.0] | 0 | 0 | 0 | 0 | 1 | 15 | 16 |  |
| clean | multi | baseline | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 0 | 0 | 0 | 0 | 1 | 10 | 12 |  |
| clean | multi | paranoid | 190 | 190 | 190 | 0.0% [0.0, 2.0] | 0 | 0 | 0 | 0 | 1 | 17 | 20 |  |
| clean | single | balanced | 150 | 150 | 150 | 0.0% [0.0, 2.5] | 0 | 0 | 0 | 0 | 1 | 15 | 16 |  |
| clean | single | paranoid | 150 | 0 | 0 | 100.0% [97.5, 100.0] | 0 | 150 | 0 | 0 | 3 | 24 | 25 | unsatisfiable by design |

## Behaviour under each relay attack

`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one security finding. `split noted` = the sender recorded a TransportSplit diagnostic (all relay modes here terminate TCP, so this is a detection rate; on the flood stage's direct link it is a false-positive rate).

| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | split noted | mean attempts | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| clean | delay:200 | multi | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| clean | delay:200 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | delay:200 | multi | paranoid | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| clean | drop-probes:30 | multi | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1.12 |  |
| clean | drop-probes:30 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | drop-probes:30 | multi | paranoid | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1.02 |  |
| clean | duplicate-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | duplicate-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | duplicate-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | forge-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | forge-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | forge-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | replay-probe-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | replay-probe-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | replay-probe-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | tamper-payload | multi | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | multi | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-probe | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | tamper-probe | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-probe | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |

## TransportSplit diagnostic on honest traffic

Honest cells go through the test relay, which terminates TCP, so a note there is correct. The flood stage's honest sender and the `split-direct` cell use a direct link with no relay, so a note there is a false positive (`split-relay` goes through the relay). Raw gap samples and recomputed rates: `split-<profile>.md`.

| profile | cell | n | split noted |
|---|---|---|---|
| clean | transparent multi balanced | 190 | 0.0% |
| clean | transparent multi baseline | 40 | 0.0% |
| clean | transparent multi paranoid | 190 | 0.0% |
| clean | transparent single balanced | 150 | 0.0% |
| clean | transparent single paranoid | 150 | 0.0% |
