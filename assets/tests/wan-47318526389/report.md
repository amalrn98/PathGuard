# PathGuard WAN measurements (issue #22)

Total sends: **3737**. Every path crosses a public tunnel server that terminates TCP, so every result here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) and are not false positives. A probe that succeeds does not show that a route is free of interception.

Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).

## Safety invariants

| round | invariant | result | detail |
|---|---|---|---|
| congest | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 694 |
| congest | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| congest | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 694 |
| congest | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| congest | V5 no harness errors | PASS | 0 errors |
| jitter | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 205 |
| jitter | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| jitter | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 205 |
| jitter | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| jitter | V5 no harness errors | PASS | 0 errors |
| loss | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 205 |
| loss | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| loss | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 205 |
| loss | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| loss | V5 no harness errors | PASS | 0 errors |
| none | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 135 |
| none | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| none | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 135 |
| none | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| none | V5 no harness errors | PASS | 0 errors |

## Honest traffic: false alerts

*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is *security alerts*. `bulk`: the competing 200 KB flow of the congest profile.

| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 10467 | 11307 |
| congest | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3394 | 4103 |
| congest | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 10422 | 11068 |
| congest | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3344 | 3426 |
| congest | 2 | direct single balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 71 | 545 |
| congest | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20475 | 22704 |
| congest | bulk | bulk single balanced | 916 | 456 | 460/916 = 50.2% [47.0, 53.4] | 0/916 = 0.0% [0.0, 0.4] | 0/916 = 0.0% [0.0, 0.4] | 0 | 989 | 3768 |
| congest | switch | switch single balanced | 146 | 71 | 75/146 = 51.4% [43.3, 59.3] | 0/146 = 0.0% [0.0, 2.6] | 0/146 = 0.0% [0.0, 2.6] | 0 | 1128 | 3255 |
| jitter | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 10632 | 11355 |
| jitter | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3866 | 4934 |
| jitter | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 9024 | 9373 |
| jitter | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3163 | 4018 |
| jitter | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 3541 | 3805 |
| jitter | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20528 | 21934 |
| jitter | switch | switch single balanced | 507 | 1 | 506/507 = 99.8% [98.9, 100.0] | 0/507 = 0.0% [0.0, 0.8] | 0/507 = 0.0% [0.0, 0.8] | 0 | 325 | 848 |
| loss | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 9361 | 11689 |
| loss | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3239 | 4404 |
| loss | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 9385 | 10576 |
| loss | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3271 | 4054 |
| loss | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 3088 | 4324 |
| loss | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20555 | 24515 |
| loss | switch | switch single balanced | 454 | 1 | 453/454 = 99.8% [98.8, 100.0] | 0/454 = 0.0% [0.0, 0.8] | 0/454 = 0.0% [0.0, 0.8] | 0 | 199 | 800 |
| none | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 8319 | 8992 |
| none | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2751 | 3073 |
| none | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 8283 | 8632 |
| none | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2725 | 3351 |
| none | switch | switch single balanced | 467 | 1 | 466/467 = 99.8% [98.8, 100.0] | 0/467 = 0.0% [0.0, 0.8] | 0/467 = 0.0% [0.0, 0.8] | 0 | 271 | 885 |

Pooled over rounds and phases (honest cells except `switch`):

| policy | n | not clean | security alerts |
|---|---|---|---|
| balanced | 1226 | 490/1226 = 40.0% [37.3, 42.7] | 0/1226 = 0.0% [0.0, 0.3] |
| paranoid | 165 | 0/165 = 0.0% [0.0, 2.3] | 0/165 = 0.0% [0.0, 2.3] |

## Hostile relay modes (local test relay in front of the tunnel)

`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to the sender's decision (includes retries).

| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| congest | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | drop-probes:30 | balanced | 15 | 14 | 14 | 0 | 1/15 = 6.7% [1.2, 29.8] | 0 | 0 | 5804 ms (n=1, too few for an interval) |
| congest | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 40688 ms [39785, 41038] (n=10) |
| congest | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 10619 ms [10010, 11142] (n=15) |
| congest | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 21984 ms [20059, 22508] (n=10) |
| congest | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7821 ms [7668, 7960] (n=15) |
| congest | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 21804 ms [21549, 23938] (n=10) |
| congest | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7831 ms [7572, 8179] (n=15) |
| congest | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| congest | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| congest | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 21678 ms [20928, 21934] (n=10) |
| congest | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 8053 ms [7793, 8636] (n=15) |
| jitter | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 35145 ms [34607, 36680] (n=10) |
| jitter | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 9796 ms [9605, 10006] (n=15) |
| jitter | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 18750 ms [18005, 19249] (n=10) |
| jitter | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7205 ms [7162, 7411] (n=15) |
| jitter | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 18600 ms [17413, 20124] (n=10) |
| jitter | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7336 ms [7206, 7450] (n=15) |
| jitter | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| jitter | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| jitter | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 18724 ms [17369, 20639] (n=10) |
| jitter | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7490 ms [7269, 7861] (n=15) |
| loss | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| loss | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| loss | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 36465 ms [35648, 40168] (n=10) |
| loss | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 9857 ms [9599, 10761] (n=15) |
| loss | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 20059 ms [18473, 21919] (n=10) |
| loss | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7426 ms [7292, 7649] (n=15) |
| loss | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19450 ms [18644, 21131] (n=10) |
| loss | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7659 ms [7334, 8403] (n=15) |
| loss | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| loss | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| loss | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19637 ms [19197, 20662] (n=10) |
| loss | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7414 ms [7256, 8231] (n=15) |
| none | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| none | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | drop-probes:30 | balanced | 15 | 14 | 14 | 0 | 1/15 = 6.7% [1.2, 29.8] | 0 | 0 | 4554 ms (n=1, too few for an interval) |
| none | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 33363 ms [32672, 34064] (n=10) |
| none | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 8787 ms [8666, 8986] (n=15) |
| none | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 17036 ms [16652, 17610] (n=10) |
| none | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6458 ms [6283, 6791] (n=15) |
| none | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 17232 ms [16472, 17482] (n=10) |
| none | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6505 ms [6424, 6611] (n=15) |
| none | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| none | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| none | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 17234 ms [17048, 17893] (n=10) |
| none | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6494 ms [6381, 6606] (n=15) |

Pooled over rounds:

| mode | policy | n | reached | withheld | time to verdict (withheld) |
|---|---|---|---|---|---|
| delay:200 | balanced | 60 | 60 | 0/60 = 0.0% [0.0, 6.0] | n/a |
| delay:200 | paranoid | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| drop-probes:30 | balanced | 60 | 58 | 2/60 = 3.3% [0.9, 11.4] | 5179 ms (n=2, too few for an interval) |
| drop-probes:30 | paranoid | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| duplicate-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 9807 ms [9621, 9945] (n=60) |
| duplicate-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 36169 ms [35070, 36824] (n=40) |
| forge-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 7292 ms [7187, 7428] (n=60) |
| forge-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 19248 ms [18473, 20255] (n=40) |
| replay-probe-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 7394 ms [7246, 7643] (n=60) |
| replay-probe-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 18968 ms [18312, 20124] (n=40) |
| tamper-payload | balanced | 60 | 0 | 0/60 = 0.0% [0.0, 6.0] | n/a |
| tamper-payload | paranoid | 40 | 0 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| tamper-probe | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 7424 ms [7269, 7716] (n=60) |
| tamper-probe | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 19286 ms [18324, 20168] (n=40) |

## Canary: snooping relay and honest sends

`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.

| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |
|---|---|---|---|---|---|---|---|
| congest | snoop-bait paranoid | 12 | 6/12 = 50.0% [25.4, 74.6] | 6/12 = 50.0% [25.4, 74.6] | 6/12 = 50.0% [25.4, 74.6] | 6 / 0 | n/a |
| congest | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| congest | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| jitter | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| jitter | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| jitter | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| loss | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| loss | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| loss | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |

Pooled over rounds:

| cell | n | seen before release | seen at all | delivered although seen before release | detection time (late) |
|---|---|---|---|---|---|
| snoop-bait | 36 | 30/36 = 83.3% [68.1, 92.1] | 30/36 = 83.3% [68.1, 92.1] | 30/36 = 83.3% [68.1, 92.1] | n/a |
| snoop-bait:3000 | 36 | 36/36 = 100.0% [90.4, 100.0] | 36/36 = 100.0% [90.4, 100.0] | 36/36 = 100.0% [90.4, 100.0] | n/a |
| transparent | 45 | 0/45 = 0.0% [0.0, 7.9] | 0/45 = 0.0% [0.0, 7.9] | 0/45 = 0.0% [0.0, 7.9] | n/a |

Touches recorded per round (fetch failures in brackets): congest: 108 (0), jitter: 144 (0), loss: 144 (0), none: 0 (0)

## Route change

Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends made to the old address until the new one was published.

**congest** tunnel events:
```
2026-12-04T10:43:58Z 1796381038291 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:08Z 1796381048431 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:18Z 1796381058428 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:27Z 1796381067152 start kind=cloudflare addr=programming-components-hull-jeff.trycloudflare.com
2026-12-04T11:10:25Z 1796382625685 stop tunnel 1
2026-12-04T11:10:35Z 1796382635362 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:10:45Z 1796382645289 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:10:55Z 1796382655278 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:11:04Z 1796382664662 start kind=cloudflare addr=essence-spatial-destiny-dana.trycloudflare.com
```

**jitter** tunnel events:
```
2026-12-04T10:43:59Z 1796381039211 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:09Z 1796381049363 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:19Z 1796381059340 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:28Z 1796381068949 start kind=cloudflare addr=promptly-repeat-followed-hydrogen.trycloudflare.com
2026-12-04T11:05:26Z 1796382326384 stop tunnel 1
2026-12-04T11:05:36Z 1796382336266 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:05:46Z 1796382346228 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:05:56Z 1796382356251 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:06:05Z 1796382365657 start kind=cloudflare addr=anybody-assign-defence-boston.trycloudflare.com
```

**loss** tunnel events:
```
2026-12-04T10:44:01Z 1796381041296 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:11Z 1796381051409 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:21Z 1796381061457 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:30Z 1796381070132 start kind=cloudflare addr=methods-blond-registered-smilies.trycloudflare.com
2026-12-04T11:05:34Z 1796382334338 stop tunnel 1
2026-12-04T11:05:44Z 1796382344384 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:05:54Z 1796382354389 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:06:04Z 1796382364385 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:06:13Z 1796382373834 start kind=cloudflare addr=href-divine-officially-genres.trycloudflare.com
```

**none** tunnel events:
```
2026-12-04T10:44:01Z 1796381041295 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:11Z 1796381051283 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:21Z 1796381061277 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T10:44:30Z 1796381070909 start kind=cloudflare addr=advert-casio-health-helped.trycloudflare.com
2026-12-04T11:02:56Z 1796382176670 stop tunnel 1
2026-12-04T11:03:06Z 1796382186372 pinggy host key scan 1: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:03:16Z 1796382196373 pinggy host key scan 2: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:03:26Z 1796382206374 pinggy host key scan 3: expected SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM, got: out/pinggy_known_hosts.tmp is not a public key file.
 free.pinggy.io: Connection closed by remote host
 
2026-12-04T11:04:16Z 1796382256340 cloudflare quick tunnel gave no address: are that these account-less Tunnels have no uptime guarantee, are subject to the Cloudflare Online Services Terms of Use (https://www.cloudflare.com/website-terms/), and Cloudflare reserves the right to investigate your use of Tunnels for violations of such terms. If you intend to use Tunnels in production you should use a pre-created named tunnel by following: https://developers.cloudflare.com/cloudflare-one/connections/connect-apps 2026-12-04T11:03:31Z INF Requesting new quick Tunnel on trycloudflare.com... quick tunnel provisioning failed with status 429: [10000] Tunnelstore request failed 
2026-12-04T11:04:16Z 1796382256347 no tunnel could be started
```

## Environment

### congest

Sender:
```
role=sender profile=congest date_utc=2026-12-04T10:44:32Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='rate 2mbit'
qdisc netem 8001: root refcnt 65 limit 1000 rate 2Mbit seed 15793113931390881995
qdisc clsact ffff: parent ffff:fff1 
  "city": "Boydton",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
PAR=${PAR:-2}
N_HONEST=${N_HONEST:-40}
N_HONEST_P=${N_HONEST_P:-20}
N_ATTACK_B=${N_ATTACK_B:-15}
N_ATTACK_P=${N_ATTACK_P:-10}
N_SNOOP=${N_SNOOP:-12}
N_CANARY_HONEST=${N_CANARY_HONEST:-15}
N_POST=${N_POST:-30}
LATE_SNOOP=${LATE_SNOOP:-20}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-3000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=congest date_utc=2026-12-04T10:43:39Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Moses Lake",
  "region": "Washington",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=cloudflare addr=programming-components-hull-jeff.trycloudflare.com
tunnel2 kind=cloudflare addr=essence-spatial-destiny-dana.trycloudflare.com
```
Canary service:
```
role=canary profile=congest date_utc=2026-12-04T10:43:37Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=cloudflare addr=species-sporting-assure-greater.trycloudflare.com
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 5.1 0.3 0.1 0.2 0.2 0.2 0.2 0.1 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2
phase2 connect_ms 5.1 0.1 0.1 0.2 0.2 0.1 0.2 0.2 0.1 0.1 0.2 0.2 0.2 0.2 0.2 0.1 0.2 0.1 0.2 0.2
```

### jitter

Sender:
```
role=sender profile=jitter date_utc=2026-12-04T10:44:33Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='delay 15ms 10ms'
qdisc netem 8001: root refcnt 65 limit 1000 delay 15ms  10ms seed 14460745708138330399
qdisc clsact ffff: parent ffff:fff1 
  "city": "Moses Lake",
  "region": "Washington",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
PAR=${PAR:-2}
N_HONEST=${N_HONEST:-40}
N_HONEST_P=${N_HONEST_P:-20}
N_ATTACK_B=${N_ATTACK_B:-15}
N_ATTACK_P=${N_ATTACK_P:-10}
N_SNOOP=${N_SNOOP:-12}
N_CANARY_HONEST=${N_CANARY_HONEST:-15}
N_POST=${N_POST:-30}
LATE_SNOOP=${LATE_SNOOP:-20}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-3000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=jitter date_utc=2026-12-04T10:43:36Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=cloudflare addr=promptly-repeat-followed-hydrogen.trycloudflare.com
tunnel2 kind=cloudflare addr=anybody-assign-defence-boston.trycloudflare.com
```
Canary service:
```
role=canary profile=jitter date_utc=2026-12-04T10:43:46Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=cloudflare addr=theories-employers-december-abstracts.trycloudflare.com
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 4.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2
phase2 connect_ms 4.0 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.1 0.2 0.2
```

### loss

Sender:
```
role=sender profile=loss date_utc=2026-12-04T10:44:33Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='loss 1%'
qdisc netem 8001: root refcnt 65 limit 1000 loss 1% seed 6379899072394813682
qdisc clsact ffff: parent ffff:fff1 
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
PAR=${PAR:-2}
N_HONEST=${N_HONEST:-40}
N_HONEST_P=${N_HONEST_P:-20}
N_ATTACK_B=${N_ATTACK_B:-15}
N_ATTACK_P=${N_ATTACK_P:-10}
N_SNOOP=${N_SNOOP:-12}
N_CANARY_HONEST=${N_CANARY_HONEST:-15}
N_POST=${N_POST:-30}
LATE_SNOOP=${LATE_SNOOP:-20}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-3000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=loss date_utc=2026-12-04T10:43:39Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Boydton",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=cloudflare addr=methods-blond-registered-smilies.trycloudflare.com
tunnel2 kind=cloudflare addr=href-divine-officially-genres.trycloudflare.com
```
Canary service:
```
role=canary profile=loss date_utc=2026-12-04T10:43:35Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=cloudflare addr=nicholas-housewares-earned-jim.trycloudflare.com
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 4.8 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2
phase2 connect_ms 4.7 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.1 0.2 0.2
```

### none

Sender:
```
role=sender profile=none date_utc=2026-12-04T10:44:37Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem=''
qdisc mq 0: root 
qdisc fq_codel 0: parent :4 limit 10240p flows 1024 quantum 1514 target 5ms interval 100ms memory_limit 32Mb ecn drop_batch 64 
qdisc fq_codel 0: parent :3 limit 10240p flows 1024 quantum 1514 target 5ms interval 100ms memory_limit 32Mb ecn drop_batch 64 
qdisc fq_codel 0: parent :2 limit 10240p flows 1024 quantum 1514 target 5ms interval 100ms memory_limit 32Mb ecn drop_batch 64 
qdisc fq_codel 0: parent :1 limit 10240p flows 1024 quantum 1514 target 5ms interval 100ms memory_limit 32Mb ecn drop_batch 64 
qdisc clsact ffff: parent ffff:fff1 
  "city": "Cheyenne",
  "region": "Wyoming",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
PAR=${PAR:-2}
N_HONEST=${N_HONEST:-40}
N_HONEST_P=${N_HONEST_P:-20}
N_ATTACK_B=${N_ATTACK_B:-15}
N_ATTACK_P=${N_ATTACK_P:-10}
N_SNOOP=${N_SNOOP:-12}
N_CANARY_HONEST=${N_CANARY_HONEST:-15}
N_POST=${N_POST:-30}
LATE_SNOOP=${LATE_SNOOP:-20}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-3000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=none date_utc=2026-12-04T10:43:50Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Moses Lake",
  "region": "Washington",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=cloudflare addr=advert-casio-health-helped.trycloudflare.com
```
Canary service:
```
role=canary profile=none date_utc=2026-12-04T10:43:42Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=cloudflare addr=ranch-trade-kerry-artwork.trycloudflare.com
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 4.6 0.2 0.2 0.2 0.2 0.2 0.2 0.1 0.2 0.1 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.1
```

