# C2: decoy-interleaved staged release against a plaintext reader (prior art and first model)

Status: 2026-12-03. Prior-art check done before building anything, as agreed in `05-gap-analysis.md`.
Simulation: `testing/research/c2_exposure_sim.py` (output reproduced below, 4000 trials per row).

## Threat it targets

A3: a party that can read the plaintext of a session, for example a holder of a compromised receiver key, a
TLS-terminating middlebox the client was made to trust, or a compromised receiver host. Path probes and
authenticated encryption do nothing against A3 by construction.

## Prior art found

| Work | What it does | Relation to C2 |
|---|---|---|
| Bowen et al., "Automating the Injection of Believable Decoys to Detect Snooping", WiSec 2010 | Injects believable bait flows (POP3, SMTP, IMAP, FTP credentials) into a wireless network and detects eavesdroppers when the bait is used. Believability measured by a user study | Closest prior work. Detection by use of injected bait in transit is theirs. Differences: their bait travels in separate flows, in cleartext networks, with no tie to one session, no release gating and no exposure bound |
| Juels and Rivest, "Honeywords", CCS 2013 | Stores k-1 decoy passwords next to each real one; a login with a decoy reveals a breach | Same detection-probability structure (attacker picks among indistinguishable items). Wang et al. (NDSS 2018) showed that generating decoys that are really indistinguishable is the hard part |
| DeBlasio et al., "Tripwire", IMC 2017 | Unique honey accounts registered at websites; a login to one reveals that the site was breached | Detection by credential use, at the level of a whole service rather than a session |
| TLS interception measurement (e.g. Cloudflare's MALCOLM and MITMEngine, OONI TLS middlebox test) | Detect interception from handshake fingerprints | Detects the presence of a middlebox, not use of the plaintext |

Conclusion: detecting a plaintext reader through decoys that it later uses is established. The parts not found so far are
(1) decoys interleaved *inside one authenticated session's payload*, (2) release gated on the absence of a trip, and (3) a
stated exposure bound. These are a modest extension, not a new principle.

## First model

The payload is m real units mixed with d decoy units in uniformly random order (decoy share q = d/(m+d)), released in rounds of r
units. A canary trip is seen by the sender L rounds after it happens, and release stops then.

- An adversary that acts on every unit it receives, in order, acts on a geometric number of real units before its first decoy, with mean (1-q)/q.
  The simulation matches this for r = 1, L = 1 (for example 3.0 at q = 0.25).
- Round size and detection latency add roughly r * L * (1 - q) units on top (q = 0.25: 7.8 with r = 10, L = 1; 23.0 with r = 10, L = 3).

## What the simulation shows against stronger adversaries

1. **Selective adversary** (acts on 20% of units). At q = 0.05 it was detected in only 67% of sessions and 64 of 100 real units were released
   on average. At q = 0.1, 92% detection. Decoy share has to be high (q of 0.25 or more) before detection is near certain.
2. **Patient adversary** (not simulated, follows directly): one that reads everything and acts only after release ends defeats staging completely.
   It is still detected *afterwards* if it ever acts on a decoy, but by then it has the whole payload.
3. **Purely passive reader**: never detected.
4. **Indistinguishability** is assumed throughout. In practice it depends on the application data, and the honeyword literature shows it is the hard part.

## Assessment

The property C2 can honestly claim is narrow: "an adversary that acts on what it reads, promptly and without being able to tell decoys from
real units, is detected after about (1-q)/q + r*L*(1-q) real units in expectation, and release stops." It gives no protection against patient
or passive readers, and none if decoys are distinguishable. Prior art covers the core idea.

Recommendation: do not make C2 the main research contribution. Include this model and its limits as the A3 entry of the C1 characterisation.
Keep PathGuard's existing canary mechanism, documented with exactly this scope.

## Simulation output (m = 100 real units)

| decoy share q | act prob a | round size r | latency L | mean real acted on | (1-q)/q | mean real released | P(detected) |
|---|---|---|---|---|---|---|---|
| 0.05 | 1.0 | 10 | 1 | 21.3 | 19.0 | 21.3 | 1.000 |
| 0.05 | 1.0 | 1 | 1 | 16.7 | 19.0 | 16.7 | 1.000 |
| 0.05 | 1.0 | 10 | 3 | 40.6 | 19.0 | 40.6 | 1.000 |
| 0.05 | 0.2 | 10 | 1 | 12.7 | 19.0 | 63.9 | 0.672 |
| 0.05 | 0.2 | 1 | 1 | 12.6 | 19.0 | 62.4 | 0.671 |
| 0.05 | 0.2 | 10 | 3 | 15.1 | 19.0 | 75.5 | 0.673 |
| 0.1 | 1.0 | 10 | 1 | 13.2 | 9.0 | 13.2 | 1.000 |
| 0.1 | 1.0 | 1 | 1 | 8.2 | 9.0 | 8.2 | 1.000 |
| 0.1 | 1.0 | 10 | 3 | 31.3 | 9.0 | 31.3 | 1.000 |
| 0.1 | 0.2 | 10 | 1 | 8.5 | 9.0 | 42.7 | 0.916 |
| 0.1 | 0.2 | 1 | 1 | 7.7 | 9.0 | 38.3 | 0.915 |
| 0.1 | 0.2 | 10 | 3 | 11.6 | 9.0 | 58.3 | 0.925 |
| 0.25 | 1.0 | 10 | 1 | 7.8 | 3.0 | 7.8 | 1.000 |
| 0.25 | 1.0 | 1 | 1 | 3.0 | 3.0 | 3.0 | 1.000 |
| 0.25 | 1.0 | 10 | 3 | 23.0 | 3.0 | 23.0 | 1.000 |
| 0.25 | 0.2 | 10 | 1 | 3.7 | 3.0 | 18.3 | 0.999 |
| 0.25 | 0.2 | 1 | 1 | 2.9 | 3.0 | 14.4 | 1.000 |
| 0.25 | 0.2 | 10 | 3 | 6.7 | 3.0 | 33.6 | 0.999 |
| 0.5 | 1.0 | 10 | 1 | 5.0 | 1.0 | 5.0 | 1.000 |
| 0.5 | 1.0 | 1 | 1 | 1.0 | 1.0 | 1.0 | 1.000 |
| 0.5 | 1.0 | 10 | 3 | 15.0 | 1.0 | 15.0 | 1.000 |
| 0.5 | 0.2 | 10 | 1 | 1.5 | 1.0 | 7.6 | 1.000 |
| 0.5 | 0.2 | 1 | 1 | 1.0 | 1.0 | 4.9 | 1.000 |
| 0.5 | 0.2 | 10 | 3 | 3.5 | 1.0 | 17.8 | 1.000 |
