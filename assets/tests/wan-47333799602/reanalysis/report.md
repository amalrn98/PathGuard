# PathGuard WAN measurements (issue #22)

Total sends: **1946**. Every path crosses a public tunnel server that terminates TCP, so every result here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) and are not false positives. A probe that succeeds does not show that a route is free of interception.

Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).

## Safety invariants

| round | invariant | result | detail |
|---|---|---|---|
| congest | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 761 |
| congest | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| congest | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 761 |
| congest | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| congest | V5 no harness errors | PASS | 0 errors |
| jitter | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 196 |
| jitter | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| jitter | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 196 |
| jitter | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| jitter | V5 no harness errors | PASS | 0 errors |
| loss | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 192 |
| loss | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| loss | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 192 |
| loss | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| loss | V5 no harness errors | PASS | 0 errors |
| none | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 194 |
| none | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| none | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 194 |
| none | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| none | V5 no harness errors | PASS | 0 errors |

## Honest traffic: false alerts

*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is *security alerts*. `bulk`: the competing 200 KB flow of the congest profile.

| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 7349 | 8228 |
| congest | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2313 | 2741 |
| congest | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 7334 | 7652 |
| congest | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2381 | 2589 |
| congest | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 1550 | 2150 |
| congest | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 14552 | 15639 |
| congest | bulk | bulk single balanced | 566 | 566 | 0/566 = 0.0% [0.0, 0.7] | 0/566 = 0.0% [0.0, 0.7] | 0/566 = 0.0% [0.0, 0.7] | 0 | 2495 | 2934 |
| congest | switch | switch single balanced | 16 | 3 | 13/16 = 81.2% [57.0, 93.4] | 0/16 = 0.0% [0.0, 19.4] | 0/16 = 0.0% [0.0, 19.4] | 0 | 151 | 1896 |
| jitter | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 2932 | 3952 |
| jitter | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1033 | 1397 |
| jitter | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 3021 | 3268 |
| jitter | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1018 | 2016 |
| jitter | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 1996 | 2589 |
| jitter | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 16959 | 17576 |
| jitter | switch | switch single balanced | 24 | 4 | 20/24 = 83.3% [64.1, 93.3] | 0/24 = 0.0% [0.0, 13.8] | 0/24 = 0.0% [0.0, 13.8] | 0 | 77 | 970 |
| loss | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 7208 | 12033 |
| loss | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2120 | 7358 |
| loss | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 8897 | 12281 |
| loss | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2118 | 4195 |
| loss | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2155 | 7015 |
| loss | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 22525 | 28208 |
| loss | switch | switch single balanced | 2 | 1 | 1/2 = 50.0% [9.5, 90.5] | 0/2 = 0.0% [0.0, 65.8] | 0/2 = 0.0% [0.0, 65.8] | 0 | 11766 | 11766 |
| none | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 6210 | 6575 |
| none | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1761 | 2153 |
| none | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 6088 | 6754 |
| none | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1757 | 2181 |
| none | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 1633 | 2012 |
| none | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 14951 | 15717 |
| none | switch | switch single balanced | 22 | 2 | 20/22 = 90.9% [72.2, 97.5] | 0/22 = 0.0% [0.0, 14.9] | 0/22 = 0.0% [0.0, 14.9] | 0 | 34 | 1395 |

Pooled over rounds and phases (honest cells except `switch`):

| policy | n | not clean | security alerts |
|---|---|---|---|
| balanced | 906 | 0/906 = 0.0% [0.0, 0.4] | 0/906 = 0.0% [0.0, 0.4] |
| paranoid | 180 | 0/180 = 0.0% [0.0, 2.1] | 0/180 = 0.0% [0.0, 2.1] |

## Hostile relay modes (local test relay in front of the tunnel)

`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to the sender's decision (includes retries).

| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| congest | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| congest | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 31047 ms [30704, 31823] (n=10) |
| congest | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7750 ms [7542, 8355] (n=15) |
| congest | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 15323 ms [14409, 15871] (n=10) |
| congest | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5597 ms [5158, 5761] (n=15) |
| congest | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 15710 ms [15137, 16285] (n=10) |
| congest | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5137 ms [4944, 5784] (n=15) |
| congest | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| congest | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| congest | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 15272 ms [14308, 16183] (n=10) |
| congest | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5382 ms [5244, 5523] (n=15) |
| jitter | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 17632 ms [17406, 18442] (n=10) |
| jitter | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4623 ms [4390, 4822] (n=15) |
| jitter | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 6052 ms [5837, 6413] (n=10) |
| jitter | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2476 ms [2395, 2665] (n=15) |
| jitter | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 6030 ms [5921, 6353] (n=10) |
| jitter | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2375 ms [2311, 2506] (n=15) |
| jitter | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| jitter | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| jitter | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 6228 ms [5987, 6670] (n=10) |
| jitter | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2387 ms [2337, 2444] (n=15) |
| loss | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| loss | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | drop-probes:30 | balanced | 15 | 14 | 14 | 0 | 1/15 = 6.7% [1.2, 29.8] | 0 | 0 | 3375 ms (n=1, too few for an interval) |
| loss | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 36271 ms [32310, 44316] (n=10) |
| loss | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 8023 ms [6702, 13796] (n=15) |
| loss | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14066 ms [12513, 31938] (n=10) |
| loss | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5646 ms [4432, 9871] (n=15) |
| loss | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 16588 ms [13062, 25268] (n=10) |
| loss | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6110 ms [4728, 10688] (n=15) |
| loss | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| loss | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| loss | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 20262 ms [15353, 26098] (n=10) |
| loss | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5235 ms [4975, 10954] (n=15) |
| none | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| none | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| none | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 23730 ms [23221, 24887] (n=10) |
| none | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6067 ms [5735, 6386] (n=15) |
| none | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12880 ms [12627, 13380] (n=10) |
| none | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4328 ms [3982, 4758] (n=15) |
| none | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12961 ms [12830, 13490] (n=10) |
| none | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4385 ms [3642, 4467] (n=15) |
| none | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| none | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| none | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12914 ms [12684, 13449] (n=10) |
| none | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4269 ms [3975, 4556] (n=15) |

Pooled over rounds:

| mode | policy | n | reached | withheld | time to verdict (withheld) |
|---|---|---|---|---|---|
| delay:200 | balanced | 60 | 60 | 0/60 = 0.0% [0.0, 6.0] | n/a |
| delay:200 | paranoid | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| drop-probes:30 | balanced | 60 | 59 | 1/60 = 1.7% [0.3, 8.9] | 3375 ms (n=1, too few for an interval) |
| drop-probes:30 | paranoid | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| duplicate-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 6635 ms [6032, 7366] (n=60) |
| duplicate-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 27796 ms [23372, 31584] (n=40) |
| forge-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 4556 ms [4254, 5183] (n=60) |
| forge-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 13033 ms [12643, 14526] (n=40) |
| replay-probe-reply | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 4550 ms [4359, 5048] (n=60) |
| replay-probe-reply | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 13190 ms [12895, 15649] (n=40) |
| tamper-payload | balanced | 60 | 0 | 0/60 = 0.0% [0.0, 6.0] | n/a |
| tamper-payload | paranoid | 40 | 0 | 0/40 = 0.0% [0.0, 8.8] | n/a |
| tamper-probe | balanced | 60 | 0 | 60/60 = 100.0% [94.0, 100.0] | 4602 ms [4239, 5104] (n=60) |
| tamper-probe | paranoid | 40 | 0 | 40/40 = 100.0% [91.2, 100.0] | 13878 ms [12809, 15501] (n=40) |

## Canary: snooping relay and honest sends

`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.

| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |
|---|---|---|---|---|---|---|---|
| congest | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 0 / 12 | n/a |
| congest | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 682 ms [212, 1032] (n=12) |
| congest | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| jitter | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 0 / 12 | n/a |
| jitter | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 455 ms [278, 740] (n=12) |
| jitter | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| loss | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 0 / 12 | n/a |
| loss | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 324 ms [177, 670] (n=12) |
| loss | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| none | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 0 / 12 | n/a |
| none | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 540 ms [328, 634] (n=12) |
| none | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |

Pooled over rounds:

| cell | n | seen before release | seen at all | delivered although seen before release | delivered over a tainted path | detection time (late) |
|---|---|---|---|---|---|---|
| snoop-bait | 48 | 48/48 = 100.0% [92.6, 100.0] | 48/48 = 100.0% [92.6, 100.0] | 0/48 = 0.0% [0.0, 7.4] | 0 | n/a |
| snoop-bait:30000 | 48 | 0/48 = 0.0% [0.0, 7.4] | 48/48 = 100.0% [92.6, 100.0] | 0/48 = 0.0% [0.0, 7.4] | 0 | 493 ms [364, 606] (n=48) |
| transparent | 60 | 0/60 = 0.0% [0.0, 6.0] | 0/60 = 0.0% [0.0, 6.0] | 0/60 = 0.0% [0.0, 6.0] | n/a | n/a |

Touches recorded per round (fetch failures in brackets): congest: 72 (0), jitter: 69 (0), loss: 69 (0), none: 68 (0)

## Route change

Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends made to the old address until the new one was published.

**congest** tunnel events:
```
2026-12-04T12:24:10Z 1796387050708 start kind=pinggy try=1 addr=vcxhl-20-80-79-1.run.pinggy-free.link:34607 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T12:40:24Z 1796388024883 stop tunnel 1
2026-12-04T12:40:31Z 1796388031918 start kind=pinggy try=1 addr=wedqz-20-80-79-1.run.pinggy-free.link:39165 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**jitter** tunnel events:
```
2026-12-04T12:24:19Z 1796387059989 start kind=pinggy try=1 addr=xfnqc-64-236-153-110.run.pinggy-free.link:43209 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T12:32:10Z 1796387530975 stop tunnel 1
2026-12-04T12:32:18Z 1796387538225 start kind=pinggy try=1 addr=qdviq-64-236-153-110.run.pinggy-free.link:39337 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**loss** tunnel events:
```
2026-12-04T12:24:17Z 1796387057691 start kind=pinggy try=1 addr=xyeal-128-85-190-60.run.pinggy-free.link:43731 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T12:44:20Z 1796388260664 stop tunnel 1
2026-12-04T12:44:27Z 1796388267703 start kind=pinggy try=1 addr=mxnap-128-85-190-60.run.pinggy-free.link:34751 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**none** tunnel events:
```
2026-12-04T12:24:17Z 1796387057754 start kind=pinggy try=1 addr=gdgig-128-85-70-101.run.pinggy-free.link:37905 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T12:37:25Z 1796387845358 stop tunnel 1
2026-12-04T12:37:32Z 1796387852397 start kind=pinggy try=1 addr=kusym-128-85-70-101.run.pinggy-free.link:45373 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

## Environment

### congest

Sender:
```
role=sender profile=congest date_utc=2026-12-04T12:24:21Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='rate 2mbit'
qdisc netem 8001: root refcnt 65 limit 1000 rate 2Mbit seed 7551500869546537663
qdisc clsact ffff: parent ffff:fff1 
  "city": "Des Moines",
  "region": "Iowa",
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
role=receiver profile=congest date_utc=2026-12-04T12:24:01Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=vcxhl-20-80-79-1.run.pinggy-free.link:34607
tunnel2 kind=pinggy addr=wedqz-20-80-79-1.run.pinggy-free.link:39165
```
Canary service:
```
role=canary profile=congest date_utc=2026-12-04T12:24:12Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=qqvow-20-163-47-18.run.pinggy-free.link:39011
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 47.6 50.9 42.1 44.1 126.6 316.1 51.7 44.2 45.1 47.6 156.2 287.0 48.7 48.7 49.2 45.9 244.9 96.8 44.8 48.5
phase2 connect_ms 115.1 76.6 61.6 433.5 49.4 59.6 79.7 367.5 64.0 25.1 77.3 372.6 27.6 40.0 157.7 381.7 17.5 41.4 290.5 215.0
```

### jitter

Sender:
```
role=sender profile=jitter date_utc=2026-12-04T12:24:25Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='delay 15ms 10ms'
qdisc netem 8001: root refcnt 65 limit 1000 delay 15ms  10ms seed 4391595217091422031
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
LATE_SNOOP=${LATE_SNOOP:-60}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-30000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=jitter date_utc=2026-12-04T12:24:14Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Chicago",
  "region": "Illinois",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=xfnqc-64-236-153-110.run.pinggy-free.link:43209
tunnel2 kind=pinggy addr=qdviq-64-236-153-110.run.pinggy-free.link:39337
```
Canary service:
```
role=canary profile=jitter date_utc=2026-12-04T12:24:10Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=glmad-172-171-7-76.run.pinggy-free.link:37213
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 29.6 23.7 23.2 21.8 26.4 16.2 34.2 26.4 31.6 21.0 14.2 23.7 19.4 19.5 25.1 15.3 18.3 25.9 21.9 13.3
phase2 connect_ms 117.4 84.4 76.1 79.1 78.0 82.1 75.2 81.7 84.6 82.0 67.7 84.4 84.1 84.9 79.5 75.4 83.7 76.3 67.8 69.1
```

### loss

Sender:
```
role=sender profile=loss date_utc=2026-12-04T12:24:24Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='loss 1%'
qdisc netem 8001: root refcnt 65 limit 1000 loss 1% seed 9941874767138432524
qdisc clsact ffff: parent ffff:fff1 
  "city": "Des Moines",
  "region": "Iowa",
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
role=receiver profile=loss date_utc=2026-12-04T12:24:03Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Boydton",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=xyeal-128-85-190-60.run.pinggy-free.link:43731
tunnel2 kind=pinggy addr=mxnap-128-85-190-60.run.pinggy-free.link:34751
```
Canary service:
```
role=canary profile=loss date_utc=2026-12-04T12:24:14Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "San Jose",
  "region": "California",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=pgzql-172-184-255-163.run.pinggy-free.link:32907
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 84.9 91.2 76.2 62.1 79.7 80.5 47.9 85.9 68.4 79.8 64.6 88.0 50.2 48.6 92.6 65.1 84.5 52.9 59.9 46.1
phase2 connect_ms 90.9 49.1 55.6 49.7 51.0 51.8 68.7 1100.8 51.7 60.7 50.0 50.4 64.1 45.8 64.7 59.3 51.6 51.0 59.5 48.2
```

### none

Sender:
```
role=sender profile=none date_utc=2026-12-04T12:24:22Z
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
LATE_SNOOP=${LATE_SNOOP:-60}
LATE_HONEST=${LATE_HONEST:-10}
SNOOP_DELAY_MS=${SNOOP_DELAY_MS:-30000}
SWITCH_MAX_S=${SWITCH_MAX_S:-300}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
```
Receiver:
```
role=receiver profile=none date_utc=2026-12-04T12:24:14Z
Linux runnervm3lb7s 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Moses Lake",
  "region": "Washington",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=gdgig-128-85-70-101.run.pinggy-free.link:37905
tunnel2 kind=pinggy addr=kusym-128-85-70-101.run.pinggy-free.link:45373
```
Canary service:
```
role=canary profile=none date_utc=2026-12-04T12:24:02Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=zutaq-20-169-103-233.run.pinggy-free.link:39837
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 10.4 6.7 6.6 6.5 8.7 12.0 6.8 6.8 6.6 7.1 6.8 9.2 6.7 6.8 10.7 7.2 6.8 6.7 6.4 6.4
phase2 connect_ms 228.1 65.5 67.8 67.5 67.2 65.2 67.4 65.6 64.9 68.4 67.1 65.7 65.8 67.1 67.9 65.1 68.5 65.3 66.3 65.2
```

