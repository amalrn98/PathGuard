# Experiment 2: can delay correlation reveal that two paths share something?

Run 47116806993 on GitHub Actions. Raw timestamped samples and reports are in
`testing/research/results/independence-47116806993/`. Script: `testing/research/independence_study.sh`.
Analysis: `testing/research/independence_analyze.py`. An earlier run (47112999732) recorded no samples because
the probe tool only printed at exit and was stopped early; the tool now streams samples. That run is not used.

## Question

Hypothesis H1 in `02-assumption-map.md` was to replace declared hop lists with *measured* path independence
and use it to gate threshold disclosure. Shared-bottleneck detection already exists in congestion-control
research. The question for security is different: does it reveal a node that sits on both paths, or only a shared queue?

## Setup

Three cases, eight 45-second runs each. Two probers send one request/reply every 5 ms each (one per path) while
independent on/off UDP cross traffic loads each path. Every relay-to-receiver link has an 8 Mbit/s bottleneck
(tbf) behind 5 ms +/- 0.5 ms netem delay.

- D, disjoint: two different forwarding nodes, no element in common.
- N, shared node: one forwarding node on both paths, with separate links and separate queues on each path.
  This is the security-relevant case: one party able to see both paths.
- B, shared queue: both probers use the same path and the same bottleneck.

Statistic: correlation of the two RTT series after averaging into 100 ms bins.

## Result

| case | Pearson r over 8 runs (min to max) | AUC against disjoint |
|---|---|---|
| D disjoint | -0.06 to 0.03 | (reference) |
| N shared node, no shared queue | -0.07 to 0.10 | 0.58 |
| B shared queue | 0.98 to 1.00 | 1.00 |

AUC 0.5 means indistinguishable. With 8 runs per case, 0.58 is within noise of 0.5.

## Reading

1. Delay correlation detects a shared *queue* reliably in this setup.
2. It does not detect a shared *node* that has spare capacity and keeps per-path queues. A shared node looked the same
   as two independent ones.
3. Therefore measured independence cannot support the claim "no single party observes both paths". An adversary who controls
   one well-provisioned router or one autonomous system on both paths is invisible to this test. It can also choose
   not to create a shared queue.
4. H1 as stated is refuted in the sense that matters for security. Measured independence remains useful for performance
   (congestion control already uses it) and as a weak signal that two paths are *not* diverse, but not as evidence that they are.

## Caveats

- Case B shares the whole path, not one link of otherwise different paths, so 0.98 to 1.00 overstates what a single shared
  link would give. The relevant finding, that case N looks like case D, is not affected by this.
- A node that is a bottleneck on both paths would correlate. The negative result is about a node that does not need to be one.
- Synthetic cross traffic on one host. Real paths add route changes and heavy-tailed queueing.

## Consequence

Threshold sharing across paths can only rest on an *assumed* or *externally attested* bound on how many paths one adversary
controls, not on an endpoint measurement of independence. This matches how the multipath secret-sharing literature treats it.

## Session 2 extension: shared last link and faked dependence (run 47124448494)

Commit 05d0c59, same probers and cross traffic, five cases with 8 runs each. Raw data:
`testing/research/results/independence-47124448494/`. Run 47120282798 (`results/independence-47120282798/`) is a
straight replicate of the first study and gave shared node vs disjoint AUC 0.53.

New cases:
- **L, shared last link**: separate first hops (S-MA-X and S-MB-X), one shared X-to-R bottleneck link. One cross-traffic source.
- **F, faked dependence**: topology D (disjoint), but one adversary controlling both MA and MB applies the same random delay step
  (0 to 4 ms, every 0.2 to 0.8 s) to both bottleneck links at once.

AUC across runs (0.5 = indistinguishable, 8 runs per case):

| comparison | Pearson | Spearman |
|---|---|---|
| shared queue (B) vs disjoint (D) | 1.00 | 1.00 |
| shared node (N) vs disjoint (D) | 0.53 | 0.61 |
| shared last link (L) vs disjoint (D) | 1.00 | 1.00 |
| faked dependence (F) vs disjoint (D) | 0.39 | 1.00 |
| faked dependence (F) vs shared queue (B), F higher | 0.00 | 0.81 |

Reading:
1. Sharing only one link is enough to be detected when that link is the bottleneck: case L looks like case B (Pearson 0.94 to
   1.00). The test detects shared queues wherever they sit on the path.
2. The shared-node blind spot replicates for the third time (AUC 0.53 Pearson, 0.61 Spearman).
3. **An adversary on two disjoint paths can make them look dependent.** With delay steps of at most 4 ms, Spearman rank
   correlation of F (0.38 to 0.52) is above every disjoint run (at most 0.13) and overlaps the real shared-queue runs (0.28 to 0.44).
   Pearson did not respond at this amplitude (about 0), because large queueing swings from independent cross traffic dominate it.
   A larger step would very probably move Pearson too; that was not run.
4. Together with case N: an adversary can push the measured independence of two paths in **either direction** at low cost.
   Separate queues at a shared node make dependent paths look independent (no effort needed). Correlated delay on disjoint paths
   makes independent paths look dependent (needs control of, or a common clock on, both paths). The second attack does not
   breach confidentiality; it is denial of service against a sender that refuses to use paths it believes are shared.

Consequence for C1 statement S6: measured path independence detects shared queues in a benign network, but against an
adversary it is evidence of nothing in either direction. Disjointness stays an assumption.

Limits: 8 runs per case; one cross-traffic model; netem changes are applied through `tc qdisc change`, which takes a few
milliseconds, so the two paths' steps are not perfectly simultaneous; Spearman was computed but thresholds were not
calibrated for it in advance, so the Spearman column is exploratory.
