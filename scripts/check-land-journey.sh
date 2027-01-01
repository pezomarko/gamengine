#!/usr/bin/env bash
# The journey's gate on land (docs/WORLD.md 16, "The journey on land"): the start phase from
# creation to the Rite played headless by a bot as a newcomer plays it, one fresh character
# (the Soldier), over the real protocol, on the journey's stack (scripts/dev/land-stack.sh
# start --journey: the first build served as the Town, the Dungeon and the Arena beside it),
# fresh in a directory of this run's own. In the valley: the first blow, the rack, the Yard's
# master, the Dungeon Road to the Dungeon's door; in the Dungeon as today; and back out, at the
# Dungeon's door; the valley's lent squad, none before the Rite and three at the door after it
# (docs/COMPANIONS.md 3.4). Every step is judged as scripts/check-journey.sh judges the Town's (the
# hub's books, and what the zone told the bot), and the first one that broke is named.
# The Town's gate is not changed by this one.
#
#   scripts/check-land-journey.sh
#   PORT=26440 KEEP=DIR scripts/check-land-journey.sh
#
# Environment: PORT (the first of the twenty ports the stack takes, its Postgres on PORT+19;
# default: drawn), BODY (soldier), SEED (1), LAND_LIMIT (600: the most the valley may take,
# from the arrival to the door: from the Gateway in the monastery's wall the way is 873 m by a
# bot's grid, 1.3 km from the heart until 2026-12-31, where the Town's was 88 m, so the Town's
# 300 s of budgets.toml is not this one's), DUNGEON_LIMIT and TRIES (budgets.toml [journey]),
# KEEP=DIR (the logs kept there), SKIP_BUILD=1.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export LC_NUMERIC=C
# shellcheck source=scripts/ports.sh
. scripts/ports.sh
[[ -n "${PORT:-}" ]] || draw_ports PORT 20
BODY="${BODY:-soldier}"; SEED="${SEED:-1}"; WHO="New$BODY"
budget() { awk -v key="$1" '/^\[/{s=$1} s=="[journey]" && $1==key {print $3; exit}' budgets.toml; }
MAX_BLOW="$(budget max_first_blow_s)"; MAX_YARD="$(budget max_yard_s)"; MAX_GOES="$(budget max_goes)"
LAND_LIMIT="${LAND_LIMIT:-600}"; DUNGEON_LIMIT="${DUNGEON_LIMIT:-$(budget dungeon_limit_s)}"
TRIES="${TRIES:-$(budget dungeon_tries)}"
# The coin at the owner's scale (scripts/check-journey.sh): the Yard 1, the Hall 2, the Warden 2.
YARD=1; HALL=2; DROP=2
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-hub -p gm-server -p gm-bot -p gm-tools --locked -q
fi
tmp="$(mktemp -d)"
export GM_PLAY_DIR="$tmp/stack" GM_PLAY_PORT="$PORT" GM_PLAY_PG=$((PORT + 19))
unset GM_LAND_ZONE
STACK=scripts/dev/land-stack.sh
LOGS="$tmp/out"; mkdir -p "$LOGS"
finish() {
  "$STACK" stop >"$LOGS/stop.log" 2>&1 || true
  cp -r "$GM_PLAY_DIR/log" "$LOGS/stack-log" 2>/dev/null || true
  if [[ -n "${KEEP:-}" ]]; then mkdir -p "$KEEP"; cp -r "$LOGS"/. "$KEEP"/; fi
  rm -rf "$tmp"
}
trap finish EXIT
started="$(date +%s)"
load_before="$(cut -d' ' -f1-3 /proc/loadavg)"
"$STACK" start --journey --fresh --people 0 >"$LOGS/start.log" 2>&1 \
  || { cat "$LOGS/start.log"; echo "FAIL: the journey's stack did not start"; exit 1; }
# Which land the gate runs on, in its first lines (TB-260): the stack builds its own land again
# when it is not its pin's, and says so.
grep -E '^land-stack: (land |the land in )' "$LOGS/start.log" | sed 's/^land-stack: /land-journey: /' || true

plain() { sed 's/\x1b\[[0-9;]*m//g' "$@"; }
field() { echo "$1" | sed -n "s/.*[ :]$2=\([^ ]*\).*/\1/p"; }
# (A query that fails is written down and answers "?", so that every step after it fails in
# the table and the run still ends on it, rather than on `set -e` with no table: review RV8.)
q() {
  "$STACK" play -- psql -Atqc "$1" 2>>"$LOGS/psql.log" \
    || { echo "${1:0:80}: $(tail -1 "$LOGS/psql.log")" >>"$tmp/psql-failed"; echo "?"; }
}
# A newcomer's own account, as check-journey.sh's (a bots' account is made a preset, with no
# starter kit), through the stack's hub, on the stack's land.
BIN=target/release
bot() { # LOG GM-BOT-ARGS...
  local log=$1; shift
  "$BIN/gm-bot" --hub "127.0.0.1:$PORT" --hub-cert "$GM_PLAY_DIR/hub.der" --maps-dir assets/maps/built \
    --land "$(cat "$GM_PLAY_DIR/land")" --user "$BODY@journey.test" --password newcomer-password \
    --register --character "$WHO" --body "$BODY" --zone "" "$@" >"$LOGS/$log.log" 2>&1
}
passed() { q "select count(*) from trials t join characters c on c.id = t.character_id where c.name = '$WHO' and t.trial = '$1'"; }
passes() { q "select coalesce(string_agg(t.trial, ',' order by t.passed_at, t.trial), 'none') from trials t join characters c on c.id = t.character_id where c.name = '$WHO'"; }
holds() { q "select $1 from items i join holders h on h.id = i.holder_id join characters c on c.id = h.character_id where h.kind = 'character' and c.name = '$WHO' ${2:-}"; }
coin() { q "select h.coin from holders h join characters c on c.id = h.character_id where h.kind = 'character' and c.name = '$WHO'"; }
paid() { q "select coalesce(sum(l.amount), 0) from coin_ledger l join holders h on h.id = l.to_holder join characters c on c.id = h.character_id where c.name = '$WHO' and l.reason = '$1'${2:+ and l.ref = $2}"; }

# ---- the book of steps ----
: >"$tmp/steps"
check() { # STEP OK DETAIL
  local how=FAIL; [[ "$2" == 1 ]] && how=OK
  printf '%s\t%s\t%s\n' "$how" "$1" "$3" >>"$tmp/steps"
}
is() { if [[ "$1" == "$2" ]]; then echo 1; else echo 0; fi; }
some() { if [[ -n "$1" && "$1" != "$2" ]]; then echo 1; else echo 0; fi; }
within() { # STEP SECONDS MOST
  if [[ -n "$2" && "$2" != - ]] && awk -v a="$2" -v b="$3" 'BEGIN { exit !(a <= b) }'; then check "$1" 1 "$2 s within $3"
  else check "$1" 0 "${2:-nothing} s, over $3 (load $(cut -d' ' -f1 /proc/loadavg) on $(nproc) cores)"; fi
}
# What the plays said, by zone: the visit to a map (`town`, `dungeon`) in which WORD was said of
# a head's line, else the last such line.
said() { # HEAD WORD
  plain "$LOGS"/play*.log | awk -v head="$1" -v word="$2" '
    index($0, head) == 1 { last = $0; if (!found && $0 ~ word) { found = 1; hit = $0 } }
    END { if (found) print hit; else if (last != "") print last }'
}
stage() { said "stage $WHO $1:" ' passed=true '; }
zones() { plain "$LOGS"/play*.log | sed -n 's/^hub flow: .* zones \(\[.*\]\) login.*/\1/p' | paste -sd' ' -; }

# ---- creation ----
if ! bot made --secs 0; then
  check "creation" 0 "$(tail -1 "$LOGS/made.log")"
else
  check "creation, of the body" "$(is "$(q "select count(*) from characters where name = '$WHO'")" 1)" "a $BODY"
  check "the starter kit: a weapon in hand, 3 kits, no coin" \
    "$(is "$(q "select count(*) from worn w join characters c on c.id = w.character_id where c.name = '$WHO' and w.slot = 'weapon'") $(holds "coalesce(sum(i.quantity), 0)" "and i.template = 'kit'") $(coin)" "1 3 0")" \
    "$(holds "string_agg(i.template, ',' order by i.id)"); $(coin) silver"
  shut=0
  bot knock --zone dungeon --secs 2 --behaviour hold || { grep -q "locked: pass one of" "$LOGS/knock.log" && shut=1; }
  check "the Dungeon is shut to a newcomer" "$shut" "$(tail -1 "$LOGS/knock.log" | cut -c1-120)"
fi

# ---- the journey: the valley, the Dungeon, and home ----
# (Home: after the Warden it binds at the Dungeon's altar and waits for the Dungeon's clock,
# which takes it back to the valley, as the Town's gate's first body does.)
n=0
while [[ $n -lt $TRIES && "$(passed warden)" == 0 ]]; do
  n=$((n + 1))
  bot "play$n" --travel-to dungeon --travel-after "$LAND_LIMIT" --secs $((LAND_LIMIT + DUNGEON_LIMIT)) \
    --behaviour home --seed $((SEED + n - 1)) || true
done
echo "$n" >"$tmp/tries"

# ---- the valley ----
l="$(said "journey $WHO: map=town " ' blow_s=[0-9]')"
far="$(field "$l" from_first)"
check "arrives at a first spawn, at the Gateway" "$([[ -n "$far" && "$far" != - ]] && awk -v d="$far" 'BEGIN { print (d <= 128) ? 1 : 0 }' || echo 0)" "${far:-nowhere} units from one"
check "the first blow" "$(some "$(field "$l" blow_s)" -)" "$(field "$l" blow_s) s after it came"
within "the first blow in time" "$(field "$l" blow_s)" "$MAX_BLOW"
check "the first blow on the books (arrival)" "$(passed arrival)" "the hub has $(passed arrival) row"
check "the rack lends a weapon, and takes it back" "$(is "$(field "$l" practice)" done)" "practice $(field "$l" practice), lent $(field "$l" lent)"
t="$(said "lesson $WHO:" ' yielded=true ')"
y="$(stage yard)"
check "the Yard: nobody strikes first" "$(is "$(field "$t" struck_first)" 0)" "$(field "$t" struck_first) blows before he had a pupil"
check "the Yard: a blow landed, one turned, a skill used" "$(is "$(field "$t" rounds)" "strike,turn,skill")" "he asked for $(field "$t" rounds)"
check "the Yard: a master beaten" "$(passed yard)" "told: $(field "$y" secs) s, $(field "$y" tries) tries"
within "the Yard in time" "$(field "$y" at)" "$MAX_YARD"
check "the Yard opens the second move" "$(is "$(field "$y" opened)" second)" "opened $(field "$y" opened)"
check "the Yard pays $YARD silver, once" "$(is "$(paid journey 2)" "$YARD")" "$(paid journey 2) silver"
# The walk: the valley's play ends at the Dungeon's door (its gm_travel, read from the
# valley's places' table), and the travel is asked there.
door="$(python3 -I - "$ROOT/assets/land/valley/entities.map.txt" <<'EOF'
import re, sys
for body in re.findall(r'\{([^{}]*)\}', open(sys.argv[1]).read()):
    kv = dict(re.findall(r'"([^"]+)" "([^"]*)"', body))
    if kv.get('classname') == 'gm_travel' and kv.get('to') == 'dungeon':
        print(kv['origin'].replace(' ', ','))
        break
EOF
)"
went="$(plain "$LOGS/play1.log" | sed -n "s/^place $WHO: //p" | sed -n 1p)"
left="$(echo "$went" | sed -n 's/.*left=\([^ ]*\) .*/\1/p')"
walked="$(field "$went" travelled)"
gap="$(awk -v a="$left" -v b="$door" 'BEGIN { if (split(a, p, ",") < 2 || split(b, q, ",") < 2) { print "-"; exit } printf "%.0f", sqrt((p[1]-q[1])^2 + (p[2]-q[2])^2) }')"
check "walks the Dungeon Road to the Dungeon's door" "$([[ "$gap" != - ]] && awk -v g="$gap" 'BEGIN { print (g <= 96) ? 1 : 0 }' || echo 0)" "left the valley ${gap} units from the door's middle (its reach 96)"
z="$(zones)"
check "travels from the valley to the Dungeon" "$([[ "$z" == '["town:town", "dungeon:dungeon"'* ]] && echo 1 || echo 0)" "$z"

# ---- the Dungeon (as the Town's gate judges it) ----
for s in "gate|the Gate" "hall|the Hall" "antechamber|the Antechamber" "warden|the Warden"; do
  key="${s%|*}"; s="${s#*|}"
  t="$(stage "$key")"
  check "$s" "$(passed "$key")" "$(field "$t" secs) s of fight, $(field "$t" tries) verdicts, why $(field "$t" why)"
  check "$s: no more than $MAX_GOES goes" "$([[ -n "$(field "$t" tries)" && "$(field "$t" tries)" -le "$MAX_GOES" ]] && echo 1 || echo 0)" "$(field "$t" tries) verdicts"
done
check "the Antechamber's pass had the wash" "$(is "$(field "$(stage antechamber)" wash)" done)" "wash $(field "$(stage antechamber)" wash)"
g="$(stage gate)"
check "the Gate opens the Weapon skill" "$([[ "$(field "$g" unlocked)" == spell:* && "$(field "$g" opened)" == spell ]] && echo 1 || echo 0)" "opened $(field "$g" opened), said $(field "$g" unlocked)"
check "the Hall pays $HALL silver, once" "$(is "$(paid journey 4)" "$HALL")" "$(paid journey 4) silver"
kills="$(q "select count(*) from coin_ledger l join holders h on h.id = l.to_holder join characters c on c.id = h.character_id where c.name = '$WHO' and l.reason = 'drop'")"
check "the Warden drops $DROP silver a kill, all this body's" "$([[ "$kills" -ge 1 && "$(paid drop)" == $((DROP * kills)) ]] && echo 1 || echo 0)" "$(paid drop) silver of $kills kills"
check "the journey's purse: $((YARD + HALL + DROP)) silver after one kill" "$(is "$(coin)" "$((YARD + HALL + DROP * kills))")" "$(coin) silver"
u="$(said "build $WHO:" ' warden_bound=[tf]')"
check "the Warden's fall binds nobody" "$(is "$(field "$u" warden_bound)" false)" "bound with it: $(field "$u" warden_bound)"
w="$(plain "$LOGS"/play*.log | grep "^journey $WHO:" | grep -v ' rite=no ' | tail -1 || true)"
check "the altar is reached and answers" "$(some "$(field "$w" rite)" no)" "in the $(field "$w" map): $(field "$w" rite)"
check "the bind, told and on the books" "$(is "$(field "$w" rite) $(field "$w" bound) $(passed rite)" "done true 1")" \
  "rite $(field "$w" rite), bound $(field "$w" bound), $(passed rite) row"
form="$(field "$w" form)"
check "the Signature woke" "$([[ -n "$form" && "$form" != - && "$form" == "$(q "select essence_form from characters where name = '$WHO'")" ]] && echo 1 || echo 0)" "${form:-none}"
c="$(said "clock $WHO:" ' bound_left=[0-9]')"
check "bound behind the Warden, before the Dungeon's clock ends" "$(some "$(field "$c" bound_left)" -)" "with $(field "$c" bound_left) s of $(field "$c" closes_in) left"

# ---- back out: at the Dungeon's door ----
check "at the Dungeon's end it is back in the valley" "$([[ "$z" == *'"dungeon:dungeon", "town:town"]' ]] && echo 1 || echo 0)" "$z"
back="$(plain "$GM_PLAY_DIR/log/town.log" | grep -a "an arrival on land" | grep -a 'from="dungeon"' | tail -1 || true)"
check "it comes back at the Dungeon's door" "$([[ "$back" == *'how="door"'* || "$back" == *'how=door'* ]] && echo 1 || echo 0)" \
  "$(echo "$back" | sed 's/^.*an arrival on land //; s/^.*INFO [^ ]* //' | cut -c1-140)"
home="$(plain "$LOGS"/play*.log | grep "^place $WHO: " | tail -1 || true)"
arrived="$(field "$home" arrived)"
near="$(awk -v a="$arrived" -v b="$door" 'BEGIN { if (split(a, p, ",") < 2 || split(b, q, ",") < 2) { print "-"; exit } printf "%.0f", sqrt((p[1]-q[1])^2 + (p[2]-q[2])^2) }')"
check "and stands there, by the door" "$([[ "$near" != - ]] && awk -v g="$near" 'BEGIN { print (g <= 640) ? 1 : 0 }' || echo 0)" "${near} units from the door's middle"

# ---- the valley's lent squad (docs/COMPANIONS.md 3.4) ----
# The valley lends the Dungeon's three to a bound character while he stands in it: none on the
# newcomer's way to the Dungeon (he is not bound yet; the Dungeon lends its own inside), and the
# three at the Dungeon's door when he is back, bound. (Their dismissal past the line and a camp won
# with them are the zone's and gm-ai's tests: the gate's bot walks neither to a camp nor out of
# the valley, and gm-bot is not this package's.)
lendings="$(plain "$GM_PLAY_DIR/log/town.log" | awk '
  /an arrival on land/ && /from="?dungeon/ { back = 1 }
  /lent the recruits/ { if (back) { if (/recruits=3/) after++ } else before++ }
  END { print before + 0, after + 0 }')"
check "no squad in the valley before the Rite" "$([[ "${lendings% *}" == 0 ]] && echo 1 || echo 0)" "${lendings% *} lendings before the return"
check "bound, back at the Dungeon's door, lent the Dungeon's three" "$([[ "${lendings#* }" -ge 1 ]] && echo 1 || echo 0)" "${lendings#* } lendings of three after it"

# ---- the door at the hub (HUB.md 3.5): past the Yard, the Dungeon named from the valley ----
door_said=0
bot knock-door --zone dungeon --secs 2 --behaviour hold || { grep -q "Walk up to the door of the Dungeon first" "$LOGS/knock-door.log" && door_said=1; }
check "the Dungeon named from the valley: walk up to its door" "$door_said" "$(tail -1 "$LOGS/knock-door.log" | cut -c1-120)"

# ---- the books ----
early="$(q "with stage (trial, n) as (values ('yard', 1), ('gate', 2), ('hall', 3), ('antechamber', 4), ('warden', 5), ('rite', 6))
  select coalesce(string_agg(t.trial || ' before ' || e.trial, ', '), '') from trials t
  join stage s on s.trial = t.trial join stage e on e.n < s.n join characters c on c.id = t.character_id
  where c.name = '$WHO' and not exists (select 1 from trials b where b.character_id = t.character_id and b.trial = e.trial and b.passed_at <= t.passed_at)")"
check "every pass on the books came in its turn" "$(is "$early" "")" "${early:-in order}: $(passes)"
sock="$GM_PLAY_DIR/pgsock"; [[ ${#sock} -gt 90 ]] && sock="/tmp/gamengine-play-$(id -u)"
audit="$(target/release/gm-hub --database-url "postgres://gm@localhost:$GM_PLAY_PG/gm_play?host=$sock" --audit 2>/dev/null | tail -1 || true)"
check "the hub's books are sound" "$([[ "$audit" == *" unsound=0 "* ]] && echo 1 || echo 0)" "${audit:-no audit}"

# ---- what came of it ----
if [[ -s "$tmp/psql-failed" ]]; then
  check "the hub's books could be read" 0 "$(wc -l <"$tmp/psql-failed") queries failed, the first: $(head -1 "$tmp/psql-failed")"
fi
echo "== $WHO on land ($(cat "$tmp/tries") of $TRIES tries at the Dungeon), port $PORT =="
while IFS=$'\t' read -r how step detail; do printf '%-6s %-56s %s\n' "$how" "$step" "$detail"; done <"$tmp/steps"
first="$(awk -F'\t' '$1 == "FAIL" { print $2; exit }' "$tmp/steps")"
status=0
if [[ -n "$first" ]]; then status=1; echo "BROKE at: $first"; fi
secs=$(($(date +%s) - started))
echo "walked in the valley before the Dungeon: ${walked:-?} units ($(awk -v u="${walked:-0}" 'BEGIN { printf "%.2f", u / 32000 }') km); the whole run $secs s, load $load_before..$(cut -d' ' -f1-3 /proc/loadavg)"
echo "steps: $(grep -c '^OK' "$tmp/steps" || true) ok, $(grep -c '^FAIL' "$tmp/steps" || true) failed"
exit $status
