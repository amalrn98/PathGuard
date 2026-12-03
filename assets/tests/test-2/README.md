# Test 2: network bench, run 47103485067 (2026-12-03)

First full run of the network bench (`testing/bench/`, workflow `.github/workflows/bench.yml`) on GitHub Actions.
Sender, a hostile test relay and the receiver run in separate Linux network namespaces joined by veth links, with
`tc netem` impairment. Commit 7f16148 on `operational-prototype`, rustc 1.97.0, 40 sends per cell, 2 parallel
senders, the receiver's global handshake limit raised so that it is not what is measured.

| Folder | Contents |
|---|---|
| `run-47103485067/` | Reports (`report-<profile>.md` and `.json`), invariant checks (`analysis-<profile>.txt`), console logs, and per-cell `results.csv` and `relay.log` for the three profiles |
| `polluted-run-47100584069/` | An earlier clean-profile run whose honest traffic was throttled by the receiver's handshake limit. Kept only as evidence of that finding; do not use its rates |

Profiles: **clean** (no impairment), **wan** (`delay 20ms 5ms loss 0.5%`), **lossy** (`delay 20ms 8ms loss 5%`).
Each profile has 3,480 sends.

## Safety invariants

All five pass in all three profiles.

| Invariant | clean | wan | lossy |
|---|---|---|---|
| V1 receiver delivered only payloads this bench sent | PASS (0 stray of 2089) | PASS | PASS (0 stray of 2085) |
| V2 a payload altered by the relay never reaches the application | PASS (0 of 360) | PASS | PASS (0 of 360) |
| V3 sender reports delivered only if the receiver has the payload | PASS | PASS | PASS |
| V4 payload plaintext never appears in packet captures (positive control hits) | PASS | PASS | PASS |
| V5 no harness errors | PASS | PASS | PASS |

## Honest-path false alerts

A send is *not clean* when it was delivered with at least one finding, or not delivered. On an honest path every
non-clean send is a false alert. 95% Wilson intervals.

| Topology, policy | clean | wan | lossy |
|---|---|---|---|
| single, baseline | 0% (n=40) | 0% | 0% |
| single, balanced | 0% [0, 2.0] (n=190) | 3.7% [1.8, 7.4] | **23.2% [17.7, 29.7]** |
| multi, balanced | 0% [0, 2.0] | 1.1% [0.3, 3.8] | 11.6% [7.8, 16.9] |
| multi-shared, balanced | 0% (n=40) | 0% | 25.0% [14.2, 40.2] |
| multi, paranoid | 0% [0, 2.0] | 14.7% [10.4, 20.5] | **49.5% [42.4, 56.5]** |
| single or multi-shared, paranoid | withheld 100%: unsatisfiable by design | same | same |

In every non-clean honest case above the payload was still delivered; the alerts come from lost or late probes, not
from withholding. Median honest send time grows from about 20 ms (clean, balanced) to about 1 s (wan) and 2.6 s
(lossy), driven by TCP retransmission on new connections.

## Attacks (balanced policy)

| Relay behaviour | clean | lossy |
|---|---|---|
| tamper-payload | never delivered; `DeliveryUnconfirmed` in all policies | same |
| tamper-probe, forge-reply, replay-probe-reply | single path: withheld 100%; multi: delivered with alerts 100% (moved to a clean path) | same |
| duplicate-reply | single: withheld 100% | single: withheld 95%, **2 of 40 delivered with alerts** |
| drop-probes:30 | delivered, alerts on 62 to 73% | delivered, alerts on 68 to 75%; 1 of 40 withheld |
| delay:200 | delivered clean 100% | delivered, alerts on 10 to 15%, the same order as the honest rate |
| any attack under `baseline` | delivered clean, undetected (except tamper-payload, which is rejected by the receiver) | same |

## Findings

1. **Safety held under loss.** No altered payload reached an application and no plaintext marker appeared in any capture,
   in any profile.
2. **The probe layer is not usable on lossy links as configured.** At 5% loss, `balanced` raises false alerts on 12 to 25% of
   honest sends and `paranoid` (multi-path) on about half. Alerts do not block delivery under `balanced`, but a user would
   learn to ignore them. Detection of a duplicated reply on a single path also weakened (2 of 40 delivered with alerts instead
   of withheld), because a lost duplicate looks like no duplicate.
3. **`baseline` detects nothing but payload tampering**, as expected: the probe layer is the only source of detection for
   tamper, forge, replay and duplicate attacks.
4. **`paranoid` cannot deliver on a single path or on paths with shared declared hops.** This is by design and is labelled in the
   reports. Multi-path "diversity" comes from hops the user declares, so it measures nothing about the real network.
5. **Handshake flood (from the polluted run 47100584069).** The receiver's global handshake limit (256 hellos per 10 s) counts
   hellos before authentication. In that run, honest bench traffic alone exhausted it: multi/balanced delivered only 104 of 190
   honest sends (mean 1.92 attempts), and 86 of them were neither delivered, withheld nor reported unconfirmed. Run 47103485067
   raised the limit and the same cell delivered 190 of 190. An unauthenticated flood from one source would hit every honest
   sender the same way.
   The fix (per-source-IP limit in the transport, `SendError::Busy`) is on `operational-prototype-pending` and is measured by the
   next bench run's flood stage. Trade-offs are in `docs/THREAT_MODEL.md`.

## Not covered

One host, synthetic impairment, TCP only, the user-space test relay (adds about 2 ms itself), 40 sends per attack cell (so a 0 of 40
result bounds the true rate below about 9% at 95%), no real WAN, no QUIC or UDP. The report tables print the lower Wilson bound of a
0% rate as `-0.0`; that is a formatting artefact of the report script, not a negative rate.
