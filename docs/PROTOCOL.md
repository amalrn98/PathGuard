# PathGuard protocol specification (protocol version 2)

Status: version 2 frozen on 2026-12-04 (section 2.2), matches the code in `src/`. Nothing here is audited. All integers are big endian.

## 1. Roles and keys

* **Sender** and **Receiver** each hold a long-term **hybrid identity**: an Ed25519 key and an ML-DSA-65 (FIPS 204) key,
  generated from one 64-byte seed (Ed25519 seed, then the ML-DSA seed `xi`).
* The **identity id** is `SHA256(len-prefixed "pathguard/identity/v2", Ed25519 public key, ML-DSA-65 public key)`, 32 bytes.
  Pins and allow-lists hold the id, so one value covers both keys: replacing either half changes the id.
* Every identity signature is **hybrid**: `Ed25519 sig (64) || ML-DSA-65 sig (3309)` over the same bytes, the ML-DSA
  half with the FIPS 204 context string `"pathguard/v2"` and hedged randomness. **Both** halves must verify; the
  verifier checks Ed25519 (strict) first.
* The sender is configured with the receiver's public identity (pinning). The receiver may keep an allow-list of sender identities.
* Each session uses fresh X25519 ephemeral keys on both sides and, in version 2 (the default), a fresh ML-KEM-768 key pair on the sender side, so a later key leak does not expose past sessions (forward secrecy). Session keys stay secret if either X25519 or ML-KEM-768 holds, which protects recorded traffic against a future quantum computer ("harvest now, decrypt later"). Forging a handshake needs both an Ed25519 and an ML-DSA-65 forgery.

## 2. Wire format

Every message starts with a one byte tag. Variable-length fields have a `u32` length prefix.
Limits (defined once in `src/limits.rs` and shared by sender, receiver and decoder): payload data 256 KiB (ciphertext 256 KiB + 17: marker byte and tag, section 7), probe body 16 KiB + 16, whole message 257 KiB. Decoding is bounds-checked, rejects trailing bytes, and checks every declared length against its limit **before** allocating, so a hostile length field cannot cause a large allocation. Oversized fields get `TooLarge`.

| Tag | Message | Fields |
|---|---|---|
| 1 | Hello | version u8, max_version u8, session_id[16], timestamp u64, sender_eph[32], kem_ek[1184], sender_pk[1984] (Ed25519 32, ML-DSA-65 1952), recipient[32] (identity id), extensions (block, section 2.1), sig[3373] (hybrid) |
| 2 | HelloAck | version u8, session_id[16], recv_eph[32], kem_ct[1088], recv_pk[1984], extensions (block, section 2.1), sig[3373] (hybrid) |
| 3 | Probe | session_id[16], probe_id[16], kind u8, seq u64, body bytes, mac[32] |
| 4 | ProbeReply | session_id[16], probe_id[16], seq u64, mac[32] |
| 5 | Payload | session_id[16], seq u64, ciphertext bytes |
| 6 | PayloadAck | session_id[16], seq u64, mac[32] |
| 7 | Close | session_id[16], mac[32] |
| 8 | Reject | code u8 (1 bad request, 2 unknown session, 3 auth failed, 4 replay, 5 busy, 6 stale, 7 too large, 8 downgrade, 9 unsupported extension) |
| 9 | VersionReject | count u8 (1 to 16), then `count` version bytes, nonzero and strictly increasing |

The fields after `version` in Hello and HelloAck are the layout of that version; the table shows version 2, the only one
implemented. Sizes with an empty extension block: hello 6633 bytes, ack 6496 bytes (6632 and 6495 before the freeze added
the block; the classical version 1 had 187 and 146), about five TCP segments each at a 1500-byte MTU.

### 2.1 Extension block

```
block = count u8 (0 to 8), then count entries of: type u16, len u16, value[len]
```

Types strictly increasing (one encoding per set), values at most 1024 bytes in total. The block is the last field before
the signature in Hello and HelloAck and is part of `hello_input` and `ack_input` (section 3), so it is signed and in the
transcript. A type with the high bit set (`0x8000`) is critical: a receiver that does not know it answers
`UnsupportedExtension` (code 9) before any signature work; a sender that finds one in an ack fails the handshake. Unknown
non-critical types are ignored. Version 2 defines no extension types; every message this build writes has an empty block
(one zero byte). `src/extensions.rs`. The design follows existing practice and claims nothing new: typed, length-prefixed
extensions as in TLS 1.3 (RFC 8446, section 4.2), and a critical flag that unknown-extension handling depends on, as in
X.509 certificate extensions (RFC 5280, section 4.2).

### 2.2 Freeze (stage 2, 2026-12-04)

Protocol version 2 is **frozen**: every message layout, `hello_input`, `ack_input`, the transcript, the key schedule
(section 4), the MACs (section 5), the payload AAD and padding frame (section 7), decoy encryption and canary token
derivation are fixed byte for byte by the golden vectors in `tests/vectors/wire_v2.txt` (checked by
`tests/wire_vectors.rs`, which also keeps one hello with a real signature that every later build must accept).
After the freeze:

* A change to anything those vectors cover needs a new protocol version (3), with its own vector file.
* New optional behaviour may be added inside version 2 only as a **non-critical** extension that a version 2 peer can
  ignore without changing the meaning of anything else. A critical extension is a compatibility break for peers that do
  not know it and is allowed only together with a way to negotiate it (a non-critical extension in the hello that the
  ack answers).
* New reject codes, probe kinds or message tags are changes to the format and need a new version.
* Deprecation window (owner decision, session 7): when version 3 exists, a receiver accepts versions 2 and 3 by
  default (`min_version` 2) for at least one release; raising `min_version` to 3 then retires version 2. One version
  behind the newest, never more, unless the operator lowers `min_version` explicitly. The downgrade check (section 3.1)
  applies while both are accepted.

Compatibility tests: `tests/compat.rs` (a later version's hello gets `VersionReject [2]`; unknown non-critical extensions
ignored, critical ones refused; the block is signed; an ack with an unknown critical extension fails the handshake).

Probe kinds: 0 interception, 1 bait, 2 payload-like.

## 3. Handshake

```
hello_input = "pathguard/v1/hello" || version || max_version || session_id || timestamp || sender_eph || kem_ek || sender_pk || recipient || extensions
Hello.sig   = Ed25519(sender_ed_sk, hello_input) || ML-DSA-65.Sign(sender_dsa_sk, hello_input, ctx = "pathguard/v2")

ack_input   = "pathguard/v1/ack" || version || SHA256(len-prefixed hello_input) || session_id || recv_eph || kem_ct || recv_pk || extensions
HelloAck.sig = Ed25519(receiver_ed_sk, ack_input) || ML-DSA-65.Sign(receiver_dsa_sk, ack_input, ctx = "pathguard/v2")
```

Receiver checks, in this order (cheap checks first, so unauthenticated traffic costs little):

1. `recipient == own id`.
1a. **Version** (section 3.1): unknown or refused `version` gets `VersionReject`; `max_version < version` gets `BadRequest`; a hello that fails the downgrade check gets `Downgrade`.
1b. **Extensions** (section 2.1): an unknown critical extension gets `UnsupportedExtension`.
2. **Freshness:** `|timestamp - now| <= max_clock_skew` (default 120 s), else `Stale`. The timestamp is inside the signed input, so it cannot be changed without invalidating the signature.
3. **Authorization by identity id**, before any signature work: the id is the hash of `sender_pk` (section 1), and the
   receiver's `SenderPolicy` must permit it (deny-by-default, see [KEYS_AND_AUTHORIZATION.md](KEYS_AND_AUTHORIZATION.md)),
   else `AuthFailed`. A hello naming an identity that is not permitted costs one SHA-256 and uses no budget.
3a. **Budgets** (fixed window of `handshake_window`, default 10 s), else `Busy`:
   * per (identity id, source group): `max_handshakes_per_pair` (default 16). A source group is one IPv4 address or one
     IPv6 /56 prefix; requests with no known source share one group.
   * global: `max_handshakes_per_window` (default 2048) hellos reaching signature verification. A pair that completed a
     signed handshake within `known_good_ttl_secs` (default 600 s) is **known-good** and does not count against the
     global cap, so a flood cannot lock out senders that have succeeded before. Only a valid signature from a permitted
     identity makes a pair known-good.
4. **Replay:** the digest of the signed hello must not be in the replay cache and the session id must not be live, else `Replay`. The cache keeps an accepted hello until its timestamp would be rejected as stale anyway, so a captured hello cannot be replayed after its session was closed.
5. **Capacity:** the session table and the replay cache must have room, else `Busy`. The receiver refuses new sessions rather than evicting live ones.
6. Valid hybrid sender signature (both halves, checked with the keys in `sender_pk`), else `AuthFailed`. On the wire an
   unauthorized identity and a bad signature give the same answer.
7. Per-sender session cap, else `Busy`.

The replay cache and the known-good table are written only after steps 6 and 7 succeed, so forged hellos cannot fill
them. Before that, a hello can only add one counter to the per-pair table, which is cleared every window and bounded at
65 536 entries.

Version 2, after step 7: the receiver checks `kem_ek` as FIPS 203 requires (modulus check; failure gives `BadRequest`)
and encapsulates to it with fresh randomness. No ML-KEM work is done for a hello that has not passed authentication and
authorization. The sender decapsulates `kem_ct` with its one-shot key. ML-KEM uses implicit rejection, so a modified
ciphertext gives an unrelated secret rather than an error; the ack signature covers `kem_ct`, so modification is caught
there first.

Sender checks: session id echoed, ack `version` equal to the hello's, identity id of `recv_pk` == pinned id (constant time), valid hybrid receiver signature, no unknown critical extension in the ack, X25519 output is contributory (low-order points rejected).

Naming the recipient inside the signed hello stops a hello from being replayed to a different receiver.

### 3.1 Versions and negotiation

Implemented version: **2** (X25519 + ML-KEM-768 key agreement, Ed25519 + ML-DSA-65 identities). Version 1 (classical)
was retired in issue #24 step 3, because its layout cannot carry a hybrid identity: a version 1 hello gets
`VersionReject [2]`. Version 0 is invalid. Version 2 is frozen (section 2.2).
The domain-separation labels stay fixed; the version lives in the signed bytes.

* The sender writes its hello in its latest version, with `max_version` set to the highest version it implements.
* The decoder reads `version` first. A receiver that does not implement it stops there and answers `VersionReject`
  with the versions it accepts (implemented and at or above its `min_version`), so a later version may use any layout.
  An implemented version below the receiver's `min_version` gets the same answer.
* **Downgrade check.** If the receiver accepts a version `v` with `version < v <= max_version`, it answers `Downgrade`.
  Both bytes are signed, so in a hello that passes the signature check they are the sender's own choice.
* On `VersionReject`, the sender retries **once**, with the highest listed version that it implements, that is at or
  above its own `min_version` and below the version just refused. Otherwise the handshake fails (fail closed).
* `VersionReject` and `Downgrade` are unauthenticated, like every rejection. Forging `VersionReject` can make a sender
  retry in an older version only if that version is at or above the sender's minimum, and the downgrade check then
  refuses the retry at any receiver that accepts a newer version both sides implement. Forging either message can
  always deny service, as any rejection can.
* Retiring a version means raising `min_version` (receiver: `ReceiverConfig::min_version`; sender:
  `Sender::with_min_version`). Both defaults are 2 since issue #24 step 2. With one implemented version the downgrade
  check cannot fire on the wire yet; its logic is unit-tested in `src/version.rs` for when a version 3 exists.

## 4. Key schedule

```
shared     = X25519(own_eph_secret, peer_eph_public) || ss_mlkem      (32 + 32 bytes)
transcript = SHA256(len-prefixed hello_input, len-prefixed ack_input)
PRK        = HKDF-Extract(salt = transcript, ikm = shared)
payload_key = HKDF-Expand(PRK, "pathguard/v1/payload", 32)
probe_key   = HKDF-Expand(PRK, "pathguard/v1/probe", 32)
decoy_key   = HKDF-Expand(PRK, "pathguard/v1/decoy", 32)
canary_key  = HKDF-Expand(PRK, "pathguard/v1/canary", 32)
```

Version 2 combiner: the two shared secrets are concatenated and fed to HKDF-Extract with the transcript hash as salt. The
transcript covers both X25519 public keys, the ML-KEM encapsulation key and ciphertext, and both identities, so the
derived keys are bound to every public value of both key agreements. This is the concatenation design used by the TLS 1.3
hybrid key exchange drafts (draft-ietf-tls-hybrid-design), not a new construction.

The four keys are independent. Decoys use `decoy_key`, never `payload_key`, so decoy traffic contains no payload key material.
Keys are zeroized on drop. Every retry performs a new handshake, so keys are never reused across attempts.

## 5. MACs

`MAC(k, parts...)` is HMAC-SHA256 over each part prefixed with its `u32` length, so part boundaries are unambiguous.

| Use | Key | Parts |
|---|---|---|
| Probe | probe_key | "probe", session_id, probe_id, kind, seq, body |
| ProbeReply | probe_key | "reply", session_id, probe_id, seq, SHA256(content) |
| PayloadAck | probe_key | "ack", session_id, seq, SHA256(ciphertext) |
| Close | probe_key | "close", session_id |

`content` is the body for kinds 0 and 1, and the decrypted plaintext for kind 2. A valid ProbeReply therefore proves the responder holds the session keys.

## 6. Probes

* Kind 0 body: `pgprobe:<16 hex>` plus a canary token when canaries are enabled.
* Kind 1 body: plaintext bait that looks like a credential and embeds a canary token.
* Kind 2 body: `ChaCha20-Poly1305(decoy_key, nonce = probe_id[0..12], aad = session_id, random plaintext)`.

Canary tokens are `pg-canary-` followed by 24 hex characters, derived with a MAC under `canary_key`. They are unique per session and non-secret.
The receiver rejects a repeated `probe_id` (replay) and probes with a bad MAC.

## 7. Payload

```
nonce      = 0x00000000 || seq(u64)
aad        = "pathguard/v1/payload" || session_id || receiver_id || seq
inner      = data || 0x01 || 0x00 * n
ciphertext = ChaCha20-Poly1305(payload_key, nonce, aad, inner)
```

`inner` follows the TLS 1.3 inner plaintext layout (RFC 8446, section 5.4) with a fixed marker byte. `n` is 0 unless
the sender's policy enables padding (`[padding]`, issue #23); then `data` plus `n` zeros fill the smallest configured
bucket, or 262144 bytes above the largest. The receiver strips trailing zeros, requires the marker, and refuses an
authentic `inner` without it with `BadRequest` (the sequence number is not consumed). Its `max_payload_bytes` limit
applies to the padded length. Data is at most 256 KiB; the ciphertext at most 256 KiB + 17. This framing was added
before the wire-format freeze and is part of protocol version 2. See `docs/TRAFFIC_ANALYSIS.md`.

The receiver requires `seq` to be strictly greater than the last accepted one. Binding the receiver identity into the AAD ties the ciphertext to its intended recipient. Maximum payload accepted by the reference sender is 256 KiB.

## 8. Sender state machine

```
tainted = {}                         -- per send, kept across attempts (issue #54)
for attempt in 0..=max_retries:
    path order = rotate(paths, attempt) minus tainted
    if |order| < needed: withhold, stop  -- needed = min_verified_paths with multipath, else 1
    handshake on order[0]            -- failure: record finding, next attempt
    run probes (primary only, or all paths if multipath); each canary token records its path
    poll for touches of every token issued in this send; tainted += path of each touched token
    decide(policy, findings, path reports)
    if allowed: send payload, require valid PayloadAck, send Close
    else:       send Close (best effort), drop keys, next attempt
```

**Tainted paths (issue #54).** A touched canary token taints the path that carried it, for the rest of that `send`:
later attempts do not use it for the handshake, probing or release. A touch of an earlier attempt's token seen during a
later attempt taints its path too (and withholds that attempt if it uses the path). When fewer clean paths remain than
the policy needs, the send is withheld without another attempt. Taint does not carry over to later sends (owner decision,
2026-12-04): a touch after release marks the session compromised (`collect_late_events`, which names the path) and taints
nothing, so a party that can cause touches cannot block a path for good. `SendReport` lists `tainted_paths` and
`released_via`. Path ids must be unique within a send.

If the payload was sent but no valid ack arrives, the sender stops and reports `DeliveryUnconfirmed`. It does not retry, because the receiver may already hold the data.

**Payload failures.** After release, a missing or invalid acknowledgement, or a `Reject`, is recorded as `PayloadUnacknowledged`, `PayloadAckInvalid` or `PayloadRejected`. The sender then sends an authenticated `Close`, drops the session, and returns `DeliveryUnconfirmed` without retrying. A `Reject` is unauthenticated and is never treated as proof that the receiver did not keep the payload.

## 9. Decision rules

Findings carry a severity: Low 0.25, Medium 0.5, Critical 100.

Withhold when any of these hold:

1. A Critical finding exists on the primary path or at session level (handshake failure, bad reply MAC, rejected probe, canary trigger).
2. The summed weight of relevant findings reaches `max_suspicion_score` (default 1.0).
3. The primary path did not verify (fewer than half of its probes valid).
4. With multipath: fewer than `min_verified_paths` verified paths, or, when two or more are required, the minimum pairwise diversity is below `min_path_diversity`.

With `tolerate_failed_secondary_paths`, a secondary path that fails verification or shows Medium or worse findings is excluded from the decision. Its findings still appear in the report as alerts. Canary triggers are session-level and are never excluded.

## 10. Receiver state and limits

| Limit | Default | Hard ceiling |
|---|---|---|
| Clock skew | 120 s | 300 s |
| Session lifetime (absolute) | 300 s | 3600 s |
| Concurrent sessions | 1024 | 65 536 |
| Sessions per sender | 16 | `max_sessions` |
| Handshake rate, global (pairs not known-good) | 2048 per 10 s window | none (must be at least 1) |
| Handshake rate per (identity, source group) | 16 per window | none (must be at least 1) |
| Known-good pair lifetime | 600 s | 86 400 s (0 disables) |
| Known-good pairs remembered | 4096 | 65 536 |
| Replay cache entries | 16 384 | 1 048 576 |
| Probes per session | 1024 | 1024 |
| Payload messages per session | 16 | 1024 |
| Payload size | 256 KiB | 256 KiB |
| Delivered payloads waiting for the application | 64 | 4096 |
| Delivered bytes waiting for the application | 8 MiB | 64 MiB |

Every value may be lowered; `ReceiverConfig::validate` rejects values above the ceiling, so configuration cannot weaken the defaults past what the protocol allows. Sessions expire after their lifetime and their keys are zeroized. Expiry and replay-cache pruning run at most once per second, driven by incoming requests or `Receiver::maintain`. The receiver never panics on network input.

**Delivery backpressure.** Accepted payloads wait in a bounded queue until the application calls `take_delivered`. When the queue is full the receiver answers `Busy` and stores nothing. The check runs before decryption, so the refused payload does not consume its sequence number and the same bytes are accepted once the consumer has caught up. An application that never drains the queue stops receiving new payloads rather than growing memory.

**Time dependence.** Hello freshness is the only use of wall-clock time. A sender whose clock is off by more than the skew gets `Stale` and must fix its clock. The `Clock` trait makes the time source injectable.

**Compatibility.** Adding the hello timestamp changed the wire format and the signed input of the draft v1 protocol. Adding the version bytes (issue #24, step 1) changed them again. There are no released versions yet, so no compatibility shim is provided; from here on, format changes go through a new version number (section 3.1).
