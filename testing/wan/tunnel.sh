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
# Every event also goes to stderr, so it shows in the job log (artifacts cannot always be fetched for diagnosis).
note() { echo "$(date -u +%FT%TZ) $(date +%s%3N) $*" | tee -a "$dir/$tag.tunnel-events.log" >&2; }
PINGGY_FP="SHA256:nFd5rfJMGuZXvfeRzJ/BtT3TfksAxTWMajcrHRcI7AM"   # https://pinggy.io/ FAQ, "SSH host key fingerprint"
kh="$dir/pinggy_known_hosts"
for scan in 1 2 3; do
  [ -s "$kh" ] && break
  ssh-keyscan -T 15 -p 443 -t rsa free.pinggy.io 2> "$kh.err" > "$kh.tmp" || true
  seen=$(ssh-keygen -lf "$kh.tmp" 2>&1 | head -1)
  if grep -q "$PINGGY_FP" <<<"$seen"; then mv "$kh.tmp" "$kh"; note "pinggy host key ok ($PINGGY_FP)"; else
    note "pinggy host key scan $scan: expected $PINGGY_FP, got: ${seen:-nothing} $(tail -c 200 "$kh.err" | tr '\n' ' ')"; rm -f "$kh.tmp"; sleep 5; fi
done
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
      note "start kind=pinggy try=$try addr=$addr"
      echo "kind=pinggy addr=$addr"; exit 0
    fi
    kill $pid 2>/dev/null
    note "pinggy try $try failed: $(tail -c 400 "$log" | tr '\n' ' ')"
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
    note "start kind=cloudflare addr=$host"
    echo "kind=cloudflare addr=$host"; exit 0
  fi
  note "cloudflare quick tunnel gave no address: $(tail -c 600 "$log" | tr '\n' ' ')"
  kill $pid 2>/dev/null
fi
note "no tunnel could be started"
exit 1
