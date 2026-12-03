# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)

```
jitter_ms=2 block=50 rounds=6 placements='1,8 4.5,4.5 8,1'
date_utc=2026-12-03T14:21:47Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.

| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |
|---|---|---|---|---|---|---|---|
| a1_b8 | K | 300 | 19008 | 21528 | 2493 | -4982..9962 | 0.50 |
| a1_b8 | T | 300 | 2610 | 38873 | 35947 | 28442..43557 | 1.00 |
| a1_b8 | TA | 300 | 38128 | 39372 | 859 | -7655..9177 | 0.41 |
| a4.5_b4.5 | K | 300 | 17822 | 21421 | 4047 | -4558..11987 | 0.50 |
| a4.5_b4.5 | T | 300 | 8998 | 31948 | 23168 | 14690..31677 | 1.00 |
| a4.5_b4.5 | TA | 300 | 32136 | 31798 | -56 | -8299..8057 | 0.30 |
| a8_b1 | K | 300 | 18549 | 21856 | 3360 | -4218..10865 | 0.50 |
| a8_b1 | T | 300 | 16004 | 26553 | 10504 | 2551..18650 | 0.86 |
| a8_b1 | TA | 300 | 26472 | 26307 | -432 | -7511..7157 | 0.29 |

## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)

| placement | case | n=1 | n=5 | n=20 |
|---|---|---|---|---|
| a1_b8 | T | 1.00 | 1.00 | 1.00 |
| a1_b8 | TA | 0.00 | 0.00 | 0.00 |
| a4.5_b4.5 | T | 0.95 | 1.00 | 1.00 |
| a4.5_b4.5 | TA | 0.00 | 0.00 | 0.00 |
| a8_b1 | T | 0.26 | 0.71 | 1.00 |
| a8_b1 | TA | 0.00 | 0.00 | 0.00 |

Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay.
