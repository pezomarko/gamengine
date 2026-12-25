#!/usr/bin/env bash
# The land, walked (docs/WORLD.md 8, docs/BUILDING.md "Land"): the test pair, Quarry Hills and
# the City, built into target/land/pair if it is not there, and the native client started
# offline on it at the fork of the roads, in the third person.
#
#   scripts/dev/land.sh [--sound] [--build] [--at X,Y,Z,YAW] [-- CLIENT ARGS...]
#
#   --sound       let the client sound (without it the run is muted: a settings file of
#                 its own with `mute = true`)
#   --build       build the land again even if target/land/pair is there (after a change
#                 of the generator or its inputs)
#   --at X,Y,Z,YAW   start there (units, the body's origin; yaw in degrees, 270 is south)
#                 in place of the fork. Z is the body's middle: the ground and 24.
#   after --      anything else the client takes: --software, --size 1920x1080,
#                 --land-far UNITS (how far the land is drawn; 160000 on a GPU),
#                 --land-cell PIXELS (how fine the far ground is; 8), --report ...
#
# W, A, S, D walk, the mouse looks, Space jumps, Esc gives the pointer back. The land is
# read once, about the start: 5 km from the fork is all of the pair.
set -euo pipefail
R="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$R"
LAND="$R/target/land/pair"
# The fork of the roads, looking down the North Road to the gate (W5's view T02).
AT="-2208,82880,3882,271.5"
SOUND=0
BUILD=0
EXTRA=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --sound) SOUND=1 ;;
    --mute) SOUND=0 ;;
    --build) BUILD=1 ;;
    --at) AT="${2:?--at needs X,Y,Z,YAW}"; shift ;;
    --) shift; EXTRA=("$@"); break ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "land: unknown argument $1 (client arguments go after --)" >&2; exit 2 ;;
  esac
  shift
done
if [[ "$BUILD" == 1 || ! -f "$LAND/land.gmlm" ]]; then
  cargo run --release -q -p gm-tools --locked -- land build pair --out "$LAND"
fi
cargo build --release -q -p gm-client --locked
SETTINGS="$R/target/land/settings.toml"
if [[ "$SOUND" == 1 ]]; then
  : >"$SETTINGS"
else
  echo 'mute = true' >"$SETTINGS"
fi
exec "$R/target/release/gm-client" --offline --land "$LAND" --start "$AT" --third-person \
  --settings "$SETTINGS" "${EXTRA[@]}"
