# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)

```
jitter_ms=2 block=50 rounds=6 placements='1,8 4.5,4.5 8,1'
date_utc=2026-12-03T19:01:01Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.

| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |
|---|---|---|---|---|---|---|---|
| a1_b8 | K | 300 | 18892 | 22038 | 2908 | -5140..11034 | 0.50 |
| a1_b8 | T | 300 | 2756 | 39116 | 36193 | 28667..43551 | 1.00 |
| a1_b8 | TA | 300 | 38294 | 39078 | 587 | -7291..8287 | 0.36 |
| a4.5_b4.5 | K | 300 | 17612 | 21472 | 3840 | -4715..11494 | 0.50 |
| a4.5_b4.5 | T | 300 | 8900 | 31498 | 22394 | 13707..31910 | 0.99 |
| a4.5_b4.5 | TA | 300 | 31662 | 31888 | 111 | -7879..8913 | 0.32 |
| a8_b1 | K | 300 | 19082 | 21724 | 2434 | -4792..11018 | 0.50 |
| a8_b1 | T | 300 | 16302 | 25880 | 9244 | 2022..17736 | 0.85 |
| a8_b1 | TA | 300 | 24851 | 25443 | 651 | -7051..9392 | 0.38 |

## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)

| placement | case | n=1 | n=5 | n=20 |
|---|---|---|---|---|
| a1_b8 | T | 1.00 | 1.00 | 1.00 |
| a1_b8 | TA | 0.00 | 0.00 | 0.00 |
| a4.5_b4.5 | T | 0.79 | 1.00 | 1.00 |
| a4.5_b4.5 | TA | 0.00 | 0.00 | 0.00 |
| a8_b1 | T | 0.20 | 0.58 | 1.00 |
| a8_b1 | TA | 0.00 | 0.00 | 0.00 |

Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay.
