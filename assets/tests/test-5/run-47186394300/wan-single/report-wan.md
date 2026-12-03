# PathGuard network bench results

Total sends: **1240**

## Environment

**wan**
```
profile=wan netem='delay 20ms 5ms loss 0.5%' N=40 parallel=2 no_netns=0
date_utc=2026-12-03T19:34:38Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

## Safety invariants

| profile | invariant | result | detail |
|---|---|---|---|
| wan | V1 receiver delivered only payloads this bench sent | PASS | 0 stray of 649 delivered |
| wan | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 120 sends |
| wan | V3 sender reports delivered only if the receiver really has the payload | PASS | 0 mismatches of 649 delivered |
| wan | V4 payload plaintext never appears in packet captures | PASS | 0 of 24 captured cells contain the marker; positive control hits=1 |
| wan | V5 no harness errors (sender process failed to report) | PASS | 0 errors |

## False positives on an honest path (relay forwards unchanged)

A send counts as *clean* when it was delivered with zero alerts (security findings). Path-quality notes (loss, delay, busy, transport split) do not make a send unclean; they are counted separately. *Not clean* is any other outcome. 95% Wilson interval in brackets.

| profile | topology | policy | n | delivered | clean | not clean (rate) | delivered with quality notes | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| wan | single | balanced | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 40 | 0 | 0 | 0 | 1 | 2127 | 3162 |  |
| wan | single | baseline | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 0 | 0 | 0 | 0 | 1 | 501 | 1534 |  |
| wan | single | paranoid | 40 | 0 | 0 | 100.0% [91.2, 100.0] | 0 | 40 | 0 | 0 | 3 | 6825 | 8794 | unsatisfiable by design |

## Behaviour under each relay attack

`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one security finding. `split noted` = the sender recorded a TransportSplit diagnostic (all relay modes here terminate TCP, so this is a detection rate; on the flood stage's direct link it is a false-positive rate).

| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | split noted | mean attempts | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| wan | delay:200 | single | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| wan | delay:200 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| wan | drop-probes:30 | single | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 30.0% | 1.18 |  |
| wan | drop-probes:30 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | drop-probes:30 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 57.5% | 3 | unsatisfiable by design |
| wan | duplicate-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 |  |
| wan | duplicate-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | duplicate-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| wan | flood-nolimit | single | balanced | 40 | 22.5% | 22.5% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2.62 |  |
| wan | flood-perip | single | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2.5% | 1 |  |
| wan | forge-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| wan | forge-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | forge-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | replay-probe-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| wan | replay-probe-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | replay-probe-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | split-direct | single | split | 100 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | split-relay | single | split | 100 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| wan | tamper-payload | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 100.0% | 1 |  |
| wan | tamper-payload | single | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| wan | tamper-payload | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| wan | tamper-probe | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| wan | tamper-probe | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | tamper-probe | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |

## TransportSplit diagnostic on honest traffic

Honest cells go through the test relay, which terminates TCP, so a note there is correct. The flood stage's honest sender and the `split-direct` cell use a direct link with no relay, so a note there is a false positive (`split-relay` goes through the relay). Raw gap samples and recomputed rates: `split-<profile>.md`.

| profile | cell | n | split noted |
|---|---|---|---|
| wan | flood-nolimit single balanced | 40 | 0.0% |
| wan | flood-perip single balanced | 40 | 2.5% |
| wan | split-direct single split | 100 | 0.0% |
| wan | split-relay single split | 100 | 100.0% |
| wan | transparent single balanced | 40 | 100.0% |
| wan | transparent single baseline | 40 | 0.0% |
| wan | transparent single paranoid | 40 | 100.0% |
