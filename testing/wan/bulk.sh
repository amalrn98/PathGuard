#!/usr/bin/env bash
# Competing bulk flow for the congest profile (issue #22): honest 200 KB sends in a loop, one at a time, through the
# same tunnel, while the measured cells run. Other profiles: does nothing.
#   bulk.sh start|stop PROFILE OUTDIR      (start needs the variables exported by addr.sh, plus PG, ROUND, SENDER_KEY)
set -uo pipefail
cmd=$1; profile=$2; out=$3
HERE=$(cd "$(dirname "$0")" && pwd)
[ "$profile" = congest ] || exit 0
case "$cmd" in
  start)
    dir="$out/cells/bulk_single_balanced"; mkdir -p "$dir"; rm -f "$out/bulk.stop"
    (
      export PROFILE=$profile PHASE=bulk MODE=bulk TOPO=single POLICY=balanced ADDR_A=$TUN ADDR_B=$TUN LATE_SECS=0 \
        SENDLOG_DIR="$dir/sendlogs" PAYLOAD_FILE=1 PAYLOAD_BYTES=200000
      i=0
      while [ ! -f "$out/bulk.stop" ]; do i=$((i + 1)); I=$i bash "$HERE/wan_send.sh" >> "$dir/results.csv"; done
    ) > /dev/null 2>&1 &
    echo $! > "$out/bulk.pid" ;;
  stop)
    touch "$out/bulk.stop"
    pid=$(cat "$out/bulk.pid" 2>/dev/null) && for _ in $(seq 1 60); do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
    rm -f "$out/bulk.pid" "$out/bulk.stop" ;;
esac
exit 0
