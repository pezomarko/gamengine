#!/usr/bin/env bash
# A9 (2026-12-25): one round of looking at the Elder's clips: her rows written into the worktree's
# anims.toml (a9_write.py, the clips named), those clips baked from the kept Blender samples
# (GM_CLIPS_REUSE: for tuning, never the committed bake), the bundle built into a scratch folder (the
# committed one is not touched), the planned moments captured in the game's renderer (a9_shots.py).
#
#   a9_look.sh NAME CLIP,CLIP,... KIND [KIND ...]      KIND: casts | guard | idle | jolt | strikes | far | bodies
#   (A KIND of `none` only writes, bakes and builds.)  ANIMS=FILE.toml: build from that table instead.
set -euo pipefail
source gamengine-teams/env.sh
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT=the checkout-abilities-art
W=cache/art-work/A9
NAME="$1"; ONLY="$2"; shift 2
OUT="$W/$NAME"
mkdir -p "$OUT"
python3 -I "$HERE/a9_write.py" "$ROOT" "$W" --only "$ONLY"
(cd "$ROOT" && GM_ART_WORK="$W/samples" GM_CLIPS_REUSE=1 python3 scripts/art/clips.py ${ONLY//,/ } | grep -v '^    ')
rm -rf "$W/built-look"
if [[ -n "${ANIMS:-}" ]]; then
  python3 -I "$HERE/../soldier/a7_farm.py" "$ROOT" "$W/farm-judge" "$ANIMS" > /dev/null
  (cd "$ROOT" && ./target/debug/gm-tools content build "$W/farm-judge/content" --out "$W/built-look" | tail -1)
else
  (cd "$ROOT" && ./target/debug/gm-tools content build assets/content --out "$W/built-look" | tail -1)
fi
ln -s "$ROOT/assets/built/content/world" "$W/built-look/world"
python3 -I "$HERE/../soldier/a7_farm.py" "$ROOT" "$W/farm-look" --root "$W/built-look" > /dev/null
for KIND in "$@"; do
  [[ "$KIND" == none ]] && continue
  python3 -I "$HERE/a9_plans.py" "$KIND" "$OUT/plan-$KIND.json"
  s=$(date +%s)
  python3 -I "$HERE/a9_shots.py" "$W/farm-look/root" "$ROOT/target/release/gm-client" "$OUT" "$OUT/plan-$KIND.json" --jobs "${JOBS:-2}" > "$OUT/run-$KIND.log"
  echo "$KIND: captured $(grep -c '^shot' "$OUT/run-$KIND.log") shots in $(( $(date +%s) - s )) s, load $(cut -d' ' -f1-3 /proc/loadavg)"
done
