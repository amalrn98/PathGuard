#!/usr/bin/env python3
"""On/off UDP cross traffic for the independence study. usage: xtraffic.py HOST PORT SEED SECS
Bursts of random length and rate (5 to 11 Mbit/s) separated by random idle periods, so a bottleneck set
near 8 Mbit/s builds and drains a queue at random times. Test tool."""
import random, socket, sys, time
host, port, seed, secs = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4])
rng = random.Random(seed)
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
pkt = b"x" * 1200
end = time.monotonic() + secs
while time.monotonic() < end:
    on = rng.uniform(0.3, 1.5); rate = rng.uniform(5e6, 11e6); gap = len(pkt) * 8 / rate
    t_end = min(end, time.monotonic() + on); nxt = time.monotonic()
    while time.monotonic() < t_end:
        try: s.sendto(pkt, (host, port))
        except OSError: pass
        nxt += gap
        d = nxt - time.monotonic()
        if d > 0: time.sleep(d)
    time.sleep(rng.uniform(0.3, 2.0))
