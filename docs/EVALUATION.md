# Evaluation

PathGuard makes a claim that has to be tested: do decoys, canaries and multi-path checks add useful detection on top of authenticated encryption, at an acceptable cost?

## Comparison groups

1. Authenticated encryption only (`baseline`).
2. Plus interception detection and canaries (`balanced`).
3. Plus multi-path verification.
4. All four mechanisms (`paranoid`).
5. All mechanisms with canary monitoring.

## Metrics

| Metric | Status |
|---|---|
| Active-tampering detection rate | Simulated scenarios, and network bench `assets/tests/test-2/` (40 sends per attack cell) |
| False-positive rate | Measured in network namespaces with netem. Before the alert classes (`assets/tests/test-2/`, `test-3/`): up to 25% at 5% loss (balanced), about 50% (paranoid, multi-path). After (`assets/tests/test-4/`, confirmed in `test-5/`): 0% honest false alerts in every profile and policy. TransportSplit diagnostic notes (never alerts) on direct links: 0 to 2.5% in `test-5/` (were 7.5 to 60% in `test-4/`). Not measured on real WANs yet |
| Authentication failure detection | Covered by tests |
| Added latency | Bench medians only (`assets/tests/test-2/`): about 20 ms clean, 1 s at 0.5% loss, 2.6 s at 5% loss for a balanced send. Not measured on real networks |
| Bandwidth overhead | Not measured end to end. Handshake: hello 6633 bytes, ack 6496 bytes (protocol version 2, frozen). Whole sends and payload padding: `docs/TRAFFIC_ANALYSIS.md`. Probes per path are configurable |
| CPU and memory overhead | Receiver cost per hello measured on a GitHub runner (`assets/tests/handshake-cost-47277848506/`): unauthenticated at most about 60 us, accepted about 1.5 ms. Not measured per send end to end |
| Availability under hello floods | Single source: 100% honest delivery with the per-IP limit (`test-3/`). 200 sources (`assets/tests/dflood-README.md`): returning senders 180/180; first contact 100% against strangers with an allow-list, 33 to 87% with copied keys or `--allow-any` |
| Recovery time | Not measured |
| Path diversity accuracy | Not measurable as designed: diversity is computed from hops the user declares, so it reflects the declaration, not the network (`assets/tests/test-2/`, finding 4; research branch Experiment 2) |

Run `cargo run --release -- matrix` for the current simulated results. They are regression tests for design decisions, not evidence of real-world security.

## Scenario expectations

Each row is asserted in `tests/scenarios.rs`. The response-attack rows are additionally asserted by finding kind and stage in `tests/failure_classification.rs`, and the payload row in `tests/toctou.rs`, so a scenario that fails at the wrong check fails its test.

| Scenario | Expected outcome and why |
|---|---|
| honest | Delivered under all policies. |
| lossy-link | Delivered with no alert. The lost probe is a path-quality note; one lost probe is tolerated by the majority rule. |
| latency-spike | Delivered with no alert. The timing anomaly is a path-quality note: delay alone never raises an alert or moves the score. |
| mitm-all-paths | Never delivered. Receiver signature does not match the pinned identity. |
| mitm-one-path | Delivered after a retry on another path. |
| tamper-primary | `baseline` sends a modified payload, the receiver rejects it, delivery is unconfirmed. Probing policies detect tampering first and never send. |
| tamper-secondary | Delivered. Only `paranoid` looks at secondary paths and records an alert. |
| tampered-hello-ack | Fails at the **handshake** (`HandshakeFailure`, receiver signature invalid). No probe is sent on that path. Next attempt uses a clean path. |
| forged-reply-mac | Handshake succeeds; fails at **ProbeReply MAC verification** (`ReplyAuthFailure`). |
| replayed-reply | A stale reply with an authentic MAC but for another probe. Fails at **probe binding** (`MalformedReply`, "different probe"), before the MAC is even checked. |
| rewritten-reply-ids | The stale reply relabelled with the current probe's ids. The MAC covers the ids, so it fails at **MAC verification** (`ReplyAuthFailure`). This is the "authentic but incorrect response" case. |
| payload-only-tamper | All probes verify, then only the payload is modified. The receiver's AEAD check rejects it (`PayloadRejected`). Nothing is delivered, the session is closed, no automatic retry. Same result under every policy. |
| duplicate-replies | `balanced` retries on another path. `paranoid` excludes the noisy secondary and alerts. |
| snooping-primary | The touched bait taints the snooping path; the next attempt leaves it out (#54). `balanced` delivers over the next path; `paranoid` delivers over the two remaining clean, independent paths (with only one clean path left it withholds, `tests/canary_taint.rs`). |
| snooping-secondary | Only policies that probe secondary paths notice. `paranoid` withholds attempt 1, then delivers over the two clean paths without the tainted one. |
| passive-relay | Delivered everywhere, undetected. Plaintext never exposed. Documented limitation. |
| shared-infrastructure | `paranoid` withholds: diversity 0.0 is below 0.5. |

## Real-network experiments

Done (see `assets/tests/test-2/`): Linux network namespaces with `tc netem` loss and delay, and a test relay implementing each adversary
in `src/relay.rs`, on GitHub Actions runners.

Still planned:
* Overhead curves for probes per path against detection rate.
* Comparison with a plain TLS 1.3 or Noise session on the same paths.
