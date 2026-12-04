#!/usr/bin/env python3
"""Summarise a traffic_shape run (issue #23): what a passive observer sees, and what padding costs.

Usage: analyze_shape.py RUN_DIR  (reads trace.csv and summary.csv, writes analysis.md)
Standard library only.
"""
import csv
import statistics
import sys
from collections import defaultdict
from pathlib import Path


def main(run: Path) -> None:
    trace = list(csv.DictReader(open(run / "trace.csv")))
    summary = list(csv.DictReader(open(run / "summary.csv")))
    out = []

    out.append("## Distinct request and reply frame sizes per message type\n")
    out.append("An observer sees the tag byte and the frame size of every message. Sizes include the 4-byte frame prefix.\n")
    out.append("| Policy | Padding | Message | Distinct request sizes | Distinct reply sizes |")
    out.append("|---|---|---|---|---|")
    sizes = defaultdict(lambda: (set(), set()))
    for r in trace:
        k = (r["policy"], r["padding"], r["req_tag"])
        sizes[k][0].add(int(r["req_bytes"]))
        sizes[k][1].add(int(r["reply_bytes"]))
    for (p, pad, tag), (req, rep) in sorted(sizes.items()):
        fmt = lambda s: ", ".join(str(x) for x in sorted(s)) if len(s) <= 6 else f"{len(s)} values, {min(s)} to {max(s)}"
        out.append(f"| {p} | {pad} | {tag} | {fmt(req)} | {fmt(rep)} |")

    out.append("\n## Payload size: exact length against bucket, bandwidth and latency\n")
    out.append("Wire bytes are one send (hello, probes, payload, close; both directions). Latency is the median whole")
    out.append("send over all repetitions, on loopback: CPU cost, not network time.\n")
    out.append("| Policy | Payload bytes | Ciphertext off | Ciphertext on | Wire bytes off | Wire bytes on | Bandwidth overhead | Median ms off | Median ms on |")
    out.append("|---|---|---|---|---|---|---|---|---|")
    by = {(r["policy"], r["padding"], int(r["payload_len"])): r for r in summary}
    for p in sorted({r["policy"] for r in summary}):
        for n in sorted({int(r["payload_len"]) for r in summary}):
            off, on = by[(p, "off", n)], by[(p, "on", n)]
            woff = int(off["wire_bytes_up"]) + int(off["wire_bytes_down"])
            won = int(on["wire_bytes_up"]) + int(on["wire_bytes_down"])
            out.append(
                f"| {p} | {n} | {off['payload_ct_len']} | {on['payload_ct_len']} | {woff} | {won} | "
                f"{100 * (won - woff) / woff:+.1f}% | {float(off['median_send_ms']):.2f} | {float(on['median_send_ms']):.2f} |"
            )
    bad = [r for r in summary if r["delivered"] != r["reps"]]
    out.append(f"\nSends not delivered: {sum(int(r['reps']) - int(r['delivered']) for r in bad)} "
               f"of {sum(int(r['reps']) for r in summary)}.\n")

    out.append("## Timing an observer sees (balanced, all sizes and padding settings pooled)\n")
    out.append("Start of each message relative to the start of the send, median over repetitions, in ms.\n")
    out.append("| Message index | Message | Median start ms | Median rtt ms |")
    out.append("|---|---|---|---|")
    t = defaultdict(list)
    for r in trace:
        if r["policy"] == "balanced":
            t[(int(r["idx"]), r["req_tag"])].append((float(r["t_ms"]), float(r["rtt_ms"])))
    for (i, tag), v in sorted(t.items()):
        out.append(f"| {i} | {tag} | {statistics.median(x[0] for x in v):.2f} | {statistics.median(x[1] for x in v):.2f} |")

    (run / "analysis.md").write_text("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
