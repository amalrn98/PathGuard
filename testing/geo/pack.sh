#!/usr/bin/env bash
# Pack /opt/pg/out (no key files) and serve it on port 8080 under an unguessable path, for geo-collect.yml.
# Prints "path=/<random>/results.tar.gz sha256=<hex>". Run as root.
set -euo pipefail
d=/opt/pg; r=$(head -c 16 /dev/urandom | od -An -tx1 | tr -d ' \n')
mkdir -p "$d/pub/$r"
find "$d/out" -name '*.key' -delete
tar -czf "$d/pub/$r/results.tar.gz" -C "$d/out" .
sha=$(sha256sum "$d/pub/$r/results.tar.gz" | cut -d' ' -f1)
nohup python3 -m http.server 8080 --directory "$d/pub" > /dev/null 2>&1 &
sleep 1
echo "path=/$r/results.tar.gz sha256=$sha"
