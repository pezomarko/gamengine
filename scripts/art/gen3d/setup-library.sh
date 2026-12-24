#!/usr/bin/env bash
# setup-library.sh user@host: what the library's queue needs beside setup.sh's (run that
# first: it makes ~/gm-ai, its `uv` and its env.sh). Everything goes under ~/gm-ai there and
# nothing anywhere else: no sudo, no system package, no service, nothing that listens.
# `ssh user@host 'rm -r ~/gm-ai'` removes it all.
#
#   scripts/art/gen3d/setup-library.sh pezo@192.168.1.41
#
# What it installs and under which licence (CONTENT.md 7.9 has the chain):
#   stable-diffusion.cpp, a prebuilt Vulkan binary (leejet, release master-1300-43c763e)  MIT
#   FLUX.2 [klein] 4B, 6-bit (black-forest-labs; unsloth's GGUF of it), and its VAE       Apache-2.0
#   Qwen3-4B, 6-bit, its text encoder (Qwen's own GGUF)                                   Apache-2.0
#   TripoSG, code at a pinned commit and weights (VAST-AI)                                MIT
#   DINOv2-large, inside TripoSG's weights                                                Apache-2.0
#   torch 2.4.1+cu121, diffusers, transformers, scikit-image, ...                         BSD-3 / Apache-2.0
#   fast-simplification, xatlas, trimesh (MIT), embreex (BSD; Embree Apache-2.0), scipy, numpy, Pillow
# What it does NOT use of TripoSG's repository, on purpose: `flashvdm` (Tencent's community
# licence, not for the EU; its `diso` is CC BY-NC) and the RMBG-1.4 background remover (BRIA,
# non-commercial). cut.py cuts the pictures; shape.py carves with scikit-image.
set -euo pipefail
HOST="${1:?setup-library.sh: user@host of the machine with the GPU}"
HERE="$(cd "$(dirname "$0")" && pwd)"
ssh -o BatchMode=yes "$HOST" '[[ -x ~/gm-ai/bin/uv && -f ~/gm-ai/env.sh ]]' || { echo "setup-library.sh: run setup.sh $HOST first" >&2; exit 1; }
rsync -a --exclude __pycache__ "$HERE/pc/" "$HOST:gm-ai/gen3d/"
ssh -o BatchMode=yes "$HOST" 'bash -s' <<'REMOTE'
set -euo pipefail
cd ~/gm-ai && . ./env.sh
mkdir -p dl models/{flux2,qwen3,triposg} sdcpp work/library
get() { [[ -s "$2" ]] && return; mkdir -p "$(dirname "$2")"; nice -n 19 curl -fsSL --retry 20 --retry-delay 5 -C - -o "$2.part" "$1"; mv "$2.part" "$2"; }
H=https://huggingface.co
get https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1300-43c763e/sd-master-43c763e-bin-Linux-Ubuntu-24.04-x86_64-vulkan.zip dl/sdcpp.zip
[[ -x sdcpp/sd-cli ]] || python3 -m zipfile -e dl/sdcpp.zip sdcpp
chmod +x sdcpp/sd-cli
get $H/unsloth/FLUX.2-klein-4B-GGUF/resolve/main/flux-2-klein-4b-Q6_K.gguf models/flux2/klein-4b-Q6_K.gguf
get $H/black-forest-labs/FLUX.2-klein-4B/resolve/main/vae/diffusion_pytorch_model.safetensors models/flux2/vae.safetensors
get $H/Qwen/Qwen3-4B-GGUF/resolve/main/Qwen3-4B-Q6_K.gguf models/qwen3/qwen3-4b-Q6_K.gguf
for f in feature_extractor_dinov2/preprocessor_config.json image_encoder_dinov2/config.json scheduler/scheduler_config.json \
         transformer/config.json vae/config.json image_encoder_dinov2/model.safetensors vae/diffusion_pytorch_model.safetensors \
         transformer/diffusion_pytorch_model.safetensors; do
  get "$H/VAST-AI/TripoSG/resolve/main/$f" "models/triposg/$f"
done
[[ -d TripoSG ]] || git clone -q https://github.com/VAST-AI-Research/TripoSG.git
git -C TripoSG checkout -q a2fce33522cebc080247ad35ab811aeeedc19581
[[ -d venv-sg ]] || uv venv -q --python 3.11 venv-sg
nice -n 19 uv pip install -q --python venv-sg/bin/python 'torch==2.4.1' 'torchvision==0.19.1' --index-url https://download.pytorch.org/whl/cu121
# Every version is named: left to itself the resolver takes a newer torch, and its four gigabytes.
nice -n 19 uv pip install -q --python venv-sg/bin/python 'torch==2.4.1+cu121' 'diffusers==0.32.2' 'transformers==4.49.0' 'accelerate==1.2.1' \
  'einops==0.8.0' 'huggingface-hub==0.28.1' 'trimesh==4.5.3' omegaconf 'scikit-image==0.25.0' 'numpy<2' 'scipy<1.15' 'jaxtyping==0.2.36' \
  'typeguard==4.4.1' 'Pillow==11.1.0' safetensors
[[ -d venv-fin ]] || uv venv -q --python 3.11 venv-fin
nice -n 19 uv pip install -q --python venv-fin/bin/python 'numpy==2.2.6' 'scipy==1.15.3' 'Pillow==11.1.0' 'xatlas==0.0.11' \
  'fast-simplification==0.1.12' 'embreex==2.17.7.post6' 'trimesh==4.6.8'
du -sh ~/gm-ai | sed 's/^/setup-library: /'
REMOTE
echo "setup-library: done"
