#!/usr/bin/env bash
# PathGuard network bench.
#
# Three Linux network namespaces joined by veth links, with tc netem impairment on every
# interface:
#
#   pg-s (sender) --10.10.1.0/24-- pg-m (hostile relay) --10.10.2.0/24-- pg-r (receiver)
#   pg-s (sender) -------------10.10.3.0/24--------------- pg-r (receiver)   (clean direct path)
#
# usage: netbench.sh PROFILE OUTDIR [N_PER_CELL] [PARALLEL]
#   PROFILE: clean | wan | lossy
# env:  PG (binary), FLOOD_SENDS (honest sends during the hello-flood stage; 0 skips it), FLOOD_RATE, RECV_MAX_HANDSHAKES (receiver handshake limit per 10 s window, default 1000000 so
#       the receiver's own rate limit is not what is being measured), RUSTC_VERSION (recorded in environment.txt), MODES, POLICIES, TOPOS (space separated), NO_NETNS=1 (loopback smoke run,
#       no namespaces, no netem, no packet capture), KEEP_PCAP_CELL (cell name whose pcap is kept),
#       MODES set but empty runs no relay-mode cells. EXTRA_TOPOS (topologies of the extra honest stage, default "single multi"), SPLIT_SENDS (honest sends per
#       cell in the TransportSplit stage; 0 skips it), SPLIT_POLICY (policy file for that stage)
set -euo pipefail
PROFILE=${1:?profile}; OUT=${2:?outdir}; N=${3:-30}; PAR=${4:-2}
HERE=$(cd "$(dirname "$0")" && pwd)
PG=${PG:-$HERE/../../target/release/pathguard}
MODES=${MODES-"transparent tamper-payload tamper-probe forge-reply replay-probe-reply drop-probes:30 duplicate-reply delay:200"}
POLICIES=${POLICIES:-"baseline balanced paranoid"}
TOPOS=${TOPOS:-"single multi multi-shared"}
NO_NETNS=${NO_NETNS:-0}
KEEP_PCAP_CELL=${KEEP_PCAP_CELL:-"transparent_multi_balanced"}

case "$PROFILE" in
  clean) NETEM="" ;;
  wan)   NETEM="delay 20ms 5ms loss 0.5%" ;;
  lossy) NETEM="delay 20ms 8ms loss 5%" ;;
  *) echo "unknown profile $PROFILE" >&2; exit 2 ;;
esac

mkdir -p "$OUT/cells"
OUT=$(cd "$OUT" && pwd)
PIDS=()

if [ "$NO_NETNS" = 1 ]; then
  NSX_S=""; NSX_M=""; NSX_R=""
  RECV_LISTEN=127.0.0.1:9100; RELAY_LISTEN=127.0.0.1:9101; RELAY_UP=127.0.0.1:9100
  ADDR_A=127.0.0.1:9101; ADDR_B=127.0.0.1:9100
else
  NSX_S="ip netns exec pg-s"; NSX_M="ip netns exec pg-m"; NSX_R="ip netns exec pg-r"
  RECV_LISTEN=0.0.0.0:9100; RELAY_LISTEN=10.10.1.2:9101; RELAY_UP=10.10.2.2:9100
  ADDR_A=10.10.1.2:9101; ADDR_B=10.10.3.2:9100
fi

cleanup() {
  for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill "$p" 2>/dev/null || true; done
  if [ "$NO_NETNS" != 1 ]; then for n in pg-s pg-m pg-r; do ip netns del "$n" 2>/dev/null || true; done; fi
  rm -f "$OUT/receiver.key"   # throwaway identity, must not be published
  if [ -n "${SUDO_UID:-}" ]; then chown -R "$SUDO_UID:${SUDO_GID:-$SUDO_UID}" "$OUT" 2>/dev/null || true; fi
}
trap cleanup EXIT

setup_net() {
  for n in pg-s pg-m pg-r; do ip netns add "$n"; ip netns exec "$n" ip link set lo up; done
  link() { # nsA devA ipA nsB devB ipB
    ip link add "$2" type veth peer name "$5"
    ip link set "$2" netns "$1"; ip link set "$5" netns "$4"
    ip netns exec "$1" ip addr add "$3/24" dev "$2"; ip netns exec "$1" ip link set "$2" up
    ip netns exec "$4" ip addr add "$6/24" dev "$5"; ip netns exec "$4" ip link set "$5" up
    if [ -n "$NETEM" ]; then
      ip netns exec "$1" tc qdisc add dev "$2" root netem $NETEM
      ip netns exec "$4" tc qdisc add dev "$5" root netem $NETEM
    fi
  }
  link pg-s pg-s0 10.10.1.1 pg-m pg-m0 10.10.1.2
  link pg-m pg-m1 10.10.2.1 pg-r pg-r0 10.10.2.2
  link pg-s pg-s1 10.10.3.1 pg-r pg-r1 10.10.3.2
}

wait_port() { # ns-prefix host port
  for _ in $(seq 1 60); do
    if $1 bash -c "exec 3<>/dev/tcp/$2/$3" 2>/dev/null; then return 0; fi
    sleep 0.1
  done
  echo "port $2:$3 did not open" >&2; return 1
}

{
  echo "profile=$PROFILE netem='${NETEM}' N=$N parallel=$PAR no_netns=$NO_NETNS"
  echo "date_utc=$(date -u +%FT%TZ)"; uname -a
  echo "rustc=${RUSTC_VERSION:-unknown}"; "$PG" version
} | tee "$OUT/environment.txt"

[ "$NO_NETNS" = 1 ] || { setup_net; for ns in pg-s pg-m pg-r; do ip netns exec $ns ip -brief addr; done | tee "$OUT/network.txt"; }

$PG keygen "$OUT/receiver.key" >/dev/null
$NSX_R "$PG" recv --identity "$OUT/receiver.key" --listen "$RECV_LISTEN" --allow-any --stats-secs 30 --max-handshakes "${RECV_MAX_HANDSHAKES:-1000000}" --per-ip-hellos 0 > "$OUT/receiver.log" 2>&1 &
PIDS+=($!)
for _ in $(seq 1 50); do grep -q "public identity" "$OUT/receiver.log" 2>/dev/null && break; sleep 0.1; done
RECV_PUB=$(awk '/public identity/ {print $3}' "$OUT/receiver.log")
[ -n "$RECV_PUB" ] || { echo "receiver did not start" >&2; cat "$OUT/receiver.log" >&2; exit 1; }
wait_port "$NSX_S" "${ADDR_B%:*}" "${ADDR_B#*:}"

# Positive control for the plaintext-on-the-wire check: a raw TCP send of a marker must be visible to the capture.
if [ "$NO_NETNS" != 1 ]; then
  $NSX_R python3 -c "import socket;s=socket.socket();s.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1);s.bind(('0.0.0.0',9999));s.listen(1);c,_=s.accept();c.recv(100);c.close()" &
  CP=$!; sleep 0.3
  $NSX_S tcpdump -i any -U -w "$OUT/control.pcap" >/dev/null 2>&1 & TD=$!; sleep 1
  $NSX_S python3 -c "import socket;s=socket.create_connection(('10.10.3.2',9999));s.sendall(b'PGMARKER-CONTROL-PLAINTEXT');s.close()"
  sleep 1; kill $TD 2>/dev/null || true; wait $TD 2>/dev/null || true; wait $CP 2>/dev/null || true
  echo "control_marker_hits=$(grep -c -a PGMARKER-CONTROL-PLAINTEXT "$OUT/control.pcap" || true)" | tee "$OUT/control.txt"
  rm -f "$OUT/control.pcap"
fi

export PROFILE PG RECV_PUB ADDR_A ADDR_B NSX_S
RELAY_ADDR=$ADDR_A   # the flood stage points ADDR_A at its own receivers; later stages use RELAY_ADDR
echo "cell,pcap_marker_hits" > "$OUT/pcap_checks.csv"
for MODE in $MODES; do
  for TOPO in $TOPOS; do
    for POLICY in $POLICIES; do
      cell="${MODE//:/-}_${TOPO}_${POLICY}"; dir="$OUT/cells/$cell"; mkdir -p "$dir"
      $NSX_M "$PG" relay --listen "$RELAY_LISTEN" --upstream "$RELAY_UP" --mode "$MODE" > "$dir/relay.log" 2>&1 &
      RP=$!; PIDS+=($RP)
      wait_port "$NSX_S" "${ADDR_A%:*}" "${ADDR_A#*:}"
      if [ "$NO_NETNS" != 1 ]; then $NSX_S tcpdump -i any -U -s 0 -w "$dir/cell.pcap" >/dev/null 2>&1 & TD=$!; sleep 0.5; fi
      export MODE TOPO POLICY GAPSTATS="$dir/gapstats.csv"
      seq 1 "$N" | xargs -P "$PAR" -I{} env I={} bash "$HERE/send_one.sh" > "$dir/results.csv"
      if [ "$NO_NETNS" != 1 ]; then
        sleep 0.5; kill $TD 2>/dev/null || true; wait $TD 2>/dev/null || true
        hits=$(grep -c -a PGMARKER "$dir/cell.pcap" || true)
        echo "$cell,$hits" >> "$OUT/pcap_checks.csv"
        if [ "$cell" = "$KEEP_PCAP_CELL" ]; then tcpdump -r "$dir/cell.pcap" -w "$OUT/sample-$cell.pcap" -c 6000 2>/dev/null || true; fi
        rm -f "$dir/cell.pcap"
      fi
      kill $RP 2>/dev/null || true; wait $RP 2>/dev/null || true
      echo "cell $cell done: $(wc -l < "$dir/results.csv") sends"
    done
  done
done

# Extra honest-traffic sends for a tighter false-positive estimate (relay forwards unchanged).
HONEST_EXTRA_N=${HONEST_EXTRA_N:-0}
if [ "$HONEST_EXTRA_N" -gt 0 ]; then
  MODE=transparent; export MODE
  $NSX_M "$PG" relay --listen "$RELAY_LISTEN" --upstream "$RELAY_UP" --mode transparent > "$OUT/cells/extra-relay.log" 2>&1 &
  RP=$!; PIDS+=($RP)
  wait_port "$NSX_S" "${ADDR_A%:*}" "${ADDR_A#*:}"
  for TOPO in ${EXTRA_TOPOS:-single multi}; do
    for POLICY in balanced paranoid; do
      dir="$OUT/cells/extra_${TOPO}_${POLICY}"; mkdir -p "$dir"
      export TOPO POLICY GAPSTATS="$dir/gapstats.csv"
      seq 1001 $((1000 + HONEST_EXTRA_N)) | xargs -P "$PAR" -I{} env I={} bash "$HERE/send_one.sh" > "$dir/results.csv"
      echo "cell extra_${TOPO}_${POLICY} done: $(wc -l < "$dir/results.csv") sends"
    done
  done
  kill $RP 2>/dev/null || true; wait $RP 2>/dev/null || true
fi

# Flood stage: an unauthenticated attacker (pg-m, its own source IP) floods hellos at the receiver while an
# honest sender (pg-s, another IP) sends over the direct link. Receiver default handshake limit, with and
# without the transport's per-IP hello limit.
FLOOD_SENDS=${FLOOD_SENDS:-0}
if [ "$FLOOD_SENDS" -gt 0 ] && [ "$NO_NETNS" != 1 ]; then
  for variant in nolimit perip; do
    port=9300; perip=0; [ "$variant" = perip ] && { port=9301; perip=64; }
    # Its own log file: sharing receiver.log with the main receiver let the main receiver's writes overwrite
    # this one's lines (run 47131782284 lost a 'delivered' line that way and failed V3 spuriously).
    $NSX_R "$PG" recv --identity "$OUT/receiver.key" --listen "0.0.0.0:$port" --allow-any --per-ip-hellos $perip --stats-secs 10 > "$OUT/receiver-flood-${variant}.log" 2>&1 &
    RP=$!; PIDS+=($RP)
    wait_port "$NSX_S" 10.10.3.2 $port
    dir="$OUT/cells/flood-${variant}_single_balanced"; mkdir -p "$dir"
    secs=$(( FLOOD_SENDS / 2 + 10 ))
    $NSX_M "$PG" flood --target "10.10.2.2:$port" --recipient "$RECV_PUB" --rate "${FLOOD_RATE:-400}" --secs "$secs" > "$dir/flood.log" 2>&1 &
    FP=$!; sleep 3
    export MODE="flood-${variant}" TOPO=single POLICY=balanced ADDR_A="10.10.3.2:$port" GAPSTATS="$dir/gapstats.csv"
    : > "$dir/results.csv"
    for i in $(seq 1 "$FLOOD_SENDS"); do
      I=$i bash "$HERE/send_one.sh" >> "$dir/results.csv"; sleep 0.4
    done
    wait $FP || true
    echo "cell flood-${variant} done: $(wc -l < "$dir/results.csv") honest sends during flood; $(tail -1 "$dir/flood.log")"
    kill $RP 2>/dev/null || true; wait $RP 2>/dev/null || true
  done
  export ADDR_A
fi

# TransportSplit stage: honest sends with no flood, on the direct link (no relay: a note is a false positive)
# and through the transparent test relay (TCP-terminating: a note is correct). The stage policy collects more
# gap samples than the default so other sample counts and thresholds can be evaluated offline from gapstats.csv.
SPLIT_SENDS=${SPLIT_SENDS:-0}
if [ "$SPLIT_SENDS" -gt 0 ]; then
  SPLIT_POLICY=${SPLIT_POLICY:-$HERE/split-policy.toml}
  $NSX_M "$PG" relay --listen "$RELAY_LISTEN" --upstream "$RELAY_UP" --mode transparent > "$OUT/cells/split-relay.log" 2>&1 &
  RP=$!; PIDS+=($RP)
  wait_port "$NSX_S" "${RELAY_ADDR%:*}" "${RELAY_ADDR#*:}"
  for route in direct relay; do
    addr=$ADDR_B; [ "$route" = relay ] && addr=$RELAY_ADDR
    dir="$OUT/cells/split-${route}_single_split"; mkdir -p "$dir"
    export MODE="split-${route}" TOPO=single POLICY="$SPLIT_POLICY" ADDR_A="$addr" GAPSTATS="$dir/gapstats.csv"
    # One send at a time, so concurrent senders do not add their own timing noise.
    seq 1 "$SPLIT_SENDS" | xargs -P 1 -I{} env I={} bash "$HERE/send_one.sh" | sed "s#,${SPLIT_POLICY},#,split,#" > "$dir/results.csv"
    sed -i "s#,${SPLIT_POLICY},#,split,#" "$dir/gapstats.csv" 2>/dev/null || true
    echo "cell split-${route} done: $(wc -l < "$dir/results.csv") sends"
  done
  kill $RP 2>/dev/null || true; wait $RP 2>/dev/null || true
  export ADDR_A=$RELAY_ADDR
fi

if [ "$NO_NETNS" != 1 ]; then
  { for ns in pg-s pg-m pg-r; do echo "== $ns"; ip netns exec $ns tc -s qdisc show 2>/dev/null; done; } > "$OUT/netem-counters.txt" || true
fi
echo "bench done profile=$PROFILE"
