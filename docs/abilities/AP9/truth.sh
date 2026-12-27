#!/usr/bin/env bash
# AP9: a telegraph against the truth, on slot 32: the Flame Burst's cone and the Seal's disc cast
# with the middle training dummy (a colossus's capsule: radius 18, 60 tall, at -192,-1312) just
# inside and just outside where the zone's test puts the edge. Each run: place, cast, dump.
#   cone: level look, the dummy D units ahead: caught while sqrt(D^2 + 30^2) - 18 <= 220: D <= 236.1
#   seal (First Person, looking 20 degrees down from 46 up: the aim 122.6 ahead): the dummy
#         d units beyond the aim: caught while d - 18 <= 128: d <= 146
set -u
source gamengine-teams/env.sh
R=the checkout-abilities-fx
H=docs/abilities/AP9
OUT=gamengine-teams/captures/AP9/truth
mkdir -p "$OUT" "$H/ui/filled"
one() { # tag, template, character, y of the body
  local tag="$1" tpl="$2" who="$3" y="$4"
  sed "s/TAG/$tag/g" "$H/ui/$tpl" > "$H/ui/filled/$tag.ui"
  (cd "$R" && scripts/dev/stage.sh place --slot 32 "$who" town "-192,$y,40" 90 2>&1 | tail -1 | sed 's/.*placed/placed/')
  "$H/stage-run.sh" "$H/ui/filled/$tag.ui" "$OUT" "$tag" 2>&1 | grep -v '^  shot' | tail -3
  echo "--- $tag: the bodies after the cast"
  /usr/bin/grep -a 'dump body' "$OUT/$tag.log" | tail -10 | sed -n '1,3p'
  /usr/bin/grep -a 'dump body.*front' "$OUT/$tag.log" | tail -1
}
one cone-in-233  truth-cone.ui FxAction -1545
one cone-out-239 truth-cone.ui FxAction -1551
one seal-in-143  truth-seal.ui FxFirst  -1577.6
one seal-out-149 truth-seal.ui FxFirst  -1583.6
