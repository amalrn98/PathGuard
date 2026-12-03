#!/usr/bin/env bash
# Merge the per-topology parts of a bench run into one directory per profile, for analyze.py and split_analysis.py.
# usage: merge_parts.sh RUN_DIR OUT_DIR
#   RUN_DIR holds <profile>-<part>/<profile>/ as published on bench-results-<run>-<profile>-<part> branches.
set -euo pipefail
RUN=${1:?run dir}; OUT=${2:?out dir}
mkdir -p "$OUT"
for partdir in "$RUN"/*-*/; do
  name=$(basename "$partdir"); profile=${name%%-*}; part=${name#*-}
  src="$partdir$profile"; [ -d "$src/cells" ] || continue
  dst="$OUT/$profile"; mkdir -p "$dst/cells"
  cp -r "$src/cells/." "$dst/cells/"
  for f in "$src"/receiver*.log; do [ -e "$f" ] && cp "$f" "$dst/$(basename "${f%.log}")-$part.log"; done
  [ -e "$dst/environment.txt" ] || cp "$src/environment.txt" "$dst/environment.txt"
  [ -e "$dst/control.txt" ] || cp "$src/control.txt" "$dst/control.txt" 2>/dev/null || true
  if [ -e "$src/pcap_checks.csv" ]; then
    [ -e "$dst/pcap_checks.csv" ] || head -1 "$src/pcap_checks.csv" > "$dst/pcap_checks.csv"
    tail -n +2 "$src/pcap_checks.csv" >> "$dst/pcap_checks.csv"
  fi
done
