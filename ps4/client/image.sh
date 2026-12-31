#!/usr/bin/env bash
# Builds the client's image (ps4/client/docker/Dockerfile): stage 2's gm-ps4-gpu:<nightly date>
# (ps4/gpu/image.sh) plus clippy, tagged gm-ps4-client:<nightly date>. Nothing is installed on the
# host. ps4/client/clippy.sh uses it.
#   ps4/client/image.sh [DOCKER-BUILD-ARGS...]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
nightly="$(sed -n 1p "$here/../rust/NIGHTLY")"
base="gm-ps4-gpu:${nightly#nightly-}"
tag="gm-ps4-client:${nightly#nightly-}"
docker image inspect "$base" >/dev/null 2>&1 || { echo "image.sh: no $base: run ps4/gpu/image.sh first" >&2; exit 1; }
docker build --build-arg BASE="$base" --build-arg NIGHTLY="$nightly" -t "$tag" "$@" "$here/docker"
echo "image.sh: built $tag"
