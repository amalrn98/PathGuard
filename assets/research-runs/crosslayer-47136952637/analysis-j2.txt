# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)

```
jitter_ms=2 block=50 rounds=6 placements='1,8 4.5,4.5 8,1'
date_utc=2026-12-03T15:19:02Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.

| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |
|---|---|---|---|---|---|---|---|
| a1_b8 | K | 300 | 18957 | 21770 | 2388 | -3982..10612 | 0.50 |
| a1_b8 | T | 300 | 2316 | 39336 | 36131 | 28894..43751 | 1.00 |
| a1_b8 | TA | 300 | 38900 | 39251 | 67 | -7513..7926 | 0.36 |
| a4.5_b4.5 | K | 300 | 18292 | 21566 | 2946 | -5888..11879 | 0.50 |
| a4.5_b4.5 | T | 300 | 8901 | 32154 | 22953 | 14683..30730 | 1.00 |
| a4.5_b4.5 | TA | 300 | 32567 | 31780 | -1076 | -8370..7547 | 0.28 |
| a8_b1 | K | 300 | 18800 | 21633 | 2694 | -4605..9967 | 0.50 |
| a8_b1 | T | 300 | 15992 | 26457 | 9980 | 2880..17238 | 0.89 |
| a8_b1 | TA | 300 | 26123 | 26052 | -386 | -7117..8377 | 0.34 |

## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)

| placement | case | n=1 | n=5 | n=20 |
|---|---|---|---|---|
| a1_b8 | T | 1.00 | 1.00 | 1.00 |
| a1_b8 | TA | 0.01 | 0.00 | 0.00 |
| a4.5_b4.5 | T | 0.95 | 1.00 | 1.00 |
| a4.5_b4.5 | TA | 0.00 | 0.00 | 0.00 |
| a8_b1 | T | 0.25 | 0.82 | 1.00 |
| a8_b1 | TA | 0.00 | 0.00 | 0.00 |

Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay.
