#!/usr/bin/env bash
# Distributed hello flood (issue #26). Three namespaces:
#
#   pg-m (attacker, 200 source addresses 10.10.2.10-209) --10.10.2.0/24-- pg-r (receiver)
#   pg-s (honest senders) ------------------10.10.3.0/24------------------ pg-r (receiver)
#
# Per variant, a fresh receiver with default limits; one warm-up send by the returning sender before
# the flood; then a flood at RATE hellos/s from 200 addresses for the length of the honest sends, while
# the returning sender and first-contact senders send in turn. Every first-contact send uses a fresh
# identity (allowed in advance), so each is a real first contact (fixed after run 47286893390, where one
# first-contact identity became known-good after its first send).
#   allowlist-random  receiver allow-list (all senders); flood hellos claim random identities
#   allowlist-copied  same receiver; flood hellos copy the returning sender's public keys (bad signatures)
#   allowany-random   receiver --allow-any; flood hellos claim random identities (documented residual)
#
# usage: dflood.sh PROFILE OUTDIR [SENDS_PER_SENDER] [RATE]     PROFILE: clean | wan
# env:   PG (binary), RUSTC_VERSION
set -euo pipefail
PROFILE=${1:?profile}; OUT=${2:?outdir}; SENDS=${3:-30}; RATE=${4:-600}
HERE=$(cd "$(dirname "$0")" && pwd)
PG=${PG:-$HERE/../../target/release/pathguard}
case "$PROFILE" in
  clean) NETEM="" ;;
  wan)   NETEM="delay 20ms 5ms loss 0.5%" ;;
  *) echo "unknown profile $PROFILE" >&2; exit 2 ;;
esac
mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd)
KEYS=$(mktemp -d)   # identities stay outside OUT and are deleted on exit
PIDS=()
cleanup() {
  for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill "$p" 2>/dev/null || true; done
  for n in pg-s pg-m pg-r; do ip netns del "$n" 2>/dev/null || true; done
  rm -rf "$KEYS"
  if [ -n "${SUDO_UID:-}" ]; then chown -R "$SUDO_UID:${SUDO_GID:-$SUDO_UID}" "$OUT" 2>/dev/null || true; fi
}
trap cleanup EXIT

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
link pg-m pg-m1 10.10.2.1 pg-r pg-r0 10.10.2.2
link pg-s pg-s1 10.10.3.1 pg-r pg-r1 10.10.3.2
for i in $(seq 10 209); do ip netns exec pg-m ip addr add "10.10.2.$i/24" dev pg-m1; done
ip netns exec pg-s ip addr add 10.10.3.3/24 dev pg-s1   # first-contact senders get their own source address

{
  echo "profile=$PROFILE netem='$NETEM' sends_per_sender=$SENDS flood_rate=$RATE sources=200"
  echo "date_utc=$(date -u +%FT%TZ)"; uname -a; echo "rustc=${RUSTC_VERSION:-unknown}"; "$PG" version
  echo "attacker_addresses=$(ip netns exec pg-m ip -brief addr show dev pg-m1 | wc -w)"
} | tee "$OUT/environment.txt"

"$PG" keygen "$KEYS/receiver.key" >/dev/null
RET=$("$PG" keygen "$KEYS/returning.key" | awk '/public identity/ {print $3}')
NEWS=()
for i in $(seq 1 "$SENDS"); do
  NEWS+=(--allow-sender "$("$PG" keygen "$KEYS/first-$i.key" | awk '/public identity/ {print $3}')")
done

send() { # variant who i port recv_pub   (returning sender from 10.10.3.1, first-contact senders from 10.10.3.3)
  local bind=10.10.3.1; [ "$2" = returning ] || bind=10.10.3.3
  local msg="PGDFLOOD-$1-$2-$3" t0 out code
  t0=$(date +%s%N)
  out=$(ip netns exec pg-s timeout 60 "$PG" send --identity "$KEYS/$2.key" --receiver "$5" --policy baseline \
        --message "$msg" --bind "$bind" --path "D=10.10.3.2:$4" 2>&1) && code=0 || code=$?
  local res; res=$(printf '%s\n' "$out" | grep '^RESULT ' | tail -1)
  local status; status=$(sed -n 's/.*status=\([^ ]*\).*/\1/p' <<<"$res"); : "${status:=error}"
  local attempts; attempts=$(sed -n 's/.*attempts=\([0-9]*\).*/\1/p' <<<"$res"); : "${attempts:=0}"
  echo "$PROFILE,$1,$2,$3,$code,$status,$attempts,$(( ($(date +%s%N) - t0) / 1000000 ))"
}

echo "profile,variant,sender,i,exit,status,attempts,wall_ms" > "$OUT/results.csv"
port=9400
for variant in allowlist-random allowlist-copied allowany-random; do
  port=$((port + 1))
  case "$variant" in
    allowany-*) policy=(--allow-any) ;;
    *) policy=(--allow-sender "$RET" "${NEWS[@]}") ;;
  esac
  ip netns exec pg-r "$PG" recv --identity "$KEYS/receiver.key" --listen "0.0.0.0:$port" "${policy[@]}" \
    --stats-secs 5 > "$OUT/receiver-$variant.log" 2>&1 &
  RP=$!; PIDS+=($RP)
  for _ in $(seq 1 50); do grep -q "public identity" "$OUT/receiver-$variant.log" 2>/dev/null && break; sleep 0.1; done
  RPUB=$(awk '/public identity/ {print $3}' "$OUT/receiver-$variant.log")
  send "$variant" returning warmup "$port" "$RPUB" >> "$OUT/results.csv"
  claim=(); [ "$variant" = allowlist-copied ] && claim=(--claim-identity "$KEYS/returning.key")
  secs=3600   # stopped after the honest sends
  ip netns exec pg-m "$PG" flood --target "10.10.2.2:$port" --recipient "$RPUB" --rate "$RATE" --secs "$secs" \
    --sources 10.10.2.10-10.10.2.209 --stop-file "$KEYS/stop-$variant" "${claim[@]}" > "$OUT/flood-$variant.log" 2>&1 &
  FP=$!; PIDS+=($FP)
  sleep 12   # longer than one 10 s window, so the global cap is exhausted before honest sends start
  for i in $(seq 1 "$SENDS"); do
    send "$variant" returning "$i" "$port" "$RPUB" >> "$OUT/results.csv"
    send "$variant" "first-$i" "$i" "$port" "$RPUB" >> "$OUT/results.csv"
    # Paced like netbench's flood stage. Runs 47288315141 and 47288737813 had both honest classes on one
    # address, and their own bursts and retries exceeded the transport's per-IP limit; now they are
    # on separate addresses (10.10.3.1 returning, 10.10.3.3 first contact).
    sleep 0.4
  done
  sleep 6   # one more stats line while the flood is still running
  touch "$KEYS/stop-$variant"; wait $FP 2>/dev/null || true
  kill $RP 2>/dev/null || true; wait $RP 2>/dev/null || true
  echo "variant $variant done: $(tail -1 "$OUT/flood-$variant.log")"
done
python3 "$HERE/dflood_analyze.py" "$OUT" | tee "$OUT/report.md"
