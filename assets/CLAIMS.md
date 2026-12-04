# README claims and their evidence

Every factual claim in the README is backed by evidence in this repository. This table lists each claim, where the
evidence is, and its test bed. Checked against `README.md` on 2026-12-04. Design statements (what a mechanism does by
construction, for example "diversity is computed from the hops you declare") are backed by the code and its tests,
not by measurements, and are marked so.

| README claim | Evidence | Test bed |
|---|---|---|
| Scenario matrix (the table under "Try it in the simulator"), including "payload plaintext ever visible to an on-path observer: false" | `pathguard matrix` reproduces it exactly (checked 2026-12-04); `tests/scenarios.rs` asserts every cell | In-memory simulator |
| An attacker impersonating the receiver is never accepted (`mitm-all-paths`) | `tests/scenarios.rs`, `tests/protocol.rs`; formal model `assets/tests/proverif-47342646320/` (authentication queries) | Simulator; symbolic model |
| Tampering detection flags modified, forged, replayed or duplicated messages | `assets/tests/test-2/` (network bench, hostile relay modes), `assets/tests/wan-README.md` | Network namespaces; via relay |
| A pure forwarder is not detected; timing sees a relay only if it adds more delay than the jitter (under about 1 ms is not seen at practical probe counts) | `assets/research-runs/rtt-study-*`, write-up `docs/research/03-rtt-study.md` | Network namespaces |
| Canary bait fires only if someone uses it | Design statement; `tests/scenarios.rs` (`passive-relay` never touches bait and raises no canary alert; `snooping-*` do) | Simulator |
| Multi-path: diversity computed from declared hops | Design statement; `src/multipath.rs` tests | Code and tests |
| Payload-like decoys are keyed independently of the payload; their tag and size tell them apart from it | `tests/protocol.rs` (decoy keys), `assets/tests/traffic-shape-47406656326/`, `docs/TRAFFIC_ANALYSIS.md` | GitHub-hosted runner, loopback |
| Session invalidation: a canary touch taints its path; retries avoid it or the send is withheld | `tests/canary_taint.rs`; WAN run `assets/tests/wan-47333799602/` (48 of 48 immediately snooped sends withheld) | Simulator; via relay |
| `payload-only-tamper`: tampered payload rejected, nothing delivered | `tests/scenarios.rs`; `assets/tests/test-2/` (V1 and V2 invariants) | Simulator; network namespaces |
| No classical-only mode and no downgrade | `tests/version.rs` (downgrade check, `VersionReject`), `tests/hybrid.rs` (classical hello refused) | CI |
| No altered payload delivered; 0% honest false alerts at 0.5% and 5% loss | `assets/tests/test-2/`, `assets/tests/test-4/` | Network namespaces with `tc netem` |
| Protocol version 2 is frozen; 45 golden vectors | `tests/wire_vectors.rs` with `tests/vectors/wire_v2.txt` (45 golden vectors), `tests/compat.rs`; run by CI on every change | CI (GitHub-hosted runners) |
| Post-quantum crates checked against NIST and Wycheproof vectors | `tests/hybrid.rs`, `tests/identity.rs` with `tests/vectors/mlkem768_acvp.txt`, `mldsa65.txt` (sources and hashes in the file headers) | CI |
| Real networks: 7,443 sends, honest alerts 0 of 3,420, attacks withheld 100%; wide-area results are via relay | `assets/tests/wan-README.md`, `assets/tests/geo-README.md` | Via relay (Pinggy, Cloudflare quick tunnel; Vercel Sandbox regions) |
| Long coverage-guided fuzz runs, no crashes | `assets/tests/fuzz-47335213266/` (five targets); `assets/tests/fuzz-47418488315/` (six targets, including `key_files`) | GitHub-hosted runners |
| ProVerif: authentication, payload secrecy and forward secrecy hold while one scheme of each hybrid pair holds | `assets/tests/proverif-47342646320/`, `docs/FORMAL.md` | ProVerif on a GitHub-hosted runner |
| Hello floods: returning senders 180 of 180 delivered under a 200-source flood | `assets/tests/handshake-cost-47277848506/`, `assets/tests/dflood-README.md`, `assets/tests/test-3/` | GitHub-hosted runner; network namespaces |
| Opt-in padding hides the exact length within a bucket, nothing more | `assets/tests/traffic-shape-47406656326/`, `assets/tests/traffic-shape-container-1/` | GitHub-hosted runner and a Linux development container, loopback |
| Key management (pin sets, revocation files, encrypted identity, allow-list reload) | `tests/key_management.rs` (including the real binary and a real SIGHUP) | CI |
| Deployment packaging: systemd unit, container image on amd64 and arm64, JSON logs, metrics, health | `assets/tests/packaging-47422001019/`, `tests/service.rs` | GitHub-hosted runners, loopback |
| Release binaries are built twice on separate runners and are identical | `assets/tests/release-*/` | GitHub-hosted runners, pinned Rust image |

Claims corrected during this check: the README said payload-like decoys make "probe traffic hard to tell from
payload by size and shape". `docs/TRAFFIC_ANALYSIS.md` shows the probe tag and the fixed decoy size tell
them apart; the README now says so.
