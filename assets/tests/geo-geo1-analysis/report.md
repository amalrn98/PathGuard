# PathGuard WAN measurements (issue #22)

Total sends: **312**. Every path crosses a public tunnel server that terminates TCP, so every result here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) and are not false positives. A probe that succeeds does not show that a route is free of interception.

Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).

## Safety invariants

| round | invariant | result | detail |
|---|---|---|---|
| fra1 | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 49 |
| fra1 | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 5 |
| fra1 | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 49 |
| fra1 | V5 no harness errors | PASS | 0 errors |
| gru1 | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 49 |
| gru1 | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 5 |
| gru1 | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 49 |
| gru1 | V5 no harness errors | PASS | 0 errors |
| sin1 | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 49 |
| sin1 | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 5 |
| sin1 | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 49 |
| sin1 | V5 no harness errors | PASS | 0 errors |
| syd1 | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 49 |
| syd1 | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 5 |
| syd1 | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 49 |
| syd1 | V5 no harness errors | PASS | 0 errors |

## Honest traffic: false alerts

*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is *security alerts*. `bulk`: the competing 200 KB flow of the congest profile.

| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| fra1 | 1 | direct multi paranoid | 6 | 6 | 0/6 = 0.0% [0.0, 39.0] | 0/6 = 0.0% [0.0, 39.0] | 6/6 = 100.0% [61.0, 100.0] | 0 | 19252 | 21018 |
| fra1 | 1 | direct single balanced | 12 | 12 | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0 | 5472 | 6450 |
| fra1 | 1 | transparent multi paranoid | 2 | 2 | 0/2 = 0.0% [0.0, 65.8] | 0/2 = 0.0% [0.0, 65.8] | 2/2 = 100.0% [34.2, 100.0] | 0 | 16838 | 16838 |
| fra1 | 1 | transparent single balanced | 3 | 3 | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0 | 5423 | 5424 |
| fra1 | 2 | direct single balanced | 8 | 8 | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0 | 4996 | 5486 |
| fra1 | 2 | transparent multi paranoid | 4 | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 0 | 29853 | 30533 |
| gru1 | 1 | direct multi paranoid | 6 | 6 | 0/6 = 0.0% [0.0, 39.0] | 0/6 = 0.0% [0.0, 39.0] | 6/6 = 100.0% [61.0, 100.0] | 0 | 21844 | 22650 |
| gru1 | 1 | direct single balanced | 12 | 12 | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0 | 6475 | 6814 |
| gru1 | 1 | transparent multi paranoid | 2 | 2 | 0/2 = 0.0% [0.0, 65.8] | 0/2 = 0.0% [0.0, 65.8] | 2/2 = 100.0% [34.2, 100.0] | 0 | 22160 | 22160 |
| gru1 | 1 | transparent single balanced | 3 | 3 | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0 | 6252 | 6317 |
| gru1 | 2 | direct single balanced | 8 | 8 | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0 | 5905 | 7042 |
| gru1 | 2 | transparent multi paranoid | 4 | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 0 | 27947 | 28037 |
| sin1 | 1 | direct multi paranoid | 6 | 6 | 0/6 = 0.0% [0.0, 39.0] | 0/6 = 0.0% [0.0, 39.0] | 6/6 = 100.0% [61.0, 100.0] | 0 | 22037 | 23098 |
| sin1 | 1 | direct single balanced | 12 | 12 | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0 | 6043 | 7201 |
| sin1 | 1 | transparent multi paranoid | 2 | 2 | 0/2 = 0.0% [0.0, 65.8] | 0/2 = 0.0% [0.0, 65.8] | 2/2 = 100.0% [34.2, 100.0] | 0 | 21083 | 21083 |
| sin1 | 1 | transparent single balanced | 3 | 3 | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0 | 6377 | 6380 |
| sin1 | 2 | direct single balanced | 8 | 8 | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0 | 7041 | 7163 |
| sin1 | 2 | transparent multi paranoid | 4 | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 0 | 29399 | 29452 |
| syd1 | 1 | direct multi paranoid | 6 | 6 | 0/6 = 0.0% [0.0, 39.0] | 0/6 = 0.0% [0.0, 39.0] | 6/6 = 100.0% [61.0, 100.0] | 0 | 21651 | 22591 |
| syd1 | 1 | direct single balanced | 12 | 12 | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0/12 = 0.0% [0.0, 24.3] | 0 | 6244 | 6951 |
| syd1 | 1 | transparent multi paranoid | 2 | 2 | 0/2 = 0.0% [0.0, 65.8] | 0/2 = 0.0% [0.0, 65.8] | 2/2 = 100.0% [34.2, 100.0] | 0 | 21273 | 21273 |
| syd1 | 1 | transparent single balanced | 3 | 3 | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0 | 6011 | 6084 |
| syd1 | 2 | direct single balanced | 8 | 8 | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0/8 = 0.0% [0.0, 32.4] | 0 | 6062 | 6951 |
| syd1 | 2 | transparent multi paranoid | 4 | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 0 | 28029 | 28639 |

Pooled over rounds and phases (honest cells except `switch`):

| policy | n | not clean | security alerts |
|---|---|---|---|
| balanced | 92 | 0/92 = 0.0% [0.0, 4.0] | 0/92 = 0.0% [0.0, 4.0] |
| paranoid | 48 | 0/48 = 0.0% [0.0, 7.4] | 0/48 = 0.0% [0.0, 7.4] |

## Hostile relay modes (local test relay in front of the tunnel)

`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to the sender's decision (includes retries).

| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |
|---|---|---|---|---|---|---|---|---|---|---|
| fra1 | delay:200 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| fra1 | delay:200 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| fra1 | drop-probes:30 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| fra1 | drop-probes:30 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| fra1 | duplicate-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 57164 ms (n=2, too few for an interval) |
| fra1 | duplicate-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 14639 ms (n=3, too few for an interval) |
| fra1 | forge-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 35238 ms (n=2, too few for an interval) |
| fra1 | forge-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 14167 ms (n=3, too few for an interval) |
| fra1 | replay-probe-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 37728 ms (n=2, too few for an interval) |
| fra1 | replay-probe-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 13019 ms (n=3, too few for an interval) |
| fra1 | tamper-payload | paranoid | 2 | 0 | 0 | 0 | 0/2 = 0.0% [0.0, 65.8] | 2 | 0 | n/a |
| fra1 | tamper-payload | balanced | 3 | 0 | 0 | 0 | 0/3 = 0.0% [0.0, 56.2] | 3 | 0 | n/a |
| fra1 | tamper-probe | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 37782 ms (n=2, too few for an interval) |
| fra1 | tamper-probe | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 13603 ms (n=3, too few for an interval) |
| gru1 | delay:200 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| gru1 | delay:200 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| gru1 | drop-probes:30 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| gru1 | drop-probes:30 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| gru1 | duplicate-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 69712 ms (n=2, too few for an interval) |
| gru1 | duplicate-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 19924 ms (n=3, too few for an interval) |
| gru1 | forge-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 42292 ms (n=2, too few for an interval) |
| gru1 | forge-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 13744 ms (n=3, too few for an interval) |
| gru1 | replay-probe-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 46014 ms (n=2, too few for an interval) |
| gru1 | replay-probe-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 16881 ms (n=3, too few for an interval) |
| gru1 | tamper-payload | paranoid | 2 | 0 | 0 | 0 | 0/2 = 0.0% [0.0, 65.8] | 2 | 0 | n/a |
| gru1 | tamper-payload | balanced | 3 | 0 | 0 | 0 | 0/3 = 0.0% [0.0, 56.2] | 3 | 0 | n/a |
| gru1 | tamper-probe | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 44294 ms (n=2, too few for an interval) |
| gru1 | tamper-probe | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 14503 ms (n=3, too few for an interval) |
| sin1 | delay:200 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| sin1 | delay:200 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| sin1 | drop-probes:30 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| sin1 | drop-probes:30 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| sin1 | duplicate-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 68614 ms (n=2, too few for an interval) |
| sin1 | duplicate-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 17219 ms (n=3, too few for an interval) |
| sin1 | forge-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 44254 ms (n=2, too few for an interval) |
| sin1 | forge-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 13677 ms (n=3, too few for an interval) |
| sin1 | replay-probe-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 45630 ms (n=2, too few for an interval) |
| sin1 | replay-probe-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 15379 ms (n=3, too few for an interval) |
| sin1 | tamper-payload | paranoid | 2 | 0 | 0 | 0 | 0/2 = 0.0% [0.0, 65.8] | 2 | 0 | n/a |
| sin1 | tamper-payload | balanced | 3 | 0 | 0 | 0 | 0/3 = 0.0% [0.0, 56.2] | 3 | 0 | n/a |
| sin1 | tamper-probe | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 43880 ms (n=2, too few for an interval) |
| sin1 | tamper-probe | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 14806 ms (n=3, too few for an interval) |
| syd1 | delay:200 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| syd1 | delay:200 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| syd1 | drop-probes:30 | paranoid | 2 | 2 | 2 | 0 | 0/2 = 0.0% [0.0, 65.8] | 0 | 0 | n/a |
| syd1 | drop-probes:30 | balanced | 3 | 3 | 3 | 0 | 0/3 = 0.0% [0.0, 56.2] | 0 | 0 | n/a |
| syd1 | duplicate-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 69806 ms (n=2, too few for an interval) |
| syd1 | duplicate-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 19633 ms (n=3, too few for an interval) |
| syd1 | forge-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 44311 ms (n=2, too few for an interval) |
| syd1 | forge-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 16147 ms (n=3, too few for an interval) |
| syd1 | replay-probe-reply | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 42841 ms (n=2, too few for an interval) |
| syd1 | replay-probe-reply | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 16717 ms (n=3, too few for an interval) |
| syd1 | tamper-payload | paranoid | 2 | 0 | 0 | 0 | 0/2 = 0.0% [0.0, 65.8] | 2 | 0 | n/a |
| syd1 | tamper-payload | balanced | 3 | 0 | 0 | 0 | 0/3 = 0.0% [0.0, 56.2] | 3 | 0 | n/a |
| syd1 | tamper-probe | paranoid | 2 | 0 | 0 | 0 | 2/2 = 100.0% [34.2, 100.0] | 0 | 0 | 43550 ms (n=2, too few for an interval) |
| syd1 | tamper-probe | balanced | 3 | 0 | 0 | 0 | 3/3 = 100.0% [43.8, 100.0] | 0 | 0 | 13579 ms (n=3, too few for an interval) |

Pooled over rounds:

| mode | policy | n | reached | withheld | time to verdict (withheld) |
|---|---|---|---|---|---|
| delay:200 | balanced | 12 | 12 | 0/12 = 0.0% [0.0, 24.3] | n/a |
| delay:200 | paranoid | 8 | 8 | 0/8 = 0.0% [0.0, 32.4] | n/a |
| drop-probes:30 | balanced | 12 | 12 | 0/12 = 0.0% [0.0, 24.3] | n/a |
| drop-probes:30 | paranoid | 8 | 8 | 0/8 = 0.0% [0.0, 32.4] | n/a |
| duplicate-reply | balanced | 12 | 0 | 12/12 = 100.0% [75.7, 100.0] | 16146 ms [14100, 19924] (n=12) |
| duplicate-reply | paranoid | 8 | 0 | 8/8 = 100.0% [67.6, 100.0] | 69667 ms [56365, 69833] (n=8) |
| forge-reply | balanced | 12 | 0 | 12/12 = 100.0% [75.7, 100.0] | 13776 ms [12426, 16147] (n=12) |
| forge-reply | paranoid | 8 | 0 | 8/8 = 100.0% [67.6, 100.0] | 43484 ms [35236, 44311] (n=8) |
| replay-probe-reply | balanced | 12 | 0 | 12/12 = 100.0% [75.7, 100.0] | 14670 ms [13019, 16881] (n=12) |
| replay-probe-reply | paranoid | 8 | 0 | 8/8 = 100.0% [67.6, 100.0] | 44313 ms [37660, 46014] (n=8) |
| tamper-payload | balanced | 12 | 0 | 0/12 = 0.0% [0.0, 24.3] | n/a |
| tamper-payload | paranoid | 8 | 0 | 0/8 = 0.0% [0.0, 32.4] | n/a |
| tamper-probe | balanced | 12 | 0 | 12/12 = 100.0% [75.7, 100.0] | 13788 ms [12166, 14806] (n=12) |
| tamper-probe | paranoid | 8 | 0 | 8/8 = 100.0% [67.6, 100.0] | 43867 ms [37781, 44509] (n=8) |

## Canary: snooping relay and honest sends

`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.

| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |
|---|---|---|---|---|---|---|---|
| fra1 | snoop-bait paranoid | 4 | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 0 / 4 | n/a |
| fra1 | snoop-bait:30000 paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4 / 0 | 969 ms (n=4, too few for an interval) |
| fra1 | transparent paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4 / 0 | n/a |
| gru1 | snoop-bait paranoid | 4 | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 0 / 4 | n/a |
| gru1 | snoop-bait:30000 paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4 / 0 | 805 ms (n=4, too few for an interval) |
| gru1 | transparent paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4 / 0 | n/a |
| sin1 | snoop-bait paranoid | 4 | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 0 / 4 | n/a |
| sin1 | snoop-bait:30000 paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4 / 0 | 1418 ms (n=4, too few for an interval) |
| sin1 | transparent paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4 / 0 | n/a |
| syd1 | snoop-bait paranoid | 4 | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 0 / 4 | n/a |
| syd1 | snoop-bait:30000 paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 4/4 = 100.0% [51.0, 100.0] | 4/4 = 100.0% [51.0, 100.0] | 4 / 0 | 1498 ms (n=4, too few for an interval) |
| syd1 | transparent paranoid | 4 | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 4 / 0 | n/a |

Pooled over rounds:

| cell | n | seen before release | seen at all | delivered although seen before release | delivered over a tainted path | detection time (late) |
|---|---|---|---|---|---|---|
| snoop-bait | 16 | 16/16 = 100.0% [80.6, 100.0] | 16/16 = 100.0% [80.6, 100.0] | 0/16 = 0.0% [0.0, 19.4] | 0 | n/a |
| snoop-bait:30000 | 16 | 0/16 = 0.0% [0.0, 19.4] | 16/16 = 100.0% [80.6, 100.0] | 0/16 = 0.0% [0.0, 19.4] | 0 | 1079 ms [850, 1498] (n=16) |
| transparent | 16 | 0/16 = 0.0% [0.0, 19.4] | 0/16 = 0.0% [0.0, 19.4] | 0/16 = 0.0% [0.0, 19.4] | 0 | n/a |

Touches recorded per round (fetch failures in brackets): fra1: 20 (0), gru1: 20 (0), sin1: 20 (0), syd1: 20 (0)

## Route change

Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends made to the old address until the new one was published.

**fra1** tunnel events:
```
(none)
```

**gru1** tunnel events:
```
(none)
```

**sin1** tunnel events:
```
(none)
```

**syd1** tunnel events:
```
(none)
```

## Environment

### fra1

Sender:
```
role=sender label=fra1 date_utc=2026-12-04T12:51:52Z testbed=vercel-sandbox
Linux 34cde716-697 6.18.56 #1 SMP Tue Dec  1 22:54:44 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
binary_sha256=9aa00ade2dd73591c51497fef957be54174e79e9d475b0be4d469a45e11c3f60 commit_short=73f5fc4
  "city": "Frankfurt am Main",
  "region": "Hesse",
  "country": "DE",
  "org": "AS16509 Amazon.com, Inc.",
sender start 2026-12-04T12:53:28Z recv=kdnef-34-237-0-147.run.pinggy-free.link:40387 canary=sidym-32-198-2-196.run.pinggy-free.link:40479
```
Receiver:
```

```
Canary service:
```

```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 200.8 150.9 157.9 154.1 152.3 151.0 147.5 148.2 151.0 149.2 152.4 150.4 146.6 149.6 152.9 148.9 147.4 148.0 151.0 146.8
phase2 connect_ms 157.7 150.3 147.5 152.5 152.3 148.7 147.9 152.7 149.8 149.1 151.0 152.4 150.0 150.0 153.2 152.2 179.9 148.8 149.3 151.3
```

### gru1

Sender:
```
role=sender label=gru1 date_utc=2026-12-04T12:52:13Z testbed=vercel-sandbox
Linux b65e6456-763 6.18.56 #1 SMP Tue Dec  1 22:54:44 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
binary_sha256=9aa00ade2dd73591c51497fef957be54174e79e9d475b0be4d469a45e11c3f60 commit_short=73f5fc4
  "city": "São Paulo",
  "region": "São Paulo",
  "country": "BR",
  "org": "AS16509 Amazon.com, Inc.",
sender start 2026-12-04T12:53:30Z recv=kdnef-34-237-0-147.run.pinggy-free.link:40387 canary=sidym-32-198-2-196.run.pinggy-free.link:40479
```
Receiver:
```

```
Canary service:
```

```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 321.3 176.1 175.9 175.7 177.6 179.1 178.4 173.8 174.2 174.0 178.0 176.6 174.3 177.7 176.2 176.2 175.7 175.9 176.8 174.6
phase2 connect_ms 180.9 177.8 175.6 176.1 177.7 178.2 176.3 174.4 176.2 177.5 178.0 302.5 178.3 178.3 176.4 173.9 178.0 176.2 177.6 175.9
```

### sin1

Sender:
```
role=sender label=sin1 date_utc=2026-12-04T12:52:02Z testbed=vercel-sandbox
Linux b4dbd80b-836 6.18.56 #1 SMP Tue Dec  1 22:54:44 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
binary_sha256=9aa00ade2dd73591c51497fef957be54174e79e9d475b0be4d469a45e11c3f60 commit_short=73f5fc4
  "city": "Singapore",
  "region": "Singapore",
  "country": "SG",
  "org": "AS16509 Amazon.com, Inc.",
sender start 2026-12-04T12:53:30Z recv=kdnef-34-237-0-147.run.pinggy-free.link:40387 canary=sidym-32-198-2-196.run.pinggy-free.link:40479
```
Receiver:
```

```
Canary service:
```

```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 281.7 173.1 173.7 175.5 173.9 174.1 173.7 176.9 174.0 174.8 186.5 172.6 173.8 176.9 178.0 190.8 173.5 203.5 176.0 174.8
phase2 connect_ms 181.3 180.0 172.4 173.7 176.1 175.3 181.1 179.4 172.8 175.0 176.0 184.6 189.9 176.2 176.6 187.8 185.5 174.7 172.9 176.4
```

### syd1

Sender:
```
role=sender label=syd1 date_utc=2026-12-04T12:52:28Z testbed=vercel-sandbox
Linux 1de8e100-9e0 6.18.56 #1 SMP Tue Dec  1 22:54:44 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
binary_sha256=9aa00ade2dd73591c51497fef957be54174e79e9d475b0be4d469a45e11c3f60 commit_short=73f5fc4
  "city": "Sydney",
  "region": "New South Wales",
  "country": "AU",
  "org": "AS16509 Amazon.com, Inc.",
sender start 2026-12-04T12:53:32Z recv=kdnef-34-237-0-147.run.pinggy-free.link:40387 canary=sidym-32-198-2-196.run.pinggy-free.link:40479
```
Receiver:
```

```
Canary service:
```

```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 445.1 192.2 160.7 161.0 190.4 160.8 163.0 160.7 192.3 192.1 193.8 161.0 192.3 161.2 160.6 193.2 160.6 160.9 161.0 191.8
phase2 connect_ms 168.8 192.1 160.8 256.1 160.9 192.3 189.8 160.6 160.7 190.0 193.9 189.7 160.7 160.5 192.0 160.8 161.2 160.6 160.6 161.0
```

