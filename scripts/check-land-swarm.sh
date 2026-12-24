#!/usr/bin/env bash
# The ceiling of one zone process on land (docs/WORLD.md 5, 6, 11): N bots over real UDP on
# loopback on a zone running the test pair, the bots on the same machine. One run, one line:
# the tick (mean, median, p99), the bytes a player a second, what a snapshot carried, the
# zone's peak memory, corrections a bot a minute, and the machine's load beside them, against
# budgets.toml [server] and [net].
#
#   scripts/check-land-swarm.sh                   200 bots in the Great Square for 60 s
#   CASE=roads BOTS=400 scripts/check-land-swarm.sh
#   MAP=assets/maps/built/town.bsp BOTS=200 scripts/check-land-swarm.sh   the same count on a map
#
# CASE: square (every bot arrives at the Great Square's spawns and wanders within 1,500 units
# of where it arrived: the densest place the game will have) or roads (arrivals in turn at
# Quarry Hills' and the City's spawns, and every bot walks the road nearest to it back and
# forth: the walk of W5 9.1, the North Road to the tunnel, the City's other three streets).
# Environment: BOTS (200), SECS (60), CASE (square), LAND (target/land/pair, built if missing),
# MAP (a map instead of the land: its bots wander), SKY_K, SKY_FAR, PROBE=1 (the open sky's
# line-of-sight probe), PORT (26443: slot 22's block), OUT (a directory to keep the logs in),
# SKIP_BUILD=1.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export LC_NUMERIC=C
BOTS="${BOTS:-200}"
SECS="${SECS:-60}"
CASE="${CASE:-square}"
LAND="${LAND:-target/land/pair}"
MAP="${MAP:-}"
PORT="${PORT:-26443}"
budget() { awk -v sec="[$1]" -v key="$2" '/^\[/{s=$1} s==sec && $1==key {print $3; exit}' budgets.toml; }
MAX_MEAN="$(budget server max_tick_mean_us)"
MAX_P99="$(budget server max_tick_p99_us)"
MAX_RSS="$(budget server max_rss_bytes)"
MAX_BPS="$(budget net max_bytes_per_player_s)"
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-server -p gm-bot --locked -q
  [[ -n "$MAP" || -f "$LAND/land.gmlm" ]] || {
    cargo build --release -p gm-tools --locked -q
    target/release/gm-tools land build pair --out "$LAND"
  }
fi
tmp="$(mktemp -d)"
OUT="${OUT:-$tmp}"
mkdir -p "$OUT"
SERVER_PID=""
trap 'rm -rf "$tmp"; [[ -n "$SERVER_PID" ]] && kill "$SERVER_PID" 2>/dev/null || true' EXIT

# The ways, from the plan's lines in whole units (W5 1.1), as gm-tools' walk test lays the walk.
python3 -I - assets/land/pair/world-curves.json "$tmp" <<'EOF'
import json, math, sys
lines = json.load(open(sys.argv[1]))['lines']
pts = lambda k: [tuple(map(float, p)) for p in lines[k]['u']]
def arcs(p):
    s = [0.0]
    for a, b in zip(p, p[1:]): s.append(s[-1] + math.dist(a, b))
    return s
def at(p, s, v):
    for k in range(1, len(p)):
        if s[k] >= v:
            t = (v - s[k-1]) / max(s[k] - s[k-1], 1e-9)
            return (p[k-1][0] + (p[k][0] - p[k-1][0]) * t, p[k-1][1] + (p[k][1] - p[k-1][1]) * t)
    return p[-1]
def along(k, a, b):
    p = pts(k); s = arcs(p); lo, hi = min(a, b), max(a, b)
    seg = [at(p, s, lo)] + [q for q, v in zip(p, s) if lo < v < hi] + [at(p, s, hi)]
    return seg if a <= b else seg[::-1]
north = pts('road.north'); ns = arcs(north)
fork = min(zip(north, ns), key=lambda q: math.dist(q[0], (-2400.0, 81600.0)))[1]
street = arcs(pts('street.north'))[-1]
ways = {'walk': along('road.qhE', 1700 * 32.0, 0.0) + along('road.north', fork, 0.0)
        + along('street.north', 0.0, street) + [(0.0, 7.75 * 32)],
        'north': along('road.north', fork, ns[-1])}
for k in ('south', 'east', 'west'):
    ways[k] = along('street.' + k, 0.0, arcs(pts('street.' + k))[-1])
for name, w in ways.items():
    with open(f'{sys.argv[2]}/{name}.txt', 'w') as f:
        f.writelines(f'{x:.2f} {y:.2f}\n' for x, y in w)
EOF

ticks=$(( (SECS + 10) * 64 ))
world=(--land "$LAND"); botworld=(--land "$LAND")
case "$CASE" in
  square) arrive=(--arrive-at great_square); play=(--behaviour wander --leash 1500 --pace "${PACE:-1}") ;;
  roads) arrive=(--arrive-at quarry_hills,city)
         play=(--behaviour walk --patrol --ways "$tmp/walk.txt,$tmp/north.txt,$tmp/south.txt,$tmp/east.txt,$tmp/west.txt") ;;
  *) echo "check-land-swarm: CASE is square or roads"; exit 2 ;;
esac
sky=()
[[ -n "${SKY_K:-}" ]] && sky+=(--sky-k "$SKY_K")
[[ -n "${SKY_FAR:-}" ]] && sky+=(--sky-far "$SKY_FAR")
[[ "${PROBE:-}" == 1 ]] && sky+=(--sky-probe)
if [[ -n "$MAP" ]]; then
  world=(--map "$MAP"); botworld=(--map "$MAP"); arrive=(); sky=(); play=(--behaviour wander); CASE=map
fi
load_before="$(cut -d' ' -f1-3 /proc/loadavg)"
target/release/gm-server "${world[@]}" "${arrive[@]}" "${sky[@]}" --wild --listen 127.0.0.1:$PORT \
  --cert-out "$tmp/cert.der" --max-players $((BOTS + 8)) --ticks $ticks --report-secs 10 \
  > "$OUT/server.log" 2>&1 &
SERVER_PID=$!
for _ in $(seq 1 60); do [[ -s "$tmp/cert.der" ]] && break; sleep 0.25; done
sleep 0.5
target/release/gm-bot "${botworld[@]}" --connect 127.0.0.1:$PORT --cert "$tmp/cert.der" \
  --bots "$BOTS" --secs "$SECS" "${play[@]}" > "$OUT/bots.log" 2>&1 &
BOTS_PID=$!
rss=0
for _ in $(seq 1 $((SECS + 8))); do
  sleep 1
  cur="$(awk '/VmHWM/{print $2*1024}' /proc/$SERVER_PID/status 2>/dev/null || echo 0)"
  (( cur > rss )) && rss=$cur || true
done
wait $BOTS_PID || { tail -20 "$OUT/bots.log"; echo "FAIL: bots did not finish"; exit 1; }
wait $SERVER_PID || true
SERVER_PID=""
load_after="$(cut -d' ' -f1-3 /proc/loadavg)"
clean() { sed 's/\x1b\[[0-9;]*m//g' "$1"; }
# The last full window with every bot in, else the fullest.
line="$(clean "$OUT/server.log" | grep -E "zone report tick=[0-9]+ players=$BOTS " | tail -1 || true)"
[[ -n "$line" ]] || line="$(clean "$OUT/server.log" | grep 'zone report' | sort -t= -k3 -n | tail -1)"
field() { echo "$line" | sed -n "s/.* $1=\([0-9.]*\).*/\1/p"; }
players="$(field players)"; mean="$(field tick_us_mean)"; p50="$(field tick_us_p50)"; p99="$(field tick_us_p99)"
tx="$(field tx_bps)"; others="$(field others)"; fresh="$(field others_new_s)"; cut="$(field sky_cut)"
hidden="$(field sky_hidden)"; snapshot="$(field snapshot_us)"; sim="$(field sim_us)"
corr="$(clean "$OUT/bots.log" | sed -n 's/.*corrections avg \([0-9.]*\).*/\1/p' | tail -1)"
unexpl="$(clean "$OUT/bots.log" | sed -n 's/.*unexplained \([0-9.]*\) (max.*/\1/p' | tail -1)"
per_min="$(awk -v c="${corr:-0}" -v s="$SECS" 'BEGIN{printf "%.3f", c / (s / 60)}')"
printf 'land-swarm case=%s bots=%s players=%s secs=%s tick_us mean=%s p50=%s p99=%s sim_us=%s snapshot_us=%s tx_bps=%s others=%s new_s=%s cut=%s hidden=%s rss_mb=%.1f corrections_a_bot_a_min=%s unexplained_a_bot_a_min=%s load=%s..%s\n' \
  "$CASE" "$BOTS" "$players" "$SECS" "$mean" "$p50" "$p99" "$sim" "$snapshot" "$tx" "$others" "$fresh" \
  "$cut" "$hidden" "$(awk -v r="$rss" 'BEGIN{print r/1048576}')" "$per_min" "${unexpl:-n/a}" "$load_before" "$load_after"
status=0
check() { # value max label
  local v="${1%.*}" m="$2" l="$3"
  if (( ${v:-0} > m )); then echo "OVER: $l $v exceeds $m"; status=1; else echo "OK: $l $v within $m"; fi
}
check "$mean" "$MAX_MEAN" "tick mean us ($BOTS bots, $CASE)"
check "$p99" "$MAX_P99" "tick p99 us ($BOTS bots, $CASE)"
check "$rss" "$MAX_RSS" "server peak RSS bytes"
check "$tx" "$MAX_BPS" "server tx bytes/player/s"
exit $status
