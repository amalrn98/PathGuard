# Independence study: delay correlation across two paths

```
secs_per_run=45 reps=8 bottleneck=8mbit
2026-12-03T13:52:49Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

Pearson and Spearman correlation of 100 ms binned RTT series from two concurrent probers, one run per row.

| case | rep | bins | Pearson | Spearman | mean RTT us |
|---|---|---|---|---|---|
| D disjoint | 1 | 364 | 0.05 | 0.04 | 30683 |
| D disjoint | 2 | 353 | 0.00 | 0.01 | 30739 |
| D disjoint | 3 | 361 | -0.06 | -0.01 | 30363 |
| D disjoint | 4 | 368 | 0.04 | 0.02 | 29026 |
| D disjoint | 5 | 326 | -0.04 | -0.03 | 34166 |
| D disjoint | 6 | 376 | 0.09 | 0.10 | 28139 |
| D disjoint | 7 | 356 | -0.05 | 0.04 | 31182 |
| D disjoint | 8 | 339 | 0.02 | 0.09 | 32526 |
| N shared node, no shared queue | 1 | 366 | 0.03 | 0.02 | 30963 |
| N shared node, no shared queue | 2 | 357 | 0.05 | -0.13 | 30878 |
| N shared node, no shared queue | 3 | 363 | -0.05 | 0.01 | 30666 |
| N shared node, no shared queue | 4 | 373 | 0.07 | -0.08 | 28959 |
| N shared node, no shared queue | 5 | 327 | -0.01 | 0.01 | 34921 |
| N shared node, no shared queue | 6 | 374 | 0.11 | 0.04 | 27830 |
| N shared node, no shared queue | 7 | 357 | -0.07 | 0.02 | 31372 |
| N shared node, no shared queue | 8 | 338 | -0.01 | -0.01 | 31359 |
| B shared queue | 1 | 387 | 0.99 | 0.44 | 27898 |
| B shared queue | 2 | 390 | 0.99 | 0.23 | 25004 |
| B shared queue | 3 | 376 | 0.99 | 0.20 | 26087 |
| B shared queue | 4 | 383 | 0.92 | 0.30 | 24271 |
| B shared queue | 5 | 370 | 1.00 | 0.41 | 29810 |
| B shared queue | 6 | 393 | 0.97 | 0.17 | 24009 |
| B shared queue | 7 | 387 | 0.99 | 0.41 | 27370 |
| B shared queue | 8 | 364 | 0.99 | 0.36 | 27087 |

## Separability (AUC of Pearson r across runs, 0.5 = indistinguishable)

- shared queue vs disjoint: AUC 1.00 (runs: 8 vs 8)
- shared queue vs shared node: AUC 1.00 (runs: 8 vs 8)
- shared node vs disjoint: AUC 0.53 (runs: 8 vs 8)

Few runs per case, so AUC values are coarse. Treat them as direction, not as precise estimates.
