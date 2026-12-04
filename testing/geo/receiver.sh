#!/usr/bin/env bash
# Receiver role (docs/GEO.md): start `pathguard recv` allow-listing the given sender identities, expose it through a
# Pinggy tunnel, print "addr=HOST:PORT pub=HEX". Run as root after setup.sh, from the repository checkout.
#   receiver.sh SENDER_ID...
set -euo pipefail
d=/opt/pg; here=$(cd "$(dirname "$0")" && pwd)
args=(); for s in "$@"; do args+=(--allow-sender "$s"); done
"$d/pathguard" keygen "$d/receiver.key" > /dev/null
nohup "$d/pathguard" recv --identity "$d/receiver.key" --listen 0.0.0.0:9100 "${args[@]}" --stats-secs 30 \
  > "$d/out/receiver.log" 2>&1 &
for _ in $(seq 1 50); do grep -q "public identity" "$d/out/receiver.log" && break; sleep 0.1; done
pub=$(awk '/public identity/ {print $3}' "$d/out/receiver.log")
t=$(bash "$here/../wan/tunnel.sh" 9100 "$d/out" recv)
echo "$t pub=$pub" | tee -a "$d/out/environment.txt"
