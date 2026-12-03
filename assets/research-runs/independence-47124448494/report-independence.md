# Independence study: delay correlation across two paths

```
secs_per_run=45 reps=8 bottleneck=8mbit
2026-12-03T14:15:19Z
Linux runnervm3lb7s 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

Pearson and Spearman correlation of 100 ms binned RTT series from two concurrent probers, one run per row.

| case | rep | bins | Pearson | Spearman | mean RTT us |
|---|---|---|---|---|---|
| D disjoint | 1 | 361 | -0.02 | -0.01 | 30189 |
| D disjoint | 2 | 355 | 0.08 | 0.13 | 31340 |
| D disjoint | 3 | 359 | -0.05 | 0.11 | 30543 |
| D disjoint | 4 | 370 | 0.06 | 0.07 | 29226 |
| D disjoint | 5 | 326 | -0.02 | -0.00 | 34744 |
| D disjoint | 6 | 377 | 0.08 | 0.09 | 28699 |
| D disjoint | 7 | 357 | -0.01 | -0.02 | 31517 |
| D disjoint | 8 | 339 | 0.04 | 0.01 | 32373 |
| N shared node, no shared queue | 1 | 362 | 0.01 | -0.01 | 30570 |
| N shared node, no shared queue | 2 | 354 | -0.00 | 0.07 | 31096 |
| N shared node, no shared queue | 3 | 363 | -0.05 | 0.11 | 30332 |
| N shared node, no shared queue | 4 | 371 | 0.10 | 0.02 | 29130 |
| N shared node, no shared queue | 5 | 325 | -0.02 | 0.10 | 34519 |
| N shared node, no shared queue | 6 | 377 | 0.13 | 0.02 | 29089 |
| N shared node, no shared queue | 7 | 356 | -0.05 | 0.12 | 31764 |
| N shared node, no shared queue | 8 | 336 | 0.08 | 0.07 | 32343 |
| B shared queue | 1 | 385 | 0.99 | 0.44 | 26324 |
| B shared queue | 2 | 394 | 0.99 | 0.33 | 26166 |
| B shared queue | 3 | 377 | 0.99 | 0.28 | 27662 |
| B shared queue | 4 | 391 | 1.00 | 0.43 | 26645 |
| B shared queue | 5 | 367 | 0.99 | 0.38 | 28131 |
| B shared queue | 6 | 395 | 0.99 | 0.34 | 24560 |
| B shared queue | 7 | 381 | 0.98 | 0.43 | 27354 |
| B shared queue | 8 | 367 | 0.99 | 0.37 | 29278 |
| L shared last link | 1 | 390 | 1.00 | 0.41 | 32536 |
| L shared last link | 2 | 385 | 0.94 | 0.16 | 28407 |
| L shared last link | 3 | 377 | 0.99 | 0.26 | 31806 |
| L shared last link | 4 | 381 | 0.99 | 0.33 | 29946 |
| L shared last link | 5 | 369 | 0.99 | 0.38 | 33904 |
| L shared last link | 6 | 390 | 0.99 | 0.24 | 29653 |
| L shared last link | 7 | 381 | 0.98 | 0.41 | 31759 |
| L shared last link | 8 | 348 | 0.99 | 0.35 | 30297 |
| F disjoint, adversary fakes dependence | 1 | 362 | 0.05 | 0.46 | 32667 |
| F disjoint, adversary fakes dependence | 2 | 353 | 0.04 | 0.42 | 33130 |
| F disjoint, adversary fakes dependence | 3 | 358 | -0.04 | 0.52 | 32394 |
| F disjoint, adversary fakes dependence | 4 | 368 | 0.04 | 0.45 | 31137 |
| F disjoint, adversary fakes dependence | 5 | 318 | -0.07 | 0.39 | 35027 |
| F disjoint, adversary fakes dependence | 6 | 375 | 0.07 | 0.47 | 30307 |
| F disjoint, adversary fakes dependence | 7 | 352 | -0.04 | 0.40 | 33175 |
| F disjoint, adversary fakes dependence | 8 | 338 | 0.00 | 0.38 | 34004 |

## Separability (AUC of Pearson r across runs, 0.5 = indistinguishable)

- shared queue vs disjoint: AUC 1.00 (runs: 8 vs 8)
- shared queue vs shared node: AUC 1.00 (runs: 8 vs 8)
- shared node vs disjoint: AUC 0.53 (runs: 8 vs 8)
- shared last link vs disjoint: AUC 1.00 (runs: 8 vs 8)
- faked dependence vs disjoint: AUC 0.39 (runs: 8 vs 8)
- faked dependence vs shared queue: AUC 0.00 (runs: 8 vs 8)

Few runs per case, so AUC values are coarse. Treat them as direction, not as precise estimates.
