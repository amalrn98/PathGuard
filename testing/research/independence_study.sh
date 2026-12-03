#!/usr/bin/env bash
# Independence study: can an endpoint tell, from delay correlation, whether two paths share something?
#
# Three cases, each probed by two concurrent RTT probers with independent on/off cross traffic:
#   D  disjoint        S - MA - R and S - MB - R, different intermediate nodes and links
#   N  shared node     S - M - R twice over separate links, one node M on both paths, no shared queue
#   B  shared queue    both probers use one S - M - R path with one bottleneck
# A bottleneck (tbf, 8 Mbit/s) sits on each M-to-R link. See docs/research/04-independence-study.md.
#
# usage: independence_study.sh OUTDIR [SECS_PER_RUN] [REPS]
set -euo pipefail
OUT=${1:?outdir}; SECS=${2:-45}; REPS=${3:-8}
HERE=$(cd "$(dirname "$0")" && pwd)
PG=${PG:-$HERE/../../target/release/pathguard}
mkdir -p "$OUT/samples"; OUT=$(cd "$OUT" && pwd)
PIDS=()
teardown() {
  for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill "$p" 2>/dev/null || true; done; PIDS=()
  for n in pg-s pg-m pg-ma pg-mb pg-r; do ip netns del "$n" 2>/dev/null || true; done
}
cleanup() { teardown; rm -f "$OUT/receiver.key"; if [ -n "${SUDO_UID:-}" ]; then chown -R "$SUDO_UID:${SUDO_GID:-$SUDO_UID}" "$OUT" 2>/dev/null || true; fi; }
trap cleanup EXIT

link() { # nsA devA ipA nsB devB ipB
  ip link add "$2" type veth peer name "$5"
  ip link set "$2" netns "$1"; ip link set "$5" netns "$4"
  ip netns exec "$1" ip addr add "$3/24" dev "$2"; ip netns exec "$1" ip link set "$2" up
  ip netns exec "$4" ip addr add "$6/24" dev "$5"; ip netns exec "$4" ip link set "$5" up
}
shape() { # ns dev : base delay with jitter, then an 8 Mbit/s bottleneck
  ip netns exec "$1" tc qdisc add dev "$2" root handle 1: netem delay 5ms 0.5ms
  ip netns exec "$1" tc qdisc add dev "$2" parent 1: handle 2: tbf rate 8mbit burst 12kb latency 200ms
}
delay_only() { ip netns exec "$1" tc qdisc add dev "$2" root netem delay 5ms 0.5ms; }

build() { # case
  case "$1" in
    D) MA=pg-ma; MB=pg-mb ;;
    N|B) MA=pg-m; MB=pg-m ;;
  esac
  for n in pg-s pg-r $MA $MB; do ip netns list | grep -q "^$n\b" || { ip netns add "$n"; ip netns exec "$n" ip link set lo up; }; done
  link pg-s s0 10.20.1.1 $MA ma0 10.20.1.2
  link $MA ma1 10.20.2.1 pg-r r0 10.20.2.2
  ip netns exec pg-s ip route add 10.20.2.0/24 via 10.20.1.2
  ip netns exec pg-r ip route add 10.20.1.0/24 via 10.20.2.1
  ip netns exec $MA sysctl -qw net.ipv4.ip_forward=1
  delay_only pg-s s0; delay_only $MA ma0; delay_only pg-r r0; shape $MA ma1
  if [ "$1" != B ]; then
    link pg-s s1 10.20.3.1 $MB mb0 10.20.3.2
    link $MB mb1 10.20.4.1 pg-r r1 10.20.4.2
    ip netns exec pg-s ip route add 10.20.4.0/24 via 10.20.3.2
    ip netns exec pg-r ip route add 10.20.3.0/24 via 10.20.4.1
    delay_only pg-s s1; delay_only $MB mb0; delay_only pg-r r1; shape $MB mb1
  fi
}

{ echo "secs_per_run=$SECS reps=$REPS bottleneck=8mbit"; date -u +%FT%TZ; uname -a; echo "rustc=${RUSTC_VERSION:-unknown}"; "$PG" version; } | tee "$OUT/environment.txt"
"$PG" keygen "$OUT/receiver.key" >/dev/null

for rep in $(seq 1 "$REPS"); do
  for c in D N B; do
    teardown; build "$c"
    ip netns exec pg-r "$PG" recv --identity "$OUT/receiver.key" --listen 0.0.0.0:9100 --allow-any --max-handshakes 1000000000 --per-ip-hellos 0 --stats-secs 3600 > "$OUT/receiver.log" 2>&1 &
    PIDS+=($!)
    for _ in $(seq 1 50); do grep -q "public identity" "$OUT/receiver.log" 2>/dev/null && break; sleep 0.1; done
    PUB=$(awk '/public identity/ {print $3}' "$OUT/receiver.log"); sleep 0.3
    T1=10.20.2.2; if [ "$c" = B ]; then T2=10.20.2.2; else T2=10.20.4.2; fi
    ip netns exec pg-s python3 "$HERE/xtraffic.py" "$T1" 9999 $((rep*10+1)) "$SECS" & PIDS+=($!)
    if [ "$c" != B ]; then ip netns exec pg-s python3 "$HERE/xtraffic.py" "$T2" 9999 $((rep*10+2)) "$SECS" & PIDS+=($!); fi
    N=$((SECS*30))
    ip netns exec pg-s "$PG" rtt --target "$T1:9100" --recipient "$PUB" --n "$N" --gap-ms 5 --stamp > "$OUT/samples/${c}_rep${rep}_p1.txt" & P1=$!
    ip netns exec pg-s "$PG" rtt --target "$T2:9100" --recipient "$PUB" --n "$N" --gap-ms 5 --stamp > "$OUT/samples/${c}_rep${rep}_p2.txt" & P2=$!
    sleep "$SECS"; kill $P1 $P2 2>/dev/null || true; wait $P1 $P2 2>/dev/null || true
    echo "case $c rep $rep done: $(wc -l < "$OUT/samples/${c}_rep${rep}_p1.txt") and $(wc -l < "$OUT/samples/${c}_rep${rep}_p2.txt") samples"
  done
done

# rerun after rtt streaming fix
