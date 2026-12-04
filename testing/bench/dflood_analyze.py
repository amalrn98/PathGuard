#!/usr/bin/env python3
"""Summarise a dflood.sh run: delivery per variant and sender, flood counters, receiver stats."""
import csv, re, sys
from pathlib import Path

out = Path(sys.argv[1])
rows = list(csv.DictReader(open(out / "results.csv")))
lines = ["# Distributed hello flood (issue #26)", "", (out / "environment.txt").read_text().splitlines()[0], "",
         "| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |", "|---|---|---|---|---|---|---|"]
for variant in ["allowlist-random", "allowlist-copied", "allowany-random"]:
    for sender in ["returning", "first"]:
        rs = [r for r in rows if r["variant"] == variant and r["sender"].split("-")[0] == sender and r["i"] != "warmup"]
        if not rs:
            continue
        d = sum(r["status"] == "delivered" for r in rs)
        b = sum(r["status"] == "busy" for r in rs)
        ms = sorted(int(r["wall_ms"]) for r in rs)
        lines.append(f"| {variant} | {sender} | {len(rs)} | {d} ({100*d/len(rs):.0f}%) | {b} | {len(rs)-d-b} | {ms[len(ms)//2]} |")
warm = [r for r in rows if r["i"] == "warmup"]
lines += ["", "Warm-up sends (before each flood): " + ", ".join(f"{r['variant']}={r['status']}" for r in warm), ""]
lines += ["| Variant | Flood result | Receiver stats (last line) |", "|---|---|---|"]
for variant in ["allowlist-random", "allowlist-copied", "allowany-random"]:
    fl = (out / f"flood-{variant}.log")
    res = [l for l in fl.read_text().splitlines() if "flood-result" in l] if fl.exists() else []
    rl = (out / f"receiver-{variant}.log")
    st = [l for l in rl.read_text().splitlines() if "ReceiverStats" in l] if rl.exists() else []
    stats = re.sub(r".*ReceiverStats \{ ", "", st[-1]).rstrip(" }") if st else "-"
    lines.append(f"| {variant} | {res[-1].split(' ', 1)[1] if res else '-'} | {stats} |")
print("\n".join(lines))
