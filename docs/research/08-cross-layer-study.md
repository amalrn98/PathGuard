# Experiment 3: the cross-layer gap, and how a relay hides it

Runs on GitHub Actions (ubuntu-latest, kernel 7.0.0-1020-azure, rustc 1.97.0):
- **47125694776** (commit c2f83b8): the result reported here. Raw data in `assets/research-runs/crosslayer-47125694776/`.
- **47124448792**: first run. Cases K and T agree with the run above; case TA is void because the SYN-ACK filter matched
  no packets (see that directory's README). Kept as evidence and as a replicate of K and T.

Script: `testing/research/crosslayer_study.sh`. Analysis: `testing/research/crosslayer_analyze.py`.

## Question

Statement S3 in `02-assumption-map.md` says timing evidence about a relay needs a baseline taken without the relay.
Prior art suggests an exception: a relay that terminates a protocol layer gives a baseline inside the same connection.
Xue et al. (NDSS 2025) use this from an on-path observer to fingerprint proxies; Benton and Bross (2013) saw TLS MITM
tools shift delay from the TCP round trip into the certificate exchange. We ask three things from the **sender's**
side: how large is the gap between the TCP connect time and the application round trip, for a forwarder and for a
TCP-terminating relay; does relay placement matter; and can a relay that knows about the test remove the gap?

## Setup

- Namespaces pg-s (sender), pg-m (middle), pg-r (receiver). One-way delays a (sender to middle) and b (middle to receiver)
  on all four egress queues, normal jitter 0.5 or 2 ms per queue. Placements (a, b) in ms: (1, 8), (4.5, 4.5), (8, 1).
  The base round trip is the same, 18 ms, in every placement.
- Each sample opens a fresh TCP connection, records the connect time (SYN to SYN-ACK), sends one request frame and records
  the application round trip. `pathguard rtt --connect`.
- **K**: pg-m is a kernel IP forwarder; the sender connects to the receiver.
- **T**: pg-m runs the PathGuard test relay (`relay --mode transparent`), which terminates TCP and forwards frames.
- **TA**: as T, and the relay's host delays its own SYN-ACKs towards the sender by the median gap measured so far in T
  (tc prio + u32 filter on TCP flags = SYN|ACK, source port 9200). `synack_packets_delayed` files confirm 50 of 50
  SYN-ACKs were delayed in every round.
- 300 samples per case and placement, in 6 interleaved rounds of 50. Statistic: gap = application RTT - connect time.
  Thresholds are set on K at 1% false positives; detection is a median-of-n test, bootstrapped.

**Note added 2026-12-04.** The receiver and the test relay in these runs accepted connections by polling every 2 ms, so each
request could wait up to 2 ms after the TCP handshake before it was read. Replicate run 47180144274, with a blocking accept
in both and the scripts unchanged, measured K's median gap at 0.5 ms jitter as 0.96, 0.63 and 0.73 ms, against 1.11 to 1.33 ms
in the earlier runs: the polling accounted for about 0.15 to 0.7 ms of it. K's p5 to p95 spread did not change, and at 2 ms
jitter the difference is inside the noise. The conclusions below replicate: T detected with 5 probes in 5 of 6 conditions
(58% in the relay-near-receiver placement at 2 ms jitter), TA in none.

A second artefact, found the same day: `write_frame` sent each frame as two TCP segments (length, then body), so the
application round trip waited for the later of two jittered packets in each direction while the TCP handshake used one
packet each way. This biases every application RTT, and so every gap, upward by roughly the expected maximum of two jitter
draws per direction; it affects absolute gap values in K, T and TA alike and does not change the comparisons. Fixed in PR #37.

## Result (run 47125694776)

Median gap, microseconds, and detection rate of a median-of-5 test at 1% false positives:

| placement (a, b) ms | jitter | K gap | T gap | TA gap | T detected (n=5) | TA detected (n=5) |
|---|---|---|---|---|---|---|
| (1, 8), relay near sender | 0.5 | 1246 | 34167 | 216 | 1.00 | 0.00 |
| (4.5, 4.5) | 0.5 | 1302 | 20134 | 337 | 1.00 | 0.00 |
| (8, 1), relay near receiver | 0.5 | 1334 | 6378 | -284 | 1.00 | 0.00 |
| (1, 8) | 2 | 2493 | 35947 | 859 | 1.00 | 0.00 |
| (4.5, 4.5) | 2 | 4047 | 23168 | -56 | 1.00 | 0.00 |
| (8, 1) | 2 | 3360 | 10504 | -432 | 0.71 | 0.00 |

Single-sample AUC of T's gap against K's: 0.86 to 1.00. Full tables: `report-j0.5.md`, `report-j2.md`.

## Reading

1. **A terminating relay is visible without any stored baseline.** In K the gap is only receiver processing
   (about 1.2 to 4 ms including jitter). In T the gap is the relay-to-receiver part of the path. With five probes the test
   detected T in every placement at 0.5 ms jitter and in all but the relay-near-receiver placement at 2 ms jitter (71%).
   This is the endpoint-side counterpart of Xue et al.'s observer-side fingerprint.
2. **The gap measures the relay's distance from the receiver, not from the sender.** T minus K is about 33 ms, 19 ms and
   5 ms for b = 8, 4.5 and 1 ms: twice the relay-to-receiver round trip, plus about 1 ms. Twice, because this test relay opens
   its upstream TCP connection after the first request, which costs one extra round trip. A relay with a pool of open
   upstream connections pays the round trip once, which halves the gap. A relay sitting next to the receiver produces a
   small gap in any case, as Xue et al. also report for proxies near the server.
3. **A relay that knows the test removes the signal completely.** Delaying its own SYN-ACKs by the gap makes the connect
   time look end to end. Detection fell to 0 in every condition. The relay controls the timing of the layer it terminates,
   so the "free" baseline is under the adversary's control. Its cost is only that new connections take longer to open,
   which the sender sees as a normal, longer path.
4. **The crude adaptive relay over-corrects.** TA's median gap is 1.0 to 4.1 ms *below* K's, because the relay also hid the
   receiver's processing time that K's gap contains. A two-sided test would catch this crude version (AUC of TA against K
   is 0.20 to 0.41, which is 0.59 to 0.80 when read the other way). A relay that subtracts a processing-time estimate
   would not be caught. We did not run that refinement; the argument is that the relay can measure the receiver's
   processing time the same way the sender does.
5. **What stays detectable after hiding is the absolute round trip.** TA's application RTT is 22 to 39 ms against K's 19 to
   22 ms. That difference is only usable with a baseline taken without the relay, which returns to S3a.

## What this changes in the characterisation

S3 splits in two:

- **S3a** (unchanged): a relay that terminates nothing the endpoint can time, present from first contact, gives no timing
  evidence without an outside baseline.
- **S3b** (new): a relay that terminates a layer the endpoint can time leaves a self-referential gap of about the
  relay-to-receiver round trip. The gap is reliable evidence against a relay that does not adapt, and **no evidence**
  against one that shapes its own handshake timing. So the cross-layer gap belongs in the "non-adaptive adversary" row of
  the assumption map, not in the "no assumption" row.

For PathGuard: the check is free (the TCP handshake happens anyway) and needs no stored state, so it is worth adding as a
**diagnostic that reports careless relays** (for example a misconfigured proxy), with documentation that says plainly it
is not a security control. That is an operational-track change and is not made on this branch.

## Limits

Synthetic namespaces on one host; normal jitter only; a user-space relay that adds about 1 ms and connects upstream lazily;
bootstrap over 300 samples per cell that are not fully independent; only TCP was tested (QUIC and TLS 1.3 handshakes, where the
transport handshake is end to end or merged with the cryptographic one, would behave differently and are untested); the
adaptive relay's delay was set from the experimenter's measurement, not from its own estimate.
