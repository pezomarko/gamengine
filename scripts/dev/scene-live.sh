#!/usr/bin/env bash
# A scene played by a ZONE, filmed (docs/SCENES.md 7, docs/BUILDING.md "The scenes' bench"):
# what the bench cannot show. On a slot's stage (scripts/dev/stage.sh) two real clients in one
# party stand in a room; the first, a game master, plays a row of the scene table by the GM
# page's button (the row before his own body, with his party); the slot's display is filmed.
# The second client, behind the first's window, leaves the watching and keeps its own pictures.
# `scripts/dev/scene.sh --live KEY --slot S ...` is this script.
#
#   scripts/dev/scene-live.sh KEY --slot S [--bin DIR] [--mode action|rpg|fps] [--zone town|dungeon]
#                             [--area KEY] [--off DX,DY] [--out DIR]
#
#   --slot S      the stage's slot (its display :1SS, its ports); brought up if it is not, on
#                 --bin's servers (this checkout's target/release), and left up:
#                 `scripts/dev/stage.sh down --slot S` stops it
#   --mode M      the control style of the one who is filmed (action)
#   --zone Z      where (town); --area KEY: in the middle of that room of the map (the largest
#                 without it); --off DX,DY: so far beside the middle, where something stands in it
#   --out DIR     target/scenes/live-KEY-ZONE-MODE without it
#
# In DIR: whole.mkv (the run, thirty a second), film.mp4 (from half a second before the scene's
# dark to half a second after it), sheet.jpg (a frame every quarter second), frames/, a.log and
# b.log (the clients': `scene N (KEY) begins`, `left the watching`, `is over`), a-*.png and
# b-*.png (the game master's page; the second client watching, as it leaves, held, after).
# Exit 0 only if both clients' scripts reached their end and the film holds a scene.
set -uo pipefail
R="$(cd "$(dirname "$0")/../.." && pwd)"
die() { echo "scene-live: $*" >&2; exit 2; }
KEY=""; SLOT=""; BIN="$R/target/release"; MODE=action; ZONE=town; AREA=""; OFF=0,0; OUT=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --slot) SLOT="${2:?}"; shift ;;
    --bin) BIN="${2:?}"; shift ;;
    --mode) MODE="${2:?}"; shift ;;
    --zone) ZONE="${2:?}"; shift ;;
    --area) AREA="${2:?}"; shift ;;
    --off) OFF="${2:?}"; shift ;;
    --out) OUT="${2:?}"; shift ;;
    -*) die "what is $1?" ;;
    *) KEY="$1" ;;
  esac
  shift
done
[[ -n "$KEY" && "$SLOT" =~ ^[0-9]{1,2}$ ]] || { sed -n '2,24p' "$0"; exit 2; }
BIN="$(cd "$BIN" 2>/dev/null && pwd)" || die "--bin: no such directory"
for b in gm-client gm-server gm-hub gm-bot; do [[ -x "$BIN/$b" ]] || die "missing $BIN/$b"; done
S=$((10#$SLOT)); DISP=":$((100 + S))"; D="${GM_STAGE_ROOT:-/mnt/nvme/gm-build/stage}/slot-$S"
OUT="${OUT:-$R/target/scenes/live-$KEY-$ZONE-$MODE}"; mkdir -p "$OUT" || die "cannot make $OUT"
OUT="$(cd "$OUT" && pwd)"
export ALSA_CONFIG_PATH=/dev/null
cd "$R" || exit 1
st() { local c="$1"; shift; scripts/dev/stage.sh "$c" --slot "$S" --bin "$BIN" "$@"; }
st status >/dev/null 2>&1 && [[ -s "$D/settings.toml" ]] || st up --people "" | tail -1 || die "the stage did not come up"

# Two characters, new each time (a party made in one run is still there in the next): the
# one filmed, of the style asked for, a game master; and a second, Classic.
N="$(date +%M%S)"; BEE="Bee$N"
case "$MODE" in action) A="Ada$N"; BODY=soldier ;; rpg) A="Ria$N"; BODY=huntress ;; fps) A="Fen$N"; BODY=thief ;; *) die "--mode: action, rpg or fps" ;; esac
make() { # NAME MODE BODY
  timeout 400 scripts/dev/stage.sh journey --slot "$S" --bin "$BIN" --out "$OUT/setup-$1" --mode "$2" --body "$3" --only 10 --character "$1" | tail -1
  [[ -s "$OUT/setup-$1/scripts/account" ]] || die "$1 was not made"
}
make "$A" "$MODE" "$BODY"; make "$BEE" rpg huntress
st play gm "$(cat "$OUT/setup-$A/scripts/account")" | tail -1
# (A zone gives a body back to the hub a moment after its client has gone.)
sleep 8
# The room's middle, by its key and never by a place of this map.
read -r X Y Z < <(python3 - "assets/maps/built/$ZONE.bsp" "$AREA" <<'EOF'
import re, sys
data = open(sys.argv[1], "rb").read()
start = data.rfind(b"{", 0, data.find(b"worldspawn"))
text = data[start:data.find(b"\0", start)].decode("latin1")
want, best = sys.argv[2], None
for e in re.findall(r"\{([^{}]*)\}", text):
    kv = dict(re.findall(r'"([^"]+)"\s+"([^"]*)"', e))
    if kv.get("classname") != "gm_area" or not kv.get("key"): continue
    o = [float(v) for v in kv["origin"].split()]; s = [float(v) for v in kv["size"].split()]
    if (want and kv["key"] == want) or (not want and (best is None or s[0] * s[1] > best[1])):
        best = ((o[0], o[1], o[2] - s[2] / 2 + 64), s[0] * s[1])
if best is None: sys.exit("no such room")
print(*[int(v) for v in best[0]])
EOF
) || die "the map $ZONE has no room ${AREA:-at all}"
X=$((X + ${OFF%%,*})); Y=$((Y + ${OFF##*,}))
st place "$A" "$ZONE" "$X,$Y,$Z" 90 | tail -1 | cut -c1-160
st place "$BEE" "$ZONE" "$((X + 70)),$((Y + 20)),$Z" 90 | tail -1 | cut -c1-160

login() { cat <<EOS
step log in
wait screen login
field #login.account
type $1
field #login.password
type a stage password
click #login.submit
wait screen characters
click #roster.play
wait screen game
sleep 2
EOS
}
a="${A,,}"; bee="${BEE,,}"
{ login "$(cat "$OUT/setup-$A/scripts/account")"; cat <<EOS
step the party
key P
wait screen people
wait #people.near.$bee
click #people.near.$bee
click #people.invite
wait #people.party.$bee
key Escape
wait screen game
sleep 1
step the scene
key G
wait screen gm timing
click #gm.tab.body
wait screen gm body
pointer 4 4
wait frames 3
shot a-gm-page
click #gm.scene.$KEY
wait screen scene
wait screen game
sleep 2
shot a-after
sleep 1
quit
EOS
} > "$OUT/a.ui"
{ login "$(cat "$OUT/setup-$BEE/scripts/account")"; cat <<EOS
step the party
key P
wait screen people
wait #people.near.$a
click #people.near.$a
expect #people.join on
click #people.join
wait #people.party.$a
key Escape
wait screen game
pointer 4 4
step the scene
wait screen scene
wait frames 6
shot b-0-watching
sleep 0.6
shot b-1-before-leaving
key Escape
wait screen game
wait frames 3
shot b-2-left
sleep 1.5
shot b-3-held
sleep 3
shot b-4-after
quit
EOS
} > "$OUT/b.ui"

# The slot's display for the two of them; the second first, so that the first's window is
# the one on top and the one filmed.
[[ -e "/tmp/.X11-unix/X$((100 + S))" ]] && die "display $DISP is taken"
Xvfb "$DISP" -screen 0 1920x1080x24 -nolisten tcp >"$OUT/xvfb.log" 2>&1 & XV=$!
timeout 20 bash -c "until xdpyinfo -display $DISP >/dev/null 2>&1; do sleep 0.2; done" || { kill $XV 2>/dev/null; die "Xvfb did not start on $DISP"; }
client() { # name script size
  local settings="$OUT/$1.settings.toml"
  cp "$D/settings.toml" "$settings"; /usr/bin/grep -q '^mute' "$settings" || echo 'mute = true' >>"$settings"
  env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET DISPLAY="$DISP" timeout 240 \
    "$BIN/gm-client" --software --size "$3" --settings "$settings" --ui-script "$2" --shots "$OUT" >"$OUT/$1.log" 2>&1
}
client b "$OUT/b.ui" 1280x720 & BP=$!
sleep 6
( exec timeout -s INT 200 ffmpeg -loglevel error -y -f x11grab -draw_mouse 0 -framerate 30 -video_size 1920x1080 -i "$DISP" -t 150 \
    -c:v libx264 -qp 14 -preset ultrafast "$OUT/whole.mkv" ) >"$OUT/ffmpeg.log" 2>&1 & FF=$!
rc=0
client a "$OUT/a.ui" 1920x1080 || rc=1
wait $BP || rc=1
# (The recorder does not end by itself when the display goes: ended here, by its PID.)
kill -INT $FF 2>/dev/null; timeout 20 bash -c "while kill -0 $FF 2>/dev/null; do sleep 0.5; done" || kill -KILL $FF 2>/dev/null
kill $XV 2>/dev/null
/usr/bin/grep -a "ui-script line\|scene [0-9]" "$OUT/a.log" "$OUT/b.log" | sed 's/^.*\(a\|b\)\.log:/  \1: /' | cut -c1-240
/usr/bin/grep -aq '^ui-script: ok' "$OUT/a.log" && /usr/bin/grep -aq '^ui-script: ok' "$OUT/b.log" || rc=1

# The scene in the film: where the two bars stand over a picture.
python3 - "$OUT" <<'EOF' || rc=1
import sys, os, subprocess, glob, tempfile, shutil
from PIL import Image, ImageDraw
d, fps = sys.argv[1], 30
tmp = tempfile.mkdtemp(prefix="strip-", dir=d)
subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", f"{d}/whole.mkv", "-vf", f"fps={fps}", f"{tmp}/%05d.png"], check=True)
fs = sorted(glob.glob(f"{tmp}/*.png"))
def strips(f):
    im = Image.open(f).convert("L"); w, h = im.size
    mean = lambda box: im.crop(box).resize((1, 1)).getpixel((0, 0))
    return mean((0, 0, w, int(h * 0.09))), mean((0, int(h * 0.91), w, h)), mean((0, int(h * 0.3), w, int(h * 0.7)))
bars = [strips(f) for f in fs]
runs, cur = [], None
for i, (t, b, m) in enumerate(bars):
    on = t < 4 and b < 4
    if on and cur is None: cur = i
    if not on and cur is not None: runs.append((cur, i)); cur = None
if cur is not None: runs.append((cur, len(bars)))
# (A black screen, the client gone, has dark bars too: a scene's middle is a picture.)
runs = [r for r in runs if r[1] - r[0] >= fps and sum(bars[i][2] for i in range(*r)) / (r[1] - r[0]) > 8]
if not runs:
    shutil.rmtree(tmp); sys.exit("  the film holds no scene (no run of frames with the two bars)")
a, b = max(runs, key=lambda r: r[1] - r[0])
half = fps // 2; a0 = max(0, a - half); b1 = min(len(fs), b + half)
os.makedirs(f"{d}/frames", exist_ok=True)
for old in glob.glob(f"{d}/frames/*.png"): os.remove(old)
picks, t = [], -0.5
while a + round(t * fps) < b1:
    i = a + round(t * fps)
    if i >= a0: picks.append((t, i))
    t += 0.25
cols, tw, th = 6, 480, 270
sheet = Image.new("RGB", (cols * tw, ((len(picks) + cols - 1) // cols) * (th + 22)), (20, 20, 24)); dr = ImageDraw.Draw(sheet)
for n, (t, i) in enumerate(picks):
    im = Image.open(fs[i]).convert("RGB"); im.save(f"{d}/frames/t{int(round(t * 100)):+04d}.png")
    x, y = (n % cols) * tw, (n // cols) * (th + 22)
    sheet.paste(im.resize((tw, th), Image.LANCZOS), (x, y)); dr.text((x + 6, y + th + 4), f"t = {t:+.2f} s", fill=(230, 220, 190))
sheet.save(f"{d}/sheet.jpg", quality=90)
subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-framerate", str(fps), "-start_number", str(a0 + 1), "-i", f"{tmp}/%05d.png",
                "-frames:v", str(b1 - a0), "-c:v", "libx264", "-crf", "16", "-pix_fmt", "yuv420p", f"{d}/film.mp4"], check=True)
shutil.rmtree(tmp)
print(f"  the bars stood {(b - a) / fps:.2f} s; sheet.jpg {len(picks)} frames, film.mp4 {(b1 - a0) / fps:.2f} s (t from the first frame under the bars)")
EOF
[[ $rc == 0 ]] && echo "OK: $KEY played live in the $ZONE, $MODE: $OUT" || echo "FAIL: $KEY live in the $ZONE ($OUT/a.log, b.log)"
exit $rc
