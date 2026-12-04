# Key management

Status: alpha, built in session 7 (2026-12-04) from the owner's stage 2 decisions (`docs/DEPLOYMENT_CHECKPOINT.md`,
"Stage 2 decisions"). None of this changes the wire format: identity files, pin sets, revocation files and the
allow-list file are local files read by one side.

| Need | What PathGuard does | Code | Tests |
|---|---|---|---|
| Keep the identity secret at rest | Plain seed file (mode 0600), or the optional passphrase-encrypted file (Argon2id, ChaCha20-Poly1305) | `src/identity_file.rs` | unit tests there; `tests/key_management.rs` (CLI) |
| Retire a receiver key without reconfiguring every sender | Sender pin sets: a primary and up to three backup keys | `src/pinning.rs`, `src/sender.rs` | `tests/key_management.rs` |
| Stop senders from using a lost or stolen receiver key | Signed revocation statements, handed to senders as files | `src/pinning.rs` | unit tests there; `tests/key_management.rs` |
| Change who may send without a restart | Allow-list file, re-read on SIGHUP | `src/allowlist.rs`, `src/main.rs` | `tests/key_management.rs` (real binary, real signal) |

All three parsers are fuzzed by the `key_files` target (`fuzz/fuzz_targets/key_files.rs`).

## 1. Identity files

`pathguard keygen FILE` writes the 64-byte hybrid seed in hex, mode 0600, as before. This plain form stays for
automation where the disk or the service manager already protects secrets. Loading a plain file that other users can
read prints a warning.

`pathguard keygen FILE --passphrase-file PASS` writes the encrypted form instead:

```text
pathguard-identity-v2 argon2id m=65536 t=3 p=4 salt=<32 hex> nonce=<24 hex> seed=<160 hex>
```

* The key is Argon2id (RFC 9106, version 0x13) over the passphrase and a fresh 16-byte salt. The defaults (64 MiB,
  3 passes, 4 lanes) are the second recommended option of RFC 9106, section 4, for memory-constrained use.
* The seed is sealed with ChaCha20-Poly1305 under a fresh nonce. The associated data is the text of the line up to the
  nonce, so changing a parameter makes decryption fail. Non-canonical spellings (for example `t=03`) are refused.
* A file asking for more than 1 GiB, more than 16 passes or more than 16 lanes, or for less than 8 MiB, is refused
  before any work. A hostile file therefore cannot make the loader allocate without bound.
* The passphrase comes from a file (`--passphrase-file`): its contents with one trailing line ending removed, 1 to
  1024 bytes. A file is the form service managers hand over (systemd `LoadCredential=`, container secrets); there is no
  interactive prompt and no environment variable. `--passphrase-file` works with `recv`, `send`, `revoke`.
* Giving a passphrase for a plain file is an error, so a passphrase never silently does nothing.
* `pathguard key-encrypt IN OUT --passphrase-file PASS` and `key-decrypt` convert between the forms. They never
  overwrite: OUT must not exist.

What the encrypted form does not do: it protects a copied file (backup, stolen disk) against anyone who does not know
the passphrase, and slows guessing. It does not protect a running process: the seed is in memory while the receiver
runs, and the passphrase file is on the same machine when the service starts unattended. A weak passphrase is guessable
offline at the Argon2id cost.

## 2. Pin sets

A sender pins receiver keys by identity id (the hash of both public keys). `send --receiver HEX` pins one key;
`--receiver-backup HEX` (repeatable, at most 4 keys in all) adds backups in order of preference.

Rotation procedure:

1. At setup, generate the receiver key and a backup key. Keep the backup's identity file offline. Give senders both
   ids (`--receiver PRIMARY --receiver-backup BACKUP`).
2. To retire the primary, restart the receiver with the backup identity file. Generate a new backup and add it to the
   senders' configuration when convenient.
3. Hand senders a revocation of the old primary (section 3) if it may be exposed.

How the sender moves: a hello names the receiver key it is addressed to. A receiver that does not hold that key
refuses it with `AuthFailed`, and the sender then tries the next pinned key on the same path. It starts each later
handshake with the key that last worked, so the extra round trip happens once per sender process. Every pinned key is
a full pin, so moving to a backup never accepts an unpinned key (test: `an_unpinned_receiver_is_never_trusted`). The
refusal is unauthenticated: an on-path attacker can forge it, but the only effect is a hello to another pinned key,
which the real receiver refuses, so the handshake fails as it would if the attacker dropped the hello.

This is the backup pin of HTTP Public Key Pinning (RFC 7469, section 2.5 and 4.3: a pin of a key kept offline, so a
lost primary does not lock clients out). There are no signed rotation statements (owner decision).

## 3. Revocation statements

A revocation statement says "do not use key K". File form:

```text
pathguard-revocation-v1
revoked=<64 hex>
reason=compromised|superseded|unspecified
issued=<unix seconds>
signer=<hex: both public keys of the signer>
signature=<hex: hybrid Ed25519 + ML-DSA-65 signature>
```

The signature covers `"pathguard/revocation/v1" || revoked || reason || issued || signer id`. The label differs from
the hello and ack labels, so a handshake signature cannot be reused as a revocation or the reverse.

* `pathguard keygen FILE --revocation-out REV` writes a self-signed revocation of the new key at once, to keep offline
  (as with an OpenPGP revocation certificate, a key revocation signature, type 0x20 in RFC 9580). It can be used even
  if the key is later lost.
* `pathguard revoke --identity FILE --out REV [--key HEX] [--reason R]` signs a revocation later: of the identity's own
  key, or with `--key` of another key in the same pin set (the backup revoking a lost primary).
* `send --revocation REV` (repeatable) applies statements. A sender accepts a statement only if it names a pinned key
  and the signer is a key of the same pin set; then that key is never used again in this process
  (test: `a_revoked_primary_is_skipped_even_if_the_receiver_still_holds_it`). A statement about a key the sender does
  not pin is ignored with a note. A bad signature, or a signer outside the set, is an error and the send does not start.
  If every pinned key is revoked, `send` stops before any network use.

Trust rule and its limits: revocation only ever removes trust. Someone holding a stolen pinned key can sign a
revocation of any key in the set, which at worst makes senders refuse all of them: denial of service, never a new
trusted key. There is no online revocation service, no freshness check and no distribution channel: the operator must
get the file to every sender, and a sender that never receives it keeps trusting the key. `issued` is informational.

## 4. Allow-list file

`recv --allow-file FILE` takes the allowed senders from a file instead of `--allow-sender` (the two, and
`--allow-any`, are exclusive). One 64-hex sender id per line; blank lines and `#` comments are allowed, at most 100000
entries and 16 MiB.

On SIGHUP the receiver re-reads the file:

* A file that parses replaces the list. Senders no longer listed lose their live sessions at once, as with
  `Receiver::revoke_sender`. The receiver logs `reloaded FILE: A added, R removed, S live sessions closed`.
* A file that does not parse (for example a half-written edit) leaves the current list in place and logs
  `reload failed, keeping the current list: ...`. Write the new file elsewhere and rename it over the old one to make
  the change atomic.

There is no admin socket (owner decision). The reload is Unix only.

## 5. Residuals

* Secrets in memory: the seed, the derived key and the passphrase are wiped after use where the code holds them
  (`zeroize`), but the running identity stays in memory, and copies made by the operating system (swap, core dumps)
  are outside this code. Disable core dumps and use encrypted swap on receivers.
* No hardware keys (TPM, HSM, smart cards).
* Revocations depend on the operator distributing files (section 3).
* The pin-set fallback costs one extra round trip per sender process after a rotation.

## Prior art

Nothing here is new. Argon2id (RFC 9106); authenticated encryption of a key file under a passphrase-derived key is the
approach of OpenSSH's `bcrypt-pbkdf` key format and of `age` passphrase recipients (scrypt); backup pins (RFC 7469);
revocation certificates prepared at key generation (OpenPGP, RFC 9580, key revocation signatures); SIGHUP to reload
configuration is common Unix daemon practice.
