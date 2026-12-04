#!/usr/bin/env bash
# Run the receiver image as documented in docs/DEPLOYMENT.md and test it end to end.
# Usage: packaging/test/container-smoke.sh IMAGE OUTDIR   (needs docker and sudo, as on a CI runner)
set -euo pipefail
img=$1
out=$2
here=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$out"
work=$(mktemp -d)
name=pathguard-smoke-$$
cleanup() { docker rm -f "$name" >/dev/null 2>&1 || true; sudo rm -rf "$work"; }
trap cleanup EXIT
fail() { echo "FAIL: $*" >&2; docker logs "$name" >&2 || true; exit 1; }
id_of() { sed -n 's/^public identity: \([0-9a-f]\{64\}\).*/\1/p' "$1"; }
me="$(id -u):$(id -g)"

echo "== image"
docker image inspect -f 'size={{.Size}} user={{.Config.User}} arch={{.Architecture}}' "$img" | tee "$out/image.txt"
docker run --rm "$img" version | tee -a "$out/image.txt"
[ "$(docker image inspect -f '{{.Config.User}}' "$img")" = "65532:65532" ] || fail "image user"

echo "== keys and config"
mkdir -p "$work/etc" "$work/data" "$work/client"
chmod 0777 "$work/etc"
docker run --rm -u 65532:65532 -v "$work/etc:/k" "$img" keygen /k/receiver.key > "$work/recv.txt"
chmod 0755 "$work/etc"
recv_id=$(id_of "$work/recv.txt")
docker run --rm -u "$me" -v "$work/client:/c" "$img" keygen /c/sender.key > "$work/sender.txt"
echo "$(id_of "$work/sender.txt")" > "$work/etc/allow.txt"
cp "$here/packaging/container/recv.toml" "$work/etc/recv.toml"
sudo chown 65532:65532 "$work/data"

echo "== run"
docker run -d --name "$name" -p 127.0.0.1:9100:9100 \
  -v "$work/etc:/etc/pathguard:ro" -v "$work/data:/var/lib/pathguard" \
  --read-only --cap-drop ALL --security-opt no-new-privileges "$img" > /dev/null
status=
for _ in $(seq 1 60); do
  status=$(docker inspect -f '{{.State.Health.Status}}' "$name")
  [ "$status" = healthy ] && break
  [ "$(docker inspect -f '{{.State.Running}}' "$name")" = true ] || fail "container exited"
  sleep 2
done
[ "$status" = healthy ] || fail "not healthy: $status"
echo "health: $status" | tee "$out/health.txt"

echo "== deliver"
docker run --rm --network host -u "$me" -v "$work/client:/c" "$img" send --receiver "$recv_id" \
  --identity /c/sender.key --path a=127.0.0.1:9100 --message "container smoke" --policy baseline \
  | tee "$out/send.txt" || fail "send failed"
[ "$(sudo sh -c "cat $work/data/inbox/payload-*.bin")" = "container smoke" ] || fail "payload content"

echo "== logs"
docker logs "$name" > "$out/logs.txt" 2>&1
python3 - "$out/logs.txt" <<'PY'
import json, sys
lines = [l for l in open(sys.argv[1]) if l.strip()]
events = [json.loads(l)["event"] for l in lines]
assert "delivered" in events, events
print(f"{len(lines)} log lines, all JSON: {events}")
PY
echo "PASS: container smoke test"
