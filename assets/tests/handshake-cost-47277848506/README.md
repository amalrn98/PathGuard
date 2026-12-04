# Handshake cost after the post-quantum handshake (issue #26)

Run 47277848506 of `.github/workflows/handshake-cost.yml` on branch `chore/dos-budget-26` at commit `f1c9f9f` (`main` after
PR #43). GitHub-hosted runner, 4 vCPU AMD EPYC 7763, Rust 1.97.0 (`environment.txt`). `examples/handshake_cost.rs` run three
times (`run-1.txt` to `run-3.txt`), 400 timed iterations per line after 20 warm-up iterations. Times are wall-clock per call
on one thread. Files copied from branch `handshake-cost-47277848506` and checked against their git blob hashes.

## Results (medians in microseconds; range over the three runs)

| Measurement | Median | p90 |
|---|---|---|
| Hybrid sign (Ed25519 + ML-DSA-65) | 886 to 1120 | 2576 to 2813 |
| Hybrid verify, both halves valid | 340 to 346 | 349 to 358 |
| Hybrid verify, Ed25519 half invalid | 9 to 62 (see note) | 9 to 63 |
| ML-KEM-768 keygen | 19 | 19 |
| ML-KEM-768 encapsulate with key check | 21 to 22 | 21 to 22 |
| Receiver, hello with valid Ed25519 and broken ML-DSA half | 59 to 64 | 60 to 65 |
| Receiver, unauthenticated hello (broken Ed25519 half) | 13 to 58 (see note) | 56 to 61 |
| Receiver, accepted hello (verify, encapsulate, X25519, sign ack) | 1542 to 1545 | 2986 to 3247 |

Hello 6632 bytes, ack 6495 bytes.

Note: the cost of a broken Ed25519 signature depends on which byte is broken. When the flipped byte makes the signature's
point fail to decode, rejection takes about 9 to 13 us; otherwise the full verification runs (about 55 to 60 us). Each run
uses one random signature, so the medians differ between runs. The upper value is the one to budget with.

The ML-DSA half in the "broken ML-DSA" case fails during decoding (hint check). A well-formed but wrong ML-DSA signature
costs a full ML-DSA verification, about 300 us more; only a party holding the sender's Ed25519 key can get that far.

## Budget check (default limits)

| Quantity | Value | Basis |
|---|---|---|
| Hellos reaching the receiver per 10 s window | at most 256 (global), 64 per source IP | `ReceiverConfig`, `ServeConfig` defaults |
| Receiver CPU per window, all hellos unauthenticated | 256 x 60 us = 15 ms (0.15% of one core) | this run |
| Receiver CPU per window, all hellos accepted | 256 x 1.54 ms = 0.39 s median, 0.83 s at p90 (4 to 8% of one core) | this run |
| Receiver CPU per window, Ed25519-key holder forcing ML-DSA verification | 256 x 0.4 ms = 0.1 s | this run |
| Ingress per window from hellos at the budget | 256 x 6.6 KB = 1.7 MB | sizes |
| Amplification | none: an unauthenticated hello gets a 2-byte answer; the 6.5 KB ack goes only to authorized senders | protocol |

Conclusions:
1. The post-quantum handshake does not change which budget binds. Unauthenticated hellos still stop at the Ed25519 check
   and cost about what they did before; ML-DSA work is spent only on hellos signed with an Ed25519 key, and signing only
   for authorized senders. No default needs to change because of #24.
2. The receiver handles requests under one lock, so an accepted hello holds it for about 1.5 ms (p90 about 3 ms), mostly
   the ML-DSA signature of the ack. At the global budget this is at most about 8% of the time; probes of other sessions
   wait at most one such hello. Signing outside the lock is possible if this ever matters.
3. Still open in #26 and unchanged by this run: 4 or more source addresses exhaust the global budget (count-based, before
   authentication); IPv6 sources are not grouped by prefix; no stateless cookie defers work under load; no load test of
   the canary service. Frame reads allocate the declared length (up to 257 KiB) before the tag is known, so the
   connection cap bounds that memory at about 66 MB.
