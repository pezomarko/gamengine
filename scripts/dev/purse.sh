#!/usr/bin/env bash
# A newcomer's purse, measured (docs/ECONOMY.md 12.2): what the game pays one person who
# plays the start and then goes on raiding, by the hub's own books, for as long as asked.
# A hub, a town and a dungeon of this checkout's content on a database this run WIPES; a
# new character played by a bot from creation to the Warden (`--behaviour journey`), who
# then raids a dungeon made new for every run (a run is the unit of pay: the dungeon is
# made new when everybody has left it), again and again, with the three lent recruits.
# After every payment one line: the minute, what was paid, the purse, the bandages and
# the parts carried; at the end the hub's audit and the rates.
#
#   scripts/dev/purse.sh [--minutes N] [--body KEY] [--mode action|rpg|fps] [--restock] [--port P] [--out DIR]
#       --minutes  how long it plays, by the wall clock (default 180: an evening)
#       --body     the newcomer's body (bodies.toml; default soldier); --mode its control
#                  style (default: what the body is offered first; fps counts the shot too)
#       --restock  before every raid the operator fills the bandages up to the starter's and
#                  the shot up to what one carries, so that the last two columns count what a
#                  run USES (the purse then is not what a player who buys them would have)
#       --port     the first of four ports (hub, town, dungeon, one spare); default random
#       --out      where the logs and `purse.tsv` are kept (default: a temporary directory)
#   Needs GM_TEST_DATABASE_URL (a Postgres this run wipes), psql, and BIN (default
#   target/release: gm-hub, gm-server, gm-bot of THIS checkout: the prices are its content's).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/ports.sh
. scripts/ports.sh
MINUTES=180; BODY=soldier; MODE=(); PORT=""; OUT=""; RESTOCK=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --minutes) MINUTES="${2:?--minutes needs a number}"; shift ;;
    --body) BODY="${2:?--body needs a key of bodies.toml}"; shift ;;
    --mode) MODE=(--mode "${2:?--mode needs action, rpg or fps}"); shift ;;
    --restock) RESTOCK=1 ;;
    --port) PORT="${2:?--port needs a number}"; shift ;;
    --out) OUT="${2:?--out needs a directory}"; shift ;;
    *) sed -n '2,22p' "$0"; exit 2 ;;
  esac
  shift
done
[[ -n "$PORT" ]] || draw_ports PORT 4
: "${GM_TEST_DATABASE_URL:?needs GM_TEST_DATABASE_URL (a Postgres this run wipes)}"
BIN="${BIN:-target/release}"
RECRUITS=ironclad,mender,frostweaver
budget() { awk -v key="$1" '/^\[/{s=$1} s=="[journey]" && $1==key {print $3; exit}' budgets.toml; }
TOWN_LIMIT="$(budget town_limit_s)"; DUNGEON_LIMIT="$(budget dungeon_limit_s)"
tmp="$(mktemp -d)"; : >"$tmp/pids"
cleanup() {
  while read -r p; do kill "$p" 2>/dev/null || true; done <"$tmp/pids"
  if [[ -n "$OUT" ]]; then mkdir -p "$OUT"; cp "$tmp"/*.log "$tmp"/*.tsv "$OUT"/ 2>/dev/null || true; fi
  rm -r "$tmp"
}
trap cleanup EXIT
plain() { sed 's/\x1b\[[0-9;]*m//g' "$@"; }
field() { echo "$1" | sed -n "s/.*[ :]$2=\([^ ]*\).*/\1/p"; }
q() { psql "$GM_TEST_DATABASE_URL" -Atqc "$1"; }
wait_for() { # WHAT FILE [WORDS]
  for _ in $(seq 1 600); do
    if [[ -s "$2" ]] && { [[ -z "${3:-}" ]] || /usr/bin/grep -aq "$3" "$2"; }; then return 0; fi
    sleep 0.1
  done
  echo "purse: $1 did not come up"; tail -5 "$2" 2>/dev/null; exit 1
}
zone() { # ID MAP PORT EXTRA...
  local id=$1 map=$2 port=$3; shift 3
  rm -f "$tmp/$id.der"
  "$BIN/gm-server" --map "assets/maps/built/$map.bsp" --listen "127.0.0.1:$port" --cert-out "$tmp/$id.der" \
    --hub "127.0.0.1:$PORT" --hub-cert "$tmp/hub.der" --zone-id "$id" --zone-secret "$tmp" \
    --report-secs 30 "$@" >"$tmp/$id.log" 2>&1 &
  echo $! >>"$tmp/pids"; echo $! >"$tmp/$id.pid"
  wait_for "the zone $id" "$tmp/$id.der"; wait_for "the zone $id" "$tmp/$id.log" "zone running"
}
dungeon() { # made new: the one before is ended
  if [[ -s "$tmp/dungeon.pid" ]]; then kill "$(cat "$tmp/dungeon.pid")" 2>/dev/null || true; sleep 1; fi
  zone dungeon dungeon $((PORT + 2)) --requires yard --squads --recruits "$RECRUITS" --arrive-at-entry
}
bot() { # LOG ARGS...
  local log=$1; shift
  "$BIN/gm-bot" --hub "127.0.0.1:$PORT" --hub-cert "$tmp/hub.der" --maps-dir assets/maps/built \
    --user newcomer@purse.test --password newcomer-password --character Newcomer \
    --body "$BODY" "${MODE[@]}" "$@" >"$tmp/$log.log" 2>&1 || true
}
mine="join holders h on h.id = i.holder_id join characters c on c.id = h.character_id where h.kind = 'character' and c.name = 'Newcomer'"
coin() { q "select coalesce((select h.coin from holders h join characters c on c.id = h.character_id where h.kind = 'character' and c.name = 'Newcomer'), 0)"; }
carried() { q "select coalesce(sum(i.quantity), 0) from items i $mine and i.template = '$1'"; }
paid() { q "select count(*) || ' ' || coalesce(sum(l.amount), 0) from coin_ledger l join holders h on h.id = l.to_holder join characters c on c.id = h.character_id where c.name = 'Newcomer'"; }
started="$(date +%s)"
line() { # WHAT SECS [BANDAGES-BEFORE BALLS-BEFORE]: one row, after a try at the journey and after every run
  local now=$(( $(date +%s) - started )) books kits balls; books="$(paid)"; kits="$(carried kit)"; balls="$(carried ball)"
  printf '%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$now" "$1" "$2" "$(coin)" "$kits" \
    "$balls" "$(carried component)" "${books#* }" "${3:+$(($3 - kits))}" "${4:+$(($4 - balls))}" | tee -a "$tmp/purse.tsv"
}
# The operator's hand, to count what a run uses: the bandages back to the starter's, the
# shot back to what one carries (a kill's own bandage is on top of that, and not counted).
KITS="$(awk '/^\[start\]/ { f = 1 } f && $1 == "kits" { print $3; exit }' assets/content/journey.toml)"
BALLS="$(awk '$1 == "id" { t = $3 } t == "\"ball\"" && $1 == "cap" { print $3; exit }' assets/content/items.toml)"
# (A grant that finds no room is said and the run goes on without it: a bag full of loose
# parts has no slot for a stack that was used up, which is what stopped the first such
# measure after six raids, 2026-12-25.)
restock() {
  local have t
  for t in kit ball; do
    have="$(carried "$t")"
    if [[ "$t" == kit ]]; then [[ "$have" -lt "$KITS" ]] || continue; have=$((KITS - have))
    else [[ "$have" -lt "$BALLS" && "${MODE[*]:-}" == *fps* ]] || continue; have=$((BALLS - have)); fi
    "$BIN/gm-hub" --database-url "$GM_TEST_DATABASE_URL" --grant-item Newcomer "$t" "$have" >>"$tmp/grants.log" 2>&1 \
      || echo "purse: no room for $have of $t: $(tail -1 "$tmp/grants.log" | cut -c1-120)"
  done
}

"$BIN/gm-hub" --database-url "$GM_TEST_DATABASE_URL" --wipe --listen "127.0.0.1:$PORT" \
  --cert-out "$tmp/hub.der" --key "$tmp/hub.key" --zone-secret "$tmp" --models-dir "$tmp/models" \
  --start-zone town --auth-per-minute 100000 --accounts-per-day 100000 >"$tmp/hub.log" 2>&1 &
echo $! >>"$tmp/pids"
wait_for "the hub" "$tmp/hub.der"; sleep 0.5
zone town town $((PORT + 1))
dungeon
printf 'seconds\twhat\tfight_s\tpurse\tbandages\tballs\tparts\tpaid_in_all\tbandages_used\tballs_used\n' | tee "$tmp/purse.tsv"

# The journey: creation, the Yard, the dungeon to the Warden; a dungeon made new for each try.
tries=0
until [[ "$(q "select count(*) from trials t join characters c on c.id = t.character_id where c.name = 'Newcomer' and t.trial = 'warden'")" == 1 ]]; do
  tries=$((tries + 1)); [[ $tries -le 6 ]] || { echo "purse: the Warden did not fall in six tries"; exit 1; }
  [[ $tries == 1 ]] || dungeon
  from=(--zone dungeon --secs "$DUNGEON_LIMIT")
  [[ "$(q "select count(*) from trials t join characters c on c.id = t.character_id where c.name = 'Newcomer' and t.trial = 'yard'")" == 1 ]] \
    || from=(--register --zone town --travel-to dungeon --travel-after "$TOWN_LIMIT" --secs $((TOWN_LIMIT + DUNGEON_LIMIT)))
  bot "journey$tries" "${from[@]}" --behaviour journey --seed "$tries"
  line "journey-try-$tries" "$(plain "$tmp/journey$tries.log" | sed -n 's/^stage Newcomer warden: .* secs=\([0-9]*\).*/\1/p' | tail -1)"
done

# Then raids, each in a dungeon made new, until the time is up.
runs=0; won=0
while (( $(date +%s) - started < MINUTES * 60 )); do
  runs=$((runs + 1)); dungeon
  before=()
  if [[ "$RESTOCK" == 1 ]]; then restock; before=("$(carried kit)" "$(carried ball)"); fi
  bot "raid$runs" --zone dungeon --secs "$DUNGEON_LIMIT" --behaviour raid --seed "$runs"
  raid="$(plain "$tmp/raid$runs.log" | /usr/bin/grep -a '^raid ' | tail -1 || true)"
  [[ "$(field "$raid" done)" == true ]] && won=$((won + 1))
  line "run-$runs-$( [[ "$(field "$raid" done)" == true ]] && echo won || echo lost )" \
    "$(field "$raid" cleared | tr ',[]' '\n\n\n' | sed -n 's/^warden:\([0-9]*\)s$/\1/p')" "${before[@]}"
done

took=$(( $(date +%s) - started ))
echo "purse: $BODY ${MODE[*]:-} played $((took / 60)) min: the journey in $tries tries, then $won raids won of $runs; $(coin) silver, $(carried kit) bandages, $(carried component) parts"
awk -v s="$took" -v c="$(coin)" 'BEGIN { printf "purse: %.1f silver an hour over the whole of it\n", c * 3600 / s }'
"$BIN/gm-hub" --database-url "$GM_TEST_DATABASE_URL" --audit 2>/dev/null | /usr/bin/grep -a '^audit:' || echo "purse: the hub's audit said nothing"
