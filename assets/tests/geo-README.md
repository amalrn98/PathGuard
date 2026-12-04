# Geographic runs on Vercel Sandbox

Method and limits: `docs/GEO.md`. Harness: `testing/geo/`, collection workflow `.github/workflows/geo-collect.yml`.

**Labels.** Every result here is **via relay** (receiver and canary service reached through Pinggy tunnels, which terminate
TCP) and **Vercel Sandbox, region as named**. A probe that succeeds does not show that a route is free of interception.

## Runs

| Folder | Code | Layout | Status |
|---|---|---|---|
| `geo-geo1/` | `73f5fc4` (main after #59; contains the #54 fix) | receiver and canary service in iad1 (Washington, D.C.); one sender each in fra1 (Frankfurt), sin1 (Singapore), gru1 (Sao Paulo), syd1 (Sydney); all Amazon AS16509 | **Valid.** 312 sends |
| `geo-geo1-analysis/` | | | `testing/geo/arrange.py` then `testing/wan/analyze_wan.py` over `geo-geo1/` |

`geo-geo1/` is the `geo-geo1` result branch copied whole and checked file by file (345 files, same git blob hash each; no
key files). `tarball-sha256.txt` lists the SHA-256 of each sandbox's tarball as the sandbox reported it; `geo-collect.yml`
refused any tarball that did not match. The binary was the `testbed-bin` release asset for `73f5fc4`
(SHA-256 `9aa00ade2dd73591c51497fef957be54174e79e9d475b0be4d469a45e11c3f60`), checked in every sandbox; each
`environment.txt` records the location the sandbox saw for its own egress address.

Counts per cell were cut to fit the 45-minute sandbox limit (`N_HONEST=12 N_HONEST_P=6 N_ATTACK_B=3 N_ATTACK_P=2
N_SNOOP=4 N_CANARY_HONEST=4 N_POST=8 PAR=2`; snoop delay 30 s). The four senders ran at the same time against one receiver.

## Analysis note

All senders share one receiver, so its log holds the payloads of all four. `arrange.py` gives each region its own copy of
the log with only the payloads that region sent, so the per-region V1 check would not count the other regions' payloads as
strays; to keep a real stray from being hidden by that filter, it first checks every delivered payload against the union of
all payloads sent: **196 delivered, 0 not sent by any region (PASS)**. V4 (plaintext capture) is not part of this harness.

## Results (round 1, 2026-12-04)

**Safety invariants:** V1, V2, V3 and V5 pass in every region (16 checks, 0 failed). Tampered payloads reached the
application 0 of 20 times.

**Honest traffic:** balanced 0 of 92 not clean, 0 security alerts [0, 4.0%]; paranoid 0 of 48 [0, 7.4%].

| Sender region | TCP connect to the receiver tunnel, median | Honest balanced, p50 | Honest paranoid, p50 |
|---|---|---|---|
| fra1 | 150 ms | 5.0 to 5.5 s | 19.3 s |
| gru1 | 176 ms | 5.9 to 6.5 s | 21.8 s |
| sin1 | 176 ms | 6.0 to 7.0 s | 22.0 s |
| syd1 | 161 ms | 6.0 to 6.2 s | 21.7 s |

The connect time is to the Pinggy server that holds the tunnel, not to the receiver; Pinggy chose where that server is,
and the figures are similar from every region. Sends here take about three times as long as between US runners
(`wan-README.md`: balanced about 1.7 s, paranoid about 6 s with no impairment), because each send makes several round
trips through the tunnel server to iad1, and four senders shared one receiver and one tunnel.

**Hostile relay modes (pooled over regions):** tamper-probe, forge-reply, replay-probe-reply and duplicate-reply withheld
100% (balanced n = 12 each [75.7, 100]; paranoid n = 8 each [67.6, 100]); tamper-payload never reached the receiver
(0 of 20); drop-probes:30 and delay:200 delivered every send with no alerts (by design). Median time to verdict, withheld:
13.8 to 16.1 s balanced, 43 to 70 s paranoid.

**Canary (paranoid, active decoys):**

| Cell | n | Seen before release | Delivered | Delivered over a tainted path | Detection after the touch |
|---|---|---|---|---|---|
| snoop-bait (immediate) | 16 | 16 (100%) [80.6, 100] | 0 | 0 | in-band |
| snoop-bait, 30 s delay | 16 | 0 (touch after release, by design) | 16 | 0 | late, 16 of 16; median 1,079 ms [850, 1,498] |
| honest, polling after the send | 16 | 0 | 16 | n/a | 0 false alerts [0, 19.4] |

This agrees with the US re-run of the #54 fix (`wan-47333799602`). Late detection is slower than in the US runs (493 ms)
because the sender polls the iad1 canary service through its tunnel from the other side of the world.

## Limits

* Small counts per region; the pooled figures carry the intervals that matter.
* No impairment, no route change, no plaintext capture (`docs/GEO.md`).
* Every path crosses a Pinggy tunnel server whose location Pinggy chooses; the hostile relay is the test relay on the
  sender's machine.
* One provider (Amazon) for all endpoints in this round.
