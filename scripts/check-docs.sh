#!/usr/bin/env bash
# Checks the public documentation: relative Markdown links resolve, no em dashes, and no internal working notes.
# Archived evidence (assets/tests, assets/research-runs) is excluded: it is kept as recorded.
set -euo pipefail
cd "$(dirname "$0")/.."

files=$(git ls-files '*.md' | grep -vE '^assets/(tests|research-runs)/')
fail=0

# 1. Relative links: [text](path) or [text](path#anchor), not URLs or pure anchors.
for f in $files; do
  dir=$(dirname "$f")
  while IFS= read -r target; do
    path=${target%%#*}
    [ -z "$path" ] && continue
    if [ ! -e "$dir/$path" ]; then
      echo "broken link: $f -> $target"
      fail=1
    fi
  done < <(grep -oE '\]\([^)[:space:]]+\)' "$f" | sed -E 's/^\]\((.*)\)$/\1/' | grep -vE '^(https?:|mailto:|#)' || true)
done

# 2. No em dashes.
if grep -n $'—' $files; then
  echo "em dash found (use commas, colons or separate sentences)"
  fail=1
fi

# 3. No internal working notes in public files.
pattern='session [0-9]|handoff|owner decision|DEPLOYMENT_CHECKPOINT|branch-archive|CLAUDE\.md|the agent'
if grep -n -iE "$pattern" $files; then
  echo "internal working notes found in public documentation"
  fail=1
fi

[ "$fail" -eq 0 ] && echo "docs check passed"
exit "$fail"
