# Independence study: delay correlation across two paths

```
secs_per_run=45 reps=8 bottleneck=8mbit
2026-12-03T13:33:16Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

Pearson and Spearman correlation of 100 ms binned RTT series from two concurrent probers, one run per row.

| case | rep | bins | Pearson | Spearman | mean RTT us |
|---|---|---|---|---|---|
| D disjoint | 1 | 364 | 0.01 | 0.06 | 30460 |
| D disjoint | 2 | 353 | 0.02 | -0.02 | 30758 |
| D disjoint | 3 | 361 | -0.04 | -0.01 | 30616 |
| D disjoint | 4 | 369 | -0.00 | 0.08 | 28826 |
| D disjoint | 5 | 327 | -0.03 | 0.12 | 34413 |
| D disjoint | 6 | 376 | 0.03 | 0.11 | 27857 |
| D disjoint | 7 | 358 | -0.06 | -0.01 | 31407 |
| D disjoint | 8 | 340 | 0.01 | -0.09 | 32087 |
| N shared node, no shared queue | 1 | 366 | 0.06 | 0.05 | 30960 |
| N shared node, no shared queue | 2 | 351 | -0.00 | 0.02 | 30266 |
| N shared node, no shared queue | 3 | 362 | -0.07 | 0.11 | 30127 |
| N shared node, no shared queue | 4 | 373 | 0.10 | -0.03 | 29257 |
| N shared node, no shared queue | 5 | 325 | -0.04 | 0.02 | 34279 |
| N shared node, no shared queue | 6 | 376 | 0.06 | 0.01 | 28272 |
| N shared node, no shared queue | 7 | 354 | -0.05 | 0.01 | 31310 |
| N shared node, no shared queue | 8 | 338 | 0.06 | 0.01 | 32448 |
| B shared queue | 1 | 387 | 0.98 | 0.42 | 27879 |
| B shared queue | 2 | 393 | 0.99 | 0.22 | 25130 |
| B shared queue | 3 | 377 | 0.99 | 0.31 | 26531 |
| B shared queue | 4 | 394 | 0.99 | 0.40 | 27188 |
| B shared queue | 5 | 369 | 0.99 | 0.28 | 28543 |
| B shared queue | 6 | 396 | 1.00 | 0.25 | 25373 |
| B shared queue | 7 | 382 | 0.98 | 0.37 | 26336 |
| B shared queue | 8 | 365 | 0.99 | 0.35 | 26995 |

## Separability (AUC of Pearson r across runs, 0.5 = indistinguishable)

- shared queue vs disjoint: AUC 1.00 (runs: 8 vs 8)
- shared queue vs shared node: AUC 1.00 (runs: 8 vs 8)
- shared node vs disjoint: AUC 0.58 (runs: 8 vs 8)

Few runs per case, so AUC values are coarse. Treat them as direction, not as precise estimates.
