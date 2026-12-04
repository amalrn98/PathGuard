#!/usr/bin/env bash
# One send over the WAN path, one CSV line on stdout (issue #22). Parameters come from the environment (wan_cells.sh).
# Columns: round,profile,phase,mode,topology,policy,i,exit,status,attempts,findings,score,wall_ms,sha256,alerts,quality,
#          split,canary,canary_hits,canary_fail,late_ms,late_token,start_ms,tainted,via
# late_ms/late_token: local time and token of the first LATE canary event (only with LATE_SECS > 0), else "-".
# The full sender output is kept in $SENDLOG_DIR for any send that was not delivered clean, or that saw a canary event.
set -u
msg="PGMARKER-${ROUND}-${PROFILE}-${MODE}-${TOPO}-${POLICY}-${I}-$(head -c 12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
sha=$(printf '%s' "$msg" | sha256sum | cut -d' ' -f1)
args=(--receiver "$RECV_PUB" --identity "$SENDER_KEY" --policy "$POLICY" --path "A=${ADDR_A}@as-m,ix-1")
if [ -n "${PAYLOAD_FILE:-}" ]; then
  # Bulk payload for the congestion flow: unique content, so its hash identifies it in the receiver log.
  f=$(mktemp); { printf '%s\n' "$msg"; head -c "$PAYLOAD_BYTES" /dev/urandom; } > "$f"
  sha=$(sha256sum "$f" | cut -d' ' -f1); args+=(--file "$f")
else
  args+=(--message "$msg")
fi
[ "$TOPO" = multi ] && args+=(--path "B=${ADDR_B}@as-d,ix-2")
[ "$MODE" = "duplicate-reply" ] && args+=(--reply-window-ms 150)
if [ -n "${CANARY_ADDR:-}" ]; then
  args+=(--canary "$CANARY_ADDR" --canary-key "$CANARY_KEY" --bait-base "$BAIT_BASE")
  [ "${LATE_SECS:-0}" -gt 0 ] && args+=(--late-poll-secs "$LATE_SECS")
fi
start_ms=$(date +%s%3N)
out=$(timeout 180 "$PG" send "${args[@]}" 2>&1)
code=$?
ms=$(( $(date +%s%3N) - start_ms ))
[ -n "${PAYLOAD_FILE:-}" ] && rm -f "$f"
res=$(printf '%s\n' "$out" | grep '^RESULT ' | tail -1)
kv() { sed -n "s/.* $1=\([^ ]*\).*/\1/p" <<<" $res"; }
status=$(kv status); : "${status:=error}"
attempts=$(kv attempts); findings=$(kv findings); score=$(kv score); alerts=$(kv alerts); quality=$(kv quality)
canary=$(kv canary); hits=$(kv canary_hits); cfail=$(kv canary_fail); tainted=$(kv tainted); via=$(kv via)
split=$(printf '%s\n' "$out" | grep -c 'TransportSplit')
late=$(printf '%s\n' "$out" | grep '^LATE ' | head -1)
late_ms=$(sed -n 's/.*unix_ms=\([0-9]*\).*/\1/p' <<<"$late"); late_tok=$(sed -n 's/.* token=\([^ ]*\).*/\1/p' <<<"$late")
if [ "$status" != delivered ] || [ "${alerts:-0}" != 0 ] || [ -n "$late" ] || [ "${hits:-0}" != 0 ]; then
  mkdir -p "$SENDLOG_DIR"; printf '%s\n' "$out" > "$SENDLOG_DIR/${MODE//:/-}_${TOPO}_${POLICY##*/}_${I}.txt"
fi
echo "${ROUND},${PROFILE},${PHASE},${MODE},${TOPO},${POLICY##*/},${I},${code},${status},${attempts:-0},${findings:-0},${score:-0},${ms},${sha},${alerts:-0},${quality:-0},${split},${canary:--},${hits:-0},${cfail:-0},${late_ms:--},${late_tok:--},${start_ms},${tainted:--},${via:--}"
