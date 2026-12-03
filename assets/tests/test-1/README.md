# Test 1: simulator and live-network validation (2026-12-02)

Handoff file. It is written so a later session (human or Claude) can continue without the original chat.

## What happened

- Codex ran the validation on GitHub Actions (GitHub-hosted Ubuntu 26.04) on the branch `validation/pathguard-protocol-audit-2026-12-02`. `main` was not touched.
- Claude audited the branch afterwards, then copied the useful parts here and deleted the branch.
- Final run: https://github.com/amalrn98/PathGuard/actions/runs/46725825853 on commit `dfd3f3f4f628b9843d5c5e3c2b49d9131ed29098` (success, 11 of 11 checks).
- Artifact `pathguard-test-transcript-46725825853` (raw transcript, netem counters, `live-network.pcap`), SHA-256 `1bc4a295e3f7906873062b7c479e2f07c764aa8d13f6c00abefc7f674477d752`. It expires 2027-03-01. The pcap was not copied into the repo. Download it from the run page before it expires if it is needed.
- Branch commits may be garbage collected after the branch deletion. The report and transcript in this folder are the durable record.

## Contents

- `report/2026-12-02-pathguard-validation.md`: Codex's original report, unchanged. It mentions the deleted branch.
- `report/2026-12-02-phase2-workflow-transcript.txt`: full job log from the final run.
- `harness/live_transport.rs.txt`: live TCP test (receiver in namespace `pg-recv`, veth link, test proxy modes: transparent, tamper payload, replay probe reply). Rename to `tests/live_transport.rs` to use it.
- `harness/isolated-protocol-validation.yml.txt`: the workflow. Rename to `.github/workflows/...yml` to use it. Its trigger was limited to the deleted branch, so change `on.push.branches` first.

## Audit findings (Claude)

Verified: `main` untouched; only 5 files added on the branch and no `src/` changes; run status, per-binary test counts (sum 115) and artifact digest match the report; action pins for checkout and upload-artifact match their tag comments; the replay check is real (`sender.rs` rejects a probe reply with a mismatched probe ID).

Issues in the report or harness:

1. The live phase used one path only. Multi-path verification was not exercised on a real network.
2. "2 live tests passed" is really 1. `receiver_process` is a no-op unless run as the spawned child, so it always passes. The same no-op is inside the 115.
3. The step "Documentation build with warnings denied" runs plain `cargo doc --no-deps --locked`. It needs `RUSTDOCFLAGS="-D warnings"` to match its label.
4. The branch had 27 runs: 5 succeeded, 11 failed, 11 were cancelled by the concurrency rule. Commit messages suggest harness fixes, but the failed logs were not read, so it is not confirmed that none was a protocol finding.
5. Timing: mean path RTT of 204.8 ms against a configured round trip of about 16 ms is probably TCP retransmission under 5% loss. Only the balanced policy ran live, once. False-positive rate under loss is unmeasured and the paranoid policy was not run live.
6. The workflow uses floating `stable` Rust, so runs are not reproducible against a fixed compiler. The crate MSRV is 1.88.

Not verified: the pcap contents, a local rerun, and the earlier failed-run logs (the audit sandbox could not reach those hosts or install Rust 1.88).

## Suggested next steps

1. Fix items 2, 3 and 6 on a new branch.
2. Add a live multi-path test (at least two TCP paths, one hostile).
3. Repeat the live run many times per policy (balanced, paranoid) under loss to measure the false-positive rate; record exact `rustc --version`.
4. Read the logs of the 11 failed runs (use the Actions UI) and note any that were real protocol behavior.
5. Then the two-host test already planned (two VMs, real links), followed by an independent cryptographic and protocol-state review.

Status: validation of the implementation passed; protocol security is not rated.
