#!/usr/bin/env bash
# A7 (2026-12-24): one round of looking: the Soldier's rows written into the worktree's anims.toml
# (a7_write.py), the named clips baked from the kept Blender samples (GM_CLIPS_REUSE: for tuning,
# never the committed bake), the bundle built into a scratch folder (the committed one is not
# touched), the planned moments captured in the game's renderer (a7_shots.py) and the viewing
# grids made.
#
#   a7_look.sh NAME SPEC.json KIND CLIP [CLIP ...]     KIND: sheets | far | strikes | none
set -euo pipefail
source gamengine-teams/env.sh
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT=the checkout-abilities-art
W=cache/art-work/A7
NAME="$1"; SPEC="$2"; KIND="$3"; shift 3
OUT="$W/$NAME"
mkdir -p "$OUT"
python3 -I "$HERE/a7_write.py" "$ROOT" "$W"
if [[ $# -gt 0 ]]; then
  (cd "$ROOT" && GM_ART_WORK="$W/samples" GM_CLIPS_REUSE=1 python3 scripts/art/clips.py "$@" | grep -v '^    ')
fi
rm -rf "$W/built-look"
(cd "$ROOT" && ./target/debug/gm-tools content build assets/content --out "$W/built-look" | tail -1)
ln -s "$ROOT/assets/built/content/world" "$W/built-look/world"
python3 -I "$HERE/a7_farm.py" "$ROOT" "$W/farm-look" --root "$W/built-look" > /dev/null
if [[ "$KIND" != none ]]; then
  python3 -I "$HERE/a7_plans.py" "$KIND" "$OUT/plan-$KIND.json" "$SPEC"
  s=$(date +%s)
  python3 -I "$HERE/a7_shots.py" "$W/farm-look/root" "$ROOT/target/release/gm-client" "$OUT" "$OUT/plan-$KIND.json" > "$OUT/run-$KIND.log"
  echo "captured $(grep -c '^shot' "$OUT/run-$KIND.log") shots in $(( $(date +%s) - s )) s, load $(cut -d' ' -f1-3 /proc/loadavg)"
fi
