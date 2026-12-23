#!/usr/bin/env bash
# Blender for the art pipelines: 3.3.1, headless, the build every committed model was made
# with, named by its digest and never by a tag (a tag can be moved under us).
#
#   scripts/art/blender.sh SCRIPT.py [ARG ...]      = blender -b --python SCRIPT.py -- ARG ...
#
# Runs in Docker, as the caller, without a network. Three directories are mounted at their
# own paths, so a script is given the same absolute paths its caller sees: scripts/art and
# the art cache ($GM_ART_CACHE) read-only, the work directory ($GM_ART_WORK, required)
# writable. Nothing else of the machine is visible to it.
#
# Without Docker: GM_BLENDER=/path/to/blender runs that binary instead (the official
# blender-3.3.1-linux-x64 build). The committed files were made with the image; that
# another build of 3.3.1 gives the same bytes is not proven (CONTENT.md 7.4).
set -euo pipefail
IMAGE='nytimes/blender@sha256:a9def1b911a226c027a3c2c7fabb0d46cf088aeb52b3b0b5be679083515670b7'
ART="$(cd "$(dirname "$0")" && pwd)"
CACHE="${GM_ART_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/gamengine/art}"
WORK="$(cd "${GM_ART_WORK:?blender.sh: set GM_ART_WORK to the work directory}" && pwd)"

if [[ "${1:-}" == "--image" ]]; then echo "$IMAGE"; exit 0; fi
script="${1:?blender.sh: which script}"; shift
if [[ -n "${GM_BLENDER:-}" ]]; then
  cd "$WORK"
  exec "$GM_BLENDER" -b --python "$script" -- "$@"
fi
exec docker run --rm --network none --user "$(id -u):$(id -g)" \
  -v "$ART:$ART:ro" -v "$CACHE:$CACHE:ro" -v "$WORK:$WORK" -w "$WORK" \
  "$IMAGE" blender -b --python "$script" -- "$@"
