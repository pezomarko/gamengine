#!/usr/bin/env bash
# The play stack on land (docs/WORLD.md 5, docs/HUB.md 3.11): a private Postgres, the hub, and
# one zone on a land's directory (the country in one process), with people walking its roads
# and standing about its Great Square. A character's first arrival is on the land, and it is
# found where it left when it comes back. Without this script the stack is play.sh's (the
# Town, the Dungeon, the Arena), untouched.
#
#   scripts/dev/land-stack.sh start [--slot S] [--land DIR] [--fresh] [--people N] [--arrive-at PLACES]
#   scripts/dev/land-stack.sh stop [--slot S]
#   scripts/dev/land-stack.sh status [--slot S]
#   scripts/dev/land-stack.sh people [--slot S] [--people N]    (again) the walkers and the idlers
#   scripts/dev/land-stack.sh bot [--slot S] -- GM-BOT-ARGS...   one bot through the hub, on the land
#                                                                (its accounts made and marked as bots')
#   scripts/dev/land-stack.sh play [--slot S] -- PLAY.SH-ARGS... play.sh on this stack (hub ..., psql ...,
#                                                                give NAME)
#
# --land DIR: the land's directory (default target/land/pair of this checkout, built with
# `gm-tools land build pair` when it is missing). --people N: N walkers on the road from the
# West Pass to the Great Square and N idlers where newcomers arrive (default 4; 0 nobody).
# --arrive-at: where a character with no place of its own arrives (gm-server's --arrive-at;
# the land's `first` spawns come first; none: its first spawn, on the pair the West Pass).
# --slot S: the stage slot S's directory and ports (docs/BUILDING.md, "A stage per slot"), so
# that `scripts/dev/stage.sh run --slot S` drives a client against this stack; without it the
# directory $HOME/.local/share/gamengine/land and the ports 24520 to 24530 with a Postgres on
# 54331 (beside play.sh's 24500 to 24510 and 54330). GM_PLAY_DIR, GM_PLAY_PORT, GM_PLAY_PG,
# GM_PLAY_BIN and GM_PLAY_ROOT move them as they move play.sh's; GM_LAND_ZONE names the zone
# (default `country`).
#
# The files are play.sh's (pids, bots, hub.der, zone-secret, bots-password, settings.toml,
# log/): `play.sh stop`, `play.sh hub ...` and `play.sh psql ...` work on this stack too.
set -u
R="${GM_PLAY_ROOT:-$(cd "$(dirname "$0")/../.." && pwd)}"
PLAY="$R/scripts/dev/play.sh"

cmd="${1:-}"; [[ -n "$cmd" ]] && shift
SLOT=""; LAND=""; FRESH=0; PEOPLE=4; ARRIVE=""; REST=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --slot) SLOT="${2:?--slot needs a number}"; shift ;;
    --land) LAND="${2:?--land needs a directory}"; shift ;;
    --fresh) FRESH=1 ;;
    --people) PEOPLE="${2:?--people needs a number}"; shift ;;
    --arrive-at) ARRIVE="${2:?--arrive-at needs places}"; shift ;;
    --) shift; REST=("$@"); break ;;
    *) echo "land-stack: unknown argument $1"; exit 2 ;;
  esac
  shift
done

# The stack's directory and ports: a stage slot's, or the land stack's own.
if [[ -n "$SLOT" ]]; then
  [[ "$SLOT" =~ ^[0-9]{1,2}$ ]] || { echo "land-stack: --slot S is 0 to 99"; exit 2; }
  if [[ -z "${GM_STAGE_ROOT:-}" ]]; then
    if [[ -d /mnt/nvme/gm-build ]]; then GM_STAGE_ROOT=/mnt/nvme/gm-build/stage; else GM_STAGE_ROOT="$HOME/.local/share/gamengine/stage"; fi
  fi
  S=$((10#$SLOT))
  export GM_PLAY_DIR="$GM_STAGE_ROOT/slot-$S" GM_PLAY_PORT=$((26000 + 20 * S))
  export GM_PLAY_PG=$((GM_PLAY_PORT + 19))
fi
D="${GM_PLAY_DIR:-$HOME/.local/share/gamengine/land}"
P="${GM_PLAY_PORT:-24520}"
PGPORT="${GM_PLAY_PG:-54331}"
B="${GM_PLAY_BIN:-$R/target/release}"
ZONE="${GM_LAND_ZONE:-country}"
export GM_PLAY_DIR="$D" GM_PLAY_PORT="$P" GM_PLAY_PG="$PGPORT" GM_PLAY_BIN="$B" GM_PLAY_ROOT="$R"
# (The database's place, its socket and its address are play.sh's, so that play.sh's stop,
# hub and psql find them.)
PG="$D/pg"; SOCK="$D/pgsock"
[[ ${#SOCK} -gt 90 ]] && SOCK="/tmp/gamengine-play-$(id -u)"
URL="postgres://gm@localhost:$PGPORT/gm_play?host=$SOCK"
HUB=127.0.0.1:$P
mkdir -p "$D/log" "$SOCK"

secret() { # zone-secret | bots-password: the stack's own, made once, read by nobody else
  [[ -s "$D/$1" ]] || (umask 077; head -c 32 /dev/urandom | base64 | tr -d '+/=\n' >"$D/$1")
  cat "$D/$1"
}
need() {
  for b in gm-hub gm-server gm-bot; do
    [[ -x "$B/$b" ]] || { echo "missing $B/$b: cargo build --release -p gm-hub -p gm-server -p gm-bot first"; exit 1; }
  done
}
pg_up() { pg_ctl -D "$PG" status >/dev/null 2>&1; }
psql_db() { psql "$URL" "$@"; }
# A process of this stack: one of its programs, started on this directory (play.sh's rule).
mine() {
  [[ "$1" =~ ^[0-9]+$ ]] || return 1
  case "$(cat "/proc/$1/comm" 2>/dev/null)" in gm-hub|gm-server|gm-bot) ;; *) return 1 ;; esac
  { tr '\0' ' ' <"/proc/$1/cmdline"; } 2>/dev/null | /usr/bin/grep -q -F -- "$D/"
}
hub_up() { [[ -f "$D/pids" ]] && mine "$(head -1 "$D/pids")"; }
land_dir() { # the land this stack plays: named now, or the one it was started with
  if [[ -n "$LAND" ]]; then (cd "$LAND" 2>/dev/null && pwd) || echo "$LAND"
  elif [[ -s "$D/land" ]]; then cat "$D/land"
  else echo "$R/target/land/pair"; fi
}

start_pg() {
  if [[ ! -s "$PG/PG_VERSION" ]]; then
    initdb -D "$PG" -U gm --auth=trust >"$D/log/initdb.log" 2>&1 || { cat "$D/log/initdb.log"; exit 1; }
  fi
  pg_up || pg_ctl -D "$PG" -l "$D/log/postgres.log" -o "-k $SOCK -p $PGPORT -c listen_addresses=''" start >/dev/null || exit 1
  for _ in $(seq 1 50); do psql -h "$SOCK" -p "$PGPORT" -U gm -d postgres -c 'select 1' >/dev/null 2>&1 && break; sleep 0.1; done
  psql -h "$SOCK" -p "$PGPORT" -U gm -d postgres -tAc "select 1 from pg_database where datname='gm_play'" | /usr/bin/grep -q 1 \
    || psql -h "$SOCK" -p "$PGPORT" -U gm -d postgres -c 'create database gm_play' >/dev/null
}

# The roads of the country's plan as ways (`x y` in units), as scripts/check-land-swarm.sh
# lays them: the walk from the West Pass to the Great Square, the North Road, the City's three
# other streets.
ways() { # OUT_DIR
  python3 -I - "$R/assets/land/pair/world-curves.json" "$1" <<'EOF'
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
ways = {'walk': along('road.qhE', 1700 * 32.0, 0.0) + along('road.north', fork, 0.0)
        + along('street.north', 0.0, arcs(pts('street.north'))[-1]),
        'north': along('road.north', fork, ns[-1])}
for k in ('south', 'east', 'west'):
    ways[k] = along('street.' + k, 0.0, arcs(pts('street.' + k))[-1])
for name, w in ways.items():
    with open(f'{sys.argv[2]}/{name}.txt', 'w') as f:
        f.writelines(f'{x:.2f} {y:.2f}\n' for x, y in w)
EOF
}

# Accounts made and marked as bots' by the operator's hand (HUB.md 2.1), by their exact names:
# `--user` with `{i}` numbered over `--bots`, as play.sh's mark_bots.
mark_bots() { # GM-BOT ARGS...
  local n=1 user="" accounts="" i
  while [[ $# -gt 0 ]]; do
    case "$1" in --bots) n=$2; shift ;; --user) user=$2; shift ;; esac
    shift
  done
  [[ -n "$user" ]] || { echo "land-stack: a bot needs --user"; return 1; }
  for i in $(seq 0 $((n - 1))); do accounts+="${user//\{i\}/$(printf %03d "$i")},"; done
  GM_BOT_PASSWORD="$(secret bots-password)" "$B/gm-hub" --database-url "$URL" --bot-accounts "$accounts" >>"$D/log/bots.log" 2>&1
}
BOT=(--hub "$HUB" --hub-cert "$D/hub.der" --maps-dir "$R/assets/maps/built")

start() {
  need; cd "$R" || exit 1
  if hub_up; then echo "already running ($0 status${SLOT:+ --slot $SLOT})"; exit 0; fi
  local land; land="$(land_dir)"
  if [[ ! -s "$land/land.gmlm" ]]; then
    [[ -x "$B/gm-tools" ]] || { echo "no land in $land, and no $B/gm-tools to build one: cargo build --release -p gm-tools, or --land DIR"; exit 1; }
    echo "building the pair's land into $land (about 8 s)"
    "$B/gm-tools" land build pair --out "$land" >"$D/log/land-build.log" 2>&1 || { tail -5 "$D/log/land-build.log"; exit 1; }
  fi
  echo "$land" >"$D/land"
  start_pg
  : >"$D/pids"; : >"$D/bots"; rm -f "$D/hub.der" "$D/hub-web.json" "$D/stopping" "$D/$ZONE.der"
  local wipe=(); [[ "$FRESH" == 1 ]] && wipe=(--wipe)
  # The hub sends a character that has been nowhere to the land (HUB.md 3.11).
  GM_ZONE_SECRET="$(secret zone-secret)" "$B/gm-hub" --database-url "$URL" "${wipe[@]}" --listen "127.0.0.1:$P" \
    --cert-out "$D/hub.der" --key "$D/hub.key" --models-dir "$D/models" --start-zone "$ZONE" \
    --auth-per-minute 1000 --accounts-per-day 1000 \
    --web-listen "127.0.0.1:$((P + 1))" --web-info-out "$D/hub-web.json" >"$D/log/hub.log" 2>&1 &
  echo $! >>"$D/pids"
  for _ in $(seq 1 100); do [[ -s "$D/hub.der" && -s "$D/hub-web.json" ]] && break; sleep 0.1; done
  [[ -s "$D/hub.der" ]] || { tail -5 "$D/log/hub.log"; echo "the hub did not come up"; "$PLAY" stop; exit 1; }
  local arrive=(); [[ -n "$ARRIVE" ]] && arrive=(--arrive-at "$ARRIVE")
  # The country in one process (WORLD.md 5): a wild zone (every human of one team, as the
  # town is not), the land read once.
  GM_ZONE_SECRET="$(secret zone-secret)" "$B/gm-server" --land "$land" "${arrive[@]}" --wild \
    --listen "127.0.0.1:$((P + 2))" --cert-out "$D/$ZONE.der" --hub "$HUB" --hub-cert "$D/hub.der" \
    --zone-id "$ZONE" --report-secs 30 --max-players 256 --web-listen "127.0.0.1:$((P + 3))" \
    --tuning "$D/tuning.toml" >"$D/log/$ZONE.log" 2>&1 &
  echo $! >>"$D/pids"
  for _ in $(seq 1 300); do
    [[ -s "$D/$ZONE.der" ]] && /usr/bin/grep -aq "zone running" "$D/log/$ZONE.log" 2>/dev/null && break
    sleep 0.1
  done
  /usr/bin/grep -aq "zone running" "$D/log/$ZONE.log" 2>/dev/null || { tail -5 "$D/log/$ZONE.log"; echo "the zone on land did not come up"; "$PLAY" stop; exit 1; }
  # The client's settings name this stack's hub (the other lines are whoever plays').
  { printf 'hub = "%s"\nhub_cert = "%s"\n' "$HUB" "$D/hub.der"
    [[ ! -f "$D/settings.toml" ]] || /usr/bin/grep -v -E '^[[:space:]]*(hub|hub_cert)[[:space:]]*=' "$D/settings.toml" || true
  } >"$D/settings.toml.new" && mv "$D/settings.toml.new" "$D/settings.toml"
  people
  cat <<EOF
hub $HUB (cert $D/hub.der); zone $ZONE on the land $land (the map name its Welcome gives: $(basename "$land")); logs in $D/log
settings: $D/settings.toml
  status:  $0 status${SLOT:+ --slot $SLOT}
  a bot:   $0 bot${SLOT:+ --slot $SLOT} -- --user you@bots.test --register --character Name --builds blade --zone "" --behaviour wander --secs 60
  stop:    $0 stop${SLOT:+ --slot $SLOT}
EOF
}

# The people: walkers on the roads and idlers about where newcomers arrive. They are bots'
# accounts, through the hub as a player is, arrive where a character with no place of its
# own arrives (on the pair: the West Pass), and live a day (as play.sh's). The walkers walk
# the designer's walk to the Great Square and back, setting out three seconds apart; a stack
# started again finds each where it left.
people() {
  need; hub_up || { echo "start the stack first"; exit 1; }
  [[ "$PEOPLE" =~ ^[0-9]+$ ]] || { echo "land-stack: --people N"; exit 2; }
  [[ "$PEOPLE" -gt 0 ]] || return 0
  mkdir -p "$D/ways"; ways "$D/ways" || return 1
  # (Names fit their bodies: play.sh's women's presets are frostweaver and shade.)
  run_people walkers --user 'walker-{i}@bots.test' --character 'Walker{i}' \
    --names "Dario,Luka,Dino,Fran,Ivo,Marin,Roko,Toma" --builds ironclad,blade \
    --behaviour walk --patrol --walk-gap 3 --ways "$D/ways/walk.txt,$D/ways/north.txt"
  run_people idlers --user 'idler-{i}@bots.test' --character 'Idler{i}' \
    --names "Iva,Petra,Ema,Klara,Nina,Sara,Zora,Hana" --builds frostweaver,shade \
    --behaviour wander --leash 1200 --pace 0.4
  echo "$PEOPLE walkers and $PEOPLE idlers on their way to the land (logs: $D/log/walkers.log, idlers.log)"
}
run_people() { # LOG GM-BOT-ARGS...
  local log=$1; shift
  local args=(--bots "$PEOPLE" "$@" --register --zone "" --land "$(land_dir)" --secs 82800)
  mark_bots "${args[@]}" || { echo "$log: not made bots' accounts ($D/log/bots.log)"; return 1; }
  GM_BOT_PASSWORD="$(secret bots-password)" "$B/gm-bot" "${BOT[@]}" "${args[@]}" >"$D/log/$log.log" 2>&1 &
  echo $! >>"$D/bots"
}

bot() {
  need; hub_up || { echo "start the stack first"; exit 1; }
  mark_bots "${REST[@]}" || { echo "land-stack: the bot's accounts were not made ($D/log/bots.log)"; exit 1; }
  GM_BOT_PASSWORD="$(secret bots-password)" exec "$B/gm-bot" "${BOT[@]}" --land "$(land_dir)" "${REST[@]}"
}

status() {
  pg_up && echo "postgres: up ($PGPORT)" || echo "postgres: down"
  if hub_up; then
    echo "hub: up ($HUB); zone $ZONE on $(land_dir)"
    printf '%-8s %s\n' "$ZONE" "$(/usr/bin/grep -a 'zone report' "$D/log/$ZONE.log" | tail -1 | sed 's/\x1b\[[0-9;]*m//g; s/.*zone report //')"
    echo "people: $(while read -r p; do mine "$p" && echo x; done <"$D/bots" 2>/dev/null | wc -l) bot processes"
  else echo "hub: down"; fi
}

case "$cmd" in
  start) start ;;
  stop) "$PLAY" stop ;;
  status) status ;;
  people) people ;;
  bot) bot ;;
  play) "$PLAY" "${REST[@]}" ;;
  *) sed -n '2,30p' "$0"; exit 2 ;;
esac
