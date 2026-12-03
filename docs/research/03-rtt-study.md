# Experiment 1: how small a relay delay can timing detect?

Run 47110662166 on GitHub Actions (ubuntu-latest). The commit and kernel are recorded in each `environment.txt`.
Raw samples, reports and console logs are in `assets/research-runs/rtt-study-47110662166/`.
Script: `testing/research/rtt_study.sh`. Analysis: `testing/research/rtt_analyze.py`.

## Question

Statement S2 in `02-assumption-map.md` says detecting a delay-adding relay is a statistical problem with
a hard limit. This experiment measures where that limit falls for a relay that is a kernel IP forwarder
(it changes no bytes and does no user-space work), at three jitter levels.

## Setup

- Three network namespaces: sender, forwarder, receiver. The relay path crosses two veth links. A direct link exists for reference.
- Base one-way delay 5 ms per link. netem normal-distributed jitter of 0.2, 1 and 3 ms per egress queue.
  Measured RTT standard deviation on the honest path: about 0.5, 1.6 and 4.8 ms.
- Added relay RTT swept over 0, 50, 100, 250, 500, 1000, 2000 and 5000 microseconds by raising the forwarder's egress delay.
- Each sample is one request/reply exchange on a fresh TCP connection (the timer starts after connect). There are 1000 samples per
  condition, collected in 10 interleaved rounds of 100 so slow drift affects all conditions equally.
- The honest reference is the relay path with 0 added delay. Thresholds are set on one half of that reference at about 1% false
  positives and evaluated on the other half. Windows of 5 to 100 samples are drawn by bootstrap. Four window statistics are tested:
  mean, median, minimum and 10th percentile.

## Result

Smallest added RTT, in microseconds, with detection of at least 90% at about 1% false positives. "none" means no tested delay reached 90%.

| jitter (RTT sd) | statistic | 10 probes | 50 probes | 100 probes |
|---|---|---|---|---|
| 0.2 ms (0.5 ms) | mean | 1000 | 500 | 500 |
| 0.2 ms | min | 1000 | 1000 | 1000 |
| 1 ms (1.6 ms) | mean | 2000 | 2000 | 1000 |
| 1 ms | min | 5000 | 5000 | 2000 |
| 3 ms (4.8 ms) | mean | none | 5000 | 2000 |
| 3 ms | min | none | none | none |

Full tables with confidence intervals are in the `report-j*.md` files.

## Reading

1. A forwarder that adds 50 to 100 microseconds, roughly what an in-path device in the same facility adds, is not detectable at
   any jitter level tested with 100 probes. At 1 ms jitter and 100 probes, 100 microseconds is detected about 2% of the time against a 1% false positive rate.
2. Detection scales as predicted: the required delay is proportional to jitter and inversely proportional to the square root of the number of probes.
   For a Gaussian mean test the probes needed are about ((z_alpha + z_beta) * sigma / d)^2. With alpha = 1%, beta = 10%, sigma = 1.6 ms and
   d = 100 microseconds that is about 3,300 probes, and about 13,000 for d = 50 microseconds. This is a back-of-envelope figure under a Gaussian assumption, not a measured one.
3. The minimum-RTT statistic, which is robust to queueing, did worse than the mean here. That is a property of the jitter model: netem draws
   symmetric noise, so the minimum discards information. On real paths with heavy-tailed queueing the order may reverse. This experiment does
   not settle it.
4. Real timing is correlated across samples (shared queues, route changes). The bootstrap assumes it is not. Performance on real paths
   should be expected to be worse than these numbers.

## What this does and does not show

It supports S2 in one controlled setting: against a relay that adds well under a millisecond, endpoint timing has essentially no power at
practical probe counts. It says nothing about relays that add several milliseconds or a geographic detour. ICRP reports clean separation
for such a detour on real Internet paths, and this result is consistent with that.

Limits: one machine class, synthetic jitter, added delay split evenly between directions, and 1000 samples per condition. The condition
medians therefore have a standard error of roughly 50 to 150 microseconds at the jitter levels tested. Rows for added delay at or below
250 microseconds are not reliably ordered, and the non-monotone 50 versus 100 microsecond rows at 1 ms jitter reflect that.
Not tested: heavy-tailed cross-traffic, wireless links, NAT or VPN, and an adversary who adapts to the test.

## Consequence for PathGuard

The existing `max_rtt_zscore` check on a few probes per path cannot detect a transparent forwarder. Timing evidence is meaningful only for
relays and detours that add about the path's own jitter or more, and then only with a trusted baseline (S3). The current implementation
sends too few probes per path for any of the detection rates above and does not maintain a baseline. The documentation should say so,
and the policy names should not imply otherwise.

## Side finding

An earlier local run showed that the user-space test relay used for the tamper experiments adds about 2 ms by itself, even with no configured delay. Found on 2026-12-04: the relay's accept loop polled every 2 ms, which accounts for much of this; with a blocking accept the relay adds about 0.15 ms on loopback (the receiver had the same poll; both fixed). This experiment used a kernel forwarder, so the polling does not affect it. Frames were sent as two TCP segments until PR #37, which shifts every application RTT up by about the expected maximum of two jitter draws per direction, with and without the forwarder alike.
It is therefore easy to detect by timing and is not a model of a strong transparent relay. Results from that relay should not be read as
evidence about timing detection of real forwarders.

## Session 2 extension: heavy-tailed jitter and a replicate (run 47124448465)

Same script with a `DIST` setting, run for normal and Pareto netem jitter at each level (commit 05d0c59, `rtt --connect`
added but not used here). Raw data: `assets/research-runs/rtt-study-47124448465/`. The normal legs are a replicate of
run 47110662166.

Smallest added RTT (microseconds) detected at 90% or more at about 1% false positives:

| jitter | distribution | RTT sd at 0 added | statistic | 10 probes | 50 probes | 100 probes |
|---|---|---|---|---|---|---|
| 0.2 ms | normal | 515 | mean | 1000 | 500 | 500 |
| 0.2 ms | normal | | min | 1000 | 1000 | 1000 |
| 0.2 ms | Pareto | 465 | mean | 1000 | 1000 | 1000 |
| 0.2 ms | Pareto | | min | 2000 | 1000 | 1000 |
| 1 ms | normal | 1569 | mean | 5000 | 2000 | 1000 |
| 1 ms | normal | | min | 5000 | 5000 | 5000 |
| 1 ms | Pareto | 1714 | mean | 2000 | 1000 | 1000 |
| 1 ms | Pareto | | min | 2000 | 2000 | 1000 |
| 3 ms | normal | 4793 | mean | none | 5000 | 5000 |
| 3 ms | normal | | min | none | none | none |
| 3 ms | Pareto | 5641 | mean | none | 5000 | 5000 |
| 3 ms | Pareto | | min | none | 5000 | 2000 |

Reading:
1. The main result replicates: nothing at or below 250 microseconds reaches 90% in any of the six legs.
2. Under heavy-tailed jitter the minimum statistic gains ground, as point 3 above predicted: at 1 ms it needs 1 to 2 ms
   instead of 5 ms, and at 3 ms it is the only statistic that reaches 2 ms with 100 probes. Under normal jitter the mean stays
   better. Which statistic to use depends on the path's delay distribution, which an endpoint has to estimate.
3. The replicate's normal 1 ms mean row (5000 at 10 probes) is worse than run 47110662166 (2000). With 1000 samples per
   condition, thresholds near the 90% line move by one grid step between runs; read the grid as order of magnitude.
4. Calibration is not exact. The 1% threshold comes from one half of the honest samples and is checked on the other half.
   For the mean and min rows in the table, the measured false positive rate on that held-out half reached 4.0% (1 ms Pareto,
   mean, 100 probes) and 6.9% (3 ms normal, min, 100 probes, where ties make the threshold coarse); the p10 statistic, not
   tabled, reached 12% at 0.2 ms normal. Cells with a measured false positive rate above 1% overstate detection a little.
   With 1000 honest samples split in two, thresholds for large windows rest on few independent values; a larger honest
   sample is needed before quoting single cells.
