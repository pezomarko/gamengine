#!/usr/bin/env bash
# The look gate (docs/LOOK.md 8, docs/CONTENT.md 5, PLAN.md 11.8 Phase 14): the content
# standard built and reproduced, props in hands, the skin and its grids, the hotbar.
#
#   scripts/check-look.sh              the tables and their looks checked, the bundle rebuilt
#                                      into a temporary directory and compared with the
#                                      committed one byte for byte, the unit tests of the
#                                      format, the ingestion of props, the baked icons, the
#                                      toolkit's grids and the screens; the offline town with
#                                      an armed crowd against the same crowd unarmed (the
#                                      prop draw cost), and the crowd in a fight against it
#                                      without the fight's effects (their cost, at 1920x1080),
#                                      on the software GPU unless --gate-fps
#   scripts/check-look.sh --gate-fps   the offline runs on the real GPU with the fps budget
#                                      and the effects' (budgets.toml [look] max_fx_draw_ms)
#   scripts/check-look.sh --desktop    also the desktop client on a display of its own (Xvfb,
#                                      the software GPU): a hub and a town, a character made
#                                      by script and handed a sword and a cuirass; by UI
#                                      script it opens the inventory, drags the sword onto
#                                      the weapon slot (the zone answers worn), hovers for a
#                                      tooltip, and its hotbar and held prop are read from
#                                      its report; a screenshot of each page is kept
#   scripts/check-look.sh --browser    the same by the browser build in headless Chromium
#                                      (--software: on Chromium's software GPU)
# --desktop and --browser need GM_TEST_DATABASE_URL (a Postgres this run wipes).
# Environment: SKIP_BUILD=1, SKIP_TESTS=1, CHROME (default chromium), KEEP=DIR (keep logs
# and screenshots there), PAIRS (of each measure by difference, default 5), FX_SIZE (the
# effects' frames, default 1920x1080).
set -euo pipefail
# The differences are written with a point whatever the machine's locale: with a comma (a
# Croatian LC_NUMERIC, 2026-12-24) they were no numbers to the checks below.
export LC_NUMERIC=C
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# The way through the creation screens, one for every gate that makes a character.
# shellcheck source=scripts/creation-steps.sh
. scripts/creation-steps.sh
# shellcheck source=scripts/ports.sh
. scripts/ports.sh
DESKTOP=0; BROWSER=0; GATE_FPS=0; SOFTWARE="${SOFTWARE:-0}"
for a in "$@"; do
  case "$a" in
    --desktop) DESKTOP=1 ;;
    --browser) BROWSER=1 ;;
    --gate-fps) GATE_FPS=1 ;;
    --software) SOFTWARE=1 ;;
    *) echo "check-look: unknown argument $a"; exit 2 ;;
  esac
done
budget() { awk -v sec="[$1]" -v key="$2" '/^\[/{s=$1} s==sec && $1==key {print $3; exit}' budgets.toml; }
status=0
ok()   { echo "OK: $*"; }
fail() { echo "FAIL: $*"; status=1; }
number() { [[ "$1" =~ ^-?[0-9]+(\.[0-9]+)?$ ]]; }
atmost() { # value max label
  if ! number "$1" || ! number "$2"; then fail "$3: no number to check ('$1' against '$2')"
  elif awk -v a="$1" -v b="$2" 'BEGIN { exit !(a > b) }'; then fail "$3 $1 exceeds $2"; else ok "$3 $1 within $2"; fi
}
atleast() {
  if ! number "$1" || ! number "$2"; then fail "$3: no number to check ('$1' against '$2')"
  elif awk -v a="$1" -v b="$2" 'BEGIN { exit !(a < b) }'; then fail "$3 $1 below $2"; else ok "$3 $1 at least $2"; fi
}
equal() { if [[ "$1" == "$2" ]]; then ok "$3: $1"; else fail "$3: '$1', not '$2'"; fi; }
field() { echo "$1" | sed -n "s/.* $2=\([-0-9.a-zA-Z_:,\/]*\).*/\1/p" | head -1; }
tests() { # minimum, label, cargo test arguments: the tests must exist and pass
  local min="$1" label="$2" out passed; shift 2
  out="$(cargo test -q "$@" 2>&1)" || { echo "$out" | tail -25; fail "$label"; return; }
  passed="$(echo "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | sort -n | tail -1)"
  atleast "${passed:-0}" "$min" "$label: tests passed"
}
[[ "${SKIP_BUILD:-}" == 1 ]] || cargo build --release -p gm-tools -p gm-client --locked -q
tmp="${KEEP:-$(mktemp -d)}"; mkdir -p "$tmp"; tmp="$(cd "$tmp" && pwd)"; mkdir -p "$tmp/elsewhere"
rm -f "${tmp:?}/hub.der" "${tmp:?}/hub-web.json" "${tmp:?}"/*.log "${tmp:?}/display"
pids=()
cleanup() {
  kill "${pids[@]:-}" 2>/dev/null || true
  [[ -n "${KEEP:-}" ]] || rm -rf "${tmp:?}"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
plain() { sed 's/\x1b\[[0-9;]*m//g' "$1"; }
show() { echo "--- the end of $(basename "$1"):"; plain "$1" 2>/dev/null | tail -"${2:-12}" || true; }

# 1. The content: checked, and the committed bundle is what the sources build (CONTENT.md 5.4).
if target/release/gm-tools content check --built assets/built/content > "$tmp/content.log" 2>&1; then
  ok "the content: $(tail -2 "$tmp/content.log" | head -1 | sed 's/^content: //')"
  ok "the committed bundle is what the sources build, byte for byte"
else
  cat "$tmp/content.log" | tail -20; fail "the content check (run gm-tools content build and commit what it writes)"
fi
# The interface's part of the bundle (the manifest, ui.gma and the largest other atlas: what one
# client fetches to draw the title and the screens) against [content] max_bundle_bytes. What
# belongs to it is said in one place, `Share::of` of gm-tools (CONTENT.md 4), so the verdict is
# the tool's: `budget check`, which scripts/check-budgets.sh runs on every pull request. The art
# of the bundle (props, clips, bodies, scenery, icon sheets) is charged to its share of [art] there.
interface_line() { # assets directory, tier: the tool's line, OK or FAIL first
  { target/release/gm-tools budget check "$1" 2>&1 || true; } | /usr/bin/grep -F "[art] $2 interface (" || true
}
for tier in desktop phone; do
  line="$(interface_line assets "$tier")"
  said="the bundle's interface part, $tier: ${line#*interface }"
  if [[ "$line" == OK* ]]; then ok "$said"; else fail "$said"; fi
done
# And the verdict can go red: one byte too many in an atlas fails it, a cap's worth of clips does not.
cap="$(budget content max_bundle_bytes)"
mkdir -p "$tmp/heavy/built/content" "$tmp/clips/built/content"
truncate -s "$((cap + 1))" "$tmp/heavy/built/content/ui.gma"
truncate -s "$cap" "$tmp/clips/built/content/ui.gma"
truncate -s "$cap" "$tmp/clips/built/content/clips.gmk"
for tier in desktop phone; do
  heavy="$(interface_line "$tmp/heavy" "$tier")"; clips="$(interface_line "$tmp/clips" "$tier")"
  if [[ "$heavy" == FAIL* && "$clips" == OK* ]]; then
    ok "self-check, $tier: an interface one byte over its cap fails, clips beside one at its cap do not"
  else
    fail "self-check, $tier: over the cap '$heavy', at the cap with clips '$clips'"
  fi
done
# What is worn (the avatars, the armour overlays and patches), whole, by the kind a client
# fetches (MODELS.md 5.2): BC1, or the ETC2 variants where the GPU has no BC.
wear_bytes="$(find assets/built/content/armour assets/built/content/avatars -type f -not -name '*.etc.gmm' -printf '%s\n' 2>/dev/null | awk '{s+=$1} END {print s+0}')"
atmost "$wear_bytes" "$(budget content max_wear_bytes)" "worn bytes (avatars and overlays, BC1)"
wear_etc="$(find assets/built/content/armour assets/built/content/avatars -type f \( -name '*.etc.gmm' -o -name '*.gmp' \) -printf '%s\n' 2>/dev/null | awk '{s+=$1} END {print s+0}')"
atmost "$wear_etc" "$(budget content max_wear_bytes)" "worn bytes (avatars and overlays, ETC2 with the patches)"
# One atlas per UI scale (LOOK.md 2.2): a client fetches the first and the one of its scale.
for d in 1 2 3 4; do
  f="assets/built/content/ui${d#1}.gma"
  [[ -s "$f" ]] || { fail "no atlas at $d texels a dot ($f)"; continue; }
  atmost "$(stat -c %s "$f")" "$(budget content "max_atlas_bytes_$d")" "atlas bytes at $d texels a dot"
done
for f in assets/built/content/props/*.gmm; do
  atmost "$(stat -c %s "$f")" "$(budget content max_prop_gmm_bytes)" "$(basename "$f") bytes"
done

# 2. Without a display.
if [[ "${SKIP_TESTS:-}" != 1 ]]; then
  tests 1 "the .gmm prop kind" -p gm-model prop
  tests 4 "the atlas format: round trip, bounds, densities" -p gm-model atlas::
  tests 1 "the manifest" -p gm-model manifest::
  tests 3 "props ingested (flat colours to swatches, a fit, a reach refused), icons and portraits baked" -p gm-ingest --test ingest prop
  tests 3 "an atlas per density with one layout, a denser picture, the grips of the props" -p gm-tools content::
  tests 2 "the looks of the content: props by first appearance, what a body holds" -p gm-content looks::
  tests 6 "the inventory, the storage, the stall and the trade as grids, against a scripted hub" -p gm-client bag::
  tests 3 "the toolkit's scale rule and wrapping" -p gm-client ui::tests::
  tests 2 "UI scripts: hover, drag, expect image" -p gm-client script::
fi

# 3. The offline town: a crowd armed against the same crowd bare (the prop draw cost).
COUNT=48; FRAMES=240
avatars="$tmp/avatars"
if [[ -z "${AVATARS:-}" ]]; then
  target/release/gm-tools model synth --count "$COUNT" --out "$avatars" --ingest --side 256 > "$tmp/synth.log" 2>&1 \
    || { tail -5 "$tmp/synth.log"; fail "the synthetic crowd"; }
else
  avatars="$AVATARS"
fi
bench() { # label, extra arguments...; prints the frames line, or fails
  # (It is called in a command substitution: what it says of a failed run goes to the
  # terminal, not into the caller's variable, and the caller fails the gate on its status. A
  # run that failed, or ended well without its line, is never a number: 2026-12-24, review
  # RA1, B1: a failed run's words were taken for a frame of 0 ms.)
  local label="$1"; shift
  # (LAND=1: the crowd on the Green, south of the well, looking north up it: the first build's
  # land as land-stack.sh --journey makes it, target/land/town.)
  local world=(--map assets/maps/built/town.bsp)
  [[ "${LAND:-0}" == 1 ]] && world=(--land target/land/town --start 77760,73600,6520,90)
  local args=("${world[@]}" --bench "$FRAMES" --no-vsync --crowd "$COUNT" --crowd-dir "$avatars"
              --cache-dir "$tmp/cache" --cache-mb 64 --headless "$@")
  (( GATE_FPS )) || args+=(--software)
  local line=""
  if target/release/gm-client "${args[@]}" > "$tmp/bench-$label.log" 2>&1; then
    line="$(/usr/bin/grep -a '^bench: frames=' "$tmp/bench-$label.log" | tail -1 || true)"
  fi
  if number "$(field "$line" frame_ms_avg)"; then
    echo "$line"
  else
    { echo "--- the end of bench-$label.log:"; tail -5 "$tmp/bench-$label.log"; } >&2
    return 1
  fi
}
# One run of a pair: the frames line into the variable named, or the gate fails and the pairs stop.
run() { # variable, label, extra arguments...
  local var="$1" label="$2" line; shift 2
  if line="$(bench "$label" "$@")"; then
    printf -v "$var" '%s' "$line"
  else
    printf -v "$var" '%s' ""
    fail "the offline bench ($label): the client failed, or ended without its bench line"
    return 1
  fi
}
# The cost is a difference of two frames of some 37 ms on the software GPU, and one pair of
# runs read anything from -0.1 to 1.4 ms on a machine doing other things (LOOK.md 12): the
# middle one of PAIRS pairs is what is gated.
PAIRS="${PAIRS:-5}"; costs=(); bare=""; armed=""
for _ in $(seq 1 "$PAIRS"); do
  run bare bare || break
  run armed armed --prop sword || break
  costs+=("$(awk -v a="$(field "$bare" frame_ms_avg)" -v b="$(field "$armed" frame_ms_avg)" 'BEGIN { printf "%.3f", b - a }')")
done
if (( ${#costs[@]} != PAIRS )); then
  fail "the props' cost: ${#costs[@]} of $PAIRS pairs of runs ended well: no number is taken from fewer"
else
  cost="$(printf '%s\n' "${costs[@]}" | LC_ALL=C sort -g | sed -n "$(( (${#costs[@]} + 1) / 2 ))p")"
  echo "look: crowd=$COUNT bare_frame_ms=$(field "$bare" frame_ms_avg) armed_frame_ms=$(field "$armed" frame_ms_avg) prop_cost_ms=$cost (the middle of: ${costs[*]})"
  # The budget is the real GPU's (LOOK.md 8): the software GPU pays per triangle, and the
  # 712-triangle sword of 2026-10-13 costs it some 13 ms over 48 bodies, where the iGPU
  # pays nothing it can measure. Without --gate-fps the number is reported, not gated.
  if (( GATE_FPS )); then
    atmost "$cost" "$(budget look max_prop_draw_ms)" "milliseconds a frame $COUNT held props add"
    atleast "$(field "$armed" fps_avg)" "$(budget look min_fps)" "average fps with every body armed"
  else
    ok "milliseconds a frame $COUNT held props add on the software GPU: $cost (gated on the real GPU, --gate-fps)"
  fi
fi
# The same crowd in a fight against it with none of the fight's effects (LOOK.md 13.6): each
# body's round of a blow, a cast and its bolt, an area and a blow landing on it, by the frame's
# number (`--crowd-fx`), the bodies the same in both halves; at the size a frame is looked at.
FX_SIZE="${FX_SIZE:-1920x1080}"; fx_costs=()
# On a GPU a frame of the town is 2 or 3 ms: 1,200 of them give the difference the steadiness 240
# give it on the software GPU, whose frames are ten times as long (the last --bench is the one read).
fx_more=(); (( GATE_FPS )) && fx_more=(--bench 1200)
calm=""; fight=""
for _ in $(seq 1 "$PAIRS"); do
  run calm calm --crowd-fx none --size "$FX_SIZE" ${fx_more[@]+"${fx_more[@]}"} || break
  run fight fight --crowd-fx all --size "$FX_SIZE" ${fx_more[@]+"${fx_more[@]}"} || break
  fx_costs+=("$(awk -v a="$(field "$calm" frame_ms_avg)" -v b="$(field "$fight" frame_ms_avg)" 'BEGIN { printf "%.3f", b - a }')")
done
if (( ${#fx_costs[@]} != PAIRS )); then
  fail "the effects' cost: ${#fx_costs[@]} of $PAIRS pairs of runs ended well: no number is taken from fewer"
else
  fx_cost="$(printf '%s\n' "${fx_costs[@]}" | LC_ALL=C sort -g | sed -n "$(( (${#fx_costs[@]} + 1) / 2 ))p")"
  drawn() { /usr/bin/grep -a '^bench: fx_' "$tmp/bench-$1.log" | tail -1 || true; }
  fx="$(drawn fight)"
  echo "look: crowd=$COUNT size=$FX_SIZE calm_frame_ms=$(field "$calm" frame_ms_avg) fight_frame_ms=$(field "$fight" frame_ms_avg) fx_cost_ms=$fx_cost (the middle of: ${fx_costs[*]}) fx_tris_avg=$(field "$fx" fx_tris_avg) fx_tris_max=$(field "$fx" fx_tris_max) fx_bytes_avg=$(field "$fx" fx_bytes_avg) fx_bytes_max=$(field "$fx" fx_bytes_max)"
  # The fight was drawn, and none of it in the calm half: a pair that measures nothing fails.
  equal "$(field "$(drawn calm)" fx_tris_max)" 0 "the calm crowd's effects, triangles at most"
  atleast "$(field "$fx" fx_tris_avg)" 1000 "the fight's effects, triangles a frame"
  if (( GATE_FPS )); then
    atmost "$fx_cost" "$(budget look max_fx_draw_ms)" "milliseconds a frame the effects of $COUNT bodies in a fight add"
  else
    ok "milliseconds a frame the effects of $COUNT bodies in a fight add on the software GPU: $fx_cost (gated on the real GPU, --gate-fps)"
  fi
fi
[[ "$DESKTOP" == 1 || "$BROWSER" == 1 ]] || exit $status

# 4. A hub and a town.
: "${GM_TEST_DATABASE_URL:?--desktop and --browser need GM_TEST_DATABASE_URL (a Postgres this run wipes)}"
[[ "${SKIP_BUILD:-}" == 1 ]] || cargo build --release -p gm-hub -p gm-server -p gm-bot --locked -q
started() { if ! kill -0 "$1" 2>/dev/null; then show "$3"; echo "FAIL: $2 did not start"; exit 1; fi; }
stamp() { # log, text, pid
  for _ in $(seq 1 6000); do
    if /usr/bin/grep -aqF "$2" "$1" 2>/dev/null; then date +%s.%3N; return 0; fi
    kill -0 "$3" 2>/dev/null || return 1
    sleep 0.05
  done
  return 1
}
draw_ports hp 4 # the hub, its page, the town, its page
hub=(target/release/gm-hub --database-url "$GM_TEST_DATABASE_URL")
"${hub[@]}" --wipe --listen 127.0.0.1:$hp --cert-out "$tmp/hub.der" \
  --key "$tmp/hub.key" --zone-secret "$tmp" --models-dir "$tmp/models" --auth-per-minute 100000 --accounts-per-day 100000 --start-zone town \
  --web-listen 127.0.0.1:$((hp + 1)) --web-info-out "$tmp/hub-web.json" > "$tmp/hub.log" 2>&1 &
hub_pid=$!; pids+=("$hub_pid")
for _ in $(seq 1 150); do [[ -s "$tmp/hub.der" && -s "$tmp/hub-web.json" ]] && break; kill -0 $hub_pid 2>/dev/null || break; sleep 0.1; done
[[ -s "$tmp/hub.der" && -s "$tmp/hub-web.json" ]] || { show "$tmp/hub.log"; echo "FAIL: the hub did not come up"; exit 1; }
sleep 0.5
link=(--hub 127.0.0.1:$hp --hub-cert "$tmp/hub.der")
# LAND=1: the switch-over's form (K19, 2026-12-27): the zone `town` on the first build's land
# (target/land/town, a link to target/land/first, built when missing), its bots on the land and
# the valley's spots (the switch-over's PEOPLE-AND-COORDINATES); the default is the Town.
town_world=(--map assets/maps/built/town.bsp); bot_world=(--maps-dir assets/maps/built)
if [[ "${LAND:-0}" == 1 ]]; then
  if [[ ! -s target/land/town/land.gmlm ]]; then
    [[ -s target/land/first/land.gmlm ]] || target/release/gm-tools land build first --out target/land/first > "$tmp/land-build.log" 2>&1 \
      || { tail -5 "$tmp/land-build.log"; echo "FAIL: the first build's land was not built"; exit 1; }
    ln -sfn first target/land/town
  fi
  town_world=(--land target/land/town); bot_world=(--land target/land/town)
fi
target/release/gm-server "${town_world[@]}" --listen 127.0.0.1:$((hp + 2)) --cert-out "$tmp/town.der" \
  "${link[@]}" --zone-id town --zone-secret "$tmp" --hz 20 --report-secs 5 \
  --web-listen 127.0.0.1:$((hp + 3)) > "$tmp/town.log" 2>&1 &
town_pid=$!; pids+=("$town_pid")
running=0
for _ in $(seq 1 150); do
  if [[ -s "$tmp/town.der" ]] && /usr/bin/grep -aq "zone running" "$tmp/town.log"; then running=1; break; fi
  kill -0 $town_pid 2>/dev/null || break
  sleep 0.1
done
started $hub_pid "the hub" "$tmp/hub.log"
started $town_pid "the town" "$tmp/town.log"
[[ "$running" == 1 ]] || { show "$tmp/town.log"; echo "FAIL: the town did not come up"; exit 1; }
# A walker with a hammer build: somebody else in the town. (Its hands are bare: since
# 2026-10-13 a hand holds what is worn in it and nothing else, LOOK.md 6.1, and a bot
# wears nothing; the props held and loaded are the character's own sword and the hammer of the
# town's smith.)
# (A preset is made for an account an operator marked as a bot's: HUB.md 2.1.)
GM_BOT_PASSWORD=walker-password "${hub[@]}" --bot-accounts walker@bots.test > "$tmp/mark.log" 2>&1 \
  || { show "$tmp/mark.log"; echo "FAIL: the walker's account was not made"; exit 1; }
target/release/gm-bot "${link[@]}" --user walker@bots.test --password walker-password --character Walker \
  --zone town --bots 1 --builds ironclad --secs 600 --behaviour hold "${bot_world[@]}" > "$tmp/walker.log" 2>&1 &
pids+=("$!")
# What the operator does for a character made by a client: a place before the smith, facing
# him, a sword, a cuirass, trousers, coin. (A new character arrives in the Yard's gateway since
# 2026-12-23, START.md 4, out of sight of the smith: a prop is loaded when it is drawn, so
# his hammer never was and the gate counted one prop of two. The smith stands at -640 -32:
# gm-tools town.rs; the script below expects his hint.)
BY_SMITH="-580,-32,25 180"
[[ "${LAND:-0}" == 1 ]] && BY_SMITH="76279,74944,6520 180"
provide() { # character
  local out="" placed=0
  for _ in $(seq 1 50); do
    # The zone puts a character away a moment after its client left; until then the hub
    # refuses to move it.
    # shellcheck disable=SC2086
    if out="$("${hub[@]}" --place "$1" town ${BY_SMITH% *} "${BY_SMITH#* }" 2>&1)"; then placed=1; break; fi
    sleep 0.2
  done
  [[ "$placed" == 1 ]] || { echo "$out" | tail -3; fail "$1 was not placed by the smith"; return 1; }
  for item in "sword core/iron,frame/oak" "dagger core/iron,frame/oak" "cuirass core/iron,frame/oak" "trousers core/iron,frame/oak"; do
    # shellcheck disable=SC2086
    "${hub[@]}" --grant-item "$1" $item > "$tmp/grant.log" 2>&1 || { show "$tmp/grant.log"; fail "an item for $1"; return 1; }
  done
  "${hub[@]}" --grant-coin "$1" 150 > "$tmp/grant.log" 2>&1 || { show "$tmp/grant.log"; fail "coin for $1"; return 1; }
}
# What the character does once it stands in the game: the inventory as a grid, the sword
# dragged onto the weapon slot, the tooltip, the equip panel. (An edge of 40 is 40 / 1100 =
# 3.6% more dealt and 40 / 1140 = 3.5% less taken since MATRIX.md 19, 2026-10-19; both 2.0%
# before. The slot holds the soldier's own tin sword from its first second, START.md 4,
# 2026-12-24. The iron one is the same model and no change of look, so the dagger goes into
# the hand between them: two changes for the zone to announce. The inventory's cells by
# their ids since 2026-12-24, and the iron sword, beside the tin one of its template, by
# what its cell says: 3.6% is "+4%" in whole per cents, WORDS.md 3.5.)
dressing() {
  cat <<'EOS'
wait screen game
expect #notice.prompt says "Smith"
say in the town
key I
wait screen inventory
expect image item/sword
click #bag.gear
wait #sheet.place.weapon
expect #sheet.place.weapon says "Sword"
say inventory
drag #bag.item.dagger #sheet.place.weapon
expect #sheet.place.weapon says "Dagger"
drag "Sword  Slash damage +4%" #sheet.place.weapon
expect #sheet.place.weapon says "Sword"
expect "Sword  Slash damage +4%  Worn"
say worn
hover #bag.item.cuirass
expect "tooltip: Jerkin"
say tooltip
drag #bag.item.cuirass #sheet.place.armour
expect #bag.item.cuirass says "Worn"
drag #bag.item.trousers #sheet.place.legs
expect #bag.item.trousers says "Worn"
say dressed
key Escape
wait screen character
key Escape
wait screen game
say armed
sleep 3
EOS
}
quiet() { # log, label
  local first; first="$(/usr/bin/grep -a -m1 '^\[ERROR\]\|^EXCEPTION' "$1" || true)"
  if [[ -z "$first" ]]; then ok "$2: the client logged no error"; else fail "$2: the client logged an error: ${first:0:200}"; fi
}
# The last report of a run: the hotbar's cells, what is held and how many props loaded.
reported() { # log, label
  local line; line="$(plain "$1" | /usr/bin/grep -a 'hotbar=' | tail -1)"
  [[ -n "$line" ]] || { fail "$2: no report with a hotbar"; return; }
  local bar; bar="$(field "$line" hotbar)"
  if [[ "$bar" == *"LMB:sword:"* ]]; then ok "$2: the hotbar's first cell is the sword"; else fail "$2: the hotbar: $bar"; fi
  # (Two since the town has a smith with a hammer in hand, ITEMS.md, 2026-10-19: with one the
  # smith alone would pass this.)
  atleast "$(field "$line" held)" 2 "$2: bodies holding something (the character and the smith; the walker's hands are bare)"
  atleast "$(field "$line" props_loaded)" 2 "$2: props loaded from the bundle"
  if /usr/bin/grep -aq 'dressed body .* in 2 patches' < <(plain "$1"); then
    ok "$2: the jerkin and the trousers are laid into the body's atlas"
  else
    fail "$2: the jerkin and the trousers are worn and not seen on the body"
  fi
  # The atlas in use is the one made for the UI's scale: a texel is a pixel (LOOK.md 2.2).
  local scale density; scale="$(field "$line" ui_scale)"; density="$(field "$line" atlas_density)"
  if [[ -n "$scale" && "$scale" == "$density" ]]; then
    ok "$2: drawn at $scale pixels a dot with the atlas of $density texels a dot"
  else
    fail "$2: the UI's scale is ${scale:-?} and its atlas's density ${density:-?}"
  fi
}

desktop() {
  command -v Xvfb >/dev/null || { fail "--desktop needs Xvfb"; return; }
  Xvfb -displayfd 3 -screen 0 1280x720x24 -nolisten tcp 3> "$tmp/display" > "$tmp/xvfb.log" 2>&1 &
  local xvfb=$!; pids+=("$xvfb")
  for _ in $(seq 1 100); do [[ -s "$tmp/display" ]] && break; kill -0 $xvfb 2>/dev/null || break; sleep 0.1; done
  [[ -s "$tmp/display" ]] || { show "$tmp/xvfb.log"; fail "Xvfb did not start"; return; }
  local disp; disp="$(head -1 "$tmp/display")"
  local on=(env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "DISPLAY=:$disp")
  local client=("$ROOT/target/release/gm-client" --software --settings "$tmp/settings.toml" --report)
  printf 'hub = "127.0.0.1:%s"\nhub_cert = "%s"\nmute = true\nthird_person = true\n' "$hp" "$tmp/hub.der" > "$tmp/settings.toml"
  { cat <<'EOS'
wait screen login
click #login.tab.new_account
field #login.account
type dresser@gm.test
field #login.password
type a long password
field #login.password_again
type a long password
click #login.submit
EOS
    creation_steps Dresser soldier Soldier action; echo quit; } > "$tmp/new.ui"
  if (cd "$tmp/elsewhere" && "${on[@]}" timeout 120 "${client[@]}" --ui-script "$tmp/new.ui") > "$tmp/new.log" 2>&1; then
    ok "a new account and a character called Dresser, by script"
  else
    show "$tmp/new.log"; fail "the character was not made"; return
  fi
  provide Dresser || return
  { cat <<'EOS'
wait screen login
expect "Account name: dresser@gm.test"
field #login.password
type a long password
key Enter
wait screen characters
click #roster.play
EOS
    dressing; echo quit; } > "$tmp/dress.ui"
  local pid
  (cd "$tmp/elsewhere" && exec "${on[@]}" timeout 180 "${client[@]}" --ui-script "$tmp/dress.ui") > "$tmp/dress.log" 2>&1 &
  pid=$!; pids+=("$pid")
  # A screenshot at every `say`, for a person to look at.
  local shots=0
  for name in "in the town" inventory worn tooltip dressed armed; do
    if stamp "$tmp/dress.log" "ui-script: $name" $pid > /dev/null; then
      sleep 0.8
      "${on[@]}" xwd -root -silent -out "$tmp/${name// /-}.xwd" 2>/dev/null \
        && ffmpeg -loglevel error -y -i "$tmp/${name// /-}.xwd" "$tmp/${name// /-}.png" 2>/dev/null && rm -f "$tmp/${name// /-}.xwd" && shots=$((shots + 1))
    fi
  done
  if wait $pid && /usr/bin/grep -aq '^ui-script: ok' "$tmp/dress.log"; then
    ok "by script: the inventory as a grid of pictures, the sword dragged onto the weapon slot and worn, the tooltip, the equipment ($shots screenshots)"
  else
    show "$tmp/dress.log"; fail "the dressing by script did not reach its end"; return
  fi
  quiet "$tmp/dress.log" "the desktop client"
  reported "$tmp/dress.log" "the desktop client"
  local told; told="$(plain "$tmp/town.log" | /usr/bin/grep -ac " gear " || true)"
  atleast "$told" 1 "gear readings the zone applied"
  # Another model in the hand is another look, told to everyone (LOOK.md 6.1): the dagger in
  # the tin sword's place, then the iron sword in the dagger's.
  told="$(plain "$tmp/town.log" | /usr/bin/grep -ac ' look$\| look ' || true)"
  atleast "$told" 2 "looks the zone announced on a change of gear"
}

browser() {
  command -v node >/dev/null || { fail "--browser needs node"; return; }
  [[ "${SKIP_BUILD:-}" == 1 && -f target/web/gm-client-webgpu_bg.wasm ]] || scripts/build-web.sh > target/web-build.log 2>&1 \
    || { tail -30 target/web-build.log; fail "the web build"; return; }
  [[ -s target/web/assets/built/content/manifest.gmc && -s target/web/assets/built/content/ui2.gma ]] \
    && ok "the web build carries the bundle and its atlases" || fail "the web build has no bundle"
  atmost "$(stat -c %s target/web/gm-client-webgpu_bg.wasm)" "$(budget web max_webgpu_wasm_bytes)" "WebGPU wasm bytes"
  local http hub_url hub_hash; draw_ports http
  mkdir -p "$tmp/web"; rm -f "${tmp:?}/web"/*
  ln -s "$ROOT"/target/web/* "$tmp/web/"; rm -f "${tmp:?}/web/config.json"
  hub_url="$(sed -n 's/.*"url": "\([^"]*\)".*/\1/p' "$tmp/hub-web.json")"
  hub_hash="$(sed -n 's/.*"cert_sha256": "\([^"]*\)".*/\1/p' "$tmp/hub-web.json")"
  echo "{\"hub\": \"$hub_url\", \"hub_cert_sha256\": \"$hub_hash\", \"dev\": true}" > "$tmp/web/config.json"
  (cd "$tmp/web" && exec python3 -m http.server "$http" --bind 127.0.0.1 >/dev/null 2>&1) &
  pids+=("$!")
  local soft=(); [[ "$SOFTWARE" == 1 ]] && soft=(--software)
  local build name script query
  page() { # log, script, more arguments of web-run
    local log="$1"; query="$(node -e 'process.stdout.write(encodeURIComponent(process.argv[1]))' "$2")"; shift 2
    timeout 240 node scripts/web-run.mjs --url "http://127.0.0.1:$http/?ui-script=$query&report=1&third-person=1" --seconds 120 \
      --login "$build@gm.test" --password "a long password" "$@" ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$log" 2>&1 || true
    /usr/bin/grep -aq '^GM-DONE ui-script: ok' "$log"
  }
  build=webgpu; name="Dresser$build"
  script="$(creation_steps "$name" soldier Soldier action; echo quit)"
  if page "$tmp/browser-new.log" "$script" --register; then
    ok "$build: a new account by the page's form and a character called $name"
  else
    show "$tmp/browser-new.log"; fail "the $build build did not make its character"; return
  fi
  provide "$name" || return
  script="$(printf '%s\n' 'wait screen characters' 'click #roster.play'; dressing; echo quit)"
  if page "$tmp/browser.log" "$script" --screenshot "$tmp/browser.png"; then
    ok "$build: the inventory as a grid, the sword dragged onto its slot and worn, the tooltip"
  else
    show "$tmp/browser.log"; fail "the $build build did not reach the end of its dressing"; return
  fi
  quiet "$tmp/browser.log" "$build, in the town"
  reported "$tmp/browser.log" "the browser"
}

[[ "$DESKTOP" == 1 ]] && desktop
[[ "$BROWSER" == 1 ]] && browser
[[ -n "${KEEP:-}" ]] && echo "logs and screenshots kept in $tmp"
exit $status
