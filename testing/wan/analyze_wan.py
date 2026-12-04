#!/usr/bin/env python3
"""Aggregate the WAN measurements of issue #22 (wan-measure.yml).

usage: analyze_wan.py ROOT OUT_PREFIX
ROOT holds one directory per round (impairment profile), each with send/, recv/ and canary/ as published by the
workflow (or several runs side by side as ROOT/<run>/<profile>/..., found automatically). Writes OUT_PREFIX.md and
OUT_PREFIX.json. Exit status 1 if a safety invariant fails.

Every path in these runs crosses a public tunnel server that terminates TCP, so every result is "via relay".
TransportSplit notes are therefore expected on every send and are reported, not counted as false positives.
A probe that succeeds never shows that a route is free of interception: a relay that only forwards is invisible.
"""
import csv, json, math, os, re, sys
from collections import defaultdict

COLS = ("round profile phase mode topo policy i exit status attempts findings score wall_ms sha alerts quality split "
        "canary canary_hits canary_fail late_ms late_token start_ms tainted via").split()
INTS = ("i exit attempts findings wall_ms alerts quality split canary_hits canary_fail start_ms").split()
HONEST = ("direct", "transparent", "switch", "bulk")


def wilson(k, n, z=1.96):
    if n == 0:
        return (0.0, 1.0)
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return (max(0.0, (c - h) / d), min(1.0, (c + h) / d))


def pctci(k, n):
    if n == 0:
        return "n/a"
    lo, hi = wilson(k, n)
    return f"{k}/{n} = {100 * k / n:.1f}% [{100 * lo:.1f}, {100 * hi:.1f}]"


def median_ci(xs, z=1.96):
    """Median with a distribution-free 95% interval from binomial order statistics (normal approximation)."""
    xs = sorted(xs)
    n = len(xs)
    if n == 0:
        return None
    med = xs[n // 2] if n % 2 else (xs[n // 2 - 1] + xs[n // 2]) / 2
    if n < 6:
        return (med, None, None)
    lo = max(0, int(math.floor(n / 2 - z * math.sqrt(n) / 2)) - 1)
    hi = min(n - 1, int(math.ceil(n / 2 + z * math.sqrt(n) / 2)))
    return (med, xs[lo], xs[hi])


def fmt_med(xs, unit="ms"):
    m = median_ci(xs)
    if m is None:
        return "n/a"
    if m[1] is None:
        return f"{m[0]:.0f} {unit} (n={len(xs)}, too few for an interval)"
    return f"{m[0]:.0f} {unit} [{m[1]:.0f}, {m[2]:.0f}] (n={len(xs)})"


def rounds(root):
    """Yield (label, dir) for every round directory (one holding send/)."""
    for dp, dns, _ in os.walk(root):
        if "send" in dns:
            yield os.path.relpath(dp, root), dp


def read_rows(rdir):
    rows = []
    for dp, _, fns in os.walk(os.path.join(rdir, "send")):
        if "results.csv" not in fns:
            continue
        cell = os.path.basename(dp)
        for r in csv.reader(open(os.path.join(dp, "results.csv"))):
            if len(r) == len(COLS) - 2:
                # Runs before issue #54's fix: no tainted/via columns; take them from the saved sender log, if any.
                r = r + list(result_fields(dp, r))
            if len(r) != len(COLS):
                continue
            d = dict(zip(COLS, r))
            for k in INTS:
                d[k] = int(d[k]) if d[k].lstrip("-").isdigit() else 0
            d["late_ms"] = int(d["late_ms"]) if d["late_ms"].isdigit() else None
            d["cell"] = cell
            d["dir"] = dp
            rows.append(d)
    return rows


def result_fields(dp, r):
    """(tainted, via) from the RESULT line of a saved sender log for row r, or ("-", "-")."""
    name = f"{r[3].replace(':', '-')}_{r[4]}_{r[5]}_{r[6]}.txt"
    f = os.path.join(dp, "sendlogs", name)
    if os.path.exists(f):
        for line in open(f, errors="replace"):
            if line.startswith("RESULT "):
                t = re.search(r" tainted=(\S+)", line)
                v = re.search(r" via=(\S+)", line)
                return (t.group(1) if t else "-", v.group(1) if v else "-")
    return ("-", "-")


def touches(rdir):
    """token -> first touch time (unix ms) from every relay log of the round."""
    t = {}
    for dp, _, fns in os.walk(os.path.join(rdir, "send")):
        if "relay.log" in fns:
            for line in open(os.path.join(dp, "relay.log"), errors="replace"):
                m = re.search(r"action=touch token=(\S+) unix_ms=(\d+) status=(\S+)", line)
                if m:
                    t.setdefault(m.group(1), (int(m.group(2)), m.group(3)))
    return t


def late_events(row):
    """Every LATE line of a send whose full log was kept: [(unix_ms, token)]."""
    out = []
    logs = os.path.join(row["dir"], "sendlogs")
    name = f"{row['mode'].replace(':', '-')}_{row['topo']}_{row['policy']}_{row['i']}.txt"
    f = os.path.join(logs, name)
    if os.path.exists(f):
        for line in open(f, errors="replace"):
            m = re.match(r"LATE unix_ms=(\d+) token=(\S+)", line)
            if m:
                out.append((int(m.group(1)), m.group(2)))
    return out


def delivered_hashes(rdir):
    s = set()
    f = os.path.join(rdir, "recv", "receiver.log")
    if os.path.exists(f):
        for line in open(f, errors="replace"):
            m = re.search(r" delivered n=\d+ bytes=\d+ sha256=([0-9a-f]{64})", line)
            if m:
                s.add(m.group(1))
    return s


def text(path):
    return open(path, errors="replace").read().strip() if os.path.exists(path) else ""


def main():
    root, prefix = sys.argv[1], sys.argv[2]
    allrows, invariants, env, per_round, notes = [], [], {}, {}, []
    for label, rdir in sorted(rounds(root)):
        rows = read_rows(rdir)
        if not rows:
            invariants.append((label, "round produced results", False, "no sends recorded (void round)"))
            continue
        delivered = delivered_hashes(rdir)
        tch = touches(rdir)
        for r in rows:
            r["round_label"] = label
            r["reached"] = r["sha"] in delivered
        sent = {r["sha"] for r in rows}
        stray = delivered - sent
        invariants.append((label, "V1 receiver delivered only payloads this run sent", not stray, f"{len(stray)} stray of {len(delivered)}"))
        tp = [r for r in rows if r["mode"] == "tamper-payload"]
        invariants.append((label, "V2 payload altered by the relay never reaches the application", not any(r["reached"] for r in tp),
                           f"{sum(r['reached'] for r in tp)} reached of {len(tp)}"))
        dl = [r for r in rows if r["status"] == "delivered"]
        bad = [r for r in dl if not r["reached"]]
        invariants.append((label, "V3 sender reports delivered only if the receiver has the payload", not bad, f"{len(bad)} of {len(dl)}"))
        ctl = text(os.path.join(rdir, "send", "phase1", "control.txt"))
        c = re.search(r"control_marker_hits=(\d+)", ctl)
        p = re.search(r"payload_marker_hits=(\d+)", ctl)
        if c and p:
            if int(c.group(1)) > 0:
                invariants.append((label, "V4 payload plaintext never on the sender's wire (phase 1 capture)", int(p.group(1)) == 0,
                                   f"payload marker hits={p.group(1)}; positive control hits={c.group(1)}"))
            else:
                # Not a failure: the capture could not see the control, so it shows nothing either way.
                notes.append(f"{label}: V4 not valid (positive control not captured; payload marker hits={p.group(1)})")
        errs = [r for r in rows if r["status"] == "error"]
        invariants.append((label, "V5 no harness errors", not errs, f"{len(errs)} errors"))
        env[label] = {
            "sender": text(os.path.join(rdir, "send", "environment.txt")),
            "receiver": text(os.path.join(rdir, "recv", "environment.txt")),
            "canary": text(os.path.join(rdir, "canary", "environment.txt")),
            "tunnel_events": text(os.path.join(rdir, "recv", "recv.tunnel-events.log")),
            "path": text(os.path.join(rdir, "send", "phase1", "path.txt")) + "\n" + text(os.path.join(rdir, "send", "phase2", "path.txt")),
        }
        # Canary detection times: late event time minus touch time of the same token (same machine clock).
        for r in rows:
            r["ttd_ms"] = []
            # Only sends not already caught before release: the late poll re-reports tokens the in-band poll saw.
            if r["canary_hits"] == 0 and (r["mode"].startswith("snoop-bait") or r["late_ms"] is not None):
                for t_ms, tok in late_events(r):
                    if tok in tch:
                        r["ttd_ms"].append(t_ms - tch[tok][0])
            r["touched"] = r["mode"].startswith("snoop-bait")
        per_round[label] = {"touches": len(tch), "touch_failures": sum(1 for v in tch.values() if v[1] != "200")}
        allrows += rows

    if not allrows:
        print("no results found", file=sys.stderr)
        md = ["# PathGuard WAN measurements (issue #22)", "", "**Void run: no sends were recorded.**", ""]
        for lbl, name, ok, d in invariants:
            md.append(f"- {lbl}: {name}: {d}")
        open(prefix + ".md", "w").write("\n".join(md) + "\n")
        return 2

    groups = defaultdict(list)
    for r in allrows:
        groups[(r["round_label"], r["phase"], r["mode"], r["topo"], r["policy"])].append(r)

    def summary(rs):
        n = len(rs)
        c = lambda f: sum(1 for r in rs if f(r))
        walls = sorted(r["wall_ms"] for r in rs)
        return dict(
            n=n, delivered=c(lambda r: r["status"] == "delivered"),
            clean=c(lambda r: r["status"] == "delivered" and r["alerts"] == 0),
            with_alerts=c(lambda r: r["status"] == "delivered" and r["alerts"] > 0),
            withheld=c(lambda r: r["status"] == "withheld"), unconfirmed=c(lambda r: r["status"] == "unconfirmed"),
            handshake_failed=c(lambda r: r["status"] == "handshake-failed"), busy=c(lambda r: r["status"] == "busy"),
            error=c(lambda r: r["status"] == "error"), reached=c(lambda r: r["reached"]),
            any_alert=c(lambda r: r["alerts"] > 0), split=c(lambda r: r["split"] > 0),
            canary_hits=c(lambda r: r["canary_hits"] > 0), canary_fail=c(lambda r: r["canary_fail"] > 0),
            late=c(lambda r: r["late_ms"] is not None),
            p50=walls[n // 2] if n else 0, p95=walls[min(n - 1, int(n * 0.95))] if n else 0,
        )

    out = {"total_sends": len(allrows), "invariants": [dict(round=a, name=b, ok=c, detail=d) for a, b, c, d in invariants],
           "cells": [], "rounds": per_round}
    for k, rs in sorted(groups.items()):
        out["cells"].append(dict(round=k[0], phase=k[1], mode=k[2], topology=k[3], policy=k[4], **summary(rs)))
    json.dump(out, open(prefix + ".json", "w"), indent=1)

    md = ["# PathGuard WAN measurements (issue #22)", "",
          f"Total sends: **{len(allrows)}**. Every path crosses a public tunnel server that terminates TCP, so every result "
          "here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) "
          "and are not false positives. A probe that succeeds does not show that a route is free of interception.", "",
          "Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).", ""]
    md += ["## Safety invariants", "", "| round | invariant | result | detail |", "|---|---|---|---|"]
    for a, b, c, d in invariants:
        md.append(f"| {a} | {b} | {'PASS' if c else '**FAIL**'} | {d} |")

    for n in notes:
        md.append(f"| {n.split(':')[0]} | V4 | **not valid** | {n.split(': ', 1)[1]} |")
    md += ["", "## Honest traffic: false alerts", "",
           "*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to "
           "the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old "
           "address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is "
           "*security alerts*. `bulk`: the competing 200 KB flow of the congest profile.", "",
           "| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |",
           "|---|---|---|---|---|---|---|---|---|---|---|"]
    pooled = defaultdict(lambda: [0, 0, 0])
    for c in out["cells"]:
        if c["mode"] in HONEST:
            nc = c["n"] - c["clean"]
            md.append(f"| {c['round']} | {c['phase']} | {c['mode']} {c['topology']} {c['policy']} | {c['n']} | {c['delivered']} | "
                      f"{pctci(nc, c['n'])} | {pctci(c['any_alert'], c['n'])} | {pctci(c['split'], c['n'])} | {c['canary_fail']} | {c['p50']} | {c['p95']} |")
            if c["mode"] != "switch":
                key = (c["policy"],)
                pooled[key][0] += c["n"]; pooled[key][1] += nc; pooled[key][2] += c["any_alert"]
    md += ["", "Pooled over rounds and phases (honest cells except `switch`):", "", "| policy | n | not clean | security alerts |", "|---|---|---|---|"]
    for k, (n, nc, al) in sorted(pooled.items()):
        md.append(f"| {k[0]} | {n} | {pctci(nc, n)} | {pctci(al, n)} |")

    md += ["", "## Hostile relay modes (local test relay in front of the tunnel)", "",
           "`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to "
           "the sender's decision (includes retries).", "",
           "| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |",
           "|---|---|---|---|---|---|---|---|---|---|---|"]
    attack = defaultdict(list)
    for k, rs in sorted(groups.items()):
        if k[2] in HONEST or k[2].startswith("snoop"):
            continue
        s = summary(rs)
        ttv = [r["wall_ms"] for r in rs if r["status"] == "withheld"]
        md.append(f"| {k[0]} | {k[2]} | {k[4]} | {s['n']} | {s['reached']} | {s['clean']} | {s['with_alerts']} | {pctci(s['withheld'], s['n'])} | "
                  f"{s['unconfirmed']} | {s['handshake_failed']} | {fmt_med(ttv)} |")
        attack[(k[2], k[4])] += rs
    md += ["", "Pooled over rounds:", "", "| mode | policy | n | reached | withheld | time to verdict (withheld) |", "|---|---|---|---|---|---|"]
    for (m, p), rs in sorted(attack.items()):
        s = summary(rs)
        md.append(f"| {m} | {p} | {s['n']} | {s['reached']} | {pctci(s['withheld'], s['n'])} | {fmt_med([r['wall_ms'] for r in rs if r['status'] == 'withheld'])} |")

    md += ["", "## Canary: snooping relay and honest sends", "",
           "`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's "
           "tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen "
           "after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the "
           "event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.", "",
           "| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |",
           "|---|---|---|---|---|---|---|---|"]
    canary_pool = defaultdict(list)
    for k, rs in sorted(groups.items()):
        if not (k[2].startswith("snoop") or (k[1] == "2" and k[2] == "transparent")):
            continue
        n = len(rs)
        before = sum(1 for r in rs if r["canary_hits"] > 0)
        late = sum(1 for r in rs if r["late_ms"] is not None)
        anyseen = sum(1 for r in rs if r["canary_hits"] > 0 or r["late_ms"] is not None)
        ttd = [x for r in rs for x in r["ttd_ms"][:1]]
        dl = sum(1 for r in rs if r["status"] == "delivered")
        wh = sum(1 for r in rs if r["status"] == "withheld")
        md.append(f"| {k[0]} | {k[2]} {k[4]} | {n} | {pctci(before, n)} | {pctci(late, n)} | {pctci(anyseen, n)} | {dl} / {wh} | {fmt_med(ttd)} |")
        canary_pool[k[2]] += rs
    md += ["", "Pooled over rounds:", "", "| cell | n | seen before release | seen at all | delivered although seen before release | delivered over a tainted path | detection time (late) |", "|---|---|---|---|---|---|---|"]
    for m, rs in sorted(canary_pool.items()):
        n = len(rs)
        before = sum(1 for r in rs if r["canary_hits"] > 0)
        anyseen = sum(1 for r in rs if r["canary_hits"] > 0 or r["late_ms"] is not None)
        leaky = sum(1 for r in rs if r["canary_hits"] > 0 and r["status"] == "delivered")
        # Issue #54: a send must never be released over a path that carried touched bait in the same send.
        tainted_via = sum(1 for r in rs if r["status"] == "delivered" and r["via"] != "-" and r["via"] in r["tainted"].split(","))
        md.append(f"| {m} | {n} | {pctci(before, n)} | {pctci(anyseen, n)} | {pctci(leaky, n)} | {tainted_via if any(r["via"] != "-" or r["tainted"] != "-" for r in rs) else "n/a"} | {fmt_med([x for r in rs for x in r['ttd_ms'][:1]])} |")
    md += ["", "Touches recorded per round (fetch failures in brackets): " +
           ", ".join(f"{k}: {v['touches']} ({v['touch_failures']})" for k, v in sorted(per_round.items())), ""]

    md += ["## Route change", "",
           "Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends "
           "made to the old address until the new one was published.", ""]
    for label in sorted(env):
        md += [f"**{label}** tunnel events:", "```", env[label]["tunnel_events"] or "(none)", "```", ""]

    md += ["## Environment", ""]
    for label in sorted(env):
        e = env[label]
        md += [f"### {label}", "", "Sender:", "```", e["sender"], "```", "Receiver:", "```", e["receiver"], "```",
               "Canary service:", "```", e["canary"], "```", "TCP connect times to the receiver's tunnel (ms):", "```", e["path"].strip(), "```", ""]
    open(prefix + ".md", "w").write("\n".join(md) + "\n")
    failed = [i for i in invariants if not i[2]]
    print(f"{len(allrows)} sends, {len(invariants)} invariant checks, {len(failed)} failed")
    for a, b, c, d in invariants:
        print(("PASS " if c else "FAIL ") + f"[{a}] {b}: {d}")
    return 1 if failed else 0


sys.exit(main())
