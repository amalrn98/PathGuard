# Prior art for endpoint path evidence (working table)

Status: updated 2026-12-03 (session 2). Rows marked VERIFIED were read from the source listed; the extent of the
reading is stated in each row (full text, or named sections).
Rows marked LISTED come from the project brief and have not yet been re-read. No novelty claim is
made anywhere in this repository until every LISTED row is VERIFIED and compared in detail.

## Closest systems

| System | Status | What it establishes | Needs router cooperation | Key assumption | What it cannot establish |
|---|---|---|---|---|---|
| ICRP (Arfaoui et al., Cryptography 2022, https://www.mdpi.com/2410-387X/6/4/52) | VERIFIED (abstract, protocol and RTT sections) | Detection of a relay that adds measurable round-trip delay, using a distance-bounding style challenge-response and a decision function over an RTT sample | No ("no software updates are required for intermediate network nodes") | A trusted baseline RTT sample between the two nodes, taken without an adversary; relay delay larger than jitter | A relay that adds delay below the jitter scale; an adversary present when the baseline was taken. Tunable threshold trades false positives against missed relays (stated by the authors) |
| Alibi Routing (Levin et al., SIGCOMM 2015, https://www.cs.umd.edu/~dml/papers/alibi_sigcomm15.pdf) | VERIFIED (full text, sections 1 to 6) | "Proofs of avoidance": a packet and its reply did not pass through a forbidden region F, shown by a relay's MAC plus timing inequalities that a detour through F would violate (section 3.1, Eq. 1) | Overlay of cooperating peers; no router changes, no PKI, no clock synchronisation (section 1) | Speed-of-light lower bound on latency; attackers "cannot lie about having lower latency" (section 4.1); approximate known locations | Detection, not prevention; does not show that no adversary sees a copy of the packet (sections 2, 5); users inside or near F get no alibi. Note: Chagnon et al. 2025 describe Alibi Routing as needing synchronised clocks, which the original paper says it does not |
| Path validation survey (Bu et al., arXiv 1804.03385, 2018) | VERIFIED (abstract, introduction, sections 3 and 6 via passage reading) | Taxonomy of path enforcement and path verification; states that once packets depart, neither source nor destination can enforce or verify the path in today's Internet | n/a | n/a | Its classification assumes protocol support at routers ("routers need to be upgraded"); it does not treat endpoint-only evidence (timing, tomography) as a category |
| Path validation survey (Chagnon, Thiry-Atighehchi, Chalhoub, Computer Networks 256, 2025, https://hal.science/hal-04928484) | VERIFIED (full text searched for endpoint-only methods) | Recent taxonomy (traffic alteration, path verification, BGP variants) framed around digital sovereignty | n/a | n/a | Mentions timing only as a mitigation (ICRP, Alibi Routing, distance bounding, section 6.4). Gives no characterisation of what endpoints alone can establish. This is the closest recent survey and it leaves C1's question open |
| ICING (Naous et al., CoNEXT 2011, http://conferences.sigcomm.org/co-next/2011/papers/1569469793.pdf) | VERIFIED (full text, sections 1, 2, 3.5, 6.1, 7) | Path consent (every node on the path approved it) and path compliance (each node can check that the packet followed the approved path in order) | Yes: ICING nodes add and check proofs; layer-3 deployment at provider ingress | Some providers and nodes may be adversarial and collude (section 2.3) | Copying: "ICING nodes can copy packets and send them elsewhere" (section 2.2); no confidentiality claim (section 7); a sender cannot locate a fault unless on-path nodes signal it. About 23% bandwidth overhead on a CAIDA trace |
| QUIC path validation (RFC 9000, section 8.2) | VERIFIED (section 8.2) | That packets sent on a path reach the peer, used against source-address spoofing during migration | No | None beyond reachability | Nothing about intermediaries; it does not even validate the return direction on its own (section 8.2) |
| PrivNPV (Sengupta, Li, Bu, Deng, ACM TOIT 20(1), 2020; ePrint 2019/407) | VERIFIED (full text, sections 2 to 6) | Path validation with path privacy and index privacy; destination learns the full path and authenticates the source | Yes, every on-path node; plus a trusted Key Generation Center (section 2.3) | Source and destination honest; Byzantine colluding intermediate nodes | Two adjacent colluding nodes can always pass the check (path detour); no delivery guarantee; payload confidentiality optional; KGC compromise not analysed |
| VALNET | NOT LOCATED (searches in session 1 and 2 returned no match) | Per the brief: privacy-preserving multipath validation | To be checked | To be checked | Need the exact title or a link from the owner of the notes |
| EPIC (Legner, Klenze, Wyss, Sprenger, Perrig, USENIX Security 2020) | VERIFIED (full text, sections 2, 4, 5, 7) | L1: path authorisation and replay suppression; L2: source and packet authentication at the destination; L3: path validation by source and destination using confirmations from routers | Yes: AS border routers holding AS keys, DRKey key servers, secure control plane (SCION) | Localised Dolev-Yao attacker at compromised, colluding ASes (section 5.1); path validation needs honest ASes at specific positions | "network-layer authentication does not replace the security offered by higher-layer protocols such as TLS" (section 2.1); no confidentiality; fault localisation out of scope; intra-AS excluded |
| Symphony (He, Fu, Bu, Zhou, Miao, Ren, NDSS 2024, https://www.ndss-symposium.org/wp-content/uploads/2024-104-paper.pdf) | VERIFIED (full text) | Path validation over groups of packets, with hop-wise validation by on-path routers | Yes: routers and end-host stacks updated; centralised authority or collaborating routers for path authorisation | Trusted source sharing keys with each router; Dolev-Yao attacker at routers | Copying out of scope (the attacker "copies packets ... for traffic monitoring", section II-C); no collusion analysis; one lost packet fails the group; proofs are case-based, not machine-checked |
| Topology discovery using path interference (Rai and Modiano, arXiv 1903.07118, 2019) | VERIFIED (sections I to III) | From end nodes only, whether two paths intersect, by regressing one tunnel's delay on the other tunnel's packets in flight | No | Each node keeps one FIFO queue per outgoing link; cooperative traffic | Its model only sees interference through shared link queues, which matches our Experiment 2 result that a shared node with separate queues is invisible. Its own section II-C notes that different topologies give the same interference matrix. No adversarial model |
| Network tomography under manipulation (topology obfuscation: e.g. RoTO, arXiv 2508.12852, 2025; SecureNT, arXiv 2412.08177; and the delay-manipulation defences they cite) | VERIFIED (abstracts only) | The reverse direction: network operators deliberately alter probe delays to mislead end-to-end topology inference | No | Operator controls the nodes | Direct evidence that on-path nodes can shape the delay statistics that independence tests rely on; supports treating measured independence as adversary-controllable |
| Shared bottleneck detection (many papers, e.g. arXiv 1812.05816 and passive delay-shape methods) | Search hits only, not read | Whether two flows share a congested link, inferred from delay trend, loss or rate correlation; built for MPTCP and multipath QUIC congestion control | No | Non-adversarial endpoints and traffic | Detects shared queueing, not shared ownership. A node that sits on two paths without being their bottleneck is invisible to it. No adversarial model |
| Secure multipath with secret sharing (many papers, mostly MANET and key exchange; e.g. "Redundant multipath PQC key exchange using Shamir's Secret Sharing") | Search hits only, not read | Confidentiality when an adversary controls fewer than k of n disjoint paths | No | Paths are disjoint, adversary budget below threshold | How disjointness is established is usually assumed, not measured |

## Timing-based relay and proxy detection without router cooperation

| System | Status | What it shows | Baseline needed | Limit |
|---|---|---|---|---|
| Xue, Stanley, Kumar, Ensafi, The Discriminative Power of Cross-layer RTTs in Fingerprinting Proxy Traffic, NDSS 2025 | VERIFIED (full text) | An observer between client and proxy sees a transport RTT that ends at the proxy and an application RTT that runs end to end; the difference fingerprints proxies (section IV) | Self-referential within one flow, with a population-calibrated threshold (15 ms) | Observer-side, for censorship; proxies near the server, CDNs and delayed-ACK shaping weaken it; TLS-terminating MITM proxies excluded from scope; IP-level forwarders not addressed |
| Benton and Bross, Timing Analysis of SSL/TLS Man in the Middle Attacks, arXiv 1308.3559, 2013 | VERIFIED (full text) | MITM tools that accept TCP at once and forge certificates move delay from the TCP RTT into the certificate time | Per-site baseline taken without attack | Three tools on a LAN; authors say they have no true-negative method; certificate time varies widely across servers |
| 5G CATS (Rajaraman et al., arXiv 2611.13437, 2026) | VERIFIED (abstract only) | Jitter in honest replies forces a distance-bounding verifier to loosen its timeout, which gives a relay slack | Trusted landmark | Hardware setting, not endpoint software |

These make one refinement to S3 necessary: a relay that **terminates** a protocol layer gives the endpoint a
baseline inside the same connection (the terminated layer's round trip), so S3's "no trusted baseline, no timing
evidence" applies only to relays that do not terminate any layer the endpoint can time. Experiment 3 measures
this and an adversary that hides it.

## Decoy and canary prior art (for C2)

| System | Status | Relation |
|---|---|---|
| Bowen et al., Automating the Injection of Believable Decoys to Detect Snooping, WiSec 2010 | VERIFIED (full text) | Bait flows injected into a network detect eavesdroppers who use the bait. Closest prior work to C2 |
| Juels and Rivest, Honeywords, CCS 2013 | VERIFIED (abstract) | Indistinguishable decoy passwords; detection-probability structure C2 shares |
| Wang et al., A Security Analysis of Honeywords, NDSS 2018 | VERIFIED (abstract) | Decoy generation that is really indistinguishable is hard |
| DeBlasio et al., Tripwire, IMC 2017 | VERIFIED (abstract) | Honey accounts reveal site compromise when used |

## Observations so far

0. Session 2 reading: every path-validation system read in full (ICING, EPIC, PrivNPV, Symphony) needs on-path
   participation, and each one states that copying by an on-path node is out of scope. None claims anything about
   an endpoint-only setting. Neither survey (Bu et al. 2018, Chagnon et al. 2025) treats endpoint-only evidence as
   a category. No systematisation of endpoint-only limits was found in four targeted searches (session 2 log in
   `07-c1-outline.md`). This lowers, but does not remove, the novelty risk for C1: the individual statements are
   known or folklore, and the contribution must be the precise mapping and the measurements.
1. The closest published idea to "detect a transparent relay from the endpoints" is ICRP. It does not
   claim to detect a zero-delay relay; its guarantee is conditional on a trusted baseline and on the
   relay delay exceeding jitter. PathGuard's current probes carry no timing guarantee of this kind.
2. Provable statements from timing come from the direction "a small RTT bounds how far away the
   responder, and any detour, can be" (distance bounding, alibi routing). A large RTT proves nothing.
3. Measuring path sharing from delay and loss is an established topic in congestion control, so the measurement is not new. Whether it can bear security weight against an adversary who sits on several paths without causing shared congestion is a different question, and the answer is probably no for a single shared node. This limits H1 and should be tested before building on it.
4. Threshold secret sharing across paths is old. What is usually left as an assumption is that the
   paths are independent. That assumption is the possible gap, and it is not yet shown to be open.

## To do before any novelty claim

- Done in session 2: Alibi Routing, the 2018 survey (key sections), ICING, PrivNPV, EPIC, Symphony, QUIC section 8.2.
  Still open: VALNET (not located), ICRP's evaluation section, shared-bottleneck papers in full.
- Search for work on measured (not declared) path independence: shared-congestion detection,
  network tomography, correlated-loss inference, and any use of it to gate disclosure.
- Search for statistical or sequential tests for relay detection under jitter (sequential probability ratio tests).
- Search patents on probe-based interception detection.
