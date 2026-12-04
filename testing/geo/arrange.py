#!/usr/bin/env python3
"""Arrange a geo-collect tree for analyze_wan.py: one round per sender region sharing one receiver.
usage: arrange.py COLLECTED OUT
Per round, recv/receiver.log keeps only 'delivered' lines whose sha256 that round sent; a global V1 check
(every delivered sha256 was sent by some round) is printed separately, so filtering cannot hide a stray."""
import csv, os, re, shutil, sys
src, out = sys.argv[1], sys.argv[2]
recv = open(os.path.join(src, "recv-iad1", "receiver.log"), errors="replace").read().splitlines()
pat = re.compile(r" delivered n=\d+ bytes=\d+ sha256=([0-9a-f]{64})")
delivered = {m.group(1) for l in recv if (m := pat.search(l))}
allsent = set()
for d in sorted(os.listdir(src)):
    if not d.startswith("send-"):
        continue
    label = d[5:]
    rdir = os.path.join(out, label)
    shutil.copytree(os.path.join(src, d), os.path.join(rdir, "send"))
    sent = set()
    for dp, _, fns in os.walk(os.path.join(rdir, "send")):
        if "results.csv" in fns:
            for r in csv.reader(open(os.path.join(dp, "results.csv"))):
                for x in r:
                    if re.fullmatch(r"[0-9a-f]{64}", x):
                        sent.add(x)
    allsent |= sent
    os.makedirs(os.path.join(rdir, "recv"))
    with open(os.path.join(rdir, "recv", "receiver.log"), "w") as f:
        for l in recv:
            m = pat.search(l)
            if not m or m.group(1) in sent:
                f.write(l + "\n")
stray = delivered - allsent
print(f"global V1: delivered={len(delivered)} sent={len(allsent)} stray={len(stray)} -> {'PASS' if not stray else 'FAIL'}")
