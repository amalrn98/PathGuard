# Distributed hello flood (issue #26)

profile=wan netem='delay 20ms 5ms loss 0.5%' sends_per_sender=30 flood_rate=600 sources=200

| Variant | Sender | Sends | Delivered | Busy | Other | Median wall ms |
|---|---|---|---|---|---|---|
| allowlist-random | returning | 30 | 30 (100%) | 0 | 0 | 265 |
| allowlist-random | first | 30 | 30 (100%) | 0 | 0 | 264 |
| allowlist-copied | returning | 30 | 30 (100%) | 0 | 0 | 265 |
| allowlist-copied | first | 30 | 25 (83%) | 5 | 0 | 266 |
| allowany-random | returning | 30 | 30 (100%) | 0 | 0 | 263 |
| allowany-random | first | 30 | 23 (77%) | 7 | 0 | 265 |

Warm-up sends (before each flood): allowlist-random=delivered, allowlist-copied=delivered, allowany-random=delivered

| Variant | Flood result | Receiver stats (last line) |
|---|---|---|
| allowlist-random | flood-result sent=8735 busy=0 other_reject=8735 no_answer=0 | rejected_unauthorized: 8445, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 0, admitted_known_good: 30, rejected_rate_limited: 0, rejected_capacity: 0, sessions_expired: 0 |
| allowlist-copied | flood-result sent=9092 busy=1225 other_reject=7867 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 7365, admitted_known_good: 30, rejected_rate_limited: 1240, rejected_capacity: 0, sessions_expired: 0 |
| allowany-random | flood-result sent=8785 busy=1098 other_reject=7687 no_answer=0 | rejected_unauthorized: 0, rejected_version: 0, rejected_downgrade: 0, rejected_stale: 0, rejected_replayed_hello: 0, rejected_bad_signature: 7522, admitted_known_good: 30, rejected_rate_limited: 1119, rejected_capacity: 0, sessions_expired: 0 |
