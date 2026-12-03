#!/usr/bin/env bash
# One send, one CSV line on stdout. All parameters come from the environment (set by netbench.sh).
# Columns: profile,mode,topology,policy,i,exit,status,attempts,findings,score,wall_ms,sha256,alerts,quality,split
# (alerts = security findings, quality = path-quality notes, split = TransportSplit notes; added 2026-12-03)
set -u
msg="PGMARKER-${PROFILE}-${MODE}-${TOPO}-${POLICY}-${I}-$(head -c 12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
sha=$(printf '%s' "$msg" | sha256sum | cut -d' ' -f1)
args=(--receiver "$RECV_PUB" --policy "$POLICY" --message "$msg" --path "A=${ADDR_A}@as-m,ix-1")
case "$TOPO" in
  multi) args+=(--path "B=${ADDR_B}@as-d,ix-2") ;;
  multi-shared) args+=(--path "B=${ADDR_B}@as-m,ix-1") ;;
esac
[ "$MODE" = "duplicate-reply" ] && args+=(--reply-window-ms 150)
start=$(date +%s%N)
out=$($NSX_S timeout 120 "$PG" send "${args[@]}" 2>&1)
code=$?
ms=$(( ($(date +%s%N) - start) / 1000000 ))
res=$(printf '%s\n' "$out" | grep '^RESULT ' | tail -1)
status=$(sed -n 's/.*status=\([^ ]*\).*/\1/p' <<<"$res"); : "${status:=error}"
attempts=$(sed -n 's/.*attempts=\([0-9]*\).*/\1/p' <<<"$res"); : "${attempts:=0}"
findings=$(sed -n 's/.*findings=\([0-9]*\).*/\1/p' <<<"$res"); : "${findings:=0}"
score=$(sed -n 's/.*score=\([0-9.]*\).*/\1/p' <<<"$res"); : "${score:=0}"
alerts=$(sed -n 's/.*alerts=\([0-9]*\).*/\1/p' <<<"$res"); : "${alerts:=0}"
quality=$(sed -n 's/.*quality=\([0-9]*\).*/\1/p' <<<"$res"); : "${quality:=0}"
split=$(printf '%s\n' "$out" | grep -c 'TransportSplit')
[ "$status" = "error" ] && printf '%s\n' "$out" | tail -3 >&2
echo "${PROFILE},${MODE},${TOPO},${POLICY},${I},${code},${status},${attempts},${findings},${score},${ms},${sha},${alerts},${quality},${split}"
