# Formal model of the handshake (ProVerif)

Stage-1 item "formal model of the hybrid handshake". Tool chosen by the owner: ProVerif (2026-12-04). Files: `formal/`;
workflow: `.github/workflows/proverif.yml` (ProVerif 2.05 from opam, on every change under `formal/`).

## What is modelled

`formal/pathguard.pvl` follows `docs/PROTOCOL.md` sections 1, 3, 4 and 7 and `src/handshake.rs`:

* Hybrid identities: an Ed25519 key and an ML-DSA-65 key; the identity id is the hash of both public keys; the sender pins
  the receiver's id; the receiver allows exactly one sender id (deny by default).
* Hello: version bytes, session id, sender X25519 share, ML-KEM encapsulation key, sender public keys, recipient id,
  signed with both schemes (ML-DSA with its context string).
* HelloAck: version, hash of the hello input, session id, receiver X25519 share, ML-KEM ciphertext, receiver public keys,
  signed with both schemes. The sender checks the echoed fields, the pinned id and both signatures.
* Key schedule: `HKDF-Extract(salt = hash(hello_input, ack_input), ikm = X25519 output || ML-KEM shared secret)`, then
  `HKDF-Expand` with the payload label. ML-KEM uses implicit rejection.
* Payload: AEAD under the payload key with `(label, session id, receiver id)` as associated data.
* An unbounded number of sessions of one sender and two honest receivers (A, which the sender pins, and B, which also
  allows the sender), under a Dolev-Yao attacker who controls the network.

## Properties and scenarios

| # | Property |
|---|---|
| 1 | Secrecy of the payload |
| 2 | If a receiver accepts a hello from the sender, the sender sent that hello to that receiver (agreement on session id, both identities and the whole hello input; covers recipient binding: receiver B never accepts a hello meant for A) |
| 3 | Injective agreement: each time the sender accepts an ack, the receiver produced it once, with the same session id, identities, transcript hash and payload key |
| 4 | If a receiver accepts a payload, the sender sent that payload in that session to that receiver |

A broken primitive is modelled by giving the attacker the secrets it protects.

| Scenario | What the attacker has | Expected | Why |
|---|---|---|---|
| s0 | nothing beyond the network | 1 to 4 hold | |
| s1 | every Ed25519 secret key | 1 to 4 hold | ML-DSA-65 still authenticates |
| s2 | every ML-DSA-65 secret key | 1 to 4 hold | Ed25519 still authenticates |
| s3 (sanity) | both signature schemes | 1 to 4 fail | no authentication left; the model must find the attack |
| s4 | every X25519 ephemeral secret (for example a later quantum computer) | 1 to 4 hold | ML-KEM secret still unknown |
| s5 | every ML-KEM decapsulation key | 1 to 4 hold | X25519 secret still unknown |
| s6 (sanity) | X25519 and ML-KEM secrets | 1 and 4 fail, 2 and 3 hold | no key agreement left; authentication of the handshake itself does not depend on it |
| s7 | every long-term key of all parties, after the sessions (phase 1) | 1 to 4 hold | forward secrecy |

`formal/expected.txt` lists the expected result of every query; `formal/run.sh` fails if any result differs, so a model
change that makes a sanity scenario stop finding its attack is caught too.

## Results

Run 47342646320 (ProVerif 2.05, GitHub-hosted runner, 2026-12-04; `assets/tests/proverif-47342646320/`): all 32
query results match `formal/expected.txt`. Each scenario takes 0 to 4 s.

| Scenario | 1 secrecy | 2 receiver agreement | 3 sender injective agreement | 4 payload authenticity |
|---|---|---|---|---|
| s0 nothing broken | proved | proved | proved | proved |
| s1 Ed25519 broken | proved | proved | proved | proved |
| s2 ML-DSA-65 broken | proved | proved | proved | proved |
| s3 both signatures broken (sanity) | attack | attack | attack | attack |
| s4 X25519 broken | proved | proved | proved | proved |
| s5 ML-KEM broken | proved | proved | proved | proved |
| s6 both key agreements broken (sanity) | attack | proved | proved | attack |
| s7 forward secrecy | proved | proved | proved | proved |

In this model, then: the handshake stays authenticated while either signature scheme holds, the payload stays secret
and authentic while either key agreement holds, and leaking every long-term key after a session does not expose it.
These are symbolic results about the specification under the abstractions below, not a proof about the code.

## Abstractions and what the model does not show

* Symbolic (perfect) cryptography: the hash, HKDF and AEAD are ideal; signatures cannot be forged without the key; there
  is no computational bound. A computational proof (for example CryptoVerif) is not done.
* "Broken" means the attacker learns the key material; weaker breaks (for example a forgery on one message) are not
  modelled separately.
* Left out: timestamps and the clock-skew window, the replay cache and session table, budgets and rate limits, version
  negotiation and downgrade (one version), the extension block added at the wire-format freeze (empty in every message
  this build writes; it is part of the signed inputs, so the model's signed terms stand for it), the payload padding frame, probes, decoys, canary tokens and the sender's decision rules, multipath. The
  replay cache is why property 2 is stated without injectivity: the model receiver keeps no state, so a replayed hello is
  accepted again in the model; the implementation refuses it (`docs/PROTOCOL.md` section 3, step 4; tested in
  `tests/`).
* The model is written from the specification; it is not extracted from the Rust code. A difference between the code and
  `docs/PROTOCOL.md` would not be found here.

## Prior art

Formal analysis of hybrid post-quantum key agreement is established work; this model makes no novelty claim.

| Work | Tool | Protocol | Relation to this model |
|---|---|---|---|
| Bhargavan, Jacomme, Kiefer, Schmidt, "Formal verification of the PQXDH post-quantum key agreement protocol for end-to-end secure messaging", USENIX Security 2024 ([hal-04604518](https://inria.hal.science/hal-04604518)) | ProVerif and CryptoVerif | Signal PQXDH (X25519 plus a KEM) | Same technique of modelling each primitive's compromise and checking that secrecy holds while either key agreement holds; it found attacks on an early PQXDH draft |
| Linker, Sasse, Basin, "A formal analysis of Apple's iMessage PQ3 protocol", USENIX Security 2025 ([eprint 2024/1395](https://eprint.iacr.org/2024/1395)) | Tamarin | iMessage PQ3 (hybrid key agreement and ratchets) | Fine-grained compromise scenarios for a classical plus post-quantum design |
| Celi, Hoyland, Stebila, Wiggers, "A tale of two models: formal verification of KEMTLS via Tamarin", ESORICS 2022 ([eprint 2022/1111](https://eprint.iacr.org/2022/1111)) | Tamarin | KEMTLS (KEM-authenticated TLS) | Post-quantum handshake models at two levels of detail |

PathGuard's handshake is a signed ephemeral key agreement (SIGMA-like) with hybrid signatures and a concatenation
combiner (`docs/PROTOCOL.md` section 4), so the model follows those works' approach; it adds nothing to their methods.
