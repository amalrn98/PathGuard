# Testing archive

Records of validation runs that sit outside the normal test suite in `tests/` and `docs/TESTING.md`. Each run has its own folder with a handoff README, the original report and transcript, and the harness files used.

| Run | Date | What it covered | Result |
|---|---|---|---|
| [test-1](test-1/README.md) | 2026-12-02 | Simulator suite plus live TCP test between Linux network namespaces with netem loss and an on-path test proxy | Implementation checks passed; protocol security not rated; gaps listed in the handoff |

Harness files are stored with a `.txt` suffix so Cargo and GitHub Actions do not pick them up. To rerun, copy them back to `tests/live_transport.rs` and `.github/workflows/` on a new branch.
