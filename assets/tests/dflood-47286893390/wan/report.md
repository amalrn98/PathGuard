# Distributed hello flood (issue #26)

profile=wan netem='delay 20ms 5ms loss 0.5%' sends_per_sender=30 flood_rate=600 sources=200

| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |
|---|---|---|---|---|---|---|
| allowlist-random | returning | 30 | 30 (100%) | 0 | 0 | 269 |
| allowlist-random | first | 30 | 30 (100%) | 0 | 0 | 272 |
| allowlist-copied | returning | 30 | 29 (97%) | 1 | 0 | 272 |
| allowlist-copied | first | 30 | 29 (97%) | 1 | 0 | 269 |
| allowany-random | returning | 30 | 30 (100%) | 0 | 0 | 266 |
| allowany-random | first | 30 | 30 (100%) | 0 | 0 | 268 |

Warm-up sends (before each flood): allowlist-random=delivered, allowlist-copied=delivered, allowany-random=delivered

| Variant | Flood result | Receiver stats (last line) |
|---|---|---|
| allowlist-random | flood-result sent=9124 busy=0 other_reject=9124 no_answer=0 | rejected_unauthorized: 8421, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 0, admitted_known_good: 59, rejected_rate_limited: 0, rejected_capacity: 0, sessions_expired: 0 |
| allowlist-copied | flood-result sent=8788 busy=1203 other_reject=7584 no_answer=1 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 7418, admitted_known_good: 57, rejected_rate_limited: 1209, rejected_capacity: 0, sessions_expired: 0 |
| allowany-random | flood-result sent=8999 busy=1213 other_reject=7784 no_answer=2 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 7553, admitted_known_good: 59, rejected_rate_limited: 1214, rejected_capacity: 0, sessions_expired: 0 |
