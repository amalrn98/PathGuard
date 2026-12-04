# Deploying a PathGuard receiver

Status: beta (since 2026-12-04, version 0.2.0-beta.1), written in session 8. PathGuard has **not** had an independent security review
(issue #21). Do not use it to protect real secrets until that review is done and its findings are fixed.

This guide sets up one receiver as a long-running service, either under systemd or as a container, and the senders
that talk to it. It is written for someone outside the project. Every step here is run in CI by
`.github/workflows/package.yml` (scripts in `packaging/test/`); the evidence is in `assets/tests/packaging-*/`.

What PathGuard does and does not do: it authenticates the receiver by a pinned key, encrypts and authenticates the
payload, and withholds the payload when it detects active tampering on the path. It does **not** detect a relay that
only forwards traffic. See `README.md` and `docs/THREAT_MODEL.md`.

## 1. Before you start

Read `docs/OPERATIONS.md` sections 1 and 5. In short, the deployment must provide:

* **A firewall** that exposes only the receiver port (default 9100/tcp), and only to the networks your senders use.
  The admin port (metrics and health, default 9101) stays on loopback.
* **Rate limiting in front** of a receiver that is reachable from the internet (a firewall rate rule, a TCP proxy or
  a provider's DDoS protection). The receiver's own limits bound CPU and memory, but a flood above its global cap
  still delays senders it has not seen before.
* **Time synchronisation** (NTP or equivalent) on the receiver and every sender: hellos older or newer than 120 s are
  refused.
* **Secret storage** for the receiver identity file, an offline **backup identity** and a **prepared revocation**
  (`docs/KEY_MANAGEMENT.md`). Disable core dumps and use encrypted swap on the receiver host.
* **Disk space and cleanup** for saved payloads. The receiver writes every delivered payload to `save_dir` and never
  deletes anything there; your application must take the files away.
* **Log retention.** The receiver writes one line per event to standard output; journald or the container runtime
  stores and rotates it.

Platforms: Linux on x86_64 and aarch64 (both tested in CI). TCP only.

## 2. Get the software

Choose one:

* **Release binary** (from the beta release on): download `pathguard-<version>-<target>` and `SHA256SUMS` from the
  GitHub release, check the hash, and install it:

  ```bash
  sha256sum --check --ignore-missing SHA256SUMS
  ```

  ```bash
  sudo install -m 0755 pathguard-<version>-x86_64-unknown-linux-gnu /usr/local/bin/pathguard
  ```

* **Container image:** `ghcr.io/amalrn98/pathguard`. Tags: `main` (latest commit on `main`), `sha-<commit>` (one
  commit), and the release version (for example `0.2.0-beta.1`). Each tag covers linux/amd64 and linux/arm64. Pin the
  digest in production: `docker buildx imagetools inspect ghcr.io/amalrn98/pathguard:<tag>` prints it.

* **From source** (Rust 1.97 or later):

  ```bash
  cargo build --release --locked
  ```

## 3. Keys

On the receiver host, as root, create the receiver identity, a backup identity and a revocation for each. Keep the
backup identity and both revocations offline (for example on removable media in a safe).

```bash
sudo install -d -m 0755 /etc/pathguard
```

```bash
sudo pathguard keygen /etc/pathguard/receiver.key --revocation-out receiver.revocation
```

```bash
pathguard keygen backup.key --revocation-out backup.revocation
```

`keygen` prints the **public identity** (64 hex characters). Senders pin the receiver's public identity and,
optionally, the backup's (`--receiver-backup`). Give senders the public identities over a channel you trust; they are
not secret, but a wrong one means the sender trusts the wrong receiver.

To keep the identity encrypted at rest, add `--passphrase-file FILE` to `keygen` (Argon2id and ChaCha20-Poly1305)
and store the passphrase in `/etc/pathguard/passphrase` with mode 0600; the systemd unit hands it to the service as a
credential (section 4). An encrypted identity costs 64 MiB and well under a second at each start.

Each sender creates its own identity with `pathguard keygen sender.key` and gives you its public identity. Put the
sender identities you accept in `/etc/pathguard/allow.txt`, one per line (`#` starts a comment):

```text
# sender identities allowed to deliver
3f9c...e1a0 # billing host
```

The allow-list holds public keys only, so mode 0644 is fine.

## 4. Run under systemd

Files: `packaging/systemd/pathguard-recv.service` (the unit) and `packaging/systemd/recv.toml` (the configuration).

```bash
sudo install -m 0644 packaging/systemd/recv.toml /etc/pathguard/recv.toml
```

```bash
sudo install -m 0644 packaging/systemd/pathguard-recv.service /etc/systemd/system/pathguard-recv.service
```

```bash
sudo systemctl daemon-reload && sudo systemctl enable --now pathguard-recv
```

What the unit does:

* Runs as a **dynamic, unprivileged user** (`DynamicUser=yes`) with no capabilities, a read-only file system except
  `/var/lib/pathguard` (`StateDirectory`), a system call filter, and the other hardening options listed in the unit.
  `systemd-analyze security pathguard-recv` scores the unit; the CI result is archived with the packaging evidence.
* Keeps the identity file root-only on disk: `LoadCredential=identity:/etc/pathguard/receiver.key` gives the service a
  private copy under `/run/credentials/pathguard-recv.service/`, which the configuration names.
* For an encrypted identity, uncomment `LoadCredential=passphrase:/etc/pathguard/passphrase` in the unit and
  `passphrase_file` in `recv.toml`.
* `systemctl reload pathguard-recv` sends SIGHUP: the allow-list file is read again. A file that does not parse keeps
  the current list; removed senders lose their live sessions.
* Restarts the receiver if it exits with an error. A restart drops live sessions (senders retry with a new handshake)
  and the in-memory replay cache (`docs/THREAT_MODEL.md`).
* Caps memory at 512 MiB and tasks at 512, above the computed budget of about 150 MiB with default limits.

Check it:

```bash
pathguard health 127.0.0.1:9101
```

```bash
journalctl -u pathguard-recv -o cat -n 20
```

## 5. Run as a container

The image is distroless (no shell, no package manager), runs as uid and gid 65532, and has a `HEALTHCHECK` that runs
`pathguard health 127.0.0.1:9101` inside the container. Configuration: `packaging/container/recv.toml`.

Prepare a configuration directory and a data directory on the host:

```bash
sudo install -d -m 0755 /srv/pathguard/etc && sudo install -d -o 65532 -g 65532 -m 0700 /srv/pathguard/data
```

```bash
sudo cp packaging/container/recv.toml /etc/pathguard/receiver.key /etc/pathguard/allow.txt /srv/pathguard/etc/
```

```bash
sudo chown 65532:65532 /srv/pathguard/etc/receiver.key && sudo chmod 0600 /srv/pathguard/etc/receiver.key
```

Run it with a read-only root file system and no capabilities:

```bash
docker run -d --name pathguard --restart on-failure -p 9100:9100 -v /srv/pathguard/etc:/etc/pathguard:ro -v /srv/pathguard/data:/var/lib/pathguard --read-only --cap-drop ALL --security-opt no-new-privileges ghcr.io/amalrn98/pathguard:<tag>
```

`docker inspect -f '{{.State.Health.Status}}' pathguard` reports `healthy` once the receiver answers. The admin port is
on the container's loopback and is not published. To scrape metrics from outside, set `[admin] listen` to
`0.0.0.0:9101` and publish the port only on a private interface (`-p 127.0.0.1:9101:9101`); the endpoint has no
authentication.

For an encrypted identity, mount the passphrase as a secret file (for example `-v /srv/pathguard/passphrase:/run/secrets/pathguard-passphrase:ro`,
owned by 65532, mode 0400) and set `passphrase_file` in `recv.toml`. Reload the allow-list with
`docker kill -s HUP pathguard`.

## 6. Configuration reference

`pathguard recv --config FILE` reads a TOML file. Unknown keys are an error. Relative paths are taken from the
directory of the file. Only `--passphrase-file` may be given on the command line next to `--config`; every other
`recv` flag belongs in the file.

| Key | Meaning | Default |
|---|---|---|
| `identity` | Identity file, plain or encrypted (required) | |
| `passphrase_file` | Passphrase of an encrypted identity file | |
| `listen` | Receiver address | `127.0.0.1:9100` |
| `allow_file` | Allow-list file, re-read on SIGHUP | |
| `allow_senders` | List of allowed sender identities | |
| `allow_any` | Accept any sender that completes a signed handshake (tests only) | `false` |
| `save_dir` | Directory for delivered payloads | none: payloads are only logged |
| `log_format` | `text` or `json` | `text` |
| `stats_secs` | Log the counters every N seconds (0: never) | `0` |
| `[admin] listen` | Address for `/metrics` and `/healthz` | none: no admin listener |
| `[limits] ...` | Every receiver limit in `docs/OPERATIONS.md` section 3, by its `ReceiverConfig` name (`max_sessions`, `max_handshakes_per_window`, `session_ttl_secs`, ...), plus `per_ip_hellos`, `per_ip_window_secs`, `max_connections` (at most 4096) and `read_timeout_secs` | defaults of section 3 |

Exactly one of `allow_file`, `allow_senders` and `allow_any = true` must be set. Limits can be lowered freely; values
above the hard ceilings are refused at start.

Saved payloads are named `payload-<unix seconds>-<n>-<first 16 hex digits of the SHA-256>.bin` (mode 0600). Each is
written to a temporary file and renamed, so a reader never sees a partial file, and an existing file is never
overwritten. A payload that cannot be saved is logged as `save-failed`; it has already been acknowledged to the
sender, so watch for that event.

## 7. Logs

`log_format = "json"` prints one JSON object per line with `ts` (Unix seconds), `event`, `msg` (the text form) and
the fields below. `text` prints `<ts> <event> <msg>`, the format earlier versions printed.

| Event | Fields | When |
|---|---|---|
| `identity` | `public_identity`, `fingerprint` | At start |
| `listening` | `addr` | At start |
| `admin` | `addr`, `warning` | Admin listener started; a warning if it is not on loopback |
| `allow-list` | `loaded` or `added`, `removed`, `sessions_closed`, `file`, `error` | Loaded at start, reloaded, or reload failed |
| `delivered` | `n`, `bytes`, `sha256` | A payload was delivered |
| `saved`, `save-failed` | `n`, `file` or `error` | Payload written to `save_dir`, or not |
| `stats` | `sessions`, `delivered_waiting`, `rejected_*` | Every `stats_secs` |

Logs contain public identities, payload sizes and hashes, never payloads or secrets.

## 8. Metrics and health

`GET /metrics` on the admin address returns the Prometheus text format. Counters reset when the receiver restarts.

| Metric | Type | Meaning |
|---|---|---|
| `pathguard_uptime_seconds` | gauge | Seconds since start |
| `pathguard_sessions` | gauge | Live sessions |
| `pathguard_delivered_waiting` | gauge | Delivered payloads not yet handed over (backpressure) |
| `pathguard_replay_cache_entries` | gauge | Hellos in the replay cache |
| `pathguard_connections_accepted_total` | counter | TCP connections accepted |
| `pathguard_connections_refused_total` | counter | Connections dropped at `max_connections` |
| `pathguard_hellos_busy_per_source_total` | counter | Hellos answered Busy by the per-source limit |
| `pathguard_hellos_rejected_total{reason}` | counter | Hellos refused: `unauthorized`, `version`, `downgrade`, `stale`, `replayed_hello`, `bad_signature`, `rate_limited`, `capacity` |
| `pathguard_hellos_admitted_known_good_total` | counter | Hellos admitted past the global cap as known-good pairs |
| `pathguard_payloads_delivered_total` | counter | Payloads delivered |
| `pathguard_payload_bytes_delivered_total` | counter | Payload bytes delivered |
| `pathguard_sessions_expired_total` | counter | Sessions reclaimed after their lifetime |
| `pathguard_version_info{version}` | gauge | Always 1 |

Signals worth an alert: a rising `rejected_total{reason="bad_signature"}` (someone holds a permitted identity's
public key but not its private key, or a sender is misconfigured), `reason="stale"` from known senders (clock drift),
`reason="rate_limited"` or `connections_refused_total` (load or a flood), and any `save-failed` log line. These are
suggestions, not tested alert rules.

`GET /healthz` answers 200 `ok` when the receiver's state can be locked within 1 s, otherwise 503. It does not test
the network path from senders. `pathguard health [ADDR]` exits 0 on 200 and 2 otherwise. The admin listener serves
8 connections at once with a 2 s deadline each and has no authentication.

## 9. Senders

On each sender, pin the receiver (and its backup) and send:

```bash
pathguard send --receiver <RECEIVER_HEX> --receiver-backup <BACKUP_HEX> --identity sender.key --path main=receiver.example:9100 --file report.pdf
```

Several `--path` flags give multi-path verification; `--policy` picks `baseline`, `balanced` (default) or
`paranoid` (`docs/PROTOCOL.md`). Exit codes: 0 delivered, 3 withheld, 4 sent but not acknowledged, 5 handshake
failed, 6 receiver busy, 2 usage error. Payloads are limited to 256 KiB per send.

## 10. Operations

* **Upgrade:** replace the binary or pull the new image tag, then restart. Live sessions are dropped; senders retry.
  Read `CHANGELOG.md` first: within protocol version 2 the wire format is frozen (`docs/PROTOCOL.md` 2.2).
* **Add or remove a sender:** edit `allow.txt`, then `systemctl reload pathguard-recv` (or `docker kill -s HUP`).
  Check the `allow-list` log line.
* **Receiver key compromised or lost:** switch to the backup identity on the receiver, and hand senders the prepared
  revocation of the old key (`send --revocation FILE`). See `docs/KEY_MANAGEMENT.md`.
* **Backups:** the receiver keeps no state worth backing up besides its identity and configuration; saved payloads
  belong to your application.

## 11. What has been tested, and how

`package.yml` runs on every pull request that touches the packaging, on every push to `main` and on release tags:

* **systemd** (GitHub-hosted Ubuntu runner, x86_64): installs the unit with an encrypted identity through
  `LoadCredential`, checks the process is not root, delivers from an allowed sender, refuses an unlisted one, reloads
  the allow-list, kills the process and checks the restart, reads the metrics, checks every receiver log line is JSON,
  and records `systemd-analyze security`.
* **Container** (GitHub-hosted runners, amd64 and arm64): builds the image, runs it read-only with no capabilities
  as in section 5, waits for the health check, delivers a payload from a second container, and checks the logs.

All of this is on loopback inside one runner. It shows the packaging works as described; it is not a load test and
says nothing about behaviour over days (`docs/OPERATIONS.md` section 6).
