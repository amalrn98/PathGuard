# What an endpoint can establish: assumption map and impossibility note

Status: working draft for review. The statements below are intended to be provable. Proof sketches
are given; none has been machine-checked or independently reviewed. This is not a security proof of
the PathGuard implementation.

## Model

Two endpoints S and R. S holds R's long-term public key (pinned). The network is a graph of nodes
that may be adversarial. Adversary classes, in increasing power:

- A0, passive tap: copies packets, adds no delay or loss.
- A1, transparent relay: forwards every packet unmodified, possibly with added delay d >= 0, and may copy.
- A2, active relay: may drop, delay, reorder, replay or modify.
- A3, key compromise: holds R's private key or a certificate S accepts.

## Statements

**S1 (indistinguishability of a transparent relay).** Let T be the set of byte strings S and R
exchange. Under A1, T is identical to its value without the relay. Any difference observable by S or
R is therefore a difference in timing, loss, ordering or other side information, not in content. With
d = 0 and no loss, nothing differs, so no endpoint-only protocol has detection advantage above zero
against A0 or a zero-delay A1. Proof sketch: the relay is a function from input stream to the same
output stream; the endpoints' views are equal.

**S2 (timing bound).** Suppose S has a baseline RTT distribution P without the relay, and the relay
shifts RTT by d. After n independent samples, the best possible detection advantage is bounded by the
total variation distance between P^n and its shifted version. That distance tends to 0 as d/sigma
tends to 0, where sigma is the jitter scale. Detection of delay-adding relays is therefore a
statistical question with a hard limit, not a protocol-design question. This is the regime ICRP works in.

**S3a (baseline problem).** If a relay that terminates no layer S can time is present when S first
measures, the baseline already includes d, and S2 gives no advantage. A timing baseline needs the same
first-contact trust that key pinning needs. It can be replaced by a physical bound only in one direction.

**S3b (self-referential baseline, added in session 2).** A relay that terminates a layer S can time (for
example TCP) gives S a baseline inside the same connection: the terminated layer's round trip ends at the
relay, the next layer's ends at R. The gap is about the relay-to-R round trip. Experiment 3
(`08-cross-layer-study.md`) detects a non-adaptive TCP-terminating relay with five probes in five of six
conditions, and detects nothing once the relay delays its own SYN-ACKs by the gap. The relay controls the
timing of the layer it terminates, so this evidence holds only against a relay that does not adapt.
Prior art: Xue et al., NDSS 2025 (observer side); Benton and Bross 2013.

**S4 (the provable direction).** If the measured RTT is at most r, then the responder and any relay on
the path are within c_f * r / 2 of S, where c_f is signal speed in fibre or free space. A small RTT
therefore bounds path length from above. A large RTT bounds nothing. This is distance bounding and
alibi routing; what it proves is proximity or region avoidance, not absence of an observer.

**S5 (what pinning already gives).** Under A0, A1 and A2, with an authenticated key exchange against a
pinned key, the adversary learns no payload content and cannot alter it undetected. What remains is
metadata (sizes, timing, endpoints), availability (drop, delay) and route properties. Under A3, none of
this holds, and no path measurement helps.

## Consequence for naming

"Interception detection" is not a property any endpoint-only protocol can have against A0 or a
zero-delay A1 (S1). "Relay detection" has a meaning only relative to a delay bound and a trusted
baseline (S2, S3). Those names should not be used for the current PathGuard probes. What the current
probes do detect is active manipulation (A2): tampering, replay, forged and duplicated replies. The
bench confirms this and shows that the baseline policy, which sends no probes, detects none of them.

## Assumption map

| Added assumption | Property it can support | Prior art to compare |
|---|---|---|
| None (pinned key only) | Confidentiality and integrity against A0, A1, A2 | Any authenticated key exchange |
| Trusted RTT baseline | Detection of relays adding delay above jitter | ICRP |
| None, but the relay terminates a timed layer and does not adapt | Detection of the relay from the cross-layer gap | Xue et al. 2025; Experiment 3 |
| Known locations plus RTT upper bound | Path stays within a distance; avoids far regions | Distance bounding, Alibi Routing |
| k of n paths free of the adversary | Confidentiality via threshold sharing | Multipath secret sharing |
| Routers cooperate | Path validation, ordered compliance | ICING, EPIC, PrivNPV, Symphony |
| Quantum channel | Tap detection | QKD, out of scope here |
| Trusted witness or measurement platform | Independent evidence about route | To be surveyed |

## Candidate hypotheses (untested)

**H1, measured path independence gating threshold disclosure. Status: refuted for the security claim by Experiment 2 (`04-independence-study.md`): a shared node with per-path queues is indistinguishable from disjoint paths.** Replace declared hop lists with
independence estimates from correlated delay and loss across paths, and release secret shares only
when the estimate supports a stated bound on the probability that one adversary sits on k paths.
Open question: whether a useful bound exists against an adversary who knows the test and shapes its
traffic to look independent. If not, the result is a negative one and worth recording.

**H2, sequential relay test with a calibrated false-positive rate. Status: Experiment 1 (`03-rtt-study.md`) shows the detectable delay is bounded below by jitter and probe count, so H2 can only refine ICRP's regime, not reach sub-millisecond forwarders.** Treat the RTT test as a
sequential probability ratio test with an explicit alpha and beta, a baseline refreshed under a
poisoning model, and per-path state. Open question: what it adds over ICRP's decision function.

**H3, canary detection of plaintext access.** Plant decoys that only a party reading plaintext would
touch. Meaningful only under A3 or a TLS-terminating middlebox. The scope is narrow and should be
stated as narrow.

## Planned experiments to falsify these

- Netns bench with a zero-delay relay and with a relay adding 0.1, 0.5, 1, 5 ms under measured jitter,
  to find where S2 turns detection into noise. Report ROC curves, not thresholds.
- Two correlated-path topologies (shared bottleneck, shared access link) versus disjoint, to measure
  whether delay and loss correlation separates them, and at what sample size.
- An adaptive adversary that injects matching cross-traffic to fake independence or fake dependence.
