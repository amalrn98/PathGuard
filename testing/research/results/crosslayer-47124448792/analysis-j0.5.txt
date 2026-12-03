# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)

```
jitter_ms=0.5 block=50 rounds=6 placements='1,8 4.5,4.5 8,1'
date_utc=2026-12-03T14:15:17Z
Linux runnervm3lb7s 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.

| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |
|---|---|---|---|---|---|---|---|
| a1_b8 | K | 300 | 18076 | 19307 | 1244 | -975..3620 | 0.50 |
| a1_b8 | T | 300 | 2024 | 36425 | 34354 | 32336..36821 | 1.00 |
| a1_b8 | TA | 300 | 2094 | 36378 | 34282 | 31885..36941 | 1.00 |
| a4.5_b4.5 | K | 300 | 18136 | 19344 | 1129 | -859..3451 | 0.50 |
| a4.5_b4.5 | T | 300 | 9046 | 29465 | 20380 | 17957..22594 | 1.00 |
| a4.5_b4.5 | TA | 300 | 9002 | 29500 | 20456 | 18119..23026 | 1.00 |
| a8_b1 | K | 300 | 18124 | 19388 | 1244 | -928..3513 | 0.50 |
| a8_b1 | T | 300 | 16048 | 22369 | 6213 | 3906..8738 | 0.99 |
| a8_b1 | TA | 300 | 16122 | 22324 | 6300 | 3957..8570 | 0.99 |

## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)

| placement | case | n=1 | n=5 | n=20 |
|---|---|---|---|---|
| a1_b8 | T | 1.00 | 1.00 | 1.00 |
| a1_b8 | TA | 1.00 | 1.00 | 1.00 |
| a4.5_b4.5 | T | 1.00 | 1.00 | 1.00 |
| a4.5_b4.5 | TA | 1.00 | 1.00 | 1.00 |
| a8_b1 | T | 0.92 | 1.00 | 1.00 |
| a8_b1 | TA | 0.94 | 1.00 | 1.00 |

Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay.
