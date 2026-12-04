# Keys, authentication and authorization

These are three different questions, and PathGuard answers each one separately.

| Question | Mechanism | Where |
|---|---|---|
| Did the holder of these public keys sign the hello? | Hybrid signature over the hello: Ed25519 **and** ML-DSA-65, both must verify | Authentication |
| Is that key allowed to send to this receiver? | `SenderPolicy` | **Authorization** |
| Is this the receiver I meant to talk to? | Pinned receiver identity, signed ack | Sender-side authentication |

A valid signature alone proves nothing about permission. Any party can generate a key pair and sign a hello.

## Receiver policy: deny by default

`Receiver::new` starts with `SenderPolicy::DenyAll`. Until you configure a policy, every hello is refused, and no session or key material is created for it.

```rust
use pathguard::{Identity, Receiver, SenderPolicy};

let mut recv = Receiver::new(Identity::generate());
recv.allow_sender(alice_public);              // allow-list (narrowing, never widening)
recv.revoke_sender(&alice_public);            // revocation, closes alice's live sessions
recv.set_sender_policy(SenderPolicy::DenyAll); // replace the policy, closes disallowed sessions
recv.allow_any_authenticated_sender();        // explicit opt-out of authorization
```

* `AllowList` is the normal production mode.
* `AllowAnyAuthenticated` exists for public services and tests. It gives authentication without authorization, and the name says so.
* `allow_sender` on a deny-all or allow-any receiver produces an allow-list containing only that identity, so the call can never silently widen access.

The check runs **before** the signature is verified (issue #26): the receiver hashes the claimed public keys into the
identity id and looks it up. A hello naming an identity that is not permitted costs one SHA-256, uses no handshake budget,
and allocates nothing. A hello that copies a permitted identity's public keys passes this check and then fails the
signature check; such hellos are limited per (identity, source group) and by the global cap (`docs/PROTOCOL.md` section 3).
Since this change `rejected_unauthorized` counts every hello naming a non-permitted identity, signed or not;
`rejected_bad_signature` counts permitted identities whose signature failed.

On the wire, an unauthorized sender and a forged signature produce the same `Reject(AuthFailed)`, so a remote party cannot probe which identities are trusted. Locally, `Receiver::stats().rejected_unauthorized` counts them for operators.

## Provisioning

1. The sender runs `pathguard keygen sender.key` (add `--passphrase-file FILE` to encrypt it) and keeps the seed file private (mode 0600). The file holds a 64-byte
   hybrid seed (128 hex characters: Ed25519 seed, then ML-DSA-65 seed). The command prints the public identity, which is
   the 32-byte identity id (SHA-256 of both public keys, `docs/PROTOCOL.md` section 1), and a short fingerprint.
   Identity files from before protocol version 2 (64 hex characters, Ed25519 only) are refused; generate a new one.
2. The sender gives the receiver operator the public identity over a channel the operator trusts, and compares fingerprints out of band.
3. The operator adds it with `allow_sender`.
4. The receiver operator gives the sender the **receiver's** public identity the same way. The sender pins it when it builds a `Sender`.

PathGuard does not provide a PKI, certificate chain or trust-on-first-use. Both sides pin keys explicitly.

## Rotation and revocation

* **Rotation:** generate a new key, allow it on the receiver, switch the sender, then revoke the old one.
* **Receiver keys, identity files and the allow-list file:** sender pin sets with backup keys, signed revocation
  statements, the passphrase-encrypted identity file and `recv --allow-file` (re-read on SIGHUP) are described in
  [KEY_MANAGEMENT.md](KEY_MANAGEMENT.md).
* **Revocation:** `revoke_sender` removes the identity and closes its sessions immediately. Payloads already delivered are not affected.
* The policy lives in memory. The command line loads it from `--allow-file` at start-up and on SIGHUP; library users load it from their own configuration store.
* There is no revocation list distributed between receivers. Each receiver is authoritative for itself.
