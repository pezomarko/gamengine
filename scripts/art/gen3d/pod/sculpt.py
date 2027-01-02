#!/usr/bin/env python3
"""A cut-out picture to a painted shape on a rented card: TRELLIS.2-4B (Microsoft, MIT).

    sculpt.py OUT_DIR PICTURE.png... [--seeds 1,2] [--type 1024_cascade|1536_cascade]

Writes OUT_DIR/<picture>-<seed>.npz for creature.py: `v` (+Y up, the face on +Z), `f`, `c` (the
base colour at each vertex, sRGB bytes, read from the model's own colour voxels). Nothing here
draws: the two renderers of the repository are for research only and are not installed (setup.sh).
"""
import argparse
import os
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
os.environ.setdefault("ATTN_BACKEND", "sdpa")
os.environ.setdefault("SPARSE_ATTN_BACKEND", "xformers")
os.environ.setdefault("PYTORCH_CUDA_ALLOC_CONF", "expandable_segments:True")
sys.path[:0] = [str(HERE / "stand-in"), str(HERE / "TRELLIS.2")]

import json  # noqa: E402

import numpy as np  # noqa: E402
import timm  # noqa: E402
import torch  # noqa: E402
import torch.nn.functional as F  # noqa: E402
from PIL import Image  # noqa: E402
from trellis2.modules import image_feature_extractor  # noqa: E402
from trellis2.pipelines import Trellis2ImageTo3DPipeline, rembg  # noqa: E402


class Eye:
    """DINOv3 ViT-L from timm's weights, asked as TRELLIS.2 asks the other copy of them: every
    token after the last block, without the model's closing norm."""

    def __init__(self, **_):
        self.model = timm.create_model("vit_large_patch16_dinov3.lvd1689m", pretrained=False, dynamic_img_size=True,
                                       checkpoint_path=str(HERE / "models/dinov3/model.safetensors"), num_classes=0)
        self.model.norm = torch.nn.Identity()
        self.model.eval()
        self.image_size = 512

    def to(self, device):
        self.model.to(device)

    def cuda(self):
        self.model.cuda()

    def cpu(self):
        self.model.cpu()

    @torch.no_grad()
    def __call__(self, pictures):
        side = self.image_size
        x = np.stack([np.asarray(p.resize((side, side), Image.LANCZOS).convert("RGB"), np.float32) / 255 for p in pictures])
        x = torch.from_numpy(x).permute(0, 3, 1, 2).cuda()
        mean, std = (torch.tensor(t, device=x.device).view(1, 3, 1, 1) for t in ((0.485, 0.456, 0.406), (0.229, 0.224, 0.225)))
        y = self.model.forward_features((x - mean) / std)
        return F.layer_norm(y, y.shape[-1:])


def as_written():
    """The weights are read a moment later: nobody waits for random ones first (105 s of them),
    and one that the file does not have is said."""
    for name in ("uniform_", "normal_", "trunc_normal_", "xavier_uniform_", "xavier_normal_", "kaiming_uniform_", "kaiming_normal_"):
        setattr(torch.nn.init, name, lambda t, *a, **k: t)
    read = torch.nn.Module.load_state_dict

    def load_state_dict(self, state, *args, **kwargs):
        got = read(self, state, *args, **kwargs)
        # (A table worked out at the start, `rope_phases`, is a buffer and in no file.)
        lost = set(got.missing_keys) & {name for name, _ in self.named_parameters()}
        if lost:
            sys.exit(f"sculpt: {type(self).__name__} lacks weights: {sorted(lost)[:4]}")
        return got
    torch.nn.Module.load_state_dict = load_state_dict


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path)
    ap.add_argument("pictures", nargs="+", type=Path)
    ap.add_argument("--seeds", default="1")
    ap.add_argument("--type", default="1024_cascade")
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    as_written()
    image_feature_extractor.DinoV3FeatureExtractor = Eye
    rembg.BiRefNet = lambda **_: None
    home = HERE / "models/trellis2"
    conf = json.loads((home / "pipeline.json").read_text())
    conf["args"]["models"]["sparse_structure_decoder"] = str(HERE / "models/trellis/ckpts/ss_dec_conv3d_16l8_fp16")
    conf["args"]["models"].pop("tex_slat_flow_model_512", None)
    (home / "creature.json").write_text(json.dumps(conf))
    t0 = time.time()
    pipe = Trellis2ImageTo3DPipeline.from_pretrained(str(home), "creature.json")
    pipe.to("cuda")
    print(f"sculpt: loaded in {time.time() - t0:.1f} s", flush=True)
    for path in args.pictures:
        for seed in map(int, args.seeds.split(",")):
            out = args.out / f"{path.stem}-{seed}.npz"
            if out.exists():
                continue
            t0 = time.time()
            torch.cuda.reset_peak_memory_stats()
            mesh = pipe.run(Image.open(path), seed=seed, pipeline_type=args.type)[0]
            t1 = time.time()
            colour = torch.cat([mesh.query_attrs(part) for part in mesh.vertices.split(500000)])[:, mesh.layout["base_color"]]
            v = mesh.vertices.cpu().numpy()
            np.savez(out, v=np.stack([v[:, 0], v[:, 2], -v[:, 1]], 1).astype(np.float32), f=mesh.faces.cpu().numpy(),
                     c=(colour.clamp(0, 1) * 255).round().byte().cpu().numpy())
            print(f"sculpt: {out.name} {t1 - t0:.1f} s and {time.time() - t1:.1f} s, {len(mesh.faces)} faces, "
                  f"peak {torch.cuda.max_memory_allocated() / 2**30:.1f} GB", flush=True)
            del mesh, colour
            torch.cuda.empty_cache()


if __name__ == "__main__":
    main()
