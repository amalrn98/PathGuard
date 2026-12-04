# Distributed hello flood (issue #26)

profile=clean netem='' sends_per_sender=30 flood_rate=600 sources=200

| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |
|---|---|---|---|---|---|---|
| allowlist-random | returning | 30 | 30 (100%) | 0 | 0 | 21 |
| allowlist-random | first | 30 | 30 (100%) | 0 | 0 | 21 |
| allowlist-copied | returning | 30 | 26 (87%) | 4 | 0 | 22 |
| allowlist-copied | first | 30 | 7 (23%) | 23 | 0 | 21 |
| allowany-random | returning | 30 | 26 (87%) | 4 | 0 | 22 |
| allowany-random | first | 30 | 6 (20%) | 24 | 0 | 22 |

Warm-up sends (before each flood): allowlist-random=delivered, allowlist-copied=delivered, allowany-random=delivered

| Variant | Flood result | Receiver stats (last line) |
|---|---|---|
| allowlist-random | flood-result sent=19008 busy=0 other_reject=19008 no_answer=0 | rejected_unauthorized: 18000, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 0, admitted_known_good: 30, rejected_rate_limited: 0, rejected_capacity: 0, sessions_expired: 0 |
| allowlist-copied | flood-result sent=19008 busy=11648 other_reject=7360 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 6352, admitted_known_good: 26, rejected_rate_limited: 11705, rejected_capacity: 0, sessions_expired: 0 |
| allowany-random | flood-result sent=19080 busy=11815 other_reject=7265 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 6185, admitted_known_good: 26, rejected_rate_limited: 11873, rejected_capacity: 0, sessions_expired: 0 |
