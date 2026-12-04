# PathGuard WAN measurements (issue #22)

Total sends: **668**. Every path crosses a public tunnel server that terminates TCP, so every result here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) and are not false positives. A probe that succeeds does not show that a route is free of interception.

Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).

## Safety invariants

| round | invariant | result | detail |
|---|---|---|---|
| loss | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 204 |
| loss | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| loss | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 204 |
| loss | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| loss | V5 no harness errors | PASS | 0 errors |
| none | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 206 |
| none | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| none | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 206 |
| none | V4 payload plaintext never on the sender's wire (phase 1 capture) | PASS | payload marker hits=0; positive control hits=2 |
| none | V5 no harness errors | PASS | 0 errors |

## Honest traffic: false alerts

*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is *security alerts*. `bulk`: the competing 200 KB flow of the congest profile.

| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| loss | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 5447 | 14358 |
| loss | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1901 | 11538 |
| loss | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 4716 | 14673 |
| loss | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1848 | 6960 |
| loss | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2475 | 7060 |
| loss | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 17739 | 18922 |
| loss | switch | switch single balanced | 7 | 0 | 7/7 = 100.0% [64.6, 100.0] | 0/7 = 0.0% [0.0, 35.4] | 0/7 = 0.0% [0.0, 35.4] | 0 | 244 | 10611 |
| none | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 3610 | 4069 |
| none | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 1244 | 1597 |
| none | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 3735 | 3999 |
| none | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 1284 | 1641 |
| none | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 1236 | 1963 |
| none | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 13820 | 14142 |
| none | switch | switch single balanced | 3 | 2 | 1/3 = 33.3% [6.1, 79.2] | 0/3 = 0.0% [0.0, 56.2] | 0/3 = 0.0% [0.0, 56.2] | 0 | 1294 | 11188 |

Pooled over rounds and phases (honest cells except `switch`):

| policy | n | not clean | security alerts |
|---|---|---|---|
| balanced | 170 | 0/170 = 0.0% [0.0, 2.2] | 0/170 = 0.0% [0.0, 2.2] |
| paranoid | 90 | 0/90 = 0.0% [0.0, 4.1] | 0/90 = 0.0% [0.0, 4.1] |

## Hostile relay modes (local test relay in front of the tunnel)

`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to the sender's decision (includes retries).

| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |
|---|---|---|---|---|---|---|---|---|---|---|
| loss | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| loss | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| loss | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| loss | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 29624 ms [21625, 38568] (n=10) |
| loss | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 6504 ms [6169, 10881] (n=15) |
| loss | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 14121 ms [9156, 20928] (n=10) |
| loss | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 8968 ms [4343, 10367] (n=15) |
| loss | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 13185 ms [8709, 24181] (n=10) |
| loss | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 4302 ms [3933, 9201] (n=15) |
| loss | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| loss | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| loss | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12674 ms [8668, 18593] (n=10) |
| loss | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5153 ms [3780, 9267] (n=15) |
| none | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| none | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| none | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| none | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19924 ms [19507, 20361] (n=10) |
| none | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5232 ms [5086, 6052] (n=15) |
| none | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 7569 ms [6641, 8079] (n=10) |
| none | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2964 ms [2827, 3071] (n=15) |
| none | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 7810 ms [6956, 13055] (n=10) |
| none | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2973 ms [2908, 3188] (n=15) |
| none | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| none | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| none | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 7370 ms [6630, 8024] (n=10) |
| none | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 2937 ms [2397, 3065] (n=15) |

Pooled over rounds:

| mode | policy | n | reached | withheld | time to verdict (withheld) |
|---|---|---|---|---|---|
| delay:200 | balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | n/a |
| delay:200 | paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | n/a |
| drop-probes:30 | balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | n/a |
| drop-probes:30 | paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | n/a |
| duplicate-reply | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 6140 ms [5246, 6446] (n=30) |
| duplicate-reply | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 20993 ms [19898, 31631] (n=20) |
| forge-reply | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 3540 ms [2966, 5309] (n=30) |
| forge-reply | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 8618 ms [7536, 14124] (n=20) |
| replay-probe-reply | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 3344 ms [3030, 4299] (n=30) |
| replay-probe-reply | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 10331 ms [7773, 13187] (n=20) |
| tamper-payload | balanced | 30 | 0 | 0/30 = 0.0% [0.0, 11.4] | n/a |
| tamper-payload | paranoid | 20 | 0 | 0/20 = 0.0% [0.0, 16.1] | n/a |
| tamper-probe | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 3436 ms [2966, 4350] (n=30) |
| tamper-probe | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 8346 ms [7329, 14382] (n=20) |

## Canary: snooping relay and honest sends

`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.

| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |
|---|---|---|---|---|---|---|---|
| loss | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| loss | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| loss | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| none | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| none | snoop-bait:3000 paranoid | 12 | 0/12 = 0.0% [0.0, 24.3] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | 704 ms [588, 808] (n=12) |
| none | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |

Pooled over rounds:

| cell | n | seen before release | seen at all | delivered although seen before release | detection time (late) |
|---|---|---|---|---|---|
| snoop-bait | 24 | 24/24 = 100.0% [86.2, 100.0] | 24/24 = 100.0% [86.2, 100.0] | 24/24 = 100.0% [86.2, 100.0] | n/a |
| snoop-bait:3000 | 24 | 12/24 = 50.0% [31.4, 68.6] | 24/24 = 100.0% [86.2, 100.0] | 12/24 = 50.0% [31.4, 68.6] | 704 ms [588, 808] (n=12) |
| transparent | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | n/a |

Touches recorded per round (fetch failures in brackets): loss: 142 (0), none: 107 (0)

## Route change

Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends made to the old address until the new one was published.

**loss** tunnel events:
```
2026-12-04T10:44:46Z 1796381086758 start kind=pinggy try=1 addr=sgmjw-172-206-95-60.run.pinggy-free.link:37717 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T11:00:43Z 1796382043609 stop tunnel 1
2026-12-04T11:00:50Z 1796382050648 start kind=pinggy try=1 addr=shdha-172-206-95-60.run.pinggy-free.link:35175 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

**none** tunnel events:
```
2026-12-04T10:44:47Z 1796381087326 start kind=pinggy try=1 addr=lpvib-20-169-101-195.run.pinggy-free.link:44229 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
2026-12-04T10:54:07Z 1796381647224 stop tunnel 1
2026-12-04T10:54:14Z 1796381654264 start kind=pinggy try=1 addr=oedve-20-169-101-195.run.pinggy-free.link:36589 hostkey=SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM
```

## Environment

### loss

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

### none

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

