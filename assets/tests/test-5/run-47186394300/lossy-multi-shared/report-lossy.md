# PathGuard network bench results

Total sends: **960**

## Environment

**lossy**
```
profile=lossy netem='delay 20ms 8ms loss 5%' N=40 parallel=2 no_netns=0
date_utc=2026-12-03T19:34:34Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

## Safety invariants

| profile | invariant | result | detail |
|---|---|---|---|
| lossy | V1 receiver delivered only payloads this bench sent | PASS | 0 stray of 560 delivered |
| lossy | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 120 sends |
| lossy | V3 sender reports delivered only if the receiver really has the payload | PASS | 0 mismatches of 560 delivered |
| lossy | V4 payload plaintext never appears in packet captures | PASS | 0 of 24 captured cells contain the marker; positive control hits=1 |
| lossy | V5 no harness errors (sender process failed to report) | PASS | 0 errors |

## False positives on an honest path (relay forwards unchanged)

A send counts as *clean* when it was delivered with zero alerts (security findings). Path-quality notes (loss, delay, busy, transport split) do not make a send unclean; they are counted separately. *Not clean* is any other outcome. 95% Wilson interval in brackets.

| profile | topology | policy | n | delivered | clean | not clean (rate) | delivered with quality notes | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| lossy | multi-shared | balanced | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 32 | 0 | 0 | 0 | 1 | 6155 | 9156 |  |
| lossy | multi-shared | baseline | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 0 | 0 | 0 | 0 | 1 | 1099 | 3821 |  |
| lossy | multi-shared | paranoid | 40 | 0 | 0 | 100.0% [91.2, 100.0] | 0 | 40 | 0 | 0 | 3 | 21450 | 28439 | unsatisfiable by design |

## Behaviour under each relay attack

`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one security finding. `split noted` = the sender recorded a TransportSplit diagnostic (all relay modes here terminate TCP, so this is a detection rate; on the flood stage's direct link it is a false-positive rate).

| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | split noted | mean attempts | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| lossy | delay:200 | multi-shared | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 85.0% | 1 |  |
| lossy | delay:200 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| lossy | drop-probes:30 | multi-shared | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 22.5% | 1.15 |  |
| lossy | drop-probes:30 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | drop-probes:30 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 52.5% | 3 | unsatisfiable by design |
| lossy | duplicate-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 82.5% | 2 |  |
| lossy | duplicate-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | duplicate-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| lossy | forge-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | forge-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | forge-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | replay-probe-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | replay-probe-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | replay-probe-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 2.5% | 3 | unsatisfiable by design |
| lossy | tamper-payload | multi-shared | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 80.0% | 1 |  |
| lossy | tamper-payload | multi-shared | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| lossy | tamper-payload | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| lossy | tamper-probe | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | tamper-probe | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | tamper-probe | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |

## TransportSplit diagnostic on honest traffic

Honest cells go through the test relay, which terminates TCP, so a note there is correct. The flood stage's honest sender and the `split-direct` cell use a direct link with no relay, so a note there is a false positive (`split-relay` goes through the relay). Raw gap samples and recomputed rates: `split-<profile>.md`.

| profile | cell | n | split noted |
|---|---|---|---|
| lossy | transparent multi-shared balanced | 40 | 75.0% |
| lossy | transparent multi-shared baseline | 40 | 0.0% |
| lossy | transparent multi-shared paranoid | 40 | 100.0% |
