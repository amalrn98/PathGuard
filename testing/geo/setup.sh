#!/usr/bin/env bash
# Prepare one test sandbox (Vercel Sandbox, docs/GEO.md). Run as root from the repository checkout.
#   setup.sh SHORT_SHA SHA256 ROLE LABEL
# Downloads the test bed binary for SHORT_SHA from the testbed-bin pre-release, refuses it unless its SHA-256 equals
# SHA256 (taken from SHA256SUMS by the operator, not from the sandbox), installs the ssh client for the Pinggy tunnel,
# and records where the sandbox runs. Everything goes to /opt/pg.
set -euo pipefail
short=$1; want=$2; role=$3; label=$4
d=/opt/pg; mkdir -p "$d/out"
curl -fsSL --retry 3 -o "$d/pathguard" \
  "https://github.com/amalrn98/PathGuard/releases/download/testbed-bin/pathguard-linux-x86_64-$short"
got=$(sha256sum "$d/pathguard" | cut -d' ' -f1)
[ "$got" = "$want" ] || { echo "binary sha256 mismatch: got $got, want $want" >&2; exit 1; }
chmod +x "$d/pathguard"
command -v ssh > /dev/null || { apt-get update -qq && apt-get install -y -qq openssh-client > /dev/null; }
command -v python3 > /dev/null || { apt-get update -qq && apt-get install -y -qq python3 > /dev/null; }
{ echo "role=$role label=$label date_utc=$(date -u +%FT%TZ) testbed=vercel-sandbox"; uname -a; "$d/pathguard" version
  echo "binary_sha256=$got commit_short=$short"
  curl -s --max-time 10 https://ipinfo.io/json | grep -E '"(ip|city|region|country|org)"' | grep -v '"ip"' || true
} > "$d/out/environment.txt"
cat "$d/out/environment.txt"
