#!/usr/bin/env bash
# Runs a command in the stage 2 image (ps4/gpu/image.sh) as the calling user. Mounted, and nothing
# else of the host (not the home directory, not the Docker socket; no --privileged, no
# capabilities):
#   /src            this checkout, read-only (the game's tree, ps4/rust, ps4/gpu)
#   /work           stage 2's work folder: $PS4_GPU_WORK, default ~/ps4dev/gm-port/gpu/work (the
#                   patched library and crates, build trees, cargo's caches, packages)
#   /kit            the kit's folder, read-only ($PS4_KIT_DIR, default ~/ps4dev/gm-port/kit): the
#                   image's ~/ps4-kit and ~/ps4kit-build point into it (the kit's CMake, its built
#                   sysroot and Mesa)
#   /opt/openorbis  the official OpenOrbis v0.5.4, read-only, for the stage 1 scripts
#   -r HOST:INSIDE  more, read-only
# The machine is shared: 12 build jobs, 12 cores, 24 GB.
#   ps4/gpu/run.sh [-r HOST:INSIDE]... [-w DIR] CMD [ARG...]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
src="$(cd "$here/../.." && pwd)"
nightly="$(sed -n 1p "$here/../rust/NIGHTLY")"
image="${PS4_GPU_IMAGE:-gm-ps4-gpu:${nightly#nightly-}}"
work="${PS4_GPU_WORK:-$HOME/ps4dev/gm-port/gpu/work}"
kit="${PS4_KIT_DIR:-$HOME/ps4dev/gm-port/kit}"
oo="${OO_PS4_TOOLCHAIN_HOST:-$HOME/ps4dev/toolchain/OpenOrbis/PS4Toolchain}"
mkdir -p "$work/cargo-home"
args=(-v "${src}:/src:ro" -v "${work}:/work" -v "${kit}:/kit:ro" -v "${oo}:/opt/openorbis:ro")
workdir=/src/ps4/gpu
while (($#)); do
  case "$1" in
    -r) args+=(-v "${2}:ro"); shift 2 ;;
    -w) workdir="$2"; shift 2 ;;
    *) break ;;
  esac
done
(($#)) || { echo "run.sh: which command?" >&2; exit 2; }
tty=()
[[ -t 0 && -t 1 ]] && tty=(-it)
exec docker run --rm "${tty[@]}" --user "$(id -u):$(id -g)" --cap-drop ALL \
  --security-opt no-new-privileges --cpus 12 --memory 24g --memory-swap 24g \
  -e CARGO_BUILD_JOBS=12 -e JOBS=12 "${args[@]}" -w "$workdir" "$image" "$@"
