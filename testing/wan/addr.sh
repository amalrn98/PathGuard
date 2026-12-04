#!/usr/bin/env bash
# Turn the rendezvous files into sender-side addresses (issue #22). Prints export lines to source:
#   source <(addr.sh RV_FILE CRV_FILE LOCAL_RECV_PORT LOCAL_CANARY_PORT OUTDIR)
# A Pinggy tunnel is used as host:port directly. A Cloudflare quick tunnel needs `cloudflared access tcp` on this
# machine, listening on the given local port (started once, reused if already listening).
# The canary reporting key goes to a file outside OUTDIR, so it is never published with the logs.
set -euo pipefail
rv=$1; crv=$2; lr=$3; lc=$4; out=$5
mkdir -p "$out"
get() { sed -n "s/^.*\b$1=\([^ ]*\).*$/\1/p" "$2" | head -1; }
local_end() { # kind addr port -> address to use
  if [ "$1" = pinggy ]; then echo "$2"; return; fi
  if ! bash -c "exec 3<>/dev/tcp/127.0.0.1/$3" 2>/dev/null; then
    [ -x ./cloudflared ] || { gh release download -R cloudflare/cloudflared --pattern cloudflared-linux-amd64 -O cloudflared >&2 && chmod +x cloudflared; }
    nohup ./cloudflared access tcp --hostname "$2" --url "127.0.0.1:$3" > "$out/cloudflared-access-$3.log" 2>&1 &
    sleep 3
  fi
  echo "127.0.0.1:$3"
}
tun=$(local_end "$(get kind "$rv")" "$(get addr "$rv")" "$lr")
can=$(local_end "$(get kind "$crv")" "$(get addr "$crv")" "$lc")
keyfile="$HOME/wan-canary.key"
get key "$crv" > "$keyfile"; chmod 600 "$keyfile"
{ echo "receiver: $(get kind "$rv") $(get addr "$rv") -> $tun"; echo "receiver_pub: $(get pub "$rv")"
  echo "canary: $(get kind "$crv") $(get addr "$crv") -> $can"; } > "$out/addresses.txt"
echo "export TUN=$tun RECV_PUB=$(get pub "$rv") CANARY_ADDR=$can CANARY_KEY=$keyfile BAIT_BASE=http://$can"
