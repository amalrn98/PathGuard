#!/usr/bin/env bash
# Canary service role (docs/GEO.md): start `pathguard canary-serve` behind a Pinggy tunnel. Prints "addr=HOST:PORT".
# The throwaway reporting key stays in /opt/pg/canary.key; the operator copies it to the senders and it is never
# published (pack.sh leaves *.key out).
set -euo pipefail
d=/opt/pg; here=$(cd "$(dirname "$0")" && pwd)
"$d/pathguard" canary-keygen "$d/canary.key" > /dev/null
nohup "$d/pathguard" canary-serve --listen 0.0.0.0:8099 --key-file "$d/canary.key" > "$d/out/canary.log" 2>&1 &
sleep 1
t=$(bash "$here/../wan/tunnel.sh" 8099 "$d/out" canary)
echo "$t" | tee -a "$d/out/environment.txt"
