#!/usr/bin/env bash
# generate.sh KEY...: the rows' concept pictures to raw meshes, on the machine with the GPU.
#
#   GM_GEN3D_HOST=user@host scripts/art/gen3d/generate.sh pauldron bread_basket
#
# The host is one setup.sh has prepared (everything under its ~/gm-ai). The pictures go
# there, the generator runs under gpu-job.sh (the owner's use of the card comes first; one
# campaign job at a time, by the lock), the raw meshes come back to $GM_ART_WORK/raw/.
# Nothing is left running there.
set -euo pipefail
HOST="${GM_GEN3D_HOST:?generate.sh: set GM_GEN3D_HOST to user@host of the machine with the GPU}"
WORK="${GM_ART_WORK:?generate.sh: set GM_ART_WORK to the work directory}"
HERE="$(cd "$(dirname "$0")" && pwd)"
[[ $# -gt 0 ]] || { echo "usage: generate.sh KEY..." >&2; exit 2; }
pictures=()
for key in "$@"; do
  [[ -f "$HERE/concepts/$key.png" ]] || { echo "generate.sh: no concepts/$key.png (concept.py $key)" >&2; exit 1; }
  pictures+=("work/in/$key.png")
done
ssh -o BatchMode=yes "$HOST" 'mkdir -p ~/gm-ai/gen3d ~/gm-ai/work/in ~/gm-ai/work/raw'
scp -q -r "$HERE/pc/." "$HOST:gm-ai/gen3d/"
for key in "$@"; do scp -q "$HERE/concepts/$key.png" "$HOST:gm-ai/work/in/"; done
ssh -o BatchMode=yes "$HOST" ". ~/gm-ai/env.sh; cd ~/gm-ai; gen3d/gpu-job.sh venv/bin/python gen3d/gen.py work/raw ${pictures[*]} ${GM_GEN3D_ARGS:-} 2>&1" \
  | tr '\r' '\n' | grep -v -i -E 'warn|Downloading|_torch_pytree|torch.load'
mkdir -p "$WORK/raw"
for key in "$@"; do scp -q "$HOST:gm-ai/work/raw/$key.ply" "$WORK/raw/"; echo "$key: $WORK/raw/$key.ply"; done
