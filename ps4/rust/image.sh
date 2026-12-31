#!/usr/bin/env bash
# Builds the image of ps4/rust/docker/Dockerfile with the nightly of ps4/rust/NIGHTLY, tagged
# gm-ps4-rust:<nightly date>. Nothing is installed on the host.
#   ps4/rust/image.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
nightly="$(sed -n 1p "$here/NIGHTLY")"
tag="gm-ps4-rust:${nightly#nightly-}"
docker build --build-arg NIGHTLY="$nightly" -t "$tag" "$here/docker"
echo "image.sh: built $tag"
