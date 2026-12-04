# PathGuard WAN measurements (issue #22)

Total sends: **7443**. Every path crosses a public tunnel server that terminates TCP, so every result here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) and are not false positives. A probe that succeeds does not show that a route is free of interception.

Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).

## Safety invariants

| round | invariant | result | detail |
|---|---|---|---|
| wan-47313257032/congest | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 696 |
| wan-47313257032/congest | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47313257032/congest | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 696 |
| wan-47313257032/congest | V5 no harness errors | PASS | 0 errors |
| wan-47313257032/jitter | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 205 |
| wan-47313257032/jitter | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47313257032/jitter | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 205 |
| wan-47313257032/jitter | V5 no harness errors | PASS | 0 errors |
| wan-47318526389/congest | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 694 |
| wan-47318526389/congest | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47318526389/congest | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 694 |
| wan-47318526389/congest | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| wan-47318526389/congest | V5 no harness errors | PASS | 0 errors |
| wan-47318526389/jitter | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 205 |
| wan-47318526389/jitter | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47318526389/jitter | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 205 |
| wan-47318526389/jitter | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| wan-47318526389/jitter | V5 no harness errors | PASS | 0 errors |
| wan-47318526389/loss | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 205 |
| wan-47318526389/loss | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47318526389/loss | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 205 |
| wan-47318526389/loss | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| wan-47318526389/loss | V5 no harness errors | PASS | 0 errors |
| wan-47318526389/none | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 135 |
| wan-47318526389/none | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47318526389/none | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 135 |
| wan-47318526389/none | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| wan-47318526389/none | V5 no harness errors | PASS | 0 errors |
| wan-47318655055/loss | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 204 |
| wan-47318655055/loss | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47318655055/loss | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 204 |
| wan-47318655055/loss | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| wan-47318655055/loss | V5 no harness errors | PASS | 0 errors |
| wan-47318655055/none | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 206 |
| wan-47318655055/none | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47318655055/none | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 206 |
| wan-47318655055/none | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| wan-47318655055/none | V5 no harness errors | PASS | 0 errors |
| wan-47324211903/congest | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 702 |
| wan-47324211903/congest | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47324211903/congest | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 702 |
| wan-47324211903/congest | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| wan-47324211903/congest | V5 no harness errors | PASS | 0 errors |
| wan-47324211903/jitter | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 207 |
| wan-47324211903/jitter | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47324211903/jitter | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 207 |
| wan-47324211903/jitter | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| wan-47324211903/jitter | V5 no harness errors | PASS | 0 errors |
| wan-47324211903/loss | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 206 |
| wan-47324211903/loss | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47324211903/loss | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 206 |
| wan-47324211903/loss | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| wan-47324211903/loss | V5 no harness errors | PASS | 0 errors |
| wan-47324211903/none | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 208 |
| wan-47324211903/none | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| wan-47324211903/none | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 208 |
| wan-47324211903/none | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=1 |
| wan-47324211903/none | V5 no harness errors | PASS | 0 errors |
| wan-47313257032/congest | V4 | **not valid** | V4 not valid (positive control not captured; payload marker hits=0) |
| wan-47313257032/jitter | V4 | **not valid** | V4 not valid (positive control not captured; payload marker hits=0) |

## Honest traffic: false alerts

*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is *security alerts*. `bulk`: the competing 200 KB flow of the congest profile.

| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| wan-47313257032/congest | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 6288 | 7255 |
| wan-47313257032/congest | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2278 | 2818 |
| wan-47313257032/congest | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 5938 | 6669 |
| wan-47313257032/congest | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2231 | 2494 |
| wan-47313257032/congest | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2308 | 2977 |
| wan-47313257032/congest | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 16828 | 17342 |
| wan-47313257032/congest | bulk | bulk single balanced | 492 | 492 | 0/492 = 0.0% [0.0, 0.8] | 0/492 = 0.0% [0.0, 0.8] | 0/492 = 0.0% [0.0, 0.8] | 0 | 2426 | 3013 |
| wan-47313257032/congest | switch | switch single balanced | 24 | 0 | 24/24 = 100.0% [86.2, 100.0] | 0/24 = 0.0% [0.0, 13.8] | 0/24 = 0.0% [0.0, 13.8] | 0 | 173 | 904 |
| wan-47313257032/jitter | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 9641 | 10243 |
| wan-47313257032/jitter | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3138 | 4080 |
| wan-47313257032/jitter | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 9647 | 9905 |
| wan-47313257032/jitter | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3136 | 4143 |
| wan-47313257032/jitter | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 3125 | 3578 |
| wan-47313257032/jitter | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20320 | 21373 |
| wan-47313257032/jitter | switch | switch single balanced | 22 | 1 | 21/22 = 95.5% [78.2, 99.2] | 0/22 = 0.0% [0.0, 14.9] | 0/22 = 0.0% [0.0, 14.9] | 0 | 298 | 2944 |
| wan-47318526389/congest | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 10467 | 11307 |
| wan-47318526389/congest | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3394 | 4103 |
| wan-47318526389/congest | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 10422 | 11068 |
| wan-47318526389/congest | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3344 | 3426 |
| wan-47318526389/congest | 2 | direct single balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 71 | 545 |
| wan-47318526389/congest | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20475 | 22704 |
| wan-47318526389/congest | bulk | bulk single balanced | 916 | 456 | 460/916 = 50.2% [47.0, 53.4] | 0/916 = 0.0% [0.0, 0.4] | 0/916 = 0.0% [0.0, 0.4] | 0 | 989 | 3768 |
| wan-47318526389/congest | switch | switch single balanced | 146 | 71 | 75/146 = 51.4% [43.3, 59.3] | 0/146 = 0.0% [0.0, 2.6] | 0/146 = 0.0% [0.0, 2.6] | 0 | 1128 | 3255 |
| wan-47318526389/jitter | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 10632 | 11355 |
| wan-47318526389/jitter | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3866 | 4934 |
| wan-47318526389/jitter | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 9024 | 9373 |
| wan-47318526389/jitter | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3163 | 4018 |
| wan-47318526389/jitter | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 3541 | 3805 |
| wan-47318526389/jitter | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20528 | 21934 |
| wan-47318526389/jitter | switch | switch single balanced | 507 | 1 | 506/507 = 99.8% [98.9, 100.0] | 0/507 = 0.0% [0.0, 0.8] | 0/507 = 0.0% [0.0, 0.8] | 0 | 325 | 848 |
| wan-47318526389/loss | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 9361 | 11689 |
| wan-47318526389/loss | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3239 | 4404 |
| wan-47318526389/loss | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 9385 | 10576 |
| wan-47318526389/loss | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3271 | 4054 |
| wan-47318526389/loss | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 3088 | 4324 |
| wan-47318526389/loss | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20555 | 24515 |
| wan-47318526389/loss | switch | switch single balanced | 454 | 1 | 453/454 = 99.8% [98.8, 100.0] | 0/454 = 0.0% [0.0, 0.8] | 0/454 = 0.0% [0.0, 0.8] | 0 | 199 | 800 |
| wan-47318526389/none | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 8319 | 8992 |
| wan-47318526389/none | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2751 | 3073 |
| wan-47318526389/none | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 8283 | 8632 |
| wan-47318526389/none | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2725 | 3351 |
| wan-47318526389/none | switch | switch single balanced | 467 | 1 | 466/467 = 99.8% [98.8, 100.0] | 0/467 = 0.0% [0.0, 0.8] | 0/467 = 0.0% [0.0, 0.8] | 0 | 271 | 885 |
| wan-47318655055/loss | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 5447 | 14358 |
| wan-47318655055/loss | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1901 | 11538 |
| wan-47318655055/loss | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 4716 | 14673 |
| wan-47318655055/loss | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1848 | 6960 |
| wan-47318655055/loss | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2475 | 7060 |
| wan-47318655055/loss | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 17739 | 18922 |
| wan-47318655055/loss | switch | switch single balanced | 7 | 0 | 7/7 = 100.0% [64.6, 100.0] | 0/7 = 0.0% [0.0, 35.4] | 0/7 = 0.0% [0.0, 35.4] | 0 | 244 | 10611 |
| wan-47318655055/none | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 3610 | 4069 |
| wan-47318655055/none | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1244 | 1597 |
| wan-47318655055/none | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 3735 | 3999 |
| wan-47318655055/none | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1284 | 1641 |
| wan-47318655055/none | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 1236 | 1963 |
| wan-47318655055/none | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 13820 | 14142 |
| wan-47318655055/none | switch | switch single balanced | 3 | 2 | 1/3 = 33.3% [6.1, 79.2] | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0 | 1294 | 11188 |
| wan-47324211903/congest | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 6225 | 7771 |
| wan-47324211903/congest | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2430 | 3269 |
| wan-47324211903/congest | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 6151 | 7937 |
| wan-47324211903/congest | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2339 | 3101 |
| wan-47324211903/congest | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2232 | 2880 |
| wan-47324211903/congest | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 16247 | 17137 |
| wan-47324211903/congest | bulk | bulk single balanced | 497 | 497 | 0/497 = 0.0% [0.0, 0.8] | 0/497 = 0.0% [0.0, 0.8] | 0/497 = 0.0% [0.0, 0.8] | 0 | 2604 | 3414 |
| wan-47324211903/congest | switch | switch single balanced | 2 | 1 | 1/2 = 50.0% [9.5, 90.5] | 0/2 = 0.0% [0.0, 65.8] | 0/2 = 0.0% [0.0, 65.8] | 0 | 11646 | 11646 |
| wan-47324211903/jitter | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 17/20 = 85.0% [64.0, 94.8] | 0 | 4666 | 6331 |
| wan-47324211903/jitter | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2044 | 2753 |
| wan-47324211903/jitter | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 4931 | 7321 |
| wan-47324211903/jitter | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2212 | 2635 |
| wan-47324211903/jitter | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2658 | 3237 |
| wan-47324211903/jitter | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 17720 | 18430 |
| wan-47324211903/jitter | switch | switch single balanced | 4 | 3 | 1/4 = 25.0% [4.6, 69.9] | 0/4 = 0.0% [0.0, 49.0] | 0/4 = 0.0% [0.0, 49.0] | 0 | 2050 | 21605 |
| wan-47324211903/loss | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 4942 | 15024 |
| wan-47324211903/loss | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1721 | 7626 |
| wan-47324211903/loss | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 4944 | 10071 |
| wan-47324211903/loss | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1653 | 6783 |
| wan-47324211903/loss | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 927 | 1992 |
| wan-47324211903/loss | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 11853 | 13428 |
| wan-47324211903/loss | switch | switch single balanced | 7 | 2 | 5/7 = 71.4% [35.9, 91.8] | 0/7 = 0.0% [0.0, 35.4] | 0/7 = 0.0% [0.0, 35.4] | 0 | 28 | 6358 |
| wan-47324211903/none | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 5264 | 5965 |
| wan-47324211903/none | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1561 | 2085 |
| wan-47324211903/none | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 5274 | 5374 |
| wan-47324211903/none | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1572 | 2077 |
| wan-47324211903/none | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 1631 | 1927 |
| wan-47324211903/none | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 15559 | 16295 |
| wan-47324211903/none | switch | switch single balanced | 16 | 4 | 12/16 = 75.0% [50.5, 89.8] | 0/16 = 0.0% [0.0, 19.4] | 0/16 = 0.0% [0.0, 19.4] | 0 | 88 | 1443 |

Pooled over rounds and phases (honest cells except `switch`):

| policy | n | not clean | security alerts |
|---|---|---|---|
| balanced | 2895 | 490/2895 = 16.9% [15.6, 18.3] | 0/2895 = 0.0% [0.0, 0.1] |
| paranoid | 525 | 0/525 = 0.0% [0.0, 0.7] | 0/525 = 0.0% [0.0, 0.7] |

## Hostile relay modes (local test relay in front of the tunnel)

`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to the sender's decision (includes retries).

| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |
|---|---|---|---|---|---|---|---|---|---|---|
| wan-47313257032/congest | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47313257032/congest | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47313257032/congest | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47313257032/congest | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47313257032/congest | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 30504 ms [29723, 31352] (n=10) |
| wan-47313257032/congest | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7904 ms [7807, 8822] (n=15) |
| wan-47313257032/congest | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12831 ms [12658, 13624] (n=10) |
| wan-47313257032/congest | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5076 ms [4917, 5552] (n=15) |
| wan-47313257032/congest | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12879 ms [12673, 13474] (n=10) |
| wan-47313257032/congest | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5106 ms [5022, 5459] (n=15) |
| wan-47313257032/congest | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47313257032/congest | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47313257032/congest | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 13129 ms [12032, 13841] (n=10) |
| wan-47313257032/congest | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5154 ms [4925, 5452] (n=15) |
| wan-47313257032/jitter | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47313257032/jitter | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47313257032/jitter | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47313257032/jitter | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47313257032/jitter | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 37142 ms [36255, 37702] (n=10) |
| wan-47313257032/jitter | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 9703 ms [9544, 10072] (n=15) |
| wan-47313257032/jitter | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19991 ms [19594, 21080] (n=10) |
| wan-47313257032/jitter | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7323 ms [7240, 7564] (n=15) |
| wan-47313257032/jitter | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 20002 ms [19125, 20334] (n=10) |
| wan-47313257032/jitter | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7380 ms [7186, 7681] (n=15) |
| wan-47313257032/jitter | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47313257032/jitter | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47313257032/jitter | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19984 ms [19058, 21302] (n=10) |
| wan-47313257032/jitter | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7337 ms [7209, 7575] (n=15) |
| wan-47318526389/congest | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/congest | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318526389/congest | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/congest | drop-probes:30 | balanced | 15 | 14 | 14 | 0 | 1/15 = 6.7% [1.2, 29.8] | 0 | 0 | 5804 ms (n=1, too few for an interval) |
| wan-47318526389/congest | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 40688 ms [39785, 41038] (n=10) |
| wan-47318526389/congest | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 10619 ms [10010, 11142] (n=15) |
| wan-47318526389/congest | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 21984 ms [20059, 22508] (n=10) |
| wan-47318526389/congest | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7821 ms [7668, 7960] (n=15) |
| wan-47318526389/congest | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 21804 ms [21549, 23938] (n=10) |
| wan-47318526389/congest | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7831 ms [7572, 8179] (n=15) |
| wan-47318526389/congest | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47318526389/congest | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47318526389/congest | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 21678 ms [20928, 21934] (n=10) |
| wan-47318526389/congest | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 8053 ms [7793, 8636] (n=15) |
| wan-47318526389/jitter | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/jitter | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318526389/jitter | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/jitter | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318526389/jitter | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 35145 ms [34607, 36680] (n=10) |
| wan-47318526389/jitter | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 9796 ms [9605, 10006] (n=15) |
| wan-47318526389/jitter | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 18750 ms [18005, 19249] (n=10) |
| wan-47318526389/jitter | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7205 ms [7162, 7411] (n=15) |
| wan-47318526389/jitter | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 18600 ms [17413, 20124] (n=10) |
| wan-47318526389/jitter | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7336 ms [7206, 7450] (n=15) |
| wan-47318526389/jitter | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47318526389/jitter | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47318526389/jitter | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 18724 ms [17369, 20639] (n=10) |
| wan-47318526389/jitter | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7490 ms [7269, 7861] (n=15) |
| wan-47318526389/loss | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/loss | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318526389/loss | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/loss | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318526389/loss | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 36465 ms [35648, 40168] (n=10) |
| wan-47318526389/loss | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 9857 ms [9599, 10761] (n=15) |
| wan-47318526389/loss | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 20059 ms [18473, 21919] (n=10) |
| wan-47318526389/loss | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7426 ms [7292, 7649] (n=15) |
| wan-47318526389/loss | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19450 ms [18644, 21131] (n=10) |
| wan-47318526389/loss | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7659 ms [7334, 8403] (n=15) |
| wan-47318526389/loss | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47318526389/loss | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47318526389/loss | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19637 ms [19197, 20662] (n=10) |
| wan-47318526389/loss | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7414 ms [7256, 8231] (n=15) |
| wan-47318526389/none | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/none | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318526389/none | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318526389/none | drop-probes:30 | balanced | 15 | 14 | 14 | 0 | 1/15 = 6.7% [1.2, 29.8] | 0 | 0 | 4554 ms (n=1, too few for an interval) |
| wan-47318526389/none | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 33363 ms [32672, 34064] (n=10) |
| wan-47318526389/none | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 8787 ms [8666, 8986] (n=15) |
| wan-47318526389/none | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 17036 ms [16652, 17610] (n=10) |
| wan-47318526389/none | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6458 ms [6283, 6791] (n=15) |
| wan-47318526389/none | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 17232 ms [16472, 17482] (n=10) |
| wan-47318526389/none | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6505 ms [6424, 6611] (n=15) |
| wan-47318526389/none | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47318526389/none | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47318526389/none | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 17234 ms [17048, 17893] (n=10) |
| wan-47318526389/none | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6494 ms [6381, 6606] (n=15) |
| wan-47318655055/loss | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318655055/loss | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318655055/loss | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318655055/loss | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318655055/loss | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 29624 ms [21625, 38568] (n=10) |
| wan-47318655055/loss | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6504 ms [6169, 10881] (n=15) |
| wan-47318655055/loss | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14121 ms [9156, 20928] (n=10) |
| wan-47318655055/loss | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 8968 ms [4343, 10367] (n=15) |
| wan-47318655055/loss | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 13185 ms [8709, 24181] (n=10) |
| wan-47318655055/loss | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4302 ms [3933, 9201] (n=15) |
| wan-47318655055/loss | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47318655055/loss | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47318655055/loss | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12674 ms [8668, 18593] (n=10) |
| wan-47318655055/loss | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5153 ms [3780, 9267] (n=15) |
| wan-47318655055/none | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318655055/none | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318655055/none | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47318655055/none | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47318655055/none | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19924 ms [19507, 20361] (n=10) |
| wan-47318655055/none | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5232 ms [5086, 6052] (n=15) |
| wan-47318655055/none | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 7569 ms [6641, 8079] (n=10) |
| wan-47318655055/none | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2964 ms [2827, 3071] (n=15) |
| wan-47318655055/none | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 7810 ms [6956, 13055] (n=10) |
| wan-47318655055/none | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2973 ms [2908, 3188] (n=15) |
| wan-47318655055/none | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47318655055/none | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47318655055/none | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 7370 ms [6630, 8024] (n=10) |
| wan-47318655055/none | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2937 ms [2397, 3065] (n=15) |
| wan-47324211903/congest | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/congest | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/congest | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/congest | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/congest | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 30326 ms [27919, 31987] (n=10) |
| wan-47324211903/congest | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7900 ms [7677, 9227] (n=15) |
| wan-47324211903/congest | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12986 ms [11505, 14703] (n=10) |
| wan-47324211903/congest | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5341 ms [5098, 6110] (n=15) |
| wan-47324211903/congest | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12688 ms [12015, 15068] (n=10) |
| wan-47324211903/congest | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5475 ms [5038, 6065] (n=15) |
| wan-47324211903/congest | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47324211903/congest | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47324211903/congest | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12856 ms [11801, 14582] (n=10) |
| wan-47324211903/congest | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5442 ms [4842, 5807] (n=15) |
| wan-47324211903/jitter | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/jitter | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/jitter | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/jitter | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/jitter | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 22387 ms [21409, 24461] (n=10) |
| wan-47324211903/jitter | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7062 ms [6580, 7558] (n=15) |
| wan-47324211903/jitter | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 9622 ms [8767, 12252] (n=10) |
| wan-47324211903/jitter | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4466 ms [4347, 5479] (n=15) |
| wan-47324211903/jitter | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 9368 ms [8727, 10898] (n=10) |
| wan-47324211903/jitter | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4629 ms [4406, 4865] (n=15) |
| wan-47324211903/jitter | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47324211903/jitter | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47324211903/jitter | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 10186 ms [9382, 11725] (n=10) |
| wan-47324211903/jitter | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5004 ms [4231, 6267] (n=15) |
| wan-47324211903/loss | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/loss | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/loss | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/loss | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/loss | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 30414 ms [22271, 32481] (n=10) |
| wan-47324211903/loss | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6608 ms [5982, 10694] (n=15) |
| wan-47324211903/loss | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14875 ms [8380, 19341] (n=10) |
| wan-47324211903/loss | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4346 ms [3890, 8767] (n=15) |
| wan-47324211903/loss | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14224 ms [9397, 20095] (n=10) |
| wan-47324211903/loss | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4052 ms [3752, 4328] (n=15) |
| wan-47324211903/loss | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47324211903/loss | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47324211903/loss | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14757 ms [8715, 22055] (n=10) |
| wan-47324211903/loss | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3970 ms [3670, 8820] (n=15) |
| wan-47324211903/none | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/none | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/none | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| wan-47324211903/none | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| wan-47324211903/none | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 23114 ms [22840, 23519] (n=10) |
| wan-47324211903/none | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5903 ms [5585, 6131] (n=15) |
| wan-47324211903/none | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 11063 ms [10843, 12174] (n=10) |
| wan-47324211903/none | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3866 ms [3746, 4040] (n=15) |
| wan-47324211903/none | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 10978 ms [10759, 11198] (n=10) |
| wan-47324211903/none | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3839 ms [3707, 4062] (n=15) |
| wan-47324211903/none | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| wan-47324211903/none | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| wan-47324211903/none | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 10894 ms [9968, 12262] (n=10) |
| wan-47324211903/none | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 3767 ms [3633, 3993] (n=15) |

Pooled over rounds:

| mode | policy | n | reached | withheld | time to verdict (withheld) |
|---|---|---|---|---|---|
| delay:200 | balanced | 180 | 180 | 0/180 = 0.0% [0.0, 2.1] | n/a |
| delay:200 | paranoid | 120 | 120 | 0/120 = 0.0% [0.0, 3.1] | n/a |
| drop-probes:30 | balanced | 180 | 178 | 2/180 = 1.1% [0.3, 4.0] | 5179 ms (n=2, too few for an interval) |
| drop-probes:30 | paranoid | 120 | 120 | 0/120 = 0.0% [0.0, 3.1] | n/a |
| duplicate-reply | balanced | 180 | 0 | 180/180 = 100.0% [97.9, 100.0] | 8272 ms [7807, 8898] (n=180) |
| duplicate-reply | paranoid | 120 | 0 | 120/120 = 100.0% [96.9, 100.0] | 31476 ms [30230, 33269] (n=120) |
| forge-reply | balanced | 180 | 0 | 180/180 = 100.0% [97.9, 100.0] | 6092 ms [5335, 6791] (n=180) |
| forge-reply | paranoid | 120 | 0 | 120/120 = 100.0% [96.9, 100.0] | 14300 ms [13003, 17309] (n=120) |
| replay-probe-reply | balanced | 180 | 0 | 180/180 = 100.0% [97.9, 100.0] | 5468 ms [5044, 6440] (n=180) |
| replay-probe-reply | paranoid | 120 | 0 | 120/120 = 100.0% [96.9, 100.0] | 14404 ms [12977, 17327] (n=120) |
| tamper-payload | balanced | 180 | 0 | 0/180 = 0.0% [0.0, 2.1] | n/a |
| tamper-payload | paranoid | 120 | 0 | 0/120 = 0.0% [0.0, 3.1] | n/a |
| tamper-probe | balanced | 180 | 0 | 180/180 = 100.0% [97.9, 100.0] | 6118 ms [5342, 6606] (n=180) |
| tamper-probe | paranoid | 120 | 0 | 120/120 = 100.0% [96.9, 100.0] | 14420 ms [13083, 17244] (n=120) |

## Canary: snooping relay and honest sends

`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.

| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |
|---|---|---|---|---|---|---|---|
| wan-47313257032/congest | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47313257032/congest | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47313257032/congest | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47313257032/jitter | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47313257032/jitter | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47313257032/jitter | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47318526389/congest | snoop-bait paranoid | 12 | 6/12 = 50.0% [25.4, 74.6] | 6/12 = 50.0% [25.4, 74.6] | 6/12 = 50.0% [25.4, 74.6] | 6 / 0 | n/a |
| wan-47318526389/congest | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318526389/congest | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47318526389/jitter | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318526389/jitter | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318526389/jitter | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47318526389/loss | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318526389/loss | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318526389/loss | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47318655055/loss | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318655055/loss | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318655055/loss | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47318655055/none | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47318655055/none | snoop-bait:3000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 704 ms [588, 808] (n=12) |
| wan-47318655055/none | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47324211903/congest | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47324211903/congest | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 1032 ms [709, 1585] (n=12) |
| wan-47324211903/congest | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47324211903/jitter | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47324211903/jitter | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 824 ms [566, 1453] (n=12) |
| wan-47324211903/jitter | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47324211903/loss | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47324211903/loss | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 758 ms [622, 1300] (n=12) |
| wan-47324211903/loss | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| wan-47324211903/none | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| wan-47324211903/none | snoop-bait:30000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 530 ms [277, 616] (n=12) |
| wan-47324211903/none | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |

Pooled over rounds:

| cell | n | seen before release | seen at all | delivered although seen before release | detection time (late) |
|---|---|---|---|---|---|
| snoop-bait | 132 | 126/132 = 95.5% [90.4, 97.9] | 126/132 = 95.5% [90.4, 97.9] | 126/132 = 95.5% [90.4, 97.9] | n/a |
| snoop-bait:3000 | 84 | 72/84 = 85.7% [76.7, 91.6] | 84/84 = 100.0% [95.6, 100.0] | 72/84 = 85.7% [76.7, 91.6] | 704 ms [588, 808] (n=12) |
| snoop-bait:30000 | 48 | 0/48 = 0.0% [0.0, 7.4] | 48/48 = 100.0% [92.6, 100.0] | 0/48 = 0.0% [0.0, 7.4] | 758 ms [638, 850] (n=48) |
| transparent | 165 | 0/165 = 0.0% [0.0, 2.3] | 0/165 = 0.0% [0.0, 2.3] | 0/165 = 0.0% [0.0, 2.3] | n/a |

Touches recorded per round (fetch failures in brackets): wan-47313257032/congest: 142 (0), wan-47313257032/jitter: 143 (0), wan-47318526389/congest: 108 (0), wan-47318526389/jitter: 144 (0), wan-47318526389/loss: 144 (0), wan-47318526389/none: 0 (0), wan-47318655055/loss: 142 (0), wan-47318655055/none: 107 (0), wan-47324211903/congest: 106 (0), wan-47324211903/jitter: 106 (0), wan-47324211903/loss: 108 (0), wan-47324211903/none: 105 (0)

## Route change

Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends made to the old address until the new one was published.

**wan-47313257032/congest** tunnel events:
```
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:10:44Z 1796379044644 start kind=cloudflare addr=rings-disabled-spread-replaced.trycloudflare.com
2026-12-04T10:25:51Z 1796379951214 stop tunnel 1
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:26:04Z 1796379964662 start kind=cloudflare addr=favorites-harris-movements-lexington.trycloudflare.com
```

**wan-47313257032/jitter** tunnel events:
```
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:10:40Z 1796379040816 start kind=cloudflare addr=works-deemed-roulette-warrant.trycloudflare.com
2026-12-04T10:31:32Z 1796380292700 stop tunnel 1
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:31:46Z 1796380306740 start kind=cloudflare addr=motherboard-club-extent-moreover.trycloudflare.com
```

**wan-47318526389/congest** tunnel events:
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

**wan-47318526389/jitter** tunnel events:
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

**wan-47318526389/loss** tunnel events:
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

**wan-47318526389/none** tunnel events:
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

**wan-47318655055/loss** tunnel events:
```
2026-12-04T10:44:46Z 1796381086758 start kind=pinggy try=1 addr=sgmjw-172-206-95-60.run.pinggy-free.link:37717 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:00:43Z 1796382043609 stop tunnel 1
2026-12-04T11:00:50Z 1796382050648 start kind=pinggy try=1 addr=shdha-172-206-95-60.run.pinggy-free.link:35175 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**wan-47318655055/none** tunnel events:
```
2026-12-04T10:44:47Z 1796381087326 start kind=pinggy try=1 addr=lpvib-20-169-101-195.run.pinggy-free.link:44229 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T10:54:07Z 1796381647224 stop tunnel 1
2026-12-04T10:54:14Z 1796381654264 start kind=pinggy try=1 addr=oedve-20-169-101-195.run.pinggy-free.link:36589 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**wan-47324211903/congest** tunnel events:
```
2026-12-04T11:20:37Z 1796383237121 start kind=pinggy try=1 addr=hjucj-52-156-141-252.run.pinggy-free.link:45323 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:36:03Z 1796384163926 stop tunnel 1
2026-12-04T11:36:10Z 1796384170974 start kind=pinggy try=1 addr=ovjvo-52-156-141-252.run.pinggy-free.link:35859 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**wan-47324211903/jitter** tunnel events:
```
2026-12-04T11:20:29Z 1796383229749 start kind=pinggy try=1 addr=fkorj-4-249-23-187.run.pinggy-free.link:43265 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:33:12Z 1796383992446 stop tunnel 1
2026-12-04T11:33:19Z 1796383999485 start kind=pinggy try=1 addr=qazwu-4-249-23-187.run.pinggy-free.link:43031 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**wan-47324211903/loss** tunnel events:
```
2026-12-04T11:20:46Z 1796383246288 start kind=pinggy try=1 addr=dljti-3-41-210-75.run.pinggy-free.link:44955 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:36:35Z 1796384195704 stop tunnel 1
2026-12-04T11:36:41Z 1796384201731 start kind=pinggy try=1 addr=mkgkk-3-41-210-75.run.pinggy-free.link:40517 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**wan-47324211903/none** tunnel events:
```
2026-12-04T11:20:33Z 1796383233116 start kind=pinggy try=1 addr=abjmn-135-119-236-48.run.pinggy-free.link:43089 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:32:35Z 1796383955551 stop tunnel 1
2026-12-04T11:32:42Z 1796383962597 start kind=pinggy try=1 addr=isqji-135-119-236-48.run.pinggy-free.link:46337 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

## Environment

### wan-47313257032/congest

Sender:
```
role=sender profile=congest date_utc=2026-12-04T10:10:48Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='rate 2mbit'
qdisc netem 8001: root refcnt 65 limit 1000 rate 2Mbit seed 3280180851920546678
qdisc clsact ffff: parent ffff:fff1 
  "city": "Chicago",
  "region": "Illinois",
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
role=receiver profile=congest date_utc=2026-12-04T10:10:23Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Boydton",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=cloudflare addr=rings-disabled-spread-replaced.trycloudflare.com
tunnel2 kind=cloudflare addr=favorites-harris-movements-lexington.trycloudflare.com
```
Canary service:
```
role=canary profile=congest date_utc=2026-12-04T10:10:26Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Dulles Town Center",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=cloudflare addr=thermal-considering-copied-entries.trycloudflare.com
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 5.7 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.1 0.2 0.1 0.1 0.1 0.1 0.2
phase2 connect_ms 5.4 0.2 0.2 0.1 0.2 0.2 0.2 0.2 0.1 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.1
```

### wan-47313257032/jitter

Sender:
```
role=sender profile=jitter date_utc=2026-12-04T10:10:47Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='delay 15ms 10ms'
qdisc netem 8001: root refcnt 65 limit 1000 delay 15ms  10ms seed 10647677890093238045
qdisc clsact ffff: parent ffff:fff1 
  "city": "Dulles Town Center",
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
role=receiver profile=jitter date_utc=2026-12-04T10:10:19Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=cloudflare addr=works-deemed-roulette-warrant.trycloudflare.com
tunnel2 kind=cloudflare addr=motherboard-club-extent-moreover.trycloudflare.com
```
Canary service:
```
role=canary profile=jitter date_utc=2026-12-04T10:10:24Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=cloudflare addr=bingo-acknowledged-manga-perfectly.trycloudflare.com
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 4.8 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.1 0.2 0.2 0.2 0.2 0.2 0.2 0.2
phase2 connect_ms 5.1 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2 0.2
```

### wan-47318526389/congest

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

### wan-47318526389/jitter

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

### wan-47318526389/loss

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

### wan-47318526389/none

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

### wan-47318655055/loss

Sender:
```
role=sender profile=loss date_utc=2026-12-04T10:44:50Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
rustc=rustc 1.97.0 (2d8144b78 2026-07-07)
egress=eth0 netem='loss 1%'
qdisc netem 8001: root refcnt 65 limit 1000 loss 1% seed 11656731445118260819
qdisc clsact ffff: parent ffff:fff1 
  "city": "Dulles Town Center",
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
role=receiver profile=loss date_utc=2026-12-04T10:44:32Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Boydton",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=sgmjw-172-206-95-60.run.pinggy-free.link:37717
tunnel2 kind=pinggy addr=shdha-172-206-95-60.run.pinggy-free.link:35175
```
Canary service:
```
role=canary profile=loss date_utc=2026-12-04T10:44:28Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Dulles Town Center",
  "region": "Virginia",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=feyra-172-174-190-235.run.pinggy-free.link:44161
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 60.6 42.4 56.2 42.1 57.7 63.6 37.7 75.1 61.9 37.6 37.9 74.6 37.1 121.5 42.9 37.7 37.4 37.8 45.2 37.8
phase2 connect_ms 100.1 57.2 57.5 57.6 57.4 57.3 57.1 57.1 57.4 57.6 57.3 60.7 57.6 57.7 57.8 57.2 57.8 57.6 57.3 57.5
```

### wan-47318655055/none

Sender:
```
role=sender profile=none date_utc=2026-12-04T10:44:56Z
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
role=receiver profile=none date_utc=2026-12-04T10:44:32Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Phoenix",
  "region": "Arizona",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
tunnel1 kind=pinggy addr=lpvib-20-169-101-195.run.pinggy-free.link:44229
tunnel2 kind=pinggy addr=oedve-20-169-101-195.run.pinggy-free.link:36589
```
Canary service:
```
role=canary profile=none date_utc=2026-12-04T10:44:27Z
Linux runnervm5g69j 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux
pathguard 0.1.0
  "city": "Des Moines",
  "region": "Iowa",
  "country": "US",
  "org": "AS8075 Microsoft Corporation",
kind=pinggy addr=ydoxf-135-119-23-156.run.pinggy-free.link:37427
```
TCP connect times to the receiver's tunnel (ms):
```
phase1 connect_ms 46.0 41.0 60.4 55.7 41.4 69.4 30.6 31.4 30.5 45.6 44.2 33.4 30.2 35.3 30.6 30.9 55.2 30.9 32.5 30.6
phase2 connect_ms 318.3 65.7 35.7 34.7 32.6 56.1 41.7 38.8 50.1 60.9 53.7 32.1 31.0 33.8 32.7 32.9 30.5 32.2 32.6 33.6
```

### wan-47324211903/congest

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

### wan-47324211903/jitter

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

### wan-47324211903/loss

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

### wan-47324211903/none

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

