#!/usr/bin/env bash
# RTT study: how large must a relay's added delay be before an endpoint can detect it from timing?
#
# Topology (Linux network namespaces, veth links, tc netem):
#   pg-s (sender) --10.10.1.0/24-- pg-m (kernel IP forwarder, NOT a user-space proxy) --10.10.2.0/24-- pg-r (receiver)
#   pg-s (sender) -------------10.10.3.0/24--------------- pg-r (receiver)   direct link
#
# The relay changes no bytes. It only forwards, so any detection must come from timing (see
# docs/research/02-assumption-map.md, S1 and S2). Its added round-trip delay is set per condition.
#
# usage: rtt_study.sh JITTER_MS OUTDIR [SAMPLES_PER_BLOCK] [ROUNDS]
# env: PG (binary), BASE_MS (one-way base delay per link, default 5), DELAYS_US (added RTT in microseconds),
#      DIST (netem delay distribution: normal, pareto or paretonormal; default normal)
set -euo pipefail
JIT=${1:?jitter ms}; OUT=${2:?outdir}; BLOCK=${3:-100}; ROUNDS=${4:-10}
HERE=$(cd "$(dirname "$0")" && pwd)
PG=${PG:-$HERE/../../target/release/pathguard}
BASE=${BASE_MS:-5}
DIST=${DIST:-normal}
DELAYS_US=${DELAYS_US:-"0 50 100 250 500 1000 2000 5000"}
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
link pg-s pg-s0 10.10.1.1 pg-m pg-m0 10.10.1.2
link pg-m pg-m1 10.10.2.1 pg-r pg-r0 10.10.2.2
link pg-s pg-s1 10.10.3.1 pg-r pg-r1 10.10.3.2
ip netns exec pg-m sysctl -qw net.ipv4.ip_forward=1
ip netns exec pg-s ip route add 10.10.2.0/24 via 10.10.1.2
ip netns exec pg-r ip route add 10.10.1.0/24 via 10.10.2.1

# Base impairment. A packet crosses two egress queues through the relay and one on the direct link,
# so the direct link gets twice the delay and sqrt(2) times the jitter to match in distribution.
DIRECT_D=$(python3 -c "print(2*$BASE)"); DIRECT_J=$(python3 -c "print(round($JIT*2**0.5,4))")
nm() { # ns dev delay_ms jitter_ms
  if ip netns exec "$1" tc qdisc show dev "$2" | grep -q netem; then verb=change; else verb=add; fi
  ip netns exec "$1" tc qdisc $verb dev "$2" root netem delay "${3}ms" "${4}ms" distribution "$DIST" limit 10000
}
nm pg-s pg-s0 "$BASE" "$JIT"; nm pg-m pg-m0 "$BASE" "$JIT"; nm pg-m pg-m1 "$BASE" "$JIT"; nm pg-r pg-r0 "$BASE" "$JIT"
nm pg-s pg-s1 "$DIRECT_D" "$DIRECT_J"; nm pg-r pg-r1 "$DIRECT_D" "$DIRECT_J"
set_added() { # added RTT in microseconds, split across the relay's two egress queues
  local half; half=$(python3 -c "print(($BASE*1000+$1/2)/1000)")
  nm pg-m pg-m0 "$half" "$JIT"; nm pg-m pg-m1 "$half" "$JIT"
}

{
  echo "jitter_ms=$JIT dist=$DIST base_ms=$BASE block=$BLOCK rounds=$ROUNDS delays_us='$DELAYS_US'"
  echo "date_utc=$(date -u +%FT%TZ)"; uname -a; echo "rustc=${RUSTC_VERSION:-unknown}"; "$PG" version
} | tee "$OUT/environment.txt"
for ns in pg-s pg-m pg-r; do ip netns exec $ns ip -brief addr; done > "$OUT/network.txt"

"$PG" keygen "$OUT/receiver.key" >/dev/null
ip netns exec pg-r "$PG" recv --identity "$OUT/receiver.key" --listen 0.0.0.0:9100 --allow-any --max-handshakes 1000000000 --per-ip-hellos 0 --stats-secs 3600 > "$OUT/receiver.log" 2>&1 &
PIDS+=($!)
for _ in $(seq 1 50); do grep -q "public identity" "$OUT/receiver.log" 2>/dev/null && break; sleep 0.1; done
PUB=$(awk '/public identity/ {print $3}' "$OUT/receiver.log")
[ -n "$PUB" ] || { echo "receiver did not start" >&2; exit 1; }
sleep 0.5

# Rounds interleave all conditions so slow drift hits them equally.
for r in $(seq 1 "$ROUNDS"); do
  ip netns exec pg-s "$PG" rtt --target 10.10.3.2:9100 --recipient "$PUB" --n "$BLOCK" --gap-ms 2 >> "$OUT/samples/direct.txt"
  for d in $DELAYS_US; do
    set_added "$d"
    ip netns exec pg-s "$PG" rtt --target 10.10.2.2:9100 --recipient "$PUB" --n "$BLOCK" --gap-ms 2 >> "$OUT/samples/relay_${d}us.txt"
  done
  echo "round $r/$ROUNDS done"
done
wc -l "$OUT"/samples/*.txt | tee "$OUT/sample-counts.txt"
