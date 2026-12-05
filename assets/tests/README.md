# Testing archive

Records of validation runs that sit outside the normal test suite in `tests/` and `docs/TESTING.md`. Each run has its own folder with a handoff README, the original report and transcript, and the harness files used.

| Run | Date | What it covered | Result |
|---|---|---|---|
| [aarch64 v0.2.0-beta.1](aarch64-qemu-v0.2.0-beta.1/README.md) | 2026-12-05 | The published aarch64 release binary, which CI had not executed, run under qemu: honest sends, a tampering relay, the simulator matrix | Checksum OK; honest sends delivered, tampered payload never delivered; matrix identical to the x86_64 binary |
| [test-1](test-1/README.md) | 2026-12-02 | Simulator suite plus live TCP test between Linux network namespaces with netem loss and an on-path test proxy | Implementation checks passed; protocol security not rated; gaps listed in the handoff |
| [WAN (#22)](wan-README.md) | 2026-12-04 | Four `wan-measure.yml` runs: sender, receiver and canary service on separate GitHub runners joined by Pinggy (or Cloudflare) tunnels; impairment profiles, hostile relay modes, route change, canary snooping; 7,443 sends, via relay | All invariants pass (V4 not valid in run 1); honest security alerts 0 of 3,420; attacks withheld 100%, tampered payloads never delivered; canary false alerts 0 of 165, late detection 758 ms median; finding: canary alert does not stop the retry (#54) |
| [test-5](test-5/README.md) | 2026-12-04 | Bench runs 47186394300 and 47186479291 on PR #37 (TransportSplit fix, accept and framing bugs) | All invariants pass; direct-link false notes 0 to 2.5% (were 7.5 to 60%); relay noted 100% wan, 81 to 92% lossy; send latency about doubles |
| [test-4](test-4/README.md) | 2026-12-03 | Network bench run 47136952750 after the alert-class change | All invariants pass; honest false alerts 0% in wan and lossy (were up to 49.5%); attacks still withheld; TransportSplit too noisy on jittery links |
| [test-3](test-3/README.md) | 2026-12-03 | Network bench run 47131782284 with the flood stage | Per-IP hello limit restores honest delivery under a single-source flood (5 to 58% reached without it, 100% with it); V3 failures traced to a shared-log harness bug |
| [test-2](test-2/README.md) | 2026-12-03 | Network bench run 47103485067: 3 netem profiles x 3,480 sends, hostile relay modes, safety invariants, honest false-alert rates | Safety invariants passed in all profiles; probe layer gives 12 to 25% false alerts (balanced) at 5% loss; handshake-flood finding from the polluted run 47100584069 |

Harness files are stored with a `.txt` suffix so Cargo and GitHub Actions do not pick them up. To rerun, copy them back to `tests/live_transport.rs` and `.github/workflows/` on a new branch.
