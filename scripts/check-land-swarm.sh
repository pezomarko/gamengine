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
# forth: the walk of W5 9.1, the North Road to the tunnel, the City's other three streets), or
# valley (a land with Monastery Valley, `first` or `country`: every bot arrives on the Green, at
# its rest place's 16 spawns; half of them wander within 1,500 units of where they arrived, the
# rest walk the valley's road from the West Pass by the Green to the Narrows back and forth,
# half of them setting out each way: assets/land/valley/walk-loop-valley.csv).
# Environment: BOTS (200), SECS (60), CASE (square), LAND (target/land/pair, built if missing),
# MAP (a map instead of the land: its bots wander), SKY_K, SKY_FAR, SKY_FULL (the full band
# by rank: WORLD.md 6), PROBE=1 (the open sky's line-of-sight probe), PORT (26443: slot 22's
# block), OUT (a directory to keep the logs in), SKIP_BUILD=1, PER_PROC (100: bots a gm-bot
# process, each its own UDP socket), STAGGER (2: the seconds between two processes' starts),
# PACE (the wanderers' pace, a share of running: 1).
#
#   LAND=target/land/country CASE=valley BOTS=64 scripts/check-land-swarm.sh   the valley holds
#
# A run fails when its bots did not receive what the zone sent (less than 95% of the bytes the
# zone sent their sessions, by the zone's count at each leave and the bots' own, or a gap of 60
# ticks, after which a client's next snapshot is a full one): until 2026-12-25 every bot of a run
# shared one socket, and at 400 and 600 the bots took in a third to a half of the snapshots
# (review RW2, F2). It fails too when no report window had every bot in, and when a number it
# checks is missing. (The share of the snapshots a bot's time asks for, 64 a second, is printed
# beside: a zone that falls behind sends fewer, and its bots receive all of them.)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export LC_NUMERIC=C
BOTS="${BOTS:-200}"
SECS="${SECS:-60}"
PER_PROC="${PER_PROC:-100}"
STAGGER="${STAGGER:-2}"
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
awk -F, 'NR > 1 { print $2, $3 }' assets/land/valley/walk-loop-valley.csv >"$tmp/valley.txt"

procs=$(( (BOTS + PER_PROC - 1) / PER_PROC ))
ticks=$(( (SECS + 10 + (procs - 1) * STAGGER) * 64 ))
world=(--land "$LAND"); botworld=(--land "$LAND")
case "$CASE" in
  square) arrive=(--arrive-at great_square); play=(--behaviour wander --leash 1500 --pace "${PACE:-1}") ;;
  roads) arrive=(--arrive-at quarry_hills,city)
         play=(--behaviour walk --patrol --ways "$tmp/walk.txt,$tmp/north.txt,$tmp/south.txt,$tmp/east.txt,$tmp/west.txt") ;;
  valley) arrive=(--arrive-at green)
          play=(--behaviour walk,walk,wander,wander --leash 1500 --pace "${PACE:-1}" --patrol --ways "$tmp/valley.txt") ;;
  *) echo "check-land-swarm: CASE is square, roads or valley"; exit 2 ;;
esac
sky=()
[[ -n "${SKY_K:-}" ]] && sky+=(--sky-k "$SKY_K")
[[ -n "${SKY_FAR:-}" ]] && sky+=(--sky-far "$SKY_FAR")
[[ -n "${SKY_FULL:-}" ]] && sky+=(--sky-full "$SKY_FULL")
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
# The bots in processes of PER_PROC, a UDP socket each, set going STAGGER seconds apart: one
# socket takes in some 13,000 snapshots a second before it loses them, and a crowd put down at
# once stacks on its spawns.
bot_pids=()
for p in $(seq 1 "$procs"); do
  n=$(( p < procs ? PER_PROC : BOTS - PER_PROC * (procs - 1) ))
  target/release/gm-bot "${botworld[@]}" --connect 127.0.0.1:$PORT --cert "$tmp/cert.der" \
    --bots "$n" --secs "$SECS" --seed "$p" "${play[@]}" > "$OUT/bots-$p.log" 2>&1 &
  bot_pids+=($!)
  (( p < procs )) && sleep "$STAGGER"
done
rss=0
while kill -0 "${bot_pids[-1]}" 2>/dev/null; do
  cur="$(awk '/VmHWM/{print $2*1024}' /proc/$SERVER_PID/status 2>/dev/null || echo 0)"
  (( cur > rss )) && rss=$cur || true
  sleep 1
done
for p in "${bot_pids[@]}"; do
  wait "$p" || { tail -20 "$OUT"/bots-*.log; echo "FAIL: a bot process did not finish"; exit 1; }
done
cat "$OUT"/bots-*.log > "$OUT/bots.log"
wait $SERVER_PID || true
SERVER_PID=""
load_after="$(cut -d' ' -f1-3 /proc/loadavg)"
clean() { sed 's/\x1b\[[0-9;]*m//g' "$1"; }
# The last full window with every bot in (a run that never had them all fails).
line="$(clean "$OUT/server.log" | grep -E "zone report tick=[0-9]+ players=$BOTS " | tail -1 || true)"
[[ -n "$line" ]] || { clean "$OUT/server.log" | grep 'zone report' | tail -3; echo "FAIL: no report window had all $BOTS bots in"; exit 1; }
field() { echo "$line" | sed -n "s/.* $1=\([0-9.]*\).*/\1/p"; }
players="$(field players)"; mean="$(field tick_us_mean)"; p50="$(field tick_us_p50)"; p99="$(field tick_us_p99)"
tx="$(field tx_bps)"; others="$(field others)"; fresh="$(field others_new_s)"; cut="$(field sky_cut)"
hidden="$(field sky_hidden)"; snapshot="$(field snapshot_us)"; sim="$(field sim_us)"
drops="$(field cap_drops_s)"; band="$(field full_band)"; halved="$(field full_halved)"
# What the bots received, a process at a time: bytes a bot a second, snapshots a bot of what
# its time asks for (64 a second), and the longest gap; weighted by the process's bots.
received="$(for f in "$OUT"/bots-*.log; do
  clean "$f" | awk '
    /^bots=/ { split($1, a, "="); n = a[2]; split($2, b, "="); secs = b[2] }
    /bytes\/s per bot/ { for (i = 1; i <= NF; i++) if ($i == "rx") rx = $(i + 2) }
    /snapshots avg/ { for (i = 1; i <= NF; i++) { if ($i == "snapshots") snaps = $(i + 2); if ($i == "max_gap") gap = $(i + 1) } }
    END { printf "%s %s %s %s %s\n", n, secs, rx, snaps, gap }'
done | awk '{ n += $1; rx += $1 * $3; share += $1 * $4 / ($2 * 64); if ($5 > gap) gap = $5; if (min == "" || $4 / ($2 * 64) < min) min = $4 / ($2 * 64) }
  END { printf "%.0f %.3f %.3f %d", rx / n, share / n, min, gap }')"
read -r rx_bps snap_share snap_min max_gap <<<"$received"
# What the zone sent the bots' sessions (its count at each leave) against what they received.
zone_tx="$(clean "$OUT/server.log" | sed -n 's/.*session at leave .*udp_tx_bytes=\([0-9]*\).*/\1/p' | awk '{ s += $1 } END { print s + 0 }')"
bots_rx="$(for f in "$OUT"/bots-*.log; do
  clean "$f" | awk '/^bots=/ { split($1, a, "="); n = a[2]; split($2, b, "="); secs = b[2] }
    /bytes\/s per bot/ { for (i = 1; i <= NF; i++) if ($i == "rx") rx = $(i + 2) }
    END { print n * secs * rx }'
done | awk '{ s += $1 } END { print s + 0 }')"
got="$(awk -v r="$bots_rx" -v t="$zone_tx" 'BEGIN { printf "%.3f", (t > 0 ? r / t : 0) }')"
corr="$(for f in "$OUT"/bots-*.log; do clean "$f" | sed -n 's/^land: .*corrections a bot a minute \([0-9.]*\) unexplained \([0-9.]*\) .*/\1 \2/p' | tail -1; done \
  | awk '{ c += $1; u += $2; k++ } END { if (k) printf "%.3f %.3f", c / k, u / k }')"
# (A map's bots print no line of their own: their corrections over the run, a minute.)
[[ -n "${corr:-}" ]] || corr="$(for f in "$OUT"/bots-*.log; do clean "$f" | sed -n 's/.*corrections avg \([0-9.]*\).*/\1/p' | tail -1; done \
  | awk -v s="$SECS" '{ c += $1; k++ } END { if (k) printf "%.3f n/a", c / k / (s / 60) }')"
read -r per_min unexpl <<<"${corr:-}"
printf 'land-swarm case=%s bots=%s procs=%s players=%s secs=%s tick_us mean=%s p50=%s p99=%s sim_us=%s snapshot_us=%s tx_bps=%s rx_bps_bot=%s received=%s snapshots_of_64_s=%s (least %s) max_gap=%s others=%s new_s=%s cut=%s cap_drops_s=%s full_band=%s halved=%s hidden=%s rss_mb=%.1f corrections_a_bot_a_min=%s unexplained_a_bot_a_min=%s load=%s..%s\n' \
  "$CASE" "$BOTS" "$procs" "$players" "$SECS" "$mean" "$p50" "$p99" "$sim" "$snapshot" "$tx" "$rx_bps" "$got" "$snap_share" "$snap_min" "$max_gap" \
  "$others" "$fresh" "$cut" "${drops:-n/a}" "${band:-n/a}" "${halved:-n/a}" "$hidden" "$(awk -v r="$rss" 'BEGIN{print r/1048576}')" "${per_min:-n/a}" "${unexpl:-n/a}" "$load_before" "$load_after"
status=0
check() { # value max label: a missing value fails
  local v="${1%.*}" m="$2" l="$3"
  if [[ -z "$v" ]]; then echo "FAIL: $l is missing"; status=1
  elif (( v > m )); then echo "OVER: $l $v exceeds $m"; status=1; else echo "OK: $l $v within $m"; fi
}
# The bots received what was sent, or the run measured nothing of a working client.
if awk -v g="$got" 'BEGIN{exit !(g >= 0.95)}' && (( max_gap < 60 )); then
  echo "OK: the bots received $got of the bytes the zone sent them, the longest gap $max_gap ticks"
else
  echo "FAIL: the bots did not receive what the zone sent: $got of its bytes, a gap of $max_gap ticks"; status=1
fi
check "$mean" "$MAX_MEAN" "tick mean us ($BOTS bots, $CASE)"
check "$p99" "$MAX_P99" "tick p99 us ($BOTS bots, $CASE)"
check "$rss" "$MAX_RSS" "server peak RSS bytes"
check "$tx" "$MAX_BPS" "server tx bytes/player/s"
exit $status
