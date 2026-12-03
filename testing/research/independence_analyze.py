#!/usr/bin/env python3
"""Analyse the independence study. For each run, RTTs of the two probers are averaged in 100 ms bins and
the Pearson and Spearman correlation of the two binned series is computed. Cases: D disjoint, N shared
node without shared queue, B shared queue, L shared last link, F disjoint paths
with adversary-injected common delay steps. usage: independence_analyze.py INDIR OUTPREFIX"""
import json, math, os, re, sys, statistics as st

def load(p):
    rows = []
    for l in open(p):
        a = l.split()
        if len(a) == 2: rows.append((int(a[0]), int(a[1])))
    return rows

def bins(rows, w=100_000):
    d = {}
    for t, r in rows: d.setdefault(t // w, []).append(r)
    return {k: sum(v)/len(v) for k, v in d.items()}

def pearson(x, y):
    mx, my = sum(x)/len(x), sum(y)/len(y)
    sxx = sum((a-mx)**2 for a in x); syy = sum((b-my)**2 for b in y)
    return sum((a-mx)*(b-my) for a, b in zip(x, y)) / math.sqrt(sxx*syy) if sxx > 0 and syy > 0 else float("nan")

def ranks(v):
    o = sorted(range(len(v)), key=lambda i: v[i]); r = [0.0]*len(v); i = 0
    while i < len(o):
        j = i
        while j+1 < len(o) and v[o[j+1]] == v[o[i]]: j += 1
        for k in range(i, j+1): r[o[k]] = (i+j)/2
        i = j+1
    return r

def auc(pos, neg):
    if not pos or not neg: return float("nan")
    w = sum((p > n) + 0.5*(p == n) for p in pos for n in neg)
    return w / (len(pos)*len(neg))

def main(indir, outprefix):
    runs = {}
    sd = os.path.join(indir, "samples")
    for f in sorted(os.listdir(sd)):
        m = re.match(r"([DNBLF])_rep(\d+)_p1\.txt", f)
        if not m: continue
        c, rep = m.group(1), int(m.group(2))
        a, b = bins(load(os.path.join(sd, f))), bins(load(os.path.join(sd, f.replace("_p1", "_p2"))))
        ks = sorted(set(a) & set(b))
        if len(ks) < 50: continue
        x, y = [a[k] for k in ks], [b[k] for k in ks]
        runs.setdefault(c, []).append(dict(rep=rep, bins=len(ks), pearson=pearson(x, y), spearman=pearson(ranks(x), ranks(y)),
                                           mean_rtt_us=(st.mean(x)+st.mean(y))/2, sd_us=(st.pstdev(x)+st.pstdev(y))/2))
    names = {"D": "disjoint", "N": "shared node, no shared queue", "B": "shared queue", "L": "shared last link",
             "F": "disjoint, adversary fakes dependence"}
    L = ["# Independence study: delay correlation across two paths", "", "```", open(os.path.join(indir, "environment.txt")).read().strip(), "```", "",
         "Pearson and Spearman correlation of 100 ms binned RTT series from two concurrent probers, one run per row.", "",
         "| case | rep | bins | Pearson | Spearman | mean RTT us |", "|---|---|---|---|---|---|"]
    for c in "DNBLF":
        for r in runs.get(c, []):
            L.append(f"| {c} {names[c]} | {r['rep']} | {r['bins']} | {r['pearson']:.2f} | {r['spearman']:.2f} | {r['mean_rtt_us']:.0f} |")
    L += ["", "## Separability (AUC of Pearson r across runs, 0.5 = indistinguishable)", ""]
    val = {c: [r["pearson"] for r in runs.get(c, [])] for c in "DNBLF"}
    summary = {}
    for a, b, lab in [("B", "D", "shared queue vs disjoint"), ("B", "N", "shared queue vs shared node"), ("N", "D", "shared node vs disjoint"),
                      ("L", "D", "shared last link vs disjoint"), ("F", "D", "faked dependence vs disjoint"),
                      ("F", "B", "faked dependence vs shared queue")]:
        summary[lab] = auc(val[a], val[b])
        L.append(f"- {lab}: AUC {summary[lab]:.2f} (runs: {len(val[a])} vs {len(val[b])})")
    L += ["", "Few runs per case, so AUC values are coarse. Treat them as direction, not as precise estimates."]
    json.dump(dict(runs=runs, auc=summary), open(outprefix + ".json", "w"), indent=1)
    open(outprefix + ".md", "w").write("\n".join(L) + "\n"); print("\n".join(L))

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
