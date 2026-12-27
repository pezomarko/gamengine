#!/usr/bin/env bash
# Smithy gate (docs/ITEMS.md 6.6): the smith's shop and the forge.
#
#   scripts/check-smithy.sh            the two screens against a scripted hub (whole at every
#                                      window size), the town's smithy in the map, the fee;
#                                      with GM_TEST_DATABASE_URL also the hub (the smith sells
#                                      with the coin burned, the forge charges the content's
#                                      fee and refuses another, the ledger balances)
#   scripts/check-smithy.sh --desktop  also the desktop client on a display of its own (Xvfb
#                                      at 1080p, the software GPU): a new character is given
#                                      coin and stood by the smith; by UI script it opens his
#                                      wares, buys iron and oak; stood at the forge, it opens
#                                      the forge, puts the two parts in, reads what they make
#                                      and the fee, and forges a sword; then finds the sword
#                                      in the inventory. A 1080p capture at every step
#                                      (KEEP=DIR keeps them).
# --desktop needs GM_TEST_DATABASE_URL (a Postgres this run wipes).
# Environment: SKIP_BUILD=1, SKIP_TESTS=1, KEEP=DIR (keep logs and screenshots there).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# The way through the creation screens, one for every gate that makes a character.
# shellcheck source=scripts/creation-steps.sh
. scripts/creation-steps.sh
# shellcheck source=scripts/ports.sh
. scripts/ports.sh
DESKTOP=0
for a in "$@"; do
  case "$a" in
    --desktop) DESKTOP=1 ;;
    *) echo "check-smithy: unknown argument $a"; exit 2 ;;
  esac
done
status=0
ok()   { echo "OK: $*"; }
fail() { echo "FAIL: $*"; status=1; }
number() { [[ "$1" =~ ^[0-9]+(\.[0-9]+)?$ ]]; }
atleast() {
  if ! number "$1" || ! number "$2"; then fail "$3: no number to check ('$1' against '$2')"
  elif (( ${1%.*} < $2 )); then fail "$3 $1 below $2"; else ok "$3 $1 at least $2"; fi
}
equal() { if [[ "$1" == "$2" ]]; then ok "$3: $1"; else fail "$3: '$1', not '$2'"; fi; }
tests() { # minimum, label, cargo test arguments: the tests must exist and pass
  local min="$1" label="$2" out passed; shift 2
  out="$(cargo test -q "$@" 2>&1)" || { echo "$out" | tail -25; fail "$label"; return; }
  passed="$(echo "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | sort -n | tail -1)"
  atleast "${passed:-0}" "$min" "$label: tests passed"
}

# 1. Without a display.
if [[ "${SKIP_TESTS:-}" != 1 ]]; then
  tests 3 "the shop and the forge against a scripted hub: the wares by shelf, a buy of the picked one, slots filled by click, what they make asked, both screens whole at every size" -p gm-client smithy::
  tests 1 "the town stands its smith and its forge" -p gm-tools town
  tests 4 "the item content: the fee and the wares among it" -p gm-content items::
  if [[ -n "${GM_TEST_DATABASE_URL:-}" ]]; then
    tests 1 "the hub: the smith sells with the coin burned, the forge charges the content's fee and refuses another, a preview moves nothing" -p gm-hub --test economy the_smith_sells
  else
    echo "note: GM_TEST_DATABASE_URL is not set: the hub's side of the smithy was not run"
  fi
fi
[[ "$DESKTOP" == 1 ]] || exit $status

# 2. A hub and a town.
: "${GM_TEST_DATABASE_URL:?--desktop needs GM_TEST_DATABASE_URL (a Postgres this run wipes)}"
[[ "${SKIP_BUILD:-}" == 1 ]] || cargo build --release -p gm-hub -p gm-server -p gm-client --locked -q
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
started() { # pid, name, log
  if ! kill -0 "$1" 2>/dev/null; then show "$3"; echo "FAIL: $2 did not start"; exit 1; fi
}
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
# Where a buyer stands (town.rs: the smith at -640 -32, the forge at -800 64):
# by the smith, out of the forge's reach; and at the forge, before the hearth's mouth.
BY_SMITH="-580,-32,25 180"
AT_FORGE="-780,64,25 180"
# (On the land: 72 east of the valley's smith facing him, and in his shed clear of the hearth.)
[[ "${LAND:-0}" == 1 ]] && { BY_SMITH="76279,74944,6505 180"; AT_FORGE="76024,75002,6505 248"; }
# (The operator adds to the purse a new character arrives with, journey.toml [start],
# START.md 4: nothing since 2026-12-24, so all of the 3 gold is the operator's.)
PURSE=300
START_PURSE="$(awk '$1 == "purse" { print $3; exit }' assets/content/journey.toml)"
[[ "$START_PURSE" =~ ^[0-9]+$ ]] || { echo "FAIL: journey.toml names no starter purse"; exit 1; }
# The smith's prices and the forge's fee are the content's (items.toml: a material's
# `price`, the `[[forge]]` rows; ECONOMY.md 12.2, the price ladder): what the screens must
# show is worked out from them, so that no amount is written into a step.
price_of() { awk -v id="\"$1\"" '$1 == "id" { t = $3 } t == id && $1 == "price" { print $3; exit }' assets/content/items.toml; }
fee_for() { awk -v e="$1" '/^\[\[forge\]\]/ { f = 1 } f && $1 == "edge" { edge = $3 } f && $1 == "fee" && e <= edge { print $3; exit }' assets/content/items.toml; }
IRON="$(price_of core/iron)"; OAK="$(price_of frame/oak)"; FEE="$(fee_for 40)"
for n in "$IRON" "$OAK" "$FEE"; do
  [[ "$n" =~ ^[0-9]+$ ]] || { echo "FAIL: items.toml names no price for iron or oak, or no fee for a craft of 40"; exit 1; }
done
# An amount of silver as the screens say it (WORDS.md 3.5: "2 gold 70 silver", "30 silver").
coins() { # silver
  local g=$(($1 / 100)) s=$(($1 % 100))
  if (( g > 0 && s > 0 )); then echo "$g gold $s silver"
  elif (( g > 0 )); then echo "$g gold"
  elif (( s > 0 )); then echo "$s silver"
  else echo "No coin"; fi
}
# The operator's hand: a place for a character made by a client, and coin.
place() { # character, spot
  local out="" placed=0
  for _ in $(seq 1 50); do
    # shellcheck disable=SC2086
    if out="$("${hub[@]}" --place "$1" town ${2% *} "${2#* }" 2>&1)"; then placed=1; break; fi
    sleep 0.2
  done
  [[ "$placed" == 1 ]] || { echo "$out" | tail -3; fail "$1 was not placed at $2"; return 1; }
}
quiet() { # log, label
  local first; first="$(/usr/bin/grep -a -m1 '^\[ERROR\]\|^EXCEPTION' "$1" || true)"
  if [[ -z "$first" ]]; then ok "$2: the client logged no error"; else fail "$2: the client logged an error: ${first:0:200}"; fi
}
# A screenshot at every `say shot NAME` of a running script, for a person to look at.
shots() { # log, pid, names...
  local log="$1" pid="$2" n=0; shift 2
  for name in "$@"; do
    if stamp "$log" "ui-script: shot $name" "$pid" > /dev/null; then
      sleep 0.8
      "${on[@]}" xwd -root -silent -out "$tmp/$name.xwd" 2>/dev/null \
        && ffmpeg -loglevel error -y -i "$tmp/$name.xwd" "$tmp/$name.png" 2>/dev/null && rm -f "$tmp/$name.xwd" && n=$((n + 1))
    fi
  done
  echo "$n"
}

desktop() {
  command -v Xvfb >/dev/null || { fail "--desktop needs Xvfb"; return; }
  Xvfb -displayfd 3 -screen 0 1920x1080x24 -nolisten tcp 3> "$tmp/display" > "$tmp/xvfb.log" 2>&1 &
  local xvfb=$!; pids+=("$xvfb")
  for _ in $(seq 1 100); do [[ -s "$tmp/display" ]] && break; kill -0 $xvfb 2>/dev/null || break; sleep 0.1; done
  [[ -s "$tmp/display" ]] || { show "$tmp/xvfb.log"; fail "Xvfb did not start"; return; }
  local disp; disp="$(head -1 "$tmp/display")"
  on=(env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "DISPLAY=:$disp")
  local client=("$ROOT/target/release/gm-client" --software --size 1920x1080 --settings "$tmp/settings.toml")
  printf 'hub = "127.0.0.1:%s"\nhub_cert = "%s"\nmute = true\n' "$hp" "$tmp/hub.der" > "$tmp/settings.toml"
  local login='wait screen login
expect "Account name: smithy@gm.test"
field #login.password
type a long password
key Enter
wait screen characters
click #roster.play'

  # 3. A new account and a character, by script; then the operator's hand.
  { cat <<'EOS'
wait screen login
click #login.tab.new_account
field #login.account
type smithy@gm.test
field #login.password
type a long password
field #login.password_again
type a long password
click #login.submit
EOS
    creation_steps Crafter soldier Soldier action; echo quit; } > "$tmp/new.ui"
  if (cd "$tmp/elsewhere" && "${on[@]}" timeout 120 "${client[@]}" --ui-script "$tmp/new.ui") > "$tmp/new.log" 2>&1; then
    ok "a new account and a character called Crafter, by script"
  else
    show "$tmp/new.log"; fail "the crafter was not made"; return
  fi
  place Crafter "$BY_SMITH" || return
  "${hub[@]}" --grant-coin Crafter $((PURSE - START_PURSE)) > "$tmp/grant.log" 2>&1 || { show "$tmp/grant.log"; fail "coin for the crafter"; return; }

  # 4. The shop: by the smith, E, iron and oak bought at the prices shown.
  { echo "$login"; cat <<EOS
wait screen game
expect #notice.prompt says "Smith"
say shot by-the-smith
sleep 2
key E
wait screen smithy
expect "You have $(coins $PURSE)"
expect "Cores"
expect "Gems"
expect #smithy.buy off
expect #smithy.essence off
click #smithy.shelf.core.core_iron
expect "The standard. What most things are made of."
expect "Price $(coins "$IRON")"
say shot shop
sleep 2
click #smithy.buy
expect "Bought: Iron. It is in your inventory."
expect "You have $(coins $((PURSE - IRON)))"
click #smithy.shelf.frame.frame_oak
expect "Price $(coins "$OAK")"
click #smithy.buy
expect "Bought: Oak. It is in your inventory."
expect "You have $(coins $((PURSE - IRON - OAK)))"
hover #smithy.shelf.gem.gem_opal
say shot shop-tooltip
sleep 2
click #smithy.close
wait screen game
quit
EOS
  } > "$tmp/shop.ui"
  local pid n
  (cd "$tmp/elsewhere" && exec "${on[@]}" timeout 180 "${client[@]}" --ui-script "$tmp/shop.ui") > "$tmp/shop.log" 2>&1 &
  pid=$!; pids+=("$pid")
  n="$(shots "$tmp/shop.log" $pid by-the-smith shop shop-tooltip)"
  if wait $pid && /usr/bin/grep -aq '^ui-script: ok' "$tmp/shop.log"; then
    ok "by script: the smith's wares by the smith, iron and oak bought at the prices shown, the purse $(coins $((IRON + OAK))) lighter ($n captures)"
  else
    show "$tmp/shop.log"; fail "the shop by script did not reach its end"; return
  fi
  quiet "$tmp/shop.log" "the desktop client, at the shop"

  # 5. The forge: at the hearth, E, the two parts in, what they make and the fee read,
  #    the sword forged, found in the inventory (the second one there: a new soldier
  #    arrives with a sword, START.md 4).
  place Crafter "$AT_FORGE" || return
  { echo "$login"; cat <<EOS
wait screen game
expect #notice.prompt says "Forge"
say shot at-the-forge
sleep 2
key E
wait screen forge
expect "2 parts in your inventory"
expect #forge.slot.core says "nothing"
expect #forge.make off
click #forge.part.core_iron
expect #forge.slot.core says "Iron"
expect "A craft needs one core and one mount."
click #forge.part.frame_oak
expect #forge.slot.frame says "Oak"
expect "Makes: Sword"
expect "Quality 40 of 250"
expect "Fee $(coins "$FEE")"
say shot forge
sleep 2
click #forge.make
expect "Forged: Sword. It is in your inventory."
expect "You have $(coins $((PURSE - IRON - OAK - FEE)))"
expect #forge.slot.core says "nothing"
say shot forged
sleep 2
click #forge.close
wait screen game
key I
wait screen inventory
wait #bag.item.sword.2
expect "Sword  Slash damage +4%"
say shot inventory
sleep 2
quit
EOS
  } > "$tmp/forge.ui"
  (cd "$tmp/elsewhere" && exec "${on[@]}" timeout 180 "${client[@]}" --ui-script "$tmp/forge.ui") > "$tmp/forge.log" 2>&1 &
  pid=$!; pids+=("$pid")
  n="$(shots "$tmp/forge.log" $pid at-the-forge forge forged inventory)"
  if wait $pid && /usr/bin/grep -aq '^ui-script: ok' "$tmp/forge.log"; then
    ok "by script: the forge at the hearth, iron and oak put in by a click each, a sword of 40 for a fee of $(coins "$FEE") forged, in the inventory ($n captures)"
  else
    show "$tmp/forge.log"; fail "the forge by script did not reach its end"; return
  fi
  quiet "$tmp/forge.log" "the desktop client, at the forge"

  # 6. The books: what the two parts and the forging cost is burned (18 silver on the price
  #    ladder of 2026-12-25, ECONOMY.md 12.2: iron 15, oak 1, the standard's fee 2; it was
  #    22 with oak at 5, and 40 while the fee was 20), nothing astray.
  local line; line="$("${hub[@]}" --audit 2>/dev/null | /usr/bin/grep -a "^audit:" || true)"
  [[ -n "$line" ]] || { fail "the hub's audit said nothing"; return; }
  echo "$line"
  equal "$(echo "$line" | sed -n 's/.* unsound=\([0-9-]*\).*/\1/p')" 0 "balances that disagree with the ledger"
  equal "$(echo "$line" | sed -n 's/.* burned=\([0-9]*\).*/\1/p')" "$((IRON + OAK + FEE))" "silver burned by the smith and the forge"
}
desktop
echo "captures and logs: $tmp"
exit $status
