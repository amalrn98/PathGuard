# PathGuard network bench results

Total sends: **3560**

## Environment

**lossy**
```
profile=lossy netem='delay 20ms 8ms loss 5%' N=40 parallel=2 no_netns=0
date_utc=2026-12-03T14:53:25Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

## Safety invariants

| profile | invariant | result | detail |
|---|---|---|---|
| lossy | V1 receiver delivered only payloads this bench sent | PASS | 0 stray of 2151 delivered |
| lossy | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 360 sends |
| lossy | V3 sender reports delivered only if the receiver really has the payload | **FAIL** | 4 mismatches of 2155 delivered |
| lossy | V4 payload plaintext never appears in packet captures | PASS | 0 of 72 captured cells contain the marker; positive control hits=1 |
| lossy | V5 no harness errors (sender process failed to report) | PASS | 0 errors |

## False positives on an honest path (relay forwards unchanged)

A send counts as *clean* when it was delivered with zero findings. *Not clean* is any other outcome. 95% Wilson interval in brackets.

| profile | topology | policy | n | delivered | clean | not clean (rate) | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| lossy | multi | balanced | 190 | 190 | 148 | 22.1% [16.8, 28.5] | 0 | 0 | 0 | 1 | 2609 | 5236 |  |
| lossy | multi | baseline | 40 | 40 | 40 | 0.0% [-0.0, 8.8] | 0 | 0 | 0 | 1 | 890 | 2975 |  |
| lossy | multi | paranoid | 190 | 190 | 98 | 48.4% [41.4, 55.5] | 0 | 0 | 0 | 1 | 4141 | 7839 |  |
| lossy | multi-shared | balanced | 40 | 40 | 29 | 27.5% [16.1, 42.8] | 0 | 0 | 0 | 1 | 2921 | 6613 |  |
| lossy | multi-shared | baseline | 40 | 40 | 40 | 0.0% [-0.0, 8.8] | 0 | 0 | 0 | 1 | 1525 | 2665 |  |
| lossy | multi-shared | paranoid | 40 | 0 | 0 | 100.0% [91.2, 100.0] | 40 | 0 | 0 | 3 | 10520 | 16868 | unsatisfiable by design |
| lossy | single | balanced | 190 | 190 | 160 | 15.8% [11.3, 21.6] | 0 | 0 | 0 | 1 | 2595 | 5743 |  |
| lossy | single | baseline | 40 | 40 | 40 | 0.0% [-0.0, 8.8] | 0 | 0 | 0 | 1 | 915 | 3645 |  |
| lossy | single | paranoid | 190 | 0 | 0 | 100.0% [98.0, 100.0] | 190 | 0 | 0 | 3 | 8358 | 13685 | unsatisfiable by design |

## Behaviour under each relay attack

`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one finding.

| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | mean attempts | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| lossy | delay:200 | multi | balanced | 40 | 100.0% | 67.5% | 32.5% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | multi | paranoid | 40 | 100.0% | 52.5% | 47.5% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | multi-shared | balanced | 40 | 100.0% | 82.5% | 17.5% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | delay:200 | single | balanced | 40 | 100.0% | 87.5% | 12.5% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | delay:200 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | drop-probes:30 | multi | balanced | 40 | 100.0% | 25.0% | 75.0% | 0.0% | 0.0% | 0.0% | 1.23 |  |
| lossy | drop-probes:30 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | drop-probes:30 | multi | paranoid | 40 | 95.0% | 5.0% | 90.0% | 5.0% | 0.0% | 0.0% | 1.73 |  |
| lossy | drop-probes:30 | multi-shared | balanced | 40 | 100.0% | 27.5% | 72.5% | 0.0% | 0.0% | 0.0% | 1.1 |  |
| lossy | drop-probes:30 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | drop-probes:30 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | drop-probes:30 | single | balanced | 40 | 100.0% | 22.5% | 77.5% | 0.0% | 0.0% | 0.0% | 1.1 |  |
| lossy | drop-probes:30 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | drop-probes:30 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | duplicate-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 1.98 |  |
| lossy | duplicate-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | duplicate-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | duplicate-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 1.98 |  |
| lossy | duplicate-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | duplicate-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | duplicate-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | duplicate-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | duplicate-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | flood-nolimit | single | balanced | 40 | 57.5% | 55.0% | 12.5% | 0.0% | 0.0% | 0.0% | 1.65 |  |
| lossy | flood-perip | single | balanced | 40 | 100.0% | 72.5% | 27.5% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | forge-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | forge-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | forge-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | forge-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | forge-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | forge-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | forge-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | forge-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | forge-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | replay-probe-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | replay-probe-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | replay-probe-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | replay-probe-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | replay-probe-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | replay-probe-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | replay-probe-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | replay-probe-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | replay-probe-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | tamper-payload | multi | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| lossy | tamper-payload | multi | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| lossy | tamper-payload | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| lossy | tamper-payload | multi-shared | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| lossy | tamper-payload | multi-shared | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| lossy | tamper-payload | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | tamper-payload | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| lossy | tamper-payload | single | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 1 |  |
| lossy | tamper-payload | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | tamper-probe | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | tamper-probe | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | tamper-probe | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | tamper-probe | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| lossy | tamper-probe | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | tamper-probe | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| lossy | tamper-probe | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 |  |
| lossy | tamper-probe | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | tamper-probe | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
