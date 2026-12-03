# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)

```
jitter_ms=2 block=50 rounds=6 placements='1,8 4.5,4.5 8,1'
date_utc=2026-12-03T14:15:08Z
Linux runnervm3lb7s 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.

| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |
|---|---|---|---|---|---|---|---|
| a1_b8 | K | 300 | 19146 | 21774 | 2608 | -5754..9624 | 0.50 |
| a1_b8 | T | 300 | 2598 | 40097 | 36830 | 29238..44211 | 1.00 |
| a1_b8 | TA | 300 | 2520 | 39498 | 36594 | 28837..44319 | 1.00 |
| a4.5_b4.5 | K | 300 | 18274 | 21386 | 2900 | -5515..11539 | 0.50 |
| a4.5_b4.5 | T | 300 | 9065 | 32042 | 23200 | 14672..30998 | 1.00 |
| a4.5_b4.5 | TA | 300 | 9076 | 32198 | 23183 | 14728..32368 | 1.00 |
| a8_b1 | K | 300 | 19069 | 21255 | 1980 | -4850..10168 | 0.50 |
| a8_b1 | T | 300 | 15614 | 26293 | 10476 | 2544..17809 | 0.89 |
| a8_b1 | TA | 300 | 15900 | 26537 | 10432 | 2577..17124 | 0.90 |

## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)

| placement | case | n=1 | n=5 | n=20 |
|---|---|---|---|---|
| a1_b8 | T | 1.00 | 1.00 | 1.00 |
| a1_b8 | TA | 1.00 | 1.00 | 1.00 |
| a4.5_b4.5 | T | 0.92 | 1.00 | 1.00 |
| a4.5_b4.5 | TA | 0.92 | 1.00 | 1.00 |
| a8_b1 | T | 0.24 | 0.80 | 1.00 |
| a8_b1 | TA | 0.28 | 0.84 | 1.00 |

Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay.
