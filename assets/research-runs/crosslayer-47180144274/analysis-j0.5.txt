# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)

```
jitter_ms=0.5 block=50 rounds=6 placements='1,8 4.5,4.5 8,1'
date_utc=2026-12-03T19:00:53Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.

| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |
|---|---|---|---|---|---|---|---|
| a1_b8 | K | 300 | 18002 | 18972 | 961 | -1389..3119 | 0.50 |
| a1_b8 | T | 300 | 2079 | 35252 | 33210 | 31341..35230 | 1.00 |
| a1_b8 | TA | 300 | 35274 | 35303 | 108 | -1876..2189 | 0.33 |
| a4.5_b4.5 | K | 300 | 18120 | 18844 | 628 | -1163..3128 | 0.50 |
| a4.5_b4.5 | T | 300 | 9074 | 28324 | 19204 | 17155..21329 | 1.00 |
| a4.5_b4.5 | TA | 300 | 28149 | 28298 | 54 | -1992..2021 | 0.35 |
| a8_b1 | K | 300 | 18037 | 18832 | 732 | -1581..3096 | 0.50 |
| a8_b1 | T | 300 | 16087 | 21277 | 5156 | 2948..7107 | 0.99 |
| a8_b1 | TA | 300 | 21220 | 21420 | 253 | -1999..1842 | 0.36 |

## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)

| placement | case | n=1 | n=5 | n=20 |
|---|---|---|---|---|
| a1_b8 | T | 1.00 | 1.00 | 1.00 |
| a1_b8 | TA | 0.00 | 0.00 | 0.00 |
| a4.5_b4.5 | T | 1.00 | 1.00 | 1.00 |
| a4.5_b4.5 | TA | 0.00 | 0.00 | 0.00 |
| a8_b1 | T | 0.84 | 1.00 | 1.00 |
| a8_b1 | TA | 0.00 | 0.00 | 0.00 |

Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay.
