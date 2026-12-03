#!/usr/bin/env bash
# Cross-layer study (Experiment 3): does a relay that terminates TCP leave a timing signal that the
# sender can see without any trusted baseline, and can the relay remove it?
#
# The sender measures two round trips on every connection: the TCP connect time (SYN to SYN-ACK, a
# transport-layer round trip to whichever host completes the handshake) and the application round trip
# (request frame to reply frame, end to end). A kernel IP forwarder does not terminate TCP, so both round
# trips cover the same path. A user-space relay terminates TCP, so the connect time covers only
# sender-to-relay. Prior art: Xue et al., NDSS 2025 (cross-layer RTTs, observer side); Benton and Bross
# 2013 (TLS handshake timing). See docs/research/08-cross-layer-study.md.
#
# Topology: pg-s --(a ms one way)-- pg-m --(b ms one way)-- pg-r, netem on all four egress queues.
# Cases per placement:
#   K   kernel IP forwarder at pg-m, sender connects to the receiver
#   T   PathGuard test relay at pg-m (transparent mode, terminates TCP), sender connects to the relay
#   TA  as T, plus the adversary delays its own SYN-ACKs towards the sender by the median gap it
#       measured in T, to make connect time look end to end
#
# usage: crosslayer_study.sh OUTDIR [SAMPLES_PER_BLOCK] [ROUNDS]
# env: PG (binary), JIT_MS (jitter per queue, default 0.5), PLACEMENTS ("a,b a,b ..." one-way ms)
set -euo pipefail
OUT=${1:?outdir}; BLOCK=${2:-50}; ROUNDS=${3:-6}
HERE=$(cd "$(dirname "$0")" && pwd)
PG=${PG:-$HERE/../../target/release/pathguard}
JIT=${JIT_MS:-0.5}
PLACEMENTS=${PLACEMENTS:-"1,8 4.5,4.5 8,1"}
mkdir -p "$OUT/samples"; OUT=$(cd "$OUT" && pwd)
PIDS=()
cleanup() {
  for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill "$p" 2>/dev/null || true; done
  for n in pg-s pg-m pg-r; do ip netns del "$n" 2>/dev/null || true; done
  rm -f "$OUT/receiver.key"
  if [ -n "${SUDO_UID:-}" ]; then chown -R "$SUDO_UID:${SUDO_GID:-$SUDO_UID}" "$OUT" 2>/dev/null || true; fi
}
trap cleanup EXIT

for n in pg-s pg-m pg-r; do ip netns add "$n"; ip netns exec "$n" ip link set lo up; done
link() { # nsA devA ipA nsB devB ipB
  ip link add "$2" type veth peer name "$5"
  ip link set "$2" netns "$1"; ip link set "$5" netns "$4"
  ip netns exec "$1" ip addr add "$3/24" dev "$2"; ip netns exec "$1" ip link set "$2" up
  ip netns exec "$4" ip addr add "$6/24" dev "$5"; ip netns exec "$4" ip link set "$5" up
}
link pg-s s0 10.30.1.1 pg-m m0 10.30.1.2
link pg-m m1 10.30.2.1 pg-r r0 10.30.2.2
ip netns exec pg-m sysctl -qw net.ipv4.ip_forward=1
ip netns exec pg-s ip route add 10.30.2.0/24 via 10.30.1.2
ip netns exec pg-r ip route add 10.30.1.0/24 via 10.30.2.1

nm() { # ns dev delay_ms : plain netem root
  ip netns exec "$1" tc qdisc del dev "$2" root 2>/dev/null || true
  ip netns exec "$1" tc qdisc add dev "$2" root netem delay "${3}ms" "${JIT}ms" distribution normal limit 10000
}
synack_delay() { # extra_ms base_ms : on pg-m's sender-facing queue, delay TCP SYN-ACKs from the relay port by extra
  local extra=$1 base=$2 tot
  tot=$(python3 -c "print(round($base+$extra/1000,3))")
  ip netns exec pg-m tc qdisc del dev m0 root 2>/dev/null || true
  ip netns exec pg-m tc qdisc add dev m0 root handle 1: prio bands 3 priomap 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1
  ip netns exec pg-m tc qdisc add dev m0 parent 1:1 handle 10: netem delay "${tot}ms" "${JIT}ms" distribution normal limit 10000
  ip netns exec pg-m tc qdisc add dev m0 parent 1:2 handle 20: netem delay "${base}ms" "${JIT}ms" distribution normal limit 10000
  # IPv4 without options (20-byte header), TCP, source port 9200, flags byte (offset 20+13) == SYN|ACK (0x12).
  # Absolute offsets: u32 'nexthdr' offsets are 0 unless a header-length offset is declared, which made the
  # first run (47124448792) match nothing. That run is kept as a negative control for case TA.
  ip netns exec pg-m tc filter add dev m0 parent 1: protocol ip prio 1 u32 \
    match ip protocol 6 0xff match ip sport 9200 0xffff match u8 0x12 0xff at 33 flowid 1:1
}
place() { # a b
  nm pg-s s0 "$1"; nm pg-m m0 "$1"; nm pg-m m1 "$2"; nm pg-r r0 "$2"
}

{
  echo "jitter_ms=$JIT block=$BLOCK rounds=$ROUNDS placements='$PLACEMENTS'"
  echo "date_utc=$(date -u +%FT%TZ)"; uname -a; echo "rustc=${RUSTC_VERSION:-unknown}"; "$PG" version
} | tee "$OUT/environment.txt"

"$PG" keygen "$OUT/receiver.key" >/dev/null
ip netns exec pg-r "$PG" recv --identity "$OUT/receiver.key" --listen 0.0.0.0:9100 --allow-any --max-handshakes 1000000000 --per-ip-hellos 0 --stats-secs 3600 > "$OUT/receiver.log" 2>&1 &
PIDS+=($!)
for _ in $(seq 1 50); do grep -q "public identity" "$OUT/receiver.log" 2>/dev/null && break; sleep 0.1; done
PUB=$(awk '/public identity/ {print $3}' "$OUT/receiver.log")
[ -n "$PUB" ] || { echo "receiver did not start" >&2; exit 1; }
ip netns exec pg-m "$PG" relay --listen 10.30.1.2:9200 --upstream 10.30.2.2:9100 --mode transparent > "$OUT/relay.log" 2>&1 &
PIDS+=($!)
sleep 0.5

probe() { # target outfile
  ip netns exec pg-s "$PG" rtt --target "$1" --recipient "$PUB" --n "$BLOCK" --gap-ms 5 --connect >> "$2"
}
median_gap_us() { # file -> median of (app - connect)
  python3 -c "
import sys, statistics as st
g=[int(a)-int(b) for a,b in (l.split() for l in open(sys.argv[1]) if len(l.split())==2)]
print(int(st.median(g)) if g else 0)" "$1"
}

for p in $PLACEMENTS; do
  a=${p%,*}; b=${p#*,}; tag="a${a}_b${b}"
  for r in $(seq 1 "$ROUNDS"); do
    place "$a" "$b"
    probe 10.30.2.2:9100 "$OUT/samples/K_${tag}.txt"
    probe 10.30.1.2:9200 "$OUT/samples/T_${tag}.txt"
    # The adaptive relay knows its own upstream timing; here it uses the median gap measured so far in T.
    G=$(median_gap_us "$OUT/samples/T_${tag}.txt")
    echo "$r $G" >> "$OUT/samples/TA_${tag}.synack_delay_us"
    synack_delay "$G" "$a"
    probe 10.30.1.2:9200 "$OUT/samples/TA_${tag}.txt"
    hit=$(ip netns exec pg-m tc -s qdisc show dev m0 | awk '/netem 10:/ {getline; print $4}')
    echo "$r $hit" >> "$OUT/samples/TA_${tag}.synack_packets_delayed"
    [ "${hit:-0}" -gt 0 ] || echo "WARNING: SYN-ACK filter matched no packets in placement $tag round $r" | tee -a "$OUT/warnings.txt"
    echo "placement $tag round $r/$ROUNDS done (adversary SYN-ACK delay ${G} us)"
  done
done
ip netns exec pg-m tc -s filter show dev m0 parent 1: > "$OUT/tc-filter-last.txt" 2>&1 || true
ip netns exec pg-m tc -s qdisc show dev m0 >> "$OUT/tc-filter-last.txt" 2>&1 || true
wc -l "$OUT"/samples/*.txt | tee "$OUT/sample-counts.txt"
