# README claims and their evidence

Stage 2 exit criterion (`docs/DEPLOYMENT_CHECKPOINT.md`): every claim in the README is backed by evidence in the
repository. This table lists each factual claim the README makes, where the evidence is, and its test bed. Checked
in session 8 (2026-12-04) against `README.md` at that date. Design statements (what a mechanism does by
construction, for example "diversity is computed from the hops you declare") are backed by the code and its tests,
not by measurements, and are marked so.

| README claim | Evidence | Test bed |
|---|---|---|
| Scenario matrix (the table under "Try it"), including "payload plaintext ever visible to an on-path observer: false" | `pathguard matrix` reproduces it exactly (checked 2026-12-04, session 8); `tests/scenarios.rs` asserts every cell | In-memory simulator |
| An attacker impersonating the receiver is never accepted (`mitm-all-paths`) | `tests/scenarios.rs`, `tests/protocol.rs`; formal model `assets/tests/proverif-47342646320/` (authentication queries) | Simulator; symbolic model |
| Mechanism A detects relays that modify, replay, forge or duplicate | `assets/tests/test-2/` (network bench, hostile relay modes), `assets/tests/wan-README.md` | Network namespaces; via relay |
| Timing cannot see a forwarder adding under about 1 ms | `assets/research-runs/rtt-study-*`, write-up `docs/research/03-rtt-study.md` | Network namespaces |
| A TCP-terminating relay can be reported as `TransportSplit` (off by default, on in `paranoid`) | `assets/tests/test-5/` | Network namespaces |
| Mechanism B fires only if an attacker takes the bait | Design statement; `tests/scenarios.rs` (`passive-relay` never touches bait and raises no canary alert; `snooping-*` do) | Simulator |
| Mechanism C: diversity computed from declared hops | Design statement; `src/multipath.rs` tests | Code and tests |
| Mechanism D: decoys are encrypted and keyed independently of the payload, but an observer can tell them from the payload | `tests/protocol.rs` (decoy keys), `assets/tests/traffic-shape-47406656326/`, `docs/TRAFFIC_ANALYSIS.md` | GitHub-hosted runner, loopback |
| Mechanism E and `snooping-*`: a touched canary taints its path; retries avoid it or the send is withheld | `tests/canary_taint.rs`; WAN run `assets/tests/wan-47333799602/` (48 of 48 immediately snooped sends withheld) | Simulator; via relay |
| `payload-only-tamper`: tampered payload rejected, nothing delivered | `tests/scenarios.rs`; `assets/tests/test-2/` (V1 and V2 invariants) | Simulator; network namespaces |
| Protocol version 2 is frozen | `tests/wire_vectors.rs` with `tests/vectors/wire_v2.txt` (45 golden vectors), `tests/compat.rs`; run by CI on every change | CI (GitHub-hosted runners) |
| Post-quantum crates checked against NIST and Wycheproof vectors | `tests/hybrid.rs`, `tests/identity.rs` with `tests/vectors/mlkem768_acvp.txt`, `mldsa65.txt` (sources and hashes in the file headers) | CI |
| Wide-area results are via relay | `assets/tests/wan-README.md`, `assets/tests/geo-README.md` | Via relay (Pinggy, Cloudflare quick tunnel; Vercel Sandbox regions) |
| Long fuzz runs with no open findings | `assets/tests/fuzz-47335213266/` (stage 1, five targets); the session 8 run with `key_files` is archived as `assets/tests/fuzz-47418488315/` | GitHub-hosted runners |
| Formal (symbolic) model of the handshake | `assets/tests/proverif-47342646320/`, `docs/FORMAL.md` | ProVerif on a GitHub-hosted runner |
| Restart-safe canary service | `tests/canary_persistence.rs` | Code and tests |
| DoS hardening | `assets/tests/handshake-cost-47277848506/`, `assets/tests/dflood-README.md`, `assets/tests/test-3/` | GitHub-hosted runner; network namespaces |
| Opt-in padding hides the exact length within a bucket, nothing more | `assets/tests/traffic-shape-47406656326/`, `assets/tests/traffic-shape-container-1/` | GitHub-hosted runner and session container, loopback |
| Key management (pin sets, revocation files, encrypted identity, allow-list reload) | `tests/key_management.rs` (including the real binary and a real SIGHUP) | CI |
| Deployment packaging: systemd unit, container image on amd64 and arm64, JSON logs, metrics, health | `assets/tests/packaging-47422001019/`, `tests/service.rs` | GitHub-hosted runners, loopback |
| Release binaries are reproducible (two builds per target identical) | `assets/tests/release-*/` | GitHub-hosted runners, pinned Rust image |

Claims corrected during this check: the README said payload-like decoys make "probe traffic hard to tell from
payload by size and shape". `docs/TRAFFIC_ANALYSIS.md` (session 7) shows the probe tag and the fixed decoy size tell
them apart; the README row now says so.
