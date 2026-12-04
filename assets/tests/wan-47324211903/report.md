# PathGuard WAN measurements (issue #22)

Total sends: **1842**. Every path crosses a public tunnel server that terminates TCP, so every result here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) and are not false positives. A probe that succeeds does not show that a route is free of interception.

Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).

## Safety invariants

| round | invariant | result | detail |
|---|---|---|---|
| congest | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 702 |
| congest | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| congest | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 702 |
| congest | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| congest | V5 no harness errors | PASS | 0 errors |
| jitter | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 207 |
| jitter | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| jitter | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 207 |
| jitter | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| jitter | V5 no harness errors | PASS | 0 errors |
| loss | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 206 |
| loss | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| loss | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 206 |
| loss | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| loss | V5 no harness errors | PASS | 0 errors |
| none | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 208 |
| none | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| none | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 208 |
| none | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| none | V5 no harness errors | PASS | 0 errors |

## Honest traffic: false alerts

*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is *security alerts*. `bulk`: the competing 200 KB flow of the congest profile.

| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 6225 | 7771 |
| congest | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2430 | 3269 |
| congest | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 6151 | 7937 |
| congest | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2339 | 3101 |
| congest | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2232 | 2880 |
| congest | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 16247 | 17137 |
| congest | bulk | bulk single balanced | 497 | 497 | 0/497 = 0.0% [0.0, 0.8] | 0/497 = 0.0% [0.0, 0.8] | 0/497 = 0.0% [0.0, 0.8] | 0 | 2604 | 3414 |
| congest | switch | switch single balanced | 2 | 1 | 1/2 = 50.0% [9.5, 90.5] | 0/2 = 0.0% [0.0, 65.8] | 0/2 = 0.0% [0.0, 65.8] | 0 | 11646 | 11646 |
| jitter | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 17/20 = 85.0% [64.0, 94.8] | 0 | 4666 | 6331 |
| jitter | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2044 | 2753 |
| jitter | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 4931 | 7321 |
| jitter | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2212 | 2635 |
| jitter | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2658 | 3237 |
| jitter | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 17720 | 18430 |
| jitter | switch | switch single balanced | 4 | 3 | 1/4 = 25.0% [4.6, 69.9] | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 0 | 2050 | 21605 |
| loss | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 4942 | 15024 |
| loss | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1721 | 7626 |
| loss | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 4944 | 10071 |
| loss | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1653 | 6783 |
| loss | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 927 | 1992 |
| loss | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 11853 | 13428 |
| loss | switch | switch single balanced | 7 | 2 | 5/7 = 71.4% [35.9, 91.8] | 0/7 = 0.0% [0.0, 35.4] | 0/7 = 0.0% [0.0, 35.4] | 0 | 28 | 6358 |
| none | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 5264 | 5965 |
| none | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1561 | 2085 |
| none | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 5274 | 5374 |
| none | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1572 | 2077 |
| none | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 1631 | 1927 |
| none | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 15559 | 16295 |
| none | switch | switch single balanced | 16 | 4 | 12/16 = 75.0% [50.5, 89.8] | 0/16 = 0.0% [0.0, 19.4] | 0/16 = 0.0% [0.0, 19.4] | 0 | 88 | 1443 |

Pooled over rounds and phases (honest cells except `switch`):

| policy | n | not clean | security alerts |
|---|---|---|---|
| balanced | 837 | 0/837 = 0.0% [0.0, 0.5] | 0/837 = 0.0% [0.0, 0.5] |
| paranoid | 180 | 0/180 = 0.0% [0.0, 2.1] | 0/180 = 0.0% [0.0, 2.1] |

## Hostile relay modes (local test relay in front of the tunnel)

`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to the sender's decision (includes retries).

| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| congest | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| congest | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 30326 ms [27919, 31987] (n=10) |
| congest | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7900 ms [7677, 9227] (n=15) |
| congest | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12986 ms [11505, 14703] (n=10) |
| congest | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5341 ms [5098, 6110] (n=15) |
| congest | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12688 ms [12015, 15068] (n=10) |
| congest | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5475 ms [5038, 6065] (n=15) |
| congest | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| congest | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| congest | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12856 ms [11801, 14582] (n=10) |
| congest | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5442 ms [4842, 5807] (n=15) |
| jitter | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 22387 ms [21409, 24461] (n=10) |
| jitter | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7062 ms [6580, 7558] (n=15) |
| jitter | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 9622 ms [8767, 12252] (n=10) |
| jitter | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4466 ms [4347, 5479] (n=15) |
| jitter | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 9368 ms [8727, 10898] (n=10) |
| jitter | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4629 ms [4406, 4865] (n=15) |
| jitter | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| jitter | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| jitter | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 10186 ms [9382, 11725] (n=10) |
| jitter | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5004 ms [4231, 6267] (n=15) |
| loss | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| loss | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| loss | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 30414 ms [22271, 32481] (n=10) |
| loss | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6608 ms [5982, 10694] (n=15) |
| loss | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14875 ms [8380, 19341] (n=10) |
| loss | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4346 ms [3890, 8767] (n=15) |
| loss | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14224 ms [9397, 20095] (n=10) |
| loss | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4052 ms [3752, 4328] (n=15) |
| loss | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| loss | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| loss | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14757 ms [8715, 22055] (n=10) |
| loss | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3970 ms [3670, 8820] (n=15) |
| none | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| none | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| none | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 23114 ms [22840, 23519] (n=10) |
| none | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5903 ms [5585, 6131] (n=15) |
| none | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 11063 ms [10843, 12174] (n=10) |
| none | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3866 ms [3746, 4040] (n=15) |
| none | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 10978 ms [10759, 11198] (n=10) |
| none | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3839 ms [3707, 4062] (n=15) |
| none | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| none | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| none | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 10894 ms [9968, 12262] (n=10) |
| none | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3767 ms [3633, 3993] (n=15) |

Pooled over rounds:

| mode | policy | n | reached | withheld | time to verdict (withheld) |
|---|---|---|---|---|---|
| delay:200 | balanced | 60 | 60 | 0/60 = 0.0% [0.0, 6.0] | n/a |
| delay:200 | paranoid | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| drop-probes:30 | balanced | 60 | 60 | 0/60 = 0.0% [0.0, 6.0] | n/a |
| drop-probes:30 | paranoid | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| duplicate-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 6804 ms [6466, 7377] (n=60) |
| duplicate-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 23872 ms [23113, 29912] (n=40) |
| forge-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 4415 ms [4081, 5098] (n=60) |
| forge-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 11152 ms [10131, 12521] (n=40) |
| replay-probe-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 4408 ms [4087, 4716] (n=60) |
| replay-probe-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 11124 ms [10862, 12714] (n=40) |
| tamper-payload | balanced | 60 | 0 | 0/60 = 0.0% [0.0, 6.0] | n/a |
| tamper-payload | paranoid | 40 | 0 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| tamper-probe | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 4732 ms [3993, 5116] (n=60) |
| tamper-probe | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 11532 ms [10786, 12629] (n=40) |

## Canary: snooping relay and honest sends

`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.

| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |
|---|---|---|---|---|---|---|---|
| congest | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| congest | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 1032 ms [709, 1585] (n=12) |
| congest | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| jitter | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| jitter | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 824 ms [566, 1453] (n=12) |
| jitter | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| loss | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| loss | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 758 ms [622, 1300] (n=12) |
| loss | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| none | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| none | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 530 ms [277, 616] (n=12) |
| none | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |

Pooled over rounds:

| cell | n | seen before release | seen at all | delivered although seen before release | detection time (late) |
|---|---|---|---|---|---|
| snoop-bait | 48 | 48/48 = 100.0% [92.6, 100.0] | 48/48 = 100.0% [92.6, 100.0] | 48/48 = 100.0% [92.6, 100.0] | n/a |
| snoop-bait:30000 | 48 | 0/48 = 0.0% [0.0, 7.4] | 48/48 = 100.0% [92.6, 100.0] | 0/48 = 0.0% [0.0, 7.4] | 758 ms [638, 850] (n=48) |
| transparent | 60 | 0/60 = 0.0% [0.0, 6.0] | 0/60 = 0.0% [0.0, 6.0] | 0/60 = 0.0% [0.0, 6.0] | n/a |

Touches recorded per round (fetch failures in brackets): congest: 106 (0), jitter: 106 (0), loss: 108 (0), none: 105 (0)

## Route change

Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends made to the old address until the new one was published.

**congest** tunnel events:
```
2026-12-04T11:20:37Z 1796383237121 start kind=pinggy try=1 addr=hjucj-52-156-141-252.run.pinggy-free.link:45323 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:36:03Z 1796384163926 stop tunnel 1
2026-12-04T11:36:10Z 1796384170974 start kind=pinggy try=1 addr=ovjvo-52-156-141-252.run.pinggy-free.link:35859 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**jitter** tunnel events:
```
2026-12-04T11:20:29Z 1796383229749 start kind=pinggy try=1 addr=fkorj-4-249-23-187.run.pinggy-free.link:43265 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:33:12Z 1796383992446 stop tunnel 1
2026-12-04T11:33:19Z 1796383999485 start kind=pinggy try=1 addr=qazwu-4-249-23-187.run.pinggy-free.link:43031 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**loss** tunnel events:
```
2026-12-04T11:20:46Z 1796383246288 start kind=pinggy try=1 addr=dljti-3-41-210-75.run.pinggy-free.link:44955 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:36:35Z 1796384195704 stop tunnel 1
2026-12-04T11:36:41Z 1796384201731 start kind=pinggy try=1 addr=mkgkk-3-41-210-75.run.pinggy-free.link:40517 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**none** tunnel events:
```
2026-12-04T11:20:33Z 1796383233116 start kind=pinggy try=1 addr=abjmn-135-119-236-48.run.pinggy-free.link:43089 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:32:35Z 1796383955551 stop tunnel 1
2026-12-04T11:32:42Z 1796383962597 start kind=pinggy try=1 addr=isqji-135-119-236-48.run.pinggy-free.link:46337 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

## Environment

### congest

Sender:
```
role=sender profile=congest date_utc=2026-12-04T11:20:41Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='rate 2mbit'
qdisc netem 8001: root refcnt 65 limit 1000 rate 2Mbit seed 13391762855615367616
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
LATE_SNOOP=${LATE_SNOOP:-60}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-30000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=congest date_utc=2026-12-04T11:20:28Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Moses Lake",
  "region": "Washington",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=hjucj-52-156-141-252.run.pinggy-free.link:45323
tunnel2 kind=pinggy addr=ovjvo-52-156-141-252.run.pinggy-free.link:35859
```
Canary service:
```
role=canary profile=congest date_utc=2026-12-04T11:20:27Z
Linux ip-10-0-141-36 7.0.0-1018-aws #19-Ubuntu SMP PREEMPT Tue Nov 10 20:30:58 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Ashburn",
  "region": "Virginia",
  "country": "US",
  "org": "AS14618 Amazon.com, Inc.",
kind=pinggy addr=jztlw-100-62-139-158.run.pinggy-free.link:33573
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 46.4 67.1 37.6 99.0 69.0 458.3 42.4 40.2 46.7 89.0 94.5 426.9 68.8 96.4 36.5 72.3 108.0 445.8 48.5 40.4
phase2 connect_ms 148.0 32.5 35.6 37.9 218.5 82.6 32.8 31.5 34.4 32.9 115.7 221.1 33.3 36.0 34.2 51.7 149.8 235.8 36.0 37.2
```

### jitter

Sender:
```
role=sender profile=jitter date_utc=2026-12-04T11:20:39Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='delay 15ms 10ms'
qdisc netem 8001: root refcnt 65 limit 1000 delay 15ms  10ms seed 10613025805313977979
qdisc clsact ffff: parent ffff:fff1 
  "city": "San Antonio",
  "region": "Texas",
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
LATE_SNOOP=${LATE_SNOOP:-60}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-30000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=jitter date_utc=2026-12-04T11:20:27Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=fkorj-4-249-23-187.run.pinggy-free.link:43265
tunnel2 kind=pinggy addr=qazwu-4-249-23-187.run.pinggy-free.link:43031
```
Canary service:
```
role=canary profile=jitter date_utc=2026-12-04T11:20:32Z
Linux ip-10-0-141-84 7.0.0-1018-aws #19-Ubuntu SMP PREEMPT Tue Nov 10 20:30:58 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Boardman",
  "region": "Oregon",
  "country": "US",
  "org": "AS16509 Amazon.com, Inc.",
kind=pinggy addr=qmeen-3-42-157-45.run.pinggy-free.link:34095
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 164.5 107.4 108.7 105.4 126.2 141.7 65.9 101.8 64.4 78.6 80.3 134.8 77.6 74.4 66.3 73.5 68.5 206.3 89.9 51.6
phase2 connect_ms 216.3 62.9 61.2 55.0 60.9 51.0 60.6 59.4 68.5 55.1 60.0 57.6 57.3 66.3 67.4 56.2 59.4 60.3 58.5 50.7
```

### loss

Sender:
```
role=sender profile=loss date_utc=2026-12-04T11:20:49Z
Linux ip-10-0-135-126 7.0.0-1018-aws #19-Ubuntu SMP PREEMPT Tue Nov 10 20:30:58 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=enp39s0 netem='loss 1%'
qdisc netem 8001: root refcnt 5 limit 1000 loss 1% seed 7370944367991739234
qdisc clsact ffff: parent ffff:fff1 
  "city": "Ashburn",
  "region": "Virginia",
  "country": "US",
  "org": "AS14618 Amazon.com, Inc.",
PAR=${PAR:-2}
N_HONEST=${N_HONEST:-40}
N_HONEST_P=${N_HONEST_P:-20}
N_ATTACK_B=${N_ATTACK_B:-15}
N_ATTACK_P=${N_ATTACK_P:-10}
N_SNOOP=${N_SNOOP:-12}
N_CANARY_HONEST=${N_CANARY_HONEST:-15}
N_POST=${N_POST:-30}
LATE_SNOOP=${LATE_SNOOP:-60}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-30000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=loss date_utc=2026-12-04T11:20:25Z
Linux ip-10-0-138-182 7.0.0-1018-aws #19-Ubuntu SMP PREEMPT Tue Nov 10 20:30:58 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Ashburn",
  "region": "Virginia",
  "country": "US",
  "org": "AS14618 Amazon.com, Inc.",
tunnel1 kind=pinggy addr=dljti-3-41-210-75.run.pinggy-free.link:44955
tunnel2 kind=pinggy addr=mkgkk-3-41-210-75.run.pinggy-free.link:40517
```
Canary service:
```
role=canary profile=loss date_utc=2026-12-04T11:20:16Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Boydton",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=ozjfl-20-161-62-153.run.pinggy-free.link:40223
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 35.7 33.0 35.5 32.3 33.7 32.5 32.1 32.9 33.7 32.8 32.3 32.1 33.1 33.2 32.2 32.3 32.9 32.6 32.5 31.8
phase2 connect_ms 20.9 3.0 3.1 3.3 2.9 3.1 2.7 3.9 2.7 3.6 3.2 3.5 2.9 3.2 3.2 3.1 3.5 3.1 3.0 3.5
```

### none

Sender:
```
role=sender profile=none date_utc=2026-12-04T11:20:39Z
Linux ip-10-0-133-138 7.0.0-1018-aws #19-Ubuntu SMP PREEMPT Tue Nov 10 20:30:58 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=enp39s0 netem=''
qdisc mq 0: root 
qdisc pfifo_fast 0: parent :4 bands 3 priomap 1 2 2 2 1 2 0 0 1 1 1 1 1 1 1 1
qdisc pfifo_fast 0: parent :3 bands 3 priomap 1 2 2 2 1 2 0 0 1 1 1 1 1 1 1 1
qdisc pfifo_fast 0: parent :2 bands 3 priomap 1 2 2 2 1 2 0 0 1 1 1 1 1 1 1 1
qdisc pfifo_fast 0: parent :1 bands 3 priomap 1 2 2 2 1 2 0 0 1 1 1 1 1 1 1 1
qdisc clsact ffff: parent ffff:fff1 
  "city": "Boardman",
  "region": "Oregon",
  "country": "US",
  "org": "AS16509 Amazon.com, Inc.",
PAR=${PAR:-2}
N_HONEST=${N_HONEST:-40}
N_HONEST_P=${N_HONEST_P:-20}
N_ATTACK_B=${N_ATTACK_B:-15}
N_ATTACK_P=${N_ATTACK_P:-10}
N_SNOOP=${N_SNOOP:-12}
N_CANARY_HONEST=${N_CANARY_HONEST:-15}
N_POST=${N_POST:-30}
LATE_SNOOP=${LATE_SNOOP:-60}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-30000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=none date_utc=2026-12-04T11:20:24Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Boydton",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=abjmn-135-119-236-48.run.pinggy-free.link:43089
tunnel2 kind=pinggy addr=isqji-135-119-236-48.run.pinggy-free.link:46337
```
Canary service:
```
role=canary profile=none date_utc=2026-12-04T11:20:28Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=ykjqm-20-163-82-247.run.pinggy-free.link:44513
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 29.5 26.4 27.0 26.1 25.6 25.6 25.9 25.7 26.0 27.0 26.4 26.5 25.7 25.6 26.3 25.4 25.4 25.7 26.0 26.0
phase2 connect_ms 82.8 25.8 26.9 27.3 25.8 26.0 25.8 26.4 26.0 26.6 27.9 26.6 26.3 26.5 26.7 26.8 25.9 26.8 26.3 26.2
```

