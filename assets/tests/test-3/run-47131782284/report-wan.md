# PathGuard network bench results

Total sends: **3560**

## Environment

**wan**
```
profile=wan netem='delay 20ms 5ms loss 0.5%' N=40 parallel=2 no_netns=0
date_utc=2026-12-03T14:53:18Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

## Safety invariants

| profile | invariant | result | detail |
|---|---|---|---|
| wan | V1 receiver delivered only payloads this bench sent | PASS | 0 stray of 2136 delivered |
| wan | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 360 sends |
| wan | V3 sender reports delivered only if the receiver really has the payload | **FAIL** | 2 mismatches of 2138 delivered |
| wan | V4 payload plaintext never appears in packet captures | PASS | 0 of 72 captured cells contain the marker; positive control hits=1 |
| wan | V5 no harness errors (sender process failed to report) | PASS | 0 errors |

## False positives on an honest path (relay forwards unchanged)

A send counts as *clean* when it was delivered with zero findings. *Not clean* is any other outcome. 95% Wilson interval in brackets.

| profile | topology | policy | n | delivered | clean | not clean (rate) | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| wan | multi | balanced | 190 | 190 | 183 | 3.7% [1.8, 7.4] | 0 | 0 | 0 | 1 | 1022 | 2034 |  |
| wan | multi | baseline | 40 | 40 | 40 | 0.0% [-0.0, 8.8] | 0 | 0 | 0 | 1 | 517 | 1518 |  |
| wan | multi | paranoid | 190 | 190 | 171 | 10.0% [6.5, 15.1] | 0 | 0 | 0 | 1 | 1539 | 2671 |  |
| wan | multi-shared | balanced | 40 | 40 | 38 | 5.0% [1.4, 16.5] | 0 | 0 | 0 | 1 | 1017 | 2108 |  |
| wan | multi-shared | baseline | 40 | 40 | 40 | 0.0% [-0.0, 8.8] | 0 | 0 | 0 | 1 | 517 | 575 |  |
| wan | multi-shared | paranoid | 40 | 0 | 0 | 100.0% [91.2, 100.0] | 40 | 0 | 0 | 3 | 4227 | 5918 | unsatisfiable by design |
| wan | single | balanced | 190 | 190 | 183 | 3.7% [1.8, 7.4] | 0 | 0 | 0 | 1 | 1028 | 2066 |  |
| wan | single | baseline | 40 | 40 | 40 | 0.0% [-0.0, 8.8] | 0 | 0 | 0 | 1 | 521 | 1533 |  |
| wan | single | paranoid | 190 | 0 | 0 | 100.0% [98.0, 100.0] | 190 | 0 | 0 | 3 | 3265 | 4425 | unsatisfiable by design |

## Behaviour under each relay attack

`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one finding.

| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | mean attempts | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| wan | delay:200 | multi | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | multi | paranoid | 40 | 100.0% | 92.5% | 7.5% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | multi-shared | balanced | 40 | 100.0% | 95.0% | 5.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | delay:200 | single | balanced | 40 | 100.0% | 97.5% | 2.5% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | delay:200 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | drop-probes:30 | multi | balanced | 40 | 100.0% | 32.5% | 67.5% | 0.0% | 0.0% | 0.0% | 1.15 |  |
| wan | drop-probes:30 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | drop-probes:30 | multi | paranoid | 40 | 95.0% | 15.0% | 80.0% | 5.0% | 0.0% | 0.0% | 1.62 |  |
| wan | drop-probes:30 | multi-shared | balanced | 40 | 100.0% | 37.5% | 62.5% | 0.0% | 0.0% | 0.0% | 1.18 |  |
| wan | drop-probes:30 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | drop-probes:30 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | drop-probes:30 | single | balanced | 40 | 100.0% | 37.5% | 62.5% | 0.0% | 0.0% | 0.0% | 1.18 |  |
| wan | drop-probes:30 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | drop-probes:30 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | duplicate-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | duplicate-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | duplicate-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | duplicate-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | duplicate-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | duplicate-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | duplicate-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | duplicate-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | duplicate-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | flood-nolimit | single | balanced | 40 | 20.0% | 20.0% | 5.0% | 0.0% | 0.0% | 0.0% | 2.55 |  |
| wan | flood-perip | single | balanced | 40 | 100.0% | 95.0% | 5.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | forge-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | forge-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | forge-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | forge-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | forge-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | forge-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | forge-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | forge-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | forge-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | replay-probe-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | replay-probe-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | replay-probe-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | replay-probe-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | replay-probe-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | replay-probe-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | replay-probe-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | replay-probe-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | replay-probe-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | tamper-payload | multi | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| wan | tamper-payload | multi | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| wan | tamper-payload | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| wan | tamper-payload | multi-shared | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| wan | tamper-payload | multi-shared | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| wan | tamper-payload | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | tamper-payload | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| wan | tamper-payload | single | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| wan | tamper-payload | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | tamper-probe | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | tamper-probe | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | tamper-probe | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | tamper-probe | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| wan | tamper-probe | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | tamper-probe | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| wan | tamper-probe | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| wan | tamper-probe | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| wan | tamper-probe | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
