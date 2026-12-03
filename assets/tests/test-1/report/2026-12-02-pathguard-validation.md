# PathGuard validation report: simulator and live network phases

- Date: 2026-12-02 (workflow timestamps are UTC, 2026-12-01)
- Repository: https://github.com/amalrn98/PathGuard
- Branch: `validation/pathguard-protocol-audit-2026-12-02`
- Final validation commit: `dfd3f3f4f628b9843d5c5e3c2b49d9131ed29098`
- Final workflow run: https://github.com/amalrn98/PathGuard/actions/runs/46725825853
- Runner: GitHub-hosted Ubuntu 26.04, x86_64
- Rust toolchain: stable
- Run interval: 2026-12-01 19:24:12Z to 19:25:05Z
- Workflow result: SUCCESS, 11 checks passed, 0 failed
- Full Rust test suite: 115 passed, 0 failed
- Additional focused runs: mutation-fuzz smoke 1 passed; elevated property tests 11 passed; live transport integration 2 passed
- Protocol source changes: none
- Main branch changes: none

## Executive result

Both validation phases completed successfully. The original simulator and Rust test suite passed, and the new live-network phase passed using separate Linux network namespaces, a virtual Ethernet link, TCP transport, a user-space relay, packet capture, and controlled network impairment.

The live tests confirmed:
- Direct authenticated TCP delivery succeeds.
- Delivery through a relay succeeds under the balanced policy.
- Replayed probe replies cause the sender to withhold the payload.
- Ciphertext modified by the relay is rejected by the receiver.
- The modified payload does not appear in the receiver's application delivery record.

The final workflow recorded `TOTAL_FAILURES=0`. Formatting, Clippy with warnings denied, documentation generation, fuzz-target compilation, and pinned-action policy checks all passed.

## Automated check results

| # | Check | Command | Result |
|---:|---|---|---|
| 1 | Build all targets | `cargo build --all-targets --locked` | PASS |
| 2 | Full Rust test suite | `cargo test --locked` | PASS, 115 passed |
| 3 | Deterministic mutation-fuzz smoke | `cargo test --locked --test fuzz_smoke` | PASS, 1 passed |
| 4 | Elevated property tests | `env PG_PROP_CASES=5000 cargo test --release --locked --test properties` | PASS, 11 passed |
| 5 | Scenario matrix | `cargo run --release --locked -- matrix` | PASS |
| 6 | Live TCP namespace and adversarial relay | `env PG_LIVE_NETNS=1 cargo test --locked --test live_transport -- --nocapture` | PASS, 2 passed |
| 7 | Rust formatting | `cargo fmt --all -- --check` | PASS |
| 8 | Clippy, warnings denied | `cargo clippy --all-targets --locked -- -D warnings` | PASS |
| 9 | Documentation build | `cargo doc --no-deps --locked` | PASS |
| 10 | Fuzz target compilation | `cargo check --manifest-path fuzz/Cargo.toml --locked` | PASS |
| 11 | Pinned Actions policy | `./scripts/check-pinned-actions.sh` | PASS |

The standalone fuzz smoke and elevated property-test commands overlap with tests already exercised by the full suite. Their results are reported separately and are not added to the 115-test total.

## Phase 1: simulator and protocol checks

The scenario matrix exercised 17 named scenarios across baseline, balanced, and paranoid policies. It reported:
- Honest traffic delivered under all three policies.
- A man-in-the-middle controlling all simulated paths resulted in no authenticated delivery across all three policies.
- Loss, latency spikes, reply forgery/replay, rewritten reply IDs, duplicate replies, and tampering produced policy-dependent delivery, retry, alert, or withholding outcomes.
- The paranoid policy withheld delivery in simulated primary/secondary snooping and shared-infrastructure cases after three attempts.
- The simulator printed: `payload plaintext ever visible to an on-path observer: false`.

These are simulator outputs, not wire-level confidentiality measurements. Some baseline and balanced cases intentionally delivered with alerts or retries. Those policy trade-offs still need review against the intended threat model.

## Phase 2: live Linux network validation

### Topology and impairment

The test ran the sender in the GitHub-hosted runner's host network namespace and the receiver as a separate process in a dedicated Linux network namespace named `pg-recv`.

A virtual Ethernet pair connected them:
- Sender-side interface: `pg-host`, address `10.203.0.1/24`
- Receiver-side interface: `pg-peer`, address `10.203.0.2/24`

Both directions used Linux `tc netem` with:
- 8 ms configured delay
- 2 ms jitter
- 5% random packet loss

The workflow captured TCP traffic on the virtual Ethernet link with `tcpdump`. The packet capture was uploaded with the run artifact.

### Live scenario results

| Scenario | Observed result |
|---|---|
| Direct TCP, baseline policy | Authenticated receiver accepted and acknowledged payload |
| TCP through transparent test relay, balanced policy | 3/3 probes valid; payload acknowledged |
| Replayed probe reply | Sender withheld the payload |
| Modified payload ciphertext | Receiver rejected the modified ciphertext; tampered plaintext was absent from the application delivery record |

For the final run, the balanced relay report recorded a mean path RTT of 204.8 ms, 3/3 valid probes, zero findings, and a successful payload acknowledgement. The configured impairment did not cause a false-positive finding in that run.

### Observed packet impairment

The final `tc -s qdisc` counters recorded:
- Sender-side qdisc: 12 packets dropped.
- Receiver-side qdisc: 11 packets dropped.

That is 23 qdisc drops across the two directions. TCP recovered sufficiently for the direct and proxied delivery cases to complete. The packet-capture process itself reported zero packets dropped by the capture kernel, which is separate from the intentional `netem` drops.

### Capture and artifact

- Workflow run: https://github.com/amalrn98/PathGuard/actions/runs/46725825853
- Artifact: https://github.com/amalrn98/PathGuard/actions/runs/46725825853/artifacts/15529402250
- Artifact name: `pathguard-test-transcript-46725825853`
- Artifact SHA-256: `1bc4a295e3f7906873062b7c479e2f07c764aa8d13f6c00abefc7f674477d752`
- Packet capture: `live-network.pcap`, approximately 38 KB
- Packet capture SHA-256: `d1fbf3e371febfafaf520dc90e2fdaa6d1b10cc8edea1695106c81611e4ec9ac`
- Artifact retention: 90 days, through 2027-03-01

The complete workflow job log is also committed in this directory as `2026-12-02-phase2-workflow-transcript.txt`.

## Scope and limitations

1. The sender and receiver were separate processes in separate Linux network namespaces, but both ran on one GitHub-hosted VM. This is not a test between separate physical hosts or across the public Internet.
2. The TCP adapter and relay are test harness components. This phase does not add or certify a production TCP transport or receiver daemon.
3. The relay is a user-space on-path proxy that receives and forwards PathGuard frames. It is not a kernel-level transparent router or a test of arbitrary ISP infrastructure.
4. The fuzz harness was compiled and the deterministic mutation-fuzz smoke test ran, but this was not a long-duration coverage-guided fuzzing campaign.
5. The test does not replace an independent cryptographic review, protocol-state audit, multi-host test, or penetration test.
6. The TOCTOU test target includes `successful_probes_do_not_protect_a_payload_modified_afterwards`. Path validation and payload integrity remain separate properties. Payload authentication must independently reject post-probe modification.

Recommended next phase: deploy sender and receiver on two separate Linux hosts, add controlled routing/path diversity, and repeat packet capture, loss, latency, replay, and tampering tests across that real network. Follow with an independent cryptographic and protocol-state review.

## Repository safety and cost

The validation branch is isolated. The branch comparison against `main` shows only these files changed:
- `.github/workflows/isolated-protocol-validation.yml`
- `tests/live_transport.rs`
- `test-results/README.md`
- `test-results/2026-12-02-pathguard-validation.md`
- `test-results/2026-12-02-phase2-workflow-transcript.txt`

No protocol implementation files were edited. No pull request was opened, and nothing was merged or pushed to `main`. The workflow uses GitHub-hosted runners for this public repository. No Vercel deployment or paid external compute was used.

## Assessment

**Automated implementation validation: PASS.** The simulator, test suite, live namespace tests, formatting, Clippy, docs, fuzz-target compilation, and workflow policy checks all passed.

**Protocol security status: NOT RATED.** Passing these tests does not establish resistance to unknown attacks, compromised endpoints, malicious infrastructure, side channels, or operational misconfiguration. This is a validation result, not a security certification.
