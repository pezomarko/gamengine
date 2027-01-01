#!/usr/bin/env bash
# Deep water carries a body back, through the hub, over real UDP (docs/WORLD.md 2.3): the
# country's stack (scripts/dev/land-stack.sh) fresh, in a directory of this run's own; a bot
# that logs in at the hub as a player does is set down on the strand at River Mouth and
# walks into the sea, then on the lake's shore by the Ferry House and walks into the lake.
# Each time it must be told the water's sentence, the hub's record of it after it left must
# be a place that is not deep (it left wading, or deep and saved at its dry place), and it
# must come back within a unit of that record.
#
#   scripts/check-land-water.sh
#   LAND=DIR PORT=26440 OUT=DIR scripts/check-land-water.sh
#
# Environment: LAND (the country's directory: target/land/country, built if missing), PORT
# (26440: the first of the twenty ports the stack takes; its Postgres is on PORT+19), OUT (a
# directory to keep the logs in), SKIP_BUILD=1.
#
# The two places are the country's as built on 2026-12-27 (gm-server's ignored test
# `on_the_country_the_sea_the_lake_and_the_river_carry_a_body_back` prints them: where a
# body from the zone's rest place was first set down, and the way it had walked). A land
# whose shore has moved there fails this check with "never told": take the places again.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export LC_NUMERIC=C
LAND="${LAND:-target/land/country}"
PORT="${PORT:-26440}"
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-hub -p gm-server -p gm-bot -p gm-tools --locked -q
fi
[[ -s "$LAND/land.gmlm" ]] || target/release/gm-tools land build country --out "$LAND" >/dev/null
LAND="$(cd "$LAND" && pwd)"
tmp="$(mktemp -d)"
OUT="${OUT:-$tmp/out}"
mkdir -p "$OUT"
export GM_PLAY_DIR="$tmp/stack" GM_PLAY_PORT="$PORT" GM_PLAY_PG=$((PORT + 19)) GM_LAND_ZONE=country
STACK=scripts/dev/land-stack.sh
finish() {
  "$STACK" stop >"$OUT/stop.log" 2>&1 || true
  cp -r "$GM_PLAY_DIR/log" "$OUT/stack-log" 2>/dev/null || true
  rm -rf "$tmp/stack"
  [[ "$OUT" == "$tmp/out" ]] || rm -rf "$tmp"
}
trap finish EXIT

"$STACK" start --land "$LAND" --fresh --people 0 >"$OUT/start.log" 2>&1 \
  || { cat "$OUT/start.log"; echo "FAIL: the land's stack did not start"; exit 1; }

record() {
  "$STACK" play -- psql -Atc "select location_kind, coalesce(pos_zone, '-'), pos_x, pos_y, pos_z, yaw \
    from characters where name = 'Ana'"
}
# The hub has the character offline again: its leaving save is in.
offline() {
  for _ in $(seq 1 100); do
    [[ "$(record | cut -d'|' -f1)" == offline ]] && return 0
    sleep 0.1
  done
  echo "FAIL: Ana is not offline 10 s after it left: $(record)"; exit 1
}
trip() { # LOG BEHAVIOUR SECS [GM-BOT ARGS...]
  local log=$1 behaviour=$2 secs=$3; shift 3
  "$STACK" bot -- --user ana@bots.test --register --character Ana --builds blade --zone "" \
    --behaviour "$behaviour" --secs "$secs" "$@" >"$OUT/$log.log" 2>&1 \
    || { tail -20 "$OUT/$log.log"; echo "FAIL: the $log trip"; exit 1; }
  sed 's/\x1b\[[0-9;]*m//g' "$OUT/$log.log" | sed -n 's/^place Ana: //p'
}
field() { echo "$1" | sed -n "s/.*$2=\([^ ]*\).*/\1/p"; }
status=0
verdict() { if [[ "$1" == 1 ]]; then echo "OK: $2"; else echo "FAIL: $2"; status=1; fi; }

# The waist (the six zones' `[water] waist_u`) and a body's feet under its origin.
WAIST="$(sed -n 's/^waist_u *= *\([0-9.]*\).*/\1/p' assets/land/six/params.toml)"
FEET=24
SAID="Deep water carried you back"

load_before="$(cut -d' ' -f1-3 /proc/loadavg)"
# The character is made (its first arrival), and leaves.
trip first hold 2 >/dev/null
offline

water() { # NAME LEVEL(units) X Y Z YAW: set down there, a walk of 75 m straight on into the water
  local name=$1 level=$2 x=$3 y=$4 z=$5 yaw=$6
  awk -v x="$x" -v y="$y" -v yaw="$yaw" 'BEGIN{r = yaw * 3.14159265358979 / 180;
    printf "%.2f %.2f\n%.2f %.2f\n", x, y, x + 2400 * cos(r), y + 2400 * sin(r)}' >"$tmp/$name.way"
  "$STACK" place -- Ana "$x,$y,$z" "$yaw"
  local went back before after
  went="$(trip "$name" walk 10 --ways "$tmp/$name.way")"
  offline
  before="$(record)"
  back="$(trip "$name-return" hold 3)"
  offline
  after="$(record)"
  local told
  told="$(sed 's/\x1b\[[0-9;]*m//g' "$OUT/$name.log" | /usr/bin/grep -c "heard name=.*$SAID" || true)"
  echo "the $name (level $level u): set down at $x,$y,$z facing $yaw"
  echo "  the walk:   $went"
  echo "  the hub's record after it left: $before   (location|pos_zone|x|y|z|yaw)"
  echo "  the return: $back"
  echo "  the hub's record after the return: $after"
  local zone rx ry rz ryaw arrived
  IFS='|' read -r _ zone rx ry rz ryaw <<<"$before"
  arrived="$(field "$back" arrived)"
  verdict "$([[ "$told" -ge 1 ]] && echo 1)" "the $name: told the water's sentence $told times (never told: it never came to be deep)"
  verdict "$(awk -v z="$rz" -v l="$level" -v w="$WAIST" -v f="$FEET" 'BEGIN{print (l - (z - f) <= w) ? 1 : 0}')" \
    "the $name: the record's feet stand $(awk -v z="$rz" -v l="$level" -v f="$FEET" 'BEGIN{printf "%.1f", l - (z - f)}') units under the water (the waist is $WAIST)"
  verdict "$(awk -v a="$arrived" -v x="$rx" -v y="$ry" -v z="$rz" 'BEGIN{split(a, p, ","); d = sqrt((p[1]-x)^2 + (p[2]-y)^2 + (p[3]-z)^2); printf "%d", d < 1.0}')" \
    "the $name: it came back $(awk -v a="$arrived" -v x="$rx" -v y="$ry" -v z="$rz" 'BEGIN{split(a, p, ","); printf "%.2f", sqrt((p[1]-x)^2 + (p[2]-y)^2 + (p[3]-z)^2)}') units from the record (within 1)"
}

water sea 0 8839.8 -107208.2 37.2 197
water lake 960 83200.3 -3043.9 1000.3 354
load_after="$(cut -d' ' -f1-3 /proc/loadavg)"
echo "land-water: the land $(basename "$LAND"), zone country, port $PORT, load $load_before..$load_after"
sed 's/\x1b\[[0-9;]*m//g' "$GM_PLAY_DIR/log/country.log" | /usr/bin/grep -a 'deep water: carried back' | sed 's/^.*INFO [^ ]* //; s/^/  zone: /' | head -12
exit $status
