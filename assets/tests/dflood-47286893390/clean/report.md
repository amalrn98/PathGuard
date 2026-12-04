# Distributed hello flood (issue #26)

profile=clean netem='' sends_per_sender=30 flood_rate=600 sources=200

| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |
|---|---|---|---|---|---|---|
| allowlist-random | returning | 30 | 16 (53%) | 14 | 0 | 18 |
| allowlist-random | first | 30 | 16 (53%) | 14 | 0 | 19 |
| allowlist-copied | returning | 30 | 16 (53%) | 14 | 0 | 19 |
| allowlist-copied | first | 30 | 16 (53%) | 14 | 0 | 18 |
| allowany-random | returning | 30 | 16 (53%) | 14 | 0 | 20 |
| allowany-random | first | 30 | 16 (53%) | 14 | 0 | 20 |

Warm-up sends (before each flood): allowlist-random=delivered, allowlist-copied=delivered, allowany-random=delivered

| Variant | Flood result | Receiver stats (last line) |
|---|---|---|
| allowlist-random | flood-result sent=11664 busy=0 other_reject=11664 no_answer=0 | rejected_unauthorized: 9000, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 0, admitted_known_good: 31, rejected_rate_limited: 32, rejected_capacity: 0, sessions_expired: 0 |
| allowlist-copied | flood-result sent=11664 busy=7354 other_reject=4310 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 4094, admitted_known_good: 31, rejected_rate_limited: 4938, rejected_capacity: 0, sessions_expired: 0 |
| allowany-random | flood-result sent=11664 busy=7570 other_reject=4094 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 4094, admitted_known_good: 31, rejected_rate_limited: 4938, rejected_capacity: 0, sessions_expired: 0 |
