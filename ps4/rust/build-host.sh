#!/usr/bin/env bash
# Builds crates of the game for the PC (Linux) in the image, in a copy of the checkout
# (/work/game-host), with the checkout's Cargo.lock as it is (--locked): the PC side of the PS4
# tests (gm-server's zone, gm-bot on the PC first). The nightly builds them; the desktop build
# proper stays the repo's own business (Rust 1.97, rust-toolchain.toml).
#   ps4/rust/run.sh /src/ps4/rust/build-host.sh [CARGO BUILD ARGS...]   e.g. -p gm-server
# Binaries: /work/build/host-game/release/.
set -euo pipefail
game=/work/game-host
mkdir -p "$game"
tar -C /src --exclude=./target --exclude=./.git -cf - . | tar -C "$game" -xf -
cd "$game"
CARGO_TARGET_DIR=/work/build/host-game exec cargo build --release --locked "$@"
