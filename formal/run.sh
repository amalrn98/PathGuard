#!/usr/bin/env bash
# Run every scenario with ProVerif and compare each query result with expected.txt. Exit 1 on any difference.
# Output: out/<scenario>.txt (full ProVerif output) and out/summary.txt.
set -uo pipefail
cd "$(dirname "$0")"
mkdir -p out; : > out/summary.txt; fail=0
{ printf "proverif: "; command -v proverif; opam list --switch=pv proverif 2>/dev/null | tail -1; } >> out/summary.txt || true
for f in s*.pv; do
  s=${f%.pv}
  t0=$(date +%s); timeout 1800 proverif -lib pathguard "$f" > "out/$s.txt" 2>&1; rc=$?; echo "$s: $(( $(date +%s) - t0 )) s" >> out/summary.txt
  mapfile -t res < <(grep -E '^RESULT ' "out/$s.txt" | grep -v '^RESULT (even' | sed -E 's/.* is (true|false)\.$/\1/; t; s/.*cannot be proved.*/unknown/')
  [ $rc -eq 0 ] || { echo "$s: proverif exit $rc" | tee -a out/summary.txt; fail=1; }
  while read -r es eq ev; do
    [ "$es" = "$s" ] || continue
    got=${res[$((eq - 1))]:-missing}
    st=OK; [ "$got" = "$ev" ] || { st=MISMATCH; fail=1; }
    echo "$s query $eq expected $ev got $got $st" | tee -a out/summary.txt
  done < <(grep -v '^#' expected.txt)
done
exit $fail
