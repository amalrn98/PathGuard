#!/usr/bin/env python3
"""Analyse the cross-layer study (Experiment 3). Each sample line is "app_us connect_us". The statistic is
the gap g = app - connect. Cases: K kernel forwarder, T TCP-terminating relay, TA relay that delays its
SYN-ACKs to hide the gap. For each placement it reports medians, the single-sample AUC of g against K,
and the detection rate of a median-of-n test whose threshold gives a 1% false-positive rate on K
(bootstrap, fixed seed). usage: crosslayer_analyze.py INDIR OUTPREFIX"""
import json, os, random, re, sys, statistics as st

def load(p):
    out = []
    for l in open(p):
        a = l.split()
        if len(a) == 2:
            out.append((int(a[0]), int(a[1])))
    return out

def auc(pos, neg):
    if not pos or not neg:
        return float("nan")
    neg = sorted(neg); import bisect
    w = 0.0
    for p in pos:
        lo = bisect.bisect_left(neg, p); hi = bisect.bisect_right(neg, p)
        w += lo + 0.5 * (hi - lo)
    return w / (len(pos) * len(neg))

def boot_medians(v, n, reps, rng):
    return [st.median(rng.choices(v, k=n)) for _ in range(reps)]

def main(indir, outprefix):
    rng = random.Random(20261203)
    sd = os.path.join(indir, "samples")
    data = {}
    for f in sorted(os.listdir(sd)):
        m = re.match(r"(K|T|TA)_(a[\d.]+_b[\d.]+)\.txt$", f)
        if m:
            data.setdefault(m.group(2), {})[m.group(1)] = load(os.path.join(sd, f))
    L = ["# Experiment 3: cross-layer RTT gap (application RTT minus TCP connect time)", "", "```",
         open(os.path.join(indir, "environment.txt")).read().strip(), "```", "",
         "a and b are one-way delays (ms) of the sender-relay and relay-receiver links. K: kernel forwarder. "
         "T: TCP-terminating relay. TA: relay that delays its SYN-ACKs by the gap it measured.", "",
         "| placement | case | n | median connect us | median app us | median gap us | gap p5..p95 us | AUC gap vs K |",
         "|---|---|---|---|---|---|---|---|"]
    summary = {}
    for tag in sorted(data, key=lambda t: float(t.split("_")[0][1:])):
        cs = data[tag]; kg = [a - c for a, c in cs.get("K", [])]
        summary[tag] = {}
        for case in ("K", "T", "TA"):
            s = cs.get(case, [])
            if not s:
                continue
            g = sorted(a - c for a, c in s)
            row = dict(n=len(s), connect=st.median(c for _, c in s), app=st.median(a for a, _ in s), gap=st.median(g),
                       p5=g[int(0.05 * (len(g) - 1))], p95=g[int(0.95 * (len(g) - 1))],
                       auc=auc(g, kg) if case != "K" else 0.5)
            power = {}
            if kg and case != "K":
                for n in (1, 5, 20):
                    k_med = sorted(boot_medians(kg, n, 4000, rng)); thr = k_med[int(0.99 * len(k_med))]
                    power[n] = sum(x > thr for x in boot_medians(g, n, 4000, rng)) / 4000
            row["power_at_1pct_fpr"] = power
            summary[tag][case] = row
            L.append(f"| {tag} | {case} | {row['n']} | {row['connect']:.0f} | {row['app']:.0f} | {row['gap']:.0f} | "
                     f"{row['p5']}..{row['p95']} | {row['auc']:.2f} |")
    L += ["", "## Detection rate of a median-of-n gap test at 1% false positives (threshold from K)", "",
          "| placement | case | n=1 | n=5 | n=20 |", "|---|---|---|---|---|"]
    for tag, cs in summary.items():
        for case in ("T", "TA"):
            p = cs.get(case, {}).get("power_at_1pct_fpr", {})
            if p:
                L.append(f"| {tag} | {case} | {p[1]:.2f} | {p[5]:.2f} | {p[20]:.2f} |")
    L += ["", "Bootstrap over pooled samples; samples within a block are not fully independent, so the rates are "
          "optimistic for real networks. The relay opens its upstream TCP connection lazily, after the first "
          "request, so T's gap includes one extra relay-receiver round trip that a pooling relay would not pay."]
    json.dump(summary, open(outprefix + ".json", "w"), indent=1)
    open(outprefix + ".md", "w").write("\n".join(L) + "\n")
    print("\n".join(L))

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
