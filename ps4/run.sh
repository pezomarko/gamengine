#!/usr/bin/env bash
# Runs a command in the PS4 build image as the calling user (docs/PS4.md 2). Mounted: the kit
# folder ($PS4_KIT_DIR, default ~/ps4dev/gm-port/kit) at /kit, this checkout's ps4/ read-only at
# /port, and each -r HOST:INSIDE read-only. Nothing else of the host: not the home directory, not
# the Docker socket; no --privileged, no capabilities, the default bridge network (the kit's
# scripts download their sources). The machine is shared: $PS4_JOBS cores (12) and 32 GB.
#   ps4/run.sh [-r HOST:INSIDE]... [-w DIR] CMD [ARG...]
# Environment: PS4_IMAGE, PS4_KIT_DIR, PS4_JOBS, PS4_MEMORY (32g); KIT_TEST_VERSION and the
# variables PS4_PASS_ENV names are passed in.
set -euo pipefail
# shellcheck source=ps4/env.sh
. "$(dirname "$0")/env.sh"
mounts=(-v "$PS4_KIT_DIR:/kit" -v "$PS4_PORT_DIR:/port:ro")
workdir=/home/ps4
while (($#)); do
  case "$1" in
    -r) mounts+=(-v "$2:ro"); shift 2 ;;
    -w) workdir="$2"; shift 2 ;;
    *) break ;;
  esac
done
(($#)) || { echo "run.sh: which command?" >&2; exit 2; }
[[ -d "$PS4_KIT_DIR" ]] || { echo "run.sh: no kit folder at $PS4_KIT_DIR" >&2; exit 2; }
tty=()
[[ -t 0 && -t 1 ]] && tty=(-it)
# The settings the scripts inside read, passed through when set: KIT_TEST_VERSION and those named
# in PS4_PASS_ENV.
envs=()
for v in KIT_TEST_VERSION ${PS4_PASS_ENV:-}; do
  [[ -n "${!v+x}" ]] && envs+=(-e "$v=${!v}")
done
exec docker run --rm "${tty[@]}" --user "$(id -u):$(id -g)" --cap-drop ALL \
  --security-opt no-new-privileges --cpus "$PS4_JOBS" --memory "${PS4_MEMORY:-32g}" \
  --memory-swap "${PS4_MEMORY:-32g}" -e JOBS="$PS4_JOBS" -e PS4_JOBS="$PS4_JOBS" "${envs[@]}" "${mounts[@]}" \
  -w "$workdir" "$PS4_IMAGE" "$@"
