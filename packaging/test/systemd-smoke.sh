#!/usr/bin/env bash
# Install the systemd unit on this host and test it end to end. Meant for a disposable CI runner:
# it writes to /usr/local/bin, /etc/pathguard and /etc/systemd/system.
# Usage: sudo packaging/test/systemd-smoke.sh PATH/TO/pathguard OUTDIR
# Tests: encrypted identity through LoadCredential, health, delivery, refusal of an unlisted sender,
# allow-list reload, JSON logs, restart after a crash, metrics, non-root user. Writes evidence to OUTDIR.
set -euo pipefail
bin=$1
out=$2
here=$(cd "$(dirname "$0")/../.." && pwd)
unit=pathguard-recv.service
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
step() { echo "== $*"; }
fail() { echo "FAIL: $*" >&2; journalctl -u "$unit" --no-pager -n 50 >&2 || true; exit 1; }

wait_healthy() {
  for _ in $(seq 1 60); do
    if pathguard health 127.0.0.1:9101 >/dev/null 2>&1; then return 0; fi
    sleep 1
  done
  fail "receiver not healthy within 60 s"
}

id_of() { sed -n 's/^public identity: \([0-9a-f]\{64\}\).*/\1/p' "$1"; }

send_as() { # key message -> exit code of pathguard send
  set +e
  pathguard send --receiver "$recv_id" --identity "$1" --path a=127.0.0.1:9100 --message "$2" --policy baseline \
    >> "$out/send.txt" 2>&1
  local code=$?
  set -e
  echo "send as $(basename "$1") -> exit $code" | tee -a "$out/send.txt"
  return $code
}

metric() { curl -sf http://127.0.0.1:9101/metrics | awk -v m="$1" '$1 == m { print $2 }'; }

step "install"
install -m 0755 "$bin" /usr/local/bin/pathguard
pathguard version | tee "$out/version.txt"
install -d -m 0755 /etc/pathguard
printf 'systemd smoke test passphrase, CI only\n' > "$work/pass"
pathguard keygen "$work/receiver.key" --passphrase-file "$work/pass" > "$work/recv.txt"
install -m 0600 "$work/receiver.key" /etc/pathguard/receiver.key
install -m 0600 "$work/pass" /etc/pathguard/passphrase
recv_id=$(id_of "$work/recv.txt")
pathguard keygen "$work/alice.key" > "$work/alice.txt"
pathguard keygen "$work/bob.key" > "$work/bob.txt"
alice=$(id_of "$work/alice.txt")
bob=$(id_of "$work/bob.txt")
printf '# senders\n%s # alice\n' "$alice" > /etc/pathguard/allow.txt
chmod 0644 /etc/pathguard/allow.txt
sed 's/^#passphrase_file/passphrase_file/' "$here/packaging/systemd/recv.toml" > /etc/pathguard/recv.toml
sed 's/^#LoadCredential=passphrase/LoadCredential=passphrase/' "$here/packaging/systemd/$unit" > "/etc/systemd/system/$unit"
diff "$here/packaging/systemd/$unit" "/etc/systemd/system/$unit" > "$out/unit-changes.diff" || true

step "verify unit"
systemd-analyze verify "/etc/systemd/system/$unit" 2>&1 | tee "$out/verify.txt"
systemctl daemon-reload
systemctl start "$unit"
wait_healthy
pid=$(systemctl show -p MainPID --value "$unit")
user=$(ps -o user= -p "$pid")
echo "main pid $pid user $user" | tee "$out/process.txt"
[ "$user" != root ] || fail "service runs as root"

step "deliver from an allowed sender"
send_as "$work/alice.key" "systemd smoke 1" || fail "allowed sender not delivered"
inbox=/var/lib/pathguard/inbox
[ "$(cat "$inbox"/payload-*-000001-*.bin)" = "systemd smoke 1" ] || fail "saved payload content"
ls -la "$inbox" > "$out/inbox.txt"

step "refuse a sender that is not on the allow-list"
if send_as "$work/bob.key" "should not arrive"; then fail "unlisted sender delivered"; fi
[ "$(metric 'pathguard_hellos_rejected_total{reason="unauthorized"}')" -ge 1 ] || fail "unauthorized not counted"

step "reload the allow-list"
printf '%s # bob\n' "$bob" >> /etc/pathguard/allow.txt
systemctl reload "$unit"
for _ in $(seq 1 20); do
  journalctl -u "$unit" -o cat --no-pager | grep -q '"event":"allow-list","msg":"reloaded' && break
  sleep 0.5
done
send_as "$work/bob.key" "systemd smoke 2" || fail "bob not delivered after reload"
journalctl -u "$unit" -o cat --no-pager | grep -q '"event":"allow-list","msg":"reloaded' || fail "no reload line"

step "restart after a crash"
systemctl kill -s KILL "$unit"
sleep 3
wait_healthy
newpid=$(systemctl show -p MainPID --value "$unit")
[ "$newpid" != "$pid" ] || fail "no restart"
echo "restarted: pid $pid -> $newpid" | tee -a "$out/process.txt"
send_as "$work/alice.key" "systemd smoke 3" || fail "not delivered after restart"

[ "$(ls "$inbox"/payload-*.bin | wc -l)" = 3 ] || fail "expected 3 saved payloads after the restart"
ls -la "$inbox" > "$out/inbox.txt"

step "metrics"
curl -sf http://127.0.0.1:9101/metrics > "$out/metrics.txt"
[ "$(metric pathguard_payloads_delivered_total)" = 1 ] || fail "delivered counter after restart should be 1"

step "logs are JSON"
journalctl -u "$unit" -o cat --no-pager > "$out/journal.txt"
python3 - "$out/journal.txt" <<'PY'
import json, sys
lines = [l for l in open(sys.argv[1]) if l.strip()]
service = [l for l in lines if l.startswith("{")]
for l in service:
    json.loads(l)
events = [json.loads(l)["event"] for l in service]
assert events.count("delivered") == 3, events
other = [l for l in lines if not l.startswith("{")]
print(f"{len(service)} JSON lines from the receiver, all parse; {events.count('delivered')} delivered;"
      f" {len(other)} other lines (systemd's own)")
PY

step "exposure"
systemd-analyze security "$unit" --no-pager > "$out/security.txt" 2>&1 || true
tail -n 1 "$out/security.txt"
systemctl stop "$unit"
echo "PASS: systemd smoke test"
