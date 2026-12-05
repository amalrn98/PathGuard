#!/usr/bin/env bash
# Print the release notes for VERSION: a fixed header, then the CHANGELOG.md section "## [VERSION]".
# Paragraphs and list items are unwrapped to one line each, because GitHub release pages render single newlines as
# line breaks. Fails if the section is missing or empty. Usage: scripts/release-notes.sh VERSION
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
# Unwrap: a line that continues the previous one (indented continuation of a list item, or a plain paragraph line
# after a non-blank, non-heading line) is joined to it with a space.
body=$(echo "$section" | awk '
  function flush() { if (buf != "") print buf; buf = "" }
  /^[[:space:]]*$/ { flush(); print ""; next }
  /^#/ { flush(); print; next }
  /^- / { flush(); buf = $0; next }
  { sub(/^[[:space:]]+/, ""); if (buf == "") buf = $0; else buf = buf " " $0 }
  END { flush() }
' | cat -s)
pre=""
case "$v" in *-*) pre=" Pre-release." ;; esac
repo="https://github.com/amalrn98/PathGuard"
doc="$repo/blob/v$v"
img=$(sed -nE 's/^  RUST_IMAGE: docker\.io\/library\/([^@]+)@.*$/\1/p' .github/workflows/release.yml)
[ -n "$img" ] || { echo "RUST_IMAGE not found in release.yml" >&2; exit 1; }
cat <<HEAD
> [!WARNING]
> **PathGuard $v.$pre Not independently audited** ([#21]($repo/issues/21)). Do not use it to protect real secrets.

### Install

Linux x86_64 and aarch64 (glibc 2.36 or later). Each binary was built twice on separate runners in \`$img\` (pinned by digest), and both builds were identical ([rebuild it yourself]($doc/docs/RELEASE.md)).

\`\`\`bash
sha256sum --check --ignore-missing SHA256SUMS
docker pull ghcr.io/amalrn98/pathguard:$v      # receiver image, linux/amd64 and linux/arm64
\`\`\`

[Deployment guide]($doc/docs/DEPLOYMENT.md) · [Protocol]($doc/docs/PROTOCOL.md) · [Threat model]($doc/docs/THREAT_MODEL.md) · [Claims and evidence]($doc/assets/CLAIMS.md)

## Changes
HEAD
echo "$body"
