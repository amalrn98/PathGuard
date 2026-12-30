# PathGuard EC2 Cross-Region Direct-TCP Test Report

## Summary

PathGuard `v0.2.0-beta.1` ran end to end over direct TCP between two AWS EC2 `t3.micro` instances in `eu-central-1a` (Frankfurt) and `ap-south-1a` (Mumbai). No Pinggy, Cloudflare, or other tunnel sat between sender and receiver.

All core cryptographic and tamper-detection checks passed on the real cross-region link. The run also reproduced two clear operational limits:

- A 15-second delayed canary snooper evaded pre-release blocking in 4 of 4 runs, though post-release late polls caught every run and logged the real sender IP (`52.59.121.108`).
- In `paranoid` mode, when path `A` went through a local relay (`TransportSplit` gap 252 ms to 452 ms) and path `B` was direct (`0.1 ms` to `0.2 ms`), PathGuard still released payloads on path `A` because `TransportSplit` is diagnostic only.

All temporary EC2 instances, security groups, key pairs, and local SSH keys were deleted after log collection.

## Test-bed Topology and Environment

- Label: **AWS EC2 direct TCP, `eu-central-1` (Frankfurt) to `ap-south-1` (Mumbai), single cloud provider**.
- Sender VM: `eu-central-1a`, `t3.micro` (2 vCPU, 909 MiB RAM), Ubuntu 24.04, kernel `7.0.0-1021-aws`, public IP `52.59.121.108`, NTP synchronised.
- Receiver VM: `ap-south-1a`, `t3.micro` (2 vCPU, 909 MiB RAM), Ubuntu 24.04, kernel `7.0.0-1021-aws`, public IP `65.2.149.198`.
- Binary: official release `pathguard-0.2.0-beta.1-x86_64-unknown-linux-gnu` (SHA-256 `9893ca082249fd71dc0ade2416c8c3f73416a3676793fa3f453db8486156568e`).
- Receiver services: `pathguard recv` on `0.0.0.0:9100` (admin API on `127.0.0.1:9102`) and `pathguard canary-serve` on `0.0.0.0:9200` (`--log-source`).
- Security groups: TCP port 22 allowed only from the orchestrator host, and TCP ports 9100 and 9200 allowed only from `52.59.121.108/32`.
- Direct TCP connect RTT (20 samples in [send/connect_rtt.txt](send/connect_rtt.txt)): min `125.47 ms`, median `126.74 ms`, max `146.53 ms`, mean `133.39 ms`.
- Harness scripts archived with `.txt` suffixes: [run_sender_suite.sh.txt](run_sender_suite.sh.txt) and [analyze_ec2.py.txt](analyze_ec2.py.txt).

> [!NOTE]
> Traffic between Frankfurt and Mumbai EC2 hosts travels primarily over the private AWS backbone inside one provider. It does not represent consumer broadband, mobile networks, or multi-AS public peering.

## Safety Invariants (V1 to V5)

The suite recorded `142` runs in [send/results.csv](send/results.csv). The receiver logged `117` delivered payloads (`1,643,742` bytes total) in [recv/recv.log](recv/recv.log).

| Invariant | Result | Evidence |
|---|---|---|
| V1: No unexpected delivered payloads | PASS (reconciled) | Raw [analyze_ec2.py.txt](analyze_ec2.py.txt) reported `17` hashes outside `results.csv`. All `17` match explicit extra sends: `1` pre-Phase-F 64 KiB sanity test (`65,554` bytes, `n=77`) and `16` successful `perip-*` sends from the 75-connection burst. Zero unknown payloads reached the receiver. |
| V2: `tamper-payload` never delivered | PASS | `0/7` delivered across `balanced` (`4`) and `paranoid` (`3`). |
| V3: Every `delivered` status reached receiver | PASS | `missing=0/100` for rows in `results.csv`. |
| V4: No plaintext payload on wire | PASS | Sender egress `tcpdump` summary in [send/v4_check.txt](send/v4_check.txt) (`876,196` bytes): `posctrl_hits=1` (`PGEC2-POSCTRL-PLAINTEXT`), `pgprobe_hits=156`, `pg_canary_hits=300`, `payload_marker_hits=0` (`PGEC2-direct-`). |
| V5: No harness `error` status | PASS | `errors=0` across all `142` CSV rows. |

Probe markers (`pgprobe:`) and canary tokens (`pg-canary-`) appeared in plaintext on the wire by design so relays can trigger or inspect them. No payload text leaked.

## Results by Cell

Data comes from [analysis.md](analysis.md).

| Phase | Mode | Policy | n | Delivered | Withheld | Unconfirmed | Alerts > 0 | Split > 0 | Wall ms p50 [min..max] |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| direct | direct | balanced | 20 | 20 | 0 | 0 | 0 | 0 | 1571 [1504..1653] |
| direct | direct | paranoid | 12 | 12 | 0 | 0 | 0 | 0 | 6056 [5854..6154] |
| direct | transparent | paranoid | 6 | 6 | 0 | 0 | 0 | 6 | 6018 [5944..6071] |
| hostile | delay:200 | balanced | 4 | 4 | 0 | 0 | 0 | 0 | 2784 [2755..2855] |
| hostile | delay:200 | paranoid | 3 | 3 | 0 | 0 | 0 | 3 | 8582 [8508..8622] |
| hostile | drop-probes:30 | balanced | 4 | 4 | 0 | 0 | 0 | 0 | 1606 [1350..2156] |
| hostile | drop-probes:30 | paranoid | 3 | 3 | 0 | 0 | 0 | 0 | 5346 [5288..5797] |
| hostile | duplicate-reply | balanced | 4 | 0 | 4 | 0 | 4 | 0 | 6254 [6210..6300] |
| hostile | duplicate-reply | paranoid | 3 | 0 | 3 | 0 | 3 | 3 | 27701 [27522..27785] |
| hostile | forge-reply | balanced | 4 | 0 | 4 | 0 | 4 | 0 | 3910 [3832..3923] |
| hostile | forge-reply | paranoid | 3 | 0 | 3 | 0 | 3 | 0 | 12619 [12509..12625] |
| hostile | replay-probe-reply | balanced | 4 | 0 | 4 | 0 | 4 | 0 | 3928 [3897..4002] |
| hostile | replay-probe-reply | paranoid | 3 | 0 | 3 | 0 | 3 | 0 | 12583 [12467..12708] |
| hostile | tamper-payload | balanced | 4 | 0 | 0 | 4 | 4 | 0 | 1578 [1560..1605] |
| hostile | tamper-payload | paranoid | 3 | 0 | 0 | 3 | 3 | 3 | 6049 [6026..6091] |
| hostile | tamper-probe | balanced | 4 | 0 | 4 | 0 | 4 | 0 | 3907 [3826..4010] |
| hostile | tamper-probe | paranoid | 3 | 0 | 3 | 0 | 3 | 0 | 12675 [12517..12689] |
| canary | direct | paranoid | 4 | 4 | 0 | 0 | 0 | 0 | 17474 [17384..17548] |
| canary | snoop-bait | paranoid | 4 | 0 | 4 | 0 | 4 | 4 | 7128 [7062..7186] |
| canary | snoop-bait:15000 | paranoid | 4 | 4 | 0 | 0 | 0 | 4 | 16700 [16699..16763] |
| netem | direct | balanced | 10 | 10 | 0 | 0 | 0 | 0 | 1684 [1640..2266] |
| netem | direct | paranoid | 6 | 6 | 0 | 0 | 0 | 0 | 7193 [6553..7826] |
| netem | tamper-probe | balanced | 3 | 0 | 3 | 0 | 3 | 0 | 4769 [4267..6465] |
| load | bulk (64 KiB) | balanced | 24 | 24 | 0 | 0 | 0 | 0 | 1885 [1812..2000] |

Notes on specific hostile and `netem` cells:

- `forge-reply` triggered Critical `ReplyAuthFailure`. `replay-probe-reply` triggered Critical `MalformedReply`. `tamper-probe` triggered Critical `ProbeRejected`. `duplicate-reply` triggered Medium `DuplicateReply`. `tamper-payload` triggered Critical `PayloadRejected` and ended `unconfirmed` (`released=true, delivered=false`).
- `drop-probes:30` delivered cleanly with zero alerts. In `balanced` mode it used `attempts=1,1,2,1` (`findings=1,0,3,0`). In `paranoid` mode it used `attempts=1` across all 3 runs (`findings=2,1,2`).
- In `netem` `direct` `balanced`, run `i=5` had `delivered`, `findings=1`, `alerts=0`, `quality=1`, `wall_ms=2159`. Its stdout was not saved by the log filter, so the exact quality note (likely a dropped probe retry) was not captured.

## Direct TCP vs Relay (`TransportSplit`) and Kernel `netem`

Kernel `tc netem` worked on `ens5` (`qdisc netem 8001: root refcnt 3 limit 1000 delay 10ms 5ms loss 2%`) and was removed after Phase E ([send/netem.txt](send/netem.txt)).

| Path condition | Paths | Connect med [min..max] ms | Gap med [min..max] ms | Spread med [min..max] ms | Threshold med ms | `split=1` |
|---|---:|---|---|---|---|---:|
| `direct` / `direct` | 24 | 126.12 [125.58..132.07] | 0.15 [0.10..0.20] | 0.05 [0.03..0.11] | 5.00 | 0/24 |
| `direct` / `transparent` | 12 | 0.07 [0.07..0.08] | 251.94 [251.11..264.33] | 1.26 [0.25..19.31] | 5.00 | 12/12 |
| `netem` / `direct` | 12 | 138.46 [135.53..146.02] | 0.11 [-5.06..5.40] | 4.60 [2.75..9.33] | 7.29 | 0/12 |

Key observations:

- Honest direct paranoid sends produced `0/12` false `TransportSplit` notes (95% Wilson CI `[0.0, 24.3]%`) and `0/12` security alerts.
- Even with 2% loss and ±5 ms normal delay jitter (`netem`), the adaptive threshold raised to `7.29 ms` median and kept false `TransportSplit` notes at `0/12` paths (`0/6` sends).
- The local TCP-terminating `transparent` relay triggered `TransportSplit` on `12/12` paths (`6/6` sends). Its median gap (`251.94 ms`) reflects a new upstream TCP connect plus probe RTT through the relay for each sample.
- In `hostile` `paranoid` runs where path `A` went through the local relay and path `B` went direct (`tamper-payload`, `delay:200`, `duplicate-reply`), path `A` showed `TransportSplit` (`gap=252.3 ms` to `452.2 ms`) while path `B` stayed clean (`gap=0.1 ms` to `0.2 ms`). PathGuard still released payloads on path `A` for `tamper-payload` and `delay:200` because `TransportSplit` is diagnostic only and does not influence path choice.
- On `forge-reply`, `replay-probe-reply`, and `tamper-probe` in `paranoid` mode, path `A` returned `0/4` valid probes, so no `gap_n` samples existed for `TransportSplit`. Path `B` returned `4/4` valid probes. PathGuard still withheld `3/3` sends in each mode as designed.

## Canary Service Timing and Source IP

The canary service logged directly to [recv/canary.journal](recv/canary.journal) (`96` `R` token registrations for 12 sends × 2 paths × 4 probes, and `22` `E` hit records). All `22` hit records carried the real sender public IP `52.59.121.108` rather than `127.0.0.1`.

- `snoop-bait` (immediate): `4/4` withheld, `3` Critical `CanaryTriggered` alerts and `3` hits per send (`12` `E` records), `tainted=A`, median wall time `7,128 ms`.
- `snoop-bait:15000` (15 s delay): `4/4` delivered with `0` alerts before release, then `LATE` poll reported hits on `4/4` runs (`10` `E` records: 3, 3, 3, and 1 before the 40 s window ended on run 4), median wall time `16,700 ms`.
- `direct` (honest): `4/4` delivered, `0` alerts, `0` hits, `0` late hits, median wall time `17,474 ms` (includes the 10 s late-poll wait).

## Sustained Load, Burst Limit, and Receiver Metrics

Phase F stopped in the first script run when the timed-out SSH command broke stdout right after `netem_removed=true`. It was run separately immediately afterwards against the same running receiver.

- Bulk load (`24 × 64 KiB`, `balanced`, `PAR=4`): `24/24` delivered (`1.50 MiB`) in `11.97 s` (`0.13 MiB/s` aggregate across 126 ms RTT with fresh handshakes and probes per send), zero alerts, zero split notes.
- Per-IP hello limit burst (`75` concurrent `baseline` sends): `16` exited `0` (delivered) and `59` exited `6` (`status=busy`, `ReceiverBusy` note).
- Exact receiver accounting for the `59` failed sends (`59 × 3` attempts = `177`): `pathguard_hellos_busy_per_source_total=129` plus `pathguard_hellos_rejected_total{reason="capacity"}=48` equals `177`.

Final receiver metrics from [recv/metrics.txt](recv/metrics.txt) and [recv/recv_ps.txt](recv/recv_ps.txt):

- `pathguard_connections_accepted_total`: `2,588` (`refused_total`: `0`).
- `pathguard_payloads_delivered_total`: `117` (`1,643,742` bytes).
- `pathguard_hellos_admitted_known_good_total`: `269`.
- `pathguard_hellos_rejected_total` for `unauthorized`, `version`, `downgrade`, `stale`, `replayed_hello`, `bad_signature`, and `rate_limited`: all `0`.
- `pathguard_replay_cache_entries`: `41`. `pathguard_sessions`: `0`. `pathguard_sessions_expired_total`: `0`.
- Process RSS: `pathguard recv` used `4,244 KiB` before Phase F and `5,780 KiB` after Phase F (uptime 20 m 43 s). `pathguard canary-serve` used `3,252 KiB`.

## Caveats

- Single cloud provider: AWS `eu-central-1` to `ap-south-1` traffic does not test hostile consumer ISPs, CGNAT, or asymmetric public peering.
- Shared physical path: In `direct` `paranoid` runs, both `A` and `B` pointed to `65.2.149.198:9100`, so the two paths were not AS-disjoint.
- Small sample sizes: `n=3` to `4` per hostile and canary cell checks mechanism behaviour rather than rare failure rates. Even `direct` `paranoid` (`n=12`) has a 95% upper CI bound of `24.3%`.
- Synthetic hostile relay: All hostile relay modes ran locally on the sender host, not on an intermediate third-party AS.

## Teardown Verification

Both instances, both security groups, and both EC2 key pairs were terminated and deleted immediately after log collection. Post-cleanup verification returned `[]` for leftover instances and security groups in both `ap-south-1` and `eu-central-1`. Local SSH `.pem` files were removed.
