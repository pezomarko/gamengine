#!/usr/bin/env bash
# The world walk (docs/WORLD.md 5 and 11, "The world walk"): the owner's proof that the country
# is one land walked with no loading screen. The country's land stack (scripts/dev/land-stack.sh)
# fresh, in a directory of this run's own; bots that log in at the hub as players do walk the
# designer's loop through the nine zones (assets/land/six/walk-loop.csv, 42 km: every border
# between two zones, and each of the City's four gates in and out) over real UDP.
#
#   scripts/check-world-walk.sh            the loop in LEGS legs walked at once (about 12 minutes)
#   WHOLE=1 scripts/check-world-walk.sh    the loop walked by one bot (about 75 minutes)
#   CAPTURE=DIR scripts/check-world-walk.sh   the same legs as 1920x1080 frames of the release
#                                          client (about 25 minutes)
#   CROSSINGS=1 scripts/check-world-walk.sh   the longest frame by six crossings (about 10 minutes)
#
# A leg is the loop from one cut to the next: each starts where the one before ends, its bot's
# character set down there by the stack (`land-stack.sh place`), facing along the loop, and the
# legs together are every point of it but the last metres before a turning point (a walker
# aims 4 m ahead along its way). A cut lies 300 m or more from every border and on no
# stretch the loop walks twice (North Street out and back), so that each crossing is walked
# inside one leg with a run at it. The run fails on:
#  - a travel card or a handoff: a bot's session in a second zone process, or anything the
#    zone hands it or asks of it (a travel ticket, a refusal, a scene, a kick);
#  - a stall: in some 5 s, or in some 1 s, of the bot's own ticks (its prediction steps on
#    its own clock, whether snapshots come or not) the body covered less than half of what
#    its running covers (its sheet's speed, (280 + 2 agility) times its frame's mobility:
#    290 to 330 units a second, 379 with every point in agility; its own steps as its
#    prediction made them, a correction not counted; no stretch is let off, a gate's turn and
#    a stair included: none is slower); or the zone stood still for it: it waited longer
#    for a snapshot, by the wall, than budgets.toml [net] max_walk_snapshot_wait_ms, or a
#    tick of the zone's took more of its own thread's time than [server]
#    max_walk_tick_own_us (the mean and the p99 of a window do not see one long tick);
#  - a loss of position: more corrections a minute than budgets.toml [net]
#    max_walk_corrections_per_min (1; a lone walker on the country has 0), or one larger than
#    max_walk_correction_units; the hub's record after the bot left more than a unit from
#    where it stood, or facing another way; a bot not set down where its leg begins (within
#    64 units);
#  - a zone not named as it is entered: the zones the bot was told it stands in (gm-bot's
#    copy of the client's rule, `zone_said`: 4 m inside a line) are not those of the loop's
#    `zone` column, in order;
#  - the zone's tick over budgets.toml [server] in any report window while they walk;
#  - a leg not walked to its end, or walked short: less ground than 97% of its metres of loop
#    (until 2026-12-27 a walker left the avenue into the Great Square for the way out of it
#    and was done: review RV16).
# It prints one table: per leg its metres, seconds, corrections, the zones it crossed with the
# second of each crossing, the least ground covered in 5 s and in 1 s, the longest time
# between two snapshots it received by their numbers (ms; 15.6 is none missed at 64 Hz) and
# its longest wait for one by the wall.
#
# The capture and the crossings run no stack: the release client offline on the country,
# headless and muted (a settings file of its own), walking the loop at a run (`--walk`). The
# capture: each leg (CAPTURE_JOBS at a time, 4) on the integrated GPU at 1920x1080, a picture
# every 250 m of the loop and three at each crossing (30 m before the line, on it, 30 m after),
# looking along the walk, into DIR/leg-N/ as PNG, a contact sheet a leg (DIR/sheet-leg-N.png,
# scripts/dev/stage.sh sheet) and DIR/frames.tsv (frame, metre, zone, what, where the eye
# stood); it fails on a picture missing. The crossings: the four City gates inward, into
# Monastery Valley and into the Old Forest, each walked alone from 300 m before the line to 100
# m after it, on the integrated GPU at 1920x1080 and the software GPU at 1280x720; the longest
# frame within 2 s of the moment the eye is nearest the line, against the owner's 50 ms (the
# integrated GPU's fails the run, the software GPU's is printed beside it). Both want a quiet
# machine for their frames, the crossings above all.
#
# Environment: LEGS (8), WHOLE=1 (one leg, the whole loop), LAND (target/land/country, built
# when missing or not this tree's), PORT (26440: the first of slot 22's twenty ports; its
# Postgres on PORT+19), OUT (a directory to keep the logs in), SKIP_BUILD=1, CAPTURE=DIR,
# CAPTURE_JOBS (4), CROSSINGS=1.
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
CORR_UNITS="$(budget net max_walk_correction_units)"
WAIT_MAX="$(budget net max_walk_snapshot_wait_ms)"
OWN_MAX="$(budget server max_walk_tick_own_us)"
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

# The capture (CAPTURE=DIR) and the crossings' frames (CROSSINGS=1): the release client,
# offline on the country, headless, muted, walking the loop at a run (`--walk`, a frame a
# sixtieth of a second, the land held about the eye as it goes).
if [[ -n "${CAPTURE:-}" || "${CROSSINGS:-}" == 1 ]]; then
  [[ "${SKIP_BUILD:-}" == 1 ]] || cargo build --release -p gm-client --locked -q
  printf 'mute = true\n' >"$tmp/muted.toml"
  # The walks: a capture's legs, each the loop between two cuts with a picture every 250 m of
  # the loop and three at every crossing (30 m before the line, on it, 30 m after), looking
  # along the walk; and the crossings' walks, from 300 m before the line to 100 m after it,
  # through the four City gates inward, into Monastery Valley and into the Old Forest.
  python3 -I - "$LOOP" "$OUT/legs.tsv" "$tmp" <<'EOF'
import csv, math, sys
src, legs, out = sys.argv[1:4]
KEYS = {'city': 'city', 'qh': 'quarry_hills', 'mv': 'monastery_valley', 'lc': 'lake_country',
        'sc': 'sea_cliffs', 'rm': 'river_mouth', 'sm': 'salt_marsh', 'of': 'old_forest',
        'hm': 'high_moor'}
P = [(float(r['distance_m']), float(r['x_u']), float(r['y_u']), float(r['feet_z_u']), KEYS[r['zone']])
     for r in csv.DictReader(open(src))]
L = P[-1][0]
def at(m):  # x, y, feet z and the yaw along the loop at metre m
    i = next((i for i in range(1, len(P)) if P[i][0] >= m), len(P) - 1)
    a, b = P[i - 1], P[i]
    t = min(max((m - a[0]) / max(b[0] - a[0], 1e-9), 0.0), 1.0)
    return (a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t,
            math.degrees(math.atan2(b[2] - a[2], b[1] - a[1])) % 360)
def zone(m):
    return min(P, key=lambda p: abs(p[0] - m))[4]
crossings = [((P[i][0] + P[i + 1][0]) / 2, P[i][4], P[i + 1][4])
             for i in range(len(P) - 1) if P[i][4] != P[i + 1][4]]
def named(c, was, now):
    if 'city' in (was, now):
        x, y = at(c)[:2]
        side = ('North' if y > 0 else 'South') if abs(y) > abs(x) else ('East' if x > 0 else 'West')
        return f"the {side} Gate, {'in' if now == 'city' else 'out'}"
    return f'the border {was} > {now}'
def walk(path, a, b, shots, frames=None):  # the loop from metre a to b, the shots inserted
    shots = sorted(shots)
    with open(path, 'w') as f:
        if frames:
            f.write(f'frames {frames}\n')
        for p in P:
            if not a < p[0] <= b:
                continue
            while shots and shots[0][0] <= p[0]:
                m, name = shots.pop(0)
                x, y, _, yaw = at(m)
                f.write(f'{x:.0f} {y:.0f}\nshot shots/{name}.ppm {yaw:.1f} 0\n')
            f.write(f'{p[1]:.0f} {p[2]:.0f}\n')
        for m, name in shots:
            x, y, _, yaw = at(m)
            f.write(f'{x:.0f} {y:.0f}\nshot shots/{name}.ppm {yaw:.1f} 0\n')
rows = []
for line in open(legs):
    k, a, b = line.split('\t')[:3]
    a, b = float(a), float(b)
    shots = [(m, f'm{m:05d}') for m in range(0, int(L) + 1, 250) if a <= m < b]
    for m in shots:
        rows.append((m[1], m[0], zone(m[0]), 'every 250 m', k))
    for c, was, now in crossings:
        if a < c < b:
            for d, rel in ((-30, '30 m before'), (0, 'on the line of'), (30, '30 m after')):
                name = f"m{round(c + d):05d}-{('before', 'on', 'after')[(d + 30) // 30]}-{now}"
                shots.append((c + d, name))
                rows.append((name, c + d, zone(c + d) if d else f'{was} > {now}', f'{rel} {named(c, was, now)}', k))
    walk(f'{out}/cap-{k}.walk', a, b, shots)
with open(f'{out}/frames.tsv', 'w') as f:
    f.write('frame\tmetre\tzone\twhat\tleg\n')
    for name, m, z, what, k in sorted(rows, key=lambda r: r[1]):
        f.write(f'{name}\t{m:.1f}\t{z}\t{what}\t{k}\n')
picked = [c for c in crossings if c[2] == 'city'] + [c for c in crossings if (c[1], c[2]) in
          (('quarry_hills', 'monastery_valley'), ('salt_marsh', 'old_forest'))]
with open(f'{out}/crossings.tsv', 'w') as f:
    for n, (c, was, now) in enumerate(picked, 1):
        x0, y0, z0, yaw0 = at(c - 300)
        x, y = at(c)[:2]
        walk(f'{out}/x-{n}.walk', c - 300, c + 100, [], frames=f'x-{n}.frames')
        f.write(f'{n}\t{named(c, was, now)}\t{c:.1f}\t{x:.0f}\t{y:.0f}\t{x0:.0f},{y0:.0f},{z0 + 40:.0f},{yaw0:.1f}\n')
EOF
  client() { # LOG START WALK [CLIENT ARGS...]: one walk of the release client, muted
    local log=$1 start=$2 walk=$3; shift 3
    target/release/gm-client --offline --headless --land "$LAND" --start "$start" --walk "$walk" \
      --settings "$tmp/muted.toml" --cache-dir "$tmp/cache" "$@" >"$log" 2>&1
  }
  status=0
  if [[ -n "${CAPTURE:-}" ]]; then
    mkdir -p "$CAPTURE" "$tmp/shots"
    CAPTURE="$(cd "$CAPTURE" && pwd)"
    # The legs CAPTURE_JOBS at a time (4) on the integrated GPU, 1920 by 1080.
    running=0
    while IFS=$'\t' read -r k _ _ at yaw _ _; do
      if (( running >= ${CAPTURE_JOBS:-4} )); then wait -n || status=1; running=$((running - 1)); fi
      WGPU_POWER_PREF=low client "$OUT/capture-$k.log" "$at,$yaw" "$tmp/cap-$k.walk" --size 1920x1080 &
      running=$((running + 1))
    done <"$OUT/legs.tsv"
    while (( running > 0 )); do wait -n || status=1; running=$((running - 1)); done
    # The pictures packed, a directory and a contact sheet a leg; the table with where each eye
    # stood (the client's word).
    cat "$OUT"/capture-*.log | sed -n 's/^bench: walk shot .*\/\(m[^/]*\)\.ppm at=\([^ ]*\) .*/\1\t\2/p' | sort >"$tmp/eyes.tsv"
    python3 -I - "$tmp/shots" "$tmp/frames.tsv" "$tmp/eyes.tsv" "$CAPTURE" <<'EOF'
import os, sys
from PIL import Image
shots, table, eyes, out = sys.argv[1:5]
eye = dict(l.rstrip('\n').split('\t') for l in open(eyes))
rows = [l.rstrip('\n').split('\t') for l in open(table)]
with open(f'{out}/frames.tsv', 'w') as f:
    f.write('\t'.join(rows[0][:4] + ['eye']) + '\n')
    for name, m, z, what, k in rows[1:]:
        ppm = f'{shots}/{name}.ppm'
        if os.path.exists(ppm):
            os.makedirs(f'{out}/leg-{k}', exist_ok=True)
            Image.open(ppm).save(f'{out}/leg-{k}/{name}.png')
        f.write('\t'.join([name, m, z, what, eye.get(name, 'missing')]) + '\n')
EOF
    for d in "$CAPTURE"/leg-*/; do
      scripts/dev/stage.sh sheet "$d" --out "$CAPTURE/sheet-$(basename "$d").png" --cols 4 >/dev/null
    done
    frames="$(tail -n +2 "$CAPTURE/frames.tsv" | wc -l)"
    missing="$(awk -F'\t' 'NR > 1 && $5 == "missing"' "$CAPTURE/frames.tsv" | wc -l)"
    stuck="$(cat "$OUT"/capture-*.log | sed -n 's/^bench: walk .* stuck=\([0-9]*\) .*/\1/p' | awk '{ s += $1 } END { print s + 0 }')"
    echo "world-walk capture: $frames frames in $CAPTURE (sheets sheet-leg-*.png, the table frames.tsv), $missing missing, stuck $stuck times"
    [[ "$missing" == 0 && "$status" == 0 ]] || status=1
  fi
  if [[ "${CROSSINGS:-}" == 1 ]]; then
    # Each crossing walked alone on the integrated GPU at 1920 by 1080, then on the software
    # GPU at 1280 by 720 (the contract's two tiers, WORLD.md 8): the longest frame within 2 s
    # of the moment the eye was nearest the line, against the owner's 50 ms.
    echo "crossing                          line_m  gpu        longest_2s_ms  over_50ms_2s  walk_longest_ms  adapter"
    while IFS=$'\t' read -r n name c x y start; do
      for gpu in igpu soft; do
        rm -f "$tmp/x-$n.frames"
        if [[ "$gpu" == igpu ]]; then
          WGPU_POWER_PREF=low client "$OUT/x-$n-$gpu.log" "$start" "$tmp/x-$n.walk" --size 1920x1080 || status=1
        else
          client "$OUT/x-$n-$gpu.log" "$start" "$tmp/x-$n.walk" --size 1280x720 --software || status=1
        fi
        cp "$tmp/x-$n.frames" "$OUT/x-$n-$gpu.frames" 2>/dev/null || { echo "FAIL: $name on $gpu wrote no frames"; status=1; continue; }
        read -r worst over <<<"$(awk -v x="$x" -v y="$y" '
          { t[NR] = $1; ms[NR] = $2; d = ($3 - x)^2 + ($4 - y)^2; if (NR == 1 || d < best) { best = d; k = NR } }
          END { for (i = 1; i <= NR; i++) if (t[i] >= t[k] - 2 && t[i] <= t[k] + 2) { if (ms[i] > w) w = ms[i]; if (ms[i] > 50) o++ }
                printf "%.1f %d", w, o }' "$OUT/x-$n-$gpu.frames")"
        longest="$(sed -n 's/^bench: walk .* longest_ms=\([0-9.]*\) .*/\1/p' "$OUT/x-$n-$gpu.log")"
        adapter="$(sed -n 's/^bench: walk .* adapter="\([^"]*\)".*/\1/p' "$OUT/x-$n-$gpu.log")"
        printf '%-33s %7s  %-9s  %13s  %12s  %15s  %s\n' "$name" "$c" "$gpu" "$worst" "$over" "$longest" "$adapter"
        [[ "$gpu" == soft ]] || awk -v w="$worst" 'BEGIN{exit !(w <= 50)}' || status=1
      done
    done <"$tmp/crossings.tsv"
    echo "load $(cut -d' ' -f1-3 /proc/loadavg)"
  fi
  exit $status
fi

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
  run="$(field "$walked" run)"
  stall="$(awk -v r="$run" 'BEGIN{printf "%.0f", 0.5 * 5 * r}')"
  corr="$(field "$walked" corrections)"; unexpl="$(field "$walked" unexplained)"
  ground="$(field "$walked" ground_5s)"; gap="$(field "$walked" max_gap_ticks)"
  ground1="$(field "$walked" ground_1s)"; wait_ms="$(field "$walked" snapshot_wait_ms)"
  largest="$(field "$walked" max_correction)"
  stall1="$(awk -v r="$run" 'BEGIN{printf "%.0f", 0.5 * r}')"
  loop_m="$(awk -v a="$from" -v b="$to" 'BEGIN{printf "%.0f", b - a}')"
  told="$(field "$walked" zones)"; sessions="$(field "$walked" sessions)"
  asked="$(echo "$walked" | sed -n 's/.* asked=\[\(.*\)\]$/\1/p')"
  arrived="$(field "$place" arrived)"; left="$(field "$place" left)"
  left_yaw="$(echo "$place" | sed -n 's/.* left=[^ ]* yaw=\([^ ]*\).*/\1/p')"
  metres="$(awk -v t="$travelled" 'BEGIN{printf "%.0f", t / 32}')"
  crossed="$(echo "$told" | tr ',' '\n' | awk -F@ 'NR > 1 { printf "%s%s %ss", (n++ ? ", " : ""), $1, $2 }')"
  table+=("$(printf '%-3s %-5s %6.0f..%-6.0f %6s %6s %3s (%s) %5s %5s %5.0f %7s  %s' "$k" "$name" "$from" "$to" "$metres" "$secs" "$corr" "$unexpl" \
    "$ground" "$ground1" "$(awk -v g="$gap" 'BEGIN{print (g + 1) * 1000 / 64}')" "$wait_ms" "${crossed:-none}")")
  v() { verdicts+=("$1|leg $k ($name): $2"); }
  v "$([[ "$(field "$walked" done)" == 1 ]] && echo 1)" "walked to its end, $metres m of $loop_m in $secs s"
  v "$(awk -v m="$metres" -v l="$loop_m" 'BEGIN{print (m >= 0.97 * l) ? 1 : 0}')" \
    "walked the whole of it: $metres m of its $loop_m m of loop (97% or more: none of it skipped)"
  v "$([[ "$sessions" == country:country && -z "$asked" ]] && echo 1)" "one zone process ($sessions), nothing handed or asked (${asked:-nothing})"
  v "$(awk -v g="$ground" -v m="$stall" -v r="${run:-0}" 'BEGIN{print (r > 0 && g >= m) ? 1 : 0}')" "no stall: the least ground in 5 s $ground units (half of its running at $run u/s: $stall)"
  v "$(awk -v g="$ground1" -v m="$stall1" -v r="${run:-0}" 'BEGIN{print (r > 0 && g >= m) ? 1 : 0}')" "no stop: the least ground in 1 s $ground1 units (half of its running: $stall1)"
  v "$(awk -v w="$wait_ms" -v m="$WAIT_MAX" 'BEGIN{print (w != "" && w <= m) ? 1 : 0}')" \
    "the zone never stood still for it: the longest wait for a snapshot $wait_ms ms by the wall (at most $WAIT_MAX)"
  per_min="$(awk -v c="$corr" -v s="$secs" 'BEGIN{printf "%.2f", c / ((s > 1 ? s : 1) / 60)}')"
  v "$(awk -v r="$per_min" -v m="$CORR_MAX" 'BEGIN{print (r <= m) ? 1 : 0}')" \
    "corrections $corr in $secs s, $per_min a minute (at most $CORR_MAX; unexplained $unexpl)"
  v "$(awk -v c="$largest" -v m="$CORR_UNITS" 'BEGIN{print (c != "" && c <= m) ? 1 : 0}')" \
    "the largest correction $largest units (at most $CORR_UNITS)"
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
  | sed -n 's/.* tick_us_mean=\([0-9.]*\) .* tick_us_p99=\([0-9.]*\) tick_us_max=\([0-9.]*\) late_us_max=\([0-9.]*\) .* own_us_max=\([0-9.]*\) .* tiles_wait_ms=\([0-9.]*\) .*/\1 \2 \3 \4 \5 \6/p')"
read -r n_win worst_mean worst_p99 worst_tick worst_late worst_own worst_tiles <<<"$(echo "$windows" | awk 'NF { n++; if ($1 > m) m = $1; if ($2 > p) p = $2; if ($3 > t) t = $3; if ($4 > l) l = $4; if ($5 > o) o = $5; if ($6 > w) w = $6 }
  END { printf "%d %.0f %.0f %.0f %.0f %.0f %.0f", n, m, p, t, l, o, w }')"

echo "world-walk: the country ($(basename "$LAND"), pin $want), $LEGS leg(s), port $PORT, load $load_before..$load_after"
echo "leg name  metres of loop   walked  secs corr (unexpl) gr_5s gr_1s gap_ms wait_ms  zones crossed (second of the walk)"
printf '%s\n' "${table[@]}"
for x in "${verdicts[@]}"; do verdict "${x%%|*}" "${x#*|}"; done
verdict "$(awk -v n="$n_win" -v m="$worst_mean" -v p="$worst_p99" -v mm="$MAX_MEAN" -v pp="$MAX_P99" \
  'BEGIN{print (n > 0 && m <= mm && p <= pp) ? 1 : 0}')" \
  "the zone's tick in $n_win windows while they walked: the worst mean ${worst_mean} us (line $MAX_MEAN), p99 ${worst_p99} us (line $MAX_P99)"
verdict "$(awk -v n="$n_win" -v o="$worst_own" -v m="$OWN_MAX" 'BEGIN{print (n > 0 && o <= m) ? 1 : 0}')" \
  "no tick of the zone's stood still: the longest took ${worst_own} us of its own thread's time (at most $OWN_MAX); by the wall ${worst_tick} us, the latest ${worst_late} us late, the longest wait for a tile ${worst_tiles} ms"
exit $status
