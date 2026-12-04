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
* The reporting key is symmetric and shared by the service and every sender it serves. See "Key rotation" below.
* One process per state directory (enforced by a lock file). Several instances behind a load balancer would each hold
  part of the registrations and answer "no events" for the rest, which is a false all-clear; run one instance.
* Without `--state-dir` the state is in memory only and a restart forgets registrations and events.
* The service sees every touch from anyone who finds the bait, including scanners. A hit is a signal to investigate, not a verdict.

## Restarts (`--state-dir`)

```bash
pathguard canary-serve --listen 0.0.0.0:8099 --key-file canary.key --state-dir /var/lib/pathguard-canary
```

With a state directory the service writes every registration and every stored event to `canary.journal` and syncs it to
disk before it answers. On start it replays the journal, so a restart (crash, deploy, reboot) keeps the registrations and
events that have not expired. Without this, a restart between a bait touch and the sender's poll turned a real touch into
an authenticated "no events" answer (issue #25).

* Format: one text line per record, `R <token> <expires>` or `E <token> <observed> <source>`, each followed by a
  checksum (the first 8 bytes of SHA-256 over the line). The checksum catches torn writes and disk damage. It is not a MAC:
  whoever can write the directory can also read the reporting key, so file permissions are the protection. Keep the
  directory mode 0700 and owned by the service user.
* Replay skips lines with a bad checksum, an unknown kind, an overlong line or a line cut short by a crash, and counts them
  (`journal_bad_records`). It drops expired records and applies the same limits as at run time (`max_tokens`,
  `max_events`, 8 events per token). The start-up message reports `restored N records, skipped M damaged`.
* Retention: the journal holds the same data as memory (tokens, timestamps, source labels) and the same TTL applies. It is
  rewritten from the live state on start and whenever it holds more than twice the live records plus 1,024, so expired
  data leaves the disk within one compaction. The rewrite goes to a temporary file that is synced and renamed, so a crash
  leaves either the old or the new journal.
* Write failures: if a registration cannot be written the service answers `503` and does not register the tokens, so the
  sender fails closed. If an event cannot be written it is still kept in memory and counted (`journal_write_errors`);
  that event is lost only if the service also restarts before the sender polls.
* A second process on the same directory is refused at start (`canary.lock`, an advisory lock on the file).
* Backup: copying `canary.journal` while the service runs gives a usable snapshot (a torn last line is skipped on replay).
  Restoring an old copy brings back old registrations but cannot invent events, so it can only lose touches, never fake
  them. Statistics counters are not persisted.
* Recovery from a damaged journal: start the service; damaged lines are skipped and the rewrite on start removes them. To
  start empty, stop the service and delete `canary.journal`. Touches on sessions registered before that are then
  ignored, the same loss as a restart without a state directory.

Tested in `tests/canary_persistence.rs`: restart keeps registrations and events; expired records are not restored; a
changed line and a torn tail are skipped and counted; a record written after a torn tail survives; a second process is
refused; 3,000 registrations with short TTL keep the journal under the compaction bound; replay obeys smaller limits.
The test bed is the local file system of the test machine; no crash or power-loss injection was done.

## Key rotation

The service accepts up to four keys: the current one (`--key-file`) and up to three previous ones
(`--previous-key-file`, repeatable).

1. Generate the new key (`pathguard canary-keygen new.key`).
2. Restart the service with `--key-file new.key --previous-key-file old.key`. It accepts registrations under either key
   and signs every `/events` answer with each key (one `tag` line per key, the current key first). A client accepts the
   answer if any tag verifies under its own key.
3. Move the senders to the new key, one at a time.
4. Once no sender uses the old key, restart the service without `--previous-key-file`. Registrations and answers under
   the old key are then refused (`401`, and the client rejects the answer).

With a state directory, the journal survives the restarts in steps 2 and 4, so rotation loses no registrations. Keys are
not stored in the journal.
