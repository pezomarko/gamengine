#!/usr/bin/env bash
# AP9: fixed frames of the offline crowd acting the Sorceress's recipes (the real client,
# offline, headless, 1920x1080): what the stage's one body cannot show: a foe's and an ally's
# telegraph (the crowd's members are a foe and a friend turn about), the staff's plain blow,
# and the gate's fight. A frame is its number's alone (LOOK.md 13.6).
#   crowd-caps.sh OUT
set -euo pipefail
source gamengine-teams/env.sh
R=the checkout-abilities-fx
BIN=$R/target/release/gm-client; OUT="$1"
AV=scratch/ap8/avatars48
mkdir -p "$OUT"; OUT="$(realpath "$OUT")"; cd "$R"
near=(--map assets/maps/built/arena.bsp --start -1250,0,40,0 --crowd-at -1250,0,40,0)
shot() { # name count frame kinds
  local name="$1" count="$2" frame="$3" kinds="$4"
  "$BIN" "${near[@]}" --offline --headless --size 1920x1080 --bench "$frame" --no-vsync \
    --crowd "$count" --crowd-dir "$AV" --cache-dir "$OUT/cache" --cache-mb 64 \
    --crowd-fx "$kinds" --screenshot "$OUT/$name.ppm" > "$OUT/$name.log" 2>&1 \
    || { echo "FAIL $name"; tail -5 "$OUT/$name.log"; return 1; }
  python3 -I docs/abilities/AP8/ppm.py png "$OUT/$name.ppm" "$OUT/$name.png" && rm -f "$OUT/$name.ppm"
  echo "$name: $(grep -a '^bench: fx_' "$OUT/$name.log" | tail -1 | cut -c1-120)"
}
for f in 85 140; do
  shot "cast-flame_burst-$f" 16 "$f" "rings,cast=flame_burst"
  shot "cast-seal-$f" 16 "$f" "rings,cast=seal_of_silence"
  shot "cast-fireball-$f" 16 "$f" "rings,cast=fireball"
  shot "blow-staff-$f" 16 "$f" "rings,wedge,slash=staff,hit=staff"
  shot "kit-fight-$f" 16 "$f" "all,slash=staff,hit=staff,bolt=fireball,cast=seal_of_silence,area=seal_of_silence"
done
grep -ah 'adapter=' "$OUT"/kit-fight-140.log | head -1 | cut -c1-160
uptime
