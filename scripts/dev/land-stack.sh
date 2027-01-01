#!/usr/bin/env bash
# The play stack on land (docs/WORLD.md 5, docs/HUB.md 3.11): a private Postgres, the hub, and
# one zone on a land's directory (the country in one process), with people walking its roads
# and standing about its Great Square. A character's first arrival is on the land, and it is
# found where it left when it comes back. Without this script the stack is play.sh's (the
# Town, the Dungeon, the Arena), untouched.
#
#   scripts/dev/land-stack.sh start [--slot S] [--land DIR | --country] [--fresh] [--people N] [--arrive-at PLACES] [--journey]
#                                   [--beside-town]
#   scripts/dev/land-stack.sh stop [--slot S]
#   scripts/dev/land-stack.sh status [--slot S]
#   scripts/dev/land-stack.sh people [--slot S] [--people N]    (again) the walkers and the idlers
#   scripts/dev/land-stack.sh bot [--slot S] -- GM-BOT-ARGS...   one bot through the hub, on the land
#                                                                (its accounts made and marked as bots')
#   scripts/dev/land-stack.sh play [--slot S] -- PLAY.SH-ARGS... play.sh on this stack (hub ..., psql ...,
#                                                                give NAME)
#   scripts/dev/land-stack.sh place [--slot S] -- NAME X,Y,Z YAW  a character that is offline set down
#                                                                on the land, where it arrives next
#
# --land DIR: the land's directory (default target/land/pair of this checkout, built with
# `gm-tools land build pair` when it is missing). --country: the country's nine zones
# (target/land/country, built with `gm-tools land build country` when it is missing; the
# world walk's, scripts/check-world-walk.sh). --people N: N walkers on the road from the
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
# --journey (docs/WORLD.md 16, "The journey on land"): the first build (the pair and Monastery
# Valley) played as the journey's Town, beside today's Town: the zone's id is `town` (GM_LAND_ZONE
# names another) and so is its map's name, the land's directory's (a trial's `map` is read
# against it: target/land/town, a link to target/land/first, built when missing; --land DIR names
# another directory called `town`), with the Dungeon and the Arena beside it as map zones,
# started as play.sh starts them; the land's zone lends the Dungeon's three in Monastery Valley
# to a bound character (docs/COMPANIONS.md 3.4). A new character arrives at the Gateway, among the valley's
# people (its places); --people N > 0 brings play.sh's five sellers to the Green's stall grid
# (any N; 0: nobody). The stack remembers it was started so: status, people and bot know.
#
# --beside-town (docs/HUB.md 3.12, "Two places to begin"): the journey's land AND today's Town
# under one hub, so that whoever enters the world chooses where to begin. It is --journey with
# two differences: the land's zone has an id of its own, `monastery_valley` (GM_LAND_ZONE names
# another; its map's name stays `town`, which the journey's trials are read against), and the
# Town's map runs beside it as the zone `town`, with play.sh's people in it (its sellers, its
# strollers, Bojan, the avatars for hire, the Arena's duelists: `play.sh people`). The Green's
# five sellers are then people of their own (other names, accounts `valley-...@bots.test`): a
# character stands in one place. A character that has been nowhere and names no zone arrives
# in the valley (the hub's --start-zone); the client asks (CLIENT.md 4.2).
#
# The files are play.sh's (pids, bots, hub.der, zone-secret, bots-password, settings.toml,
# log/): `play.sh stop`, `play.sh hub ...` and `play.sh psql ...` work on this stack too.
set -u
R="${GM_PLAY_ROOT:-$(cd "$(dirname "$0")/../.." && pwd)}"
PLAY="$R/scripts/dev/play.sh"

cmd="${1:-}"; [[ -n "$cmd" ]] && shift
SLOT=""; LAND=""; FRESH=0; PEOPLE=4; ARRIVE=""; REST=(); JOURNEY=0; BESIDE=0; BUILD=pair
while [[ $# -gt 0 ]]; do
  case "$1" in
    --slot) SLOT="${2:?--slot needs a number}"; shift ;;
    --land) LAND="${2:?--land needs a directory}"; shift ;;
    --country) LAND="$R/target/land/country"; BUILD=country ;;
    --fresh) FRESH=1 ;;
    --journey) JOURNEY=1 ;;
    --beside-town) JOURNEY=1; BESIDE=1 ;;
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
# (A stack started with --journey is one still for the commands that follow; a start
# without it is not.)
[[ "$cmd" != start && -f "$D/journey" ]] && JOURNEY=1
[[ "$cmd" != start && -f "$D/beside-town" ]] && BESIDE=1
if [[ "$BESIDE" == 1 ]]; then ZONE="${GM_LAND_ZONE:-monastery_valley}"
elif [[ "$JOURNEY" == 1 ]]; then ZONE="${GM_LAND_ZONE:-town}"; else ZONE="${GM_LAND_ZONE:-country}"; fi
[[ "$BESIDE" == 1 && "$ZONE" == town ]] && { echo "land-stack: --beside-town runs the Town as the zone town: the land's zone needs another id"; exit 2; }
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
  # (`pwd` and not `pwd -P`: the journey's land is a link whose name is the map's.)
  if [[ -n "$LAND" ]]; then (cd "$LAND" 2>/dev/null && pwd) || echo "$LAND"
  elif [[ "$JOURNEY" == 1 && "$cmd" == start ]]; then echo "$R/target/land/town"
  elif [[ -s "$D/land" ]]; then cat "$D/land"
  else echo "$R/target/land/pair"; fi
}
# A land built from other inputs than this tree's is not this tree's (board card TB-260: a gate
# ran green on another commit's land): as scripts/build-web.sh holds its lands, the manifest's
# FNV-1a 64 is held to the first line of the build's pin (`land <hash>`), and a land of this
# checkout's own (not one named with --land) is built again when they differ.
land_pin_of() { # BUILD: its pin file
  case "$1" in
    pair) echo "$R/assets/land/pair/pin.txt" ;;
    first) echo "$R/assets/land/valley/pin.txt" ;;
    country) echo "$R/assets/land/six/pin.txt" ;;
    lake) echo "$R/assets/land/six/pin-lake.txt" ;;
  esac
}
land_hash() { # FILE: its FNV-1a 64
  python3 -I -c 'import sys
h = 0xcbf29ce484222325
for b in open(sys.argv[1], "rb").read():
    h = ((h ^ b) * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
print("0x%016x" % h)' "$1"
}
land_want() { # BUILD: the land's hash its pin says
  local pin; pin="$(land_pin_of "$1")"
  [[ -n "$pin" && -f "$pin" ]] && sed -n 's/^land \(0x[0-9a-f]*\)$/\1/p' "$pin" | head -1
}
fresh_land() { # DIR BUILD: build DIR again when its land is there and not its pin's
  local dir=$1 build=$2 want have
  [[ -s "$dir/land.gmlm" ]] || return 0
  want="$(land_want "$build")"; have="$(land_hash "$dir/land.gmlm")"
  [[ -z "$want" || "$have" == "$want" ]] && return 0
  echo "land-stack: the land in $dir is $have, not its pin's $want ($build): building it again"
  [[ -x "$B/gm-tools" ]] || { echo "land-stack: no $B/gm-tools to build it: cargo build --release -p gm-tools, or --land DIR"; exit 1; }
  rm -rf "$dir"
}
# The journey's land (--journey): a directory called `town`, the name its zone's map goes by;
# by default target/land/town, a link to the first build beside it, built when missing.
journey_land() { # LAND-DIR
  local land=$1
  [[ "$(basename "$land")" == town ]] || { echo "land-stack: --journey plays a land whose directory is called town (the map name the Town's trials are read against), not $land"; exit 2; }
  [[ -n "$LAND" ]] && return 0
  local first; first="$(dirname "$land")/first"
  fresh_land "$first" first
  if [[ ! -s "$first/land.gmlm" ]]; then
    [[ -x "$B/gm-tools" ]] || { echo "no land in $first, and no $B/gm-tools to build one: cargo build --release -p gm-tools"; exit 1; }
    echo "building the first build's land into $first (about 6 s)"
    mkdir -p "$(dirname "$first")"
    "$B/gm-tools" land build first --out "$first" >"$D/log/land-build.log" 2>&1 || { tail -5 "$D/log/land-build.log"; exit 1; }
  fi
  [[ -L "$land" || ! -e "$land" ]] || { echo "land-stack: $land is there and is no link: --land it, or move it"; exit 1; }
  # Every slot of a worktree shares the link: it is made only when missing or pointing
  # elsewhere, so one slot's start never swaps it under another's running stack.
  [[ "$(readlink "$land" 2>/dev/null)" == first ]] || ln -sfn first "$land"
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
BOT=(--hub "$HUB" --hub-cert "$D/hub.der" --maps-dir "$R/assets/maps/built" --content "$R/assets/content")

# A map zone beside the land (--journey), as play.sh starts its zones.
map_zone() { # ID PORT EXTRA...
  local id=$1 port=$2; shift 2
  GM_ZONE_SECRET="$(secret zone-secret)" "$B/gm-server" --map "$R/assets/maps/built/$id.bsp" \
    --listen "127.0.0.1:$port" --cert-out "$D/$id.der" --hub "$HUB" --hub-cert "$D/hub.der" \
    --zone-id "$id" --report-secs 30 --web-listen "127.0.0.1:$((port + 1))" \
    --tuning "$D/tuning.toml" "$@" >"$D/log/$id.log" 2>&1 &
  echo $! >>"$D/pids"
}

# The journey's sellers (--journey): play.sh's five, by its names of a fresh database and the
# looks they are drawn with (`look=Name`).
SELLERS=("keeper=Weapon Seller Mara" "quartermaster=Supplier Jure" "armourer=Armour Seller Marta"
  "weaponsmith=Weapon Seller Stipe" "outfitter=Fine Goods Lucija")
# The Town's five, as play.sh names them in a fresh database: the looks the Town's zone draws
# them with when it runs beside the land (--beside-town).
TOWN_SELLERS=("${SELLERS[@]}")
# Beside the Town the Green's five are people of their own: a character stands in one place.
# Their accounts and logs carry `valley-` before the trade.
SELLER_LOG=""
if [[ "$BESIDE" == 1 ]]; then
  SELLERS=("keeper=Weapon Seller Ivka" "quartermaster=Supplier Tome" "armourer=Armour Seller Kata"
    "weaponsmith=Weapon Seller Vinko" "outfitter=Fine Goods Jagoda")
  SELLER_LOG="valley-"
fi
# Their stock is play.sh's: the keeper's twelve weapons (a plain and a fine of each preset's)
# and the quartermaster's lots as it hands them; the three equipment sellers' lists read from it.
KEEPER_STOCK=("sword core/iron,frame/oak" "sword core/dragonbone,frame/whalebone,catalyst/ember,gem/opal"
  "dagger core/iron,frame/oak" "dagger core/dragonbone,frame/ash,catalyst/umbra,gem/opal"
  "greatsword core/iron,frame/oak" "greatsword core/dragonbone,frame/whalebone,catalyst/basalt,gem/opal"
  "staff core/iron,frame/ash" "staff core/dragonbone,frame/whalebone,catalyst/rime,gem/opal"
  "hammer core/iron,frame/oak" "hammer core/dragonbone,frame/whalebone,catalyst/umbra,gem/opal"
  "musket core/iron,frame/oak" "musket core/dragonbone,frame/whalebone,gem/opal")
lot() { awk -v id="\"$1\"" '$1 == "id" { t = $3 } t == id && $1 == "lot" { print $3; exit }' "$R/assets/content/items.toml"; }
# The Green's stall tiles, `x,y,z` a line (40 units over the grid), in the order a keeper counts
# them (rows, and the columns in each): the valley's market, from its places' table.
green_tiles() {
  python3 -I - "$R/assets/land/valley/entities.map.txt" <<'EOF'
import re, sys
for body in re.findall(r'\{([^{}]*)\}', open(sys.argv[1]).read()):
    kv = dict(re.findall(r'"([^"]+)" "([^"]*)"', body))
    if kv.get('classname') != 'gm_stall_grid':
        continue
    x, y, z = map(float, kv['origin'].split())
    pitch = float(kv.get('pitch', '0'))
    for row in range(int(kv['rows'])):
        for col in range(int(kv['cols'])):
            print(f'{x + col * pitch:.0f},{y + row * pitch:.0f},{z + 40:.0f}')
EOF
}
# What a seller holds of a template (all: an empty one), at its stall or carried.
held() { # NAME [TEMPLATE]
  psql_db -Atc "select count(*) from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id \
    or c.id = (select owner_character from stalls s where s.holder_id = h.id) where c.name = '$1'${2:+ and i.template = '$2'}" 2>/dev/null || echo 1
}
hand() { "$B/gm-hub" --database-url "$URL" --grant-item "$@" >>"$D/log/grants.log" 2>&1; }
# One seller: made, stood on its tile before it first plays (the Gateway, where it would
# arrive, is inside the monastery's wall, a long walk from the market), its bot keeping a
# stall on the first free tile from there; handed play.sh's stock when it lacks it.
seller_on_green() { # TRADE NAME X,Y,Z
  local trade=$1 log="$SELLER_LOG$1" name=$2 at=$3 n
  local who=(--bots 1 --user "$log@bots.test" --register --character "$name" --builds ironclad --zone "" --land "$(land_dir)")
  mark_bots "${who[@]}" || { echo "$log: not made a bot's account ($D/log/bots.log)"; return 1; }
  if pgrep -f -- "--hub $HUB .*--character $name " >/dev/null; then echo "$name is on the Green already"; else
    GM_BOT_PASSWORD="$(secret bots-password)" "$B/gm-bot" "${BOT[@]}" "${who[@]}" --secs 0 >"$D/log/$log-reg.log" 2>&1
    for n in 1 2 3 4 5; do
      "$B/gm-hub" --database-url "$URL" --place "$name" "$ZONE" "$at" 180 >>"$D/log/places.log" 2>&1 && break
      sleep 0.2
    done
    GM_BOT_PASSWORD="$(secret bots-password)" "$B/gm-bot" "${BOT[@]}" "${who[@]}" --stalls 1 --sell-at ladder \
      --secs 82800 --behaviour stroll >"$D/log/$log.log" 2>&1 &
    echo $! >>"$D/bots"
    for _ in $(seq 1 100); do /usr/bin/grep -aq "stall stands" "$D/log/$log.log" 2>/dev/null && break; sleep 0.2; done
  fi
  local item
  case "$trade" in
    keeper) [[ "$(held "$name")" == 0 ]] && for item in "${KEEPER_STOCK[@]}"; do hand "$name" $item; done ;;
    quartermaster)
      # (Three rounds, one stack of each kind a round, each listed before the next: two stacks
      # of one kind in one inventory merge into one.)
      if [[ "$(held "$name")" == 0 ]]; then
        for _ in 1 2 3; do
          for item in kit ball pistol_round carbine_round; do hand "$name" "$item" "$(lot "$item")"; done
          for _ in $(seq 1 50); do
            [[ "$(psql_db -Atc "select count(*) from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id \
              where h.kind = 'character' and c.name = '$name'" 2>/dev/null || echo 1)" == 0 ]] && break
            sleep 0.2
          done
        done
      fi ;;
    *)
      local stock=()
      eval "$(sed -n "/^${trade^^}_STOCK=(/,/)\$/p" "$PLAY")"
      eval "stock=(\"\${${trade^^}_STOCK[@]}\")"
      for item in "${stock[@]}"; do [[ "$(held "$name" "${item%% *}")" == 0 ]] && hand "$name" $item; done ;;
  esac
  return 0
}
sellers_on_green() {
  local tiles=() i who
  mapfile -t tiles < <(green_tiles)
  [[ ${#tiles[@]} -gt 0 ]] || { echo "land-stack: no stall grid in the valley's places"; return 1; }
  for i in "${!SELLERS[@]}"; do
    who="${SELLERS[$i]}"
    seller_on_green "${who%%=*}" "${who#*=}" "${tiles[$((i % ${#tiles[@]}))]}"
  done
  echo "${#SELLERS[@]} sellers on the Green's stall grid (logs: $D/log/${SELLER_LOG}keeper.log, ...)"
}

start() {
  need; cd "$R" || exit 1
  if hub_up; then echo "already running ($0 status${SLOT:+ --slot $SLOT})"; exit 0; fi
  local land; land="$(land_dir)"
  if [[ "$JOURNEY" == 1 ]]; then journey_land "$land"; : >"$D/journey"; else rm -f "$D/journey"; fi
  if [[ "$BESIDE" == 1 ]]; then : >"$D/beside-town"; else rm -f "$D/beside-town"; fi
  [[ -n "$LAND" || "$JOURNEY" == 1 ]] || fresh_land "$land" "$BUILD"
  if [[ ! -s "$land/land.gmlm" ]]; then
    [[ -x "$B/gm-tools" ]] || { echo "no land in $land, and no $B/gm-tools to build one: cargo build --release -p gm-tools, or --land DIR"; exit 1; }
    echo "building the land $BUILD into $land (8 to 12 s)"
    "$B/gm-tools" land build "$BUILD" --out "$land" >"$D/log/land-build.log" 2>&1 || { tail -5 "$D/log/land-build.log"; exit 1; }
  fi
  echo "$land" >"$D/land"
  # Which land this stack plays, said before anything is played on it (TB-260).
  local build=$BUILD; [[ "$JOURNEY" == 1 ]] && build=first
  local have want; have="$(land_hash "$land/land.gmlm")"; want="$(land_want "$build")"
  if [[ -n "$LAND" && "$JOURNEY" != 1 ]]; then
    echo "land-stack: land $land $have (named with --land: not held to a pin)"
  elif [[ "$have" == "$want" ]]; then
    echo "land-stack: land $land $have, its pin's ($build)"
  else
    echo "land-stack: land $land $have, NOT its pin's $want ($build)"
  fi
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
  # The journey's traders are drawn as traders, by their names (play.sh's, of a fresh database).
  local looks=() lend=() arena_door="" dungeon_door=""
  if [[ "$JOURNEY" == 1 ]]; then
    local who
    for who in "${SELLERS[@]}"; do looks+=(--keeper-look "${who#*=}=${who%%=*}"); done
    # The Arena's and the Dungeon's doors, read from play.sh as scripts/check-journey.sh reads
    # them. The valley lends the Dungeon's three to a bound character (its journey past the
    # Rite) while he stands in it, to 32 of them at once (docs/COMPANIONS.md 3.4 and 14).
    arena_door="$(sed -n 's/^ *zone arena .*--requires \([a-z_,]*\).*/\1/p' "$PLAY")"
    dungeon_door="$(sed -n 's/^ *zone dungeon .*--requires \([a-z_,]*\).*/\1/p' "$PLAY")"
    [[ -n "$arena_door" && -n "$dungeon_door" ]] || { echo "land-stack: no 'zone arena|dungeon ... --requires' in $PLAY"; "$PLAY" stop; exit 1; }
    lend=(--squads --recruits ironclad,mender,frostweaver --lend-in monastery_valley --lend-after rite --lend-most 32)
  fi
  # The country in one process (WORLD.md 5): a wild zone (every human of one team, as the
  # town is not), the land read once.
  GM_ZONE_SECRET="$(secret zone-secret)" "$B/gm-server" --land "$land" "${arrive[@]}" --wild \
    --listen "127.0.0.1:$((P + 2))" --cert-out "$D/$ZONE.der" --hub "$HUB" --hub-cert "$D/hub.der" \
    --zone-id "$ZONE" --report-secs 30 --max-players 256 --web-listen "127.0.0.1:$((P + 3))" \
    --tuning "$D/tuning.toml" "${looks[@]}" "${lend[@]}" >"$D/log/$ZONE.log" 2>&1 &
  echo $! >>"$D/pids"
  local zones=("$ZONE")
  if [[ "$JOURNEY" == 1 ]]; then
    # The Arena and the Dungeon beside it, as play.sh starts them (their doors read from it,
    # as scripts/check-journey.sh reads them): the Arena for the bound, the Dungeon for whoever
    # has beaten the Yard's master, its lent squad, its arrivals at its entry.
    map_zone arena $((P + 4)) --replay-dir "$D/replays" --requires "$arena_door" --behind-a-door
    map_zone dungeon $((P + 6)) --requires "$dungeon_door" --peace-for-unbound --behind-a-door --squads --recruits ironclad,mender,frostweaver --arrive-at-entry
    zones+=(arena dungeon)
  fi
  if [[ "$BESIDE" == 1 ]]; then
    # Today's Town beside the land, as play.sh starts it: 20 Hz, its traders drawn as traders.
    local town_looks=()
    for who in "${TOWN_SELLERS[@]}"; do town_looks+=(--keeper-look "${who#*=}=${who%%=*}"); done
    map_zone town $((P + 8)) --hz 20 "${town_looks[@]}"
    zones+=(town)
  fi
  local z up
  for _ in $(seq 1 300); do
    up=0
    for z in "${zones[@]}"; do
      [[ -s "$D/$z.der" ]] && /usr/bin/grep -aq "zone running" "$D/log/$z.log" 2>/dev/null && up=$((up + 1))
    done
    [[ $up == "${#zones[@]}" ]] && break
    sleep 0.1
  done
  for z in "${zones[@]}"; do
    /usr/bin/grep -aq "zone running" "$D/log/$z.log" 2>/dev/null || { tail -5 "$D/log/$z.log"; echo "the zone $z did not come up"; "$PLAY" stop; exit 1; }
  done
  # The client's settings name this stack's hub (the other lines are whoever plays').
  { printf 'hub = "%s"\nhub_cert = "%s"\n' "$HUB" "$D/hub.der"
    [[ ! -f "$D/settings.toml" ]] || /usr/bin/grep -v -E '^[[:space:]]*(hub|hub_cert)[[:space:]]*=' "$D/settings.toml" || true
  } >"$D/settings.toml.new" && mv "$D/settings.toml.new" "$D/settings.toml"
  people
  cat <<EOF
hub $HUB (cert $D/hub.der); zone $ZONE on the land $land (the map name its Welcome gives: $(basename "$land"))$([[ "$JOURNEY" == 1 ]] && echo ", the arena and the dungeon beside it")$([[ "$BESIDE" == 1 ]] && echo ", and today's Town as the zone town"); logs in $D/log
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
  if [[ "$JOURNEY" == 1 ]]; then
    sellers_on_green
    # Beside the Town: the Town's own people, as play.sh brings them (on this stack's files).
    if [[ "$BESIDE" == 1 ]]; then "$PLAY" people; fi
    return
  fi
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

# A character set down on the land while it is offline (the hub's record, as the journey's
# sellers are stood on their tiles): it arrives there next, facing YAW, where a body can stand.
place() {
  need; hub_up || { echo "start the stack first"; exit 1; }
  [[ ${#REST[@]} == 3 ]] || { echo "land-stack: place -- NAME X,Y,Z YAW"; exit 2; }
  "$B/gm-hub" --database-url "$URL" --place "${REST[0]}" "$ZONE" "${REST[1]}" "${REST[2]}" >>"$D/log/places.log" 2>&1 \
    || { tail -3 "$D/log/places.log"; echo "land-stack: ${REST[0]} not placed"; exit 1; }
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
    local z zones=("$ZONE"); [[ "$JOURNEY" == 1 ]] && zones+=(arena dungeon)
    [[ "$BESIDE" == 1 ]] && zones+=(town)
    for z in "${zones[@]}"; do
      printf '%-8s %s\n' "$z" "$(/usr/bin/grep -a 'zone report' "$D/log/$z.log" | tail -1 | sed 's/\x1b\[[0-9;]*m//g; s/.*zone report //')"
    done
    echo "people: $(while read -r p; do mine "$p" && echo x; done <"$D/bots" 2>/dev/null | wc -l) bot processes"
  else echo "hub: down"; fi
}

case "$cmd" in
  start) start ;;
  stop) "$PLAY" stop ;;
  status) status ;;
  people) people ;;
  bot) bot ;;
  place) place ;;
  play) "$PLAY" "${REST[@]}" ;;
  *) sed -n '2,31p' "$0"; exit 2 ;;
esac
