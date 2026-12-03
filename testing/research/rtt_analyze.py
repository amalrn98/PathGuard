#!/usr/bin/env python3
"""Analyse RTT study samples: detection rate of timing tests against a forwarding relay.

For each added relay delay d and window size n, windows of n RTT samples are drawn by bootstrap from
(a) the honest reference (relay path with 0 added delay) and (b) the relay path with delay d.
Each test statistic gets a threshold set at the 99th percentile of honest windows from a calibration
half of the reference; the detection rate is measured on the other half. So every row is a true
positive rate at about a 1% false positive rate, with 95% Wilson intervals.

Caveat stated in the output: bootstrap windows assume samples are exchangeable. Rounds are interleaved
to limit drift, but queueing correlation inside real traffic is not modelled.
usage: rtt_analyze.py INDIR OUTPREFIX
"""
import json, math, os, random, re, sys, statistics as st

def wilson(k, n, z=1.96):
    if n == 0: return (0.0, 0.0)
    p = k / n; d = 1 + z*z/n
    c = (p + z*z/(2*n)) / d; h = z*math.sqrt(p*(1-p)/n + z*z/(4*n*n)) / d
    return (max(0.0, c-h), min(1.0, c+h))

def load(path): return [int(x) for x in open(path).read().split()]
def pct(sorted_xs, q): return sorted_xs[min(len(sorted_xs)-1, int(q*len(sorted_xs)))]

TESTS = {
    "mean":   lambda w: sum(w)/len(w),
    "median": lambda w: st.median(w),
    "min":    lambda w: min(w),
    "p10":    lambda w: pct(sorted(w), 0.10),
}
WINDOWS = [5, 10, 25, 50, 100]
FPR = 0.01
DRAWS = 4000

def main(indir, outprefix):
    rng = random.Random(1)
    samples = {}
    sdir = os.path.join(indir, "samples")
    for f in sorted(os.listdir(sdir)):
        samples[f[:-4]] = load(os.path.join(sdir, f))
    ref = samples["relay_0us"]
    half = len(ref)//2
    cal, ev = ref[:half], ref[half:]
    conds = sorted((int(re.match(r"relay_(\d+)us", k).group(1)), k) for k in samples if k.startswith("relay_"))
    rows = []
    for n in WINDOWS:
        for tname, fn in TESTS.items():
            stats = sorted(fn([rng.choice(cal) for _ in range(n)]) for _ in range(DRAWS))
            thr = pct(stats, 1-FPR)
            fp = sum(fn([rng.choice(ev) for _ in range(n)]) > thr for _ in range(DRAWS))
            for d, key in conds:
                xs = samples[key] if d != 0 else ev
                tp = sum(fn([rng.choice(xs) for _ in range(n)]) > thr for _ in range(DRAWS))
                lo, hi = wilson(tp, DRAWS)
                rows.append(dict(added_rtt_us=d, window=n, test=tname, detect=tp/DRAWS, lo=lo, hi=hi,
                                 honest_fpr=fp/DRAWS, threshold_us=thr))
    summ = {k: dict(n=len(v), median_us=st.median(v), p95_us=pct(sorted(v), .95), sd_us=st.pstdev(v)) for k, v in samples.items()}
    json.dump(dict(summary=summ, rows=rows), open(outprefix + ".json", "w"), indent=1)

    env = open(os.path.join(indir, "environment.txt")).read()
    L = ["# RTT study: detecting a forwarding relay from timing", "", "```", env.strip(), "```", "",
         "Relay = kernel IP forwarder in its own namespace. It changes no bytes. Honest reference = the same relay path with 0 added delay.",
         "Detection rate is the true positive rate at a threshold giving about 1% false positives (measured honest FPR shown). 95% Wilson intervals.", "",
         "Bootstrap windows assume exchangeable samples; rounds are interleaved across conditions to limit drift, but queueing correlation is not modelled.", "",
         "## Sample summary (microseconds)", "", "| condition | n | median | p95 | sd |", "|---|---|---|---|---|"]
    for k, v in summ.items():
        L.append(f"| {k} | {v['n']} | {v['median_us']:.0f} | {v['p95_us']} | {v['sd_us']:.0f} |")
    for tname in TESTS:
        L += ["", f"## Test: {tname} of the window", "", "| added RTT (us) | " + " | ".join(f"n={n}" for n in WINDOWS) + " |", "|---|" + "---|"*len(WINDOWS)]
        for d, _ in conds:
            cells = []
            for n in WINDOWS:
                r = next(x for x in rows if x["added_rtt_us"] == d and x["window"] == n and x["test"] == tname)
                cells.append(f"{100*r['detect']:.1f}% [{100*r['lo']:.0f},{100*r['hi']:.0f}] (fp {100*r['honest_fpr']:.1f}%)")
            L.append(f"| {d} | " + " | ".join(cells) + " |")
    open(outprefix + ".md", "w").write("\n".join(L) + "\n")
    print("\n".join(L))

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
