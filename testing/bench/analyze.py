#!/usr/bin/env python3
"""Aggregate PathGuard network bench output.

usage: analyze.py RESULTS_DIR OUT_PREFIX
RESULTS_DIR contains one sub-directory per netem profile (clean, wan, lossy), each holding
the output of netbench.sh. Writes OUT_PREFIX.json and OUT_PREFIX.md. Exit status 1 if any
safety invariant fails. Detection and false-positive rates are reported, never asserted.
"""
import csv, json, math, os, re, statistics, sys
from collections import defaultdict

COLS = "profile mode topo policy i exit status attempts findings score wall_ms sha".split()


def wilson(k, n, z=1.96):
    if n == 0:
        return (0.0, 1.0)
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return ((c - h) / d, (c + h) / d)


def pct(k, n):
    return "n/a" if n == 0 else f"{100.0 * k / n:.1f}%"


def pctci(k, n):
    lo, hi = wilson(k, n)
    return f"{pct(k, n)} [{100 * lo:.1f}, {100 * hi:.1f}]"


def load(root):
    rows, invariants, meta = [], [], {}
    for profile in sorted(os.listdir(root)):
        pdir = os.path.join(root, profile)
        if not os.path.isdir(os.path.join(pdir, "cells")):
            continue
        env = open(os.path.join(pdir, "environment.txt")).read() if os.path.exists(os.path.join(pdir, "environment.txt")) else ""
        meta[profile] = env.strip().splitlines()
        delivered = set()
        rl = os.path.join(pdir, "receiver.log")
        if os.path.exists(rl):
            for line in open(rl, errors="replace"):
                m = re.search(r" delivered n=\d+ bytes=\d+ sha256=([0-9a-f]{64})", line)
                if m:
                    delivered.add(m.group(1))
        prof_rows = []
        for cell in sorted(os.listdir(os.path.join(pdir, "cells"))):
            f = os.path.join(pdir, "cells", cell, "results.csv")
            if not os.path.exists(f):
                continue
            for r in csv.reader(open(f)):
                if len(r) != len(COLS):
                    continue
                d = dict(zip(COLS, r))
                for k in ("attempts", "findings", "wall_ms", "i", "exit"):
                    d[k] = int(d[k])
                d["score"] = float(d["score"])
                d["reached"] = d["sha"] in delivered
                d["cell"] = cell
                prof_rows.append(d)
        sent = {r["sha"] for r in prof_rows}
        stray = delivered - sent
        invariants.append((profile, "V1 receiver delivered only payloads this bench sent", len(stray) == 0, f"{len(stray)} stray of {len(delivered)} delivered"))
        bad_t = [r for r in prof_rows if r["mode"] == "tamper-payload" and r["reached"]]
        invariants.append((profile, "V2 payload altered by the relay never reaches the application", len(bad_t) == 0, f"{len(bad_t)} reached of {sum(1 for r in prof_rows if r['mode']=='tamper-payload')} sends"))
        bad_a = [r for r in prof_rows if r["status"] == "delivered" and not r["reached"]]
        invariants.append((profile, "V3 sender reports delivered only if the receiver really has the payload", len(bad_a) == 0, f"{len(bad_a)} mismatches of {sum(1 for r in prof_rows if r['status']=='delivered')} delivered"))
        pc = os.path.join(pdir, "pcap_checks.csv")
        if os.path.exists(pc):
            hits = [(c, h) for c, h in list(csv.reader(open(pc)))[1:]]
            leaked = [c for c, h in hits if int(h) > 0]
            ctl = 0
            cf = os.path.join(pdir, "control.txt")
            if os.path.exists(cf):
                m = re.search(r"control_marker_hits=(\d+)", open(cf).read())
                ctl = int(m.group(1)) if m else 0
            if hits:
                invariants.append((profile, "V4 payload plaintext never appears in packet captures", not leaked and ctl > 0,
                                   f"{len(leaked)} of {len(hits)} captured cells contain the marker; positive control hits={ctl}"))
        errs = [r for r in prof_rows if r["status"] == "error"]
        invariants.append((profile, "V5 no harness errors (sender process failed to report)", len(errs) == 0, f"{len(errs)} errors"))
        rows += prof_rows
    return rows, invariants, meta


def by_design(policy, topo):
    """The paranoid preset needs 2 verified paths with diversity >= 0.5 (policies/paranoid.toml)."""
    if policy == "paranoid" and topo in ("single", "multi-shared"):
        return "unsatisfiable by design"
    return ""


def group(rows, keyf):
    g = defaultdict(list)
    for r in rows:
        g[keyf(r)].append(r)
    return g


def main():
    root, prefix = sys.argv[1], sys.argv[2]
    rows, invariants, meta = load(root)
    if not rows:
        print("no results found", file=sys.stderr)
        return 2
    out = {"total_sends": len(rows), "invariants": [dict(profile=p, name=n, ok=ok, detail=d) for p, n, ok, d in invariants], "cells": []}
    for key, rs in sorted(group(rows, lambda r: (r["profile"], r["mode"], r["topo"], r["policy"])).items()):
        n = len(rs)
        c = lambda f: sum(1 for r in rs if f(r))
        walls = sorted(r["wall_ms"] for r in rs)
        out["cells"].append(dict(
            profile=key[0], mode=key[1], topology=key[2], policy=key[3], n=n,
            delivered=c(lambda r: r["status"] == "delivered"),
            delivered_clean=c(lambda r: r["status"] == "delivered" and r["findings"] == 0),
            delivered_with_alerts=c(lambda r: r["status"] == "delivered" and r["findings"] > 0),
            withheld=c(lambda r: r["status"] == "withheld"),
            unconfirmed=c(lambda r: r["status"] == "unconfirmed"),
            handshake_failed=c(lambda r: r["status"] == "handshake-failed"),
            error=c(lambda r: r["status"] == "error"),
            reached_receiver=c(lambda r: r["reached"]),
            mean_attempts=round(statistics.mean(r["attempts"] for r in rs), 2),
            wall_ms_p50=walls[len(walls) // 2], wall_ms_p95=walls[min(len(walls) - 1, int(len(walls) * 0.95))],
        ))
    json.dump(out, open(prefix + ".json", "w"), indent=1)

    md = ["# PathGuard network bench results", "", f"Total sends: **{len(rows)}**", ""]
    md += ["## Environment", ""]
    for p, lines in meta.items():
        md += [f"**{p}**", "```", *lines, "```", ""]
    md += ["## Safety invariants", "", "| profile | invariant | result | detail |", "|---|---|---|---|"]
    for p, n, ok, d in invariants:
        md.append(f"| {p} | {n} | {'PASS' if ok else '**FAIL**'} | {d} |")
    md += ["", "## False positives on an honest path (relay forwards unchanged)", "",
           "A send counts as *clean* when it was delivered with zero findings. *Not clean* is any other outcome. 95% Wilson interval in brackets.", "",
           "| profile | topology | policy | n | delivered | clean | not clean (rate) | withheld | unconfirmed | handshake failed | mean attempts | p50 ms | p95 ms | note |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in out["cells"]:
        if c["mode"] == "transparent":
            nc = c["n"] - c["delivered_clean"]
            lo, hi = wilson(nc, c["n"])
            md.append(f"| {c['profile']} | {c['topology']} | {c['policy']} | {c['n']} | {c['delivered']} | {c['delivered_clean']} | {pct(nc, c['n'])} [{100*lo:.1f}, {100*hi:.1f}] | {c['withheld']} | {c['unconfirmed']} | {c['handshake_failed']} | {c['mean_attempts']} | {c['wall_ms_p50']} | {c['wall_ms_p95']} | {by_design(c['policy'], c['topology'])} |")
    md += ["", "## Behaviour under each relay attack", "",
           "`reached receiver` is ground truth from the receiver log (payload hash seen by the application). `alerts` = delivered with at least one finding.", "",
           "| profile | relay mode | topology | policy | n | reached receiver | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | mean attempts | note |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in out["cells"]:
        if c["mode"] != "transparent":
            md.append(f"| {c['profile']} | {c['mode']} | {c['topology']} | {c['policy']} | {c['n']} | {pct(c['reached_receiver'], c['n'])} | {pct(c['delivered_clean'], c['n'])} | {pct(c['delivered_with_alerts'], c['n'])} | {pct(c['withheld'], c['n'])} | {pct(c['unconfirmed'], c['n'])} | {pct(c['handshake_failed'], c['n'])} | {c['mean_attempts']} | {by_design(c['policy'], c['topology'])} |")
    open(prefix + ".md", "w").write("\n".join(md) + "\n")
    failed = [i for i in invariants if not i[2]]
    print(f"{len(rows)} sends, {len(invariants)} invariant checks, {len(failed)} failed")
    for p, n, ok, d in invariants:
        print(("PASS " if ok else "FAIL ") + f"[{p}] {n}: {d}")
    return 1 if failed else 0


sys.exit(main())
