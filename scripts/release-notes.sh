#!/usr/bin/env bash
# Print the release notes for VERSION: a fixed header, then the CHANGELOG.md section "## [VERSION]".
# Fails if the section is missing or empty. Usage: scripts/release-notes.sh VERSION
set -euo pipefail
v=${1:?version}
cd "$(dirname "$0")/.."
section=$(awk -v v="$v" '
  index($0, "## [" v "]") == 1 { on = 1; next }
  on && /^## \[/ { exit }
  on { print }
' CHANGELOG.md)
if [ -z "$(echo "$section" | tr -d '[:space:]')" ]; then
  echo "CHANGELOG.md has no section '## [$v]'" >&2
  exit 1
fi
pre=""
case "$v" in *-*) pre=" This is a pre-release." ;; esac
cat <<HEAD
PathGuard $v.$pre **Unaudited**: no independent security review yet (issue #21). Do not use it to protect real
secrets.

Binaries for Linux x86_64 and aarch64 (glibc 2.36 or later), built twice on separate runners in
\`rust:1.97.1-slim-bookworm\` (pinned by digest) with identical results; check them with
\`sha256sum --check --ignore-missing SHA256SUMS\`. How to rebuild them yourself: \`docs/RELEASE.md\`.
Container image: \`ghcr.io/amalrn98/pathguard:$v\` (linux/amd64 and linux/arm64). Deployment: \`docs/DEPLOYMENT.md\`.

HEAD
echo "$section"
