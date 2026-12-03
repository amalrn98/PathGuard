#!/usr/bin/env python3
"""TransportSplit diagnostic: false-positive and detection rates from the bench's raw gap samples.

usage: split_analysis.py ROOT [OUT.md]

ROOT holds one directory per profile (or per profile part), each with cells/*/gapstats.csv written by
send_one.sh. Every line has the raw gap samples of one path in probe order, so the decision rule in
src/sender.rs (`transport_split_test`) can be recomputed here for other sample counts, z values and floors,
using the first n samples of each path.

Ground truth by cell:
- direct link, no relay: `split-direct` (no flood) and `flood-*` (receiver under a hello flood). A note is a
  false positive.
- through the test relay, which terminates TCP: `split-relay`, `transparent`, `extra`. A note is correct.
  Only path A goes through the relay; in multi topologies path B is direct and counted as direct.
"""
import csv, math, os, statistics, sys
from collections import defaultdict

COLS = "profile mode topo policy i path ok sent n connect gap spread threshold split gaps connects".split()


def median(v):
    return statistics.median(v)


def decide(gaps, floor, z, n):
    """Mirror of transport_split_test: None when fewer than n samples."""
    if len(gaps) < max(n, 2):
        return None
    g = gaps[:n]
    m = median(g)
    spread = 1.4826 * median([abs(x - m) for x in g])
    thr = max(floor, z * 1.2533 * spread / math.sqrt(n))
    return m >= thr


def wilson(k, n, zz=1.96):
    if n == 0:
        return (0.0, 0.0)
    p = k / n
    d = 1 + zz * zz / n
    c = (p + zz * zz / (2 * n)) / d
    h = zz * math.sqrt(p * (1 - p) / n + zz * zz / (4 * n * n)) / d
    return (max(0.0, c - h), min(1.0, c + h))


def route(mode, topo, path):
    if mode.startswith("split-direct") or mode.startswith("flood"):
        return "direct" + ("-flood" if mode.startswith("flood") else "")
    if mode.startswith("split-relay") or mode in ("transparent", "extra"):
        if path == "A":
            return "relay"
        if topo == "multi":
            return "direct-multiB"
        return None  # multi-shared path B is declared shared but is the direct link; keep it out to avoid confusion
    return None


def main():
    root = sys.argv[1]
    out = sys.argv[2] if len(sys.argv) > 2 else None
    rows = []
    for dirpath, _, files in os.walk(root):
        if "gapstats.csv" in files:
            for r in csv.reader(open(os.path.join(dirpath, "gapstats.csv"))):
                if len(r) != len(COLS):
                    continue
                d = dict(zip(COLS, r))
                d["mode"] = "extra" if os.path.basename(dirpath).startswith("extra_") else d["mode"]
                d["gaps"] = [float(x) for x in d["gaps"].split(";") if x]
                d["split"] = d["split"] == "1"
                d["route"] = route(d["mode"], d["topo"], d["path"])
                if d["route"]:
                    rows.append(d)
    md = ["# TransportSplit analysis from raw gap samples", ""]
    # 1. As shipped: the decision the sender made in each send.
    md += ["## Decision recorded by the sender", "",
           "| profile | group | policy | paths | noted | 95% CI |", "|---|---|---|---|---|---|"]
    g = defaultdict(list)
    for d in rows:
        g[(d["profile"], d["route"], d["policy"])].append(d["split"])
    for k in sorted(g):
        v = g[k]
        lo, hi = wilson(sum(v), len(v))
        md.append(f"| {k[0]} | {k[1]} | {k[2]} | {len(v)} | {100*sum(v)/len(v):.1f}% | [{100*lo:.1f}, {100*hi:.1f}] |")
    # 2. Recomputed for other parameters, on the split stage (16 samples per path).
    md += ["", "## Recomputed on the split stage (first n of 16 samples per path)", "",
           "Columns are profiles; each cell is false positives on the direct link / detection through the relay.", ""]
    stage = [d for d in rows if d["mode"].startswith("split-")]
    profiles = sorted({d["profile"] for d in stage})
    md.append("| n | z | floor ms | " + " | ".join(profiles) + " |")
    md.append("|---|---|---|" + "---|" * len(profiles))
    for n in (3, 6, 8, 10, 12, 16):
        for z in (3.0, 4.0, 5.0):
            for floor in (1.0, 2.0, 5.0):
                cells = []
                for p in profiles:
                    res = {}
                    for rt in ("direct", "relay"):
                        dec = [decide(d["gaps"], floor, z, n) for d in stage if d["profile"] == p and d["route"] == rt]
                        dec = [x for x in dec if x is not None]
                        res[rt] = f"{100*sum(dec)/len(dec):.1f}% (n={len(dec)})" if dec else "-"
                    cells.append(f"{res['direct']} / {res['relay']}")
                md.append(f"| {n} | {z:g} | {floor:g} | " + " | ".join(cells) + " |")
    # 3. Gap and spread summaries.
    md += ["", "## Gap samples", "", "| profile | group | paths | median gap ms | median spread ms (1.4826 MAD) |",
           "|---|---|---|---|---|"]
    s = defaultdict(list)
    for d in rows:
        if len(d["gaps"]) >= 2:
            s[(d["profile"], d["route"])].append(d)
    for k in sorted(s):
        v = s[k]
        meds = [median(d["gaps"]) for d in v]
        sp = [1.4826 * median([abs(x - median(d["gaps"])) for x in d["gaps"]]) for d in v]
        md.append(f"| {k[0]} | {k[1]} | {len(v)} | {median(meds):.2f} | {median(sp):.2f} |")
    text = "\n".join(md) + "\n"
    if out:
        open(out, "w").write(text)
    print(text)


if __name__ == "__main__":
    main()
