# Distributed hello flood (issue #26)

profile=wan netem='delay 20ms 5ms loss 0.5%' sends_per_sender=30 flood_rate=600 sources=200

| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |
|---|---|---|---|---|---|---|
| allowlist-random | returning | 30 | 30 (100%) | 0 | 0 | 273 |
| allowlist-random | first | 30 | 30 (100%) | 0 | 0 | 273 |
| allowlist-copied | returning | 30 | 30 (100%) | 0 | 0 | 272 |
| allowlist-copied | first | 30 | 25 (83%) | 5 | 0 | 270 |
| allowany-random | returning | 30 | 30 (100%) | 0 | 0 | 270 |
| allowany-random | first | 30 | 26 (87%) | 4 | 0 | 264 |

Warm-up sends (before each flood): allowlist-random=delivered, allowlist-copied=delivered, allowany-random=delivered

| Variant | Flood result | Receiver stats (last line) |
|---|---|---|
| allowlist-random | flood-result sent=12045 busy=0 other_reject=12045 no_answer=0 | rejected_unauthorized: 11096, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 0, admitted_known_good: 30, rejected_rate_limited: 0, rejected_capacity: 0, sessions_expired: 0 |
| allowlist-copied | flood-result sent=11722 busy=1575 other_reject=10143 no_answer=4 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 9465, admitted_known_good: 30, rejected_rate_limited: 1590, rejected_capacity: 0, sessions_expired: 0 |
| allowany-random | flood-result sent=12115 busy=1898 other_reject=10216 no_answer=1 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 10216, admitted_known_good: 30, rejected_rate_limited: 1910, rejected_capacity: 0, sessions_expired: 0 |
