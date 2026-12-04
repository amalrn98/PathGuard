## Distinct request and reply frame sizes per message type

An observer sees the tag byte and the frame size of every message. Sizes include the 4-byte frame prefix.

| Policy | Padding | Message | Distinct request sizes | Distinct reply sizes |
|---|---|---|---|---|
| balanced | off | close | 53 | 53 |
| balanced | off | hello | 6636 | 6499 |
| balanced | off | payload | 9 values, 50 to 262194 | 61 |
| balanced | off | probe | 141 | 77 |
| balanced | on | close | 53 | 53 |
| balanced | on | hello | 6636 | 6499 |
| balanced | on | payload | 306, 1074, 16434, 65586, 262194 | 61 |
| balanced | on | probe | 141 | 77 |
| baseline | off | close | 53 | 53 |
| baseline | off | hello | 6636 | 6499 |
| baseline | off | payload | 9 values, 50 to 262194 | 61 |
| baseline | on | close | 53 | 53 |
| baseline | on | hello | 6636 | 6499 |
| baseline | on | payload | 306, 1074, 16434, 65586, 262194 | 61 |

## Payload size: exact length against bucket, bandwidth and latency

Wire bytes are one send (hello, probes, payload, close; both directions). Latency is the median whole
send over all repetitions, on loopback: CPU cost, not network time.

| Policy | Payload bytes | Ciphertext off | Ciphertext on | Wire bytes off | Wire bytes on | Bandwidth overhead | Median ms off | Median ms on |
|---|---|---|---|---|---|---|---|---|
| balanced | 0 | 17 | 273 | 14006 | 14262 | +1.8% | 3.10 | 3.37 |
| balanced | 100 | 117 | 273 | 14106 | 14262 | +1.1% | 3.10 | 3.20 |
| balanced | 255 | 272 | 273 | 14261 | 14262 | +0.0% | 3.06 | 3.23 |
| balanced | 1000 | 1017 | 1041 | 15006 | 15030 | +0.2% | 3.19 | 3.16 |
| balanced | 4097 | 4114 | 16401 | 18103 | 30390 | +67.9% | 3.18 | 3.53 |
| balanced | 20000 | 20017 | 65553 | 34006 | 79542 | +133.9% | 3.21 | 3.58 |
| balanced | 65536 | 65553 | 65553 | 79542 | 79542 | +0.0% | 3.44 | 3.36 |
| balanced | 100000 | 100017 | 262161 | 114006 | 276150 | +142.2% | 3.78 | 4.93 |
| balanced | 262144 | 262161 | 262161 | 276150 | 276150 | +0.0% | 5.11 | 4.78 |
| baseline | 0 | 17 | 273 | 13352 | 13608 | +1.9% | 2.77 | 3.00 |
| baseline | 100 | 117 | 273 | 13452 | 13608 | +1.2% | 2.75 | 2.79 |
| baseline | 255 | 272 | 273 | 13607 | 13608 | +0.0% | 3.25 | 2.42 |
| baseline | 1000 | 1017 | 1041 | 14352 | 14376 | +0.2% | 3.11 | 2.98 |
| baseline | 4097 | 4114 | 16401 | 17449 | 29736 | +70.4% | 2.67 | 2.88 |
| baseline | 20000 | 20017 | 65553 | 33352 | 78888 | +136.5% | 3.03 | 3.04 |
| baseline | 65536 | 65553 | 65553 | 78888 | 78888 | +0.0% | 3.40 | 3.25 |
| baseline | 100000 | 100017 | 262161 | 113352 | 275496 | +143.0% | 3.66 | 4.62 |
| baseline | 262144 | 262161 | 262161 | 275496 | 275496 | +0.0% | 4.65 | 4.57 |

Sends not delivered: 0 of 1800.

## Timing an observer sees (balanced, all sizes and padding settings pooled)

Start of each message relative to the start of the send, median over repetitions, in ms.

| Message index | Message | Median start ms | Median rtt ms |
|---|---|---|---|
| 0 | hello | 0.80 | 1.23 |
| 1 | probe | 2.62 | 0.07 |
| 2 | probe | 2.75 | 0.06 |
| 3 | probe | 2.85 | 0.06 |
| 4 | payload | 3.09 | 0.09 |
| 5 | close | 3.41 | 0.06 |
