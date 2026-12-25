#!/usr/bin/env bash
# The land, walked (docs/WORLD.md 8, docs/BUILDING.md "Land"): the test pair, Quarry Hills and
# the City, built into target/land/pair if it is not there, and the native client started on
# it in the third person: offline at the fork of the roads, or (`online`) welcomed to a zone
# that runs on it.
#
#   scripts/dev/land.sh [--sound] [--build] [--at X,Y,Z,YAW] [-- CLIENT ARGS...]
#   scripts/dev/land.sh online [--sound] [--build] [--port N] [--arrive-at PLACES] [--bots N]
#                              [-- CLIENT ARGS...]
#
#   --sound       let the client sound (without it the run is muted: a settings file of
#                 its own with `mute = true`)
#   --build       build the land again even if target/land/pair is there (after a change
#                 of the generator or its inputs)
#   --at X,Y,Z,YAW   offline: start there (units, the body's origin; yaw in degrees, 270 is
#                 south) in place of the fork. Z is the body's middle: the ground and 24.
#   after --      anything else the client takes: --software, --size 1920x1080,
#                 --land-far UNITS (how far the land is drawn; 160000 on a GPU),
#                 --land-cell PIXELS (how fine the far ground is; 8), --report ...
#
# W, A, S, D walk, the mouse looks, Space jumps, Esc gives the pointer back. Offline the land
# is read once, about the start: 5 km from the fork is all of the pair.
#
# online: a zone on the pair and the client on it, one command (WORLD.md 5 and 8). The zone
# runs alone on 127.0.0.1:PORT (--port, 24541), a character arrives at the North Gate
# (--arrive-at: places of the land by their keys, gm-server's own flag), and N bots wander
# about where they arrive (--bots, 4; 0 nobody). The client finds the land by the name the
# zone says, under target/land, and holds it whole. The zone and the bots end with the
# client; their logs are in target/land/online/. Where this checkout has the play stack on
# land (scripts/dev/land-stack.sh: a hub, a character kept where it left), that is started
# in the lone zone's place and the client goes in through its hub; the stack stays up when
# the client ends (`scripts/dev/land-stack.sh stop`).
set -euo pipefail
R="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$R"
LAND="$R/target/land/pair"
# The fork of the roads, looking down the North Road to the gate (W5's view T02).
AT="-2208,82880,3882,271.5"
ONLINE=0
SOUND=0
BUILD=0
PORT="${GM_LAND_PORT:-24541}"
ARRIVE=north_gate
BOTS=4
EXTRA=()
if [[ "${1:-}" == online ]]; then ONLINE=1; shift; fi
while [[ $# -gt 0 ]]; do
  case "$1" in
    --sound) SOUND=1 ;;
    --mute) SOUND=0 ;;
    --build) BUILD=1 ;;
    --at) AT="${2:?--at needs X,Y,Z,YAW}"; shift ;;
    --port) PORT="${2:?--port needs a number}"; shift ;;
    --arrive-at) ARRIVE="${2:?--arrive-at needs places}"; shift ;;
    --bots) BOTS="${2:?--bots needs a number}"; shift ;;
    --) shift; EXTRA=("$@"); break ;;
    -h|--help) sed -n '2,32p' "$0"; exit 0 ;;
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
if [[ "$ONLINE" == 0 ]]; then
  exec "$R/target/release/gm-client" --offline --land "$LAND" --start "$AT" --third-person \
    --settings "$SETTINGS" "${EXTRA[@]}"
fi

[[ "$BOTS" =~ ^[0-9]+$ ]] || { echo "land: --bots N" >&2; exit 2; }
# The play stack on land, where this checkout has it: its hub and its zone in the lone
# zone's place, and the client through the hub with the stack's settings (muted here).
if [[ -x "$R/scripts/dev/land-stack.sh" ]]; then
  "$R/scripts/dev/land-stack.sh" start --land "$LAND" --arrive-at "$ARRIVE" --people "$BOTS"
  STACK="${GM_PLAY_DIR:-$HOME/.local/share/gamengine/land}"
  /usr/bin/grep -v -E '^[[:space:]]*mute[[:space:]]*=' "$STACK/settings.toml" >>"$SETTINGS"
  exec "$R/target/release/gm-client" --settings "$SETTINGS" --lands-dir "$(dirname "$LAND")" \
    --third-person "${EXTRA[@]}"
fi

# A zone alone on the land, as its bots' check starts one (scripts/check-land-swarm.sh).
cargo build --release -q -p gm-server -p gm-bot --locked
RUN="$R/target/land/online"
mkdir -p "$RUN"
rm -f "$RUN/cert.der"
ZONE_PID=""
BOTS_PID=""
# Only what this run started is ended, by its pid.
stop() {
  [[ -n "$BOTS_PID" ]] && kill "$BOTS_PID" 2>/dev/null
  [[ -n "$ZONE_PID" ]] && kill "$ZONE_PID" 2>/dev/null
  return 0
}
trap stop EXIT
"$R/target/release/gm-server" --land "$LAND" --wild --arrive-at "$ARRIVE" \
  --listen "127.0.0.1:$PORT" --cert-out "$RUN/cert.der" --max-players $((BOTS + 16)) \
  >"$RUN/zone.log" 2>&1 &
ZONE_PID=$!
for _ in $(seq 1 120); do
  [[ -s "$RUN/cert.der" ]] && break
  kill -0 "$ZONE_PID" 2>/dev/null || break
  sleep 0.25
done
[[ -s "$RUN/cert.der" ]] || { tail -n 5 "$RUN/zone.log" >&2; echo "land: the zone did not come up on 127.0.0.1:$PORT" >&2; exit 1; }
if [[ "$BOTS" -gt 0 ]]; then
  "$R/target/release/gm-bot" --land "$LAND" --connect "127.0.0.1:$PORT" --cert "$RUN/cert.der" \
    --bots "$BOTS" --behaviour wander --leash 1500 --pace 0.5 --secs 86400 >"$RUN/bots.log" 2>&1 &
  BOTS_PID=$!
fi
echo "land: a zone on $(basename "$LAND") at 127.0.0.1:$PORT with $BOTS bots (logs in $RUN)"
"$R/target/release/gm-client" --connect "127.0.0.1:$PORT" --cert "$RUN/cert.der" \
  --lands-dir "$(dirname "$LAND")" --third-person --settings "$SETTINGS" "${EXTRA[@]}"
