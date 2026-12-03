# Prior art for endpoint path evidence (working table)

Status: draft, 2026-12-03. Rows marked VERIFIED were read by the author from the source listed.
Rows marked LISTED come from the project brief and have not yet been re-read. No novelty claim is
made anywhere in this repository until every LISTED row is VERIFIED and compared in detail.

## Closest systems

| System | Status | What it establishes | Needs router cooperation | Key assumption | What it cannot establish |
|---|---|---|---|---|---|
| ICRP (Arfaoui et al., Cryptography 2022, https://www.mdpi.com/2410-387X/6/4/52) | VERIFIED (abstract, protocol and RTT sections) | Detection of a relay that adds measurable round-trip delay, using a distance-bounding style challenge-response and a decision function over an RTT sample | No ("no software updates are required for intermediate network nodes") | A trusted baseline RTT sample between the two nodes, taken without an adversary; relay delay larger than jitter | A relay that adds delay below the jitter scale; an adversary present when the baseline was taken. Tunable threshold trades false positives against missed relays (stated by the authors) |
| Alibi Routing (Levin et al., SIGCOMM 2015, https://dl.acm.org/doi/10.1145/2785956.2787509) | VERIFIED (abstract and summaries only) | "Proofs of avoidance": evidence that a packet and its response avoided a user-specified geographic region, from latency bounds through chosen relays | Uses an overlay of cooperating peers, not routers | Speed-of-light bound; known relay and region locations; relays are honest enough to forward | Avoidance only of a named region; says nothing about observers outside it |
| Path validation survey (Bu et al., arXiv 1804.03385) | VERIFIED (abstract only) | Taxonomy; argues enforcement and verification of paths are both missing in the current Internet | n/a | n/a | Full text not yet read; need its classification of which schemes fall short and why |
| ICING (Naous et al., CoNEXT 2011) | LISTED | Path consent and compliance via cryptographic proofs by on-path nodes | Yes | Participating nodes | Endpoint-only setting |
| QUIC path validation (RFC 9000) | LISTED | Reachability and address ownership at a new path | No | None beyond reachability | Anything about intermediaries |
| PrivNPV (2020) | LISTED | Privacy-preserving path validation | Yes | Participating routers | Endpoint-only setting |
| VALNET | NOT LOCATED (one search returned only unrelated VANET papers) | Per the brief: privacy-preserving multipath validation | To be checked | To be checked | Need the exact title or a link from the owner of the notes |
| EPIC (2020) | LISTED | Per-packet origin and path authentication | Yes | Participating routers | Endpoint-only setting |
| Symphony (He et al., NDSS 2024, https://www.ndss-symposium.org/wp-content/uploads/2024-104-paper.pdf) | VERIFIED (search excerpt only) | End-hosts specify forwarding paths and verify that traffic followed them, at scale | Yes (path validation by on-path routers) | Participating routers | Endpoint-only setting; full text and formal model not yet read |
| Shared bottleneck detection (many papers, e.g. arXiv 1812.05816 and passive delay-shape methods) | Search hits only, not read | Whether two flows share a congested link, inferred from delay trend, loss or rate correlation; built for MPTCP and multipath QUIC congestion control | No | Non-adversarial endpoints and traffic | Detects shared queueing, not shared ownership. A node that sits on two paths without being their bottleneck is invisible to it. No adversarial model |
| Secure multipath with secret sharing (many papers, mostly MANET and key exchange; e.g. "Redundant multipath PQC key exchange using Shamir's Secret Sharing") | Search hits only, not read | Confidentiality when an adversary controls fewer than k of n disjoint paths | No | Paths are disjoint, adversary budget below threshold | How disjointness is established is usually assumed, not measured |

## Decoy and canary prior art (for C2)

| System | Status | Relation |
|---|---|---|
| Bowen et al., Automating the Injection of Believable Decoys to Detect Snooping, WiSec 2010 | VERIFIED (full text) | Bait flows injected into a network detect eavesdroppers who use the bait. Closest prior work to C2 |
| Juels and Rivest, Honeywords, CCS 2013 | VERIFIED (abstract) | Indistinguishable decoy passwords; detection-probability structure C2 shares |
| Wang et al., A Security Analysis of Honeywords, NDSS 2018 | VERIFIED (abstract) | Decoy generation that is really indistinguishable is hard |
| DeBlasio et al., Tripwire, IMC 2017 | VERIFIED (abstract) | Honey accounts reveal site compromise when used |

## Observations so far

1. The closest published idea to "detect a transparent relay from the endpoints" is ICRP. It does not
   claim to detect a zero-delay relay; its guarantee is conditional on a trusted baseline and on the
   relay delay exceeding jitter. PathGuard's current probes carry no timing guarantee of this kind.
2. Provable statements from timing come from the direction "a small RTT bounds how far away the
   responder, and any detour, can be" (distance bounding, alibi routing). A large RTT proves nothing.
3. Measuring path sharing from delay and loss is an established topic in congestion control, so the measurement is not new. Whether it can bear security weight against an adversary who sits on several paths without causing shared congestion is a different question, and the answer is probably no for a single shared node. This limits H1 and should be tested before building on it.
4. Threshold secret sharing across paths is old. What is usually left as an assumption is that the
   paths are independent. That assumption is the possible gap, and it is not yet shown to be open.

## To do before any novelty claim

- Read the full text of ICRP, Alibi Routing, the path validation survey, ICING, PrivNPV, VALNET, EPIC, Symphony.
- Search for work on measured (not declared) path independence: shared-congestion detection,
  network tomography, correlated-loss inference, and any use of it to gate disclosure.
- Search for statistical or sequential tests for relay detection under jitter (sequential probability ratio tests).
- Search patents on probe-based interception detection.
