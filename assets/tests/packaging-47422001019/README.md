# Packaging test, run 47422001019

Test bed: **GitHub-hosted runners**, loopback inside each runner (not a network test). Workflow
`.github/workflows/package.yml`, pull request #77, commit `1e089774a5eb1f4ba2fd38ddb3dd692c1720e797`, 2026-12-04.
Run: https://github.com/amalrn98/PathGuard/actions/runs/47422001019. Scripts: `packaging/test/systemd-smoke.sh`,
`packaging/test/container-smoke.sh`. Result: **all three jobs passed** on their first run.

| Job | Runner | Result |
|---|---|---|
| systemd unit | `ubuntu-latest` (x86_64) | Pass |
| image (amd64) | `ubuntu-latest` | Pass |
| image (arm64) | `ubuntu-24.04-arm` | Pass |

## systemd unit (`systemd-job.log`)

* Encrypted identity (Argon2id) and its passphrase handed over with two `LoadCredential=` lines; the receiver
  started and `pathguard health` answered.
* Main process user `pathguard-recv` (systemd dynamic user), not root.
* Allowed sender: delivered (exit 0), payload saved. Sender not on the allow-list: refused (exit 5, handshake failed),
  counted as `pathguard_hellos_rejected_total{reason="unauthorized"}`.
* `systemctl reload`: allow-list re-read, the new sender delivered (exit 0).
* `systemctl kill -s KILL`: restarted by `Restart=on-failure` (pid 3706 to 3772), delivered again. Three saved
  payload files, none overwritten.
* Receiver log: 15 lines, every one parses as JSON; 3 `delivered` events. The 10 other journal lines are
  systemd's own.
* `systemd-analyze security`: overall exposure **1.1 OK** (`systemd-security.txt`, full table). Items still open
  (`✗`) include `PrivateNetwork=` (the service needs the network) and `RestrictAddressFamilies` allowing
  AF_INET, AF_INET6 and AF_UNIX.
* Metrics after the restart: `systemd-metrics.txt` (counters reset on restart, as documented).

## Container image (`image-amd64-job.log`, `image-arm64-job.log`)

* Built from the `Dockerfile` (digest-pinned bases), user `65532:65532`, `pathguard version` runs.
* Run as in `docs/DEPLOYMENT.md` section 5: read-only root file system, `--cap-drop ALL`,
  `no-new-privileges`, configuration mounted read-only. Docker health status reached `healthy`.
* A second container sent one payload over loopback (`--network host`); the saved file matched.
* 6 log lines, all JSON: allow-list, identity, listening, admin, delivered, saved.
* Image size as reported by `docker image inspect`: 10117915 bytes (amd64), 35702037 bytes (arm64). The
  difference is **not explained**; it may come from how the two runners' Docker installations count size. Not
  investigated.

## What this does not show

One runner, loopback, a few deliveries: it shows the packaging works as documented. It is not a load test, not a
network test, and says nothing about behaviour over days.

## Files

Job logs fetched with `gh api repos/amalrn98/PathGuard/actions/jobs/<id>/logs` (job ids 145352653836,
145352654386, 145352654472), ANSI colour codes removed, otherwise unchanged. The two `systemd-*.txt` files are
excerpts of `systemd-job.log`. Checked for key material: none (only public identities appear). SHA-256:

```text
c45beb877fbdd985c3ba4b037f8a1329d2c2b3e1cb72b91b08a32dc49e963d1d  image-amd64-job.log
eec2e82447fca0545f90239e23d3626fa44ed29b155116226f6cc2e191474784  image-arm64-job.log
66ff17ebe6dea70a599a3c993fa2c7877c73586bc17922e0e0d0f1c3ea06a3e7  systemd-job.log
3b7386785e4c247cb9e869e90995460aca3413580fbf1bb0b1c2359fcbf621c1  systemd-metrics.txt
a0e8393cb618a94c2977af94167d526f3eecabefe4f264e0976b22befca01e2c  systemd-security.txt
```
