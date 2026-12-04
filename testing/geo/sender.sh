#!/usr/bin/env bash
# Sender role (docs/GEO.md): phase 1 (honest and hostile-relay cells) and phase 2 (honest, snoop-bait and canary
# cells) of testing/wan/wan_cells.sh against one receiver tunnel, with no route change and no impairment (Vercel
# Sandbox has no netem). Writes /opt/pg/out/phase1, phase2 and done.txt. Run as root after setup.sh.
#   sender.sh LABEL RECV_ADDR RECV_PUB CANARY_ADDR      env: CANARY_KEY (hex), optional wan.conf overrides
set -uo pipefail
label=$1; recv=$2; pub=$3; canary=$4
d=/opt/pg; here=$(cd "$(dirname "$0")" && pwd)
[ -f "$d/sender.key" ] || "$d/pathguard" keygen "$d/sender.key" > /dev/null
printf '%s' "$CANARY_KEY" > "$d/canary-report.key"
export PG=$d/pathguard ROUND=$label PROFILE=geo TUN=$recv RECV_PUB=$pub SENDER_KEY=$d/sender.key \
  CANARY_ADDR=$canary CANARY_KEY=$d/canary-report.key BAIT_BASE=http://$canary
echo "sender start $(date -u +%FT%TZ) recv=$recv canary=$canary" >> "$d/out/environment.txt"
bash "$here/../wan/wan_cells.sh" 1 "$d/out/phase1" > "$d/out/phase1.log" 2>&1
bash "$here/../wan/wan_cells.sh" 2 "$d/out/phase2" > "$d/out/phase2.log" 2>&1
date -u +%FT%TZ > "$d/out/done.txt"
