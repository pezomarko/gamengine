#!/usr/bin/env bash
# The game pad's gate (docs/MODES.md 18; the PS4 port's pre-stage, Gate P: its part that a
# machine runs; the other part is a person at a real DualShock 4).
#
#   scripts/check-pad.sh             the tests: the dead zone and the curve, each control to
#                                    its action in each style, plug and unplug, the screens'
#                                    keys, the Linux backend on a sysfs of a test's own, the
#                                    pad's table in MODES.md 18, the Controls page with a pad,
#                                    the pad's input beside the keys', the bar's caps, the
#                                    toolkit's focus by a pad's arrows, the script's pad lines
#   scripts/check-pad.sh --desktop   also a virtual DualShock 4 made through /dev/uinput
#                                    (examples/virtual_pad.rs): read by the client's backend
#                                    through the kernel (an ignored test), then the windowed
#                                    client on a display of its own played with it. Offline:
#                                    its stick walks the body, Options opens the menu, the
#                                    d-pad and Cross open a page, its pointer and Cross another
#                                    (the Controls page, with its buttons and its settings),
#                                    Circle and Options lead back to the game, and it is pulled
#                                    out. In a zone joined directly (no hub, no database): R2
#                                    strikes, the bar names its controls, the stick walks; R2
#                                    shoots in Classic (nobody picked) and in First Person.
# --desktop needs a writable /dev/uinput, and Xvfb, or a display of its own named by
# PAD_DISPLAY=:N (never a person's: the run is refused on the session's own $DISPLAY). It is
# silent: the client's settings say mute and its sound is rendered to a file (--sound-dump),
# so no sound device is opened. Nothing is written to a pad but the virtual one's events.
# Environment: SKIP_BUILD=1 (use what BIN_DIR holds), BIN_DIR (default target/release),
# SKIP_TESTS=1, PAD_DISPLAY, KEEP=DIR (keep the logs and the pictures there).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/ports.sh
. scripts/ports.sh
DESKTOP=0
for a in "$@"; do
  case "$a" in
    --desktop) DESKTOP=1 ;;
    *) echo "check-pad: unknown argument $a"; exit 2 ;;
  esac
done
status=0
ok() { echo "OK: $*"; }
fail() { echo "FAIL: $*"; status=1; }
tests() { # at-least-N label, cargo test arguments: the tests must exist and pass
  local want="$1" label="$2" out n; shift 2
  out="$(cargo test -q "$@" 2>&1)" || { echo "$out" | tail -20; fail "$label"; return; }
  n="$(echo "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | sort -n | tail -1)"
  if [[ -n "$n" ]] && (( n >= want )); then ok "$label ($n tests)"
  else fail "$label: ${n:-no} tests ran, $want expected"; fi
}

# 1. The tests.
if [[ "${SKIP_TESTS:-}" != 1 ]]; then
  tests 11 "the pad: shape, edges, plug and unplug, the table by style, the screens, the backend" -p gm-client pad::
  tests 4 "the action map: the pad's rows, nothing done twice, its table in MODES.md 18" -p gm-client keys::tests::
  tests 2 "the Controls page with a pad, the menu by its focus" -p gm-client -- \
    menu::tests::the_controls_have_the_pad menu::tests::a_pad_works
  tests 1 "the toolkit's focus by a pad's arrows" -p gm-client ui::tests::a_pad_s_arrows
  tests 1 "the bar names a pad's controls" -p gm-client the_bar_names_a_pad
  tests 1 "a script's pad and its wait for a walk" -p gm-client a_script_plays_a_pad
  tests 1 "a pad's settings" -p gm-client settings::tests::a_pad
fi
[[ "$DESKTOP" == 1 ]] || exit $status

# 2. A virtual DualShock 4, through the kernel.
[[ -w /dev/uinput ]] || { fail "--desktop needs a writable /dev/uinput"; exit 1; }
BIN="${BIN_DIR:-target/release}"
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  cargo build --release -p gm-client --locked -q
  cargo build --release -p gm-server --locked -q
  cargo build --release -p gm-client --example virtual_pad --locked -q
fi
for b in "$BIN/gm-client" "$BIN/gm-server" "$BIN/examples/virtual_pad"; do
  [[ -x "$b" ]] || { fail "no $b (build it, or name BIN_DIR)"; exit 1; }
done
tests 1 "the kernel's virtual DualShock 4 is found, read, pulled out, found again" -p gm-client \
  -- --ignored the_kernel_reads_a_virtual_dualshock

tmp="${KEEP:-$(mktemp -d)}"; mkdir -p "$tmp"; tmp="$(cd "$tmp" && pwd)"
rm -f "$tmp"/*.log "$tmp"/*.wav "$tmp"/*.der "$tmp/display"
pids=()
cleanup() {
  kill "${pids[@]:-}" 2>/dev/null || true
  [[ -n "${KEEP:-}" ]] || rm -rf "$tmp"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
show() { echo "--- the end of $(basename "$1"):"; sed 's/\x1b\[[0-9;]*m//g' "$1" 2>/dev/null | tail -"${2:-12}" || true; }

# A display of its own: what the virtual pad does never reaches a person's desktop.
if [[ -n "${PAD_DISPLAY:-}" ]]; then
  [[ "$PAD_DISPLAY" != "${DISPLAY:-none}" ]] || { fail "PAD_DISPLAY is the session's own display"; exit 1; }
  disp="$PAD_DISPLAY"
else
  command -v Xvfb >/dev/null || { fail "--desktop needs Xvfb, or PAD_DISPLAY=:N of a display of its own"; exit 1; }
  Xvfb -displayfd 3 -screen 0 1280x720x24 -nolisten tcp 3> "$tmp/display" > "$tmp/xvfb.log" 2>&1 &
  pids+=("$!")
  for _ in $(seq 1 100); do [[ -s "$tmp/display" ]] && break; sleep 0.1; done
  [[ -s "$tmp/display" ]] || { show "$tmp/xvfb.log"; fail "Xvfb did not start"; exit 1; }
  disp=":$(head -1 "$tmp/display")"
fi
printf 'mute = true\nno_music = true\n' > "$tmp/settings.toml"
client=(env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "DISPLAY=$disp" "$BIN/gm-client" --software --pad
  --size 1280x720 --settings "$tmp/settings.toml" --shots "$tmp")

# One run: the client with a UI script, the virtual pad playing a timeline beside it (each
# side waits for the other's word in the client's log), then the log read.
play() { # name, UI script, timeline, client arguments...
  local name="$1" script="$2" timeline="$3" log="$tmp/$1.log"; shift 3
  printf '%s\n' "$script" > "$tmp/$name.ui"
  printf '%s\n' "$timeline" > "$tmp/$name.timeline"
  timeout 180 "${client[@]}" --ui-script "$tmp/$name.ui" --sound-dump "$tmp/$name.wav" "$@" > "$log" 2>&1 &
  local client_pid=$!; pids+=("$client_pid")
  if ! timeout 170 "$BIN/examples/virtual_pad" < "$tmp/$name.timeline" > "$tmp/$name.pad.log" 2>&1; then
    show "$tmp/$name.pad.log" 4; fail "$name: the virtual pad's timeline did not run through"
  fi
  wait "$client_pid" || true
  if /usr/bin/grep -aq '^ui-script: ok' "$log"; then ok "$name: the client played the script through with the pad"
  else show "$log"; fail "$name: the client did not reach the script's end"; fi
  /usr/bin/grep -aq 'pad: .*DualShock 4.* plugged in' "$log" && ok "$name: the client found the DualShock 4" \
    || fail "$name: the client never said it found the pad"
  /usr/bin/grep -aq 'pad: pulled out' "$log" && ok "$name: the client saw it pulled out" \
    || fail "$name: the client never saw the pad go"
  if /usr/bin/grep -a '^\[ERROR\]' "$log" | head -1 | /usr/bin/grep -q .; then
    fail "$name: the client logged an error: $(/usr/bin/grep -a -m1 '^\[ERROR\]' "$log" | cut -c1-200)"
  fi
}

# 3. Offline: the walk, the menu by the focus, a page by the pointer, the way back.
L="$tmp/offline.log"
play offline "step the pad walks the body
wait screen game
say at the game
wait moved 150 30
say walked
step Options, the d-pad and Cross
wait screen menu
say at the menu
wait screen settings
say at the settings
step the pointer and Cross
wait screen menu
hover #menu.keys
say pointed
wait screen keys
expect \"R2\"
expect \"R1+Square\"
expect #keys.pad_look
say at the keys
shot pad-controls
step Circle and Options lead back
wait screen menu
wait screen game
say back in the game
step pulled out
sleep 1.5
wait frames 10
quit" "wait $L ui-script: at the game
wait $L plugged in
stick left 0 -1
wait $L ui-script: walked
stick left 0 0
sleep 0.3
down options
sleep 0.15
up options
wait $L ui-script: at the menu
sleep 0.3
down down
sleep 0.15
up down
sleep 0.3
down cross
sleep 0.15
up cross
wait $L ui-script: at the settings
sleep 0.3
down circle
sleep 0.15
up circle
wait $L ui-script: pointed
stick left 0.3 0
sleep 0.15
stick left 0 0
sleep 0.4
down cross
sleep 0.15
up cross
wait $L ui-script: shot pad-controls
sleep 0.3
down circle
sleep 0.15
up circle
sleep 0.5
down options
sleep 0.15
up options
wait $L ui-script: back in the game
unplug
sleep 2" --offline

# 4. In a zone joined directly: a strike, the bar's caps, a walk.
draw_ports zp 1
"$BIN/gm-server" --map assets/maps/built/arena.bsp --listen 127.0.0.1:$zp --cert-out "$tmp/zone.der" \
  > "$tmp/zone-server.log" 2>&1 &
pids+=("$!")
for _ in $(seq 1 100); do
  [[ -s "$tmp/zone.der" ]] && /usr/bin/grep -aq "zone running" "$tmp/zone-server.log" && break
  sleep 0.2
done
[[ -s "$tmp/zone.der" ]] || { show "$tmp/zone-server.log"; fail "the zone did not come up"; exit 1; }
L="$tmp/zone.log"
play zone "step in the zone
wait screen game
expect #hud.hp
say in the zone
step R2 strikes
wait stance me windup 20
say struck
expect \"R2\"
expect \"R1+Square\"
shot pad-hud
step the stick walks
wait moved 100 20
say walked
step pulled out
sleep 1.5
wait frames 10
quit" "wait $L ui-script: in the zone
wait $L plugged in
sleep 0.3
trigger r2 1
sleep 0.3
trigger r2 0
wait $L ui-script: struck
stick left 0 -1
wait $L ui-script: walked
stick left 0 0
unplug
sleep 2" --map assets/maps/built/arena.bsp --connect 127.0.0.1:$zp --cert "$tmp/zone.der" --name padcheck --build blade

# 5. The other two styles' first move on R2: Classic with nobody picked (no key waits for a
#    click while the pad is the hands' last: MODES.md 18) and First Person; each shoots.
for build in frostweaver musketeer; do
  L="$tmp/zone-$build.log"
  play "zone-$build" "wait screen game
expect #hud.hp
say in the zone
wait bolt 20
say shot
sleep 1.5
wait frames 10
quit" "wait $L ui-script: in the zone
wait $L plugged in
sleep 0.3
trigger r2 1
sleep 0.4
trigger r2 0
wait $L ui-script: shot
unplug
sleep 1" --map assets/maps/built/arena.bsp --connect 127.0.0.1:$zp --cert "$tmp/zone.der" --name "pad$build" --build "$build"
done

exit $status
