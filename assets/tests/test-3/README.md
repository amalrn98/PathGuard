# Test 3: network bench run 47131782284 (2026-12-03), flood stage

Network bench on `operational-prototype` at commit 7f3e2d4: the code of test-2 plus the per-source-IP hello limit,
`SendError::Busy`, and a new flood stage. This is the last run **before** findings were split into alerts and
path-quality notes (PR #31), so its false-alert rates count every finding, as in test-2. Raw data in `run-47131782284/`.

## Flood stage

An unauthenticated attacker floods hellos at 400 per second from its own address while an honest sender sends 40
payloads over a direct link. "Reached" is ground truth from the receiver log.

| Profile | No per-IP limit: reached | Per-IP limit (64 per 10 s): reached |
|---|---|---|
| clean | 5.0% | 100% |
| wan (20 ms, 0.5% loss) | 20.0% | 100% |
| lossy (20 ms, 5% loss) | 57.5% | 100% |

The per-IP limit restores honest delivery from a single flooding source in every profile. Without it, the global
handshake budget is used up by the flood. (Under loss the flood itself is slowed, so more honest sends get through.)
A distributed flood from 4 or more addresses is not covered by this test and can still exhaust the global budget
(`docs/THREAT_MODEL.md`).

## Invariant V3 failures are a harness artefact

V3 failed with 1 (clean), 2 (wan) and 4 (lossy) mismatches. Every mismatch is in the `flood-nolimit` cell. The flood
receiver appended to the same `receiver.log` as the main receiver, which wrote at its own file offset and overwrote
the flood receiver's lines, including `delivered` lines. In the clean profile the overwritten region is visible (a
corrupted stats line), and the flood receiver's own counter shows `delivered n=2` and `n=3` after the lost `n=1`.
Fixed in PR #31 (each flood receiver writes its own log); the next run, 47136952750 (test-4), passes V3 in every
completed profile.

## Other results

Honest false-alert rates match test-2 within noise (for example lossy, single path, balanced: 15.8% here, 23.2% in
test-2). All other invariants passed. These rates are the "before" numbers for the alert-class change; see test-4.
