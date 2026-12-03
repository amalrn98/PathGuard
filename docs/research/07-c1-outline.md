# C1 outline: what endpoints can and cannot establish about a path

Status: draft outline, 2026-12-03 (session 2). Working title: *"What the Endpoints Can Know: Limits and Measurements
of Endpoint-Only Path Evidence"*. Format target: a systematisation-of-knowledge (SoK) style paper with
measurements. No claim of novelty is made for any single statement below; see section 9 for what is and is not
claimed, and `01-prior-art.md` for the comparison.

## 1. Problem

Two endpoints S and R want evidence about the path between them before S releases sensitive data. Path
validation systems (ICING, EPIC, PrivNPV, Symphony) give strong evidence but need on-path routers to participate,
and all of them leave copying by an on-path node out of scope. Today's Internet gives endpoints no such support.
The question is what endpoint-only evidence can establish, under which added assumption, and at what cost in
probes. A precise answer tells protocol designers which "path checks" are meaningful and which are theatre.

## 2. Model

- Endpoints S and R; S holds R's long-term key (pinned). A path is a sequence of nodes; adversarial nodes may
  collude.
- Adversary classes (from `02-assumption-map.md`): A0 passive tap; A1 transparent relay adding delay d >= 0;
  A1-T a relay that terminates a protocol layer (for example TCP) and relays the layer above unchanged; A2 active
  relay (drop, delay, reorder, replay, modify); A3 holds R's key or a credential S accepts.
- Endpoint view: the byte strings exchanged, their timing, loss and ordering, at every layer the endpoint can
  time (transport handshake, application request/reply).
- Evidence types considered: content checks, timing against a baseline, self-referential cross-layer timing,
  cross-path correlation, distance bounds, decoy-triggered alerts.

## 3. Statements (to be tightened into propositions with proofs)

| # | Statement | Proof status | Measurement |
|---|---|---|---|
| S1 | Against A0 and a zero-delay, non-terminating A1, every endpoint-only test has zero advantage: the endpoints' views are identical in distribution | Sketch; needs a formal view-equivalence argument including timing distributions | Trivial; shown implicitly by Exp. 1 at d = 0 |
| S2 | Against a non-terminating A1 with delay d and RTT jitter sigma, n probes give advantage at most TV(P^n, P_d^n); for a Gaussian location model n is about ((z_a + z_b) sigma / d)^2 | Standard (Le Cam / hypothesis testing); needs a citation, not a new proof | Exp. 1 (run 47110662166), heavy-tailed leg pending |
| S3a | Without a baseline taken in the adversary's absence, a non-terminating A1 present from first contact gives no timing advantage | Sketch; same structure as TOFU for keys | None needed |
| S3b | **New in session 2.** A1-T leaves a baseline inside the same connection: the terminated layer's round trip ends at the relay, the layer above ends at R. The gap is about the relay-to-R round trip plus relay processing, with no trusted history. The relay can hide it only by shaping its own handshake timing, which it controls | Argument; the "can hide" direction is constructive | Exp. 3 run 47125694776: non-adaptive relay detected with 5 probes in 5 of 6 conditions; adaptive relay (delays its SYN-ACKs) detected in none. Prior art Xue et al. NDSS 2025 (observer side), Benton and Bross 2013 |
| S4 | A small RTT bounds path length from above (c_f r / 2); a large RTT bounds nothing | Physics plus "cannot lie about lower latency" (Alibi Routing, section 4.1) | Not ours to measure; cite |
| S5 | With pinned-key authenticated encryption, A0 to A2 learn no content and cannot alter it undetected; what remains is metadata, availability and location. Under A3 no path measurement helps | Standard (AKE security) | Bench V1 to V5 (operational track) |
| S6 | Delay correlation between two paths detects shared queues but not shared nodes with separate queues, and an adversary controlling nodes on both paths can push the test either way | Argument plus Rai and Modiano's own minimal-topology non-identifiability | Exp. 2: shared-node blind spot in three runs (47116806993, 47120282798, 47124448494; AUC 0.58, 0.53, 0.53); shared last link detected (AUC 1.00); faked dependence moves disjoint paths into the shared-queue range by rank correlation (Spearman AUC 1.00 vs disjoint) |
| S7 | Decoys interleaved with data bound the exposure to a prompt A3 adversary that acts on what it reads at about (1-q)/q + r L (1-q) real units, and give nothing against a passive reader | Simulation (`06-c2-decoy-release.md`); bound needs a proof | Simulation only |

## 4. Measurements (all on GitHub Actions runners, network namespaces, netem)

1. **Exp. 1, timing limit** (`03-rtt-study.md`): detection threshold of a kernel forwarder versus jitter and probe count.
   Extension in session 2: Pareto-distributed jitter (heavy tail), to test whether the min statistic overtakes the mean.
2. **Exp. 2, independence** (`04-independence-study.md`): shared queue vs shared node vs disjoint. Extensions in session 2:
   shared last link only (case L); faked dependence by an adversary on two disjoint paths (case F).
3. **Exp. 3, cross-layer gap** (`08-cross-layer-study.md`, new): kernel forwarder vs TCP-terminating relay vs relay that
   delays its SYN-ACKs, at three relay placements and two jitter levels.
4. **Bench** (operational track): what pinned-key AKE plus the probe layer detects among A2 behaviours.

Known gaps in the measurements, to be stated in the paper: one machine class, synthetic delay, no real WAN, no wireless,
bootstrap independence assumptions. Real-host replication needs a decision from the owner (section 10).

## 5. Assumption map (the main table of the paper)

| Added assumption | What it lets endpoints establish | Against which adversary | Systems |
|---|---|---|---|
| None (pinned key) | Content confidentiality and integrity | A0 to A2 | Any AKE; PathGuard core |
| None, relay terminates a layer | Presence of a layer-terminating relay, unless it shapes handshake timing | A1-T, non-adaptive | Xue et al. 2025 (observer), Exp. 3 |
| Trusted RTT baseline | Presence of a relay adding delay at or above jitter, at n of order (z sigma / d)^2 probes | A1 with d >= sigma / sqrt(n) | ICRP, Exp. 1 |
| Speed-of-light bound and known locations | Path stays within a distance; avoids a far region | Any, but only geographically | Distance bounding, Alibi Routing |
| Cooperative cross-traffic, no adversary on the paths | Shared bottleneck queues between paths | None (benign setting) | Shared-bottleneck detection, Rai and Modiano 2019, Exp. 2 |
| k of n paths free of the adversary (assumed, not measured) | Confidentiality via threshold sharing | Adversary below threshold | Multipath secret sharing |
| Routers participate | Path compliance, authorisation, source authentication | A2 at a minority of positions; not copying | ICING, EPIC, PrivNPV, Symphony |
| Adversary acts on plaintext it reads | Bounded exposure before an alert | A3 that is prompt | Bowen et al. 2010, honeywords, C2 |

## 6. Comparison table against systems (from `01-prior-art.md`, all rows VERIFIED except VALNET)

Columns: needs routers; needs trusted baseline; needs location knowledge; detects relay; detects copying; gives content
protection. Rows: ICING, EPIC, PrivNPV, Symphony, QUIC path validation, ICRP, Alibi Routing, Xue et al. 2025, Rai and Modiano
2019, Bowen et al. 2010, PathGuard probes. To be filled in the draft; the key entry is that no row detects copying.

## 7. Consequences for protocol design

- Do not name endpoint probes "interception detection". Name what they detect: active manipulation (A2), and,
  if Exp. 3 holds, non-adaptive layer-terminating relays.
- A cross-layer gap check costs nothing extra (the transport handshake happens anyway) and needs no stored baseline.
  It is evidence against careless relays, not against an adversary who knows the check.
- Multipath designs must state disjointness as an assumption; measured independence cannot carry it.

## 8. Threats to validity

Synthetic networks; the user-space test relay and receiver polled their accept loops every 2 ms (fixed 2026-12-04; it added 0.15 to 0.7 ms to K's median gap in Exp. 3 without changing the conclusions, see the note in `08-cross-layer-study.md`), and the relay connects upstream lazily (Exp. 3 gap includes
one extra relay-to-receiver round trip that a pooling relay avoids); bootstrap windows; few runs per case in Exp. 2;
the adaptive relay in Exp. 3 uses a median measured by the experimenter, which a real relay would estimate itself.

## 9. Novelty position (to be revisited after Exp. 3 and before any drafting)

Not claimed as new: S1, S2, S4, S5 individually; the cross-layer idea (Xue et al. 2025); shared-bottleneck detection;
decoys (Bowen et al. 2010).
Possibly new, pending further search: (a) the single map from added assumptions to endpoint-provable properties,
including a measured threshold for each; (b) the endpoint-side, adversary-aware version of the cross-layer test,
with a measured evasion; (c) the shared-node blind spot and faked-dependence results stated as security limits of
measured path independence. Searches run in session 2 (Firecrawl web and paper search): "SoK path verification
endpoints cannot verify network path without router cooperation"; "limits of endpoint-only verification of network
path, impossibility of detecting transparent relay"; "what end hosts can and cannot verify about network paths";
"verifying path disjointness from end hosts adversarial"; "adversarial network tomography"; "detect TLS interception
proxy using timing"; "distance bounding noisy timing number of rounds". None returned a systematisation of this question.
Absence of hits is weak evidence; a reviewer search (ACM DL, IEEE Xplore, USENIX, NDSS proceedings by keyword) is still due.

## 10. Decisions needed from the owner (none blocking this outline)

- Real-host replication: free cloud VMs (time-limited free tiers need a card on most providers) or the owner's own machines.
- Venue and authorship, once the draft exists.
