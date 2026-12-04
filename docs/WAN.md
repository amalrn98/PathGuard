# WAN measurements (issue #22)

The network bench (`docs/NETWORK_BENCH.md`) runs on one machine with simulated links. This harness runs PathGuard
between GitHub-hosted runners on different machines, over the public internet, joined by a free public TCP tunnel. It
lives in [`testing/wan/`](../testing/wan/) and runs as [`.github/workflows/wan-measure.yml`](../.github/workflows/wan-measure.yml).
Archived results and their summary: [`assets/tests/wan-README.md`](../assets/tests/wan-README.md).

## What every result here is, and is not

* **Via relay.** Direct inbound connections between runners are blocked (WAN probe run 47148112256), so the receiver and
  the canary service are each reached through a tunnel server that terminates TCP. Every path in these runs is
  therefore a relayed path. The TransportSplit diagnostic (on in `paranoid`) is expected to note every such path; those
  notes are correct, not false positives.
* **No proof of a clean route.** A probe that succeeds shows that nothing on the path altered, dropped, forged or replayed
  that probe. It does not show that the route is free of interception: a relay that only forwards (the tunnel server
  itself is one) is invisible to the endpoints, and a snooper that never uses what it reads is never seen.
* **Scripted attackers.** The hostile modes are the test relay's fixed behaviours (`pathguard relay --mode`), run on the
  sender's machine in front of the tunnel, not an adaptive adversary.

## Topology (one round)

```text
sender runner                                   tunnel servers (TCP-terminating)       other runners
pathguard send ──(local hostile relay)──► Pinggy edge ─────────────────────────────►  pathguard recv
     │  └ snoop-bait relay fetches bait URLs ──► Pinggy edge ──────────────────────►  pathguard canary-serve
     └ registers and polls canary tokens ──────► (same canary tunnel)
```

Three runners per round: receiver, canary service, sender. Each exposes at most one tunnel (see limits below). The
sender's identity is allow-listed on the receiver (`--allow-sender`); the receiver runs with default limits.

## What is varied

| Dimension | Values |
|---|---|
| Round (impairment on the sender's egress, `tc netem`) | `none`; `loss` (1%); `jitter` (delay 15 ms, jitter 10 ms); `congest` (2 Mbit/s bottleneck plus a competing flow of honest 200 KB sends) |
| Phase 1, tunnel address 1 | honest sends (`direct`: sender straight into the tunnel); every hostile relay mode: `transparent`, `tamper-payload`, `tamper-probe`, `forge-reply`, `replay-probe-reply`, `drop-probes:30`, `duplicate-reply`, `delay:200` |
| Route change | the receiver's tunnel is restarted (new public address, possibly a different edge server); the sender keeps sending to the old address until the new one is published (`switch` cell) |
| Phase 2, tunnel address 2 | honest sends; `snoop-bait` (immediate) and `snoop-bait:30000` (delayed, so the touch lands after release) with the sender polling the canary service afterwards; honest paranoid sends with the same polling (canary false alerts) |
| Policy | `balanced` with one path; `paranoid` with two declared paths (A through the local relay, B straight into the tunnel). Both paths share the tunnel: the hop labels are declarations, not measurements |

Sends per cell: `testing/wan/wan.conf`. Everything uses a remote canary service (`pathguard send --canary`), as a
deployment would.

### New test-only pieces

* `pathguard relay --mode snoop-bait[:MS]`: forwards unchanged, reads the bait in probe bodies (bait is meant to be
  readable: it imitates credentials) and fetches its URL after `MS` milliseconds, logging each touch with a timestamp.
* `pathguard send --canary ADDR --canary-key FILE [--bait-base URL] [--late-poll-secs S]`: use a remote canary service;
  after the send, keep polling for late touches and print `LATE` lines. The `RESULT` line now also carries
  `canary=`, `canary_hits=` and `canary_fail=`.

## What is measured

| Measure | How |
|---|---|
| Safety invariants V1 to V5 | As in the bench: receiver delivers only payloads the run sent; tampered payloads never reach the application; `delivered` means the receiver has it; no payload marker in a packet capture of the sender's egress (with a positive control); no harness errors |
| Honest false alerts | Honest sends that were not delivered with zero security alerts; 95% Wilson interval |
| Attack outcomes | Ground truth from the receiver log; withheld rate with interval |
| Time to verdict | Wall time of withheld sends (median with a distribution-free interval) |
| Canary detection | Touch seen before release (in-band poll) or after (late poll); detection time = when the sender saw the event minus when the snooper fetched that token, on the same machine clock; honest canary false alerts |
| Route change | Outcomes and security alerts of sends to the old address while the tunnel restarts |

## Free tunnel limits and how the design fits them

Checked on 2026-12-04 (Firecrawl and web search; sources below).

| Limit | Value | Source |
|---|---|---|
| Session length | 60 minutes per tunnel on the free plan; a restarted tunnel gets a new address | Pinggy pricing and FAQ (pinggy.io); Pinggy help page |
| Data transfer | Unlimited on the free plan | Pinggy pricing (pinggy.io) |
| Account or card | None for a basic tunnel (`ssh -p 443 -R0:localhost:PORT tcp@free.pinggy.io`) | Pinggy home page and blog |
| Concurrent tunnels | Not stated by Pinggy. Third-party notes say one free tunnel per source IP, and that a second tunnel from the same machine usually ends the first | Hermes Agent Pinggy skill documentation (not official) |
| Connections and request rate | Not published for the free plan | merginit.com comparison (2026-06) notes they are not publicly stated |
| Host key | Pinggy publishes its RSA host-key fingerprint, `SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM` | Pinggy FAQ (pinggy.io) |

Design choices that follow:

1. **One tunnel per runner.** The canary service gets its own runner instead of a second tunnel next to the receiver.
2. **Short phases, parallel rounds.** Each round runs as its own set of runners in parallel; each phase is sized to finish
   well inside 60 minutes (about 10 to 20 minutes per phase at the default counts). Longer studies repeat the workflow.
3. **A planned tunnel restart with a re-published address.** The receiver restarts its tunnel between the phases and
   publishes the new address as a new artifact of the run. This keeps every tunnel well under its time limit and turns the
   restart into the route-change scenario.
4. **Rendezvous through artifacts of the same run** (`testing/wan/rendezvous.sh`): sender identity, receiver and canary
   addresses, end-of-phase signals. The throwaway canary reporting key travels in a one-day artifact and is never committed.
5. **Host key pinned** to the published fingerprint (`testing/wan/tunnel.sh`) instead of accepting any key. The check
   first used `ssh-keyscan`, which gets no answer from Pinggy's port 443; it now reads the key ssh itself recorded on
   connecting (run 47318655055 onward: every Pinggy tunnel presented the published key).
6. **Fallback**: up to three Pinggy attempts, then a Cloudflare quick tunnel (no account) carrying TCP through
   `cloudflared access tcp` on the sender, retried 3 times. bore.pub and serveo.net, the other no-account options, failed
   in the WAN probe. Runs 47313257032 and 47318526389 used the fallback: it carries TCP, but answers HTTP 429 after about
   four tunnels at once, and a new hostname can take about a minute to resolve.
7. **Per-IP limit kept at its default.** Everything through a tunnel arrives from 127.0.0.1, so the receiver's per-IP hello
   limit (64 per 10 s) covers all of it; two parallel senders stay well below it. `Busy` answers are counted.

Sources: [Pinggy home page and pricing](https://pinggy.io/), [Pinggy help](https://pinggy.io/help/),
[Pinggy TCP tunnels](https://pinggy.io/docs/tcp_tunnels/), [Pinggy blog: free IoT remote access](https://pinggy.io/blog/free_iot_remote_access_from_anywhere/),
[Hermes Agent Pinggy skill](https://hermes-agent.nousresearch.com/docs/user-guide/skills/optional/devops/devops-pinggy-tunnel),
[merginit.com free tunnels 2026](https://merginit.com/blog/19062026-free-developer-tunnels-comparison).

## Running it

Start `wan-measure.yml` by hand on a branch off `main` (input `profiles`, a JSON list, default all four). About 10 jobs
run in parallel (three per round plus the publish job). Results are pushed to `wan-<run id>`; archive them in
`assets/tests/` with a README and a blob-hash check, then the branch can be deleted.

Loopback smoke run (no tunnel, no impairment): start `pathguard recv`, `pathguard canary-serve`, then set the variables
listed at the top of `testing/wan/wan_cells.sh` and run it with small counts (`N_HONEST=4 ...`, see `wan.conf`).

## Limits of this setup

* All runners are in Microsoft's network (GitHub-hosted, usually US regions); the tunnel servers are Pinggy's. This is one
  kind of wide-area path, not a sample of the internet.
* The impairment is added on the sender's egress only, on top of whatever the real path does.
* Two declared paths over one tunnel are not independent paths.
* The canary service sees every client as 127.0.0.1 (the tunnel), so its per-source limits apply to all senders together.
