# Traffic analysis (issue #23)

What a passive observer of PathGuard traffic can learn, what the opt-in payload padding hides, what it costs, and what
still leaks. PathGuard does **not** claim traffic-analysis resistance. Padding narrows one leak (the exact payload
length); every other leak below remains and is listed as residual.

Owner decision (session 7, 2026-12-04): opt-in length padding to fixed buckets, padded inside the encryption. No timing
options, and the plaintext probe marker stays. Both are documented here as residual leakage.

## Observer model

A passive observer reads every byte on one or more paths between sender and receiver (`docs/THREAT_MODEL.md`,
"Passive observer"). It does not modify traffic. A global passive adversary that sees every path, the canary service
and both endpoints' other traffic is out of scope, as in the threat model; the residuals below only get worse for it.

## What is visible on the wire

PathGuard frames every message with a 4-byte length prefix and sends it over TCP. Only the payload and the
payload-like decoys are encrypted; framing, message tags and the other fields are plaintext (`docs/PROTOCOL.md`,
section 2). Sizes below include the 4-byte prefix and were recorded on loopback; they are exact and identical on both
test beds used (`assets/tests/traffic-shape-47406656326/`, `assets/tests/traffic-shape-container-1/`).

| Message | Frame bytes | What it tells the observer |
|---|---|---|
| Hello | 6636 (6637 since the freeze) | A PathGuard session starts; protocol version and maximum version; session id; sender public keys and the receiver's identity id (so who talks to whom, across sessions); sender clock |
| HelloAck | 6499 (6500 since the freeze) | Receiver accepted; receiver public keys |
| Probe, interception | 141 with a canary token (`balanced`); varies slightly with policy | Verification is running; the body is readable (`pgprobe:` marker, canary token). Count and spacing of probes reveal the policy |
| Probe, bait | Varies with token and bait URL | Readable bait credential (by design: it exists to be read) |
| Probe, payload-like | `payload_like_len` + 16 + headers (fixed per policy, default 256) | An encrypted decoy, but its tag (probe, not payload) and fixed size distinguish it from the payload |
| ProbeReply | 77 | Receiver answered a probe |
| Payload | data length + 1 + 16 + 33 framing and header bytes, or the bucket + 1 + 16 + 33 with padding | **Without padding: the exact payload length.** With padding: only the bucket |
| PayloadAck | 61 | The payload was accepted (so a send that has a payload but no ack, or no payload after probes, was withheld or failed) |
| Close | 53 | Session ended |
| Reject, VersionReject | 6, or a few bytes | Why the receiver refused, in plaintext |

Timing (GitHub-hosted runner, loopback, median over 900 `balanced` sends, run 47406656326): hello at 0.80 ms, three
probes at 2.62, 2.75 and 2.85 ms, payload at 3.09 ms, close at 3.41 ms. On a real network the gaps grow with the round-trip time, but the order and the
number of messages stay the same. A withheld send shows as probes and a close without a payload; a retry shows as a
second hello, usually on another path.

## The padding option

Policy section `[padding]`: `enabled` (off in `baseline` and `balanced`, on in `paranoid`) and `buckets` (1 to 16
strictly increasing sizes, each 16 to 262144 bytes; default 256, 1024, 4096, 16384, 65536). The sender pads each
payload to the smallest bucket that holds it, or to the protocol maximum of 262144 bytes above the largest bucket.

Encoding (`src/padding.rs`, `docs/PROTOCOL.md` section 7): the AEAD plaintext is `data || 0x01 || 0x00 * n`. Every
payload carries the marker byte, padded or not, so the receiver does not need to know the sender's policy: it strips
trailing zeros and requires the marker, and refuses an authentic plaintext without one (`BadRequest`, sequence number
not consumed). The padding is encrypted and authenticated with the data. The receiver's `max_payload_bytes` applies to
the padded length, because the real length is only known after decryption.

What it hides: the exact length within a bucket. With the default buckets an observer learns one of six classes (up
to 256 B, 1 KiB, 4 KiB, 16 KiB, 64 KiB, 256 KiB): at most log2(6), about 2.6 bits, instead of the length itself.
Verified in `tests/padding.rs` (every length in a bucket gives the same ciphertext size) and in the measurement.

What it costs: bandwidth only. A payload just over a bucket boundary costs up to 4 times its size (4097 bytes become
16384), and above 64 KiB a payload is padded to 256 KiB. Measured over a whole `balanced` send (handshake, three probes,
payload, close; both directions): +0.0% to +1.9% for payloads up to 1 KiB, where the 13 KB handshake dominates; +68% to
+70% (4097 B), +134% to +137% (20,000 B) and +142% to +143% (100,000 B) in the worst cases measured; +0.0% at exact
bucket sizes. Latency on a GitHub-hosted runner (loopback, median of 50 whole sends, run 47406656326): padding
100,000 B to 262,144 B added about 1 ms (3.66 to 4.62 ms in `baseline`, 3.78 to 4.93 ms in `balanced`); in the other
cells the difference stayed within about 0.8 ms either way with no consistent sign. In the noisier session container
no cell showed a consistent difference. On a real link the extra bytes also cost transfer time at the link's rate.

## Residual leakage (not addressed)

1. **That PathGuard is in use, and between whom.** The hello and ack have fixed, distinctive sizes, and carry both
   parties' public keys and identity ids in plaintext. An observer can link every session between the same pair.
2. **Message types.** Tags are plaintext, so the observer classifies every message: handshake, probe, payload, ack.
   Payload-like decoys are encrypted but carry the probe tag, so they do not hide which message is the payload.
3. **Probe content.** Interception probes (`pgprobe:` marker) and bait are readable by design (owner decision: the marker
   stays). The observer knows a verification phase is running and can count probes, which reveals the policy.
4. **Timing.** No jitter, batching or cover traffic: message order and spacing are visible, and so are withheld sends
   (no payload), retries (a second hello) and the end of the session (close).
5. **The bucket.** Padding reveals which bucket the payload is in, and a sender who always sends the same bucket is
   recognisable. Repeated sends of related data can still be correlated by their bucket sequence.
6. **Session metadata.** Session ids are plaintext and stable for a session; source and destination addresses and
   ports are visible; canary tokens, if a snooper uses them, cause traffic to the canary service that the snooper's
   side of the network can see.

These leaks follow from the design (readable bait, plaintext framing over TCP) and from the owner's scope decision.
Removing them would need an encrypted transport layer under PathGuard (for example TLS or Noise, not planned), probes
that look like payload (option D in the session 6 handoff, declined), and timing options (declined).

## Prior art

Padding to a fixed set of sizes inside the encryption is established practice; nothing here is new.

* **TLS 1.3 (RFC 8446, section 5.4).** The record plaintext is `content || content_type || zeros`; the receiver scans
  back over the zeros to find the type. PathGuard uses the same layout with a fixed marker byte instead of a content
  type. TLS 1.3 defines the mechanism but leaves the padding policy to the implementation.
* **EDNS(0) padding policies (RFC 8467, Experimental, 2018).** Recommends block-length padding for encrypted DNS:
  queries to a multiple of 128 bytes, responses to a multiple of 468. Block padding has a constant worst-case overhead
  per message, which suits short messages; PathGuard's payloads range from bytes to 256 KiB, so it uses exponential
  buckets instead.
* **Padmé (Nikitin et al., "Reducing Metadata Leakage from Encrypted Files and Communication with PURBs", PETS 2019).**
  Pads to lengths whose low bits are zero, so leakage grows as O(log log M) bits for a maximum length M, with overhead at
  most about 12%. Padmé leaks more distinct sizes than PathGuard's buckets but costs far less bandwidth; PathGuard's
  powers of four leak at most six classes at up to 4 times the size. Operators who prefer lower overhead can list more,
  closer buckets (up to 16).

Sources: [RFC 8446](https://www.rfc-editor.org/rfc/rfc8446#section-5.4),
[RFC 8467](https://www.rfc-editor.org/rfc/rfc8467.html),
[PURBs and Padmé, PETS 2019](https://petsymposium.org/popets/2019/popets-2019-0056.php).

## Evidence

* `tests/padding.rs`: wire ciphertext length equals bucket + 17 for 12 sizes from 0 to 262144 bytes; data delivered
  exactly; same size within a bucket; custom buckets; policy parsing and bounds; preset files match the presets;
  plaintext without marker refused.
* `examples/traffic_shape.rs` and `testing/traffic/analyze_shape.py`; workflow `traffic-shape.yml` for GitHub-hosted runs.
* `assets/tests/traffic-shape-47406656326/`: 1,800 sends on loopback on a GitHub-hosted runner (test bed: GitHub
  Actions, loopback; not a network).
* `assets/tests/traffic-shape-container-1/`: the same 1,800 sends in the Claude Code session container (test bed:
  session container, loopback; not a network).
