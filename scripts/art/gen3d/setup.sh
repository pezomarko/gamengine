#!/usr/bin/env bash
# setup.sh user@host: the generator on a machine with an NVIDIA GPU (4 GB of free memory or
# more; measured on a GTX 1060 6 GB: 3,050 MiB reserved), without touching that machine's
# system. Everything goes under ~/gm-ai there and nothing anywhere else: a standalone `uv`,
# a Python 3.11 of its own, a virtual environment, TripoSR's source at a pinned commit and
# its weights, and their caches. No sudo, no system package, no service, no shell-profile
# line, nothing that listens. To remove it all: `ssh user@host 'rm -r ~/gm-ai'`.
#
#   scripts/art/gen3d/setup.sh pezo@192.168.1.41
#
# What it installs and under which licence (CONTENT.md 7.8 has the chain):
#   TripoSR, code and weights (stabilityai/TripoSR, 1.68 GB)       MIT
#   torch 2.4.1 + cu121 (the last CUDA build line with Pascal GPUs)  BSD-3-Clause
#   transformers, huggingface-hub, omegaconf, einops, trimesh, imageio, numpy, Pillow,
#   PyMCubes                                                         Apache-2.0 / MIT / BSD
# What it does NOT install, on purpose: `rembg` (its default model since 2026 is BRIA's,
# which is not free for commercial use: concept.py cuts the pictures itself) and
# `torchmcubes` (needs a compiler; PyMCubes does its one function). pc/shim/ stands in for both.
set -euo pipefail
HOST="${1:?setup.sh: user@host of the machine with the GPU}"
HERE="$(cd "$(dirname "$0")" && pwd)"
TRIPOSR=107cefdc244c39106fa830359024f6a2f1c78871
ssh -o BatchMode=yes "$HOST" 'mkdir -p ~/gm-ai/bin ~/gm-ai/dl ~/gm-ai/gen3d ~/gm-ai/work/in ~/gm-ai/work/raw'
scp -q -r "$HERE/pc/." "$HOST:gm-ai/gen3d/"
ssh -o BatchMode=yes "$HOST" TRIPOSR="$TRIPOSR" 'bash -s' <<'REMOTE'
set -euo pipefail
cd ~/gm-ai
cat > env.sh <<'ENV'
# Everything the generator touches stays under ~/gm-ai (source this; nothing else is changed).
export GM_AI="$HOME/gm-ai"
export PATH="$GM_AI/bin:$PATH"
export UV_CACHE_DIR="$GM_AI/cache/uv" UV_PYTHON_INSTALL_DIR="$GM_AI/python" UV_TOOL_DIR="$GM_AI/uv-tools" UV_NO_CONFIG=1 UV_PYTHON_PREFERENCE=only-managed
export UV_HTTP_TIMEOUT=600 UV_CONCURRENT_DOWNLOADS=3
export HF_HOME="$GM_AI/cache/hf" TORCH_HOME="$GM_AI/cache/torch" XDG_CACHE_HOME="$GM_AI/cache/xdg" U2NET_HOME="$GM_AI/cache/u2net"
export PIP_CACHE_DIR="$GM_AI/cache/pip" NUMBA_CACHE_DIR="$GM_AI/cache/numba" MPLCONFIGDIR="$GM_AI/cache/mpl"
export HF_HUB_DISABLE_TELEMETRY=1 DO_NOT_TRACK=1 PYTHONNOUSERSITE=1
ENV
. ./env.sh
if [[ ! -x bin/uv ]]; then
  curl -sSL -o dl/uv.tar.gz https://github.com/astral-sh/uv/releases/latest/download/uv-x86_64-unknown-linux-gnu.tar.gz
  tar xzf dl/uv.tar.gz -C dl && cp dl/uv-x86_64-unknown-linux-gnu/uv bin/
fi
[[ -d venv ]] || nice -n 19 uv venv --python 3.11 venv
nice -n 19 uv pip install --python venv/bin/python 'torch==2.4.1' 'torchvision==0.19.1' --index-url https://download.pytorch.org/whl/cu121
nice -n 19 uv pip install --python venv/bin/python 'omegaconf==2.3.0' 'einops==0.7.0' 'transformers==4.35.0' 'trimesh==4.0.5' \
  'huggingface-hub<0.26' 'numpy<2' Pillow PyMCubes imageio
[[ -d TripoSR ]] || git clone -q https://github.com/VAST-AI-Research/TripoSR.git
git -C TripoSR checkout -q "$TRIPOSR"
venv/bin/python -c 'import torch; assert torch.cuda.is_available(), "no CUDA device"; print("setup:", torch.__version__, torch.cuda.get_device_name(0))'
du -sh ~/gm-ai | sed 's/^/setup: /'
REMOTE
echo "setup: done. The weights (1.68 GB) come with the first generate.sh. To remove everything: ssh $HOST 'rm -r ~/gm-ai'"
