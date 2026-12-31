#!/usr/bin/env bash
# Journey gate (START.md 5): the start phase from creation on, played headless by a bot as a
# newcomer would play it, one fresh character a body, over the real protocol, on a hub and
# zones this script starts. Every step is judged on the hub's books and on what the zone told
# the bot, and the first one that broke is named.
#
#   scripts/check-journey.sh [--bodies soldier,huntress,elder | --bodies all] [--mode action|rpg|fps]
#                            [--port P] [--seed N] [--cases "dasher runner stands sips tester pair"]
#       --bodies: body keys of assets/content/bodies.toml (default soldier,huntress,elder: a melee
#       body, one with a bow, and the weakest). They play side by side: a town for all, a dungeon each.
#       --port: the first of the ports used (hub, town, arena, a dungeon a body and one each for
#       the others below); default random. --mode: the control style (default: what each body is offered first).
#   Beside them, for what three who play alone and pass cannot show (the review of 2026-12-24, S-12):
#     dasher      somebody in a hurry, who must get nowhere (START.md 5, "Doors")
#     runner      somebody who runs from the Gate's fight to the next room's door, and leaves by the stairs
#                 (COMPANIONS.md 9.4): nobody of the fight goes past the line, and the door is a door
#     stands, sips  two who must not pass: one does nothing in the Gate's fight, one drinks its kits there
#     tester      "test, then commit" (START.md 3.1): a point, the element and the style changed at the rack
#     pair        two new characters in ONE dungeon, one a stage behind the other: both end with all of it, in a raid or two
#   (--cases: these alone; with --bodies none a case plays by itself, for whoever works on it.)
#   Needs GM_TEST_DATABASE_URL (a Postgres this run WIPES) and psql.
#   Before it, offline (SKIP_TESTS=1 leaves it out): who plays his part passes at every stage in seven
#   of eight fights won (the eight bodies, one who only heals, two who only guard); who does nothing never.
#   Environment: SKIP_BUILD=1, SKIP_TESTS=1, BIN (target/release), TRIES (times a body may go at the dungeon)
#   and DUNGEON_LIMIT (seconds a try; budgets.toml [journey] has both), KEEP=DIR (logs and tables kept there), WAITS (below),
#   STRICT=1 (a budget of seconds missed is a failure whatever the load says; so it is on GitHub's runners).
#
# A step may wait for a package that is not on main yet: `check ... J5 ...`. It is then still
# tried where it can be, and printed as SKIPPED with the package's name. When a package merges,
# take its word out of WAITS here: that switches its steps on. A skipped step that would have
# passed is printed as such, so that a forgotten word is seen.
# (Every step is on: J6, the practice ground: the rack, the open kit, nothing of it left at the
# hub; J5, the rite: the altar's card, the bind, the Signature, the arena opened by the rite alone.)
WAITS="${WAITS-}"
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/words.sh
. scripts/words.sh
# shellcheck source=scripts/ports.sh
. scripts/ports.sh
# What a zone tells whoever comes back into a fight that goes on, by its key. (A key the
# table does not have ends the gate here, `set -e`: an empty sentence is in every log.)
NOT_OVER="$(words_of said.enter_fight_not_over.text)"
BODIES=soldier,huntress,elder; CASES="dasher runner stands sips tester pair"; MODE=(); PORT=""; SEED=1
usage() { sed -n '2,25p' "$0"; exit 2; }
while [[ $# -gt 0 ]]; do
  case "$1" in
    --bodies) BODIES="${2:?--bodies needs body keys}"; shift ;;
    --mode) MODE=(--mode "${2:?--mode needs action, rpg or fps}"); shift ;;
    --port) PORT="${2:?--port needs a number}"; shift ;;
    --cases) CASES="${2?--cases needs their names, or nothing}"; shift ;;
    --seed) SEED="${2:?--seed needs a number}"; shift ;;
    *) usage ;;
  esac
  shift
done
[[ "$BODIES" == all ]] && BODIES="$(sed -n '/^\[\[body\]\]/,/^$/s/^key = "\(.*\)"/\1/p' assets/content/bodies.toml | paste -sd,)"
[[ "$BODIES" == none ]] && BODIES=""
IFS=, read -ra BODY <<<"$BODIES"
# The questions' keys (assets/content/quests.toml), quoted for SQL: an answer is a row of the
# trials table as a stage's pass is (CONTENT.md 3.5), and `passes` lists the stages alone.
QUESTIONS="$(sed -n '/^\[\[quest\]\]/,/^$/s/^key = "\(.*\)"/'"'"'\1'"'"'/p' assets/content/quests.toml | paste -sd,)"
for case in $CASES; do
  [[ " dasher runner stands sips tester pair " == *" $case "* ]] || { echo "check-journey: no case $case"; usage; }
done
read -ra CASE <<<"$CASES"
[[ -n "$PORT" ]] || draw_ports PORT $((3 + ${#BODY[@]} + ${#CASE[@]}))
: "${GM_TEST_DATABASE_URL:?needs GM_TEST_DATABASE_URL (a Postgres this run wipes)}"
command -v psql >/dev/null || { echo "check-journey: psql is needed (postgresql-client)"; exit 1; }
BIN="${BIN:-target/release}"
budget() { awk -v key="$1" '/^\[/{s=$1} s=="[journey]" && $1==key {print $3; exit}' budgets.toml; }
MAX_BLOW="$(budget max_first_blow_s)"; MAX_YARD="$(budget max_yard_s)"
MAX_WARDEN="$(awk '/^\[/{s=$1} s=="[companions]" && $1=="max_clear_s" {print $3; exit}' budgets.toml)"
TRIES="${TRIES:-$(budget dungeon_tries)}"; MAX_GOES="$(budget max_goes)"
BYSTANDER_LIMIT="$(budget bystander_limit_s)"
# A machine that is this run's alone: GitHub says so of its runners (GITHUB_ACTIONS, always
# set there and nowhere else); on another quiet one say STRICT=1.
STRICT="${STRICT:-${GITHUB_ACTIONS:+1}}"
TOWN_LIMIT="$(budget town_limit_s)"; DUNGEON_LIMIT="${DUNGEON_LIMIT:-$(budget dungeon_limit_s)}"
RECRUITS=ironclad,mender,frostweaver
# The arena's door is the play stack's: what play.sh asks for is what is checked.
REQUIRES="$(sed -n 's/^ *zone arena .*--requires \([a-z_,]*\).*/\1/p' scripts/dev/play.sh)"
[[ -n "$REQUIRES" ]] || { echo "check-journey: no 'zone arena ... --requires' in scripts/dev/play.sh"; exit 1; }
DOOR="$(sed -n 's/^ *zone dungeon .*--requires \([a-z_,]*\).*/\1/p' scripts/dev/play.sh)"
[[ -n "$DOOR" ]] || { echo "check-journey: no 'zone dungeon ... --requires' in scripts/dev/play.sh"; exit 1; }
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-hub -p gm-server -p gm-bot --locked -q
fi

status=0
if [[ "${SKIP_TESTS:-}" != 1 ]]; then
  if offline="$(cargo test --release --locked -q -p gm-ai --test dungeon -- --ignored --nocapture every_starter 2>&1)"; then
    echo "OK: offline, who plays his part passes every stage, and who does nothing none"
  else status=1; echo "FAIL: offline, somebody who plays his part is refused, or somebody who does nothing passes"; fi
  echo "$offline" | grep -E "^[a-z]+ (fights|only [a-z]+):|panicked|under seven|^error" || true
fi

tmp="$(mktemp -d)"
cleanup() {
  # (The bodies play in subshells: the pids are kept in a file.)
  while read -r p; do kill "$p" 2>/dev/null || true; done 2>/dev/null <"$tmp/pids" || true
  if [[ -n "${KEEP:-}" ]]; then mkdir -p "$KEEP"; cp -r "$tmp"/*.log "$tmp"/*.steps "$KEEP"/ 2>/dev/null || true; fi
  rm -rf "$tmp"
}
: >"$tmp/pids"
trap cleanup EXIT
started="$(date +%s)"
plain() { sed 's/\x1b\[[0-9;]*m//g' "$@"; }
field() { echo "$1" | sed -n "s/.*[ :]$2=\([^ ]*\).*/\1/p"; }
q() { psql "$GM_TEST_DATABASE_URL" -Atqc "$1"; }
waits() { [[ -n "$1" && " $WAITS " == *" $1 "* ]]; }

wait_for() { # WHAT FILE [WORDS]
  local n
  for n in $(seq 1 300); do
    [[ -s "$2" ]] && { [[ -z "${3:-}" ]] || grep -aq "$3" "$2"; } && return 0
    sleep 0.1
  done
  echo "FAIL: $1 did not come up"; tail -5 "$2" 2>/dev/null; return 1
}
zone() { # ID MAP PORT EXTRA...
  local id=$1 map=$2 port=$3; shift 3
  rm -f "$tmp/$id.der"
  "$BIN/gm-server" --map "assets/maps/built/$map.bsp" --listen "127.0.0.1:$port" --cert-out "$tmp/$id.der" \
    --hub "127.0.0.1:$PORT" --hub-cert "$tmp/hub.der" --zone-id "$id" --zone-secret "$tmp" \
    --report-secs 10 "$@" >"$tmp/$id.log" 2>&1 &
  echo $! >>"$tmp/pids"; echo $! >"$tmp/$id.pid"
  wait_for "the zone $id" "$tmp/$id.der" && wait_for "the zone $id" "$tmp/$id.log" "zone running"
}

# ---- the steps' books ----
# check BODY STEP PACKAGE OK DETAIL: OK is 1 or 0; PACKAGE empty, or what the step waits for.
check() {
  local body=$1 step=$2 package=$3 ok=$4 detail=$5 how
  if waits "$package"; then
    how=SKIPPED
    detail="waits for $package"
    [[ "$ok" == 1 ]] && detail+="; IT PASSES NOW: is $package on main? take it out of WAITS"
  elif [[ "$ok" == 1 ]]; then how=OK
  else how=FAIL; fi
  printf '%s\t%s\t%s\n' "$how" "$step" "$detail" >>"$tmp/$body.steps"
}
is() { if [[ "$1" == "$2" ]]; then echo 1; else echo 0; fi; }
some() { if [[ -n "$1" && "$1" != "$2" ]]; then echo 1; else echo 0; fi; }
# within BODY STEP SECONDS MOST: a budget in the game's own seconds. Somebody's desk with more
# than two runnable threads a core plays a slower game: a miss there says so and fails nothing.
# On a machine of its own (STRICT) nothing excuses it: until 2026-12-24 the load did there too,
# and the load is this gate's own.
within() {
  local load cores; load="$(cut -d' ' -f1 /proc/loadavg)"; cores="$(nproc)"
  if [[ -z "$3" || "$3" == - ]]; then check "$1" "$2" "" 0 "no time was told"; return; fi
  if awk -v a="$3" -v b="$4" 'BEGIN { exit !(a <= b) }'; then check "$1" "$2" "" 1 "$3 s within $4"
  elif [[ "$STRICT" != 1 ]] && awk -v l="$load" -v c="$cores" 'BEGIN { exit !(l > 2 * c) }'; then
    printf 'LATE\t%s\t%s\n' "$2" "$3 s, over $4, on a loaded machine (load $load on $cores cores)" >>"$tmp/$1.steps"
  else check "$1" "$2" "" 0 "$3 s, over the budget of $4 (load $load on $cores cores)"; fi
}
# The last line of a body's book. A book without one is a journey that stopped half way (its
# subshell ended), and one without a step is nobody's: both are failures.
closed() { printf 'END\t-\t-\n' >>"$tmp/$1.steps"; }
bot() { # BODY LOG ARGS...
  local body=$1 log=$2; shift 2
  "$BIN/gm-bot" --hub "127.0.0.1:$PORT" --hub-cert "$tmp/hub.der" --maps-dir assets/maps/built \
    --user "$body@journey.test" --password newcomer-password --character "New$body" \
    --body "$body" "${MODE[@]}" "$@" >"$tmp/$body-$log.log" 2>&1
}
passed() { q "select count(*) from trials t join characters c on c.id = t.character_id where c.name = 'New$1' and t.trial = '$2'"; }
holds() { q "select $2 from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id where h.kind = 'character' and c.name = 'New$1' $3"; }
coin() { q "select h.coin from holders h join characters c on c.id = h.character_id where h.kind = 'character' and c.name = 'New$1'"; }
paid() { q "select coalesce(sum(l.amount), 0) from coin_ledger l join holders h on h.id = l.to_holder join characters c on c.id = h.character_id where c.name = 'New$1' and l.reason = 'journey' and l.ref = $2"; }
# The coin at the owner's scale (ECONOMY.md 12.1, 2026-12-24: "20 silver should be a lot in
# game, rewards should be more like 1-2 silver"): no purse at creation (nothing is given in
# coin for making a character), the Yard 1, the Hall 2, the Warden's drop 2 a kill, all of
# it this body's, which fells him alone with the lent squad. (Until then: 20, 30, 20 and
# 30.) What the books say of it:
PURSE=0; YARD=1; HALL=2; DROP=2; MOST=2
# ledger BODY SQL-EXPRESSION [AND ...]: over every payment the body was made, in order.
ledger() { q "select $2 from coin_ledger l join holders h on h.id = l.to_holder join characters c on c.id = h.character_id where c.name = 'New$1' ${3:-}"; }
# The purse after each payment, in the order they were made: `creation 2, the Yard 3, ...`.
purse_by_stage() {
  q "select coalesce(string_agg(what || ' ' || total, ', ' order by id), 'nothing paid') from (
       select l.id, sum(l.amount) over (order by l.id) as total,
              case when l.reason = 'starter' then 'creation'
                   when l.reason = 'journey' and l.ref = 2 then 'the Yard'
                   when l.reason = 'journey' and l.ref = 4 then 'the Hall'
                   when l.reason = 'drop' then 'the Warden''s drop'
                   else l.reason end as what
       from coin_ledger l join holders h on h.id = l.to_holder join characters c on c.id = h.character_id
       where c.name = 'New$1') t"
}
# What the bot was told of a stage: the pass if it had one, else the last word.
stage() { first_or_last "stage New$1 $2:" ' passed=true ' "$1"; }
# first_or_last HEAD WORD BODY: of the lines of a body's plays that begin with HEAD the first
# with WORD in it, else the last. (One reader that reads to the end: check-scripts.sh.)
first_or_last() {
  plain "$tmp/$3"-play*.log | awk -v head="$1" -v word="$2" '
    index($0, head) == 1 { last = $0; if (!found && $0 ~ word) { found = 1; hit = $0 } }
    END { if (found) print hit; else if (last != "") print last }'
}
# Its first time in the town: the visit in which it struck its first blow, else the last.
town() { first_or_last "journey New$1: map=town " ' blow_s=[0-9]' "$1"; }
# How often it went at a stage until it had it: the verdicts it heard of it, and one at least
# for a visit to the dungeon that ended with that stage the next to pass.
goes() { # BODY STAGE THE-STAGE-BEFORE
  plain "$tmp/$1"-play*.log | awk -v who="New$1" -v stage="$2" -v before="$3" '
    function settle() { if (!done) goes += (told > owed ? told : owed); told = owed = 0 }
    $1 == "journey" && $2 == who ":" {
      settle()
      has = $0; sub(/.* passed=\[/, ",", has); sub(/\].*/, ",", has)
      owed = (/ map=dungeon / && index(has, "," before ",") && !index(has, "," stage ","))
    }
    $1 == "stage" && $2 == who && $3 == stage ":" && !done {
      for (i = 4; i <= NF; i++) if ($i ~ /^tries=/) told = substr($i, 7) + 0
      if (/ passed=true /) { settle(); done = 1 }
    }
    END { settle(); print goes + 0 }'
}
# What a body's plays say of its build and of being bound (the bot's `build` line), of the
# play in which the Warden fell to it, else of the last.
wore() { first_or_last "build New$1:" ' warden_bound=[tf]' "$1"; }
# What the Yard's master asked of it, and how it turned his blow: the visit in which he yielded.
taught() { first_or_last "lesson New$1:" ' yielded=true ' "$1"; }
# The last time it asked at an altar, if it ever did.
altar() { plain "$tmp/$1"-play*.log | grep "^journey New$1:" | grep -v ' rite=no ' | tail -1 || true; }
# The dungeon's clock as a body was told it: the seconds it began with, and those left when
# the rite was done.
clock() { first_or_last "clock New$1:" ' bound_left=[0-9]' "$1"; }
# The zones of its first play, in order.
visited() { plain "$tmp/$1-play1.log" | sed -n 's/^hub flow: .* zones \(\[.*\]\) login.*/\1/p' | head -1; }
# 1 when some play of its says it asked an altar for the rite and was told that it is done.
asked_for_it() { if [[ "$(plain "$tmp/$1"-play*.log | grep -c "^journey New$1: .* rite=done ")" -ge 1 ]]; then echo 1; else echo 0; fi; }
knock() { # BODY LOG [ZONE]: does the arena (or ZONE) let it in? prints 1, 0 (locked) or what else was said
  if bot "$1" "$2" --zone "${3:-arena}" --secs 2 --behaviour hold; then echo 1
  elif grep -q "locked: pass one of" "$tmp/$1-$2.log"; then echo 0
  else tail -1 "$tmp/$1-$2.log"; fi
}
cost() { [[ -s "$tmp/$1.pid" ]] && kill "$(cat "$tmp/$1.pid")" 2>/dev/null || true; }

# ---- one body's journey ----
# (A bot that ends its session has lost its line, for all the zone knows, and its raid would be
# kept two minutes for it: here the dungeon is new as soon as nobody is in it, START.md 5, "Doors".)
dungeon() { zone "dungeon-$1" dungeon "$2" --requires "$DOOR" --squads --recruits "$RECRUITS" --arrive-at-entry --raid-empty-secs 0; }

play() { # BODY DUNGEON-PORT: until the Warden has fallen to it, TRIES times at most
  # (A second try is a second raid in the same zone: nobody is in it meanwhile, so it is new.)
  # The first of the bodies does not leave when it is bound: it waits by the altar for the end
  # of the dungeon's clock, which takes it to the Town.
  local body=$1 port=$2 n how=journey
  [[ "$body" == "${BODY[0]}" ]] && how=home
  for n in $(seq 1 "$TRIES"); do
    local from=(--zone "dungeon-$body" --secs "$DUNGEON_LIMIT")
    if [[ "$(passed "$body" yard)" == 0 ]]; then
      from=(--zone town --travel-to "dungeon-$body" --travel-after "$TOWN_LIMIT" --secs $((TOWN_LIMIT + DUNGEON_LIMIT)))
    fi
    echo "$n" >"$tmp/$body.tries"
    bot "$body" "play$n" "${from[@]}" --behaviour "$how" --seed $((SEED + n - 1)) || true
    [[ "$(passed "$body" warden)" == 1 ]] && break
  done
  # Felled, and the time ran out on the way to the altar behind him: the town has one too.
  if [[ "$(passed "$body" warden)" == 1 && -z "$(altar "$body")" ]]; then
    enter "$body" play-altar --zone town --secs "$TOWN_LIMIT" --behaviour journey || true
  fi
}

judge_town() {
  local body=$1 l y; l="$(town "$body")"; y="$(stage "$body" yard)"
  local far; far="$(field "$l" from_first)"
  check "$body" "arrives at a first spawn" "" "$([[ -n "$far" && "$far" != - ]] && awk -v d="$far" 'BEGIN { print (d <= 128) ? 1 : 0 }' || echo 0)" "${far:-nowhere} units from one"
  check "$body" "the first blow" "" "$(some "$(field "$l" blow_s)" -)" "$(field "$l" blow_s) s after it came"
  within "$body" "the first blow in time" "$(field "$l" blow_s)" "$MAX_BLOW"
  check "$body" "the first blow on the books (arrival)" "" "$(passed "$body" arrival)" "the hub has $(passed "$body" arrival) row"
  check "$body" "the rack answers" "" "$(some "$(field "$l" practice)" no)" "$(field "$l" practice)"
  check "$body" "the rack's weapon and the open kit" J6 "$(is "$(field "$l" practice) $(field "$l" locked_there)" "done -")" \
    "practice $(field "$l" practice), lent $(field "$l" lent), locked there $(field "$l" locked_there)"
  check "$body" "nothing of the rack left at the hub" J6 \
    "$(is "$(field "$l" practice) $(cat "$tmp/$body.items")" "done $(holds "$body" "string_agg(i.template, ',' order by i.id)" "and i.id <= $(cat "$tmp/$body.last")")")" \
    "it came with $(cat "$tmp/$body.items")"
  # What the Yard is for (START.md 5, "The Sparring Master teaches").
  local t; t="$(taught "$body")"
  check "$body" "the Yard: nobody strikes first" "" "$(is "$(field "$t" struck_first)" 0)" "$(field "$t" struck_first) blows before he had a pupil"
  check "$body" "the Yard: a blow landed, one turned, a skill used" "" "$(is "$(field "$t" rounds)" "strike,turn,skill")" "he asked for $(field "$t" rounds)"
  check "$body" "the Yard: his blow is turned" "" "$([[ "$(field "$t" turned)" =~ ^(blocked|parried|left)$ ]] && echo 1 || echo 0)" "$(field "$t" turned)"
  check "$body" "the Yard: a master beaten" "" "$(passed "$body" yard)" "told: $(field "$y" secs) s, $(field "$y" tries) tries, why $(field "$y" why)"
  within "$body" "the Yard in time" "$(field "$y" at)" "$MAX_YARD"
  check "$body" "the Yard opens the second move" "" "$(is "$(field "$y" opened)" second)" "the next reading opened $(field "$y" opened)"
  check "$body" "the Yard says what it opened" "" "$([[ "$(field "$y" unlocked)" == second:?* ]] && echo 1 || echo 0)" "$(field "$y" unlocked)"
  check "$body" "the Yard pays $YARD silver, once" "" "$(is "$(paid "$body" 2)" "$YARD")" "$(paid "$body" 2) silver"
  check "$body" "travels from the town to the dungeon" "" "$(is "$(visited "$body" | sed 's/", "/ /g' | awk '{ print $1 " " $2 }' | tr -d '[]"')" "town:town dungeon-$body:dungeon")" "$(visited "$body")"
}

judge_dungeon() {
  local body=$1 s key; local names=("gate|the Gate" "hall|the Hall" "antechamber|the Antechamber" "warden|the Warden")
  for s in "${names[@]}"; do
    key="${s%|*}"; s="${s#*|}"
    local t; t="$(stage "$body" "$key")"
    check "$body" "$s" "" "$(passed "$body" "$key")" "$(field "$t" secs) s of fight, $(field "$t" tries) verdicts, why $(field "$t" why)"
    check "$body" "$s tells whose work it was" "" "$(some "$(field "$t" own)" -)" "own $(field "$t" own) per mille, last blow $(field "$t" last_blow)"
  done
  # The Antechamber's lesson is the shrine (START.md 5, 2026-12-25): its venom stays until it is
  # washed off, everybody has some when the fight is won, and the verdict waits for the wash.
  check "$body" "the Antechamber's pass had the wash" "" "$(is "$(field "$(stage "$body" antechamber)" wash)" done)" "wash $(field "$(stage "$body" antechamber)" wash)"
  local g h; g="$(stage "$body" gate)"; h="$(stage "$body" hall)"
  check "$body" "the Gate opens the Weapon skill" "" "$([[ "$(field "$g" unlocked)" == spell:* && "$(field "$g" opened)" == spell ]] && echo 1 || echo 0)" "opened $(field "$g" opened), said $(field "$g" unlocked)"
  check "$body" "the Hall pays $HALL silver, once" "" "$(is "$(paid "$body" 4)" "$HALL")" "$(paid "$body" 4) silver"
  # (A refill, up to three, ECONOMY.md 12.1: a body that came with the starter's three and
  # used none is given none. Until 2026-12-24 it was three more, to the stack's five. And a
  # run pays a bandage, 12.2, 2026-12-25: the Warden drops one at every kill to each one he
  # pays, up to the five one carries.)
  local falls; falls="$(ledger "$body" "count(*)" "and l.reason = 'drop'")"
  check "$body" "the Hall leaves the kits at three, and the Warden's fall adds one a kill" "" "$(is "$(holds "$body" "coalesce(sum(i.quantity), 0)" "and i.template = 'kit'")" "$((3 + falls > 5 ? 5 : 3 + falls))")" \
    "$(holds "$body" "coalesce(sum(i.quantity), 0)" "and i.template = 'kit'") kits after $falls kills"
  # The whole journey's coin: every kill of the Warden paid this body his whole drop, no
  # payment was above the scale's two silver, and the purse is the sum (7 after one kill;
  # a body that needed a second dungeon and felled him twice has his drop twice).
  local kills drops most
  kills="$(ledger "$body" "count(*)" "and l.reason = 'drop'")"; drops="$(ledger "$body" "coalesce(sum(l.amount), 0)" "and l.reason = 'drop'")"
  most="$(ledger "$body" "coalesce(max(l.amount), 0)")"
  check "$body" "the Warden drops $DROP silver a kill, all this body's" "" "$([[ "$kills" -ge 1 && "$drops" == $((DROP * kills)) ]] && echo 1 || echo 0)" "$drops silver of $kills kills"
  check "$body" "no payment above $MOST silver" "" "$([[ "$most" -ge 1 && "$most" -le "$MOST" ]] && echo 1 || echo 0)" "the largest was $most"
  check "$body" "the journey's purse: $((PURSE + YARD + HALL + DROP)) silver after one kill" "" "$(is "$(coin "$body")" "$((PURSE + YARD + HALL + DROP * kills))")" \
    "$(coin "$body") silver: $(purse_by_stage "$body")"
  # A person who needs a stage three times does not enjoy it: a failure with its number.
  local many="" said="" before=arrival m n
  for m in yard gate hall antechamber warden; do
    n="$(goes "$body" "$m" "$before")"; before="$m"
    said+="${said:+, }$m $n"; [[ "$n" -le "$MAX_GOES" ]] || many+=" $m"
  done
  check "$body" "no stage took more than $MAX_GOES goes" "" "$(is "$many" "")" "$said"
  # Nothing but the player's own act binds (START.md 3.2): not the Warden's fall, in the
  # reading that first has it; not a word nobody asked for; not a row on the books beside it.
  local u; u="$(wore "$body")"
  check "$body" "the Warden's fall binds nobody" "" "$(is "$(field "$u" warden_bound)" false)" "bound with it: $(field "$u" warden_bound)"
  check "$body" "nobody is bound who did not ask" "" \
    "$(is "$(plain "$tmp/$body"-play*.log | grep -c "^build New$body: .* bound_unasked=true ") $(passed "$body" rite)" "0 $(asked_for_it "$body")")" \
    "$(passed "$body" rite) rite on the books, $(asked_for_it "$body") asked for and told"
  local w; w="$(altar "$body")"
  check "$body" "the altar is reached and answers" "" "$(some "$(field "$w" rite)" no)" "in the $(field "$w" map): $(field "$w" rite)"
  check "$body" "the card is ready" J5 "$(is "$(field "$w" ready)" true)" "ready $(field "$w" ready)"
  check "$body" "the bind, told and on the books" J5 "$(is "$(field "$w" rite) $(field "$w" bound) $(passed "$body" rite)" "done true 1")" \
    "rite $(field "$w" rite), bound $(field "$w" bound), $(passed "$body" rite) row"
  check "$body" "the Signature woke" J5 "$(is "$(field "$w" form)" "$(q "select essence_form from characters where name = 'New$body'")")" "$(field "$w" form)"
  # Three minutes after the Warden (START.md 5, "Doors"): time enough to be bound behind him;
  # who is still there at their end is taken to the Town, and has asked for nothing.
  local c; c="$(clock "$body")"
  check "$body" "the Warden's fall starts the clock of three minutes" "" "$(is "$(field "$c" closes_in)" 180)" "$(field "$c" closes_in) s"
  check "$body" "bound behind the Warden, before its end" "" "$(some "$(field "$c" bound_left)" -)" "with $(field "$c" bound_left) s left"
  if [[ "$body" == "${BODY[0]}" ]]; then
    local home; home="$(plain "$tmp/$body"-play*.log | sed -n 's/^hub flow: .* zones \(\[.*\]\) login.*/\1/p' | tail -1)"
    check "$body" "at its end it is in the Town, and never asked" "" "$([[ "$home" == *"\"dungeon-$body:dungeon\", \"town:town\"]" ]] && echo 1 || echo 0)" "${home:-nowhere}"
  fi
  # And the next raid finds a new dungeon: every chest guarded, every door shut.
  local doors=""
  enter "$body" new --zone "dungeon-$body" --secs 3 --behaviour hold && doors="$(plain "$tmp/$body-new.log" | sed -n "s/^doors New$body: //p")"
  check "$body" "the dungeon is new for the next raid" "" "$([[ "$doors" =~ ^0(,0)+$ ]] && echo 1 || echo 0)" "its doors and chests: ${doors:-nothing}"
  local r; r="$(stage "$body" rite)"
  check "$body" "the rite says what it opened" J5 "$([[ "$(field "$r" unlocked)" == *signature:* && "$(field "$r" unlocked)" == *arena:* ]] && echo 1 || echo 0)" "$(field "$r" unlocked)"
  within "$body" "the Warden in time" "$(field "$(stage "$body" warden)" secs)" "$MAX_WARDEN"
}

journey() { # BODY DUNGEON-PORT
  local body=$1 port=$2 before after u
  : >"$tmp/$body.steps"
  dungeon "$body" "$port" || { check "$body" "its dungeon comes up" "" 0 "it did not"; closed "$body"; return; }
  if ! bot "$body" made --register --zone town --secs 0; then
    check "$body" "creation" "" 0 "$(tail -1 "$tmp/$body-made.log")"; closed "$body"; return
  fi
  check "$body" "creation, of the body" "" "$(is "$(q "select count(*) from characters where name = 'New$body'")" 1)" "made"
  local kit; kit="$(holds "$body" "string_agg(i.template || case when i.quantity > 1 then ' x' || i.quantity else '' end, ', ' order by i.id)" "")"
  holds "$body" "string_agg(i.template, ',' order by i.id)" "" >"$tmp/$body.items"
  holds "$body" "coalesce(max(i.id), 0)" "" >"$tmp/$body.last"
  check "$body" "the starter kit: a weapon in hand, 3 kits, no coin" "" \
    "$(is "$(q "select count(*) from worn w join characters c on c.id = w.character_id where c.name = 'New$body' and w.slot = 'weapon'") $(holds "$body" "coalesce(sum(i.quantity), 0)" "and i.template = 'kit'") $(coin "$body")" "1 3 $PURSE")" "$kit; $(coin "$body") silver"
  check "$body" "no coin for making a character" "" "$(is "$(ledger "$body" "count(*)")" 0)" "$(ledger "$body" "count(*)") payments on its ledger before it has played"
  before="$(knock "$body" arena-before)"
  check "$body" "the arena is shut to a newcomer" "" "$(is "$before" 0)" "asks for $REQUIRES${before:+: $before}"
  before="$(knock "$body" dungeon-before "dungeon-$body")"
  check "$body" "the dungeon is shut to a newcomer" "" "$(is "$before" 0)" "asks for $DOOR${before:+: $before}"
  play "$body" "$port"
  judge_town "$body"
  judge_dungeon "$body"
  after="$(knock "$body" arena-after)"
  check "$body" "the arena opens" "" "$(is "$after" 1)" "asks for $REQUIRES${after:+: $after}"
  check "$body" "the arena asks for the rite alone" J5 "$(is "$REQUIRES $after" "rite 1")" "asks for $REQUIRES"
  # And commit: once bound it asks for the tester's changes and is given none of them.
  local was; was="$(build_of "$body")"
  enter "$body" commit --zone town --secs 60 --behaviour test || true
  u="$(plain "$tmp/$body-commit.log" | grep "^build New$body:" | tail -1 || true)"
  check "$body" "the rite was for good: no change is taken" J5 \
    "$([[ "$(field "$u" changed)" == - && "$(field "$u" not_changed)" == point:* && "$(build_of "$body")" == "$was" ]] && echo 1 || echo 0)" \
    "changed $(field "$u" changed), told $(field "$u" not_changed), on the books $(build_of "$body")"
  closed "$body"
}

# ---- somebody else in a dungeon ----
# stands_at BODY STAGE: the stage is on its books, as if it had been passed.
stands_at() { q "insert into trials (character_id, trial, zone, secs) select id, '$2', 'gate', 0 from characters where name = 'New$1' on conflict do nothing"; }
# made BODY AS-BODY BOOK: a new character of a body, the Yard behind it (what follows is the dungeon's).
made() {
  if ! bot "$1" made --body "$2" --register --zone town --secs 0; then
    check "$3" "creation" "" 0 "$(tail -1 "$tmp/$1-made.log")"; return 1
  fi
  stands_at "$1" yard
}
# enter BODY LOG ARGS...: play, once the zone lets it in: its squad may still be in the fight
# it left, and nobody comes back into one.
enter() {
  local body=$1 log=$2 _; shift 2
  for _ in $(seq 1 30); do
    bot "$body" "$log" "$@" && return 0
    grep -qF "$NOT_OVER" "$tmp/$body-$log.log" || return 1
    sleep 3
  done
  return 1
}
raid() { plain "$tmp/$1-$2.log" | grep '^raid ' | tail -1 || true; } # BODY LOG: what the bot says of a raid
among() { if [[ ",$(tr -d '[]' <<<"$2")," == *",$1"[,:]* ]]; then echo 1; else echo 0; fi; } # WORD LIST

# ---- somebody in a hurry ----
# START.md 5, "Doors" (the owner, 2026-12-24: "the dungeon can be dashed through to the
# warden"): a character runs past every creature for the last room, with the Yard behind it
# and again with the Gate behind it. With the Yard behind it the first door is as far as it
# gets (its key lies in the chest the Gate's man guards, and its squad holds the line for it)
# and nothing is on the hub's books. With the Gate behind it the Hall is its own stage: its
# squad wins the Gate's room again and it may go on as anybody may, room by room; it does not
# stand before the Warden in its minute, and nothing of his is on the books.
dasher() { # DUNGEON-PORT
  local body=dasher at r trials secs
  : >"$tmp/$body.steps"; echo 1 >"$tmp/$body.tries"
  dungeon "$body" "$1" || { check "$body" "its dungeon comes up" "" 0 "it did not"; closed "$body"; return; }
  made "$body" soldier "$body" || { closed "$body"; return; }
  for at in yard gate; do
    stands_at "$body" "$at"
    trials="$(passes "$body")"
    # (With the Yard behind it its squad holds for thirty seconds and then wins the Gate without
    # it, in half a minute more: it is gone before that, having stood at the door long enough.)
    secs=60; [[ "$at" == yard ]] && secs=40
    enter "$body" "after-$at" --zone "dungeon-$body" --secs "$secs" --behaviour dash --seed "$SEED" || true
    r="$(raid "$body" "after-$at")"
    if [[ "$at" == yard ]]; then
      check "$body" "with the yard behind it, the first door stops it" "" "$(is "$(field "$r" cleared)" "[]")" "cleared $(field "$r" cleared)"
      check "$body" "and nothing on the books" "" "$(is "$(passes "$body")" "$trials")" "$(passes "$body")"
    else
      check "$body" "with the gate behind it, it does not come to the Warden" "" "$(is "$(among warden "$(field "$r" cleared)")" 0)" "cleared $(field "$r" cleared)"
      check "$body" "and nothing of the Warden's on the books" "" "$(is "$(passed "$body" warden)" 0)" "$(passes "$body")"
    fi
  done
  check "$body" "no Essence" "" "$(is "$(q "select coalesce(essence_form, 'none') from characters where name = 'New$body'")" "none")" "$(coin "$body") silver"
  closed "$body"
}

# ---- somebody who runs from the fight ----
# COMPANIONS.md 9.4 (a new player, 2026-12-25: "the Warden fought on in a room I could not
# enter"): one who has begun the Gate's fight runs on to the door of the Hall, which is shut
# (START.md 5, "Doors": its key lies in the chest he guards), and waits there with its back
# to it. The Shield-bearer comes after it as far as his room goes and turns (a shove or a
# lunge may put him a step out of it); neither he nor one of the squad is seen beyond the
# door. Then it goes back past him to the stairs it came in by, and that door takes it to
# the town, with no list.
runner() { # DUNGEON-PORT
  local body=runner l zones
  : >"$tmp/$body.steps"; echo 1 >"$tmp/$body.tries"
  dungeon "$body" "$1" || { check "$body" "its dungeon comes up" "" 0 "it did not"; closed "$body"; return; }
  made "$body" soldier "$body" || { closed "$body"; return; }
  enter "$body" line --zone "dungeon-$body" --secs 120 --behaviour lure --seed "$SEED" || true
  l="$(plain "$tmp/$body-line.log" | grep '^lure ' | head -1 || true)"
  check "$body" "runs to the Hall's door and waits there" "" "$(awk -v s="$(field "$l" stood)" 'BEGIN { print (s > 5) ? 1 : 0 }')" "for $(field "$l" stood) s"
  check "$body" "the Shield-bearer comes after it" "" "$(awk -v n="$(field "$l" came)" 'BEGIN { print (n > 60) ? 1 : 0 }')" "$(field "$l" came) units from his post"
  check "$body" "and turns where his room ends" "" "$(awk -v n="$(field "$l" out)" 'BEGIN { print (n != "" && n <= 64) ? 1 : 0 }')" "$(field "$l" out) units out of it"
  check "$body" "nobody of the fight is past the door" "" "$(awk -v n="$(field "$l" over)" 'BEGIN { print (n != "" && n <= 1.5) ? 1 : 0 }')" "$(field "$l" over) units past it"
  zones="$(plain "$tmp/$body-line.log" | sed -n 's/^hub flow: .* zones \(\[.*\]\) login.*/\1/p' | head -1)"
  check "$body" "the stairs take it to the town" "" "$([[ "$zones" == '["dungeon-runner:dungeon", "town:town"]' ]] && echo 1 || echo 0)" "${zones:-nowhere}"
  closed "$body"
}

# ---- two who must not pass ----
# START.md 5: a step is not cleared for somebody who does nothing. One walks into the Gate's
# fight and stands there; one stands there and drinks its kits (until 2026-12-24 two kits
# made a tank of it). Somebody else fights beside it, and wins: the Gate is his, and
# not the other's, who is told why. (A squad alone with a commander who stands in its way loses
# that fight for minutes on end, which says nothing of whose it is.)
# (Offline the same is measured for four manners and all the rooms: gm-ai dungeon.rs.)
bystander() { # stands | sips, DUNGEON-PORT
  local body=$1 friend="with$1" why kits
  : >"$tmp/$body.steps"; echo 1 >"$tmp/$body.tries"
  dungeon "$body" "$2" || { check "$body" "its dungeon comes up" "" 0 "it did not"; closed "$body"; return; }
  made "$friend" soldier "$body" && made "$body" soldier "$body" || { closed "$body"; return; }
  # (It leaves when it is judged. One that is to drink has to be hurt first: the other comes
  # six seconds after it, as somebody who happens by.)
  { [[ "$body" == stands ]] || sleep 6
    enter "$friend" gate --zone "dungeon-$body" --secs "$BYSTANDER_LIMIT" --behaviour first --seed "$SEED" --invite "New$body"; } &
  enter "$body" gate --zone "dungeon-$body" --secs "$BYSTANDER_LIMIT" --behaviour "$body" --seed "$SEED" --sociable || true
  wait "$!" || true
  check "$body" "the Gate's fight is won beside it" "" "$(among gate "$(field "$(raid "$body" gate)" cleared)")" "cleared $(field "$(raid "$body" gate)" cleared)"
  check "$body" "who fought beside it has the Gate" "" "$(passed "$friend" gate)" "on the books: $(passes "$friend")"
  check "$body" "the Gate is not its" "" "$(is "$(passes "$body")" yard)" "on the books: $(passes "$body")"
  why="$(plain "$tmp/$body-gate.log" | sed -n 's/.* trial=gate passed=false .* detail=\(.*\)$/\1/p' | sed -n 1p)"
  check "$body" "it is told why" "" "$(some "$why" "")" "${why:-nothing}"
  check "$body" "it is paid nothing" "" "$(is "$(coin "$body")" 0)" "$(coin "$body") silver"
  if [[ "$body" == sips ]]; then
    # (Not by what is left: who gets up at the door has what it drank again, START.md 5.)
    local drank owed
    drank="$(q "select coalesce(sum(m.ref), 0) from item_moves m join holders h on h.id = m.from_holder join characters c on c.id = h.character_id where c.name = 'Newsips' and m.reason = 'consume'")"
    owed="$(q "select h.bandages_used from holders h join characters c on c.id = h.character_id where c.name = 'Newsips' and h.kind = 'character'")"
    kits="$(holds sips "coalesce(sum(i.quantity), 0)" "and i.template = 'kit'")"
    check "$body" "it did drink" "" "$([[ "$drank" -ge 1 ]] && echo 1 || echo 0)" "$drank drunk"
    check "$body" "its bandages are what it came with, less what it drank, with what the door gave back" "" "$(is "$((kits + owed))" 3)" "$kits carried, $owed drunk and not given back"
  fi
  closed "$body"
}

# ---- test, then commit ----
# START.md 3.1: until the rite a character changes its points, its element and its style as
# often as it likes, and what it changed is what it is: for the zone, on the hub's books, and
# when it comes back.
build_of() { # BODY: the build on the hub's books, in the bot's word for one (`tester::word_of`)
  q "select (build->>'mode') || '/' || concat_ws('.', a->>'str_', a->>'agi', a->>'con', a->>'int', a->>'spr') || '/' || (build->>'aspects')
     from (select build, build->'attributes' as a from characters where name = 'New$1') c"
}
tester() {
  local body=tester first now l back i part=(style points element) same=""
  : >"$tmp/$body.steps"; echo 0 >"$tmp/$body.tries"
  if ! bot "$body" made --body thief --register --zone town --secs 0; then
    check "$body" "creation" "" 0 "$(tail -1 "$tmp/$body-made.log")"; closed "$body"; return
  fi
  first="$(build_of "$body")"
  bot "$body" play1 --zone town --secs "$TOWN_LIMIT" --behaviour test --seed "$SEED" || true
  l="$(wore "$body")"; now="$(build_of "$body")"
  check "$body" "changes a point, its element and its style" "" "$(is "$(field "$l" changed)" point,element,style)" "changed $(field "$l" changed), not $(field "$l" not_changed)"
  for i in 0 1 2; do
    [[ "$(cut -d/ -f$((i + 1)) <<<"$first")" != "$(cut -d/ -f$((i + 1)) <<<"$now")" ]] || same+=" ${part[$i]}"
  done
  check "$body" "each of the three is another on the books" "" "$(is "$same" "")" "$first, then $now${same:+; the same:$same}"
  check "$body" "the books have what it wore when it left" "" "$(is "$(field "$l" left_as)" "$now")" "it wore $(field "$l" left_as)"
  check "$body" "the Yard is passed in the new build" "" "$(passed "$body" yard)" "after $(field "$(stage "$body" yard)" secs) s of fight"
  enter "$body" back --zone town --secs 20 --behaviour journey || true
  back="$(plain "$tmp/$body-back.log" | grep "^build New$body:" | tail -1 || true)"
  check "$body" "it comes back as it left" "" "$(is "$(field "$back" came_as)" "$now")" "it came as $(field "$back" came_as)"
  check "$body" "it is not bound by trying" "" "$(is "$(passed "$body" rite)" 0)" "$(passed "$body" rite) rite"
  # The Warden's fall opens the altar and not the arena: with every fight behind it and no rite.
  for i in gate hall antechamber warden; do stands_at "$body" "$i"; done
  i="$(knock "$body" arena-unbound)"
  check "$body" "with the Warden behind it and no rite the arena is shut" J5 "$(is "$i" 0)" "asks for $REQUIRES: $i"
  closed "$body"
}

# ---- two people in one dungeon ----
# Two new characters in ONE dungeon, one a stage ahead of the other (START.md 5, "Doors"):
# they raid as strangers who met, a party, a lent squad each. Nothing stands up for the one
# behind: the Gate is fought once, by both, and a room he misses he makes up in another raid,
# in the same zone: it is made new when both have left it.
pair() { # DUNGEON-PORT
  local book=pair who n s back pids
  : >"$tmp/$book.steps"
  dungeon "$book" "$1" || { check "$book" "their dungeon comes up" "" 0 "it did not"; closed "$book"; return; }
  made ahead soldier "$book" && made behind huntress "$book" || { closed "$book"; return; }
  enter ahead gate --zone "dungeon-$book" --secs 180 --behaviour first --seed "$SEED" || true
  check "$book" "one has passed the Gate, the other the Yard" "" "$(is "$(passes ahead); $(passes behind)" "yard,gate; yard")" "$(passes ahead); $(passes behind)"
  both() { # LOG ARGS...: both at once
    local log=$1; shift
    enter ahead "$log" --zone "dungeon-$book" --seed "$SEED" --invite Newbehind "$@" & pids=("$!")
    enter behind "$log" --zone "dungeon-$book" --seed $((SEED + 1)) --sociable "$@" & pids+=("$!")
    for who in "${pids[@]}"; do wait "$who" || true; done
  }
  for n in $(seq 1 "$TRIES"); do
    echo "$n" >"$tmp/$book.tries"
    both "play$n" --secs "$DUNGEON_LIMIT" --behaviour journey
    [[ "$(passed ahead warden)$(passed behind warden)" == 11 ]] && break
  done
  check "$book" "the two are one party" "" "$([[ "$(plain "$tmp"/behind-play*.log | grep -c ' party name=Newbehind party=.*Newahead')" -ge 1 ]] && echo 1 || echo 0)" "as the zone told the one behind"
  back="$(plain "$tmp"/behind-*.log "$tmp"/ahead-*.log | sed -n 's/.* called_back=\[\([^]]*\)\].*/\1/p' | paste -sd, - | tr -d ,)"
  check "$book" "nothing stood up for either of them" "" "$(is "$back" "")" "called back: ${back:-nothing}"
  for who in ahead behind; do
    for s in "gate|the Gate" "hall|the Hall" "antechamber|the Antechamber" "warden|the Warden"; do
      check "$book" "the one $who has ${s#*|}" "" "$(passed "$who" "${s%|*}")" "$(passes "$who")"
    done
    check "$book" "the one $who is paid for the Hall once" "" "$(is "$(paid "$who" 4)" "$HALL")" "$(paid "$who" 4) silver"
  done
  closed "$book"
}
# The stages a body has passed, in the order they were written; the questions' answers, rows of
# the same table, are left out (2026-12-31: "yard,gate; yard" held only while no answer came first).
passes() { q "select coalesce(string_agg(t.trial, ',' order by t.passed_at, t.trial), 'none') from trials t join characters c on c.id = t.character_id where c.name = 'New$1' and t.trial not in (${QUESTIONS:-''})"; }
# Passes on the books that came before one of the fought stages ahead of them, of anybody.
out_of_turn() {
  q "with stage (trial, n) as (values ('yard', 1), ('gate', 2), ('hall', 3), ('antechamber', 4), ('warden', 5), ('rite', 6))
     select coalesce(string_agg(c.name || ': ' || t.trial || ' before ' || e.trial, ', '), '') from trials t
     join stage s on s.trial = t.trial join stage e on e.n < s.n join characters c on c.id = t.character_id
     where not exists (select 1 from trials b where b.character_id = t.character_id and b.trial = e.trial and b.passed_at <= t.passed_at)"
}

# ---- the stack ----
"$BIN/gm-hub" --database-url "$GM_TEST_DATABASE_URL" --wipe --listen "127.0.0.1:$PORT" \
  --cert-out "$tmp/hub.der" --key "$tmp/hub.key" --zone-secret "$tmp" --models-dir "$tmp/models" \
  --start-zone town --auth-per-minute 100000 --accounts-per-day 100000 >"$tmp/hub.log" 2>&1 &
echo $! >>"$tmp/pids"
wait_for "the hub" "$tmp/hub.der"
zone town town $((PORT + 1)) --hz 20
zone arena arena $((PORT + 2)) --requires "$REQUIRES"

plays=()
for i in "${!BODY[@]}"; do
  # (A step's own failure is written in its book; nothing else ends a body's journey.)
  (set +e; journey "${BODY[$i]}" $((PORT + 3 + i))) &
  plays+=("$!")
done
next=$((PORT + 3 + ${#BODY[@]}))
for case in $CASES; do
  case "$case" in
    dasher | runner | pair) (set +e; "$case" "$next") & ;;
    stands | sips) (set +e; bystander "$case" "$next") & ;;
    tester) (set +e; tester) & ;;
  esac
  plays+=("$!"); next=$((next + 1))
done
for p in "${plays[@]}"; do wait "$p" || true; done

# ---- what came of it ----
for body in "${BODY[@]}" $CASES; do
  # A book nobody wrote, or that ends before its last step, is a failure and not a silence.
  [[ -f "$tmp/$body.steps" ]] || : >"$tmp/$body.steps"
  ended="$(grep -c '^END' "$tmp/$body.steps" || true)"; steps="$(grep -vc '^END' "$tmp/$body.steps" || true)"
  sed -i '/^END/d' "$tmp/$body.steps"
  if [[ "$steps" == 0 ]]; then check "$body" "it wrote its steps" "" 0 "not one"
  elif [[ "$ended" == 0 ]]; then check "$body" "it came to the end of its steps" "" 0 "it stopped after: $(tail -1 "$tmp/$body.steps" | cut -f2)"; fi
  echo; echo "== $body ($(cat "$tmp/$body.tries" 2>/dev/null || echo 0) of $TRIES tries at the dungeon) =="
  while IFS=$'\t' read -r how step detail; do printf '%-8s %-52s %s\n' "$how" "$step" "$detail"; done <"$tmp/$body.steps"
  first="$(awk -F'\t' '$1 == "FAIL" { print $2; exit }' "$tmp/$body.steps")"
  if [[ -n "$first" ]]; then
    status=1; echo "BROKE at: $first"
    plain "$tmp/$body"-play*.log 2>/dev/null | grep "^journey New$body:" | tail -2 || true
  fi
done
echo
printf '%-10s %-12s %7s %7s %6s %6s %-10s %-10s %s\n' body stage "fight s" "at s" own last opened paid verdicts
for body in "${BODY[@]}"; do
  for s in arrival yard gate hall antechamber warden rite; do
    l="$(stage "$body" "$s")"
    [[ -n "$l" ]] || { printf '%-10s %-12s %7s\n' "$body" "$s" "-"; continue; }
    pay="$(field "$l" coin)"; [[ "$pay" == - ]] || pay="${pay}s+$(field "$l" kits)k"
    printf '%-10s %-12s %7s %7s %6s %6s %-10s %-10s %s\n' "$body" "$s" "$(field "$l" secs)" "$(field "$l" at)" \
      "$(field "$l" own)" "$(field "$l" last_blow)" "$(field "$l" opened)" "$pay" "$(field "$l" tries)"
  done
done
echo; echo "the purse after each payment (silver, the hub's ledger):"
for body in "${BODY[@]}"; do printf '%-10s %s\n' "$body" "$(purse_by_stage "$body")"; done
early="$(out_of_turn)"
echo
if [[ -z "$early" ]]; then echo "OK: every pass on the books came in its turn"; else status=1; echo "FAIL: passes before their turn: $early"; fi
audit="$("$BIN/gm-hub" --database-url "$GM_TEST_DATABASE_URL" --audit 2>/dev/null | tail -1 || true)"
echo; echo "${audit:-no audit}"
if [[ "$audit" == *" unsound=0 "* ]]; then echo "OK: the hub's books are sound"; else echo "FAIL: the hub's books are not sound"; status=1; fi
count() { cat "$tmp"/*.steps | grep -c "^$1" || true; }
echo "steps: $(count OK) ok, $(count FAIL) failed, $(count LATE) late under load, $(count SKIPPED) skipped (waiting for: ${WAITS:-nothing}); $(($(date +%s) - started)) s"
exit $status
