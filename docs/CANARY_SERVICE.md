# Canary service

A canary token only means something if touching it can be observed **outside** the sender. The in-process `Honeypot` is for the simulator. For real deployments PathGuard ships a separately deployable listener (`CanaryService`) and a sender-side client (`RemoteCanary`).

## Run it

```bash
pathguard canary-keygen canary.key          # shared reporting key, mode 0600
pathguard canary-serve --listen 0.0.0.0:8099 --key-file canary.key
```

Options: `--ttl SECS` (retention, default 86 400), `--log-source` (store peer addresses, off by default).

Sender side:

```rust
use pathguard::canary_service::RemoteCanary;
use pathguard::clock::SystemClock;
use std::sync::Arc;

let remote = RemoteCanary::new("canary.example.org:8099", key, Arc::new(SystemClock));
let sender = Sender::new(identity, receiver_pub, Policy::paranoid())
    .with_canary_source(Arc::new(remote))
    .with_bait_base_url("https://canary.example.org");   // bait URLs: <base>/c/<token>
```

Put TLS in front of the service (a reverse proxy is enough). The reporting key authenticates answers but does not hide the token list.

## How a token gets from the sender to an alert

1. The sender derives tokens from the session canary key (HKDF output, so unguessable and unique per session).
2. **Before** any bait leaves, the sender calls `POST /register` with the tokens it is about to use. The body is authenticated with HMAC-SHA256 under the reporting key and carries a nonce and a timestamp.
3. Bait carrying the token (`<base>/c/<token>`) is sent in probes.
4. If anyone fetches `GET /c/<token>`, the service records an event, but **only for registered tokens**. The reply is always `200 ok`, so a visitor cannot learn which tokens are registered, and random traffic cannot fill the store.
5. The sender polls `GET /events?nonce=<n>&tokens=<its tokens>`. The answer contains the nonce, the service time, the events, and an HMAC over all of it **including the question**.

## What the authentication buys

| Attack | Result |
|---|---|
| Forged event added to an answer | Tag invalid, `Untrusted` |
| Real event silently removed | Tag invalid, `Untrusted` |
| Old genuine answer replayed | Nonce mismatch, `Untrusted` |
| Answer for a different token list | Tag invalid, `Untrusted` |
| Answer with a stale timestamp | Rejected (120 s skew) |
| Someone else's key | Registration answers 401, `Untrusted` |
| Random hits on the bait URL | Ignored unless registered; same reply as a registered token |

Because the answer is authenticated, **"no events" is itself a signed statement** that the service answered this question at this time.

## When the service cannot be reached

An outage is not a clean path.

* The report carries `canary_status: Unchecked` (as opposed to `Checked` or `NotUsed`) and a `CanarySourceFailure` finding.
* The finding is `Medium` by default (the send continues, with reduced confidence and a visible record).
* With `canary_required = true` (the `paranoid` preset) it is `Critical` and the payload is withheld.
* An answer that fails authentication is `Critical` under every policy, because it is evidence of tampering, not only an outage.

## Late events

A touch after release cannot undo a delivery. `Sender::collect_late_events()` polls for all remembered sessions (the latest 256), returns each event once with its session id, and marks the session compromised (`compromised_sessions()`). Sessions are single-use, so no later `send` reuses compromised keys. What to do about it (rotate keys, investigate the receiver, alert) is up to the application. A touch is an indicator of exposure, not proof of interception.

## Privacy and retention

* Events hold the token, a timestamp and a source label. The label is the literal `external` unless `--log-source` is set.
* Events and registrations expire after the TTL. Held registrations (100 000) and events (10 000) are capped; the oldest events go first.
  At most 8 events are stored per token; later hits on the same token are counted (`hits_collapsed`), not stored, so someone
  who holds one bait token cannot flood it to push other sessions' events out before their senders poll (issue #26).
* Tokens are random-looking and carry no payload, identity or session data.

## Limits

* The HTTP server is deliberately small (standard library only, 64 concurrent connections, at most 8 of them from one source
  group (IPv4 address or IPv6 /56), a 5 s deadline for each whole request plus 3 s per read, 16 KiB head, 256 KiB body).
  Refused connections get `503` and are counted (`connections_refused`). Put it behind a real proxy for anything public.
* Load behaviour (`tests/canary_load.rs`): a ninth connection from one source is refused while other sources are served;
  a peer dripping one byte at a time is cut at the deadline (before, a per-read timeout let it hold a slot indefinitely);
  64 slow connections from 8 sources fill the service until the deadline, after which it recovers by itself. That last
  case is the residual: about 8 sources can keep the service busy by reconnecting every 5 s, which needs a proxy or
  upstream connection limits to stop.
* Token limits: at most 4,096 tokens per registration (POST body) and per poll on the service side. `RemoteCanary` polls in batches of 453 tokens so the `GET /events` request line stays under the 16 KiB head limit; a request that still exceeds it gets `431`. Tested at 500, 1,024 and 4,096 tokens (`tests/canary_service.rs`).
* The reporting key is symmetric and shared by the service and every sender it serves. Rotate it by deploying a new key to both sides.
* The service is a single instance with in-memory state. A restart forgets registrations and events.
* The service sees every touch from anyone who finds the bait, including scanners. A hit is a signal to investigate, not a verdict.
