#!/usr/bin/env bash
# Builds the game's client for the PS4 (docs/PS4.md 9): stage 2's image and tools (ps4/gpu: stage
# 1's standard library, the wgpu-hal patch, the kit's link through rustc) with the client's own
# main shim (ps4/client/client_main.c), its folder on the console /data/gm-port/client. Runs on the
# host; the build runs in the image (ps4/gpu/run.sh), in the client's work folder
# ($PS4_CLIENT_WORK, default ~/ps4dev/gm-port/client/work, mounted at /work).
#   ps4/client/build.sh [--lto] [--check] [--probe]
#     (no flag)  the release profile without LTO (stage 2's): /work/build/game,
#                the eboot in OUT/gm-client/eboot.bin
#     --lto      the workspace's release profile as it is (fat LTO): /work/build/game-lto,
#                the eboot in OUT/gm-client-lto/eboot.bin
#     --check    cargo check only (no link)
#     --probe    the console probe (ps4/client/probe: gm-ps4's calls without the game), without
#                LTO: /work/build/probe, the eboot in OUT/gm-console-probe/eboot.bin
# OUT is $PS4_CLIENT_WORK/out. The link's checks (thread-local segment, imports, orphans) are
# stage 2's kit-link.sh's. A fat-LTO link takes several GB: free memory is printed first.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
work="${PS4_CLIENT_WORK:-$HOME/ps4dev/gm-port/client/work}"
lto=0
cmd=build
what="-p gm-client"
for a in "$@"; do
  case "$a" in
    --lto) lto=1 ;;
    --check) cmd=check ;;
    --probe) what="--dir ps4/client/probe" ;;
    *) echo "usage: $0 [--lto] [--check] [--probe]" >&2; exit 2 ;;
  esac
done
mkdir -p "$work"
free -g | awk 'NR == 2 { print "build.sh: memory free " $4 " GB, available " $7 " GB" }'
if [[ "$what" == --dir* ]]; then
  env_lto="GM_PS4_OUT_DIR=/work/out/gm-console-probe"
elif ((lto)); then
  env_lto="GM_PS4_TARGET_DIR=/work/build/game-lto GM_PS4_OUT_DIR=/work/out/gm-client-lto"
else
  env_lto="CARGO_PROFILE_RELEASE_LTO=off GM_PS4_OUT_DIR=/work/out/gm-client"
fi
PS4_GPU_WORK="$work" exec "$here/../gpu/run.sh" sh -c "$env_lto GM_PS4_LINKER=/src/ps4/gpu/ld-kit.sh \
  GM_PS4_SHIM_NAME=client GM_PS4_MAIN_SHIM=/src/ps4/client/client_main.c \
  /src/ps4/gpu/build.sh --cmd $cmd $what"
