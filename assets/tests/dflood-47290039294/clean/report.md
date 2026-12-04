# Distributed hello flood (issue #26)

profile=clean netem='' sends_per_sender=30 flood_rate=600 sources=200

| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |
|---|---|---|---|---|---|---|
| allowlist-random | returning | 30 | 30 (100%) | 0 | 0 | 17 |
| allowlist-random | first | 30 | 30 (100%) | 0 | 0 | 16 |
| allowlist-copied | returning | 30 | 30 (100%) | 0 | 0 | 18 |
| allowlist-copied | first | 30 | 10 (33%) | 20 | 0 | 16 |
| allowany-random | returning | 30 | 30 (100%) | 0 | 0 | 18 |
| allowany-random | first | 30 | 11 (37%) | 19 | 0 | 16 |

Warm-up sends (before each flood): allowlist-random=delivered, allowlist-copied=delivered, allowany-random=delivered

| Variant | Flood result | Receiver stats (last line) |
|---|---|---|
| allowlist-random | flood-result sent=18792 busy=0 other_reject=18792 no_answer=0 | rejected_unauthorized: 18000, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 0, admitted_known_good: 30, rejected_rate_limited: 0, rejected_capacity: 0, sessions_expired: 0 |
| allowlist-copied | flood-result sent=18864 busy=11459 other_reject=7405 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 6541, admitted_known_good: 30, rejected_rate_limited: 11519, rejected_capacity: 0, sessions_expired: 0 |
| allowany-random | flood-result sent=18864 busy=11772 other_reject=7092 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 6228, admitted_known_good: 30, rejected_rate_limited: 11829, rejected_capacity: 0, sessions_expired: 0 |
