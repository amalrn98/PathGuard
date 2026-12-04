# Post-quantum plan

Status: decided 2026-12-03 (owner): add post-quantum protection **before** the wire format is frozen, not as a
later migration. Not implemented yet. Tracks issue #24.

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

Working choice, to confirm when implementing: `libcrux-ml-kem` for the KEM (formal verification) and RustCrypto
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
2. Hybrid KEM, with transcript binding and tests (including a test that a classical-only hello is refused).
3. Hybrid signature and the combined pin format; key generation and file format for identities.
4. Update `docs/PROTOCOL.md`, the formal model (when it exists) and the bench; measure handshake size and time.
5. Only then freeze the wire format.
