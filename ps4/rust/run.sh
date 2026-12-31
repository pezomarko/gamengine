#!/usr/bin/env bash
# Runs a command in the image of ps4/rust/image.sh as the calling user. Mounted, and nothing else
# of the host (not the home directory, not the Docker socket; no --privileged, no capabilities):
#   /src            this checkout (the game's tree and ps4/rust)
#   /work           the big things: $PS4_RUST_WORK, default ~/ps4dev/gm-port/rust (the patched
#                   library, build trees, cargo's caches, packages)
#   /opt/openorbis  the OpenOrbis toolchain, read-only ($OO_PS4_TOOLCHAIN_HOST)
#   -r HOST:INSIDE  more, read-only;  -p PORT  published (the PC side of the self-test)
# The machine is shared: 8 build jobs, 8 cores, 24 GB.
#   ps4/rust/run.sh [-r HOST:INSIDE]... [-p PORT]... [-w DIR] CMD [ARG...]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
src="$(cd "$here/../.." && pwd)"
nightly="$(sed -n 1p "$here/NIGHTLY")"
image="${PS4_RUST_IMAGE:-gm-ps4-rust:${nightly#nightly-}}"
work="${PS4_RUST_WORK:-$HOME/ps4dev/gm-port/rust}"
oo="${OO_PS4_TOOLCHAIN_HOST:-$HOME/ps4dev/toolchain/OpenOrbis/PS4Toolchain}"
mkdir -p "$work/cargo-home"
args=(-v "${src}:/src" -v "${work}:/work" -v "${oo}:/opt/openorbis:ro")
workdir=/src/ps4/rust
while (($#)); do
  case "$1" in
    -r) args+=(-v "${2}:ro"); shift 2 ;;
    -p) args+=(-p "${2}:${2}" -p "${2}:${2}/udp"); shift 2 ;;
    -w) workdir="$2"; shift 2 ;;
    *) break ;;
  esac
done
(($#)) || { echo "run.sh: which command?" >&2; exit 2; }
tty=()
[[ -t 0 && -t 1 ]] && tty=(-it)
exec docker run --rm "${tty[@]}" --user "$(id -u):$(id -g)" --cap-drop ALL \
  --security-opt no-new-privileges --cpus 8 --memory 24g --memory-swap 24g \
  -e CARGO_BUILD_JOBS=8 "${args[@]}" -w "$workdir" "$image" "$@"
