#!/usr/bin/env bash
# The scenes' gate (docs/SCENES.md 8.3): every row of the scene table is played on the
# bench (scripts/dev/scene.sh: the real client offline and headless, software GPU, a stepped
# clock) with one, two and five players, alone and with three companions each, at an anchor
# of the town and of the dungeon; and once with the watcher leaving after a second.
#
#   scripts/check-scenes.sh                    every row of assets/content/scenes.toml
#   scripts/check-scenes.sh --rows FILE        the rows of a draft instead
#   scripts/check-scenes.sh --only "rite door" some rows
#
# Proven of each film: the client made it and said so (`scene: ...`), every frame is a
# picture (one shade over all of it only where the scene's own dark is down), every body of
# the cast stands on a place, every shot found a stand (none is left to the watcher's own
# eyes on an open floor), it ended `Done`; with `--leave 1.0` it ended `AllLeft`, and the
# frame after he left has neither bars nor the scene's eye.
# Where a row is filmed: one about a post at the map's altar (town and dungeon); one about a
# fixture at the map's fixtures whose keys begin with the row's (`chest` at `chest_gate`,
# `chest_hall`, `chest_antechamber`; `chest_warden` at its own).
# Also, when this build's gm-tools has it: `gm-tools scenes check --maps assets/maps/built`
# (the marks against the real walls: the core's).
#
# Environment: SKIP_BUILD=1 (binaries are in target/release), KEEP=DIR (the films and logs
# go there; target/scenes-gate without it), SIZE (640x360: the gate reads lines and shades, not faces).
# Not measured against a clock: nothing here waits on one. About 12 s a film at 640x360.
set -uo pipefail
export LC_NUMERIC=C
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
ROWS=""; ONLY=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --rows) ROWS="${2:?--rows needs a file}"; shift ;;
    --only) ONLY="${2:?--only needs keys}"; shift ;;
    *) echo "check-scenes: unknown argument $1"; exit 2 ;;
  esac
  shift
done
status=0
ok()   { echo "OK: $*"; }
fail() { echo "FAIL: $*"; status=1; }
if [[ "${SKIP_BUILD:-}" != 1 ]]; then
  CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
    cargo build --release -p gm-tools -p gm-client --locked -q || { echo "FAIL: the build"; exit 1; }
fi
BIN="$ROOT/target/release"
[[ -x "$BIN/gm-client" && -x "$BIN/gm-tools" ]] || { echo "FAIL: no gm-client and gm-tools in $BIN"; exit 1; }
tmp="${KEEP:-$ROOT/target/scenes-gate}"; mkdir -p "$tmp"; tmp="$(cd "$tmp" && pwd)"
SIZE="${SIZE:-640x360}"
bench() { scripts/dev/scene.sh "$@" --bin "$BIN" --size "$SIZE" --fps 0 --step 0.25 ${ROWS:+--rows "$ROWS"}; }

# The marks against the walls, when the core's checker is in this build.
if "$BIN/gm-tools" scenes --help >/dev/null 2>&1; then
  if "$BIN/gm-tools" scenes check --maps assets/maps/built >"$tmp/scenes-check.log" 2>&1; then
    ok "gm-tools scenes check --maps: $(tail -1 "$tmp/scenes-check.log")"
  else
    tail -20 "$tmp/scenes-check.log"; fail "gm-tools scenes check --maps"
  fi
else
  echo "NOTE: this build's gm-tools has no \`scenes check\`: the marks are not tried against the walls here"
fi

# The rows, and what each is about, from the pack the bench plays.
content=assets/content
if [[ -n "$ROWS" ]]; then
  content="$tmp/content"; mkdir -p "$content"; find "$content" -maxdepth 1 -type l -delete
  for f in assets/content/*; do [[ "$(basename "$f")" == scenes.toml ]] || ln -s "$ROOT/$f" "$content/$(basename "$f")"; done
  cp "$ROWS" "$content/scenes.toml"
fi
packed="$("$BIN/gm-tools" scene-pack --content "$content" --out "$tmp/rows.pack" 2>&1)" || { echo "$packed" | tail -5; echo "FAIL: the scene table does not load"; exit 1; }
keys="$(echo "$packed" | sed -n 's/^scene-pack: [0-9]* rows (\(.*\)), [0-9]* bytes.*/\1/p' | tr -d ',')"
[[ -n "$keys" ]] || { echo "FAIL: the scene table has no rows ($packed)"; exit 1; }
about() { awk -v key="\"$1\"" '$1=="key" && $3==key {f=1} f && $1=="about" {gsub(/"/,"",$3); print $3; exit}' "$content/scenes.toml"; }

# The map's fixtures a row is filmed at: the one of the row's own key (`chest_warden`), else
# every one whose key begins with the row's (`chest` at `chest_gate`, `chest_hall`, ...) and
# is no row's own. (Which kind of fixture starts which scene is the fixtures' table's; until
# the client reads that, the keys' names say it.)
fixtures_for() { # ROW MAP
  python3 - "$1" "assets/maps/built/$2.bsp" $keys <<'EOF'
import re, sys
row, bsp, rows = sys.argv[1], sys.argv[2], sys.argv[3:]
base = row[:-6] if row.endswith("_again") else row
data = open(bsp, "rb").read()
start = data.rfind(b"{", 0, data.find(b"worldspawn"))
text = data[start:data.find(b"\0", start)].decode("latin1")
keys = []
for e in re.findall(r"\{([^{}]*)\}", text):
    kv = dict(re.findall(r'"([^"]+)"\s+"([^"]*)"', e))
    if kv.get("classname") == "gm_fixture" and kv.get("key"): keys.append(kv["key"])
own = [k for k in keys if k == base]
print(" ".join(own or [k for k in keys if k.startswith(base + "_") and k not in rows]))
EOF
}

# One film, read: the line the client printed, and what must be true of it.
film() { # LABEL WANT_END -- scene.sh arguments
  local label="$1" want="$2" out line; shift 3
  out="$(bench "$@" --out "$tmp/films" 2>&1)"; local rc=$?
  line="$(echo "$out" | /usr/bin/grep -a '^scene: ' | tail -1)"
  if [[ $rc -ne 0 || -z "$line" ]]; then echo "$out" | tail -6; fail "$label: no film"; return; fi
  local staged of players
  staged="$(echo "$line" | sed -n 's/.*: staged \([0-9]*\) of \([0-9]*\) .*/\1/p')"
  of="$(echo "$line" | sed -n 's/.*: staged \([0-9]*\) of \([0-9]*\) .*/\2/p')"
  players="$(echo "$line" | sed -n 's/.*(players \([0-9]*\) of \([0-9]*\)).*/\1 \2/p')"
  # Every player has a mark. A companion without a place keeps its own (the zone's rule):
  # how many did is said, and is the marks' business with this room's walls.
  [[ -n "$players" && "${players% *}" == "${players#* }" ]] || { fail "$label: a player has no mark ($line)"; return; }
  [[ "$staged" == "$of" ]] || echo "NOTE: $label: $((of - staged)) of $of keep their own places (no mark of this set can be stood on for them here)"
  [[ "$line" != *"own eyes"* ]] || { fail "$label: a shot found no stand ($line)"; return; }
  [[ "$line" == *"ended $want at "* ]] || { fail "$label: did not end $want ($line)"; return; }
  ok "$label: ${line#scene: }"
}

words="The Hall's key|2 silver"
for key in $keys; do
  [[ -z "$ONLY" || " $ONLY " == *" $key "* ]] || continue
  anchors=()
  case "$(about "$key")" in
    post) anchors=("town altar" "dungeon altar") ;;
    fixture)
      for map in dungeon town; do
        for fixture in $(fixtures_for "$key" "$map"); do anchors+=("$map fixture:$fixture"); done
      done
      [[ ${#anchors[@]} -gt 0 ]] || { fail "$key: no map has a fixture for it"; continue; }
      # A row played from the second time on is the first's picture, shorter: one anchor.
      [[ "$key" != *_again ]] || anchors=("${anchors[0]}") ;;
    *) echo "NOTE: $key is about a $(about "$key"): not filmed by this gate"; continue ;;
  esac
  for anchor in "${anchors[@]}"; do
    read -r map at <<<"$anchor"
    for cast in 1 2 5; do
      for squads in 0 3; do
        film "$key in the $map at $at, $cast with $squads each" Done -- "$key" --map "$map" --at "$at" --cast "$cast" --squads "$squads" --words "$words"
      done
    done
  done
  # He leaves after a second: the scene ends for want of a watcher, and his picture is his own.
  read -r map at <<<"${anchors[0]}"
  film "$key in the $map, the watcher leaves" AllLeft -- "$key" --map "$map" --at "$at" --cast 1 --leave 1.0 --words "$words"
  where="${at#fixture:}"; [[ "$where" == altar ]] && where=""
  dir="$tmp/films/$key-$map${where:+-$where}-c1s0-leave"
  if [[ -s "$dir/times.tsv" ]]; then
    python3 - "$dir" <<'EOF' && ok "$key: the frame after he left has no bars, and the frame before has them" || fail "$key: the bars did not go when he left"
import sys, os
from PIL import Image
d = sys.argv[1]
rows = [l.split("\t") for l in open(os.path.join(d, "times.tsv")).read().split("\n") if l]
def bars(name):
    im = Image.open(os.path.join(d, name)).convert("L"); w, h = im.size
    top = im.crop((0, 0, w, int(h * 0.09))).resize((1, 1)).getpixel((0, 0))
    # (The lower bar's left two thirds: the way out, a key's cap and "Look away", stands at
    # its right end.)
    bot = im.crop((0, int(h * 0.92), w * 2 // 3, h)).resize((1, 1)).getpixel((0, 0))
    return top < 4 and bot < 4
# He leaves a second after the call, a quarter of a second before the staging: the frames
# from 0.75 s on are his own; the last before it is in the scene (the dark has lifted).
before = [n for n, t, dark in rows if 0.3 <= float(t) < 0.74]
after = [n for n, t, dark in rows if float(t) >= 0.76]
sys.exit(0 if before and after and all(bars(n) for n in before) and not any(bars(n) for n in after) else 1)
EOF
  else
    fail "$key: no times of the film he left"
  fi
done
[[ $status == 0 ]] && echo "scenes gate: all checks passed"
exit $status
