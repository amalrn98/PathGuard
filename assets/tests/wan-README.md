# WAN measurements (issue #22), 2026-12-04

PathGuard between GitHub-hosted runners on different machines over the public internet, joined by free public TCP
tunnels. Harness: `testing/wan/`, workflow `.github/workflows/wan-measure.yml`, method: `docs/WAN.md`.

**Every result here is via relay.** The receiver and the canary service are reached through a tunnel server that terminates
TCP (Pinggy, or a Cloudflare quick tunnel in runs 1 and 2). TransportSplit notes on those paths are correct, not false
positives. **A probe that succeeds does not show that a route is free of interception**: a relay that only forwards, such
as the tunnel server itself, is invisible to the endpoints.

## Runs

| Folder | Code | Tunnel | Rounds | Status |
|---|---|---|---|---|
| `wan-47313257032/` | `965a4c5` (PR #50) | Cloudflare quick tunnel (fallback) | jitter, congest complete; none, loss void | **Partly void.** The Pinggy host-key check used `ssh-keyscan`, which gets no answer from Pinggy, so every tunnel fell back to Cloudflare; Cloudflare refused 4 of 8 tunnels (HTTP 429). V4 not valid (capture excluded port 443, where Cloudflare traffic leaves). Snoop delay 3 s. Fixed in PRs #51, #52, #53 |
| `wan-47318526389/` | `50bf0f0` (PR #52) | Cloudflare quick tunnel (fallback) | all four; none: phase 2 void | none: Cloudflare 429 at the route-change restart, no second tunnel. congest: phase 2 started before the new Cloudflare hostname resolved in DNS, so the first 30 honest sends, 460 bulk sends and 6 snoop sends failed with no answer (an outage, recorded as such; 0 security alerts). Snoop delay 3 s |
| `wan-47318655055/` | `e712d77` (PR #53 branch) | **Pinggy**, host key pinned | none, loss | Valid. Test of the Pinggy fix before merging. Snoop delay 3 s |
| `wan-47324211903/` | `8374e77` (main after #53) | **Pinggy**, host key pinned | all four | **Valid, main run.** All 12 tunnels on Pinggy at the first try; snoop delay 30 s with late polling |
| `wan-47333799602/` | `7e5a51d` (main after #57, the #54 fix) | **Pinggy**, host key pinned | all four | **Valid.** Re-run of every cell after the canary taint fix. 1,946 sends. `reanalysis/` holds the same data analysed with the later `analyze_wan.py` (adds the *delivered over a tainted path* column, read from the send logs) |
| `wan-combined/` | | | | `analyze_wan.py` over the first four runs (`report.md`, `report.json`, `analysis.txt`); it describes the code before the #54 fix |

Each run folder is the `wan-<run id>` result branch, copied whole and checked file by file (same git blob hash for every
file; no key files present). Runners: Microsoft (AS8075), US regions (Virginia, Arizona, California and others, per round in
each `environment.txt`).

## Free tunnel limits found, and the workaround

| Service | Limit found | Source |
|---|---|---|
| Pinggy (free, no account) | 60-minute tunnels, new address on every start, unlimited data | [pinggy.io](https://pinggy.io/), [Pinggy help](https://pinggy.io/help/) |
| Pinggy | Concurrent-tunnel and connection limits not published; third parties report one free tunnel per source IP | [Hermes Agent Pinggy skill](https://hermes-agent.nousresearch.com/docs/user-guide/skills/optional/devops/devops-pinggy-tunnel), [merginit.com, 2026-06](https://merginit.com/blog/19062026-free-developer-tunnels-comparison) |
| Pinggy | `ssh-keyscan` gets no answer on port 443; `ssh` itself connects and presents the published RSA key `SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM` | Observed (runs 1 to 4); fingerprint from the Pinggy FAQ |
| Pinggy | 12 tunnels from 12 runners at once (run 4) and two restarts per round: no refusal observed | Observed |
| Cloudflare quick tunnel (no account) | Carries raw TCP with `cloudflared access tcp` on the client; HTTP 429 ("Tunnelstore request failed") after about four tunnels at once; a new hostname can take about a minute to resolve | Observed (runs 1, 2) |

Workaround chosen: one tunnel per runner (canary service on its own runner); rounds in parallel, each phase well inside 60
minutes (phase 1 about 10 to 15 minutes, phase 2 about 10); a planned tunnel restart between phases with the new address
re-published as an artifact (which is also the route-change scenario); host key checked from ssh's own record; Cloudflare as
a fallback, retried 3 times. Why: it fits every published limit without an account or card, keeps each tunnel short, and
turns the restart that the time limit forces anyway into a measured scenario.

## Results (all four runs; per-round tables in `wan-combined/report.md`)

7,443 sends. 95% Wilson intervals; medians with distribution-free 95% intervals.

**Safety invariants:** 0 of 58 checks failed. V1 (receiver delivers only payloads the run sent), V2 (tampered payloads never
reach the application: 0 of 300), V3 (`delivered` means the receiver has it), V5 (no harness errors) pass in every round.
V4 (no payload plaintext in a capture of the sender's traffic, with a positive control) passes in all 10 rounds of runs 2 to 4
and is not valid in run 1.

**Honest traffic, security alerts:** balanced 0 of 2,895 [0, 0.1%]; paranoid 0 of 525 [0, 0.7%]. Not clean (anything but
delivered with zero alerts): paranoid 0 of 525; balanced 490 of 2,895, all of them from the run 2 congest DNS outage
(handshake failed, no alerts); 0 of 2,405 outside it. Profiles: none, 1% loss, jitter 15 ± 10 ms, 2 Mbit/s with a competing
flow. Paranoid noted TransportSplit on every send through the tunnel (expected); balanced has the diagnostic off.

**Route change:** sends to the old address while the tunnel restarted: 0 security alerts in every round (they fail as path
problems, or are delivered where the old address still answered).

**Hostile relay modes (pooled):**

| Mode | balanced (n = 180) | paranoid (n = 120) | Time to verdict, withheld (median) |
|---|---|---|---|
| tamper-probe | withheld 100% [97.9, 100] | withheld 100% [96.9, 100] | 6.1 s balanced, 14.4 s paranoid |
| forge-reply | withheld 100% | withheld 100% | 6.1 s, 14.3 s |
| replay-probe-reply | withheld 100% | withheld 100% | 5.5 s, 14.4 s |
| duplicate-reply | withheld 100% | withheld 100% | 8.3 s, 31.5 s |
| tamper-payload | never reached the receiver (0 of 300; all unconfirmed) | | |
| drop-probes:30 | delivered 178, withheld 2 (1.1%) | delivered 100% | by design: loss is not an alert |
| delay:200 | delivered 100%, no alerts | delivered 100% | by design |

Time to verdict includes retries (each retry is a fresh handshake over the tunnel).

**Canary access (paranoid, active decoys, remote canary service through its own tunnel):**

| Cell | n | Seen before release | Seen at all | Detection time after the touch |
|---|---|---|---|---|
| snoop-bait (immediate) | 132 | 126 (95.5%); the 6 others never reached probing (run 2 outage) | 126 of 126 that probed | in-band |
| snoop-bait, 3 s delay | 84 | 72 (85.7%) | 84 (100%) | late events: 704 ms [588, 808] (n = 12) |
| snoop-bait, 30 s delay (run 4) | 48 | 0 (touch after release, by design) | 48 (100%) [92.6, 100] | **758 ms [638, 850]** (n = 48), with 500 ms polling |
| honest (transparent relay), polling after the send | 165 | 0 | **0 (false alerts 0%)** [0, 2.3] | |

**Finding (runs 1 to 4): a canary alert did not stop the send.** Every snooped send that was seen before release was still
delivered (198 of 198). Attempt 1 was withheld on the canary alert, then the sender retried on a fresh session; the snooper's
next touch arrived after that attempt's check, and the payload was released. The payload stayed end-to-end encrypted, so
this was a policy gap, not a disclosure. Tracked as issue #54.

**After the fix (run `wan-47333799602`, code `7e5a51d`, PR #57).** A canary alert now taints the path that carried the
touched bait for the rest of the send, and the send is withheld when fewer clean paths remain than the policy needs.

| Cell (paranoid, all four rounds) | n | Seen before release | Delivered | Withheld | Delivered over a tainted path |
|---|---|---|---|---|---|
| snoop-bait (immediate) | 48 | 48 (100%) [92.6, 100] | 0 | 48, all on attempt 1 (no retry) | 0 |
| snoop-bait, 30 s delay | 48 | 0 (touch after release, by design) | 48 | 0 | 0; all 48 seen late, the session marked compromised; detection 493 ms [364, 606] after the touch |
| honest (transparent relay) | 60 | 0 | 60 | 0 | n/a; 0 false alerts [0, 6.0] |

Every withheld send gives the reason `1 clean path(s) left after canary tokens carried on 'A' were touched; policy requires 2`
(the relay snoops on path A; paranoid needs two verified paths). Safety invariants V1 to V5: 0 of 20 checks failed.
Honest traffic: 0 security alerts in 906 balanced and 180 paranoid sends.

The delayed cell is unchanged by design: a touch after release cannot take back a delivered payload; the sender reports it
as a late event and marks the session compromised (`docs/PROTOCOL.md` section 8).

## Prior art

Bait credentials that alert when used are an established technique (honeytokens; Thinkst Canarytokens; honeywords, Juels and
Rivest 2013). Nothing here claims novelty for it; these runs measure PathGuard's implementation over a real path.

## Limits

* One kind of wide-area path: GitHub-hosted runners in Microsoft's US regions, tunnel servers of Pinggy or Cloudflare.
* Impairment added on the sender's egress only. Hostile behaviour is the test relay's scripted modes, on the sender's machine.
* The paranoid policy's two paths share the tunnel; their diversity is declared, not measured.
* Through a tunnel every client is 127.0.0.1 to the receiver and canary service, so per-source limits cover all traffic.
* Counts per round are small (10 to 40 per cell); the pooled figures carry the intervals that matter.
