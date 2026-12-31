#!/usr/bin/env bash
# Builds the stage 2 image of ps4/gpu/docker/Dockerfile (the kit's image ps4kit:1 plus the nightly of
# ps4/rust/NIGHTLY), tagged gm-ps4-gpu:<nightly date>. ps4kit:1 must exist (ps4/image.sh). Nothing is
# installed on the host.
#   ps4/gpu/image.sh [DOCKER-BUILD-ARGS...]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
nightly="$(sed -n 1p "$here/../rust/NIGHTLY")"
tag="gm-ps4-gpu:${nightly#nightly-}"
docker image inspect ps4kit:1 >/dev/null 2>&1 || { echo "image.sh: no ps4kit:1: run ps4/image.sh first" >&2; exit 1; }
docker build --build-arg NIGHTLY="$nightly" -t "$tag" "$@" "$here/docker"
docker run --rm "$tag" sh -c 'rustc -vV | sed -n "1p;/LLVM/p"; clang --version | sed -n 1p; ld.lld --version; cmake --version | sed -n 1p'
echo "image.sh: built $tag"
