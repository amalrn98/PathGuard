# Gap analysis and candidate directions (decision point)

Status: 2026-12-03, rows added in session 2. Based on `02-assumption-map.md` and Experiments 1 and 2. Prior-art coverage is still partial
(see `01-prior-art.md`); every "open" below is provisional until the full-text reading is done.

## What the evidence now says

| Question | Answer | Basis |
|---|---|---|
| Can endpoints alone detect a relay that only forwards? | No, with no added delay; the endpoints' views are identical | S1 (argument) |
| Can timing detect a relay that adds little delay? | Only above roughly the path's jitter, and only with tens to hundreds of probes and a trusted baseline | Experiment 1; ICRP for large detours |
| Can measured delay correlation show that paths have no common controller? | No. It finds shared queues, not shared nodes, and an adversary on both paths can also fake dependence | Experiment 2 (three runs, plus cases L and F in session 2) |
| Can an endpoint detect a relay with no stored baseline? | Only a relay that terminates a layer the endpoint can time, and only if the relay does not shape that layer's timing | Experiment 3 (session 2); Xue et al. NDSS 2025 |
| Does heavy-tailed jitter change the timing limit? | Not the order of magnitude; it makes the minimum statistic competitive | Experiment 1 extension (session 2) |
| Does a pinned-key authenticated exchange already stop reading and tampering by A0 to A2? | Yes | S5; bench V1 to V5 on clean and wan |
| What does PathGuard's probe layer add on top? | Detection of active manipulation (tamper, replay, forge, duplicate) before release, and fail-closed release | Bench |

So "verify the path before release" from the endpoints alone gives no new confidentiality against forwarding relays,
because authenticated encryption already covers that. The relay's remaining power is metadata, availability and location.
The remaining open threat with real consequences is **A3**: an adversary that can read plaintext (a compromised or coerced
receiver key, a TLS-terminating middlebox the client was made to trust, a mis-issued certificate).

## Candidate directions

### C1. Characterisation result (systematisation of knowledge and measurements)
Claim: a precise map of what endpoint-only path evidence can establish, with three results: an indistinguishability
argument for forwarding relays; a measured and modelled lower bound on probes needed to detect a delay of d at jitter
sigma (n of about ((z_alpha + z_beta) sigma / d) squared); and the shared-node blind spot of independence measurement. Each is mapped
to the added assumption that would lift it (timing baseline, witnesses, router cooperation, adversary budget).
- Novelty risk: medium. Parts are known folklore; the value is in the precise statements, the measurements and the
  mapping, and in tying them to ICING, EPIC, Symphony, ICRP and Alibi Routing on equal terms.
- Feasibility: high. Most experiments exist; needs full prior-art reading, tighter proofs and real-host replication.
- Outcome type: brief outcome 5 ("a guarantee is impossible under stated assumptions"), publishable as a measurement or SoK paper if rigorous.

### C2. Plaintext-access detection with bounded exposure (A3)
Claim to test: interleave the real payload with indistinguishable decoy units that carry canary material (credentials,
URLs, tokens) and release in rounds. An adversary that *acts on* what it reads triggers a canary with a probability that
can be bounded as a function of the decoy ratio and of how much it acts on before a trigger stops release. The property is
"exposure before detection is bounded", not "interception is detected".
- Known hard limit: a purely passive reader that never acts on the data is not detected. This must be stated in the claim.
- Novelty risk: medium to high. Honeytokens, canary tokens and cut-and-choose are all old. The possible gap is a formal
  exposure bound for in-transit plaintext access combined with staged release. Needs a targeted prior-art search before any work.
- Feasibility: medium. The repository already has canaries and a canary service.

### C3. Witness-attested detour bound
Claim to test: independent vantage points measure RTT to both endpoints. Speed-of-light bounds then give a verifiable statement
of the form "the session's path cannot include a detour longer than X km" or "cannot pass through region R".
- Novelty risk: high. Alibi Routing and constraint-based geolocation cover most of it.
- Feasibility: medium. Needs witnesses on separate real hosts, which we do not have at zero cost (RIPE Atlas needs credits;
  volunteer peers need recruiting).

### C4. Stop the research track
Ship PathGuard as what it now demonstrably is: a fail-closed, pinned-key transfer tool with active-tampering detection
and honest documentation of its limits, and put no further research effort in.

## Recommendation

C1 as the main deliverable, with C2 investigated in parallel only after a prior-art search confirms the gap. C1 is
defensible with the evidence in hand and loses nothing if C2 fails. C3 is the weakest on novelty and the costliest to test.
