#!/usr/bin/env bash
# Builds for the PC (x86_64-unknown-linux-gnu) what stage 2 compares the console with
# (ps4/gpu/README.md): the probe's PC side, or the game's client for the reference frame. In a copy
# of the checkout of its own (/work/game-host, refreshed each time), with the checkout's own lock
# (--locked), the image's nightly (the last 1.97.0-nightly: the language and library of the pinned
# 1.97), no PS4 patch. The programs run on the host (they find the host's Vulkan, lavapipe with
# --software). Runs in the image:
#   ps4/gpu/run.sh /src/ps4/gpu/build-host.sh [--dir REL] [CARGO BUILD ARGS...]
# The target directory is /work/build/host-<folder's name> (host-game for the workspace).
set -euo pipefail
game=/work/game-host
rel=.
if [[ "${1:-}" == --dir ]]; then rel="$2"; shift 2; fi
mkdir -p "$game"
tar -C /src --exclude=./target --exclude=./.git --exclude='./ps4/rust/selftest/target' -cf - . | tar -C "$game" -xf -
name="$(basename "$rel")"
[[ "$rel" == . ]] && name=game
export CARGO_TARGET_DIR="/work/build/host-$name"
cd "$game/$rel"
exec cargo build --release --locked "$@"
