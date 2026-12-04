# Distributed hello flood (issue #26)

profile=clean netem='' sends_per_sender=30 flood_rate=600 sources=200

| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |
|---|---|---|---|---|---|---|
| allowlist-random | returning | 30 | 30 (100%) | 0 | 0 | 17 |
| allowlist-random | first | 30 | 30 (100%) | 0 | 0 | 18 |
| allowlist-copied | returning | 30 | 26 (87%) | 4 | 0 | 18 |
| allowlist-copied | first | 30 | 20 (67%) | 10 | 0 | 19 |
| allowany-random | returning | 30 | 21 (70%) | 9 | 0 | 19 |
| allowany-random | first | 30 | 10 (33%) | 20 | 0 | 19 |

Warm-up sends (before each flood): allowlist-random=delivered, allowlist-copied=delivered, allowany-random=delivered

| Variant | Flood result | Receiver stats (last line) |
|---|---|---|
| allowlist-random | flood-result sent=11592 busy=0 other_reject=11592 no_answer=0 | rejected_unauthorized: 9000, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 0, admitted_known_good: 30, rejected_rate_limited: 0, rejected_capacity: 0, sessions_expired: 0 |
| allowlist-copied | flood-result sent=11664 busy=7589 other_reject=4075 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 4075, admitted_known_good: 26, rejected_rate_limited: 4943, rejected_capacity: 0, sessions_expired: 0 |
| allowany-random | flood-result sent=11664 busy=7363 other_reject=4301 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 4085, admitted_known_good: 21, rejected_rate_limited: 4948, rejected_capacity: 0, sessions_expired: 0 |
