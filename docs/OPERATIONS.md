# Operational limits

Status: alpha, written in session 7 (2026-12-04). This page says what a PathGuard deployment can expect from the
software and what the deployment itself must provide. Values come from the code (file and constant named) or from the
measurements named; anything computed rather than measured says so.

## 1. Platforms and transport

* **Supported:** Linux on x86_64 and aarch64 (owner decision, session 7). CI builds and tests on x86_64 Linux
  (GitHub-hosted `ubuntu-latest`) with Rust 1.97 (MSRV) and stable, and on aarch64 Linux (GitHub-hosted
  `ubuntu-24.04-arm`) with Rust 1.97 (`test (aarch64)`, from session 8). The container image is built and tested on
  both (`package.yml`).
* **Other systems:** the code avoids Linux-only calls except where noted, but macOS and Windows are not built or tested
  and are not supported. The allow-list reload needs SIGHUP, so it is Unix only.
* **Transport:** TCP only, IPv4 and IPv6. UDP and QUIC are not planned (owner decision). Each message is one frame
  with a 4-byte length prefix (`src/transport.rs`). PathGuard does its own authentication and encryption; it does not
  run inside TLS and does not need it.
* **Clock:** both sides need a clock within 120 s of true time (`max_clock_skew_secs`, ceiling 300). Run NTP or an
  equivalent on every host.

## 2. Size limits

| Limit | Value | Where |
|---|---|---|
| Payload per send | 256 KiB (262144 bytes) | `limits::MAX_PAYLOAD_BYTES` |
| Largest frame | payload ciphertext (256 KiB + 17 bytes) + 1024 | `limits::MAX_MESSAGE`, `transport::MAX_FRAME` |
| Paths per send | 16 | `limits::MAX_PATHS` |
| Probes per path / per session | 64 / 1024 | `limits::MAX_PROBES_PER_PATH`, `MAX_PROBES_PER_SESSION` |
| Probe body | 16 KiB + tag | `limits::MAX_PROBE_PLAINTEXT` |
| Hello / ack on the wire | 6633 / 6496 bytes (6637 / 6500 with framing) | `docs/PROTOCOL.md` section 2 |
| Extension block | 8 entries, 1024 value bytes | `extensions::MAX_EXTENSIONS`, `MAX_EXTENSION_BYTES` |
| Padding buckets | at most 16, each at least 16 bytes | `padding::MAX_BUCKETS`, `MIN_BUCKET` |
| Pinned receiver keys | 4 | `pinning::MAX_PINS` |
| Allow-list file | 100000 entries, 16 MiB | `allowlist::MAX_ENTRIES`, `MAX_FILE_BYTES` |

There is no streaming or chunking. `send` refuses a payload above 256 KiB; larger data must be split by the
application, and each part is a separate send with its own handshake.

## 3. Receiver limits

Defaults and the hard ceilings a configuration may not exceed (`ReceiverConfig`, `src/receiver.rs`; `ServeConfig`,
`src/transport.rs`). The `recv` command exposes the ones marked with a flag; a configuration file (`recv --config`, `[limits]` table,
`docs/DEPLOYMENT.md`) can set every one of them, within the same ceilings.

| Setting | Default | Ceiling | Flag |
|---|---|---|---|
| Clock skew | 120 s | 300 s | |
| Session lifetime | 300 s | 3600 s | |
| Live sessions | 1024 | 65536 | |
| Sessions per sender | 16 | live sessions | |
| Handshake window | 10 s | 3600 s | `--handshake-window-secs` |
| Hellos per window, global (pairs not known-good) | 2048 | | `--max-handshakes` |
| Hellos per window, per (identity, source group) | 16 | | `--max-handshakes-per-pair` |
| Known-good pair lifetime / capacity | 600 s / 4096 | | `--known-good-ttl-secs` |
| Replay cache | 16384 hellos | 1048576 | |
| Payloads per session | 16 | 1024 | |
| Delivered items waiting / bytes waiting | 64 / 8 MiB | 4096 / 64 MiB | |
| Hellos per source address per 10 s (IPv6 grouped by /56) | 64 | | `--per-ip-hellos` (0 disables) |
| Source addresses tracked | 65536 | | |
| Open connections | 256 | | |
| Read timeout per connection | 8 s | | |

Measured costs (GitHub-hosted runner, `assets/tests/handshake-cost-47277848506/`): a refused hello costs at most about
60 us of receiver CPU, an accepted one about 1.5 ms. The global cap of 2048 hellos per 10 s is sized so signature work
stays near 0.12 s per 10 s. Behaviour under a 200-source flood is in `assets/tests/dflood-README.md` (network
namespace bench).

Memory, computed from the limits above, not measured: up to 256 connections each holding at most one frame (about
263 KiB) is about 66 MiB; the delivered queue adds up to 8 MiB by default; sessions, the replay cache and the address
tracker add a few MiB. Loading an encrypted identity file uses 64 MiB once at start (Argon2id). Plan for about 150 MiB
per receiver process with the defaults. Raising the ceilings raises this.

## 4. Canary service limits

From `src/canary_service.rs` and `docs/CANARY_SERVICE.md`: single instance; 64 connections, 8 per source group;
request head 16 KiB, body 256 KiB, whole-request deadline 5 s; 4096 tokens per request; 8 stored events per token;
at most 4 reporting keys (current and 3 previous). About 8 reconnecting sources can keep it busy, so a public canary
service needs a proxy in front.

## 5. What the deployment must provide

PathGuard is a process with a TCP port. It does not provide the following, and a deployment that needs them must add
them:

* **Firewalling.** Expose only the receiver's listen port, and only to the networks senders use. The canary service
  should be reachable from wherever bait may be opened, and nothing else on the host should be.
* **Rate limiting upstream for public receivers.** The in-process limits bound CPU and memory, but a flood above the
  global cap still delays first-contact senders (measured residual, `docs/THREAT_MODEL.md`). A receiver open to the
  internet, or one using `--allow-any`, needs connection and rate limits in front (firewall rules, a TCP proxy or a
  provider's DDoS protection).
* **Time synchronisation** (section 1).
* **Secret storage.** Identity files with mode 0600 owned by the service user, or the encrypted form with the
  passphrase handed over by the service manager (`docs/KEY_MANAGEMENT.md`). Disable core dumps and use encrypted swap
  on receivers. Keep backup identity files and prepared revocations offline.
* **Distribution of revocation files and allow-list changes.** There is no online service for either.
* **Supervision and restart.** Run the receiver under a service manager. Receiver state (sessions, replay cache,
  known-good pairs, delivered queue) is in memory: a restart drops live sessions (senders retry with a fresh
  handshake) and the replay cache (residual in `docs/THREAT_MODEL.md`). There is no clustering or failover; two
  receivers with the same key do not share state.
* **Log handling.** Logs go to standard output, one line per event; rotation and retention are the service manager's
  job. JSON log lines, a Prometheus metrics endpoint and a health check are described in `docs/DEPLOYMENT.md`.
* **Storage for `--save-dir`.** Delivered payloads are written as files (never overwritten, `docs/DEPLOYMENT.md`
  section 6); disk space and cleanup are not managed.
* **Canary service hosting** if canaries are used (section 4), with its own key and state directory.

## 6. What these limits do not cover

No load test of a long-running receiver has been done; the figures in section 3 are per-operation measurements and
the flood bench. Throughput of sustained traffic, and behaviour over days, are not measured.
