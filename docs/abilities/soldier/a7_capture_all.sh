#!/usr/bin/env bash
# A7: every capture of the package's sheets: the blows through the worktree's rows (a scratch build of
# its bundle), the clips without rows through the judging table's scratch rows; then the sheets.
set -euo pipefail
source gamengine-teams/env.sh
HERE=docs/abilities/soldier
ROOT=the checkout-abilities-art
W=cache/art-work/A7
OUT="$W/final"; rm -rf "$OUT"; mkdir -p "$OUT/blows" "$OUT/far" "$OUT/judge"
CLIENT="$ROOT/target/release/gm-client"
echo "start $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
"$HERE/a7_look.sh" final-build "$W/spec-blows.json" none
python3 -I "$HERE/a7_plans.py" sheets "$OUT/blows/plan-sheets.json" "$W/spec-blows.json"
python3 -I "$HERE/a7_shots.py" "$W/farm-look/root" "$CLIENT" "$OUT/blows" "$OUT/blows/plan-sheets.json" > "$OUT/blows/run.log"
python3 -I "$HERE/a7_plans.py" far "$OUT/far/plan-far.json" "$W/spec-blows.json"
python3 -I "$HERE/a7_shots.py" "$W/farm-look/root" "$CLIENT" "$OUT/far" "$OUT/far/plan-far.json" > "$OUT/far/run.log"
echo "blows and far done $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
python3 -I "$HERE/a7_farm.py" "$ROOT" "$W/farm-judge" "$W/anims-judge.toml" > /dev/null
rm -rf "$W/built-judge"
(cd "$ROOT" && ./target/debug/gm-tools content build "$W/farm-judge/content" --out "$W/built-judge" | tail -1)
ln -s "$ROOT/assets/built/content/world" "$W/built-judge/world"
python3 -I "$HERE/a7_farm.py" "$ROOT" "$W/farm-judge" --root "$W/built-judge" > /dev/null
python3 -I "$HERE/a7_plans.py" judge "$OUT/judge/plan-judge.json" "$W/spec-judge.json"
python3 -I "$HERE/a7_shots.py" "$W/farm-judge/root" "$CLIENT" "$OUT/judge" "$OUT/judge/plan-judge.json" > "$OUT/judge/run.log"
echo "judge done $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
python3 -I "$HERE/a7_build_sheets.py" "$ROOT" "$OUT/blows" gamengine-teams/captures/A7 > "$OUT/sheets-blows.log"
python3 -I "$HERE/a7_build_sheets.py" "$ROOT" "$OUT/judge" gamengine-teams/captures/A7 > "$OUT/sheets-judge.log"
echo "sheets done $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
