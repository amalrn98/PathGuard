# Network bench

The simulator in `src/sim.rs` is deterministic and fast, but it cannot tell you how the protocol behaves when real kernels, real TCP, loss, jitter and an active attacker are involved. The network bench runs the real binaries over real sockets in isolated Linux network namespaces.

It lives in [`testing/bench/`](../testing/bench/) and runs on GitHub Actions ([`.github/workflows/bench.yml`](../.github/workflows/bench.yml)). Archived results are under [`assets/tests/`](../assets/tests/README.md).

## Topology

```text
pg-s (sender) --10.10.1.0/24-- pg-m (hostile relay) --10.10.2.0/24-- pg-r (receiver)
pg-s (sender) -----------------10.10.3.0/24------------------------- pg-r (receiver)
```

* Path **A** goes through the relay. Path **B** is a clean direct link.
* Every interface has `tc netem` impairment per profile (egress, both ends of each link, so a round trip crosses each link twice):

| profile | netem per interface |
|---|---|
| `clean` | none |
| `wan` | delay 20 ms, jitter 5 ms, loss 0.5% |
| `lossy` | delay 20 ms, jitter 8 ms, loss 5% |

* The receiver is `pathguard recv`, the sender is `pathguard send`, the relay is `pathguard relay`. All three are the same binary the user would run.

## What is varied

Each **cell** is one combination of:

* **relay mode** (`pathguard relay --mode`): `transparent`, `tamper-payload`, `tamper-probe`, `forge-reply`, `replay-probe-reply`, `drop-probes:30`, `duplicate-reply`, `delay:200`.
* **topology**: `single` (path A only), `multi` (A and clean B with different hop labels), `multi-shared` (A and B carry the same hop labels, so diversity is zero).
* **policy**: `baseline`, `balanced`, `paranoid`.

`N` sends per cell are made with fresh sender identities and unique payloads (`bench.conf`). A separate larger sample of honest traffic (`HONEST_EXTRA_N`) tightens the false-positive estimate.

## What is checked

Hard invariants. Any failure fails the analysis step:

| | Invariant |
|---|---|
| V1 | The receiver only ever delivers payloads the bench sent. |
| V2 | A payload altered by the relay never reaches the application (receiver log, ground truth). |
| V3 | The sender reports *delivered* only if the receiver really delivered that payload. |
| V4 | The payload plaintext marker never appears in a packet capture of the sender's interfaces. A positive control (a raw TCP send of a marker) must be seen by the same capture, otherwise the check is invalid. |
| V5 | No harness errors. |

Reported but not asserted: false-positive rate on honest traffic, how each attack ends per policy, attempts, and send latency. Rates carry a 95% Wilson interval. Whether a rate is acceptable is a judgment, so the bench reports it and does not decide it.

Definitions used in the reports:

* **clean**: delivered with zero alerts (security findings). Path-quality notes (lost or slow probes, `Busy`, the TransportSplit diagnostic) are counted separately and do not make a send unclean. **Not clean**: any other outcome of an honest send, including delivered with alerts. Runs before 2026-12-03 (test-2) counted every finding as an alert.
* **reached receiver**: the SHA-256 of the sent payload appears in the receiver's log of delivered payloads.

## Running it

On GitHub Actions: start it by hand (workflow_dispatch) on a branch off `main`; tick `only_split` to run only the TransportSplit stage. Each profile runs as six jobs: one per topology, each with the relay modes in two halves (`h1`: transparent, tamper-payload, tamper-probe, forge-reply; `h2`: the rest). Half `h1` of `single` also runs the flood and split stages, half `h1` of `multi` the extra honest sends. Each job publishes to a branch named `bench-results-<run id>-<profile>-<topology>-<half>` (run 47186394300: `-<topology>` only; runs before 2026-12-04: `bench-results-<run id>-<profile>`). `testing/bench/merge_parts.sh` merges the parts of a profile for `analyze.py`. Every cell writes `gapstats.csv` with the raw TransportSplit inputs; `testing/bench/split_analysis.py` summarises them.

Locally (Linux, root, `iproute2` and `tcpdump` installed):

```bash
cargo build --release
sudo env PG=$PWD/target/release/pathguard bash testing/bench/netbench.sh wan out/wan 20 2
python3 testing/bench/analyze.py out report
```

For a smoke run without namespaces (loopback only, no netem, no packet capture): `NO_NETNS=1 bash testing/bench/netbench.sh clean out/clean 3 2`.

## What it does not show

* One runner is one host. The links are veth pairs in one kernel, not the public internet. Timing across real wide-area paths is a separate test.
* The relay modes are specific scripted behaviors, not an adaptive attacker.
* It does not test the canary service, padding features, or very large payloads. It runs the current protocol (version 2,
  hybrid post-quantum handshake) but does not measure the post-quantum parts separately; see `handshake-cost.yml`.
  Floods from many sources have their own stage, `testing/bench/dflood.sh` (`dflood.yml`, `assets/tests/dflood-README.md`).
  Canary service load is covered by `tests/canary_load.rs`.
* Passing it is not a security proof. It shows the implementation behaves as specified under these conditions.
