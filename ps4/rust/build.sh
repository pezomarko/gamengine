#!/usr/bin/env bash
# Builds a crate for the PS4 with the standard library built from the patched sources
# (patches/apply.sh makes them in /work/src). Runs in the image; the target directory is
# /work/build/NAME unless CARGO_TARGET_DIR says otherwise.
#   ps4/rust/build.sh CRATE_DIR [CARGO BUILD ARGS...]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
dir="$1"
shift
[[ -d /work/src/library ]] || { echo "build.sh: no /work/src: run ps4/rust/patches/apply.sh first" >&2; exit 2; }
export __CARGO_TESTS_ONLY_SRC_ROOT=/work/src/library
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/work/build/$(basename "$dir")}"
cd "$dir"
exec cargo build --release -Zjson-target-spec -Zbuild-std=std,panic_abort \
  --target "$here/targets/x86_64-sony-ps4.json" --config "$here/cargo-ps4.toml" "$@"
