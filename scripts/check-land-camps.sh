#!/usr/bin/env bash
# Minds on land over the wire (docs/WORLD.md 7, "Minds on land"; section 11): a zone on the pair
# with development posts (`gm-server --posts`), and bots of the Soldier's kit (the build
# `blade`, `--behaviour duelist`) that arrive in sight of the camps, pull them and fight them,
# over real UDP on loopback.
#
#   CASE=fight   one camp of five on the hills by the West Pass (its leader, a sentinel, at its
#                fire; two cutthroats and two venomers round him), one bot arriving at the pass
#   CASE=awake   sixteen camps of four (a sentinel, a cutthroat, a venomer, a shield-bearer)
#                round the Great Square's sixteen spawns, a bot arriving at each spawn: 64
#                creatures awake
#
# The posts are written into a scratch file: nothing of them ships in the pair's inputs. Prints
# the zone's report with every bot in (the tick's median and 99th hundredth, the bytes a player,
# the tiles held), the zone's peak memory, the creatures' chases (who pulled whom, how far each
# chased, where each stood when its fight was over) and the bots' kills and deaths, and checks
# them against budgets.toml.
#
#   SECS (60), LAND (target/land/pair), PORT (26460), OUT (a scratch directory: the logs),
#   SKIP_BUILD=1 to use the release binaries as they are.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export LC_NUMERIC=C
CASE="${CASE:-fight}"
SECS="${SECS:-60}"
LAND="${LAND:-target/land/pair}"
PORT="${PORT:-26460}"
budget() { awk -v sec="[$1]" -v key="$2" '/^\[/{s=$1} s==sec && $1==key {print $3; exit}' budgets.toml; }
MAX_MEAN="$(budget server max_tick_mean_us)"
MAX_P99="$(budget server max_tick_p99_us)"
MAX_RSS="$(budget server max_rss_bytes)"
MAX_BPS="$(budget net max_bytes_per_player_s)"
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-server -p gm-bot --locked -q
  [[ -f "$LAND/land.gmlm" ]] || {
    cargo build --release -p gm-tools --locked -q
    target/release/gm-tools land build pair --out "$LAND"
  }
fi
tmp="$(mktemp -d)"
OUT="${OUT:-$tmp}"
mkdir -p "$OUT"
SERVER_PID=""
trap 'rm -rf "$tmp"; [[ -n "$SERVER_PID" ]] && kill "$SERVER_PID" 2>/dev/null || true' EXIT

# The posts: a camp is its leader at the middle and the rest round him, 224 units off. A
# development post stands on the land's ground under its x and y (its z is not read).
python3 -I - "$CASE" "$tmp/posts.map" <<'EOF'
import math, sys
case, out = sys.argv[1], sys.argv[2]
posts = []
def camp(name, x, y, rows, facing):
    posts.append((rows[0], name, x, y, facing))
    for k, row in enumerate(rows[1:]):
        a = 2 * math.pi * k / (len(rows) - 1)
        posts.append((row, name, x + 224 * math.cos(a), y + 224 * math.sin(a), facing))
if case == 'fight':
    # On open hillside south-west of the West Pass's start (slope 0.06 over 300 units, nothing
    # standing within 300), 1,000 units from it the way it faces, facing it.
    camp('pass_camp', 49517, 95103, ['sentinel', 'cutthroat', 'venomer', 'cutthroat', 'venomer'], 63)
elif case == 'awake':
    # Round the Great Square's ring of spawns (radius 1,280 about its middle, the paving level
    # there): a camp 620 units out from each spawn, facing it.
    for k in range(16):
        a = 2 * math.pi * k / 16
        camp(f'square_{k}', 1900 * math.cos(a), 1900 * math.sin(a),
             ['sentinel', 'cutthroat', 'venomer', 'shieldbearer'], (math.degrees(a) + 180) % 360)
else:
    sys.exit('check-land-camps: CASE is fight or awake')
with open(out, 'w') as f:
    for row, name, x, y, facing in posts:
        f.write('{\n"classname" "gm_creature"\n"creature" "%s"\n"encounter" "%s"\n'
                '"origin" "%.0f %.0f 0"\n"angle" "%.0f"\n}\n' % (row, name, x, y, facing))
print(len(posts))
EOF
case "$CASE" in
  fight) arrive=(--arrive-at west_pass); BOTS=1 ;;
  awake) arrive=(--arrive-at great_square); BOTS=16 ;;
esac
ticks=$(( (SECS + 10) * 64 ))
load_before="$(cut -d' ' -f1-3 /proc/loadavg)"
RUST_LOG=info target/release/gm-server --land "$LAND" --posts "$tmp/posts.map" "${arrive[@]}" --wild \
  --listen 127.0.0.1:$PORT --cert-out "$tmp/cert.der" --max-players $((BOTS + 8)) --ticks $ticks \
  --report-secs 10 > "$OUT/server.log" 2>&1 &
SERVER_PID=$!
for _ in $(seq 1 240); do [[ -s "$tmp/cert.der" ]] && break; sleep 0.25; done
[[ -s "$tmp/cert.der" ]] || { tail -20 "$OUT/server.log"; echo "FAIL: the zone did not start"; exit 1; }
sleep 0.5
target/release/gm-bot --land "$LAND" --connect 127.0.0.1:$PORT --cert "$tmp/cert.der" \
  --bots "$BOTS" --secs "$SECS" --seed 1 --behaviour duelist --builds blade > "$OUT/bots.log" 2>&1 &
BOT_PID=$!
rss=0
while kill -0 "$BOT_PID" 2>/dev/null; do
  cur="$(awk '/VmHWM/{print $2*1024}' /proc/$SERVER_PID/status 2>/dev/null || echo 0)"
  (( cur > rss )) && rss=$cur || true
  sleep 1
done
wait "$BOT_PID" || { tail -20 "$OUT/bots.log"; echo "FAIL: the bots did not finish"; exit 1; }
wait $SERVER_PID || true
SERVER_PID=""
load_after="$(cut -d' ' -f1-3 /proc/loadavg)"
clean() { sed 's/\x1b\[[0-9;]*m//g' "$1"; }
echo "== the zone's start"
clean "$OUT/server.log" | grep -E "land loaded|development posts|minds ready" || true
echo "== the fights (who pulled whom, how far each chased, where each stood at the end)"
clean "$OUT/server.log" | grep -E "a creature's chase|encounter=" | sed 's/^.*INFO [a-z_:]*: //' || true
line="$(clean "$OUT/server.log" | grep -E "zone report tick=[0-9]+ players=$BOTS " | tail -1 || true)"
[[ -n "$line" ]] || { clean "$OUT/server.log" | grep 'zone report' | tail -3; echo "FAIL: no report window had all $BOTS bots in"; exit 1; }
field() { echo "$line" | sed -n "s/.* $1=\([0-9.]*\).*/\1/p"; }
mean="$(field tick_us_mean)"; p50="$(field tick_us_p50)"; p99="$(field tick_us_p99)"
tx="$(field tx_bps)"; minds_us="$(field minds_us)"; held="$(field tiles_held)"; mb="$(field tiles_mb)"
built="$(field tiles_built)"; unheld="$(field tiles_unheld)"; renew="$(field tiles_renew_ms)"
searches="$(field searches)"; gave_up="$(field gave_up)"
hits="$(field hits)"; kills="$(field kills)"
# The most records the datagram's cap carried stale or left out, a client a second, in any window
# (WORLD.md 13, F5: a fight's bolts are sent whatever the count).
cap_drops="$(clean "$OUT/server.log" | grep -o 'cap_drops_s=[0-9.]*' | cut -d= -f2 | sort -n | tail -1)"
echo "== the bots"
clean "$OUT/bots.log" | grep -E "^bots=|bytes/s per bot|own_kills|^  " | head -24
printf 'land-camps case=%s bots=%s secs=%s tick_us mean=%s p50=%s p99=%s minds_us=%s tx_bps=%s hits=%s kills=%s tiles_held=%s tiles_mb=%s tiles_built=%s tiles_unheld=%s renew_ms=%s searches=%s gave_up=%s rss_mb=%.1f cap_drops_s_most=%s load=%s..%s\n' \
  "$CASE" "$BOTS" "$SECS" "$mean" "$p50" "$p99" "$minds_us" "$tx" "$hits" "$kills" "$held" "$mb" "$built" "$unheld" "$renew" "$searches" "$gave_up" \
  "$(awk -v r="$rss" 'BEGIN{print r/1048576}')" "${cap_drops:-0}" "$load_before" "$load_after"
status=0
check() { # value max label: a missing value fails
  local v="${1%.*}" m="$2" l="$3"
  if [[ -z "$v" ]]; then echo "FAIL: $l is missing"; status=1
  elif (( v > m )); then echo "OVER: $l $v exceeds $m"; status=1; else echo "OK: $l $v within $m"; fi
}
check "$mean" "$MAX_MEAN" "tick mean us ($CASE)"
check "$p99" "$MAX_P99" "tick p99 us ($CASE)"
check "$rss" "$MAX_RSS" "peak memory bytes ($CASE)"
check "$tx" "$MAX_BPS" "bytes a player a second ($CASE)"
if [[ "${unheld:-0}" != 0 ]]; then echo "NOTE: $unheld searches met a tile nobody held"; fi
(( ${hits%.*} > 0 )) || { echo "FAIL: nobody struck anybody"; status=1; }
exit $status
