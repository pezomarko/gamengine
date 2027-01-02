#!/usr/bin/env bash
# setup.sh: a rented machine (campaign/bin/gpu-pod, 24 GB of GPU memory, runpod/pytorch with CUDA
# 12.8 and torch 2.8) made ready for creatures (docs/CONTENT.md 7.10). Run ON it, in /root/gen.
#
# The painter: FLUX.2 [klein] 4B (Apache-2.0). The sculptor: TRELLIS.2-4B (MIT, code and weights)
# with its sparse structure decoder from TRELLIS-image-large (MIT) and the picture encoder DINOv3
# ViT-L (Meta's DINOv3 License: royalty-free, commercial use not barred, a copy of the licence
# with any copy of the weights; taken from timm's own copy, which carries it).
#
# NOT installed, on purpose: nvdiffrast and nvdiffrec (NVIDIA Source Code License: research and
# evaluation only). TRELLIS.2 uses them to draw and to bake its .glb; the shape and its colours
# are made without them, and creature.py bakes. Nor RMBG-2.0 (BRIA, non-commercial): pictures come
# cut out (pc/cut.py). A stand-in module named nvdiffrast refuses whoever asks for it.
set -euo pipefail
cd "$(dirname "$0")"
TRELLIS=75fbf0183001ed9876c8dbb35de6b68552ee08bd
export PIP_ROOT_USER_ACTION=ignore PIP_BREAK_SYSTEM_PACKAGES=1 HF_XET_HIGH_PERFORMANCE=1
say() { echo "$(date +%T) setup: $*"; }

say "packages"
pip install -q --no-input "diffusers>=0.37" transformers accelerate sentencepiece timm easydict opencv-python-headless \
  trimesh plyfile zstandard ninja imageio scipy scikit-image tqdm huggingface_hub einops kornia
pip install -q --no-input xformers==0.0.32.post2 --index-url https://download.pytorch.org/whl/cu128 --no-deps

say "weights, in the background"
python3 - > weights.log 2>&1 <<'PY' &
from huggingface_hub import snapshot_download as get
get("microsoft/TRELLIS.2-4B", local_dir="models/trellis2", ignore_patterns=["*enc*", "*tex_dit_1_3B_512*", "texturing*"])
get("microsoft/TRELLIS-image-large", local_dir="models/trellis", allow_patterns=["ckpts/ss_dec_conv3d_16l8_fp16*"])
get("timm/vit_large_patch16_dinov3.lvd1689m", local_dir="models/dinov3", ignore_patterns=["*.bin"])
get("black-forest-labs/FLUX.2-klein-4B", local_dir="models/klein", ignore_patterns=["flux-2-klein*", "*.png", "*.jpg"])
print("WEIGHTS DONE")
PY
weights=$!

say "sources"
[ -d TRELLIS.2 ] || git clone -q --recursive https://github.com/microsoft/TRELLIS.2
git -C TRELLIS.2 checkout -q $TRELLIS
[ -d CuMesh ] || git clone -q --recursive https://github.com/JeffreyXiang/CuMesh          # MIT
[ -d FlexGEMM ] || git clone -q --recursive https://github.com/JeffreyXiang/FlexGEMM      # MIT
git -C CuMesh checkout -q 12289e1062f0603f2f0d0771b02e1395d247f26f
git -C CuMesh submodule -q update --init --recursive
git -C FlexGEMM checkout -q 6dd94a859c26ee8246888502eada3dd8ad85532e
git -C FlexGEMM submodule -q update --init --recursive
say "builds"
(pip install -q --no-input ./CuMesh --no-build-isolation > build-cumesh.log 2>&1; echo "CuMesh $?") &
(pip install -q --no-input ./FlexGEMM --no-build-isolation > build-flexgemm.log 2>&1; echo "FlexGEMM $?") &
(pip install -q --no-input ./TRELLIS.2/o-voxel --no-build-isolation --no-deps > build-ovoxel.log 2>&1; echo "o-voxel $?") &
mkdir -p stand-in/nvdiffrast
cat > stand-in/nvdiffrast/__init__.py <<'PY'
PY
cat > stand-in/nvdiffrast/torch.py <<'PY'
def __getattr__(name):
    if name.startswith("__"):
        raise AttributeError(name)
    raise RuntimeError("nvdiffrast is not used here: its licence is for research only")
PY
wait $weights || { tail -5 weights.log; exit 1; }
wait
say "ready"
