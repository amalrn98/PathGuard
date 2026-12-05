#!/usr/bin/env bash
# The container image and the release binaries must be built with the same pinned Rust image. Dependabot updates the
# Dockerfile on its own, so this check fails until release.yml (RUST_IMAGE and the build container) follows.
set -euo pipefail
cd "$(dirname "$0")/.."
docker_img=$(sed -nE 's/^FROM ([^ ]+) AS build$/\1/p' Dockerfile)
env_img=$(sed -nE 's/^  RUST_IMAGE: (.+)$/\1/p' .github/workflows/release.yml)
job_imgs=$(sed -nE 's/^      image: (docker\.io\/library\/rust:.+)$/\1/p' .github/workflows/release.yml | sort -u)
for v in "$docker_img" "$env_img" "$job_imgs"; do
  if [ -z "$v" ]; then echo "could not find the builder image in Dockerfile or release.yml" >&2; exit 1; fi
done
case "$docker_img" in *@sha256:*) ;; *) echo "Dockerfile builder image is not pinned by digest: $docker_img" >&2; exit 1;; esac
if [ "$docker_img" != "$env_img" ] || [ "$docker_img" != "$job_imgs" ]; then
  echo "builder images differ:" >&2
  echo "  Dockerfile:             $docker_img" >&2
  echo "  release.yml RUST_IMAGE: $env_img" >&2
  echo "  release.yml container:  $job_imgs" >&2
  exit 1
fi
echo "Dockerfile and release.yml use the same builder image: $docker_img"
