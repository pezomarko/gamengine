#!/usr/bin/env bash
# The scenes' bench (docs/SCENES.md 8.1, docs/BUILDING.md "The scenes' bench"): any row of
# assets/content/scenes.toml played offline, in any map, with stand-ins for its cast, as a
# film. No stack, no database, no display: the real client, headless, on the software GPU,
# its clock stepped (the same frames on every machine and every run).
#
#   scripts/dev/scene.sh KEY [options]          one row; with no --cast: 1, 2 and 5 players,
#                                               alone and with three companions each
#   scripts/dev/scene.sh rite --map town
#   scripts/dev/scene.sh chest --map dungeon --at area:hall:180 --cast 5 --squads 3
#   scripts/dev/scene.sh door --at 1200,-640,-448,90 --cast 2 --style fp --leave 1.0
#   scripts/dev/scene.sh --live rite --slot S   the row played by a zone on a stage and filmed:
#                                               scripts/dev/scene-live.sh says how
#
#   --map NAME        a map of assets/maps/built (town)
#   --at ANCHOR       X,Y,Z,YAW | altar | area:KEY[:YAW]   (a row about a post: the altar)
#   --cast N          players, 1 to 5; --squads K: companions of each, 0 to 3
#   --set NAME        a named set of the row's marks (narrow)
#   --style fp        the watcher's own camera is the first person's (where a shot has no
#                     stand, and after he leaves); else behind his body
#   --hands touch     the way out as a phone draws it: the button, at a phone's scale
#   --leave SECS      he leaves the watching so long after the call
#   --words 'A|B'     what the starter hands the scene ({0}, {1}); --thing MODEL; --ink 0..5
#                     (the opener's element); --given R,G,B (the colour of an ink "given").
#                     At a fixture of the map, words, model and colour that are not said are
#                     what the zone hands there: the key's name or the room's, the key, its colour
#   --points 'keyhole=-4,9,42;inside=0,0,14'   where the anchor's model has its named points,
#                     in the anchor's frame (in place of its kind's own)
#   --rows FILE       a scenes.toml to play in place of assets/content/scenes.toml (a draft)
#   --size WxH        1920x1080
#   --step SECS       the sheet's frames, 0.25 apart; --fps N: the film's, 30 (0: no film)
#   --out DIR         shots under DIR/KEY-MAP-cNsK/ (target/scenes)
#   --bin DIR         where gm-client and gm-tools are (target/release, else target/debug)
#   --keep            keep the film's frames beside film.mp4
#
# In each directory (DIR/KEY-MAP[-ANCHOR]-cNsK): f0000.png ... (a frame every --step seconds of the SCENE's clock, from
# the call to half a second past the end), times.tsv, sheet.jpg, film.mp4, bench.log. The
# client prints a line a film, which this script repeats and a gate reads:
#   scene: chest cast 1+3: staged 4 of 4 (players 1 of 1) on the row's marks, shot 0 stand 0, cues 3, ended Done at 4.40, 21 frames
# Exit 0 only if every film was made, every frame is a picture, and every line says so.
set -uo pipefail
R="$(cd "$(dirname "$0")/../.." && pwd)"
[[ "${1:-}" == --live ]] && { shift; exec "$R/scripts/dev/scene-live.sh" "$@"; }
die() { echo "scene.sh: $*" >&2; exit 2; }
usage() { sed -n '2,41p' "$0"; exit 2; }

KEY=""; MAP=town; AT=""; CASTS=""; SQUADS=""; SET=""; STYLE=""; LEAVE=""; WORDS=""; THING=""; INK=""; GIVEN=""
SIZE=1920x1080; STEP=0.25; FPS=30; OUT="$R/target/scenes"; BIN=""; KEEP=0; POINTS=""; ROWS=""; HANDS=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --map) MAP="${2:?}"; shift ;;
    --at) AT="${2:?}"; shift ;;
    --cast) CASTS="${2:?}"; shift ;;
    --squads) SQUADS="${2:?}"; shift ;;
    --set) SET="${2:?}"; shift ;;
    --style) STYLE="${2:?}"; shift ;;
    --hands) HANDS="${2:?}"; shift ;;
    --leave) LEAVE="${2:?}"; shift ;;
    --words) WORDS="${2-}"; shift ;;
    --thing) THING="${2:?}"; shift ;;
    --ink) INK="${2:?}"; shift ;;
    --given) GIVEN="${2:?}"; shift ;;
    --points) POINTS="${2:?}"; shift ;;
    --rows) ROWS="${2:?}"; shift ;;
    --size) SIZE="${2:?}"; shift ;;
    --step) STEP="${2:?}"; shift ;;
    --fps) FPS="${2:?}"; shift ;;
    --out) OUT="${2:?}"; shift ;;
    --bin) BIN="${2:?}"; shift ;;
    --keep) KEEP=1 ;;
    -h|--help) usage ;;
    -*) die "what is $1?" ;;
    *) [[ -z "$KEY" ]] || die "one row at a time: $KEY, $1"; KEY="$1" ;;
  esac
  shift
done
[[ -n "$KEY" ]] || usage
if [[ -z "$BIN" ]]; then
  for d in "$R/target/release" "$R/target/debug"; do
    [[ -x "$d/gm-client" && -x "$d/gm-tools" ]] && { BIN="$d"; break; }
  done
fi
[[ -n "$BIN" && -x "$BIN/gm-client" && -x "$BIN/gm-tools" ]] || die "no gm-client and gm-tools (build them, or --bin DIR)"
BIN="$(cd "$BIN" && pwd)"
BSP="$R/assets/maps/built/$MAP.bsp"
[[ -s "$BSP" ]] || die "no map $BSP"
mkdir -p "$OUT" || die "cannot make $OUT"
OUT="$(cd "$OUT" && pwd)"
export ALSA_CONFIG_PATH=/dev/null

# The rows, as the zone would send them, for a client that reads no content.
PACK="$OUT/scenes.pack"; CONTENT="$R/assets/content"
if [[ -n "$ROWS" ]]; then
  # A draft: the game's content with these rows in place of its own.
  [[ -s "$ROWS" ]] || die "--rows: no such file $ROWS"
  CONTENT="$OUT/content"; mkdir -p "$CONTENT"
  find "$CONTENT" -maxdepth 1 -type l -delete
  for f in "$R"/assets/content/*; do
    [[ "$(basename "$f")" == scenes.toml ]] || ln -s "$f" "$CONTENT/$(basename "$f")"
  done
  cp "$ROWS" "$CONTENT/scenes.toml"
fi
(cd "$R" && "$BIN/gm-tools" scene-pack --content "$CONTENT" --out "$PACK") || die "gm-tools scene-pack failed"

# A sheet of the frames with their times, and the film.
SHEET='
import sys, os
from PIL import Image, ImageDraw
d = sys.argv[1]
rows = [l.split("\t") for l in open(os.path.join(d, "times.tsv")).read().split("\n") if l]
cols, tw, th = 6, 480, 270
n = (len(rows) + cols - 1) // cols
sheet = Image.new("RGB", (cols * tw, n * (th + 22)), (20, 20, 24)); dr = ImageDraw.Draw(sheet)
bad = 0
for i, (name, t, dark) in enumerate(rows):
    im = Image.open(os.path.join(d, name)).convert("RGB")
    # A picture: not one shade over all of it, unless the dark of the scene itself is down there.
    shades = im.resize((64, 36)).getcolors(64 * 36)
    most = max(c for c, _ in shades) / (64 * 36)
    if most > 0.98 and float(dark) < 0.9:
        bad += 1; print(f"  {name}: one shade over {most:.0%} of it")
    x, y = (i % cols) * tw, (i // cols) * (th + 22)
    sheet.paste(im.resize((tw, th), Image.LANCZOS), (x, y))
    dr.text((x + 6, y + th + 4), f"t = {float(t):+.2f} s", fill=(230, 220, 190))
sheet.save(os.path.join(d, "sheet.jpg"), quality=90)
print(f"  sheet.jpg: {len(rows)} frames, {sheet.size[0]}x{sheet.size[1]}")
sys.exit(1 if bad else 0)
'

failed=0
film() { # CAST SQUADS
  local cast="$1" squads="$2" dir name args log line
  # (The anchor in the name: a row filmed at four doors is four films.)
  local where="${AT#fixture:}"; where="${where#area:}"; where="${where%%:*}"
  [[ "$where" == altar || "$where" == *,* ]] && where=""
  name="$KEY-$MAP${where:+-$where}-c${cast}s${squads}${STYLE:+-$STYLE}${HANDS:+-$HANDS}${LEAVE:+-leave}"
  dir="$OUT/$name"; mkdir -p "$dir"; log="$dir/bench.log"
  find "$dir" -maxdepth 1 -name 'f[0-9]*.png' -delete
  args=(--offline --headless --software --map "$BSP" --size "$SIZE"
        --scene "$KEY" --scene-pack "$PACK" --scene-cast "$cast" --scene-squads "$squads"
        --film "$dir" --film-step "$STEP" --film-fps "$FPS")
  [[ -n "$AT" ]] && args+=(--scene-at "$AT")
  [[ -n "$SET" ]] && args+=(--scene-set "$SET")
  [[ "$STYLE" == fp ]] && args+=(--scene-style fp)
  [[ "$HANDS" == touch ]] && args+=(--scene-hands touch)
  [[ -n "$LEAVE" ]] && args+=(--scene-leave "$LEAVE")
  [[ -n "$WORDS" ]] && args+=(--scene-words "$WORDS")
  [[ -n "$THING" ]] && args+=(--scene-thing "$THING")
  [[ -n "$INK" ]] && args+=(--scene-ink "$INK")
  [[ -n "$GIVEN" ]] && args+=(--scene-given "$GIVEN")
  [[ -n "$POINTS" ]] && args+=(--scene-points "$POINTS")
  local t0=$SECONDS
  (cd "$R" && timeout 1800 "$BIN/gm-client" "${args[@]}") >"$log" 2>&1
  local rc=$?
  line="$(/usr/bin/grep -a '^scene: ' "$log" | tail -1)"
  if [[ $rc -ne 0 || -z "$line" ]]; then
    echo "FAIL: $name (exit $rc): $(tail -3 "$log" | tr '\n' ' ' | cut -c1-400)"; failed=1; return
  fi
  echo "$line"
  python3 -c "$SHEET" "$dir" || { echo "FAIL: $name: a frame is no picture"; failed=1; }
  if [[ "$FPS" != 0 && -d "$dir/film" ]]; then
    ffmpeg -loglevel error -y -framerate "$FPS" -i "$dir/film/%05d.png" -c:v libx264 -crf 17 -pix_fmt yuv420p "$dir/film.mp4" \
      || { echo "FAIL: $name: ffmpeg"; failed=1; }
    [[ $KEEP == 1 ]] || find "$dir/film" -name '*.png' -delete
    [[ $KEEP == 1 ]] || rmdir "$dir/film" 2>/dev/null
  fi
  # The frames as the client wrote them are stored, not packed: 6 MB each at 1080p.
  python3 - "$dir" <<'EOF'
import sys, os, glob
from PIL import Image
for f in glob.glob(os.path.join(sys.argv[1], "f[0-9]*.png")):
    Image.open(f).save(f, optimize=False, compress_level=6)
EOF
  echo "  $dir ($((SECONDS - t0)) s)"
}

if [[ -n "$CASTS" ]]; then
  film "$CASTS" "${SQUADS:-0}"
else
  for cast in 1 2 5; do
    for squads in 0 3; do film "$cast" "$squads"; done
  done
fi
exit $failed
