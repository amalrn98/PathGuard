# Independence study: delay correlation across two paths

```
secs_per_run=45 reps=8 bottleneck=8mbit
2026-12-03T13:11:23Z
Linux runnervm3lb7s 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
pathguard 0.1.0
```

Pearson and Spearman correlation of 100 ms binned RTT series from two concurrent probers, one run per row.

| case | rep | bins | Pearson | Spearman | mean RTT us |
|---|---|---|---|---|---|

## Separability (AUC of Pearson r across runs, 0.5 = indistinguishable)

- shared queue vs disjoint: AUC nan (runs: 0 vs 0)
- shared queue vs shared node: AUC nan (runs: 0 vs 0)
- shared node vs disjoint: AUC nan (runs: 0 vs 0)

Few runs per case, so AUC values are coarse. Treat them as direction, not as precise estimates.
