#!/usr/bin/env bash
# A return to land, through the hub, over real UDP (docs/WORLD.md 5, docs/HUB.md 3.11): the
# land's stack (scripts/dev/land-stack.sh) fresh, in a directory of this run's own; a bot that
# logs in at the hub as a player does arrives on the land, walks the first 200 m of the
# designer's walk, and leaves; it logs in again and comes back: it must stand within a unit of
# where it stood, facing as it faced. The hub's record of the character before the return and
# after it is printed, with the zone's word on each arrival.
#
#   scripts/check-land-stack.sh
#   LAND=DIR PORT=26440 OUT=DIR scripts/check-land-stack.sh
#
# Environment: LAND (the land's directory: target/land/pair, built if missing), PORT (26440:
# the first of the twenty ports the stack takes; its Postgres is on PORT+19), WALK (metres
# along the road, 200), OUT (a directory to keep the logs in), SKIP_BUILD=1.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export LC_NUMERIC=C
LAND="${LAND:-target/land/pair}"
PORT="${PORT:-26440}"
WALK="${WALK:-200}"
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-hub -p gm-server -p gm-bot -p gm-tools --locked -q
fi
[[ -s "$LAND/land.gmlm" ]] || target/release/gm-tools land build pair --out "$LAND" >/dev/null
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

# The way: the first WALK metres of the designer's walk (W5 9.1), from the West Pass, where a
# character with no place of its own arrives on the pair, toward the fork.
python3 -I - assets/land/pair/world-curves.json "$WALK" "$tmp/way.txt" <<'EOF'
import json, math, sys
p = [tuple(map(float, q)) for q in json.load(open(sys.argv[1]))['lines']['road.qhE']['u']]
s = [0.0]
for a, b in zip(p, p[1:]): s.append(s[-1] + math.dist(a, b))
def at(v):
    for k in range(1, len(p)):
        if s[k] >= v:
            t = (v - s[k-1]) / max(s[k] - s[k-1], 1e-9)
            return (p[k-1][0] + (p[k][0] - p[k-1][0]) * t, p[k-1][1] + (p[k][1] - p[k-1][1]) * t)
    return p[-1]
hi, lo = 1700 * 32.0, (1700 - float(sys.argv[2])) * 32.0
way = [at(hi)] + [q for q, v in reversed(list(zip(p, s))) if lo < v < hi] + [at(lo)]
with open(sys.argv[3], 'w') as f:
    f.writelines(f'{x:.2f} {y:.2f}\n' for x, y in way)
EOF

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

load_before="$(cut -d' ' -f1-3 /proc/loadavg)"
went="$(trip leave walk $((WALK / 9 + 12)) --ways "$tmp/way.txt")"
offline
before="$(record)"
back="$(trip return hold 4)"
offline
after="$(record)"
load_after="$(cut -d' ' -f1-3 /proc/loadavg)"

echo "land-stack: the land $(basename "$LAND"), zone country, port $PORT, load $load_before..$load_after"
echo "first trip (arrives, walks $WALK m, leaves): $went"
echo "the hub's record after it left:  $before   (location|pos_zone|x|y|z|yaw)"
echo "the return:                       $back"
echo "the hub's record after the return: $after"
sed 's/\x1b\[[0-9;]*m//g' "$GM_PLAY_DIR/log/country.log" | /usr/bin/grep -a 'an arrival on land' | sed 's/^.*INFO [^ ]* //; s/^/  zone: /'

IFS='|' read -r _ zone x y z yaw <<<"$before"
arrived="$(field "$back" arrived)"
arrived_yaw="$(echo "$back" | sed -n 's/.*arrived=[^ ]* yaw=\([^ ]*\).*/\1/p')"
travelled="$(field "$went" travelled)"
status=0
verdict() { if [[ "$1" == 1 ]]; then echo "OK: $2"; else echo "FAIL: $2"; status=1; fi; }
verdict "$([[ "$zone" == country ]] && echo 1)" "the record's place is the zone on land's ($zone)"
verdict "$(awk -v t="${travelled:-0}" -v w="$WALK" 'BEGIN{print (t >= 0.95 * w * 32) ? 1 : 0}')" \
  "it walked ${travelled:-0} units (${WALK} m is $((WALK * 32)))"
verdict "$(awk -v a="$arrived" -v x="$x" -v y="$y" -v z="$z" 'BEGIN{split(a, p, ","); d = sqrt((p[1]-x)^2 + (p[2]-y)^2 + (p[3]-z)^2); printf "%d", d < 1.0}')" \
  "it came back $(awk -v a="$arrived" -v x="$x" -v y="$y" -v z="$z" 'BEGIN{split(a, p, ","); printf "%.2f", sqrt((p[1]-x)^2 + (p[2]-y)^2 + (p[3]-z)^2)}') units from where it left (within 1)"
verdict "$(awk -v a="$arrived_yaw" -v b="$yaw" 'BEGIN{d = a - b; d -= 360 * int(d / 360); if (d < 0) d += 360; if (d > 180) d = 360 - d; printf "%d", d <= 0.051}')" \
  "it faces $arrived_yaw as it faced $yaw (the wire carries a tenth of a degree)"
exit $status
