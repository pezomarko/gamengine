#!/usr/bin/env bash
# A world to play in by hand: a private Postgres, the hub, the town, the arena and the
# tutorial dungeon, and bots that make the town worth visiting (a stall keeper, a quartermaster, three
# avatars for hire, a sociable Bojan, strollers) and the arena a fight (duelists).
# Everything lives under $GM_PLAY_DIR (default ~/.local/share/gamengine/play) and keeps
# its accounts and characters between runs.
#
#   scripts/dev/play.sh start [--fresh] [--lan [IP]] [--public NAME]   build-free: uses target/release (cargo build --release first)
#   scripts/dev/play.sh stop
#   scripts/dev/play.sh status
#   scripts/dev/play.sh give NAME         coin and a few items for an offline character of yours
#   scripts/dev/play.sh gm EMAIL          make an account's characters game masters (G in the game: GM.md)
#   scripts/dev/play.sh rite NAME FORM    the journey and the rite for an offline character: its Essence in the
#                                         weapon in its hand, in FORM (break_armor, primal_rage, ... sanctuary)
#   scripts/dev/play.sh pass NAME STAGE   the journey up to and with STAGE (yard, gate, hall, antechamber, warden) behind
#                                         an offline character of yours, in its order and paid nothing
#   scripts/dev/play.sh people            respawn the town's people and the arena's duelists (they live 23 h)
#   scripts/dev/play.sh hub ARGS...       gm-hub on this stack's database (--place NAME ZONE X,Y,Z YAW, --grant-item, --audit)
#   scripts/dev/play.sh psql ARGS...      psql on this stack's database
#   scripts/dev/play.sh sellers           the armourer, the weaponsmith and the outfitter on a running stack (people spawns them too)
#   scripts/dev/play.sh spar [N] [BUILDS] N sparring partners in the town (stand, fight back): tune on them
#   scripts/dev/play.sh client [ARGS...]  the windowed client on this stack (ALSA_CARD=1 for sound here)
#   scripts/dev/play.sh web               serve the browser build against this hub on http://127.0.0.1:24510
#   scripts/dev/play.sh push [USER@HOST]  the native client bundle of this build to a Linux machine's
#                                         ~/Downloads/gamengine-client over ssh (default pezo@192.168.1.41)
#   scripts/dev/play.sh pose [--fresh] [USER@HOST]   the pose bench (docs/LOOK.md 6.9, gm-pose) with its tables to that machine's
#                                         ~/Downloads/gamengine-pose; a table worked on there and the poses set by hand (my-moves/) are kept (--fresh: put aside at the next start)
#   scripts/dev/play.sh pose-take DIR [USER@HOST]   one filmed take (a folder: take.toml, frames/0001.jpg and on) into takes/ beside
#                                         those tables: the bench there lists it, one that is open too
#   scripts/dev/play.sh pose-back [--aside[=NAME]] [USER@HOST]   the tables saved there, brought here, and how they differ from
#                                         the repo's (--aside: those that were put aside there); and my-moves/, the poses set by hand
#   scripts/dev/play.sh run [START ARGS]  start, web, and stay: when a process of the stack dies, stop the rest and
#                                         exit 1 (a supervisor starts it again: the unit of scripts/dev/cloud.sh)
#   scripts/dev/play.sh revive            `people`, but whoever is still there is left alone (`run` does it every five minutes)
#   scripts/dev/play.sh backup DIR [KEEP] a pg_dump of the stack's database into DIR, the newest KEEP (7) kept
#
# start --public NAME is for a server on the internet whose page a web server with a real
# certificate serves at https://NAME/ (scripts/dev/cloud.sh): like --lan, and the hub's and
# the zones' WebTransport endpoints are named NAME, use that certificate ($GM_PLAY_TLS,
# default the play directory's tls/: cert.pem and key.pem) and take sessions from that page
# only, the hub keeps its own login limiter, and `web` serves the page to this machine only.
#
# --lan lets other machines of the network in: the hub and the zones listen on every
# interface and name this machine's address (found from the default route, or the IP given)
# to their clients, and `web` also serves the page on https://IP:24510 (a LAN address is a
# secure context only over https, and WebTransport wants one: the certificate is this
# script's own, so the browser asks once) with a native client for another Linux machine
# beside it (gamengine-client.tar.gz). Anyone on the network can then register and play.
#
# Ports 24500–24510 and a Postgres on 54330 in the play directory: nothing a gate uses
# (GM_PLAY_PORT, GM_PLAY_PG, GM_PLAY_DIR and GM_PLAY_BIN move all of it; a stack per slot
# for captures is scripts/dev/stage.sh, which sets them).
# GM_PLAY_ROOT is the checkout whose maps and content the servers read (default: this
# script's; set it with GM_PLAY_BIN when the binaries are another checkout's).
# GM_PLAY_PEOPLE names who `people` brings, of: owners duelists keeper quartermaster sellers
# bojan walkers (default: all of them; "" for an empty town); GM_PLAY_WALKERS and
# GM_PLAY_DUELISTS how many of those two (4 and 8).
set -u
R="${GM_PLAY_ROOT:-$(cd "$(dirname "$0")/../.." && pwd)}"
D="${GM_PLAY_DIR:-$HOME/.local/share/gamengine/play}"
# GM_PLAY_PORT (default 24500) is the first of the eleven ports; GM_PLAY_PG the Postgres
# port; GM_PLAY_BIN the binaries: a second stack (another directory, another port base,
# debug binaries) runs beside the first without touching it.
P="${GM_PLAY_PORT:-24500}"
PG="$D/pg"; SOCK="$D/pgsock"; PGPORT="${GM_PLAY_PG:-54330}"
# A Unix socket path may have 107 bytes; a deep play directory gets its socket in /tmp.
[[ ${#SOCK} -gt 90 ]] && SOCK="/tmp/gamengine-play-$(id -u)"
URL="postgres://gm@localhost:$PGPORT/gm_play?host=$SOCK"
HUB=127.0.0.1:$P
B="${GM_PLAY_BIN:-$R/target/release}"
TLS="${GM_PLAY_TLS:-$D/tls}"
mkdir -p "$D" "$SOCK" "$D/log"
# The zone secret is the stack's own: made at its first start, read by nobody else, and
# given to the hub and the zones in their environment (GM_ZONE_SECRET), not on a command
# line that `ps` shows. (It was the word `play` until 2026-12-23: with --lan anyone on the
# network could register as the town.) The bots' password (GM_BOT_PASSWORD) is made and kept
# the same way: until 2026-12-24 it was a word in this file, which anybody can read, and a
# public stack's sellers logged in with it.
secret() { # zone-secret | bots-password
  [[ -s "$D/$1" ]] || (umask 077; head -c 32 /dev/urandom | base64 | tr -d '+/=\n' >"$D/$1")
  cat "$D/$1"
}

# The stack needs the hub, the zones and the bots; the client only `client` and `push` (a
# server in the cloud has none: scripts/dev/cloud.sh).
need() { for b in gm-hub gm-ingest-worker gm-server gm-bot; do [[ -x "$B/$b" ]] || { echo "missing $B/$b: run  cargo build --release  first"; exit 1; }; done; }
need_client() { [[ -x "$B/gm-client" ]] || { echo "missing $B/gm-client: run  cargo build --release  first"; exit 1; }; }
pg_up() { pg_ctl -D "$PG" status >/dev/null 2>&1; }
# Whether a process is this stack's: one of its programs, started on this play directory.
# The files of pids outlive a reboot, and their numbers are then other programs': nothing
# is signalled, and nothing is believed up, that is not the stack's own (2026-12-23).
DP="$(cd "$D" && pwd -P)"
mine() {
  [[ "$1" =~ ^[0-9]+$ ]] || return 1
  case "$(cat "/proc/$1/comm" 2>/dev/null)" in gm-hub|gm-server|gm-bot|python*) ;; *) return 1 ;; esac
  [[ "$(readlink "/proc/$1/cwd" 2>/dev/null)" == "$DP"/* ]] || { tr '\0' ' ' <"/proc/$1/cmdline"; } 2>/dev/null | /usr/bin/grep -q -F -- "$D/"
}
hub_up() { [[ -f "$D/pids" ]] && mine "$(head -1 "$D/pids")"; }
psql_play() { psql -h "$SOCK" -p "$PGPORT" -U gm -d postgres "$@"; }
hubctl() { "$B/gm-hub" --database-url "$URL" "$@"; }
# The address a stack started with --lan gives its clients (nothing: this machine only).
lan() { [[ -s "$D/lan" ]] && cat "$D/lan"; }
# The name a stack started with --public is reached by (nothing: not a public one).
public() { [[ -s "$D/public" ]] && cat "$D/public"; }
# Whether a process is there (one that died and was not waited for yet is not).
alive() { kill -0 "$1" 2>/dev/null && [[ "$(ps -o stat= -p "$1" 2>/dev/null)" != Z* ]]; }
route_ip() { ip -4 route get 1.1.1.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p'; }

start_pg() {
  if [[ ! -s "$PG/PG_VERSION" ]]; then
    initdb -D "$PG" -U gm --auth=trust >"$D/log/initdb.log" 2>&1 || { cat "$D/log/initdb.log"; exit 1; }
  fi
  pg_up || pg_ctl -D "$PG" -l "$D/log/postgres.log" -o "-k $SOCK -p $PGPORT -c listen_addresses=''" start >/dev/null || exit 1
  for _ in $(seq 1 50); do psql_play -c 'select 1' >/dev/null 2>&1 && break; sleep 0.1; done
  psql_play -tAc "select 1 from pg_database where datname='gm_play'" | /usr/bin/grep -q 1 || psql_play -c 'create database gm_play' >/dev/null
}

# A bot through the hub. The first argument is the name of its log. `spawn` backgrounds the
# program itself (not a shell function: that would record a subshell's pid and hold the caller's pipe).
BOT=("$B/gm-bot" --hub "$HUB" --hub-cert "$D/hub.der" --maps-dir "$R/assets/maps/built" --content "$R/assets/content")
# What the stack's own people ask (docs/ECONOMY.md 12.2, the one price ladder). Its sellers
# ask what the content says each thing is worth (`--sell-at ladder`: a stack its lot's
# price, a made thing its parts at the smith and its forging), so a stall, the smith and
# the forge never disagree; the trading partner the same for the thing he offers. The two
# numbers that are this script's own, at the owner's scale ("20 silver should be a lot"):
HIRE=10        # a recruit for twelve hours, in silver (3 of it burn): half a lot
GIVE=10000     # `give NAME`: the owner's own sentence as a purse ("100g should be buy everything few times over")
# One lot of a stack, as the ladder has it (items.toml, `lot`): what the supplier lists in a slot.
lot() { awk -v id="\"$1\"" '$1 == "id" { t = $3 } t == id && $1 == "lot" { print $3; exit }' "$R/assets/content/items.toml"; }
# The accounts a bot command plays (its --user, `{i}` being the number of each of its --bots,
# three digits) are made and marked as bots' by the operator's hand, by these exact names and
# before the hub is asked anything (HUB.md 2.1): only such an account is made a preset, and
# it logs in from this machine alone. A name marks nobody.
mark_bots() { # BOT ARGS...
  local n=1 user="" accounts="" i
  while [[ $# -gt 0 ]]; do
    case "$1" in --bots) n=$2; shift ;; --user) user=$2; shift ;; esac
    shift
  done
  for i in $(seq 0 $((n - 1))); do accounts+="${user//\{i\}/$(printf %03d "$i")},"; done
  GM_BOT_PASSWORD="$(secret bots-password)" hubctl --bot-accounts "$accounts" >>"$D/log/bots.log" 2>&1 && return 0
  echo "$user: not made a bot's account ($D/log/bots.log)"; return 1
}
bot() {
  local log=$1; shift
  # `revive`: who was registered since this stack started is not registered again (a
  # character entering a second time puts out the one that is there).
  [[ -n "${REVIVE:-}" && "$D/log/$log.log" -nt "$D/pids" ]] && return 0
  mark_bots "$@" || return 1
  GM_BOT_PASSWORD="$(secret bots-password)" "${BOT[@]}" "$@" >"$D/log/$log.log" 2>&1
  # Before it ever enters a zone: a character that has passed nothing arrives in the
  # Yard's gateway, among the newcomers.
  pass_bots
}
spawn() {
  local log=$1 was; shift
  # `revive`: a bot of this name that this stack started and that is still there stays.
  was="$(cat "$D/log/$log.pid" 2>/dev/null)"
  [[ -n "${REVIVE:-}" && -n "$was" ]] && alive "$was" && mine "$was" && return 0
  GM_BOT_PASSWORD="$(secret bots-password)" "${BOT[@]}" "$@" >"$D/log/$log.log" 2>&1 & echo $! >>"$D/bots"; echo $! >"$D/log/$log.pid"
}

start() {
  need; cd "$R"
  if hub_up; then echo "already running (status: $0 status)"; exit 0; fi
  local wipe=() ip="" bind=127.0.0.1 host=127.0.0.1 name=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --fresh) wipe=(--wipe) ;;
      --lan)
        if [[ "${2:-}" =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]]; then ip=$2; shift; else ip="$(route_ip)"; fi
        [[ -n "$ip" ]] || { echo "--lan: no address found from the default route: name one (--lan IP)"; exit 1; } ;;
      --public)
        name="${2:?--public: the name the page is served at}"; shift
        [[ -s "$TLS/cert.pem" && -s "$TLS/key.pem" ]] || { echo "--public: no certificate for $name in $TLS (cert.pem, key.pem)"; exit 1; }
        [[ -n "$ip" ]] || ip="$(route_ip)"
        [[ -n "$ip" ]] || { echo "--public: no address found from the default route: name one (--lan IP --public NAME)"; exit 1; } ;;
      *) echo "start: unknown argument $1"; exit 2 ;;
    esac
    shift
  done
  start_pg
  rm -f "$D/lan" "$D/public"; [[ -n "$ip" ]] && { echo "$ip" >"$D/lan"; bind=0.0.0.0; host=$ip; }
  [[ -n "$name" ]] && echo "$name" >"$D/public"
  : >"$D/pids"; : >"$D/bots"; rm -f "$D/hub.der" "$D/hub-web.json" "$D/stopping"
  # What a web listener is told beside its address: on a network the address it gives a
  # browser (pinned certificates), on a public stack the name, the name's certificate and
  # the one page whose sessions it takes (WEB.md 2.1, 2.2).
  local web=()
  web_flags() { # the listener's port
    web=(); [[ -n "$ip" ]] || return 0
    web=(--web-url "https://${name:-$ip}:$1")
    [[ -z "$name" ]] || web+=(--web-cert "$TLS/cert.pem" --web-key "$TLS/key.pem" --web-origin "https://$name")
  }
  # The login limiter: the hub's own (10 a minute an address, HUB.md 2) on a public stack,
  # out of the way on this machine and on a network of friends at one address.
  # So with the accounts an address may make in a day (ECONOMY.md 9.2): a public stack has the
  # hub's own five, since an account costs nothing and every one is paid for its first Yard;
  # a stack for testing on this machine or network has as good as none. (The stack's own bots
  # come from this machine and are not counted on a hub that listens beyond it.)
  local auth=(--auth-per-minute 1000 --accounts-per-day 1000); [[ -z "$name" ]] || auth=()
  web_flags $((P + 1))
  GM_ZONE_SECRET="$(secret zone-secret)" "$B/gm-hub" --database-url "$URL" "${wipe[@]}" --listen "$bind:$P" --cert-out "$D/hub.der" --key "$D/hub.key" \
    --models-dir "$D/models" --start-zone town "${auth[@]}" \
    --web-listen "$bind:$((P + 1))" "${web[@]}" --web-info-out "$D/hub-web.json" >"$D/log/hub.log" 2>&1 &
  echo $! >>"$D/pids"
  for _ in $(seq 1 100); do [[ -s "$D/hub.der" && -s "$D/hub-web.json" ]] && break; sleep 0.1; done
  [[ -s "$D/hub.der" && -s "$D/hub-web.json" ]] || { tail -5 "$D/log/hub.log"; echo "the hub did not come up"; stop; exit 1; }
  zone() { # name port extra...
    local zone=$1 port=$2; shift 2
    web_flags $((port + 1))
    # shellcheck disable=SC2086
    # One tuning file for all three zones (GM.md 3): a game master's numbers set in the
    # town are read by the arena and the dungeon at their next start.
    GM_ZONE_SECRET="$(secret zone-secret)" "$B/gm-server" --map "assets/maps/built/$zone.bsp" --listen "$bind:$port" --cert-out "$D/$zone.der" \
      --hub "$HUB" --hub-cert "$D/hub.der" --zone-id "$zone" --report-secs 30 \
      --web-listen "$bind:$((port + 1))" ${ip:+--public-addr "$ip:$port"} "${web[@]}" \
      --tuning "$D/tuning.toml" "$@" >"$D/log/$zone.log" 2>&1 &
    echo $! >>"$D/pids"
  }
  # The town draws its traders as traders (CONTENT.md 3.2, `[[look]]` of avatars.toml):
  # by the names their characters have in this database, old or new. Nothing of a
  # character changes: its stall, its stock and its build are what they were.
  names
  zone town $((P + 2)) --hz 20 --keeper-look "$KEEPER=keeper" --keeper-look "$QUARTERMASTER=quartermaster" \
    --keeper-look "$ARMOURER=armourer" --keeper-look "$WEAPONSMITH=weaponsmith" --keeper-look "$OUTFITTER=outfitter"
  # The arena is for the bound (the trial `rite`: the rite at an altar, START.md 3.2).
  zone arena $((P + 4)) --replay-dir "$D/replays" --requires rite
  # The dungeon is for who has beaten the Yard's master (START.md 5, "In order"): its first
  # room would be shut to anybody else, and the travel list says so before the walk.
  # (GM_PLAY_DUNGEON_ENTRY set empty: a saved place in the dungeon stands, for a stage that
  # puts a character before the Warden for a picture. Nobody's play stack sets it.)
  # shellcheck disable=SC2086
  zone dungeon $((P + 6)) --requires yard --squads --recruits ironclad,mender,frostweaver ${GM_PLAY_DUNGEON_ENTRY---arrive-at-entry}
  # The zones are up when each has written its certificate and ticks (a loaded machine
  # takes longer than the second and a half this used to sleep: the people then found
  # no town to enter).
  for _ in $(seq 1 300); do
    local up=0 z
    for z in town arena dungeon; do
      [[ -s "$D/$z.der" ]] && /usr/bin/grep -aq "zone running" "$D/log/$z.log" 2>/dev/null && up=$((up + 1))
    done
    [[ $up == 3 ]] && break
    sleep 0.1
  done
  sleep 1.5
  # The client's settings name this stack's hub: those two lines are the script's, every
  # other (the remembered email and character, the mouse, the sound) is whoever plays'
  # and stays as it is (it was all rewritten at every start until 2026-12-23).
  { printf 'hub = "%s"\nhub_cert = "%s"\n' "$host:$P" "$D/hub.der"
    [[ ! -f "$D/settings.toml" ]] || /usr/bin/grep -v -E '^[[:space:]]*(hub|hub_cert)[[:space:]]*=' "$D/settings.toml" || true
  } >"$D/settings.toml.new" && mv "$D/settings.toml.new" "$D/settings.toml"
  people
  cat <<EOF
hub $host:$P (cert $D/hub.der); zones town (20 Hz), arena, dungeon; logs in $D/log
settings: $D/settings.toml

  play:     $0 client                    (first run: "New account", then a body, a style, a name, Begin)
  coin:     $0 give NAME                 (after the character exists and is logged out)
  browser:  $0 web                       then open http://127.0.0.1:$((P + 10))/
  stop:     $0 stop
EOF
  [[ -z "$ip" ]] || echo "  network:  $0 web                       then, on another machine, https://$ip:$((P + 10))/"
}

# A bot's day: a session token lives 24 h (SESSION_SECS), so a bot that plays longer ends
# with "hub refused: unauthorized" at its leaving save. Bots are respawned instead (`people`).
BOT_SECS=82800

# The town's people, on a running stack (start calls this; `people` again respawns whoever
# has gone: the bots live BOT_SECS and a stack runs for days). Registering is idempotent
# (--register on an existing account logs in). Three avatars for hire in the tavern: their
# owners list them and stay offline.
# The people's names (docs/WORDS.md 2.10: a seller is named by trade, nobody is Walker000).
# They are for a FRESH database. A stack whose database has the old bots keeps the old names:
# a row is never renamed, and a new name on an old account would be a second character
# beside the first, with the first one's stall and stock left behind.
# A name fits the body it stands on (2026-12-24: Iva was a Soldier, Luka a Sorceress, and
# Ana, for hire, the Brute): of a group's names, a man's list and a woman's, each bot takes
# the next one that fits its preset's body (builds.toml `body`; whose bodies are women's is
# scripts/art/people.toml's `base`). The builds go round as gm-bot deals them.
WOMEN_BUILDS=" frostweaver shade mender shaman "
fitting() { # BUILDS MEN WOMEN, each A,B,...: the names in the bots' order, until one list is out
  local builds men women out=() i=0 m=0 w=0
  IFS=, read -ra builds <<<"$1"; IFS=, read -ra men <<<"$2"; IFS=, read -ra women <<<"$3"
  while :; do
    if [[ "$WOMEN_BUILDS" == *" ${builds[$((i % ${#builds[@]}))]} "* ]]; then
      [[ $w -lt ${#women[@]} ]] || break; out+=("${women[$w]}"); w=$((w + 1))
    else
      [[ $m -lt ${#men[@]} ]] || break; out+=("${men[$m]}"); m=$((m + 1))
    fi
    i=$((i + 1))
  done
  (IFS=,; echo "${out[*]}")
}
STREET=ironclad,blade,frostweaver,shade    # the strollers' and the duelists' presets
HIRES=ironclad,mender,frostweaver          # who is for hire in the tavern
SPAR_BUILDS=blade,shade,frostweaver        # the sparring partners' (`spar N BUILDS` names others)
names() {
  local old="select count(*) from characters where name in ('Keeper','Quartermaster','Armourer','Weaponsmith','Outfitter','Walker000','Duelist000','Avatar000','Spar000')"
  if [[ "$(psql "$URL" -Atc "$old" 2>/dev/null || echo 0)" != 0 ]]; then
    KEEPER=Keeper QUARTERMASTER=Quartermaster ARMOURER=Armourer WEAPONSMITH=Weaponsmith OUTFITTER=Outfitter
    WALKERS=() DUELISTS=() OWNERS=() SPARS=()
  else
    KEEPER="Weapon Seller Mara" QUARTERMASTER="Supplier Jure" ARMOURER="Armour Seller Marta"
    WEAPONSMITH="Weapon Seller Stipe" OUTFITTER="Fine Goods Lucija"
    WALKERS=(--names "$(fitting $STREET Dario,Luka,Dino,Fran,Ivo,Marin,Roko,Toma Iva,Petra,Ema,Klara,Nina,Sara,Zora,Hana)")
    DUELISTS=(--names "$(fitting $STREET Ante,Borna,Karlo,Niko,Zoran,Bruno,Edi,Jakov Jelena,Maja,Tena,Dora,Gita,Lea,Vesna,Nera)")
    OWNERS=(--names "$(fitting $HIRES Davor Ana,Mira)")
    SPARS=(--names "$(fitting "$SPAR_BUILDS" Goran,Hrvoje,Pero,Sven Lana,Rita,Nada,Stela)")
  fi
}
# Whether `people` brings this group (GM_PLAY_PEOPLE; unset: everybody).
PEOPLE=" ${GM_PLAY_PEOPLE-owners duelists keeper quartermaster sellers bojan walkers} "
brings() { [[ "$PEOPLE" == *" $1 "* ]]; }
people() {
  need; cd "$R"; hub_up || { echo "start the stack first"; exit 1; }
  local walkers=${GM_PLAY_WALKERS:-4} duelists=${GM_PLAY_DUELISTS:-8}
  names
  brings owners && bot owners --bots 3 --user 'owner-{i}@bots.test' --register --character 'Avatar{i}' "${OWNERS[@]}" \
    --builds $HIRES --zone town --list-for-hire $HIRE --secs 0
  # The arena asks for the rite (SKILLS.md 5): the duelists register first, and `bot`
  # gives whoever it registers the whole journey.
  brings duelists && bot duelists-reg --bots "$duelists" --user 'duelist-{i}@bots.test' --register --character 'Duelist{i}' "${DUELISTS[@]}" \
    --builds $STREET --zone arena --secs 0
  brings keeper && keeper
  brings quartermaster && quartermaster
  brings sellers && sellers
  # Bojan: joins a party when asked (P → Invite), answers a party line and a whisper, trades.
  if brings bojan; then
    bot bojan-reg --bots 1 --user bojan@bots.test --register --character Bojan --builds blade --zone town --secs 0
    in_the_square Bojan 120,-200,40 180
  fi
  brings bojan && spawn bojan --bots 1 --user bojan@bots.test --register --character Bojan --builds blade --zone town \
    --secs $BOT_SECS --behaviour hold --sociable --trade-for ladder
  # Four strollers on the square, and eight duelists keeping the arena warm.
  if brings walkers; then
    local spots=("-220,120,40 0" "200,220,40 180" "-160,-300,40 90" "300,-160,40 90") names=() i
    IFS=, read -ra names <<<"${WALKERS[1]:-}"
    bot walkers-reg --bots "$walkers" --user 'walker-{i}@bots.test' --register --character 'Walker{i}' "${WALKERS[@]}" \
      --builds $STREET --zone town --secs 0
    for i in $(seq 0 $((walkers - 1))); do
      # shellcheck disable=SC2086
      # (The bot numbers with three digits: Walker000.)
      in_the_square "${names[$i]:-$(printf 'Walker%03d' "$i")}" ${spots[$((i % 4))]}
    done
  fi
  brings walkers && spawn walkers --bots "$walkers" --user 'walker-{i}@bots.test' --register --character 'Walker{i}' "${WALKERS[@]}" \
    --builds $STREET --zone town --secs $BOT_SECS --behaviour stroll
  brings duelists && spawn duelists --bots "$duelists" --user 'duelist-{i}@bots.test' --register --character 'Duelist{i}' "${DUELISTS[@]}" \
    --builds $STREET --zone arena --secs $BOT_SECS --behaviour duelist
}

# A bot's character, made just before (--secs 0), stood in the Square: one that has never
# been anywhere arrives in the Yard's gateway, where a stroller would keep the newcomers
# company. (One that plays already is not moved: the hub refuses, and that is fine. The
# zone puts a character away a moment after it left: hence the tries.)
in_the_square() { # CHARACTER X,Y,Z YAW
  local n
  # (`revive` moves nobody: who plays stays, who died is where it was.)
  [[ -z "${REVIVE:-}" ]] || return 0
  for n in 1 2 3 4 5; do
    hubctl --place "$1" town "$2" "$3" >>"$D/log/places.log" 2>&1 && return 0
    sleep 0.2
  done
  echo "note: $1 was not placed in the Square: it plays already, or is not there ($D/log/places.log)"
}

# A seller made and stood in the Square before it first plays: from the Yard's gateway its
# way to the market led through a sparring master's sight.
seller_arrives() { # LOG CHARACTER X,Y,Z
  bot "$1-reg" --bots 1 --user "$1@bots.test" --register --character "$2" --builds ironclad --zone town --secs 0
  in_the_square "$2" "$3" 0
}

keeper() {
  # A stall keeper: walks to the first market tile, opens its stall, and lists whatever an
  # operator hands it at what it is worth (the ladder: a plain one of iron on oak 18 silver,
  # the staff on ash 33, the fine make 3 gold 35 to 4 gold 70; all of it was 1 gold 20 until
  # 2026-12-25): the six weapons the presets hold (the crossbow is
  # nobody's since MATRIX.md 15; the hammer is the shaman's again, MATRIX.md 17), one plain
  # and one fine of each, twelve for the stall's twelve slots, the plain in front (a stall
  # shows its cheapest first). Handed once: a keeper that still carries
  # anything (its stall is open, or the stall closed and its stock came back) is not handed
  # more (--fresh forgets everything).
  seller_arrives keeper "$KEEPER" 384,32,40
  spawn keeper --bots 1 --user keeper@bots.test --register --character "$KEEPER" --builds ironclad --zone town \
    --stalls 1 --sell-at ladder --secs $BOT_SECS --behaviour stroll
  for _ in $(seq 1 100); do /usr/bin/grep -aq "stall stands" "$D/log/keeper.log" 2>/dev/null && break; sleep 0.2; done
  if [[ "$(psql "$URL" -Atc "select count(*) from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id \
      or c.id = (select owner_character from stalls s where s.holder_id = h.id) where c.name = '$KEEPER'" 2>/dev/null || echo 0)" == 0 ]]; then
    for item in "sword core/iron,frame/oak" "sword core/dragonbone,frame/whalebone,catalyst/ember,gem/opal" \
                "dagger core/iron,frame/oak" "dagger core/dragonbone,frame/ash,catalyst/umbra,gem/opal" \
                "greatsword core/iron,frame/oak" "greatsword core/dragonbone,frame/whalebone,catalyst/basalt,gem/opal" \
                "staff core/iron,frame/ash" "staff core/dragonbone,frame/whalebone,catalyst/rime,gem/opal" \
                "hammer core/iron,frame/oak" "hammer core/dragonbone,frame/whalebone,catalyst/umbra,gem/opal" \
                "musket core/iron,frame/oak" "musket core/dragonbone,frame/whalebone,gem/opal"; do
      # shellcheck disable=SC2086
      hubctl --grant-item "$KEEPER" $item >>"$D/log/grants.log" 2>&1
    done
  fi
}

quartermaster() {
  # The quartermaster (MODES.md 11.4): a second stall on the square, stocked with kits and
  # rounds, a lot a slot at the ladder's silver a lot (ECONOMY.md 12.2; items.toml `lot`,
  # `price`: one bandage, ten balls, sixteen pistol rounds, thirty carbine rounds. The owner,
  # 2026-12-25: "for 5s player should be able to buy some rounds". It was 10 silver a lot
  # until then, and a gold before 2026-12-24), three lots of each kind for its twelve
  # slots, the bandages first. The
  # buyer's stack takes them up to its cap (30 balls, 64 pistol rounds, 90 carbine rounds,
  # 5 kits); past the cap the buy is refused in words. Handed again whenever it carries
  # nothing (sold out, or the stall closed and its stock came back and went). Handed in
  # three rounds, one stack of each kind a round, waiting for the bot to list them: two
  # stacks of one kind in one inventory merge into one (the cap is the buyer's too).
  seller_arrives quartermaster "$QUARTERMASTER" 384,96,40
  spawn quartermaster --bots 1 --user quartermaster@bots.test --register --character "$QUARTERMASTER" \
    --builds ironclad --zone town --stalls 1 --sell-at ladder --secs $BOT_SECS --behaviour stroll
  for _ in $(seq 1 100); do /usr/bin/grep -aq "stall stands" "$D/log/quartermaster.log" 2>/dev/null && break; sleep 0.2; done
  local qm_items="select count(*) from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id \
      or c.id = (select owner_character from stalls s where s.holder_id = h.id) where c.name = '$QUARTERMASTER'"
  local qm_carried="select count(*) from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id \
      where h.kind = 'character' and c.name = '$QUARTERMASTER'"
  if [[ "$(psql "$URL" -Atc "$qm_items" 2>/dev/null || echo 0)" == 0 ]]; then
    for _ in 1 2 3; do
      for stack in "kit $(lot kit)" "ball $(lot ball)" "pistol_round $(lot pistol_round)" "carbine_round $(lot carbine_round)"; do
        # shellcheck disable=SC2086
        hubctl --grant-item "$QUARTERMASTER" $stack >>"$D/log/grants.log" 2>&1
      done
      for _ in $(seq 1 50); do [[ "$(psql "$URL" -Atc "$qm_carried" 2>/dev/null || echo 1)" == 0 ]] && break; sleep 0.2; done
    done
  fi
}

# The sellers of the equipment (EQUIPMENT.md 10.7 and 10.8; 2026-10-14, the director:
# "sellers for those so I can buy and test"): three more stalls on the square, each with
# the twelve of its trade at what each is worth (the ladder; 1 gold 20 for anything until
# 2026-12-25). The armourer: every body place, the shields, the
# focus and the cape (they fit everyone, ITEMS.md 2); the weaponsmith: the twelve
# weapons the keeper does not sell (the hands rule says whose they are on the
# stall; a custom build that slots the ability wears them); the outfitter: the ring and
# the fine make. **What a newcomer can afford is in front** (ECONOMY.md 12.2): the first
# five of the armourer's and the first six of the weaponsmith's are the starter's make,
# tin on oak, 3 silver each (a piece of armour for an empty place, a second weapon to
# try, out of the Hall's coin); the rest is iron on oak at 18. Every template is still
# sold once; the make a stall does not carry is made at the smith's for the same silver.
# A seller is handed what it lacks **by template** (one line a template:
# a seller holding a plain sword is not handed a fine one), so a list that changes
# reaches a stall that stands, and a stall that sold out is filled again by `people`.
# `play.sh sellers` puts them on a running stack (a seller whose bot is alive is left
# alone, and is handed what it lacks).
ARMOURER_STOCK=("cuirass core/tin,frame/oak" "hood core/tin,frame/oak" "helm core/tin,frame/oak"
  "trousers core/tin,frame/oak" "buckler core/tin,frame/oak"
  "robe core/iron,frame/oak" "barbute core/iron,frame/oak" "great_helm core/iron,frame/oak"
  "shield core/iron,frame/oak" "tower_shield core/iron,frame/oak" "focus core/iron,frame/oak"
  "cape catalyst/rime,gem/quartz")
WEAPONSMITH_STOCK=("axe core/tin,frame/oak" "mace core/tin,frame/oak" "spear core/tin,frame/oak" "bow core/tin,frame/oak"
  "wand core/tin,frame/oak" "crossbow core/tin,frame/oak"
  "pistol core/iron,frame/oak" "katana core/iron,frame/oak" "claymore core/iron,frame/oak"
  "greataxe core/iron,frame/oak" "warhammer core/iron,frame/oak" "scythe core/iron,frame/oak")
# The outfitter: the ring, and the fine make of what the others sell plain (one of each
# template, since a seller is handed what it lacks by template).
OUTFITTER_STOCK=("ring catalyst/ember,gem/quartz" "cuirass core/dragonbone,frame/whalebone,gem/opal"
  "robe core/dragonbone,frame/whalebone,catalyst/rime,gem/opal" "hood core/dragonbone,frame/whalebone,catalyst/ember,gem/opal"
  "trousers core/dragonbone,frame/whalebone,gem/opal" "helm core/dragonbone,frame/whalebone,gem/opal"
  "shield core/dragonbone,frame/whalebone,gem/opal" "mace core/dragonbone,frame/whalebone,catalyst/basalt,gem/opal"
  "katana core/dragonbone,frame/whalebone,catalyst/zephyr,gem/opal" "claymore core/dragonbone,frame/whalebone,catalyst/ember,gem/opal"
  "greataxe core/dragonbone,frame/whalebone,catalyst/umbra,gem/opal" "warhammer core/dragonbone,frame/whalebone,catalyst/thunderstone,gem/opal")
seller() { # NAME LOG STOCK...
  local name=$1 log=$2; shift 2
  # (This stack's seller: a second stack's bot of the same name is not this one's.)
  if pgrep -f -- "--hub $HUB .*--character $name " >/dev/null; then echo "$name is in the town already"; else
  seller_arrives "$log" "$name" 384,160,40
  spawn "$log" --bots 1 --user "$log@bots.test" --register --character "$name" --builds ironclad --zone town \
    --stalls 1 --sell-at ladder --secs $BOT_SECS --behaviour stroll
  for _ in $(seq 1 100); do /usr/bin/grep -aq "stall stands" "$D/log/$log.log" 2>/dev/null && break; sleep 0.2; done
  fi
  local item template
  for item in "$@"; do
    template=${item%% *}
    local held="select count(*) from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id \
        or c.id = (select owner_character from stalls s where s.holder_id = h.id) where c.name = '$name' and i.template = '$template'"
    if [[ "$(psql "$URL" -Atc "$held" 2>/dev/null || echo 1)" == 0 ]]; then
      # shellcheck disable=SC2086
      hubctl --grant-item "$name" $item >>"$D/log/grants.log" 2>&1
    fi
  done
}
sellers() {
  names
  seller "$ARMOURER" armourer "${ARMOURER_STOCK[@]}"
  seller "$WEAPONSMITH" weaponsmith "${WEAPONSMITH_STOCK[@]}"
  seller "$OUTFITTER" outfitter "${OUTFITTER_STOCK[@]}"
}

# Sparring partners in the town: they stand where they arrive, face whoever comes at them
# and fight back with the whole kit, so a windup, a cast or a parry can be watched and
# tuned on a body that answers. `spar [N] [BUILDS]`: N of them (default 3), one build each
# from the list (default a sword, a dagger, a caster with Ice shard).
spar() {
  need; cd "$R"; hub_up || { echo "start the stack first"; exit 1; }
  local n=${1:-3}
  [[ -z "${2:-}" ]] || SPAR_BUILDS=$2
  local builds=$SPAR_BUILDS
  names
  bot spar-reg --bots "$n" --user 'spar-{i}@bots.test' --register --character 'Spar{i}' "${SPARS[@]}" \
    --builds "$builds" --zone town --secs 0
  spawn spar --bots "$n" --user 'spar-{i}@bots.test' --register --character 'Spar{i}' "${SPARS[@]}" \
    --builds "$builds" --zone town --secs $BOT_SECS --behaviour spar
  echo "$n sparring partners on their way to the town (log: $D/log/spar.log)"
}

web_down() {
  [[ -f "$D/web.pid" ]] || return 0
  while read -r p; do mine "$p" && kill "$p" 2>/dev/null; done <"$D/web.pid"
  rm -f "$D/web.pid"
}

stop() {
  # (For a supervisor that watches the stack: this is a stop on purpose, `run` below.)
  : >"$D/stopping"
  # Bots first (TERM: a program started in the background by a script ignores INT unless it
  # installs a handler; the bots do not), then the zones (INT: they save), and the hub only
  # when the zones are gone: a zone's last saves go to the hub. (Until 2026-12-23 the hub
  # was ended with them and was gone first: "save refused: ... hub stopped" for everybody
  # online, up to the 30 s since the zone's last save lost.)
  # (Only what is still the stack's: the list of bots grows for as long as the stack
  # runs, and after a reboot every number in these files is another program's.)
  [[ -f "$D/bots" ]] && { while read -r p; do mine "$p" && kill -TERM "$p" 2>/dev/null; done <"$D/bots"; rm -f "$D/bots"; sleep 1; }
  if [[ -f "$D/pids" ]]; then
    local hub zones=() who=(town arena dungeon) left i
    hub="$(head -1 "$D/pids")"; mapfile -t zones < <(tail -n +2 "$D/pids")
    for p in "${zones[@]}"; do mine "$p" && kill -INT "$p" 2>/dev/null; done
    for _ in $(seq 1 100); do left=0; for p in "${zones[@]}"; do mine "$p" && left=1; done; [[ $left == 0 ]] && break; sleep 0.1; done
    for i in "${!zones[@]}"; do
      mine "${zones[$i]}" && { echo "the ${who[$i]:-zone} did not finish its saves in 10 s: ended"; kill -TERM "${zones[$i]}" 2>/dev/null; }
    done
    mine "$hub" && kill -INT "$hub" 2>/dev/null
    for _ in $(seq 1 50); do mine "$hub" || break; sleep 0.1; done
    mine "$hub" && { echo "the hub did not stop in 5 s: ended"; kill -TERM "$hub" 2>/dev/null; }
    rm -f "$D/pids"
  fi
  web_down
  pg_up && pg_ctl -D "$PG" stop -m fast >/dev/null
  echo "stopped"
}

status() {
  pg_up && echo "postgres: up ($PGPORT)" || echo "postgres: down"
  if hub_up; then
    echo "hub: up ($HUB)$(lan >/dev/null && echo ", open to the network as $(lan)")$(public >/dev/null && echo ", public as $(public)")"
    # Pinned certificates are the processes' own, made at their start for 13 days less the
    # hour they are dated back (WEB.md 2.2); nothing renews them but a stop and a start.
    if /usr/bin/grep -q '"cert_sha256": "' "$D/hub-web.json" 2>/dev/null; then
      local left=$(( $(stat -c %Y "$D/hub-web.json") + 13 * 86400 - 3600 - $(date +%s) ))
      if (( left > 0 )); then echo "browsers: the pinned certificates have $((left / 86400)) days and $((left % 86400 / 3600)) hours left (then: stop, start, web)"
      else echo "browsers: THE PINNED CERTIFICATES ENDED $(( -left / 86400 )) days ago: no browser gets in (stop, start, web)"; fi
    fi
    for z in town arena dungeon; do
      printf '%-8s %s\n' "$z" "$(/usr/bin/grep -a 'zone report' "$D/log/$z.log" | tail -1 | sed 's/\x1b\[[0-9;]*m//g; s/.*zone report //')"
    done
    hubctl --audit 2>/dev/null | tail -1
  else echo "hub: down"; fi
}

give() {
  local who=${1:?the name of a character}
  hubctl --grant-coin "$who" "$GIVE" && hubctl --grant-item "$who" sword core/iron,frame/oak \
    && hubctl --grant-item "$who" cuirass core/iron,frame/oak && hubctl --grant-item "$who" dagger core/iron,frame/oak
}

# The journey's trials, all seven (START.md 5; migration 0022 gave the characters of before
# the same): a bot of the arena has the whole of it behind it.
JOURNEY="('arrival'), ('yard'), ('gate'), ('hall'), ('antechamber'), ('warden'), ('rite')"
# Every character of a bot's account (`accounts.bot`, `mark_bots`) has walked the journey;
# what an account is called gives it nothing.
pass_bots() {
  psql "$URL" -qc "insert into trials (character_id, trial, zone, secs) select c.id, t.trial, 'play.sh', 0 \
    from characters c join accounts a on a.id = c.account_id \
    cross join (values $JOURNEY) as t (trial) \
    where a.bot on conflict do nothing" >/dev/null
}

# The journey up to and with a stage behind a character of yours, to stand at the next one
# (a hub takes a pass in its turn alone: START.md 5, "In order").
pass() {
  local who=${1:?the name of a character} stage=${2:?the stage: yard gate hall antechamber warden}
  [[ "$JOURNEY" == *"('$stage')"* ]] || { echo "no stage $stage: yard gate hall antechamber warden"; return 1; }
  local upto="${JOURNEY%%"('$stage')"*}('$stage')"
  psql "$URL" -qc "insert into trials (character_id, trial, zone, secs) select c.id, t.trial, 'play.sh', 0 \
    from characters c cross join (values $upto) as t (trial) \
    where c.name = '$who' on conflict do nothing" >/dev/null \
    && echo "$who: the journey up to $stage is behind it, from the next entry"
}

# The journey and the rite for a character of yours, to try a signature without the dungeon
# (SKILLS.md 4, 5): its steps passed and its Essence awake in the weapon in its hand, in FORM.
rite() {
  local who=${1:?the name of a character} form=${2:?the form: break_armor primal_rage will_of_steel earthshaker tail_wind shadow_slash arrow_rain venom_bolt seal_of_silence sanctuary}
  psql "$URL" -qc "insert into trials (character_id, trial, zone, secs) select c.id, t.trial, 'play.sh', 0 \
    from characters c cross join (values $JOURNEY) as t (trial) \
    where c.name = '$who' on conflict do nothing" \
    -c "update characters c set essence_form = '$form', essence_item = \
    (select item_id from worn w where w.character_id = c.id and w.slot = 'weapon') where c.name = '$who'" >/dev/null \
    && echo "$who: the journey passed, the Essence ($form) in the weapon in hand, from the next entry"
}

# A game master (GM.md 1): the hub's moderator flag on the account; its characters get the
# page at their next entry into a zone.
gm() {
  local email=${1:?the email of the account}
  hubctl --grant-moderator "$email" && echo "$email: a game master from the next zone entered (G opens the page)"
}

client() { need_client; cd "$R" && exec env ALSA_CARD="${ALSA_CARD:-1}" "$B/gm-client" --settings "$D/settings.toml" "$@"; }

# The page's server: Python's, with every file told "no-cache" (revalidate: 304 when the
# file is the same), so a browser never plays last build's client against this build's zone
# (WEB.md 5). With a certificate and key it serves https (the LAN).
WEB_SERVER='
import http.server, ssl, sys
class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()
server = http.server.ThreadingHTTPServer((sys.argv[1], int(sys.argv[2])), Handler)
if len(sys.argv) > 3:
    tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.load_cert_chain(sys.argv[3], sys.argv[4])
    server.socket = tls.wrap_socket(server.socket, server_side=True)
server.serve_forever()
'

web() {
  # The browser build served: this checkout's, or GM_PLAY_WEB's (a stage whose servers are
  # another checkout's binaries serves the page of the checkout that runs it: stage.sh).
  local built="${GM_PLAY_WEB:-$R/target/web}"
  [[ -s "$built/index.html" ]] || { echo "no browser build in $built: scripts/build-web.sh first"; exit 1; }
  hub_up || { echo "start the stack first"; exit 1; }
  web_down
  rm -rf "${D:?}/web"; mkdir -p "$D/web"; ln -s "$built"/* "$D/web/"; rm -f "$D/web/config.json"
  local url hash
  url="$(sed -n 's/.*"url": "\([^"]*\)".*/\1/p' "$D/hub-web.json")"
  hash="$(sed -n 's/.*"cert_sha256": "\([^"]*\)".*/\1/p' "$D/hub-web.json")"
  # (A hub with a certificate of a public root has no hash to pin: null.)
  [[ -n "$hash" ]] && hash="\"$hash\"" || hash=null
  echo "{\"hub\": \"$url\", \"hub_cert_sha256\": $hash, \"dev\": true}" >"$D/web/config.json"
  (cd "$D/web" && exec python3 -c "$WEB_SERVER" 127.0.0.1 $((P + 10)) >"$D/log/http.log" 2>&1) &
  echo $! >"$D/web.pid"
  # A public stack's page is the web server's in front of this one (its name, its
  # certificate): nothing more is served to the network. The hub's certificate is beside
  # the page for a native client to pin.
  if public >/dev/null; then
    ln -s "$D/hub.der" "$D/web/hub.der"
    echo "http://127.0.0.1:$((P + 10))/  for the web server of https://$(public)/"
    return 0
  fi
  echo "http://127.0.0.1:$((P + 10))/  (the page's own form logs in; the pinned hub cert lives 13 days)"
  local ip; ip="$(lan)" || return 0
  # The page's certificate: kept while it names this address and has two weeks left (as
  # long as the pinned certificates of a stack that starts today), so a browser that
  # accepted it is not asked again at every start. Two questions, asked apart: as one
  # pipeline the answer was grep's alone, and a certificate that had run out on
  # 2026-11-02 was served until 2026-12-23.
  local crt="$D/web-cert.pem" key="$D/web-key.pem"
  if ! openssl x509 -in "$crt" -noout -checkend $((14 * 86400)) >/dev/null 2>&1 \
      || ! openssl x509 -in "$crt" -noout -ext subjectAltName 2>/dev/null | /usr/bin/grep -q "IP Address:$ip\$"; then
    openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 30 -subj "/CN=gamengine play" \
      -addext "subjectAltName=IP:$ip" -keyout "$key" -out "$crt" 2>>"$D/log/https.log" \
      || { echo "openssl made no certificate ($D/log/https.log)"; exit 1; }
  fi
  # The native client for another Linux machine, and the hub's certificate it pins (a new
  # one at every start of the hub: the launcher fetches it each time).
  rm -rf "${D:?}/bundle" "$D/web/gamengine-client.tar.gz"
  if [[ -x "$B/gm-client" ]]; then
  mkdir -p "$D/bundle/gamengine-client"
  ln -s "$B/gm-client" "$R/assets" "$D/bundle/gamengine-client/"
  cat >"$D/bundle/gamengine-client/play" <<EOF
#!/usr/bin/env bash
# The gamengine client for the play stack at $ip (made by scripts/dev/play.sh web).
cd "\$(dirname "\$0")" || exit 1
curl -fsk "https://$ip:$((P + 10))/hub.der" -o hub.der || { echo "the play stack at $ip does not answer"; exit 1; }
exec ./gm-client --hub "$ip:$P" --hub-cert hub.der "\$@"
EOF
  chmod +x "$D/bundle/gamengine-client/play"
  tar -czhf "$D/web/gamengine-client.tar.gz" -C "$D/bundle" gamengine-client
  fi
  ln -s "$D/hub.der" "$D/web/hub.der"
  (cd "$D/web" && exec python3 -c "$WEB_SERVER" "$ip" $((P + 10)) "$crt" "$key" >>"$D/log/https.log" 2>&1) &
  echo $! >>"$D/web.pid"
  cat <<EOF
on another machine of the network:
  browser:  https://$ip:$((P + 10))/   (accept the certificate warning once: it is this script's own)
  native:   curl -k https://$ip:$((P + 10))/gamengine-client.tar.gz | tar xz && gamengine-client/play   (Linux x86-64)
EOF
}

# The current build's native client to another Linux machine over ssh, unpacked into its
# ~/Downloads/gamengine-client (after `web`, which makes the bundle; repeat after each build).
push() {
  local to="${1:-${GM_PLAY_PUSH:-pezo@192.168.1.41}}"
  [[ -d "$D/bundle/gamengine-client" ]] || { echo "no bundle: run  $0 web  first"; exit 1; }
  need; need_client
  tar -czhf "$D/web/gamengine-client.tar.gz" -C "$D/bundle" gamengine-client || exit 1
  scp -q "$D/web/gamengine-client.tar.gz" "$to:Downloads/" || exit 1
  ssh "$to" 'cd ~/Downloads && rm -rf gamengine-client && tar xzf gamengine-client.tar.gz && ls -l gamengine-client/gm-client' || exit 1
  echo "on $to:  ~/Downloads/gamengine-client/play"
}

# The pose bench for another Linux machine (docs/LOOK.md 6.9): the program gm-pose, the bodies,
# the weapons and the clips, and the two tables that are set there. It has a directory of its own:
# `push` empties the game's. There:
#   pose            the launcher, which decides about everything below when it is started
#   my-grips.toml   how weapons are held, and the movements; base-grips.toml: what it began as
#   my-anims.toml   who plays which movement; base-anims.toml
#   my-skills.toml  what he set of the skills' speed and damage: there once he did, and no game's
#   my-moves/       a weapon's own guard and the like, set by hand on the whole body: a file each
#   my-takes.toml   which of his filmed takes he gave to which action; the takes are in takes/
#   bundle/         the bench that is started; new/: one that was shipped since
# A ship touches neither a table nor a pose set by hand nor a take (`takes/`, pose-take below) nor `bundle`: a bench may be open there, and it reads its
# weapons from the bundle as they are picked (until 2026-12-28 a ship replaced the files
# under it, and took away a table that had nothing saved in it yet).
POSE=Downloads/gamengine-pose
pose() {
  local fresh="" to="" a
  for a in "$@"; do
    case "$a" in
      --fresh) fresh=1 ;;
      -*) echo "pose: no such option: $a"; exit 2 ;;
      *) to="$a" ;;
    esac
  done
  to="${to:-${GM_PLAY_PUSH:-pezo@192.168.1.41}}"
  local made="$D/pose/gamengine-pose" said
  [[ -x "$B/gm-pose" ]] || { echo "missing $B/gm-pose: run  cargo build --release -p gm-client --features pose --bin gm-pose  first"; exit 1; }
  # (The client of a ship before 2026-12-28 lay here under another name.)
  rm -f "$made/gm-client"
  mkdir -p "$made/assets/maps" "$made/assets/content" "$made/assets/built" "$made/assets/textures"
  ln -sfn "$B/gm-pose" "$made/gm-pose"
  ln -sfn "$R/assets/built/content" "$made/assets/built/content"
  ln -sfn "$R/assets/textures/palette.lmp" "$made/assets/textures/palette.lmp"
  # (All of its tables: the bench asks the build's own count what it says of the grips, and that
  # goes by the bodies, the weapons and the abilities as the content has them.)
  for f in "$R"/assets/content/*.toml; do ln -sfn "$f" "$made/assets/content/${f##*/}"; done
  # The bench itself is asked whether the content fits it (one built from another branch was
  # shipped, 2026-12-27).
  said="$(cd "$made" && timeout 30 ./gm-pose --pose-check 2>&1 </dev/null)"
  if [[ "$said" != *"pose bench: ready"* ]]; then
    echo "not shipped: $B/gm-pose does not open the pose bench on this content. It says:"
    tail -n 3 <<<"$said" | cut -c1-300
    echo "build it from the branch that has the bench:  cargo build --release -p gm-client --features pose --bin gm-pose"
    exit 1
  fi
  cat >"$made/pose" <<'EOF'
#!/usr/bin/env bash
# The pose bench on this machine's own tables (made by scripts/dev/play.sh pose).
CALLED="$PWD"
cd "$(dirname "$(readlink -f "$0")")" || exit 1
HERE="$PWD"
tell() { # what went wrong, on the screen too when no terminal shows it; the launcher ends after it
  # (Both locks are let go first: the box may stand behind another window for hours, and nothing
  # is open here any more.)
  exec 8>&- 9>&-
  echo "$1" >&2
  [[ -t 2 ]] && return
  if command -v zenity; then zenity --error --no-markup --text="$1"
  elif command -v kdialog; then kdialog --error "$1"
  elif command -v xmessage; then xmessage "$1"
  elif command -v notify-send; then notify-send -u critical "Pose bench" "$1"; fi >/dev/null 2>&1
}
# Whoever has the bench open holds this lock, shared; alone with it, nothing is open here.
# (The bench shipped until 2026-12-28 took none: it is looked for by its command line.)
exec 9>>lock
if flock -n -x 9 && ! pgrep -f 'gm-client --pose --grips my-grips.toml' >/dev/null; then
  if [[ -d new ]]; then
    rm -rf old && { [[ ! -d bundle ]] || mv bundle old; } && mv new bundle && rm -rf old
  fi
  # What the first ship left beside itself, which nothing reads since there is a bundle.
  [[ -x bundle/gm-pose ]] && rm -rf ./gm-client ./assets
  aside="$(date +%Y%m%d-%H%M%S).toml"
  for t in grips anims; do
    shipped="bundle/assets/content/$t.toml"
    # (A save that was cut off between the two tables lies beside them until the bench has
    # finished it: it goes aside with them, and nothing is renewed under it.)
    [[ -f fresh && $t == grips && -f my-grips.toml.saving ]] && mv my-grips.toml.saving "my-grips.$aside.saving"
    [[ -f my-grips.toml.saving ]] && continue
    if [[ -f fresh && -f "my-$t.toml" ]]; then
      mv "my-$t.toml" "my-$t.$aside" && echo "the table worked on here was put aside as my-$t.$aside"
      [[ -f "base-$t.toml" ]] && mv "base-$t.toml" "base-$t.$aside"
    fi
    # A table nobody has worked on is renewed from the shipped one; a worked-on one is kept.
    if [[ ! -f "my-$t.toml" ]] || cmp -s "my-$t.toml" "base-$t.toml" || cmp -s "my-$t.toml" "$shipped"; then
      cp "$shipped" "my-$t.part" && cp "$shipped" "base-$t.toml" && mv "my-$t.part" "my-$t.toml"
    fi
  done
  # (None is shipped of what he set of the skills: there is nothing to renew it from.)
  if [[ -f fresh && -f my-skills.toml && ! -f my-grips.toml.saving ]]; then
    mv my-skills.toml "my-skills.$aside" && echo "what was set of the skills here was put aside as my-skills.$aside"
  fi
  # (Nor of the poses he set by hand, a file each: they are his alone, and no ship touches them.)
  if [[ -f fresh && -d my-moves && ! -f my-grips.toml.saving ]]; then
    mv my-moves "my-moves.${aside%.toml}" && echo "the poses set by hand here were put aside as my-moves.${aside%.toml}"
  fi
  rm -f fresh
elif [[ ! -d bundle && -d new ]]; then
  mv new bundle
elif [[ -d new ]]; then
  echo "a newer bench was shipped: it is started once every bench that is open here is closed"
fi
flock -s 9
for t in grips anims; do
  [[ -f "my-$t.toml" ]] || cp "bundle/assets/content/$t.toml" "my-$t.toml"
done
# The table that is opened: his own, or one named here (its name is looked for where the launcher
# was called, then beside it). Another table goes with its own of who plays what: OTHER-grips,
# OTHER-anims.
tables=(--grips "$HERE/my-grips.toml" --anims "$HERE/my-anims.toml")
table="$HERE/my-grips.toml" rest=() was=""
for a in "$@"; do
  if [[ "$was" == --grips || "$was" == --anims ]]; then
    if [[ "$a" != /* ]]; then
      if [[ -f "$CALLED/$a" ]]; then a="$CALLED/$a"; else a="$HERE/$a"; fi
    fi
    [[ "$was" == --grips ]] && table="$a" tables=()
  fi
  rest+=("$a") was="$a"
done
# One bench a table: a second one would save beside the first, where no start looks for it.
# (One that was started by a launcher until 2026-12-28 is looked for by its command line.)
if [[ ! -f "$table" && ! -f "$table.saving" ]]; then
  tell "There is no table here by this name: $table. Nothing was started."
  exit 1
fi
whole="$(readlink -f "$table")"
if ! { exec 8>>"$(dirname "$whole")/.${whole##*/}.open"; } 2>/dev/null; then
  tell "Nothing can be written in $(dirname "$whole"), where this table lies ($table): what is set could not be saved there. Copy the table into a folder of your own and open it there. Nothing was started."
  exit 1
fi
if ! flock -n -x 8 || pgrep -f -- "gm-(pose|client) --pose --grips $table( |\$)" >/dev/null; then
  tell "The pose bench is open on this table already ($table): go on in its window. No second one was started."
  exit 1
fi
cd bundle || { tell "The pose bench is not whole here: ship it again (play.sh pose)."; exit 1; }
./gm-pose --pose "${tables[@]}" "${rest[@]}" 2>"$HERE/pose.log"
code=$?
if [[ $code != 0 ]]; then
  tell "The pose bench ended with an error. What was saved is in $table and the table of who plays what beside it.

$(tail -n 4 "$HERE/pose.log" | cut -c1-400)

The whole log: $HERE/pose.log"
fi
exit $code
EOF
  chmod +x "$made/pose"
  # (The scenery's pack is not drawn there.)
  tar -czhf "$D/pose/gamengine-pose.tar.gz" --exclude=built/content/world -C "$D/pose" gamengine-pose || exit 1
  scp -q "$D/pose/gamengine-pose.tar.gz" "$to:Downloads/" || exit 1
  # shellcheck disable=SC2087  # (FRESH is this side's word, the rest that side's.)
  ssh "$to" "FRESH='$fresh' bash -s" <<'EOF' || exit 1
cd ~/Downloads && mkdir -p gamengine-pose && cd gamengine-pose || exit 1
rm -rf new.part && mkdir new.part && tar xzf ../gamengine-pose.tar.gz --strip-components=1 -C new.part || exit 1
rm -rf new && mv new.part new && cp new/pose pose.part && mv pose.part pose && ls -l pose || exit 1
[[ -n "$FRESH" ]] && touch fresh
worked=""
for t in grips anims; do
  [[ ! -f "my-$t.toml" ]] || cmp -s "my-$t.toml" "base-$t.toml" || cmp -s "my-$t.toml" "new/assets/content/$t.toml" || worked+=" my-$t.toml"
done
[[ ! -f my-skills.toml ]] || worked+=" my-skills.toml"
[[ -z "$(ls my-moves 2>/dev/null)" ]] || worked+=" my-moves/"
if [[ -z "$worked" ]]; then
  echo "nobody has saved into the tables there: they are the shipped ones from the next start on"
elif [[ -n "$FRESH" ]]; then
  echo "what was worked on there is put aside at the next start:$worked (as my-grips.TIME.toml and so on)"
else
  echo "what was worked on there is kept:$worked; play.sh pose-back brings it, --fresh begins anew"
fi
EOF
  echo "on $to:  ~/$POSE/pose   (a bench that is open there goes on as it is; the next start is this one)"
}

# One filmed take (docs/LOOK.md 6.9) beside his tables there. It arrives under a hidden name, which
# the bench does not list, and takes its place whole; a take of the same name goes for it. Nothing
# else there is touched, and no ship of the bench (`pose`) touches takes/.
pose_take() {
  local dir="${1:-}" to="${2:-${GM_PLAY_PUSH:-pezo@192.168.1.41}}" name frames there
  [[ -n "$dir" && "$dir" != -* && "$to" != -* ]] || { echo "which take: play.sh pose-take DIR [USER@HOST]"; exit 2; }
  dir="$(cd "$dir" 2>/dev/null && pwd -P)" || { echo "no such folder: $1"; exit 1; }
  name="${dir##*/}"
  # (The name is a folder's there and is read by a shell there.)
  [[ "$name" =~ ^[A-Za-z0-9_][A-Za-z0-9._-]*$ ]] || { echo "not sent: a take's folder is named in letters, digits, . _ and -: $name"; exit 1; }
  [[ -f "$dir/take.toml" ]] || { echo "not sent: no take.toml in $dir"; exit 1; }
  # (One of the whole body has a clip beside its frames, and his own marks once it is there.)
  ! /usr/bin/grep -q '^format = 2$' "$dir/take.toml" || { echo "not sent: that is a take of the whole body: scripts/dev/capture/take.sh ship $dir"; exit 1; }
  frames="$(sed -n 's/^frames *= *\([0-9]*\).*/\1/p' "$dir/take.toml" | head -1)"
  there="$(find "$dir/frames" -maxdepth 1 -name '[0-9]*.jpg' 2>/dev/null | wc -l)"
  [[ -n "$frames" && "$frames" -gt 0 && "$there" -ge "$frames" ]] || { echo "not sent: take.toml says ${frames:-no} frames and there are $there in $dir/frames"; exit 1; }
  # shellcheck disable=SC2029  # (The two words are this side's.)
  tar -cf - -C "$dir" take.toml frames | ssh "$to" "cd ~/$POSE || exit 1
mkdir -p takes && cd takes || exit 1
rm -rf '.$name.part' && mkdir '.$name.part' && tar -xf - -C '.$name.part' || { rm -rf '.$name.part'; exit 1; }
rm -rf '.$name.old' && { [[ ! -d '$name' ]] || mv '$name' '.$name.old'; } && mv '.$name.part' '$name' && rm -rf '.$name.old'" ||
    { echo "not sent: $to did not take it into ~/$POSE/takes (is the bench there? play.sh pose ships it)"; exit 1; }
  echo "on $to:  ~/$POSE/takes/$name   ($frames frames; the bench lists it under Filmed takes)"
}

# What he set of the skills (my-skills.toml) beside what the game has: a line a number. A blow's
# numbers stand in one line of abilities.toml, its cooldown in the skill's own.
skills_apart() {
  awk '
    function of(line, key,   at) {
      if (!match(line, "(^|[^a-z_])" key " *= *[0-9]+")) return ""
      at = substr(line, RSTART, RLENGTH); sub(/.*= */, "", at); return at
    }
    { sub(/\r$/, "") }
    FNR == NR && /^\[\[ability\]\]/ { skill = ""; next }
    FNR == NR && skill == "" && /^key *=/ { skill = $0; gsub(/^key *= *"|".*$/, "", skill); next }
    FNR == NR && /^cooldown_ms/ { game[skill, "cooldown_ms"] = of($0, "cooldown_ms"); next }
    FNR == NR && /^melee_arc/ && !((skill, "damage") in game) {
      for (i = split("windup_ms active_ms recovery_ms", keys, " "); i > 0; i--) game[skill, keys[i]] = of($0, keys[i])
      game[skill, "damage"] = of($0, "amount"); next
    }
    FNR == NR { next }
    /^\[/ { his = $0; gsub(/[][]/, "", his); next }
    /^[a-z_]+ *=/ {
      split($0, part, / *= */); was = game[his, part[1]]
      if (was == "") was = "nothing"
      printf "%s %s: %s in the game, his %s%s\n", his, part[1], was, part[2], (was == part[2] ? " (the same)" : "")
    }' "$1" "$2"
}

# His saved tables, brought into the play directory, and how they differ from the repo's.
# Nothing of the repo is changed: the last lines say how to take them, both at once: who plays
# what names the movements of the grips' table. `--aside` brings the last pair that was put
# aside there, `--aside=NAME` that one (my-grips.NAME.toml).
pose_back() {
  local from="" aside="" of="" a t mine his base there all take=() anims=1
  for a in "$@"; do
    case "$a" in
      --aside) aside=last ;;
      --aside=*) aside="${a#--aside=}" ;;
      -*) echo "pose-back: no such option: $a"; exit 2 ;;
      *) from="$a" ;;
    esac
  done
  from="${from:-${GM_PLAY_PUSH:-pezo@192.168.1.41}}"
  mkdir -p "$D/pose"
  rm -f "$D"/pose/{his,base}-{grips,anims,skills}.toml "$D/pose/his-takes.toml"
  # What is there is asked first: a table that is not there is none of his; one that is there and
  # does not come is a failure, and then nothing is said of taking the other.
  all="$(ssh "$from" "cd ~/$POSE && ls -1" </dev/null)" || { echo "$from does not say what is in ~/$POSE: nothing was brought"; exit 1; }
  is_there() { /usr/bin/grep -qxF -- "$1" <<<"$all"; }
  there="$(sed -n 's/^my-grips\.\(.*\)\.toml$/\1/p' <<<"$all" | sort)"
  [[ "$aside" == last ]] && aside="$(/usr/bin/grep '^2' <<<"$there" | tail -1)"
  if [[ -n "$aside" ]]; then
    of=".$aside"
    /usr/bin/grep -qxF -- "$aside" <<<"$there" || { echo "no table was put aside there as my-grips$of.toml; there are: ${there:-none}"; exit 1; }
  elif [[ "$*" == *--aside* ]]; then
    echo "no table was put aside there"; exit 1
  fi
  is_there "my-grips$of.toml" || { echo "no table was saved there yet (~/$POSE/my-grips$of.toml)"; exit 1; }
  if is_there "my-grips$of.toml.saving"; then
    echo "a save there was cut off between the two tables. This start of the bench there finishes it:  ~/$POSE/pose${aside:+ --grips my-grips$of.toml}   Nothing was brought; run this again after it"; exit 1
  fi
  is_there "my-anims$of.toml" || anims=""
  for t in grips ${anims:+anims}; do
    # (One that the bench saved beside another has no beginning of its own.)
    base="base-$t$of.toml"
    is_there "$base" || base="base-$t.toml"
    if ! scp -q "$from:$POSE/my-$t$of.toml" "$D/pose/his-$t.toml" || ! scp -q "$from:$POSE/$base" "$D/pose/base-$t.toml"; then
      rm -f "$D"/pose/{his,base}-{grips,anims}.toml
      echo "~/$POSE/my-$t$of.toml is there and could not be brought: take neither table; run this again"; exit 1
    fi
  done
  if is_there "my-skills$of.toml" && ! scp -q "$from:$POSE/my-skills$of.toml" "$D/pose/his-skills.toml"; then
    rm -f "$D"/pose/{his,base}-{grips,anims,skills}.toml
    echo "~/$POSE/my-skills$of.toml is there and could not be brought: take no table; run this again"; exit 1
  fi
  # His poses set by hand, a file each: whole, into a folder of this time (an older one stays).
  local moves=""
  if is_there "my-moves$of"; then
    moves="$D/pose/his-moves-$(date +%Y%m%d-%H%M%S)"
    if ! scp -q -r "$from:$POSE/my-moves$of" "$moves"; then
      echo "~/$POSE/my-moves$of is there and could not be brought: take nothing; run this again"; exit 1
    fi
  fi
  # Which take he gave to which action: a file of its own, beside those poses.
  if is_there my-takes.toml && ! scp -q "$from:$POSE/my-takes.toml" "$D/pose/his-takes.toml"; then
    echo "~/$POSE/my-takes.toml is there and could not be brought: run this again"; exit 1
  fi
  for t in grips ${anims:+anims}; do
    mine="$R/assets/content/$t.toml" his="$D/pose/his-$t.toml" base="$D/pose/base-$t.toml"
    echo "== $t.toml"
    if diff -u --label "the repo's $t.toml" --label "his" "$mine" "$his"; then
      echo "his table is the repo's"
    elif cmp -s "$mine" "$base"; then
      take+=("cp $his $mine")
    else
      echo "the repo's table has changed since he began (the difference above has both): his rows are merged into it"
      take+=("git merge-file $mine $base $his")
    fi
  done
  [[ -n "$anims" ]] || echo "== anims.toml: he has none of his own (no such file there): nobody plays anything else"
  echo "== the skills' speed and damage"
  if [[ -f "$D/pose/his-skills.toml" ]]; then
    skills_apart "$R/assets/content/abilities.toml" "$D/pose/his-skills.toml"
    echo "(his numbers: $D/pose/his-skills.toml. The game does not read them: what is wanted goes into abilities.toml by hand)"
  else
    echo "he has set none"
  fi
  echo "== the poses set by hand (my-moves)"
  if [[ -n "$moves" ]]; then
    (cd "$moves" && ls -1)
    echo "($moves. The game does not read them: the bench alone has them)"
  else
    echo "he has set none"
  fi
  [[ ! -f "$D/pose/his-takes.toml" ]] || echo "== which take he gave to which action: $D/pose/his-takes.toml"
  if [[ ${#take[@]} -gt 0 ]]; then
    all="${take[0]}"
    # (One after the other whatever the first says: a merge with conflicts ends with an error.)
    [[ ${#take[@]} -gt 1 ]] && all+="; ${take[1]}"
    echo "to take what he set (the game plays it after:  cargo run -q -p gm-tools -- content build):"
    echo "  $all"
  fi
  [[ -n "$there" && -z "$aside" ]] && echo "(put aside there, --aside=NAME brings one: $(tr '\n' ' ' <<<"$there"))"
  return 0
}

# The stack under a supervisor (the unit scripts/dev/cloud.sh writes): started with the
# arguments of `start` unless it runs, its page served, and then watched. When Postgres, the
# hub, a zone or the page's server is gone, the rest is stopped and this exits 1, for the
# supervisor to start all of it again: a zone pins the certificate the hub made at its
# start and cannot return to a hub that started after it, so the stack restarts whole. A
# TERM (the supervisor stopping it) is an orderly `stop`. The people come and go by
# themselves (BOT_SECS): every five minutes whoever has gone is brought back (`revive`).
run() {
  [[ -s "$R/target/web/index.html" ]] || { echo "no browser build: scripts/build-web.sh first"; exit 1; }
  trap 'stop; exit 0' TERM INT
  hub_up || start "$@"
  rm -f "$D/stopping"
  web
  local who=(hub town arena dungeon) gone i p n=0
  # Somebody stopped the stack on purpose (`play.sh stop` beside this): that stop is let
  # finish and this ends well, so that the supervisor does not start the stack again
  # under a hub that is being stopped.
  on_purpose() {
    [[ -f "$D/stopping" ]] || return 0
    for _ in $(seq 1 60); do pg_up || break; sleep 1; done
    echo "$(date -u +%FT%TZ) stopped on purpose (play.sh stop); not started again" | tee -a "$D/log/run.log"
    exit 0
  }
  while :; do
    sleep 5 & wait $!
    on_purpose
    gone=""; i=0
    pg_up || gone=" postgres"
    while read -r p; do alive "$p" || gone+=" ${who[$i]:-process}"; i=$((i + 1)); done 2>/dev/null <"$D/pids"
    while read -r p; do alive "$p" || gone+=" page"; done 2>/dev/null <"$D/web.pid"
    on_purpose
    if [[ -n "$gone" ]]; then
      # (The next start empties the logs: the end of the dead one's is kept here.)
      echo "$(date -u +%FT%TZ) gone:$gone; stopping the rest" | tee -a "$D/log/run.log"
      for p in $gone; do tail -n 40 "$D/log/${p/page/http}.log" 2>/dev/null; done >>"$D/log/run.log"
      stop; exit 1
    fi
    n=$((n + 1)); [[ $((n % 60)) == 0 ]] && (REVIVE=1; people) >/dev/null
  done
}

# A dump of the stack's database (pg_dump's custom format: pg_restore reads it) into DIR,
# named by the time, the newest KEEP of them kept. Printed: the file and its size. It
# protects against a bad deploy or a bad day's edit, not against losing the machine.
backup() {
  local dir=${1:?the directory for the dumps} keep=${2:-7} f
  pg_up || { echo "backup: postgres is down"; exit 1; }
  mkdir -p "$dir"; f="$dir/gm_play-$(date -u +%Y%m%dT%H%M%SZ).dump"
  (umask 077; pg_dump -h "$SOCK" -p "$PGPORT" -U gm -Fc -f "$f.part" gm_play) || { rm -f "$f.part"; echo "backup: pg_dump failed"; exit 1; }
  pg_restore -l "$f.part" | /usr/bin/grep -q "TABLE DATA" || { rm -f "$f.part"; echo "backup: the dump lists no table"; exit 1; }
  mv "$f.part" "$f"
  # shellcheck disable=SC2012
  ls -1 "$dir"/gm_play-*.dump | sort | head -n -"$keep" | while read -r old; do rm -f "$old"; done
  echo "$f $(stat -c %s "$f") bytes"
}

case "${1:-}" in
  start) shift; start "$@" ;;
  stop) stop ;;
  status) status ;;
  run) shift; run "$@" ;;
  revive) REVIVE=1; people ;;
  backup) shift; backup "$@" ;;
  give) shift; give "$@" ;;
  gm) shift; gm "$@" ;;
  rite) shift; rite "$@" ;;
  pass) shift; pass "$@" ;;
  people) people ;;
  hub) shift; need; cd "$R" && hubctl "$@" ;;
  psql) shift; psql "$URL" "$@" ;;
  sellers) need; cd "$R"; hub_up || { echo "start the stack first"; exit 1; }; sellers ;;
  spar) shift; spar "$@" ;;
  client) shift; client "$@" ;;
  web) web ;;
  push) shift; push "$@" ;;
  pose) shift; pose "$@" ;;
  pose-back) shift; pose_back "$@" ;;
  pose-take) shift; pose_take "$@" ;;
  *) sed -n '2,32p' "$0"; exit 2 ;;
esac
