#!/usr/bin/env bash
# creature.sh KEY [KEY ...]: a creature from its words to the game (docs/CONTENT.md 7.10): every
# row named, of assets/gen3d/creatures/creatures.toml, painted and sculpted on a rented card and
# finished here.
#
#   creature.sh KEY...            everything: pictures (the row's `seeds`), a shape of each, the chosen
#                                 one finished into assets/content/models/creatures/KEY.glb
#   creature.sh --finish KEY...   the finish alone, from the shapes of an earlier run: after another
#                                 `picture` or `sculpt` was written into the row, or any other number
#   creature.sh --pod KEY...      the rented half alone
#
# A row without `picture` is finished with its first. What was made is in $GM_ART_WORK/creatures: look at
# pic/KEY-*.png (what was painted), KEY/joints.png (where the joints were found) and the sheet
# `gm-tools model ingest` writes, before believing it. The rented machine costs about $1 an hour and a
# creature half an hour of it at the most, nearly all of that the setting up: name several keys at once.
# It is taken down when this script ends, however it ends.
#
#   GM_GPU_POD   the tool that rents (up, run, push, pull, down)
#   GM_GPU       the cards, 24 GB or more, asked for in turn: what is free changes by the minute
#   GM_ART_WORK  where the work goes; GM_CREATURE_PY  a python with setup-library.sh's packages
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
POD="${GM_GPU_POD:-/mnt/nvme/gm-build/campaign/bin/gpu-pod}"
PY="${GM_CREATURE_PY:-/mnt/nvme/gm-build/art-cache/venv-gen2/bin/python}"
WORK="${GM_ART_WORK:?creature.sh: set GM_ART_WORK to a work directory}/creatures"
NAME=creatures
half=both
case "${1:-}" in --finish) half=finish; shift ;; --pod) half=pod; shift ;; esac
(($#)) || { echo "creature.sh: which creature?" >&2; exit 2; }
mkdir -p "$WORK"/{fig,raw,pic}

if [[ $half != finish ]]; then
  "$PY" -I "$HERE/figure.py" "$WORK/fig" "$@"
  trap '"$POD" down $NAME || echo "creature.sh: THE RENTED MACHINE MAY STILL BE UP: $POD down $NAME" >&2' EXIT
  up=
  while read -r card; do
    if "$POD" up $NAME --gpu "$card" --hours 2 --disk 90; then up=1; break; fi
  done <<< "${GM_GPU:-RTX 4090
RTX PRO 4000
RTX PRO 4500
RTX 6000 Ada
RTX A5000}"
  [[ -n $up ]] || { trap - EXIT; echo "creature.sh: no card is free now" >&2; exit 1; }
  "$POD" run $NAME -- 'mkdir -p /root/gen'
  "$POD" push $NAME "$HERE/pod/" /root/gen/ > /dev/null
  "$POD" push $NAME "$HERE/pc/cut.py" /root/gen/ > /dev/null
  "$POD" push $NAME "$WORK/fig/" /root/gen/ > /dev/null
  "$POD" run $NAME -- 'cd /root/gen && ./setup.sh > setup.log 2>&1; tail -n 2 setup.log'
  "$POD" run $NAME -- 'cd /root/gen && python3 paint.py jobs.json > paint.log 2>&1; grep paint: paint.log'
  "$POD" run $NAME -- 'cd /root/gen && python3 cut.py cut pic/*.png --side 1024'
  "$POD" run $NAME -- 'cd /root/gen && python3 sculpt.py raw cut/*.png > sculpt.log 2>&1; grep sculpt: sculpt.log'
  "$POD" pull $NAME /root/gen/pic/ "$WORK/pic/" > /dev/null
  "$POD" pull $NAME /root/gen/raw/ "$WORK/raw/" > /dev/null
  "$POD" down $NAME
  trap - EXIT
fi
[[ $half == pod ]] && exit 0
for key in "$@"; do
  "$PY" -I "$HERE/creature.py" "$key" --work "$WORK" --keep
done
echo "creature.sh: now a row in $ROOT/assets/content/creatures.toml (model = \"KEY\"), its words, and gm-tools content build"
