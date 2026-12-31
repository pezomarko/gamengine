#!/usr/bin/env bash
# Clippy for the PS4 target (docs/PS4.md 9): the client and the console probe, with the gm-ps4
# crate under both, built as ps4/client/build.sh builds them, warnings as errors. The desktop's and
# the browser's clippy never see this code (it is cfg(target_vendor = "sony")). In the client's
# image (ps4/client/image.sh); a target directory of its own (/work/build/clippy).
#   ps4/client/clippy.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
work="${PS4_CLIENT_WORK:-$HOME/ps4dev/gm-port/client/work}"
nightly="$(sed -n 1p "$here/../rust/NIGHTLY")"
export PS4_GPU_IMAGE="gm-ps4-client:${nightly#nightly-}" PS4_GPU_WORK="$work"
"$here/../gpu/run.sh" sh -c "CARGO_PROFILE_RELEASE_LTO=off GM_PS4_TARGET_DIR=/work/build/clippy \
  /src/ps4/gpu/build.sh --cmd clippy -p gm-client -- -D warnings -D clippy::ignore_without_reason"
"$here/../gpu/run.sh" sh -c "/src/ps4/gpu/build.sh --cmd clippy --dir ps4/client/probe -- -D warnings"
echo "clippy.sh: the client and the probe are clean for the PS4"
