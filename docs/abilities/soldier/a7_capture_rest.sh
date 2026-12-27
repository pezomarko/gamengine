#!/usr/bin/env bash
# A7: the rest of a7_capture_all.sh after its judging plan failed, and the re-capture of the three
# clips changed after its bundle was built.
set -euo pipefail
source gamengine-teams/env.sh
HERE=docs/abilities/soldier
ROOT=the checkout-abilities-art
W=cache/art-work/A7
OUT="$W/final"; C=gamengine-teams/captures/A7
CLIENT="$ROOT/target/release/gm-client"
python3 -I "$HERE/a7_plans.py" judge "$OUT/judge/plan-judge.json" "$W/spec-judge.json"
python3 -I "$HERE/a7_shots.py" "$W/farm-judge/root" "$CLIENT" "$OUT/judge" "$OUT/judge/plan-judge.json" > "$OUT/judge/run.log"
echo "judge done $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
"$HERE/a7_look.sh" final2 "$W/spec-final2.json" sheets
echo "final2 done $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
python3 -I "$HERE/a7_build_sheets.py" "$ROOT" "$OUT/blows" "$C" > "$OUT/sheets-blows.log"
python3 -I "$HERE/a7_build_sheets.py" "$ROOT" "$W/final2" "$C" > "$OUT/sheets-final2.log"
python3 -I "$HERE/a7_build_sheets.py" "$ROOT" "$OUT/judge" "$C" > "$OUT/sheets-judge.log"
echo "sheets done $(date +%T) load $(cut -d' ' -f1-3 /proc/loadavg)"
