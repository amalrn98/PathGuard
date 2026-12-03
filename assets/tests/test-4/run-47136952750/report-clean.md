# PathGuard network bench results

Total sends: **3560**

## Environment

**clean**
```
profile=clean netem='' N=40 parallel=2 no_netns=0
date_utc=2026-12-03T15:19:12Z
Linux ip-10-0-130-83 7.0.0-1018-aws #19-Ubuntu SMP PREEMPT Tue Nov 10 20:30:58 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

## Safety invariants

| profile | invariant | result | detail |
|---|---|---|---|
| clean | V1 receiver delivered only payloads this bench sent | PASS | 0 stray of 2133 delivered |
| clean | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 360 sends |
| clean | V3 sender reports delivered only if the receiver really has the payload | PASS | 0 mismatches of 2133 delivered |
| clean | V4 payload plaintext never appears in packet captures | PASS | 0 of 72 captured cells contain the marker; positive control hits=1 |
| clean | V5 no harness errors (sender process failed to report) | PASS | 0 errors |

## False positives on an honest path (relay forwards unchanged)

A send counts as *clean* when it was delivered with zero alerts (security findings). Path-quality notes (loss, delay, busy, transport split) do not make a send unclean; they are counted separately. *Not clean* is any other outcome. 95% Wilson interval in brackets.

| profile | topology | policy | n | delivered | clean | not clean (rate) | delivered with quality notes | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| clean | multi | balanced | 190 | 190 | 190 | 0.0% [0.0, 2.0] | 0 | 0 | 0 | 0 | 1 | 19 | 30 |  |
| clean | multi | baseline | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 0 | 0 | 0 | 0 | 1 | 15 | 18 |  |
| clean | multi | paranoid | 190 | 190 | 190 | 0.0% [0.0, 2.0] | 0 | 0 | 0 | 0 | 1 | 30 | 40 |  |
| clean | multi-shared | balanced | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 0 | 0 | 0 | 0 | 1 | 19 | 31 |  |
| clean | multi-shared | baseline | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 0 | 0 | 0 | 0 | 1 | 13 | 18 |  |
| clean | multi-shared | paranoid | 40 | 0 | 0 | 100.0% [91.2, 100.0] | 0 | 40 | 0 | 0 | 3 | 72 | 88 | unsatisfiable by design |
| clean | single | balanced | 190 | 190 | 190 | 0.0% [0.0, 2.0] | 0 | 0 | 0 | 0 | 1 | 19 | 31 |  |
| clean | single | baseline | 40 | 40 | 40 | 0.0% [0.0, 8.8] | 0 | 0 | 0 | 0 | 1 | 12 | 18 |  |
| clean | single | paranoid | 190 | 0 | 0 | 100.0% [98.0, 100.0] | 0 | 190 | 0 | 0 | 3 | 45 | 81 | unsatisfiable by design |

## Behaviour under each relay attack

`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one security finding. `split noted` = the sender recorded a TransportSplit diagnostic (all relay modes here terminate TCP, so this is a detection rate; on the flood stage's direct link it is a false-positive rate).

| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | split noted | mean attempts | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| clean | delay:200 | multi | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| clean | delay:200 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | delay:200 | multi | paranoid | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| clean | delay:200 | multi-shared | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| clean | delay:200 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | delay:200 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| clean | delay:200 | single | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 1 |  |
| clean | delay:200 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | delay:200 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 100.0% | 3 | unsatisfiable by design |
| clean | drop-probes:30 | multi | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1.35 |  |
| clean | drop-probes:30 | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | drop-probes:30 | multi | paranoid | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1.12 |  |
| clean | drop-probes:30 | multi-shared | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1.25 |  |
| clean | drop-probes:30 | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | drop-probes:30 | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | drop-probes:30 | single | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1.23 |  |
| clean | drop-probes:30 | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | drop-probes:30 | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | duplicate-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | duplicate-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | duplicate-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | duplicate-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | duplicate-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | duplicate-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | duplicate-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | duplicate-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | duplicate-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | flood-nolimit | single | balanced | 40 | 7.5% | 7.5% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2.88 |  |
| clean | flood-perip | single | balanced | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | forge-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | forge-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | forge-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | forge-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | forge-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | forge-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | forge-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | forge-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | forge-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | replay-probe-reply | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | replay-probe-reply | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | replay-probe-reply | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | replay-probe-reply | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | replay-probe-reply | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | replay-probe-reply | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | replay-probe-reply | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | replay-probe-reply | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | replay-probe-reply | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | tamper-payload | multi | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | multi | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | multi-shared | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | multi-shared | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | tamper-payload | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | single | baseline | 40 | 0.0% | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-payload | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | tamper-probe | multi | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | tamper-probe | multi | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-probe | multi | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | tamper-probe | multi-shared | balanced | 40 | 100.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 2 |  |
| clean | tamper-probe | multi-shared | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-probe | multi-shared | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |
| clean | tamper-probe | single | balanced | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 |  |
| clean | tamper-probe | single | baseline | 40 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| clean | tamper-probe | single | paranoid | 40 | 0.0% | 0.0% | 0.0% | 100.0% | 0.0% | 0.0% | 0.0% | 3 | unsatisfiable by design |

## TransportSplit diagnostic on honest traffic

Honest cells go through the test relay, which terminates TCP, so a note there is correct. The flood stage's honest sender uses a direct link with no relay, so a note there is a false positive.

| profile | cell | n | split noted |
|---|---|---|---|
| clean | flood-nolimit single balanced | 40 | 0.0% |
| clean | flood-perip single balanced | 40 | 0.0% |
| clean | transparent multi balanced | 190 | 0.0% |
| clean | transparent multi baseline | 40 | 0.0% |
| clean | transparent multi paranoid | 190 | 0.0% |
| clean | transparent multi-shared balanced | 40 | 0.0% |
| clean | transparent multi-shared baseline | 40 | 0.0% |
| clean | transparent multi-shared paranoid | 40 | 0.0% |
| clean | transparent single balanced | 190 | 0.0% |
| clean | transparent single baseline | 40 | 0.0% |
| clean | transparent single paranoid | 190 | 0.0% |
