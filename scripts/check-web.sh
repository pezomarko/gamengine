#!/usr/bin/env bash
# Web gate (docs/WEB.md 8, PLAN.md 11.8 Phase 8): the browser client.
#
#   scripts/check-web.sh                     build both .wasm, gate their sizes, run the
#                                            transport tests (QUIC and WebTransport in one zone)
#   scripts/check-web.sh --browser           also: an arena zone with a web listener, 15 native
#                                            duelist bots and headless Chromium playing by script,
#                                            once per build (WebGPU, WebGL2); then the page as a
#                                            phone's touch screen, fingers on its controls (WEB.md 3.5);
#                                            the town's tiles twice; the country's Gateway on each
#                                            build, a run of 100 m (WORLD.md 8, "The land in a browser")
#   scripts/check-web.sh --browser --software   the same on Chromium's software GPU (CI): the
#                                            frame rate is reported, not gated
#   scripts/check-web.sh --browser --hub     also the whole path: a hub with a web listener, a
#                                            town of 48 bots wearing uploaded avatars, the browser
#                                            logging in, fetching the models into its cache under
#                                            a cap smaller than they are, a second visit served
#                                            from the cache, and a travel to the arena. Needs
#                                            GM_TEST_DATABASE_URL (a Postgres this run wipes).
# Environment: SECS (default 40), SKIP_BUILD=1, CHROME (default chromium), KEEP=DIR (keep logs
# and screenshots there), PHONE_ONLY=1 (with --browser: the phone's part alone, on the build that
# is there), PHONE_THROTTLE=N (the phone's page on a processor N times slower), LAND_ONLY=1 (with
# --browser: the land's pages alone, on the build that is there).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/ports.sh
. scripts/ports.sh
BROWSER=0; SOFTWARE=0; HUB=0
for a in "$@"; do
  case "$a" in
    --browser) BROWSER=1 ;;
    --software) SOFTWARE=1 ;;
    --hub) HUB=1 ;;
    *) echo "check-web: unknown argument $a"; exit 2 ;;
  esac
done
[[ "$HUB" == 1 && "$BROWSER" != 1 ]] && { echo "check-web: --hub needs --browser"; exit 2; }
SECS="${SECS:-40}"
budget() { awk -v sec="[$1]" -v key="$2" '/^\[/{s=$1} s==sec && $1==key {print $3; exit}' budgets.toml; }
status=0
# A check whose value or bound is missing fails: an empty string is not a zero.
number() { [[ "$1" =~ ^[0-9]+(\.[0-9]+)?$ ]]; }
check_max() { # value max label
  local v="${1%.*}" m="$2" l="$3"
  if ! number "$1" || ! number "$2"; then echo "FAIL: $l: no number to check ('$1' against '$2')"; status=1
  elif (( v > m )); then echo "FAIL: $l $v exceeds $m"; status=1; else echo "OK: $l $v within $m"; fi
}
check_min() { # value min label
  local v="${1%.*}" m="$2" l="$3"
  if ! number "$1" || ! number "$2"; then echo "FAIL: $l: no number to check ('$1' against '$2')"; status=1
  elif (( v < m )); then echo "FAIL: $l $v is under $m"; status=1; else echo "OK: $l $v at least $m"; fi
}

ONE_PART=0; [[ "${PHONE_ONLY:-}" == 1 || "${LAND_ONLY:-}" == 1 ]] && ONE_PART=1
if [[ "$ONE_PART" != 1 ]]; then
# 1. Nothing that only compiles for the browser may tell the time through std: it builds and
#    then panics at run time (WEB.md 3.3).
#    The crates the client links are in the search; what is native-only by its cfg is listed.
if /usr/bin/grep -rnE 'std::time::(Instant|SystemTime)|use std::time::\{[^}]*(Instant|SystemTime)' \
     crates/gm-client/src crates/gm-core/src crates/gm-bsp/src crates/gm-model/src crates/gm-hub-proto/src \
     crates/gm-land/src crates/gm-content/src \
     crates/gm-net/src/{bits,client,control,input,quant,snapshot,lib}.rs --include='*.rs' \
     | /usr/bin/grep -vE 'gm-client/src/(headless|net/native|cache/disk|sound/device)\.rs|gm-client/src/pose/|gm-client/src/cache\.rs.*SystemTime|gm-client/src/hub\.rs|gm-hub-proto/src/(token|client)\.rs|gm-hub-proto/src/protocol\.rs.*std::time::SystemTime::now\(\)'; then
  echo "FAIL: std::time::Instant / SystemTime in code the browser build compiles (use web_time)"; status=1
else
  echo "OK: no std clock in the code the browser build compiles"
fi

# 2. Build and gate the download.
mkdir -p target # a fresh runner has built nothing yet: the log needs its directory
[[ "${SKIP_BUILD:-}" == 1 && -f target/web/gm-client-webgpu_bg.wasm ]] || scripts/build-web.sh > target/web-build.log 2>&1 \
  || { tail -30 target/web-build.log; echo "FAIL: the web build"; exit 1; }
size() { stat -c %s "$1"; }
packed() { if command -v brotli >/dev/null 2>&1; then brotli -q 11 -c "$1" | wc -c; else gzip -9 -c "$1" | wc -c; fi; }
loader=$(( $(size target/web/boot.js) + $(size target/web/index.html) ))
for name in webgpu webgl; do
  wasm="target/web/gm-client-${name}_bg.wasm"
  check_max "$(size "$wasm")" "$(budget web max_${name}_wasm_bytes)" "$name wasm bytes"
  check_max "$(packed "$wasm")" "$(budget web max_${name}_packed_bytes)" "$name wasm packed bytes"
  check_max "$(( $(size target/web/gm-client-$name.js) + loader ))" "$(budget web max_js_bytes)" "$name JavaScript bytes (glue + loader + page)"
done
# SIZES_ONLY=1: the download gated, nothing run (the fast lane of ci.yml).
[[ "${SIZES_ONLY:-}" == 1 ]] && exit $status

# 3. The transports without a browser: a WebTransport session carries what a QUIC connection
#    carries, and a zone takes clients of both kinds at once.
tests() { # label, cargo test arguments: the tests must exist and pass
  local label="$1" out; shift
  out="$(cargo test -q "$@" 2>&1)" || { echo "$out" | tail -20; echo "FAIL: $label"; status=1; return; }
  if /usr/bin/grep -qE 'test result: ok\. [1-9][0-9]* passed' <<<"$out"; then
    echo "OK: $label ($(/usr/bin/grep -oE '[0-9]+ passed' <<<"$out" | sed -n 1p))"
  else
    echo "FAIL: $label ran no test"; status=1
  fi
}
tests "a WebTransport session carries streams and datagrams" -p gm-net --features web link::
tests "QUIC and WebTransport clients share a zone" -p gm-server --test loopback

fi
[[ "$BROWSER" == 1 ]] || exit $status

# 4. The acceptance run: a browser client and native clients in the same zone.
command -v node >/dev/null || { echo "check-web: --browser needs node"; exit 1; }
[[ "${SKIP_BUILD:-}" == 1 || "$ONE_PART" == 1 ]] || cargo build --release -p gm-server -p gm-bot --locked -q
tmp="${KEEP:-$(mktemp -d)}"; mkdir -p "$tmp"
pids=()
cleanup() {
  kill $SERVER_PID $HTTP_PID $BOTS_PID "${pids[@]:-}" 2>/dev/null || true
  [[ -n "${KEEP:-}" ]] || rm -rf "$tmp"
}
SERVER_PID=; HTTP_PID=; BOTS_PID=
trap cleanup EXIT
draw_ports http
# The page as it was built, served from a directory of this run's own with this run's
# config.json: the build's directory is left as it is (a run that is interrupted leaves
# no test configuration behind in what a deployment copies).
mkdir -p "$tmp/web"; rm -f "$tmp/web"/*
ln -s "$ROOT"/target/web/* "$tmp/web/"; rm -f "$tmp/web/config.json"
echo '{"hub": null, "hub_cert_sha256": null, "dev": true}' > "$tmp/web/config.json"
# (Python's own server with a listen queue of 128, not its default 5: a land page's burst of
# connections had one refused now and then, the page's palette among them, which ends a start.)
(cd "$tmp/web" && exec python3 -c 'import http.server as h, sys
h.ThreadingHTTPServer.request_queue_size = 128
h.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), h.SimpleHTTPRequestHandler).serve_forever()' "$http" >/dev/null 2>&1) &
HTTP_PID=$!
MAX_BPS="$(budget net max_bytes_per_player_s)"

run() { # build name, query flag
  local build="$1" extra="$2" port; draw_ports port 2
  local log="$tmp/zone-$build.log"
  target/release/gm-server --map assets/maps/built/arena.bsp --listen 127.0.0.1:$port --cert-out "$tmp/cert.der" \
    --web-listen 127.0.0.1:$((port + 1)) --web-info-out "$tmp/web.json" --report-secs 5 > "$log" 2>&1 &
  SERVER_PID=$!
  sleep 1.5
  target/release/gm-bot --connect 127.0.0.1:$port --cert "$tmp/cert.der" --map assets/maps/built/arena.bsp \
    --bots 15 --secs $((SECS + 12)) --behaviour duelist --builds ironclad,blade,frostweaver,shade --teams 1,2 > "$tmp/bots-$build.log" 2>&1 &
  BOTS_PID=$!
  sleep 2
  local url hash
  url="$(sed -n 's/.*"url": "\([^"]*\)".*/\1/p' "$tmp/web.json")"
  hash="$(sed -n 's/.*"cert_sha256": "\([^"]*\)".*/\1/p' "$tmp/web.json")"
  local page="http://127.0.0.1:$http/?connect=$url&cert=$hash&map=arena&name=browser&build=frostweaver&team=1&script=fight&report=1&third-person=1&seconds=$SECS$extra"
  local soft=(); [[ "$SOFTWARE" == 1 ]] && soft=(--software)
  timeout $((SECS + 120)) node scripts/web-run.mjs --url "$page" --seconds "$SECS" --screenshot "$tmp/browser-$build.png" --at $((SECS / 2)) \
    ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$tmp/browser-$build.log" 2>&1 || true
  sleep 1
  kill $BOTS_PID 2>/dev/null || true
  kill -INT $SERVER_PID 2>/dev/null || true; wait $SERVER_PID 2>/dev/null || true
  local done_line leave
  done_line="$(/usr/bin/grep -a '^GM-DONE' "$tmp/browser-$build.log" | tail -1 || true)"
  if [[ -z "$done_line" ]]; then
    tail -15 "$tmp/browser-$build.log"; echo "FAIL: the $build build did not finish its run"; status=1; return
  fi
  echo "$build: $done_line"
  # What the client itself called an error: a browser shows it in its console and plays on.
  if /usr/bin/grep -aq '^\[ERROR\]\|^EXCEPTION' "$tmp/browser-$build.log"; then
    echo "FAIL: the $build build logged an error: $(/usr/bin/grep -a -m1 '^\[ERROR\]\|^EXCEPTION' "$tmp/browser-$build.log" | cut -c1-200)"; status=1
  else
    echo "OK: the $build build logged no error"
  fi
  leave="$(sed 's/\x1b\[[0-9;]*m//g' "$log" | /usr/bin/grep -a 'session at leave' | /usr/bin/grep -a 'name=browser' | tail -1 || true)"
  echo "$build: zone: $(echo "$leave" | sed -n 's/.*\(entity=[0-9]*.*\)/\1/p')"
  f() { echo "$done_line" | sed -n "s/.* $1=\([0-9.A-Za-z]*\).*/\1/p"; }
  z() { echo "$leave" | sed -n "s/.* $1=\([0-9.a-z]*\).*/\1/p"; }
  local want_backend="BrowserWebGpu"; [[ "$build" == webgl ]] && want_backend="Gl"
  [[ "$(f backend)" == "$want_backend" ]] && echo "OK: $build draws through $(f backend)" \
    || { echo "FAIL: $build drew through $(f backend), not $want_backend"; status=1; }
  [[ "$(z web)" == "true" ]] && echo "OK: the zone saw it as a WebTransport session" \
    || { echo "FAIL: the zone has no WebTransport session named browser"; status=1; }
  check_min "$(( $(f snapshots) / SECS ))" "$(budget web min_snapshots_per_s)" "$build snapshots per second"
  check_max "$(f unexplained)" "$(( SECS / 10 + 1 ))" "$build unexplained corrections (netcode budget: one per 10 s)"
  # Neither a blow given nor one taken is a fighter that never got to the fight, and no fault
  # of the browser's: said, with where it stood, before the two lines it turns red.
  if [[ "$(z damage_dealt)" == 0 && "$(z damage_taken)" == 0 ]]; then
    echo "MET NOBODY: $build's fighter ended at $(echo "$done_line" | sed -n 's/.* pos=\([-0-9,]*\).*/\1/p'), looking $(f yaw), health $(f health): where it got stuck is the page's fight script's (fight_input)"
  fi
  check_min "$(z damage_dealt)" 1 "$build damage dealt by the browser client"
  check_min "$(z damage_taken)" 1 "$build damage taken by the browser client"
  check_max "$(( $(z udp_tx_bytes) / SECS ))" "$MAX_BPS" "$build zone -> browser UDP bytes/s"
  check_max "$(( $(z udp_rx_bytes) / SECS ))" "$MAX_BPS" "$build browser -> zone UDP bytes/s"
  check_max "$(f wasm_memory_bytes)" "$(budget web max_wasm_memory_bytes)" "$build wasm memory bytes"
  check_max "$(f first_frame_ms)" "$(budget web max_first_frame_ms)" "$build ms to the first frame"
  # The world's tiles (WEB.md 4.1) come in behind the frames: all of the map's by the end.
  echo "$build art: $(f art_here) of $(f art_wanted) files here ($(f art_hi) of the level above), $(f art_here_bytes) bytes, $(f art_net_bytes) of them over the network"
  check_min "$(f art_wanted)" 1 "$build files of tiles the arena asked for"
  check_min "$(f art_here)" "$(f art_wanted)" "$build files of tiles that came"
  if [[ "$SOFTWARE" == 1 ]]; then
    echo "note: $build fps $(f fps) on the software GPU (not gated)"
  else
    check_min "$(f fps)" "$(budget web min_fps)" "$build frames per second"
  fi
}
if [[ "$ONE_PART" != 1 ]]; then
  run webgpu ""
  run webgl "&gl=1"
fi

# 4b. A phone (WEB.md 3.5): the page as a touch screen of a Galaxy S23 held sideways,
#     the WebGL2 build (a phone's Firefox has no WebGPU), the offline arena, and fingers
#     on the controls: the stick walks the body, a swipe turns the camera, the UI is drawn
#     at the scale the device's pixel ratio asks for. The fingers are played by the frames
#     the client draws and each is judged by a report made after it, so the frame rate of a
#     software GPU decides how long this takes and nothing else.
phone() {
  local page="http://127.0.0.1:$http/?offline=1&map=arena&report=1&gl=1"
  local soft=(); [[ "$SOFTWARE" == 1 ]] && soft=(--software)
  timeout 260 node scripts/web-run.mjs --url "$page" --seconds 180 --mobile --touch 4 \
    ${PHONE_THROTTLE:+--throttle "$PHONE_THROTTLE"} --screenshot "$tmp/browser-phone.png" ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$tmp/browser-phone.log" 2>&1 || true
  local first stick swipe done_line
  first="$(/usr/bin/grep -a '^GM-STATS' "$tmp/browser-phone.log" | head -1 || true)"
  stick="$(sed -n 's/^web-run: stick //p' "$tmp/browser-phone.log" | tail -1)"
  swipe="$(sed -n 's/^web-run: swipe //p' "$tmp/browser-phone.log" | tail -1)"
  done_line="$(sed -n 's/^web-run: flick //p' "$tmp/browser-phone.log" | tail -1)"
  if [[ -z "$first" || -z "$stick" || -z "$swipe" || -z "$done_line" ]]; then
    tail -15 "$tmp/browser-phone.log"; echo "FAIL: the phone run did not finish (or reported nothing)"; status=1; return
  fi
  echo "phone: $done_line"
  if /usr/bin/grep -aq '^\[ERROR\]\|^EXCEPTION' "$tmp/browser-phone.log"; then
    echo "FAIL: the phone run logged an error: $(/usr/bin/grep -a -m1 '^\[ERROR\]\|^EXCEPTION' "$tmp/browser-phone.log" | cut -c1-200)"; status=1
  fi
  f() { echo "$2" | sed -n "s/.* $1=\([-0-9.,A-Za-z]*\).*/\1/p"; }
  /usr/bin/grep -aq '^web-run: touched' "$tmp/browser-phone.log" && echo "OK: the fingers were played" \
    || { echo "FAIL: web-run never played the fingers"; status=1; }
  [[ "$(f touch "$done_line")" == 1 ]] && echo "OK: the client saw the fingers" \
    || { echo "FAIL: the client saw no finger (touch=$(f touch "$done_line"))"; status=1; }
  [[ "$(f ui_scale "$done_line")" == 3 ]] && echo "OK: the UI is drawn at scale 3 on the phone" \
    || { echo "FAIL: the UI is at scale $(f ui_scale "$done_line") on the phone, not 3"; status=1; }
  # Before any finger (the first report comes before the touch at 6 s): the page's coarse
  # pointer alone has the client drawing for a finger, so the characters are not tiny
  # until the first tap (WEB.md 3.5, 2026-10-08 night).
  [[ "$(f touch "$first")" == 1 && "$(f ui_scale "$first")" == 3 ]] && echo "OK: the UI is a finger's (scale 3) from the first frame" \
    || { echo "FAIL: before the first tap the UI was touch=$(f touch "$first") at scale $(f ui_scale "$first"), not a finger's at 3"; status=1; }
  # A swipe over 0.3 of 892 CSS pixels is 268 x 3 counts (touch.rs LOOK_GAIN) x 0.066 degrees
  # (settings.rs DEFAULT_SENSITIVITY): 53 degrees, to the right a smaller yaw. It read 40 until
  # 2026-12-24, when a run's end cut the swipe short.
  turned() { # from, to, degrees wanted, what
    local by; by="$(awk -v a="$1" -v b="$2" 'BEGIN { if (a == "" || b == "") print "nothing"; else { d = (b - a) % 360; if (d > 180) d -= 360; if (d <= -180) d += 360; print d } }')"
    if [[ "$by" != nothing ]] && awk -v d="$by" -v w="$3" 'BEGIN { exit !(d >= w - 4 && d <= w + 4) }'; then
      echo "OK: $4 turned the camera by $by degrees ($1 to $2)"
    else
      echo "FAIL: $4 turned the camera by $by degrees (yaw '$1' then '$2'), not by $3"; status=1
    fi
  }
  # A phone is never sent the level above the base chain: its art budget is counted
  # without it (budgets.toml [art], CONTENT.md 15.2).
  echo "phone art: $(f art_here "$done_line") of $(f art_wanted "$done_line") files, $(f art_net_bytes "$done_line") bytes over the network"
  check_max "$(f art_hi "$done_line")" 0 "phone: files of the desktop tier (*.hi.gmt)"
  check_min "$(f art_here "$done_line")" "$(f art_wanted "$done_line")" "phone: files of tiles that came"
  check_max "$(f art_net_bytes "$done_line")" "$(( 33 * 43696 ))" "phone: bytes of tiles over the network (the whole base tier is this)"
  turned "$(f yaw "$stick")" "$(f yaw "$swipe")" -53 "the swipe"
  turned "$(f yaw "$swipe")" "$(f yaw "$done_line")" 53 "the swipe back within a frame"
  # On the floor plan: the first report may be of a body still landing.
  local walked; walked="$(awk -v a="$(f pos "$first")" -v b="$(f pos "$stick")" 'BEGIN { split(a, p, ","); split(b, q, ","); printf "%.0f", sqrt((q[1] - p[1])^2 + (q[2] - p[2])^2) }')"
  check_min "$walked" 64 "units the stick walked the body ($(f pos "$first") to $(f pos "$stick"))"
  # The page's keyboard box (WEB.md 3.6): told of a field holding "ab" it takes the focus
  # and the value; a correction to "abc", a backspace and Enter reach the client's queue as
  # text, key, key; told the field is gone it lets the keyboard go, emptied.
  local keyboard; keyboard="$(/usr/bin/grep -a '^web-run: keyboard' "$tmp/browser-phone.log" | tail -1 || true)"
  [[ "$keyboard" == 'web-run: keyboard focused ab ["tc","kBackspace","kEnter"] let go empty' ]] \
    && echo "OK: the page's box relays the phone's keyboard" \
    || { echo "FAIL: the page's keyboard box: ${keyboard:-nothing reported}"; status=1; }
  # The way to fullscreen (WEB.md 3.7): a strip beside the picture, a finger wide and never
  # over it, and a tap on it makes the picture the whole screen.
  el() { sed -n "s/^web-run: element $1 $2 \([-0-9]* [-0-9]* [-0-9]* [-0-9]*\) .*/\1/p" "$tmp/browser-phone.log" | tail -1; }
  local cx cy cw ch sx sy sw sh fx fy fw fh vx vy vw vh
  read -r cx cy cw ch <<<"$(el beside gm-canvas)" || true
  read -r sx sy sw sh <<<"$(el beside fullscreen)" || true
  if [[ -n "${sh:-}" && -n "${ch:-}" ]] && (( cx + cw <= sx && sw >= 44 && sh >= 44 )); then
    echo "OK: the way to fullscreen stands beside the picture (at $sx, $sw wide; the picture ends at $((cx + cw)))"
  else
    echo "FAIL: the way to fullscreen ($(el beside fullscreen)) is not beside the picture ($(el beside gm-canvas))"; status=1
  fi
  read -r fx fy fw fh <<<"$(el fullscreen gm-canvas)" || true
  read -r vx vy vw vh <<<"$(el fullscreen view)" || true
  if /usr/bin/grep -aq '^web-run: element fullscreen view .*"fullscreen"' "$tmp/browser-phone.log" && [[ -z "$(el fullscreen fullscreen)" ]] \
     && [[ "$fx $fy $fw $fh" == "$vx $vy $vw $vh" ]]; then
    echo "OK: a tap on it makes the picture the whole screen ($fw by $fh)"
  else
    echo "FAIL: after a tap on it the picture is ${fx:-?} ${fy:-?} ${fw:-?} ${fh:-?} of a screen of ${vw:-?} ${vh:-?}, the strip '$(el fullscreen fullscreen)'"; status=1
  fi
}
[[ "${LAND_ONLY:-}" == 1 ]] || phone

# The browser's store of tiles (WEB.md 4.1): a second visit with the same profile fetches
# none. The town, offline, twice.
art_twice() {
  local page="http://127.0.0.1:$http/?map=town&seconds=12&gl=1" soft=() visit line
  [[ "$SOFTWARE" == 1 ]] && soft=(--software)
  af() { echo "$2" | sed -n "s/.* $1=\([-0-9.,A-Za-z]*\).*/\1/p"; }
  for visit in first second; do
    timeout 150 node scripts/web-run.mjs --url "$page" --seconds 40 --profile "$tmp/art-profile" \
      ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$tmp/browser-art-$visit.log" 2>&1 || true
    line="$(/usr/bin/grep -a '^GM-DONE' "$tmp/browser-art-$visit.log" | tail -1 || true)"
    if [[ -z "$line" ]]; then
      tail -15 "$tmp/browser-art-$visit.log"; echo "FAIL: the $visit visit to the town reported nothing"; status=1; return
    fi
    echo "art, $visit visit: $(af art_here "$line") of $(af art_wanted "$line") files, $(af art_here_bytes "$line") bytes, $(af art_net_bytes "$line") over the network; first frame $(af first_frame_ms "$line") ms"
    check_min "$(af art_wanted "$line")" 1 "$visit visit: files of tiles the town asked for"
    check_min "$(af art_here "$line")" "$(af art_wanted "$line")" "$visit visit: files of tiles that came"
    # The town is the map a newcomer enters, with its tiles and its scenery: its first
    # frame has a budget of its own, and the stages before it are printed (WEB.md 9.1), so
    # that a run over it says which one grew.
    echo "art, $visit visit: the stages, ms from navigation: $(echo "$line" | sed -n 's/.* marks=\([^ ]*\).*/\1/p')"
    check_max "$(af first_frame_ms "$line")" "$(budget web max_town_first_frame_ms)" "$visit visit: ms to the town's first frame"
    if [[ "$visit" == first ]]; then
      check_min "$(af art_net_bytes "$line")" 1 "first visit: bytes of tiles over the network"
    else
      check_max "$(af art_net_bytes "$line")" 0 "second visit: bytes of tiles over the network (the store had them)"
    fi
  done
}
[[ "$ONE_PART" == 1 ]] || art_twice

# 4d. The land (WORLD.md 8, "The land in a browser"): the country's Gateway offline on each
#     build, the body running 100 m north (a route of one place): its first frame with the
#     land under the body within the first frame's line, no tile left out of the world, no
#     land's file that failed to come, the body where the run ends. About 20 s a build.
#     Then two more of the land's standard views each build (WORLD.md 11, 2026-12-27): the
#     valley's Green from under the arch (V03) and the City's Great Square at the Bell Tower
#     (Y05), a short walk from each. Every page says its frames once it has settled (the
#     seconds from the sixth on: the least frame rate and the worst 99th percentile of a
#     second) and the module's memory, held to [web] max_wasm_memory_bytes.
# The Gateway: the valley's first `first` spawn, where a newcomer arrives, read from its
# places' table as `X,Y,Z,YAW` (units, degrees). Since 2026-12-31 it stands inside the
# monastery's wall (WORLD.md 16), and the run goes up the Yard and through its north gap onto
# the rings' terrace, as it went in the heart.
first_spawn() {
  awk 'BEGIN { RS = "}" } /"classname" "gm_spawn"/ && /"first" "1"/ {
    match($0, /"origin" "[^"]*"/); split(substr($0, RSTART + 10, RLENGTH - 11), o, " ")
    a = 90; if (match($0, /"angle" "[^"]*"/)) a = substr($0, RSTART + 9, RLENGTH - 10)
    printf "%s,%s,%s,%s\n", o[1], o[2], o[3], a; exit }' assets/land/valley/entities.map.txt
}
GATEWAY="$(first_spawn)"
GATEWAY_X="$(echo "$GATEWAY" | cut -d, -f1)"; GATEWAY_Y="$(echo "$GATEWAY" | cut -d, -f2)"
land_page() { # BUILD EXTRA [NAME START ROUTE]: the Gateway's run without NAME
  local build="$1" extra="$2" name="${3:-gateway}" start="${4:-$GATEWAY}" route="${5:-$GATEWAY_X,$((GATEWAY_Y + 3200))}"
  local soft=() cpu="" line log="$tmp/browser-land-${3:+$3-}$build"
  [[ "$SOFTWARE" == 1 ]] && { soft=(--software); cpu="&land-cpu=1"; }
  if [[ -z "${3:-}" && -z "$GATEWAY_Y" ]]; then
    echo "FAIL: no first spawn in assets/land/valley/entities.map.txt"; status=1; return
  fi
  if [[ ! -f target/web/assets/lands/country/land.gmlm ]]; then
    echo "FAIL: the site carries no land country (scripts/build-web.sh builds and copies it)"; status=1; return
  fi
  local most=16 walk=""; [[ -n "${3:-}" ]] || { most=100; walk="&walk-seconds=16"; }
  local page="http://127.0.0.1:$http/?land=country&start=$start&route=$route&seconds=$most$walk&report=1$cpu$extra"
  timeout 170 node scripts/web-run.mjs --url "$page" --seconds "$most" --screenshot "$log.png" --at 14 \
    ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$log.log" 2>&1 || true
  line="$(/usr/bin/grep -a '^GM-DONE' "$log.log" | tail -1 || true)"
  if [[ -z "$line" ]]; then
    tail -15 "$log.log"; echo "FAIL: the $build build's land page ($name) reported nothing"; status=1; return
  fi
  lf() { echo "$line" | sed -n "s/.* $1=\([-0-9.,A-Za-z]*\).*/\1/p"; }
  local settled
  settled="$(/usr/bin/grep -a '^GM-STATS' "$log.log" | tail -n +6 | awk '{ for (i = 1; i <= NF; i++) { split($i, kv, "=");
      if (kv[1] == "fps" && (lo == "" || kv[2] < lo)) lo = kv[2]; if (kv[1] == "frame_ms_p99" && kv[2] > p) p = kv[2] } }
    END { printf "%s fps at the least, %s ms the worst p99 of a second", lo == "" ? "no" : lo, p == "" ? "no" : p }')"
  echo "land, $build, $name: first frame $(lf first_frame_ms) ms, $(lf land_held) tiles held, $(lf land_net_bytes) bytes of land over the network, the body at $(lf at); settled $settled; wasm memory $(lf wasm_memory_bytes) bytes"
  check_max "$(lf wasm_memory_bytes)" "$(budget web max_wasm_memory_bytes)" "land, $build, $name: the module's memory, bytes"
  local want_backend="BrowserWebGpu"; [[ "$build" == webgl ]] && want_backend="Gl"
  [[ "$(lf backend)" == "$want_backend" ]] && echo "OK: the land's $build page ($name) draws through $(lf backend)" \
    || { echo "FAIL: the land's $build page ($name) drew through $(lf backend), not $want_backend"; status=1; }
  if /usr/bin/grep -aq '^\[ERROR\]\|^EXCEPTION' "$log.log"; then
    echo "FAIL: the land's $build page ($name) logged an error: $(/usr/bin/grep -a -m1 '^\[ERROR\]\|^EXCEPTION' "$log.log" | cut -c1-200)"; status=1
  fi
  check_max "$(/usr/bin/grep -ac 'left out' "$log.log" || true)" 0 "land, $build, $name: tiles left out of the world"
  check_max "$(lf land_failed)" 0 "land, $build, $name: land's files that failed to come"
  [[ -n "${3:-}" ]] && return
  check_max "$(lf first_frame_ms)" "$(budget web max_first_frame_ms)" "land, $build: ms to the first frame with the land under the body"
  local at y; at="$(lf at)"; y="$(echo "$at" | cut -d, -f2)"
  check_min "$(lf walked)" 16 "land, $build: seconds of its run the body walked in the $most s the page has at most"
  check_min "${y:-0}" $((GATEWAY_Y + 3200 - 64)) "land, $build: where the body's run of 100 m north ends (y, units)"
}
if [[ "${PHONE_ONLY:-}" != 1 ]]; then
  land_page webgpu ""
  land_page webgl "&gl=1"
  for view in "the Green|77760,72674,6494,90|77760,74400" "the Great Square|2259,3027,792,225|1579,2347"; do
    IFS='|' read -r name start route <<<"$view"
    land_page webgpu "" "${name// /-}" "$start" "$route"
    land_page webgl "&gl=1" "${name// /-}" "$start" "$route"
  done
fi

# 5. The whole path through the hub (WEB.md 4, 8).
hub_run() {
  : "${GM_TEST_DATABASE_URL:?--hub needs GM_TEST_DATABASE_URL (a Postgres this run wipes)}"
  local count=48 cache_mb=16 hp; draw_ports hp 6
  [[ "${SKIP_BUILD:-}" == 1 ]] || cargo build --release -p gm-hub -p gm-ingest -p gm-tools --locked -q
  local avatars="target/avatars/$count"
  if [[ ! -f "$avatars/.stamp" || target/release/gm-tools -nt "$avatars/.stamp" ]]; then
    rm -rf "$avatars"; mkdir -p "$avatars"
    target/release/gm-tools model synth --count "$count" --out "$avatars" --ingest > /dev/null
    touch "$avatars/.stamp"
  fi
  target/release/gm-hub --database-url "$GM_TEST_DATABASE_URL" --wipe --listen 127.0.0.1:$hp --cert-out "$tmp/hub.der" \
    --key "$tmp/hub.key" --zone-secret "$tmp" --models-dir "$tmp/models" --auth-per-minute 100000 --accounts-per-day 100000 \
    --web-listen 127.0.0.1:$((hp + 1)) --web-info-out "$tmp/hub-web.json" > "$tmp/hub.log" 2>&1 &
  pids+=("$!")
  for _ in $(seq 1 50); do [[ -s "$tmp/hub.der" && -s "$tmp/hub-web.json" ]] && break; sleep 0.1; done
  sleep 0.5
  local link=(--hub 127.0.0.1:$hp --hub-cert "$tmp/hub.der")
  # LAND=1: the switch-over's form (K19, 2026-12-27): the zone `town` on the first build's land
  # (target/land/town, a link to target/land/first, built when missing), its bots on the land and
  # the valley's spots (the switch-over's PEOPLE-AND-COORDINATES); the default is the Town.
  town_world=(--map assets/maps/built/town.bsp); bot_world=(--maps-dir assets/maps/built)
  if [[ "${LAND:-0}" == 1 ]]; then
    if [[ ! -s target/land/town/land.gmlm ]]; then
      [[ -s target/land/first/land.gmlm ]] || target/release/gm-tools land build first --out target/land/first > "$tmp/land-build.log" 2>&1 \
        || { tail -5 "$tmp/land-build.log"; echo "FAIL: the first build's land was not built"; return 1; }
      ln -sfn first target/land/town
    fi
    town_world=(--land target/land/town); bot_world=(--land target/land/town)
    # The site carries the land the zone runs on, under its name: a browser asks the site
    # for the zone's map by name and then for the land of that name (WORLD.md 8).
    # build-web.sh copies the country alone; the gate's site takes the first build as `town`
    # here. (At the switch-over the site that is deployed must carry it: board card TB-84.)
    ln -sfn "$ROOT/target/land/first" target/web/assets/lands/town
  fi
  target/release/gm-server "${town_world[@]}" --listen 127.0.0.1:$((hp + 2)) --cert-out "$tmp/town.der" \
    "${link[@]}" --zone-id town --zone-secret "$tmp" --max-players $((count + 8)) --hz 20 --report-secs 5 \
    --web-listen 127.0.0.1:$((hp + 3)) > "$tmp/town.log" 2>&1 &
  pids+=("$!")
  target/release/gm-server --map assets/maps/built/arena.bsp --listen 127.0.0.1:$((hp + 4)) --cert-out "$tmp/arena.der" \
    "${link[@]}" --zone-id arena --zone-secret "$tmp" --report-secs 5 \
    --web-listen 127.0.0.1:$((hp + 5)) > "$tmp/arena.log" 2>&1 &
  pids+=("$!")
  sleep 1
  target/release/gm-tools hub register "${link[@]}" --user moderator@gm.test --password moderator-password > /dev/null
  target/release/gm-hub --database-url "$GM_TEST_DATABASE_URL" --grant-moderator moderator@gm.test > /dev/null 2>&1
  # (A preset is made for an account an operator marked as a bot's: HUB.md 2.1.)
  GM_BOT_PASSWORD=avatar-password target/release/gm-hub --database-url "$GM_TEST_DATABASE_URL" \
    --bot-accounts "web@bots.test,$(printf 'avatar-%03d@bots.test,' $(seq 0 $((count - 1))))" > "$tmp/mark.log" 2>&1 \
    || { cat "$tmp/mark.log"; echo "FAIL: the bots' accounts were not made"; status=1; return; }
  target/release/gm-tools hub seed-avatars --dir "$avatars" --count "$count" "${link[@]}" \
    --user moderator@gm.test --password moderator-password | tail -1
  target/release/gm-bot "${link[@]}" --user 'avatar-{i}@bots.test' --password avatar-password --character 'Avatar{i}' \
    --zone town --bots "$count" --stalls 6 --secs 120 --behaviour stroll "${bot_world[@]}" > "$tmp/town-bots.log" 2>&1 &
  pids+=("$!")
  # The page learns where the hub is from config.json, as a deployment's would.
  local hub_url hub_hash
  hub_url="$(sed -n 's/.*"url": "\([^"]*\)".*/\1/p' "$tmp/hub-web.json")"
  hub_hash="$(sed -n 's/.*"cert_sha256": "\([^"]*\)".*/\1/p' "$tmp/hub-web.json")"
  echo "{\"hub\": \"$hub_url\", \"hub_cert_sha256\": \"$hub_hash\", \"dev\": true}" > "$tmp/web/config.json"
  for _ in $(seq 1 120); do
    sed 's/\x1b\[[0-9;]*m//g' "$tmp/town.log" | /usr/bin/grep -a "zone report .* players=$count " > /dev/null && break; sleep 0.5
  done
  local soft=(); [[ "$SOFTWARE" == 1 ]] && soft=(--software)
  local base="http://127.0.0.1:$http/?user=web%40bots.test&password=avatar-password&character=Webby&zone=town&build=blade&report=1&third-person=1&cache-mb=$cache_mb"
  # First visit: nothing cached; every model comes from the hub and the cache must evict.
  # Twenty seconds in, a click on the canvas, as a person's first: the game asks the browser
  # for the pointer on it (the page entered the game by itself, and a browser gives the
  # pointer to a click only: WEB.md 3.4).
  timeout 180 node scripts/web-run.mjs --profile "$tmp/profile" --url "$base&register=1&seconds=30" --seconds 30 --cache gm-models-v1 \
    --click-canvas 20 --screenshot "$tmp/browser-town.png" --at 16 ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$tmp/browser-town.log" 2>&1 || true
  # Second visit, same browser profile: most models come from the cache; then to the arena.
  timeout 180 node scripts/web-run.mjs --profile "$tmp/profile" --url "$base&seconds=24&travel-to=arena&travel-after=12" --seconds 24 --cache gm-models-v1 \
    ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$tmp/browser-travel.log" 2>&1 || true
  # LAND=1: on a land the Arena is entered at its gate in the City and from nowhere else
  # (WORLD.md 16): the second visit, among the avatars at the Gateway, travels nowhere. A
  # third, the character set down before the gate while it is away (the journey's part 48's
  # spot), is the one that travels; the Arena's two verdicts below are read from it.
  local arrived="$tmp/browser-travel.log"
  if [[ "${LAND:-0}" == 1 ]]; then
    arrived="$tmp/browser-gate.log"
    target/release/gm-hub --database-url "$GM_TEST_DATABASE_URL" --place Webby town 24160,9600,1073 0 > "$tmp/place.log" 2>&1 \
      || { tail -n 3 "$tmp/place.log"; echo "FAIL: the character was not set down before the Arena's gate"; status=1; }
    timeout 180 node scripts/web-run.mjs --profile "$tmp/profile" --url "$base&seconds=24&travel-to=arena&travel-after=12" --seconds 24 --cache gm-models-v1 \
      ${CHROME:+--chrome "$CHROME"} "${soft[@]}" > "$arrived" 2>&1 || true
  fi
  local first second
  first="$(/usr/bin/grep -a '^GM-DONE' "$tmp/browser-town.log" | tail -1 || true)"
  second="$(/usr/bin/grep -a '^GM-DONE' "$tmp/browser-travel.log" | tail -1 || true)"
  if [[ -z "$first" || -z "$second" ]]; then
    tail -n 8 "$tmp/browser-town.log" "$tmp/browser-travel.log"; echo "FAIL: the browser did not finish its visits through the hub"; status=1; return
  fi
  echo "town: $first"; echo "town again, then the arena: $second"
  if /usr/bin/grep -aq '^\[ERROR\]\|^EXCEPTION' "$tmp/browser-town.log" "$tmp/browser-travel.log" "$arrived"; then
    echo "FAIL: the client logged an error through the hub: $(/usr/bin/grep -ah -m1 '^\[ERROR\]\|^EXCEPTION' "$tmp/browser-town.log" "$tmp/browser-travel.log" "$arrived" | head -1 | cut -c1-200)"; status=1
  else
    echo "OK: the client logged no error in the town or on the way to the arena"
  fi
  local holder
  holder="$(sed -n 's/^web-run: after a click the pointer is held by: //p' "$tmp/browser-town.log" | tail -1)"
  if [[ "$holder" == "gm-canvas" ]]; then
    echo "OK: a click on the canvas takes the pointer for the game"
  else
    echo "FAIL: after a click on the canvas the pointer is held by: ${holder:-(the runner did not say)}"; status=1
  fi
  g() { echo "$1" | sed -n "s/.* $2=\([0-9.A-Za-z-]*\).*/\1/p"; }
  # The last report in the town of the second visit (the final line is from the arena).
  local in_town
  in_town="$(/usr/bin/grep -a '^GM-STATS .* zone=town ' "$tmp/browser-travel.log" | tail -1 || true)"
  local cap=$((cache_mb * 1024 * 1024))
  check_min "$(g "$first" models)" "$count" "models drawn in the town"
  check_min "$(g "$first" with_model)" "$count" "characters wearing a model"
  check_min "$(g "$first" fetched)" "$count" "models fetched from the hub on the first visit"
  check_max "$(g "$first" failed)" 0 "models that failed to load"
  check_max "$(g "$first" refused)" 0 "models the client refused"
  check_max "$(g "$first" cache_bytes)" "$cap" "cache bytes as the client counts them, first visit"
  # What the browser really holds: every entry of the cache read back and measured.
  local held1 held2
  held1="$(/usr/bin/grep -a '^GM-CACHE' "$tmp/browser-town.log" | tail -1 || true)"
  held2="$(/usr/bin/grep -a '^GM-CACHE' "$tmp/browser-travel.log" | tail -1 || true)"
  echo "town: $held1"; echo "town again: $held2"
  check_max "$(g "$held1 " bytes)" "$cap" "bytes the browser's cache holds after the first visit"
  check_min "$(g "$held1 " entries)" 20 "models the browser's cache holds after the first visit"
  check_max "$(g "$held2 " bytes)" "$cap" "bytes the browser's cache holds after the second visit"
  check_min "$(g "$in_town" cache_hits)" 20 "models served from the browser cache on the second visit"
  check_max "$(g "$second" cache_bytes)" "$cap" "cache bytes as the client counts them, second visit"
  check_max "$(g "$first" wasm_memory_bytes)" "$(budget web max_wasm_memory_bytes)" "wasm memory bytes in the town"
  local there; there="$(/usr/bin/grep -a '^GM-DONE' "$arrived" | tail -1 || true)"
  [[ "$(g "$there" zone)" == arena ]] && echo "OK: the browser travelled to the arena" \
    || { echo "FAIL: the browser ended in zone '$(g "$there" zone)', not the arena"; status=1; }
  sed 's/\x1b\[[0-9;]*m//g' "$tmp/arena.log" | /usr/bin/grep -a "player joined" | /usr/bin/grep -a "name=Webby .*web=true" > /dev/null \
    && echo "OK: the arena took the character from a WebTransport session" \
    || { echo "FAIL: the arena never saw Webby on a WebTransport session"; status=1; }
  if [[ "$SOFTWARE" != 1 ]]; then
    check_min "$(g "$first" fps)" "$(budget web min_fps)" "frames per second in the town with $count avatars"
  fi
}
if [[ "$HUB" == 1 ]]; then hub_run; fi
[[ -n "${KEEP:-}" ]] && echo "logs and screenshots kept in $tmp"
exit $status
