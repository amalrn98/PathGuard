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
