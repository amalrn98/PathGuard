# Geographic test bed: Vercel Sandbox

Every WAN result before session 6 ran between GitHub-hosted runners in Microsoft's US regions (AS8075). This test bed
adds endpoints on another provider and continent: [Vercel Sandbox](https://vercel.com/docs/sandbox) microVMs (Amazon,
AS16509) in up to 19 regions, on the owner's Hobby account (no card; at the free limit Vercel pauses sandbox creation
until the next monthly cycle and does not bill).

**Labels.** Every result here is **"via relay"** (the receiver and the canary service are reached through Pinggy
tunnels, which terminate TCP) and **"Vercel Sandbox, region X"**. A probe that succeeds does not show that a route is free
of interception.

## Budget (owner decision, 2026-12-04)

Use at most 80% of the monthly Hobby allowance (90% hard ceiling), keeping at least 10% for the owner's other projects.
Hobby allowance per month: 5 h active CPU, 420 GB-hours provisioned memory, 20 GB data transfer, 5,000 sandbox
creations; sessions last at most 45 minutes; 10 sandboxes at once ([pricing](https://vercel.com/docs/sandbox/pricing),
read 2026-12-04). Every session is recorded in `assets/vercel-usage.md` with the figures Vercel reports when it stops.

## What the sandboxes can and cannot do (probe, fra1, 2026-12-04)

| Check | Result |
|---|---|
| Root, network namespaces | Yes (Ubuntu 26.04, Linux 6.18) |
| `tc netem` | **No** (qdisc kind unknown): no impairment profiles; those stay on GitHub Actions (`bench.yml`, `wan-measure.yml`) |
| Outbound raw TCP | Yes (echo test round-tripped) |
| Inbound | Only HTTPS on exposed ports; raw TCP needs a tunnel (Pinggy) |
| Egress | Amazon AS16509 in the chosen region (fra1: Frankfurt) |

## How a run works

The agent session drives the sandboxes through the Vercel connector; bulk data goes through GitHub, never through the
session.

1. `testbed-bin.yml` (dispatch on `main`) builds the release binary and publishes it as an asset of the rolling
   pre-release `testbed-bin` with `SHA256SUMS-<short sha>`.
2. Sandboxes are created in the `pathguard-testbed` project (1 vCPU, 2 GB, 45-minute limit), from the repository at the
   same commit. `testing/geo/setup.sh` downloads the binary and refuses it unless its SHA-256 matches the published sum.
3. Roles: one receiver (`receiver.sh`, allow-listing the senders' public identities) and one canary service
   (`canary.sh`), each behind a Pinggy tunnel; one sender per region (`sender.sh`), running phases 1 and 2 of
   `testing/wan/wan_cells.sh` (honest, hostile-relay, snoop-bait and canary cells; no route change, no impairment).
   The canary reporting key is copied from the canary sandbox to the senders by the operator and never published.
4. `pack.sh` tars each sandbox's results (key files removed) and serves them on the exposed port under a random path;
   `geo-collect.yml` downloads each tarball, checks its SHA-256 against what the sandbox reported, refuses key files,
   and publishes a `geo-<name>` branch. The run is then archived in `assets/tests/` like the WAN runs and analysed with
   `testing/wan/analyze_wan.py`.
5. Sandboxes are stopped and their usage is added to `assets/vercel-usage.md`.

## Runs

Results: `assets/tests/geo-README.md`. Round 1 (2026-12-04): iad1 receiver and canary, senders in fra1, sin1, gru1, syd1.
Analysis: `python3 testing/geo/arrange.py <collected> <tmp>`, then `python3 testing/wan/analyze_wan.py <tmp> <prefix>`.

## Limits

* Every path crosses a Pinggy tunnel server, wherever Pinggy places it; its location is recorded, not chosen.
* No impairment, no route change, no V4 plaintext capture in this harness (V1 to V3 and V5 still apply).
* All senders share one receiver: through the tunnel every client is 127.0.0.1 to it, so the per-IP hello limit covers
  all senders together.
