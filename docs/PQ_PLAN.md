# Post-quantum plan

Status: decided 2026-12-03 (owner): add post-quantum protection **before** the wire format is frozen, not as a
later migration. Tracks issue #24 (closed 2026-12-04 after an audit against its acceptance criteria). Steps 1 to 4 done:
versions, hybrid KEM, hybrid signatures, sizes and cost (run 47277848506), and the formal model (`docs/FORMAL.md`).
Step 5, the wire-format freeze, is a stage 2 item (`docs/DEPLOYMENT_CHECKPOINT.md`).

**Support status:** the hybrid handshake is **supported and mandatory**. Protocol version 2 is the only version; there is
no classical mode to fall back to and no switch to turn the hybrid off. The project as a whole is **alpha**, unaudited,
and the post-quantum crates are young (see the library check below). Interoperability is checked against the published
NIST ACVP and Wycheproof vectors; there is no second implementation of the PathGuard protocol to test against.

## What changes

| Part | Today | Planned | Why |
|---|---|---|---|
| Key agreement | X25519 | Hybrid X25519 + ML-KEM-768 (FIPS 203). Session keys derived from both shared secrets through HKDF over the full transcript | Recorded traffic could be decrypted later by a quantum computer ("harvest now, decrypt later"). This is the urgent part |
| Identity signatures (receiver, and sender where senders are authenticated) | Ed25519 | Hybrid Ed25519 + ML-DSA-65 (FIPS 204). **Both** signatures must verify | Forging a signature needs a quantum computer at the time of the attack, so this is less urgent, but doing it now avoids a second breaking change |
| Pinned identity | 32-byte Ed25519 key | Ed25519 key plus ML-DSA-65 public key (about 1.9 KB), pinned together | The pin must cover both halves, or an attacker downgrades to one |

Hybrid means the session stays secure if **either** algorithm holds. That also limits the damage from bugs in the
post-quantum implementations, which are younger than the classical ones.

## Library check (2026-12-03)

| Crate | Version | Status |
|---|---|---|
| `ml-kem` (RustCrypto) | 0.3.4 | README: "has never been independently audited" |
| `ml-dsa` (RustCrypto) | 0.1.2 | Same warning |
| `x-wing` (RustCrypto, X25519 + ML-KEM-768 combiner) | 0.1.1 | Same warning |
| `libcrux-ml-kem`, `libcrux-ml-dsa` (Cryspen) | 0.0.12 | ML-KEM formally verified with hax and F*; presented with Google at Real World Crypto 2025. A public report in 2025 described incorrect ML-DSA output on one platform, so formal verification of the spec does not cover every build |

### Re-check (2026-12-04, session 4): **decided by the owner 2026-12-04**

Decision: `libcrux-ml-kem =0.0.12` for the KEM and RustCrypto `ml-dsa =0.1.2` for signatures (the proposal below). The owner
also approved raising the minimum Rust version; it becomes 1.97 (the version the benches already pin; covers libcrux's 1.95).

Versions from the crates.io API (via Firecrawl's crates-io provider), READMEs fetched live, advisories from RustSec/OSV.

| Crate | Latest | Released | MSRV | Assurance | Advisories found |
|---|---|---|---|---|---|
| `ml-kem` (RustCrypto) | 0.3.4 | 2026-10-31 | 1.87 | README still says "never been independently audited" | None found |
| `ml-dsa` (RustCrypto) | 0.1.2 | 2026-10-31 | 1.87 | Same warning | RUSTSEC-2025-0144 / CVE-2026-22705: timing side channel in Decompose during **signing** (fixed). CVE-2026-24850 (GHSA-5x2r-hc65-25f9, medium): verification accepted signatures with repeated hint indices, a malleability regression (fixed) |
| `libcrux-ml-kem` (Cryspen) | 0.0.12 | 2026-11-19 | not declared in the crate; workspace README on `main` says 1.95 | hax/F* verification of the Rust code; crates are pre-release (< 0.1), maintainers ask production users to contact them; side-channel resistance of binaries not verified | RUSTSEC-2025-0133 (GHSA-2cgv-28vr-rv6j): an unverified aarch64 fallback in `libcrux-intrinsics` gave wrong SHA-3 output, so wrong shared secrets (fixed in intrinsics 0.0.4) |
| `libcrux-ml-dsa` (Cryspen) | 0.0.12 | 2026-11-19 | as above | as above | RUSTSEC-2025-0133 (as above); RUSTSEC-2026-0076: panic in hint decoding during verify (CVSS 8.7); RUSTSEC-2026-0077: wrong norm bound, **accepted invalid signatures**; RUSTSEC-2026-0125: AVX2 `use_hint`, **accepts a crafted invalid signature under a malicious key** (CVSS 8.2); RUSTSEC-2026-0126 notice. All fixed by 0.0.9 |
| `x-wing` (RustCrypto) | 0.1.1 | 2026-10-01 | 1.85 | Implements X-Wing **draft 06**, not a final specification | None found |

Scratch build (outside the repo): `ml-kem 0.3.4`, `ml-dsa 0.1.2`, `libcrux-ml-kem 0.0.12` and `libcrux-ml-dsa 0.0.12` build together
with PathGuard's current `rand 0.10`, `sha2 0.11`, `ed25519-dalek 3`, `x25519-dalek 3` on Rust 1.97 with no duplicate crypto crates.
Building on 1.88 could not be tried in the session (toolchain download blocked); CI's MSRV job will show it.

Reading: the signature side has the worse record in libcrux (two verification bypasses in 2026), and a verification bypass is
the failure that matters for a pinned identity. RustCrypto `ml-dsa`'s verification bug was malleability, not acceptance of a
forgery. On the KEM side neither crate has a known advisory of its own; libcrux's portable ML-KEM code carries the strongest
assurance available, at the cost of a pre-release dependency tree and probably an MSRV rise to 1.95.

Proposal, accepted (unchanged from 2026-12-03, now with the evidence above): `libcrux-ml-kem =0.0.12` (portable code verified; KEM is
the urgent part) and RustCrypto `ml-dsa =0.1.2`; pinned exactly; NIST ACVP and Wycheproof vectors in the tests; both inside
hybrids. Alternative: RustCrypto for both (one ecosystem, MSRV stays 1.88, no formal verification anywhere). X-Wing is not
used: PathGuard binds both shared secrets through HKDF over the full transcript itself, and X-Wing is still a draft.

Sources: crates.io API records for the five crates; https://github.com/RustCrypto/KEMs/blob/master/ml-kem/README.md;
https://github.com/RustCrypto/signatures/blob/master/ml-dsa/README.md; https://github.com/cryspen/libcrux (README: pre-release,
MSRV, verification badges); https://rustsec.org/advisories/RUSTSEC-2025-0144; https://osv.dev/vulnerability/GHSA-5x2r-hc65-25f9;
https://osv.dev/vulnerability/RUSTSEC-2025-0133; https://rustsec.org/advisories/RUSTSEC-2026-0076;
https://rustsec.org/advisories/RUSTSEC-2026-0077; https://rustsec.org/advisories/RUSTSEC-2026-0125;
https://rustsec.org/advisories/RUSTSEC-2026-0126.

Working choice of 2026-12-03 (kept for the record), to confirm when implementing: `libcrux-ml-kem` for the KEM (formal verification) and RustCrypto
`ml-dsa` for signatures, both inside hybrids so neither is trusted alone. Add known-answer tests from the NIST
vectors for whichever crates are used, and pin exact versions.

## Costs

Each handshake message grows from a few hundred bytes to roughly 4 to 7 KB (ML-KEM-768 encapsulation key 1,184 bytes,
ciphertext 1,088 bytes; ML-DSA-65 public key 1,952 bytes, signature 3,309 bytes). The frame limit and the receiver's pre-authentication work budget
must be checked against this: a larger hello makes unauthenticated floods cheaper for the attacker relative to the
receiver's work (issue #26).

## Order of work

1. Version field and negotiation in the hello, so the format can change once more safely. **Done** (2026-12-04,
   branch `feat/pq-version-negotiation`): `version` and `max_version` in the signed hello, `version` in the signed ack,
   `VersionReject`, a downgrade check, `min_version` on both sides (`docs/PROTOCOL.md` section 3.1, `src/version.rs`,
   `tests/version.rs`). The hybrid becomes version 2.
2. Hybrid KEM, with transcript binding and tests (including a test that a classical-only hello is refused). **Done**
   (2026-12-04, branch `feat/pq-hybrid-kem`): protocol version 2 adds `kem_ek` to the hello and `kem_ct` to the ack, both
   signed; `shared = X25519 || ML-KEM` into HKDF with the transcript as salt; default `min_version` 2 on both sides;
   `libcrux-ml-kem =0.0.12`; MSRV 1.97. Tests in `tests/hybrid.rs`: all 70 NIST ACVP ML-KEM-768 cases (keygen,
   encapsulation, decapsulation incl. modified ciphertexts, encapsulation-key check), classical hello refused,
   downgrade on the wire, forged `VersionReject` against two hybrid peers, signatures covering `kem_ek` and `kem_ct`,
   invalid key refused without a session. Hello 1371 bytes, ack 1234 bytes.
3. Hybrid signature and the combined pin format; key generation and file format for identities. **Done** (2026-12-04,
   branch `feat/pq-hybrid-sig`): identities are Ed25519 + ML-DSA-65 from one 64-byte seed; signatures are
   `Ed25519 || ML-DSA-65` (context `"pathguard/v2"`, hedged), both must verify, Ed25519 first; the pin and the
   allow-list hold a 32-byte identity id, the SHA-256 of both public keys, so pinning covers both halves; hellos and acks
   carry the full public keys. Identity files are 128 hex characters; old 64-character files are refused. Version 1
   (classical) retired: its layout cannot carry a hybrid identity. `ml-dsa =0.1.2`. Tests in `tests/identity.rs`: NIST
   ACVP keyGen (25) and sigVer (15, external, pure) for ML-DSA-65, all 210 Wycheproof `mldsa_65_verify` cases (vector
   file header records both source commits and file hashes), both halves required in hellos and acks, substituted
   ML-DSA key caught by the pin, allow-list by hybrid id. Hello 6632 bytes, ack 6495 bytes.
   Design note: pinning a hash of the public keys rather than the keys themselves is the usual fingerprint approach
   (SSH, Signal safety numbers); its security rests on SHA-256 second-preimage resistance.
4. Update `docs/PROTOCOL.md`, the formal model (when it exists) and the bench; measure handshake size and time.
   Protocol doc and sizes done; `examples/handshake_cost.rs` measures receiver work per hello (run on Actions under #26).
5. Only then freeze the wire format.
