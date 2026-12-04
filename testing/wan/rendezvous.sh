#!/usr/bin/env bash
# Rendezvous between the jobs of one workflow run through artifacts of that run (issue #22).
#   rendezvous.sh wait NAME DIR [TIMEOUT_S] [ABORT_NAME]   wait until artifact NAME exists, download it into DIR;
#                                             give up at once if artifact ABORT_NAME appears (exit 3)
#   rendezvous.sh has NAME                    exit 0 if artifact NAME exists now
# Needs GH_TOKEN with actions:read, GITHUB_REPOSITORY and GITHUB_RUN_ID.
set -euo pipefail
cmd=$1; name=$2
has() {
  gh api "repos/${GITHUB_REPOSITORY}/actions/runs/${GITHUB_RUN_ID}/artifacts?per_page=100" --jq '.artifacts[].name' 2>/dev/null \
    | grep -qx "$1"
}
case "$cmd" in
  has) has "$name" ;;
  wait)
    dir=$3; timeout=${4:-900}; abort=${5:-}; t0=$(date +%s)
    until has "$name"; do
      if [ -n "$abort" ] && has "$abort"; then echo "rendezvous: $abort published, giving up on $name" >&2; exit 3; fi
      [ $(( $(date +%s) - t0 )) -ge "$timeout" ] && { echo "rendezvous: $name not seen after ${timeout}s" >&2; exit 1; }
      sleep 5
    done
    for _ in 1 2 3; do gh run download "$GITHUB_RUN_ID" -R "$GITHUB_REPOSITORY" -n "$name" -D "$dir" && exit 0; sleep 5; done
    exit 1 ;;
  *) echo "usage: rendezvous.sh wait NAME DIR [TIMEOUT] | has NAME" >&2; exit 2 ;;
esac
