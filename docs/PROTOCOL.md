# PathGuard protocol specification (draft v1)

Status: draft, matches the code in `src/`. Nothing here is audited. All integers are big endian.

## 1. Roles and keys

* **Sender** and **Receiver** each hold a long-term Ed25519 identity.
* The sender is configured with the receiver's public identity (pinning). The receiver may keep an allow-list of sender identities.
* Each session uses fresh X25519 ephemeral keys on both sides and, in version 2 (the default), a fresh ML-KEM-768 key pair on the sender side, so a later key leak does not expose past sessions (forward secrecy). Version 2 session keys stay secret if either X25519 or ML-KEM-768 holds, which protects recorded traffic against a future quantum computer ("harvest now, decrypt later"). Identities are still Ed25519 only (hybrid signatures are issue #24 step 3).

## 2. Wire format

Every message starts with a one byte tag. Variable-length fields have a `u32` length prefix.
Limits (defined once in `src/limits.rs` and shared by sender, receiver and decoder): payload 256 KiB (ciphertext 256 KiB + 16), probe body 16 KiB + 16, whole message 257 KiB. Decoding is bounds-checked, rejects trailing bytes, and checks every declared length against its limit **before** allocating, so a hostile length field cannot cause a large allocation. Oversized fields get `TooLarge`.

| Tag | Message | Fields |
|---|---|---|
| 1 | Hello | version u8, max_version u8, session_id[16], timestamp u64, sender_eph[32], kem_ek[1184] (version 2 only), sender_id[32], recipient[32], sig[64] |
| 2 | HelloAck | version u8, session_id[16], recv_eph[32], kem_ct[1088] (version 2 only), recv_id[32], sig[64] |
| 3 | Probe | session_id[16], probe_id[16], kind u8, seq u64, body bytes, mac[32] |
| 4 | ProbeReply | session_id[16], probe_id[16], seq u64, mac[32] |
| 5 | Payload | session_id[16], seq u64, ciphertext bytes |
| 6 | PayloadAck | session_id[16], seq u64, mac[32] |
| 7 | Close | session_id[16], mac[32] |
| 8 | Reject | code u8 (1 bad request, 2 unknown session, 3 auth failed, 4 replay, 5 busy, 6 stale, 7 too large, 8 downgrade) |
| 9 | VersionReject | count u8 (1 to 16), then `count` version bytes, nonzero and strictly increasing |

The fields after `version` in Hello and HelloAck are the layout of that version. Sizes: version 2 hello 1371 bytes, ack
1234 bytes (version 1: 187 and 146). Both fit in one TCP segment at a 1500-byte MTU.

Probe kinds: 0 interception, 1 bait, 2 payload-like.

## 3. Handshake

```
hello_input = "pathguard/v1/hello" || version || max_version || session_id || timestamp || sender_eph || [kem_ek] || sender_id || recipient
Hello.sig   = Ed25519(sender_sk, hello_input)

ack_input   = "pathguard/v1/ack" || version || SHA256(len-prefixed hello_input) || session_id || recv_eph || [kem_ct] || recv_id

[x] = present in version 2 only
HelloAck.sig = Ed25519(receiver_sk, ack_input)
```

Receiver checks, in this order (cheap checks first, so unauthenticated traffic costs little):

1. `recipient == own id`.
1a. **Version** (section 3.1): unknown or refused `version` gets `VersionReject`; `max_version < version` gets `BadRequest`; a hello that fails the downgrade check gets `Downgrade`.
2. **Freshness:** `|timestamp - now| <= max_clock_skew` (default 120 s), else `Stale`. The timestamp is inside the signed input, so it cannot be changed without invalidating the signature.
3. **Rate limit:** at most `max_handshakes_per_window` hellos per `handshake_window` (default 256 per 10 s), else `Busy`.
4. **Replay:** the digest of the signed hello must not be in the replay cache and the session id must not be live, else `Replay`. The cache keeps an accepted hello until its timestamp would be rejected as stale anyway, so a captured hello cannot be replayed after its session was closed.
5. **Capacity:** the session table and the replay cache must have room, else `Busy`. The receiver refuses new sessions rather than evicting live ones.
6. Valid sender signature, then **authorization**: the sender identity must be permitted by the receiver's `SenderPolicy` (deny-by-default, see [KEYS_AND_AUTHORIZATION.md](KEYS_AND_AUTHORIZATION.md)).
7. Per-sender session cap, else `Busy`.

The replay cache is written only after steps 6 and 7 succeed, so forged hellos cannot fill it. Nothing is allocated for a hello before authorization passes.

Version 2, after step 7: the receiver checks `kem_ek` as FIPS 203 requires (modulus check; failure gives `BadRequest`)
and encapsulates to it with fresh randomness. No ML-KEM work is done for a hello that has not passed authentication and
authorization. The sender decapsulates `kem_ct` with its one-shot key. ML-KEM uses implicit rejection, so a modified
ciphertext gives an unrelated secret rather than an error; the ack signature covers `kem_ct`, so modification is caught
there first.

Sender checks: session id echoed, ack `version` equal to the hello's, `kem_ct` present exactly when the hello had `kem_ek`, `recv_id == pinned id` (constant time), valid receiver signature, X25519 output is contributory (low-order points rejected).

Naming the recipient inside the signed hello stops a hello from being replayed to a different receiver.

### 3.1 Versions and negotiation

Implemented versions: **1** (X25519, Ed25519; classical) and **2** (X25519 + ML-KEM-768, Ed25519). Version 0 is invalid.
The default minimum on both sides is **2**: a classical-only hello gets `VersionReject [2]` unless an operator lowers
`min_version`. Version 2 is a draft until the wire-format freeze; the hybrid signature (step 3) will extend its layout.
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
  `Sender::with_min_version`). Both defaults are 2 since issue #24 step 2.

## 4. Key schedule

```
shared     = X25519(own_eph_secret, peer_eph_public)                  version 1
shared     = X25519(own_eph_secret, peer_eph_public) || ss_mlkem      version 2 (32 + 32 bytes)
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
ciphertext = ChaCha20-Poly1305(payload_key, nonce, aad, plaintext)
```

The receiver requires `seq` to be strictly greater than the last accepted one. Binding the receiver identity into the AAD ties the ciphertext to its intended recipient. Maximum payload accepted by the reference sender is 256 KiB.

## 8. Sender state machine

```
for attempt in 0..=max_retries:
    path order = rotate(paths, attempt)
    handshake on order[0]            -- failure: record finding, next attempt
    run probes (primary only, or all paths if multipath)
    poll honeypot for canary touches
    decide(policy, findings, path reports)
    if allowed: send payload, require valid PayloadAck, send Close
    else:       send Close (best effort), drop keys, next attempt
```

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
| Handshake rate | 256 per 10 s window | none (must be at least 1) |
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
