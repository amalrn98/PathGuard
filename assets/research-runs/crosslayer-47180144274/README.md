# crosslayer-47180144274 (replicate without accept polling)

Run by hand on branch `fix/transport-split-noise` (commit cc23fa0, PR #37). The experiment scripts are unchanged; the
receiver and the test relay now use a blocking accept instead of polling every 2 ms.

Direct path (K) median gap at 0.5 ms jitter: 0.96, 0.63, 0.73 ms, against 1.25 to 1.33 ms (run 47125694776) and 1.11 to
1.18 ms (run 47136952637). The polling accounted for about 0.15 to 0.7 ms of K's gap, not the whole of it. K's p5 to p95
spread is unchanged (about 4.5 ms), and at 2 ms jitter the change is inside the noise.

The conclusions replicate a third time: the TCP-terminating relay (T) is detected with 5 probes in 5 of 6 conditions
(58% in the relay-near-receiver placement at 2 ms jitter); the relay that delays its SYN-ACKs (TA) in none.
