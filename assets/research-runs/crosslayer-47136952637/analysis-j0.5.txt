# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)

```
jitter_ms=0.5 block=50 rounds=6 placements='1,8 4.5,4.5 8,1'
date_utc=2026-12-03T15:19:03Z
Linux runnervm3lb7s 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.

| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |
|---|---|---|---|---|---|---|---|
| a1_b8 | K | 300 | 18138 | 19236 | 1122 | -1153..3352 | 0.50 |
| a1_b8 | T | 300 | 2042 | 36244 | 34238 | 32100..36624 | 1.00 |
| a1_b8 | TA | 300 | 36380 | 36518 | 198 | -2279..2644 | 0.31 |
| a4.5_b4.5 | K | 300 | 18166 | 19332 | 1112 | -1345..3682 | 0.50 |
| a4.5_b4.5 | T | 300 | 9060 | 29363 | 20342 | 18000..22500 | 1.00 |
| a4.5_b4.5 | TA | 300 | 29353 | 29370 | -67 | -2191..2350 | 0.28 |
| a8_b1 | K | 300 | 18054 | 19250 | 1178 | -1083..3312 | 0.50 |
| a8_b1 | T | 300 | 16003 | 22395 | 6440 | 4070..8444 | 1.00 |
| a8_b1 | TA | 300 | 22542 | 22470 | -23 | -2278..1984 | 0.26 |

## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)

| placement | case | n=1 | n=5 | n=20 |
|---|---|---|---|---|
| a1_b8 | T | 1.00 | 1.00 | 1.00 |
| a1_b8 | TA | 0.00 | 0.00 | 0.00 |
| a4.5_b4.5 | T | 1.00 | 1.00 | 1.00 |
| a4.5_b4.5 | TA | 0.00 | 0.00 | 0.00 |
| a8_b1 | T | 0.97 | 1.00 | 1.00 |
| a8_b1 | TA | 0.00 | 0.00 | 0.00 |

Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay.
