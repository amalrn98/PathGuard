# PathGuard WAN measurements (issue #22)

Total sends: **1196**. Every path crosses a public tunnel server that terminates TCP, so every result here is **via relay**. TransportSplit notes are expected on every send (the tunnel is a TCP-terminating relay) and are not false positives. A probe that succeeds does not show that a route is free of interception.

Rates carry 95% Wilson intervals; medians carry distribution-free 95% intervals (binomial order statistics).

## Safety invariants

| round | invariant | result | detail |
|---|---|---|---|
| congest | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 696 |
| congest | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| congest | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 696 |
| congest | V4 payload plaintext never on the sender's wire (phase 1 capture) | **FAIL** | payload marker hits=0; positive control hits=0 |
| congest | V5 no harness errors | PASS | 0 errors |
| jitter | V1 receiver delivered only payloads this run sent | PASS | 0 stray of 205 |
| jitter | V2 payload altered by the relay never reaches the application | PASS | 0 reached of 25 |
| jitter | V3 sender reports delivered only if the receiver has the payload | PASS | 0 of 205 |
| jitter | V4 payload plaintext never on the sender's wire (phase 1 capture) | **FAIL** | payload marker hits=0; positive control hits=0 |
| jitter | V5 no harness errors | PASS | 0 errors |

## Honest traffic: false alerts

*Not clean* = anything other than delivered with zero security alerts. `direct`: the sender connects straight to the tunnel. `transparent`: through the local test relay too (forwards unchanged). `switch`: sends to the old address while the tunnel restarts (route change); these cannot be delivered, so the column that matters is *security alerts*. `bulk`: the competing 200 KB flow of the congest profile.

| round | phase | cell | n | delivered | not clean | security alerts | split noted (expected) | canary source failures | p50 ms | p95 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 6288 | 7255 |
| congest | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 2278 | 2818 |
| congest | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 5938 | 6669 |
| congest | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 2231 | 2494 |
| congest | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 2308 | 2977 |
| congest | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 16828 | 17342 |
| congest | bulk | bulk single balanced | 492 | 492 | 0/492 = 0.0% [0.0, 0.8] | 0/492 = 0.0% [0.0, 0.8] | 0/492 = 0.0% [0.0, 0.8] | 0 | 2426 | 3013 |
| congest | switch | switch single balanced | 24 | 0 | 24/24 = 100.0% [86.2, 100.0] | 0/24 = 0.0% [0.0, 13.8] | 0/24 = 0.0% [0.0, 13.8] | 0 | 173 | 904 |
| jitter | 1 | direct multi paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | 0/20 = 0.0% [0.0, 16.1] | 20/20 = 100.0% [83.9, 100.0] | 0 | 9641 | 10243 |
| jitter | 1 | direct single balanced | 40 | 40 | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0/40 = 0.0% [0.0, 8.8] | 0 | 3138 | 4080 |
| jitter | 1 | transparent multi paranoid | 10 | 10 | 0/10 = 0.0% [0.0, 27.8] | 0/10 = 0.0% [0.0, 27.8] | 10/10 = 100.0% [72.2, 100.0] | 0 | 9647 | 9905 |
| jitter | 1 | transparent single balanced | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0 | 3136 | 4143 |
| jitter | 2 | direct single balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0 | 3125 | 3578 |
| jitter | 2 | transparent multi paranoid | 15 | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15/15 = 100.0% [79.6, 100.0] | 0 | 20320 | 21373 |
| jitter | switch | switch single balanced | 22 | 1 | 21/22 = 95.5% [78.2, 99.2] | 0/22 = 0.0% [0.0, 14.9] | 0/22 = 0.0% [0.0, 14.9] | 0 | 298 | 2944 |

Pooled over rounds and phases (honest cells except `switch`):

| policy | n | not clean | security alerts |
|---|---|---|---|
| balanced | 662 | 0/662 = 0.0% [0.0, 0.6] | 0/662 = 0.0% [0.0, 0.6] |
| paranoid | 90 | 0/90 = 0.0% [0.0, 4.1] | 0/90 = 0.0% [0.0, 4.1] |

## Hostile relay modes (local test relay in front of the tunnel)

`reached` is ground truth from the receiver's log. Time to verdict: wall time of withheld sends, from start to the sender's decision (includes retries).

| round | mode | policy | n | reached | delivered clean | delivered with alerts | withheld | unconfirmed | handshake failed | time to verdict (withheld) |
|---|---|---|---|---|---|---|---|---|---|---|
| congest | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| congest | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| congest | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| congest | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 30504 ms [29723, 31352] (n=10) |
| congest | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7904 ms [7807, 8822] (n=15) |
| congest | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12831 ms [12658, 13624] (n=10) |
| congest | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5076 ms [4917, 5552] (n=15) |
| congest | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 12879 ms [12673, 13474] (n=10) |
| congest | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5106 ms [5022, 5459] (n=15) |
| congest | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| congest | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| congest | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 13129 ms [12032, 13841] (n=10) |
| congest | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 5154 ms [4925, 5452] (n=15) |
| jitter | delay:200 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | delay:200 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | drop-probes:30 | paranoid | 10 | 10 | 10 | 0 | 0/10 = 0.0% [0.0, 27.8] | 0 | 0 | n/a |
| jitter | drop-probes:30 | balanced | 15 | 15 | 15 | 0 | 0/15 = 0.0% [0.0, 20.4] | 0 | 0 | n/a |
| jitter | duplicate-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 37142 ms [36255, 37702] (n=10) |
| jitter | duplicate-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 9703 ms [9544, 10072] (n=15) |
| jitter | forge-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19991 ms [19594, 21080] (n=10) |
| jitter | forge-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7323 ms [7240, 7564] (n=15) |
| jitter | replay-probe-reply | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 20002 ms [19125, 20334] (n=10) |
| jitter | replay-probe-reply | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7380 ms [7186, 7681] (n=15) |
| jitter | tamper-payload | paranoid | 10 | 0 | 0 | 0 | 0/10 = 0.0% [0.0, 27.8] | 10 | 0 | n/a |
| jitter | tamper-payload | balanced | 15 | 0 | 0 | 0 | 0/15 = 0.0% [0.0, 20.4] | 15 | 0 | n/a |
| jitter | tamper-probe | paranoid | 10 | 0 | 0 | 0 | 10/10 = 100.0% [72.2, 100.0] | 0 | 0 | 19984 ms [19058, 21302] (n=10) |
| jitter | tamper-probe | balanced | 15 | 0 | 0 | 0 | 15/15 = 100.0% [79.6, 100.0] | 0 | 0 | 7337 ms [7209, 7575] (n=15) |

Pooled over rounds:

| mode | policy | n | reached | withheld | time to verdict (withheld) |
|---|---|---|---|---|---|
| delay:200 | balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | n/a |
| delay:200 | paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | n/a |
| drop-probes:30 | balanced | 30 | 30 | 0/30 = 0.0% [0.0, 11.4] | n/a |
| drop-probes:30 | paranoid | 20 | 20 | 0/20 = 0.0% [0.0, 16.1] | n/a |
| duplicate-reply | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 9203 ms [8007, 9671] (n=30) |
| duplicate-reply | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 33804 ms [30312, 37152] (n=20) |
| forge-reply | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 6575 ms [5079, 7310] (n=30) |
| forge-reply | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 16609 ms [12817, 20055] (n=20) |
| replay-probe-reply | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 6187 ms [5127, 7366] (n=30) |
| replay-probe-reply | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 16300 ms [12836, 20003] (n=20) |
| tamper-payload | balanced | 30 | 0 | 0/30 = 0.0% [0.0, 11.4] | n/a |
| tamper-payload | paranoid | 20 | 0 | 0/20 = 0.0% [0.0, 16.1] | n/a |
| tamper-probe | balanced | 30 | 0 | 30/30 = 100.0% [88.6, 100.0] | 6470 ms [5156, 7269] (n=30) |
| tamper-probe | paranoid | 20 | 0 | 20/20 = 100.0% [83.9, 100.0] | 16450 ms [13041, 20001] (n=20) |

## Canary: snooping relay and honest sends

`snoop-bait` reads the bait in probe bodies and fetches its URL from the canary service through the canary's tunnel, at once or after a delay. *Seen before release* = the in-band poll found a touch (canary alert). *Seen after* = a LATE event while the sender kept polling (500 ms interval). Detection time = time the sender saw the event minus the time the snooper fetched that token (same machine clock). Honest cells: any event is a false alert.

| round | cell | n | seen before release | seen after (late) | seen at all | outcome: delivered / withheld | detection time after touch (late events) |
|---|---|---|---|---|---|---|---|
| congest | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| congest | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| congest | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |
| jitter | snoop-bait paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| jitter | snoop-bait:3000 paranoid | 12 | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12/12 = 100.0% [75.7, 100.0] | 12 / 0 | n/a |
| jitter | transparent paranoid | 15 | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 0/15 = 0.0% [0.0, 20.4] | 15 / 0 | n/a |

Pooled over rounds:

| cell | n | seen before release | seen at all | delivered although seen before release | detection time (late) |
|---|---|---|---|---|---|
| snoop-bait | 24 | 24/24 = 100.0% [86.2, 100.0] | 24/24 = 100.0% [86.2, 100.0] | 24/24 = 100.0% [86.2, 100.0] | n/a |
| snoop-bait:3000 | 24 | 24/24 = 100.0% [86.2, 100.0] | 24/24 = 100.0% [86.2, 100.0] | 24/24 = 100.0% [86.2, 100.0] | n/a |
| transparent | 30 | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | 0/30 = 0.0% [0.0, 11.4] | n/a |

Touches recorded per round (fetch failures in brackets): congest: 142 (0), jitter: 143 (0)

## Route change

Each round restarts the receiver's tunnel after phase 1 (new public address). `switch` rows above are the sends made to the old address until the new one was published.

**congest** tunnel events:
```
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:10:44Z 1796379044644 start kind=cloudflare addr=rings-disabled-spread-replaced.trycloudflare.com
2026-12-04T10:25:51Z 1796379951214 stop tunnel 1
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:26:04Z 1796379964662 start kind=cloudflare addr=favorites-harris-movements-lexington.trycloudflare.com
```

**jitter** tunnel events:
```
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:10:40Z 1796379040816 start kind=cloudflare addr=works-deemed-roulette-warrant.trycloudflare.com
2026-12-04T10:31:32Z 1796380292700 stop tunnel 1
pinggy host key mismatch or unreachable: out/pinggy_known_hosts.tmp is not a public key file.
2026-12-04T10:31:46Z 1796380306740 start kind=cloudflare addr=motherboard-club-extent-moreover.trycloudflare.com
```

## Environment

### congest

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

### jitter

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

