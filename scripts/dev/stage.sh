#!/usr/bin/env bash
# A stage of one's own (docs/BUILDING.md, "A stage per slot"): the whole game on a slot
# nobody else has (the play stack of scripts/dev/play.sh under another directory and
# another block of ports), the real client driven through it by UI script on a display
# of the slot's own, and a picture of every beat at 1920x1080 (CLIENT.md 9: `shot NAME`).
#
#   scripts/dev/stage.sh up --slot S [--bin DIR] [--fresh] [--people "GROUPS"]
#       Postgres, the hub, the town, the arena, the dungeon and a few people (a stall
#       keeper, Bojan, two strollers, four duelists: `--people` names other groups of
#       play.sh's, "" nobody). --fresh wipes the slot's accounts and characters first.
#       --bin DIR: the release binaries of another checkout (DIR/../.. is then the
#       checkout whose maps and content are played); default: this checkout's. A directory
#       filled by scripts/dev/ci-bin.sh (what GitHub built of a pull request) is one too.
#   scripts/dev/stage.sh down --slot S
#   scripts/dev/stage.sh status --slot S
#   scripts/dev/stage.sh run --slot S --script FILE --out DIR [--size WxH] [--settings FILE]
#                            [--name NAME] [--timeout SECS] [-- CLIENT ARGS...]
#       The windowed client on the slot's display (an Xvfb made for the run), software
#       GPU, no sound, playing FILE; its `shot NAME` lines land in DIR/NAME.png (packed
#       after the run), its log in DIR/NAME.log (NAME: the script's, or --name). Exit 0
#       only when the script reached its `quit` and every picture is there and not blank.
#       Without --settings the run gets a fresh file that names the slot's hub.
#   scripts/dev/stage.sh journey --slot S --out DIR [--mode action|rpg|fps] [--body KEY]
#                            [--only "PARTS"] [--character NAME]
#       Today's game from the login to the arena, a part at a time (scripts/dev/journey/
#       NN-*.ui, in order; `--only "10 30"` runs those), with what an operator does
#       between the parts (journey.conf). Needs the slot's stack up.
#   scripts/dev/stage.sh sheet DIR [--out FILE] [--cols N]
#       A contact sheet of DIR's pictures, their names under them (DIR/sheet.png).
#   scripts/dev/stage.sh diff DIR DIR...
#       The pictures of the first directory against those of the same names in the
#       others: how much of each frame differs and where (two runs, or before and after).
#   scripts/dev/stage.sh web --slot S --out DIR [--build webgl|webgpu] [--bin DIR] [--phone]
#       The first beats in a browser build (headless Chromium, scripts/web-run.mjs) in a
#       1920x1080 window. Needs scripts/build-web.sh to have run in this checkout, or
#       --bin DIR with a page in it (DIR/web, ci-bin.sh), and Node 22+. webgl runs on
#       Chromium's software GPU, webgpu on the machine's. --phone: the page is a Galaxy
#       S23's on its side (780x360 at 3, the browser's bars until it is fullscreen) and
#       everything after the form is a finger's (journey/phone.ui, docs/WEB.md 3.5).
#   scripts/dev/stage.sh place --slot S NAME ZONE X,Y,Z YAW     an offline character, put there
#   scripts/dev/stage.sh before --slot S NAME ZONE CLASS KEY=VALUE DIST [UP]
#                                                               the same, before a thing of the zone's
#                                                               map, or of its land (land-stack.sh --journey)
#   scripts/dev/stage.sh play --slot S ARGS...                  play.sh on the slot (give NAME,
#                                                               pass NAME STAGE, rite NAME FORM, gm EMAIL, hub ...,
#                                                               psql ...)
#
# A slot S (0 to 99) is: the directory $GM_STAGE_ROOT/slot-S (default
# /mnt/nvme/gm-build/stage where that disk is, else ~/.local/share/gamengine/stage), the
# ports 26000+20*S to 26019+20*S (the stack takes the first eleven; its Postgres is a
# Unix socket in the slot's directory, numbered with the block's last port), and the X
# display :1SS (:100+S). Nothing outside them is touched: slots run side by side, and
# beside the play stack (ports 24500-24510, Postgres 54330), which this never names.
set -u
R="$(cd "$(dirname "$0")/../.." && pwd)"
PLAY="$R/scripts/dev/play.sh"
JOURNEY="$R/scripts/dev/journey"
if [[ -z "${GM_STAGE_ROOT:-}" ]]; then
  if [[ -d /mnt/nvme/gm-build ]]; then GM_STAGE_ROOT=/mnt/nvme/gm-build/stage; else GM_STAGE_ROOT="$HOME/.local/share/gamengine/stage"; fi
fi

die() { echo "stage: $*" >&2; exit 2; }
usage() { sed -n '2,53p' "$0"; exit 2; }

cmd="${1:-}"; [[ -n "$cmd" ]] || usage; shift
SLOT=""; BIN=""; FRESH=0; SCRIPT=""; OUT=""; SIZE=1920x1080; SETTINGS=""; NAME=""; TIMEOUT=300
MODE=action; BODY=soldier; ONLY=""; CHARACTER=""; TAUGHT=""; COLS=4; BUILD=webgl; PEOPLE_SET=0; PEOPLE=""; PHONE=0
REST=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --slot) SLOT="${2:?--slot needs a number}"; shift ;;
    --bin) BIN="${2:?--bin needs a directory}"; shift ;;
    --fresh) FRESH=1 ;;
    --phone) PHONE=1 ;;
    --people) PEOPLE="${2-}"; PEOPLE_SET=1; shift ;;
    --script) SCRIPT="${2:?--script needs a file}"; shift ;;
    --out) OUT="${2:?--out needs a directory}"; shift ;;
    --size) SIZE="${2:?--size needs WxH}"; shift ;;
    --settings) SETTINGS="${2:?--settings needs a file}"; shift ;;
    --name) NAME="${2:?--name needs a name}"; shift ;;
    --timeout) TIMEOUT="${2:?--timeout needs seconds}"; shift ;;
    --mode) MODE="${2:?--mode needs action, rpg or fps}"; shift ;;
    --body) BODY="${2:?--body needs a body key}"; shift ;;
    --only) ONLY="${2:?--only needs the parts numbers}"; shift ;;
    --character) CHARACTER="${2:?--character needs a name}"; shift ;;
    --cols) COLS="${2:?--cols needs a number}"; shift ;;
    --build) BUILD="${2:?--build needs webgpu or webgl}"; shift ;;
    --) shift; REST+=("$@"); break ;;
    *) REST+=("$1") ;;
  esac
  shift
done

# The slot: its directory, its ports, its display, and play.sh told all of it.
slot() {
  [[ "$SLOT" =~ ^[0-9]{1,2}$ ]] || die "--slot S is needed (0 to 99)"
  S=$((10#$SLOT))
  D="$GM_STAGE_ROOT/slot-$S"; P=$((26000 + 20 * S)); DISP=":$((100 + S))"
  mkdir -p "$D/log" "$D/run" || die "cannot make $D"
  # The binaries: named now, or the ones the stack was brought up with, or this checkout's.
  BIN_NAMED=0
  if [[ -n "$BIN" ]]; then BIN_NAMED=1; BIN="$(cd "$BIN" 2>/dev/null && pwd)" || die "--bin: no such directory"
  elif [[ "$cmd" != up && -s "$D/bin" ]]; then BIN="$(cat "$D/bin")"
  else BIN="$R/target/release"; fi
  # The checkout the binaries belong to: its maps and its content are what they play.
  ASSETS="$R"
  [[ -d "$BIN/../../assets/maps" ]] && ASSETS="$(cd "$BIN/../.." && pwd)"
  export GM_PLAY_DIR="$D" GM_PLAY_PORT="$P" GM_PLAY_PG="$((P + 19))" GM_PLAY_BIN="$BIN" GM_PLAY_ROOT="$ASSETS"
  export GM_PLAY_PEOPLE="keeper bojan walkers duelists" GM_PLAY_WALKERS=2 GM_PLAY_DUELISTS=4
  [[ "$PEOPLE_SET" == 1 ]] && export GM_PLAY_PEOPLE="$PEOPLE"
}
hub_up() { [[ -f "$D/pids" ]] && kill -0 "$(head -1 "$D/pids")" 2>/dev/null; }
now() { date +%s.%N; }
since() { awk -v a="$1" -v b="$(now)" 'BEGIN { printf "%.1f", b - a }'; }

up() {
  slot
  for b in gm-hub gm-server gm-bot gm-client; do
    [[ -x "$BIN/$b" ]] || die "missing $BIN/$b: cargo build --release first, or scripts/dev/ci-bin.sh"
  done
  if hub_up; then
    [[ "$FRESH" == 1 ]] || { echo "slot $S is up already (status: $0 status --slot $S)"; return 0; }
    "$PLAY" stop >/dev/null
  fi
  local t0 fresh=(); t0="$(now)"
  [[ "$FRESH" == 1 ]] && fresh=(--fresh)
  echo "$BIN" >"$D/bin"
  if ! "$PLAY" start "${fresh[@]}" >"$D/log/up.log" 2>&1 || ! hub_up; then
    tail -15 "$D/log/up.log"; echo "stage: slot $S did not come up ($D/log)"; exit 1
  fi
  cat <<EOF
slot $S is up in $(since "$t0") s: hub 127.0.0.1:$P, town $((P + 2)), arena $((P + 4)), dungeon $((P + 6)); display $DISP
  binaries $BIN, maps and content of $ASSETS
  logs $D/log, the client's settings $D/settings.toml
  a run:      $0 run --slot $S --script FILE.ui --out DIR
  the game:   $0 journey --slot $S --out DIR [--mode action|rpg|fps] [--body KEY]
  stop:       $0 down --slot $S
EOF
}

xvfb_down() {
  [[ -s "$D/xvfb.pid" ]] || return 0
  local pid; pid="$(cat "$D/xvfb.pid")"
  # Ours only: the pid is still an Xvfb on this slot's display.
  if [[ "$(ps -o args= -p "$pid" 2>/dev/null)" == "Xvfb $DISP "* ]]; then
    kill "$pid" 2>/dev/null
    for _ in $(seq 1 50); do kill -0 "$pid" 2>/dev/null || break; sleep 0.1; done
  fi
  rm -f "$D/xvfb.pid"
}

down() {
  slot
  "$PLAY" stop
  xvfb_down
}

status() {
  slot
  echo "slot $S: $D, ports $P-$((P + 19)), display $DISP, binaries $BIN"
  "$PLAY" status
}

# The slot's display, made for this run at the run's size (the window is the screen).
xvfb_up() { # WxH
  command -v Xvfb >/dev/null || die "Xvfb is not installed"
  xvfb_down
  local n="${DISP#:}"
  [[ -e "/tmp/.X11-unix/X$n" ]] && die "display $DISP is somebody's already (not this slot's Xvfb): another slot number?"
  Xvfb "$DISP" -screen 0 "${1}x24" -nolisten tcp >"$D/log/xvfb.log" 2>&1 &
  echo $! >"$D/xvfb.pid"
  for _ in $(seq 1 100); do [[ -e "/tmp/.X11-unix/X$n" ]] && return 0; sleep 0.1; done
  tail -3 "$D/log/xvfb.log"; die "Xvfb did not start on $DISP"
}

# The pictures a run's log names: each one there, decoded, not blank, and packed (the
# client stores them: 6 MB a frame). Prints one line a picture.
PACK='
import sys
from PIL import Image
bad = 0
for path in sys.argv[1:]:
    try:
        im = Image.open(path); im.load()
    except Exception as e:
        print(f"  MISSING {path}: {e}"); bad += 1; continue
    grey = im.convert("L").histogram()
    im.save(path, compress_level=6)
    # Blank: one shade over all but a fiftieth of the frame (a black frame, a page
    # whose canvas the browser did not paint into the picture).
    flat = max(grey) > 0.98 * sum(grey)
    word = "BLANK" if flat else "shot "
    print(f"  {word} {path}  {im.size[0]}x{im.size[1]}")
    bad += flat
sys.exit(1 if bad else 0)
'

# One run of the client: SCRIPT into OUT. Sets RUN_SECS.
run_one() { # script, out, name
  local script="$1" out="$2" name="$3" settings rc=0 t0
  [[ -s "$script" ]] || die "no script $script"
  [[ "$SIZE" =~ ^[0-9]+x[0-9]+$ ]] || die "--size expects WxH"
  [[ -x "$BIN/gm-client" ]] || die "missing $BIN/gm-client"
  mkdir -p "$out" || die "cannot make $out"
  out="$(cd "$out" && pwd)"; script="$(cd "$(dirname "$script")" && pwd)/$(basename "$script")"
  # A settings file of this run alone: no email remembered from another, no sound.
  settings="$D/run/$name.settings.toml"
  if [[ -n "$SETTINGS" ]]; then cp "$SETTINGS" "$settings" || die "cannot read $SETTINGS"
  elif [[ -s "$D/settings.toml" ]]; then cp "$D/settings.toml" "$settings"
  else : >"$settings"; fi
  /usr/bin/grep -q '^mute' "$settings" || echo 'mute = true' >>"$settings"
  # The lessons the character has had (CLIENT.md 4.10), from the journey's earlier parts.
  [[ -s "$TAUGHT" ]] && cat "$TAUGHT" >>"$settings"
  xvfb_up "$SIZE"
  t0="$(now)"
  (cd "$ASSETS" && exec env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET DISPLAY="$DISP" timeout "$TIMEOUT" \
    "$BIN/gm-client" --software --size "$SIZE" --settings "$settings" --ui-script "$script" --shots "$out" \
    "${REST[@]}") >"$out/$name.log" 2>&1 || rc=$?
  RUN_SECS="$(since "$t0")"
  xvfb_down
  if [[ -n "$TAUGHT" ]] && /usr/bin/grep -q '^taught' "$settings"; then
    /usr/bin/grep '^taught' "$settings" >"$TAUGHT"
  fi
  local shots=() s
  while read -r s; do shots+=("$out/$s.png"); done < <(sed -n 's/^ui-script: shot //p' "$out/$name.log")
  if [[ ${#shots[@]} -gt 0 ]]; then python3 -c "$PACK" "${shots[@]}" || rc=1; fi
  if [[ $rc == 0 ]] && ! /usr/bin/grep -aq '^ui-script: ok' "$out/$name.log"; then rc=1; fi
  if [[ $rc != 0 ]]; then
    echo "FAIL: $name did not reach its end ($RUN_SECS s, exit $rc; log $out/$name.log)"
    [[ $rc == 124 ]] && echo "  the run was ended after --timeout $TIMEOUT s"
    /usr/bin/grep -a 'ui-script line\|^\[ERROR\]\|^gm-client:' "$out/$name.log" | cut -c1-1500 | head -5 | sed 's/^/  /'
    echo "  last step: $(sed -n 's/^ui-script: step //p' "$out/$name.log" | tail -1)"
    return 1
  fi
  echo "OK: $name, ${#shots[@]} pictures in $RUN_SECS s"
}

run() {
  slot
  [[ -n "$SCRIPT" && -n "$OUT" ]] || die "run needs --script FILE and --out DIR"
  run_one "$SCRIPT" "$OUT" "${NAME:-$(basename "${SCRIPT%.ui}")}"
}

# An offline character put somewhere. The zone it left takes a moment to give it back
# to the hub (it is "playing" until then): asked again for six seconds.
place_() { # NAME ZONE X,Y,Z YAW
  for _ in $(seq 1 20); do
    "$PLAY" hub --place "$@" && return 0
    sleep 0.3
  done
  return 1
}
# A character put at a stall keeper's counter, facing it: 72 units in front of the
# middle of the keeper's tile, the way the keeper looks (as scripts/check-items.sh does).
counter() { # NAME KEEPER
  local stands spot
  stands="$(sed 's/\x1b\[[0-9;]*m//g' "$D/log/${2,,}.log" 2>/dev/null | /usr/bin/grep -a "stall stands" | tail -1)"
  [[ -n "$stands" ]] || { echo "counter: $2 has no stall ($D/log/${2,,}.log)"; return 1; }
  spot="$(echo "$stands" | sed -n 's/.* x=\([-0-9.]*\) y=\([-0-9.]*\) z=\([-0-9.]*\) yaw=\([-0-9.]*\).*/\1 \2 \3 \4/p' | awk '{
    r = $4 * 3.14159265358979 / 180; printf "%.1f,%.1f,%.1f %.1f", $1 + cos(r) * 72, $2 + sin(r) * 72, $3 + 25, ($4 + 180) % 360 }')"
  # shellcheck disable=SC2086
  place_ "$1" town $spot
}

# A character put in front of something of a map, facing it, by what that is and not by where
# (a new map moves it): `before NAME ZONE CLASS KEY=VALUE DIST [UP]` (scripts/dev/spot.py). On a
# slot whose stack plays a land as that zone (land-stack.sh --journey: its land's directory is
# named for the zone), the land's places are read.
before() { # NAME ZONE CLASS KEY=VALUE DIST [UP]
  local spot from="$ASSETS/assets/maps/built/$2.bsp"
  [[ -f "$D/journey" && -s "$D/land" && "$(basename "$(cat "$D/land")")" == "$2" ]] && from="$(cat "$D/land")/land.gmlm"
  spot="$(python3 "$R/scripts/dev/spot.py" "$from" "${@:3}")" || return 1
  # shellcheck disable=SC2086
  place_ "$1" "$2" $spot
}

# The name the screens give the body picked (bodies.toml: `key = "soldier"`, `name = "Soldier"`).
body_name_of() {
  awk -v k="\"$BODY\"" '$1=="key" && $3==k {f=1} f && $1=="name" {gsub(/"/,"",$3); print $3; exit}' "$ASSETS/assets/content/bodies.toml"
}

# The woman of the body picked, when it is the man of one of the four that have one
# (bodies.toml `man_of`, docs/BODIES.md 6.10): hers is the face in creation's row, and the
# switch over the body leads to him. Nothing for any other body.
woman_of() {
  awk -v k="\"$BODY\"" '$1=="[[body]]" {f=0} $1=="key" && $3==k {f=1} f && $1=="man_of" {gsub(/"/,"",$3); print $3; exit}' "$ASSETS/assets/content/bodies.toml"
}

# The journey: every part of scripts/dev/journey in order. A part is NN-name.ui, with
# {EMAIL} {PASSWORD} {NAME} {MODE} {BODY} {BODY_NAME} {FACE} {TOWN} {CITY} filled in ({FACE}: the face
# pressed in creation's row, the body's own or a man's woman's; a line that begins @man is
# a man's alone, one that begins @land the land's journey stack's alone); before it runs, the lines
# of journey.conf that begin with its number are done (what an operator does between two
# sittings of a player: `place`, `before`, `counter`, `play give`, `play rite`, `sleep`).
journey() {
  slot
  [[ -n "$OUT" ]] || die "journey needs --out DIR"
  hub_up || die "slot $S is not up: $0 up --slot $S"
  case "$MODE" in action|rpg|fps) ;; *) die "--mode is action, rpg or fps" ;; esac
  local body_name; body_name="$(body_name_of)"
  [[ -n "$body_name" ]] || die "--body $BODY: no such body in assets/content/bodies.toml"
  local woman; woman="$(woman_of)"
  mkdir -p "$OUT/scripts" || die "cannot make $OUT"
  # A name nobody of this slot has: the journey can be run again without --fresh.
  local tag; tag="$(date +%H%M%S)"
  local name="${CHARACTER:-${body_name:0:3}${MODE:0:1}$tag}" email="$MODE-$BODY-$tag@stage.test"
  # A part that begins a character that exists already (--only) is told its name.
  [[ -n "$CHARACTER" && -s "$OUT/scripts/account" ]] && email="$(cat "$OUT/scripts/account")"
  echo "$email" >"$OUT/scripts/account"
  # What the character learned in one part it knows in the next, as with a player's own file.
  TAUGHT="$OUT/scripts/taught"; [[ -n "$CHARACTER" ]] || : >"$TAUGHT"
  echo "journey: $MODE, $BODY ($body_name), character $name, account $email, into $OUT"
  local t0 part n failed=0; t0="$(now)"
  # (A slot whose stack plays the first build's land as `town`, land-stack.sh --journey, takes
  # the land's spots: journey-land.conf.)
  local conf=journey.conf town="Town" city="Town"
  # ({TOWN} and {CITY} in a part: what the zone corner says where the journey's Town is, and
  # where the Arena's gate is. On the land the corner names the land's region the body stands
  # in, docs/WORLD.md 16, "A place says its name": the parts' places are in Monastery Valley,
  # but for part 48's, before the Arena's gate in the City.)
  [[ -f "$D/journey" && -s "$D/land" && "$(basename "$(cat "$D/land")")" == town ]] && { conf=journey-land.conf; town="Monastery Valley"; city="City"; }
  echo "journey: the operator's lines of $conf"
  for part in "$JOURNEY"/[0-9][0-9]-*.ui; do
    n="$(basename "$part")"; n="${n%%-*}"
    [[ -z "$ONLY" || " $ONLY " == *" $n "* ]] || continue
    # What an operator does before this part.
    local do_ line
    while read -r do_ line; do
      [[ "$do_" == "$n" ]] || continue
      line="${line//\{NAME\}/$name}"; line="${line//\{MODE\}/$MODE}"; line="${line//\{BODY\}/$BODY}"
      # A line of one mode alone.
      if [[ "$line" == @* ]]; then [[ "$line" == "@$MODE "* ]] || continue; line="${line#@"$MODE" }"; fi
      # shellcheck disable=SC2086
      case "$line" in
        place\ *) place_ ${line#place } >>"$OUT/operator.log" 2>&1 || { echo "FAIL: $n: $line (see $OUT/operator.log)"; failed=1; } ;;
        counter\ *) counter ${line#counter } >>"$OUT/operator.log" 2>&1 || { echo "FAIL: $n: $line (see $OUT/operator.log)"; failed=1; } ;;
        before\ *) before ${line#before } >>"$OUT/operator.log" 2>&1 || { echo "FAIL: $n: $line (see $OUT/operator.log)"; failed=1; } ;;
        play\ *) "$PLAY" ${line#play } >>"$OUT/operator.log" 2>&1 || { echo "FAIL: $n: $line (see $OUT/operator.log)"; failed=1; } ;;
        sleep\ *) sleep "${line#sleep }" ;;
        *) die "journey.conf: $n $line: not place, before, counter, play or sleep" ;;
      esac
    done < <(/usr/bin/grep -v '^#' "$JOURNEY/$conf")
    sed -e "s/{EMAIL}/$email/g; s/{PASSWORD}/a stage password/g; s/{NAME}/$name/g; s/{MODE}/$MODE/g" \
        -e "s/{BODY}/$BODY/g; s/{BODY_NAME}/$body_name/g; s/{FACE}/${woman:-$BODY}/g; s/{TOWN}/$town/g; s/{CITY}/$city/g" "$part" >"$OUT/scripts/$(basename "$part")"
    # The lines of another mode are not this run's: `@rpg click ...` is kept for rpg alone;
    # so is `@man click ...` for a man.
    [[ -z "$woman" ]] || sed -i -e 's/^@man  *//' "$OUT/scripts/$(basename "$part")"
    # (`@land ...`: a line of the land's journey stack alone, where the valley's places lie
    # further apart than the Town's.)
    [[ "$conf" != journey-land.conf ]] || sed -i -e 's/^@land  *//' "$OUT/scripts/$(basename "$part")"
    sed -i -e "s/^@$MODE  *//" -e '/^@[a-z]/d' "$OUT/scripts/$(basename "$part")"
    run_one "$OUT/scripts/$(basename "$part")" "$OUT" "$(basename "${part%.ui}")" || { failed=1; break; }
  done
  local count; count="$(find "$OUT" -maxdepth 1 -name '*.png' ! -name 'sheet*.png' | wc -l)"
  echo "journey: $count pictures in $OUT, $(since "$t0") s$([[ $failed == 1 ]] && echo ", FAILED")"
  return $failed
}

SHEET='
import sys, os
from PIL import Image, ImageDraw, ImageFont
src, out, cols = sys.argv[1], sys.argv[2], int(sys.argv[3])
names = sorted(f for f in os.listdir(src) if f.endswith(".png") and not f.startswith("sheet"))
if not names:
    sys.exit(f"stage: no pictures in {src}")
tw, pad, label = 480, 8, 22
try:
    font = ImageFont.load_default(size=15)
except TypeError:
    font = ImageFont.load_default()
thumbs = []
for n in names:
    im = Image.open(os.path.join(src, n)).convert("RGB")
    th = round(im.size[1] * tw / im.size[0])
    thumbs.append((n[:-4], im.resize((tw, th), Image.LANCZOS)))
th = max(t.size[1] for _, t in thumbs)
rows = -(-len(thumbs) // cols)
sheet = Image.new("RGB", (pad + cols * (tw + pad), pad + rows * (th + label + pad)), (24, 24, 28))
draw = ImageDraw.Draw(sheet)
for i, (n, t) in enumerate(thumbs):
    x = pad + (i % cols) * (tw + pad); y = pad + (i // cols) * (th + label + pad)
    sheet.paste(t, (x, y))
    draw.text((x + 2, y + th + 3), n, fill=(232, 228, 214), font=font)
sheet.save(out)
print(f"{out}: {len(thumbs)} pictures, {sheet.size[0]}x{sheet.size[1]}")
'

sheet() {
  local dir="${REST[0]:-}"
  [[ -d "$dir" ]] || die "sheet DIR: no such directory"
  python3 -c "$SHEET" "$dir" "${OUT:-$dir/sheet.png}" "$COLS"
}

# Pictures of the same names in two or more directories, compared with the first: how
# much of each frame differs (a pixel counts when a channel is more than 8 of 255
# apart) and where (the box around what differs). Two runs of one script differ where
# the world moved (a stroller, a breath, the title's turning backdrop), never in a panel.
DIFF='
import sys, os
from PIL import Image, ImageChops
dirs = sys.argv[1:]
names = sorted(f for f in os.listdir(dirs[0]) if f.endswith(".png") and not f.startswith("sheet"))
worst = 0.0
print(f"{len(names)} pictures of {dirs[0]} against {len(dirs) - 1} other(s); a line a picture: the most that differs, and where")
for n in names:
    a = Image.open(os.path.join(dirs[0], n)).convert("RGB")
    most, box, same, missing = 0.0, None, 0, 0
    for d in dirs[1:]:
        path = os.path.join(d, n)
        if not os.path.exists(path):
            missing += 1; continue
        b = Image.open(path).convert("RGB")
        if b.size != a.size:
            most = 100.0; continue
        diff = ImageChops.difference(a, b).convert("L").point(lambda v: 255 if v > 8 else 0)
        hist = diff.histogram()
        share = 100.0 * hist[255] / (a.size[0] * a.size[1])
        if share == 0.0:
            same += 1
        elif share >= most:
            most, box = share, diff.getbbox()
    worst = max(worst, most)
    where = "" if box is None else f"  box {box[0]},{box[1]}-{box[2]},{box[3]}"
    gone = f"  MISSING in {missing}" if missing else ""
    print(f"  {n[:-4]:40s} {most:6.2f}%  the same in {same} of {len(dirs) - 1}{where}{gone}")
print(f"the most any picture differs: {worst:.2f}%")
'

diff() {
  [[ ${#REST[@]} -ge 2 ]] || die "diff DIR DIR...: two directories of pictures or more"
  python3 -c "$DIFF" "${REST[@]}"
}

# The first beats in a browser: the page's own form (its login screen), then the canvas
# by UI script; a `say shot NAME` line is a picture of the page (web-run.mjs --shots).
web() {
  slot
  [[ -n "$OUT" ]] || die "web needs --out DIR"
  hub_up || die "slot $S is not up: $0 up --slot $S"
  # web-run.mjs wants Node 22 or later (its built-in WebSocket): the one on the PATH, or
  # the system's when a version manager put an older one first.
  local node="" n
  for n in "${NODE:-node}" /usr/bin/node; do
    if "$n" -e 'process.exit(typeof WebSocket === "undefined" ? 1 : 0)' 2>/dev/null; then node="$n"; break; fi
  done
  [[ -n "$node" ]] || die "web needs Node 22 or later (NODE=/path/to/node)"
  # The page is this checkout's build, whoever's binaries the slot's servers are, unless
  # this command names a directory that has one (ci-bin.sh's).
  local page="$R/target/web"
  [[ "$BIN_NAMED" == 1 && -d "$BIN/web" ]] && page="$BIN/web"
  [[ -s "$page/gm-client-${BUILD}_bg.wasm" ]] || die "no browser build in $page: scripts/build-web.sh first, or --bin DIR of scripts/dev/ci-bin.sh"
  mkdir -p "$OUT" || die "cannot make $OUT"
  GM_PLAY_WEB="$page" "$PLAY" web >"$D/log/web.log" 2>&1 || { tail -5 "$D/log/web.log"; die "the page's server did not start"; }
  local tag name script query extra="" rc=0 t0; tag="$(date +%H%M%S)"; name="Web$tag"; t0="$(now)"
  local body_name; body_name="$(body_name_of)"
  [[ -n "$body_name" ]] || die "--body $BODY: no such body in assets/content/bodies.toml"
  local woman man='/^@man /d'; woman="$(woman_of)"; [[ -z "$woman" ]] || man='s/^@man  *//'
  # The form filled and the town's first frame, on the software GPU of a loaded machine:
  # half a minute each.
  local form=10 way_in=1; [[ "$BUILD" == webgl ]] && { form=35; way_in=25; }
  script="$(sed -e "s/{FORM}/$form/; s/{WAY_IN}/$way_in/; s/{NAME}/$name/g; s/{BODY}/$BODY/g; s/{BODY_NAME}/$body_name/g; s/{FACE}/${woman:-$BODY}/g; s/{MODE}/$MODE/g" "$JOURNEY/$([[ "$PHONE" == 1 ]] && echo phone || echo web).ui" \
    | sed -e "$man" -e "s/^@$MODE  *//" -e '/^@[a-z]/d')"
  query="$("$node" -e 'process.stdout.write(encodeURIComponent(process.argv[1]))' "$script")"
  [[ "$BUILD" == webgl ]] && extra="&gl=1"
  # Chromium's software GPU draws WebGL into a picture of the page, and leaves a WebGPU
  # canvas white in it: that build is run on the machine's GPU (headless, no display).
  local soft=(--software); [[ "$BUILD" == webgpu ]] && soft=()
  [[ "$PHONE" == 1 ]] && soft+=(--mobile 780x360@3 --bars 80)
  timeout "$TIMEOUT" "$node" "$R/scripts/web-run.mjs" --url "http://127.0.0.1:$((P + 10))/?ui-script=$query$extra" \
    --seconds $((TIMEOUT - 60)) --size "$SIZE" "${soft[@]}" --login "$BUILD-$tag@stage.test" --password "a stage password" --register \
    --shots "$OUT" >"$OUT/web-$BUILD.log" 2>&1 || rc=$?
  # The page's server is this command's: the stack stays.
  if [[ -f "$D/web.pid" ]]; then while read -r p; do kill "$p" 2>/dev/null; done <"$D/web.pid"; rm -f "$D/web.pid"; fi
  local shots=() s_
  while read -r s_; do shots+=("$OUT/$s_.png"); done < <(sed -n 's/^web-run: shot //p' "$OUT/web-$BUILD.log")
  if [[ ${#shots[@]} -gt 0 ]]; then python3 -c "$PACK" "${shots[@]}" || rc=1; fi
  if [[ $rc != 0 ]] || ! /usr/bin/grep -aq '^GM-DONE ui-script: ok' "$OUT/web-$BUILD.log"; then
    echo "FAIL: the $BUILD page did not reach its end ($(since "$t0") s; log $OUT/web-$BUILD.log)"
    /usr/bin/grep -a 'GM-ERROR\|ui-script line\|web-run:' "$OUT/web-$BUILD.log" | cut -c1-600 | tail -4 | sed 's/^/  /'
    return 1
  fi
  if [[ "$PHONE" == 1 ]]; then
    # A finger that landed on something of the page's over the game, or a form's button
    # that took more than one tap, is a fault of the page (docs/WEB.md 3.7).
    if /usr/bin/grep -a '^web-run: over \|^web-run: the form.s button took [^1]' "$OUT/web-$BUILD.log" | sed 's/^/  /' | /usr/bin/grep .; then
      echo "FAIL: the page was in a finger's way"; return 1
    fi
  fi
  echo "OK: the $BUILD page of $page, $(/usr/bin/grep -ac '^web-run: shot ' "$OUT/web-$BUILD.log") pictures in $(since "$t0") s"
}

case "$cmd" in
  up) up ;;
  down) down ;;
  status) status ;;
  run) run ;;
  journey) journey ;;
  sheet) sheet ;;
  diff) diff ;;
  web) web ;;
  place) slot; place_ "${REST[@]}" ;;
  before) slot; before "${REST[@]}" ;;
  play) slot; "$PLAY" "${REST[@]}" ;;
  *) usage ;;
esac
