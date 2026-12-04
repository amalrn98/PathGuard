#!/usr/bin/env bash
# Expose a local TCP port through a free public tunnel that needs no account (issue #22).
#   tunnel.sh PORT LOGDIR TAG    prints "kind=pinggy addr=HOST:PORT" or "kind=cloudflare addr=HOST" on stdout,
#                                and the tunnel client's pid in LOGDIR/TAG.pid
# Pinggy first (free plan: 60-minute tunnels, new address on every start; https://pinggy.io/), up to 3 tries.
# The Pinggy host key is checked against the fingerprint Pinggy publishes in its FAQ. Fallback: a Cloudflare quick
# tunnel (no account) carrying TCP, which needs `cloudflared access tcp` on the client side.
# Every tunnel server terminates TCP: it is a relay in the path, and results through it are labelled "via relay".
set -uo pipefail
port=$1; dir=$2; tag=$3
mkdir -p "$dir"
PINGGY_FP="SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM"   # https://pinggy.io/ FAQ, "SSH host key fingerprint"
kh="$dir/pinggy_known_hosts"
if [ ! -s "$kh" ]; then
  ssh-keyscan -p 443 -t rsa free.pinggy.io 2>/dev/null > "$kh.tmp" || true
  if ssh-keygen -lf "$kh.tmp" 2>/dev/null | grep -q "$PINGGY_FP"; then mv "$kh.tmp" "$kh"; else
    echo "pinggy host key mismatch or unreachable: $(ssh-keygen -lf "$kh.tmp" 2>&1 | head -1)" >> "$dir/$tag.tunnel-events.log"; rm -f "$kh.tmp"; fi
fi
if [ -s "$kh" ]; then
  for try in 1 2 3; do
    log="$dir/$tag.pinggy.$try.log"
    ssh -p 443 -o UserKnownHostsFile="$kh" -o StrictHostKeyChecking=yes -o ServerAliveInterval=30 -o ServerAliveCountMax=3 \
      -o ExitOnForwardFailure=yes -T -n -R0:localhost:"$port" tcp@free.pinggy.io > "$log" 2>&1 &
    pid=$!
    for _ in $(seq 1 30); do
      addr=$(grep -oE 'tcp://[A-Za-z0-9.-]+:[0-9]+' "$log" | head -1 | sed 's#tcp://##')
      [ -n "$addr" ] && break
      kill -0 $pid 2>/dev/null || break
      sleep 1
    done
    if [ -n "${addr:-}" ]; then
      echo $pid > "$dir/$tag.pid"
      echo "$(date -u +%FT%TZ) $(date +%s%3N) start kind=pinggy try=$try addr=$addr" >> "$dir/$tag.tunnel-events.log"
      echo "kind=pinggy addr=$addr"; exit 0
    fi
    kill $pid 2>/dev/null
    echo "$(date -u +%FT%TZ) pinggy try $try failed: $(tail -c 300 "$log" | tr '\n' ' ')" >> "$dir/$tag.tunnel-events.log"
    sleep 10
  done
fi
# Fallback: Cloudflare quick tunnel.
if [ ! -x "$dir/cloudflared" ]; then
  gh release download -R cloudflare/cloudflared --pattern cloudflared-linux-amd64 -O "$dir/cloudflared" 2>>"$dir/$tag.tunnel-events.log" \
    && chmod +x "$dir/cloudflared"
fi
if [ -x "$dir/cloudflared" ]; then
  log="$dir/$tag.cloudflared.log"
  "$dir/cloudflared" tunnel --no-autoupdate --url "tcp://localhost:$port" > "$log" 2>&1 &
  pid=$!
  for _ in $(seq 1 45); do
    host=$(grep -oE 'https://[a-z0-9-]+\.trycloudflare\.com' "$log" | head -1 | sed 's#https://##')
    [ -n "$host" ] && break; sleep 1
  done
  if [ -n "${host:-}" ]; then
    echo $pid > "$dir/$tag.pid"
    echo "$(date -u +%FT%TZ) $(date +%s%3N) start kind=cloudflare addr=$host" >> "$dir/$tag.tunnel-events.log"
    echo "kind=cloudflare addr=$host"; exit 0
  fi
  kill $pid 2>/dev/null
fi
echo "$(date -u +%FT%TZ) no tunnel could be started" >> "$dir/$tag.tunnel-events.log"
exit 1
