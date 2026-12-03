# PathGuard network bench results

Total sends: **200**

## Environment

**lossy**
```
profile=lossy netem='delay 20ms 8ms loss 5%' N=40 parallel=2 no_netns=0
date_utc=2026-12-03T19:35:06Z
Linux ip-10-0-139-216 7.0.0-1018-aws #19-Ubuntu SMP PREEMPT Tue Nov 10 20:30:58 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

## Safety invariants

| profile | invariant | result | detail |
|---|---|---|---|
| lossy | V1 receiver delivered only payloads this bench sent | PASS | 0 stray of 200 delivered |
| lossy | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 0 sends |
| lossy | V3 sender reports delivered only if the receiver really has the payload | PASS | 0 mismatches of 200 delivered |
| lossy | V5 no harness errors (sender process failed to report) | PASS | 0 errors |

## False positives on an honest path (relay forwards unchanged)

A send counts as *clean* when it was delivered with zero alerts (security findings). Path-quality notes (loss, delay, busy, transport split) do not make a send unclean; they are counted separately. *Not clean* is any other outcome. 95% Wilson interval in brackets.

| profile | topology | policy | n | delivered | clean | not clean (rate) | delivered with quality notes | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Behaviour under each relay attack

`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one security finding. `split noted` = the sender recorded a TransportSplit diagnostic (all relay modes here terminate TCP, so this is a detection rate; on the flood stage's direct link it is a false-positive rate).

| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | split noted | mean attempts | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| lossy | split-direct | single | split | 100 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 1 |  |
| lossy | split-relay | single | split | 100 | 100.0% | 100.0% | 0.0% | 0.0% | 0.0% | 0.0% | 88.0% | 1 |  |

## TransportSplit diagnostic on honest traffic

Honest cells go through the test relay, which terminates TCP, so a note there is correct. The flood stage's honest sender and the `split-direct` cell use a direct link with no relay, so a note there is a false positive (`split-relay` goes through the relay). Raw gap samples and recomputed rates: `split-<profile>.md`.

| profile | cell | n | split noted |
|---|---|---|---|
| lossy | split-direct single split | 100 | 0.0% |
| lossy | split-relay single split | 100 | 88.0% |
