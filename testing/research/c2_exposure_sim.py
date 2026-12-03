#!/usr/bin/env python3
"""Monte Carlo check of the C2 exposure model (docs/research/06-c2-decoy-release.md).

A payload of m real units is mixed with d decoy units in uniformly random order and released in rounds of
r units. An adversary that reads plaintext acts on each unit it receives with probability a, in arrival
order, choosing units it cannot tell apart. Acting on a decoy trips a canary, which the sender sees after
a latency of L rounds; release stops then. Outputs: real units acted on before the stop (E), real units
released in total (R), and P(detected).
usage: c2_exposure_sim.py [TRIALS]"""
import random, sys

def trial(rng, m, d, r, a, L):
    units = [1]*m + [0]*d; rng.shuffle(units)
    acted_real = released_real = 0; trip_round = None; rnd = 0; i = 0
    while i < len(units):
        if trip_round is not None and rnd >= trip_round + L: break
        for u in units[i:i+r]:
            released_real += u
            if rng.random() < a:
                if u: acted_real += 1
                elif trip_round is None: trip_round = rnd
        i += r; rnd += 1
    return acted_real, released_real, trip_round is not None

def main():
    T = int(sys.argv[1]) if len(sys.argv) > 1 else 20000
    rng = random.Random(7); m = 100
    print("| decoy share q | act prob a | round size r | latency L | mean real acted on | model (1-q)/q bound* | mean real released | P(detected) |")
    print("|---|---|---|---|---|---|---|---|")
    for q in (0.05, 0.1, 0.25, 0.5):
        d = round(m*q/(1-q))
        for a in (1.0, 0.2):
            for r, L in ((10, 1), (1, 1), (10, 3)):
                res = [trial(rng, m, d, r, a, L) for _ in range(T)]
                E = sum(x[0] for x in res)/T; R = sum(x[1] for x in res)/T; P = sum(x[2] for x in res)/T
                print(f"| {q} | {a} | {r} | {L} | {E:.1f} | {(1-q)/q:.1f} | {R:.1f} | {P:.3f} |")
    print("\n*(1-q)/q is the expected number of real units acted on before the first decoy, for an adversary acting on every unit, ignoring round size and latency. Round size and latency add exposure on top.")

if __name__ == "__main__":
    main()
