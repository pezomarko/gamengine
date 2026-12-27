#!/usr/bin/env bash
# The world walk (docs/WORLD.md 5 and 11, "The world walk"): the owner's proof that the country
# is one land walked with no loading screen. The country's land stack (scripts/dev/land-stack.sh)
# fresh, in a directory of this run's own; bots that log in at the hub as players do walk the
# designer's loop through the nine zones (assets/land/six/walk-loop.csv, 42 km: every border
# between two zones, and each of the City's four gates in and out) over real UDP.
#
#   scripts/check-world-walk.sh            the loop in LEGS legs walked at once (about 12 minutes)
#   WHOLE=1 scripts/check-world-walk.sh    the loop walked by one bot (about 75 minutes)
#
# A leg is the loop from one cut to the next: each starts where the one before ends, its bot's
# character set down there by the stack (`land-stack.sh place`), facing along the loop, and the
# legs together are every point of it. A cut lies 300 m or more from every border and on no
# stretch the loop walks twice (North Street out and back), so that each crossing is walked
# inside one leg with a run at it. The run fails on:
#  - a travel card or a handoff: a bot's session in a second zone process, or anything the
#    zone hands it or asks of it (a travel ticket, a refusal, a scene, a kick);
#  - a stall: in some 5 s of a leg the body covered less than half of what running covers
#    (800 of 1,600 units: its own steps as its prediction made them, a correction not counted;
#    no stretch is let off, a gate's turn and a stair included: none is slower);
#  - a loss of position: more corrections a minute than budgets.toml [net]
#    max_walk_corrections_per_min (1; a lone walker on the country has 0); the hub's record
#    after the bot left more than a unit from where it stood, or facing another way; a bot not
#    set down where its leg begins (within 64 units);
#  - a zone not named as it is entered: the zones the bot was told it stands in (the client's
#    rule, `zone_said`: 4 m inside a line) are not those of the loop's `zone` column, in order;
#  - the zone's tick over budgets.toml [server] in any report window while they walk;
#  - a leg not walked to its end.
# It prints one table: per leg its metres, seconds, corrections, the zones it crossed with the
# second of each crossing, the least ground covered in 5 s and the longest time between two
# snapshots it received (ms; 15.6 is none missed at 64 Hz).
#
# Environment: LEGS (8), WHOLE=1 (one leg, the whole loop), LAND (target/land/country, built
# when missing or not this tree's), PORT (26440: the first of slot 22's twenty ports; its
# Postgres on PORT+19), OUT (a directory to keep the logs in), SKIP_BUILD=1.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export LC_NUMERIC=C
LEGS="${LEGS:-8}"
[[ "${WHOLE:-}" == 1 ]] && LEGS=1
DEFAULT_LAND=target/land/country
LAND="${LAND:-$DEFAULT_LAND}"
PORT="${PORT:-26440}"
LOOP=assets/land/six/walk-loop.csv
budget() { awk -v sec="[$1]" -v key="$2" '/^\[/{s=$1} s==sec && $1==key {print $3; exit}' budgets.toml; }
MAX_MEAN="$(budget server max_tick_mean_us)"
MAX_P99="$(budget server max_tick_p99_us)"
CORR_MAX="$(budget net max_walk_corrections_per_min)"
[[ -n "$MAX_MEAN" && -n "$MAX_P99" && -n "$CORR_MAX" ]] || { echo "FAIL: budgets.toml lacks a line the walk reads"; exit 1; }
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-hub -p gm-server -p gm-bot -p gm-tools --locked -q
fi
# The country, this tree's: its manifest's FNV-1a 64 is the pin's first line (as build-web.sh
# holds it); the default directory is built again when it is not.
fnv() { python3 -I -c 'import sys
h = 0xcbf29ce484222325
for b in open(sys.argv[1], "rb").read():
    h = ((h ^ b) * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
print("0x%016x" % h)' "$1"; }
want="$(sed -n 's/^land \(0x[0-9a-f]*\)$/\1/p' assets/land/six/pin.txt | head -1)"
have=""
if [[ -f "$LAND/land.gmlm" ]]; then have="$(fnv "$LAND/land.gmlm")"; fi
if [[ "$have" != "$want" ]]; then
  [[ "$LAND" == "$DEFAULT_LAND" || -z "$have" ]] \
    || { echo "FAIL: the land in $LAND is $have and the country's pin says $want"; exit 1; }
  echo "world-walk: the land in $LAND is ${have:-not built}: building the country there"
  rm -rf "$LAND"
  target/release/gm-tools land build country --out "$LAND" >/dev/null
fi
LAND="$(cd "$LAND" && pwd)"
tmp="$(mktemp -d)"
OUT="${OUT:-$tmp/out}"
mkdir -p "$OUT"
export GM_PLAY_DIR="$tmp/stack" GM_PLAY_PORT="$PORT" GM_PLAY_PG=$((PORT + 19)) GM_LAND_ZONE=country
STACK=scripts/dev/land-stack.sh
bot_pids=()
finish() {
  local p
  for p in "${bot_pids[@]}"; do kill "$p" 2>/dev/null || true; done
  "$STACK" stop >"$OUT/stop.log" 2>&1 || true
  cp -r "$GM_PLAY_DIR/log" "$OUT/stack-log" 2>/dev/null || true
  rm -rf "$tmp/stack"
  [[ "$OUT" == "$tmp/out" ]] || rm -rf "$tmp"
}
trap finish EXIT

# The legs: a way file each (`x y` a point), and a line each in legs.tsv: the leg, its first and
# last metre of the loop, where it starts (x, y, the body's origin 40 units over the loop's feet,
# the yaw along the loop), the zones of the column in their order, the names its bot goes by.
python3 -I - "$LOOP" "$LEGS" "$tmp" <<'EOF' >"$OUT/legs.tsv"
import csv, math, sys
src, n, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
KEYS = {'city': 'city', 'qh': 'quarry_hills', 'mv': 'monastery_valley', 'lc': 'lake_country',
        'sc': 'sea_cliffs', 'rm': 'river_mouth', 'sm': 'salt_marsh', 'of': 'old_forest',
        'hm': 'high_moor'}
P = [(float(r['distance_m']), float(r['x_u']), float(r['y_u']), float(r['feet_z_u']), KEYS[r['zone']])
     for r in csv.DictReader(open(src))]
L = P[-1][0]
borders = [(P[i][0] + P[i + 1][0]) / 2 for i in range(len(P) - 1) if P[i][4] != P[i + 1][4]]
cell = {}
for i, p in enumerate(P):
    cell.setdefault((int(p[1] // 96), int(p[2] // 96)), []).append(i)
def twice(i):  # a point within 96 units of a point of the loop 300 m or more away along it
    s, x, y = P[i][0], P[i][1], P[i][2]
    cx, cy = int(x // 96), int(y // 96)
    return any(abs(P[j][0] - s) >= 300 and math.hypot(P[j][1] - x, P[j][2] - y) < 96
               for a in (-1, 0, 1) for b in (-1, 0, 1) for j in cell.get((cx + a, cy + b), []))
free = [100 < p[0] < L - 100 and all(abs(p[0] - b) >= 300 for b in borders) and not twice(i)
        for i, p in enumerate(P)]
cuts = [0]
for k in range(1, n):
    ideal = k * L / n
    i = min((i for i in range(len(P)) if free[i] and P[i][0] > P[cuts[-1]][0] + 1000),
            key=lambda i: abs(P[i][0] - ideal))
    cuts.append(i)
cuts.append(len(P) - 1)
names = 'Ana Luka Mara Ivo Nina Toma Sara Fran Zora Dino Ema Roko Iva Marin Petra Jure'.split()
for k in range(n):
    a, b = cuts[k], cuts[k + 1]
    with open(f'{out}/leg-{k + 1}.txt', 'w') as f:
        f.writelines(f'{p[1]:.0f} {p[2]:.0f}\n' for p in P[a:b + 1])
    zones = []
    for p in P[a:b + 1]:
        if not zones or zones[-1] != p[4]:
            zones.append(p[4])
    yaw = math.degrees(math.atan2(P[a + 1][2] - P[a][2], P[a + 1][1] - P[a][1])) % 360
    name = names[k] if k < len(names) else f'Walker{k + 1}'
    print(f'{k + 1}\t{P[a][0]:.1f}\t{P[b][0]:.1f}\t{P[a][1]:.0f},{P[a][2]:.0f},{P[a][3] + 40:.0f}\t{yaw:.1f}\t{",".join(zones)}\t{name}')
EOF

"$STACK" start --land "$LAND" --fresh --people 0 >"$OUT/start.log" 2>&1 \
  || { cat "$OUT/start.log"; echo "FAIL: the country's stack did not start"; exit 1; }
record() { # NAME: the hub's record of the character
  "$STACK" play -- psql -Atc "select location_kind, coalesce(pos_zone, '-'), pos_x, pos_y, pos_z, yaw \
    from characters where name = '$1'"
}
offline() { # NAME: the hub has it offline again (its leaving save is in)
  for _ in $(seq 1 100); do
    [[ "$(record "$1" | cut -d'|' -f1)" == offline ]] && return 0
    sleep 0.1
  done
  echo "FAIL: $1 is not offline 10 s after it left: $(record "$1")"; exit 1
}
# Each leg's character made, then set down where its leg begins.
while IFS=$'\t' read -r k _ _ at yaw _ name; do
  "$STACK" bot -- --user "leg-$k@bots.test" --register --character "$name" --builds blade --zone "" \
    --secs 0 >"$OUT/made-$k.log" 2>&1 || { tail -5 "$OUT/made-$k.log"; echo "FAIL: leg $k's character was not made"; exit 1; }
  offline "$name"
  "$STACK" place -- "$name" "$at" "$yaw" || { echo "FAIL: leg $k's character was not set down"; exit 1; }
done <"$OUT/legs.tsv"

# Every leg at once, a bot process each (its own UDP socket); the longest leg at 8 m/s, and a
# minute, is the most any may take.
load_before="$(cut -d' ' -f1-3 /proc/loadavg)"
began="$(date -u +%Y-%m-%dT%H:%M:%S)"
while IFS=$'\t' read -r k from to _ _ _ name; do
  secs="$(awk -v a="$from" -v b="$to" 'BEGIN{printf "%d", (b - a) / 8 + 60}')"
  "$STACK" bot -- --user "leg-$k@bots.test" --character "$name" --builds blade --zone "" \
    --behaviour walk --leg --ways "$tmp/leg-$k.txt" --secs "$secs" >"$OUT/leg-$k.log" 2>&1 &
  bot_pids+=($!)
done <"$OUT/legs.tsv"
status=0
for p in "${bot_pids[@]}"; do wait "$p" || status=1; done
bot_pids=()
ended="$(date -u +%Y-%m-%dT%H:%M:%S)"
load_after="$(cut -d' ' -f1-3 /proc/loadavg)"
clean() { sed 's/\x1b\[[0-9;]*m//g' "$1"; }
[[ "$status" == 0 ]] || { for f in "$OUT"/leg-*.log; do tail -3 "$f"; done; echo "FAIL: a leg's bot did not finish"; exit 1; }

verdict() { if [[ "$1" == 1 ]]; then echo "OK: $2"; else echo "FAIL: $2"; status=1; fi; }
field() { echo "$1" | sed -n "s/.* $2=\([^ ]*\).*/\1/p"; }
verdicts=()
table=()
while IFS=$'\t' read -r k from to at yaw zones name; do
  log="$(clean "$OUT/leg-$k.log")"
  walked="$(echo "$log" | sed -n "s/^walked $name: / /p" | tail -1)"
  place="$(echo "$log" | sed -n "s/^place $name: / /p" | tail -1)"
  [[ -n "$walked" && -n "$place" ]] || { echo "$log" | tail -5; echo "FAIL: leg $k printed no walk"; status=1; continue; }
  offline "$name"
  IFS='|' read -r _ rzone rx ry rz ryaw <<<"$(record "$name")"
  secs="$(field "$walked" secs)"; travelled="$(field "$walked" travelled)"
  corr="$(field "$walked" corrections)"; unexpl="$(field "$walked" unexplained)"
  ground="$(field "$walked" ground_5s)"; gap="$(field "$walked" max_gap_ticks)"
  told="$(field "$walked" zones)"; sessions="$(field "$walked" sessions)"
  asked="$(echo "$walked" | sed -n 's/.* asked=\[\(.*\)\]$/\1/p')"
  arrived="$(field "$place" arrived)"; left="$(field "$place" left)"
  left_yaw="$(echo "$place" | sed -n 's/.* left=[^ ]* yaw=\([^ ]*\).*/\1/p')"
  metres="$(awk -v t="$travelled" 'BEGIN{printf "%.0f", t / 32}')"
  crossed="$(echo "$told" | tr ',' '\n' | awk -F@ 'NR > 1 { printf "%s%s %ss", (n++ ? ", " : ""), $1, $2 }')"
  table+=("$(printf '%-3s %-5s %6.0f..%-6.0f %6s %6s %3s (%s) %5s %5.0f  %s' "$k" "$name" "$from" "$to" "$metres" "$secs" "$corr" "$unexpl" \
    "$ground" "$(awk -v g="$gap" 'BEGIN{print (g + 1) * 1000 / 64}')" "${crossed:-none}")")
  v() { verdicts+=("$1|leg $k ($name): $2"); }
  v "$([[ "$(field "$walked" done)" == 1 ]] && echo 1)" "walked to its end, $metres m of $(awk -v a="$from" -v b="$to" 'BEGIN{printf "%.0f", b - a}') in $secs s"
  v "$([[ "$sessions" == country:country && -z "$asked" ]] && echo 1)" "one zone process ($sessions), nothing handed or asked (${asked:-nothing})"
  v "$(awk -v g="$ground" 'BEGIN{print (g >= 800) ? 1 : 0}')" "no stall: the least ground in 5 s $ground units (half of running: 800)"
  per_min="$(awk -v c="$corr" -v s="$secs" 'BEGIN{printf "%.2f", c / ((s > 1 ? s : 1) / 60)}')"
  v "$(awk -v r="$per_min" -v m="$CORR_MAX" 'BEGIN{print (r <= m) ? 1 : 0}')" \
    "corrections $corr in $secs s, $per_min a minute (at most $CORR_MAX; unexplained $unexpl)"
  v "$(awk -v a="$arrived" -v b="$at" 'BEGIN{split(a, p, ","); split(b, q, ","); print ((p[1]-q[1])^2 + (p[2]-q[2])^2 < 64^2) ? 1 : 0}')" \
    "set down where its leg begins ($arrived for $at)"
  v "$(awk -v a="$left" -v x="$rx" -v y="$ry" -v z="$rz" 'BEGIN{split(a, p, ","); print (sqrt((p[1]-x)^2 + (p[2]-y)^2 + (p[3]-z)^2) < 1.0) ? 1 : 0}')" \
    "the hub has it where it stood ($rzone $rx,$ry,$rz against $left)"
  v "$(awk -v a="$left_yaw" -v b="$ryaw" 'BEGIN{d = a - b; d -= 360 * int(d / 360); if (d < 0) d += 360; if (d > 180) d = 360 - d; print (d <= 0.051) ? 1 : 0}')" \
    "the hub has it facing as it faced ($ryaw against $left_yaw)"
  said="$(echo "$told" | tr ',' '\n' | cut -d@ -f1 | paste -sd,)"
  v "$([[ "$said" == "$zones" ]] && echo 1)" "the zones it was told, in order: $said (the loop's: $zones)"
done <"$OUT/legs.tsv"

# The zone's tick in the report windows while they walked (30 s each, at least one player in).
windows="$(clean "$GM_PLAY_DIR/log/country.log" | awk -v a="$began" -v b="$ended" \
  'substr($1, 1, 19) >= a && substr($1, 1, 19) <= b && / zone report / && !/ players=0 /' \
  | sed -n 's/.* tick_us_mean=\([0-9.]*\) .* tick_us_p99=\([0-9.]*\) .*/\1 \2/p')"
read -r n_win worst_mean worst_p99 <<<"$(echo "$windows" | awk 'NF { n++; if ($1 > m) m = $1; if ($2 > p) p = $2 } END { printf "%d %.0f %.0f", n, m, p }')"

echo "world-walk: the country ($(basename "$LAND"), pin $want), $LEGS leg(s), port $PORT, load $load_before..$load_after"
echo "leg name  metres of loop   walked  secs corr (unexpl) gr_5s gap_ms  zones crossed (second of the walk)"
printf '%s\n' "${table[@]}"
for x in "${verdicts[@]}"; do verdict "${x%%|*}" "${x#*|}"; done
verdict "$(awk -v n="$n_win" -v m="$worst_mean" -v p="$worst_p99" -v mm="$MAX_MEAN" -v pp="$MAX_P99" \
  'BEGIN{print (n > 0 && m <= mm && p <= pp) ? 1 : 0}')" \
  "the zone's tick in $n_win windows while they walked: the worst mean ${worst_mean} us (line $MAX_MEAN), p99 ${worst_p99} us (line $MAX_P99)"
exit $status
