#!/usr/bin/env bash
# Sender side of one WAN round (issue #22): runs the cells of one phase against the current tunnel address.
#   wan_cells.sh PHASE OUTDIR      PHASE: 1 | switch | 2
# env: PG, ROUND, PROFILE, TUN (receiver address as the sender reaches it), RECV_PUB, SENDER_KEY, CANARY_ADDR, CANARY_KEY,
#      BAIT_BASE, and for PHASE=switch: RV_NEXT (artifact name of the next address) and the rendezvous variables.
# Hostile relay modes run in a local `pathguard relay` between the sender and the tunnel; every path, honest or not,
# also crosses the tunnel server, a TCP-terminating relay ("via relay").
set -euo pipefail
PHASE=$1; OUT=$2
HERE=$(cd "$(dirname "$0")" && pwd)
source "$HERE/wan.conf"
mkdir -p "$OUT/cells"
export PG ROUND PROFILE RECV_PUB SENDER_KEY CANARY_ADDR CANARY_KEY BAIT_BASE PHASE
RELAY_PORT=9101

connect_times() { # addr n -> one line of TCP connect times in ms
  python3 - "$1" "$2" <<'PY'
import socket, sys, time
h, p = sys.argv[1].rsplit(":", 1); out = []
for _ in range(int(sys.argv[2])):
    t = time.perf_counter()
    try:
        s = socket.create_connection((h, int(p)), timeout=8); out.append(f"{(time.perf_counter() - t) * 1000:.1f}"); s.close()
    except Exception as e:
        out.append("fail")
    time.sleep(0.3)
print(" ".join(out))
PY
}

run_cell() { # mode topo policy n [late_secs]
  local mode=$1 topo=$2 policy=$3 n=$4 late=${5:-0}
  local cell="${mode//:/-}_${topo}_${policy}"; local dir="$OUT/cells/$cell"; mkdir -p "$dir"
  local rp=""
  if [ "$mode" = direct ]; then
    export ADDR_A=$TUN
  else
    "$PG" relay --listen 127.0.0.1:$RELAY_PORT --upstream "$TUN" --mode "$mode" > "$dir/relay.log" 2>&1 &
    rp=$!
    for _ in $(seq 1 50); do bash -c "exec 3<>/dev/tcp/127.0.0.1/$RELAY_PORT" 2>/dev/null && break; sleep 0.1; done
    export ADDR_A=127.0.0.1:$RELAY_PORT
  fi
  export ADDR_B=$TUN MODE=$mode TOPO=$topo POLICY=$policy LATE_SECS=$late SENDLOG_DIR="$dir/sendlogs"
  seq 1 "$n" | xargs -P "$PAR" -I{} env I={} bash "$HERE/wan_send.sh" > "$dir/results.csv"
  [ -n "$rp" ] && { kill $rp 2>/dev/null || true; wait $rp 2>/dev/null || true; }
  echo "$(date -u +%T) phase $PHASE cell $cell: $(wc -l < "$dir/results.csv") sends, $(cut -d, -f9 "$dir/results.csv" | sort | uniq -c | tr '\n' ' ')"
}

echo "phase=$PHASE tun=$TUN start=$(date -u +%FT%TZ)" >> "$OUT/phases.txt"
case "$PHASE" in
  1)
    echo "phase1 connect_ms $(connect_times "$TUN" 20)" >> "$OUT/path.txt"
    run_cell direct single balanced "$N_HONEST"
    run_cell direct multi paranoid "$N_HONEST_P"
    for m in $MODES; do
      run_cell "$m" single balanced "$N_ATTACK_B"
      run_cell "$m" multi paranoid "$N_ATTACK_P"
    done ;;
  switch)
    # Route change: the receiver side restarts its tunnel. Keep sending honest traffic to the old address until the
    # new one is published; every outcome here must be a path-quality outcome, never a security alert.
    dir="$OUT/cells/switch_single_balanced"; mkdir -p "$dir"
    export ADDR_A=$TUN ADDR_B=$TUN MODE=switch TOPO=single POLICY=balanced LATE_SECS=0 SENDLOG_DIR="$dir/sendlogs"
    t0=$(date +%s); i=0
    until bash "$HERE/rendezvous.sh" has "$RV_NEXT"; do
      i=$((i + 1)); I=$i bash "$HERE/wan_send.sh" >> "$dir/results.csv"
      [ $(( $(date +%s) - t0 )) -ge "$SWITCH_MAX_S" ] && { echo "switch: no new address after ${SWITCH_MAX_S}s"; break; }
    done
    echo "$(date -u +%T) switch: $i sends to the old address in $(( $(date +%s) - t0 )) s" ;;
  2)
    echo "phase2 connect_ms $(connect_times "$TUN" 20)" >> "$OUT/path.txt"
    run_cell direct single balanced "$N_POST"
    run_cell "snoop-bait" multi paranoid "$N_SNOOP" "$LATE_SNOOP"
    run_cell "snoop-bait:$SNOOP_DELAY_MS" multi paranoid "$N_SNOOP" "$LATE_SNOOP"
    run_cell transparent multi paranoid "$N_CANARY_HONEST" "$LATE_HONEST" ;;
  *) echo "unknown phase $PHASE" >&2; exit 2 ;;
esac
echo "phase=$PHASE end=$(date -u +%FT%TZ)" >> "$OUT/phases.txt"
