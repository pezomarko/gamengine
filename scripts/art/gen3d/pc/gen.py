#!/usr/bin/env python3
"""A concept picture to a raw mesh, on the GPU (TripoSR, MIT code and weights).

    gen.py OUT_DIR PICTURE.png... [--resolution 256] [--chunk 8192] [--half] [--cpu]

Each picture is RGBA, the object cut out (concept.py). Writes OUT_DIR/<name>.ply (vertex
colours) and prints, per picture, the seconds and the GPU memory it took. Run by generate.sh,
which holds the GPU lock and has checked that the owner is not using the card.
"""
import argparse
import os
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "shim"))
sys.path.insert(0, str(Path(os.environ.get("GM_AI", HERE.parent)) / "TripoSR"))

import numpy as np  # noqa: E402
import torch  # noqa: E402
from PIL import Image  # noqa: E402
from tsr.system import TSR  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path)
    ap.add_argument("pictures", nargs="+", type=Path)
    ap.add_argument("--resolution", type=int, default=256, help="the marching cubes' grid")
    ap.add_argument("--chunk", type=int, default=8192)
    ap.add_argument("--threshold", type=float, default=25.0)
    ap.add_argument("--half", action="store_true", help="the model in 16-bit floats")
    ap.add_argument("--cpu", action="store_true")
    args = ap.parse_args()
    device = "cpu" if args.cpu else "cuda:0"
    args.out.mkdir(parents=True, exist_ok=True)

    t0 = time.time()
    model = TSR.from_pretrained("stabilityai/TripoSR", config_name="config.yaml", weight_name="model.ckpt")
    model.renderer.set_chunk_size(args.chunk)
    model.to(device)
    if args.half:
        model.half()
    print(f"model loaded in {time.time() - t0:.1f} s", flush=True)

    for path in args.pictures:
        rgba = np.asarray(Image.open(path).convert("RGBA")).astype(np.float32) / 255.0
        rgb = rgba[:, :, :3] * rgba[:, :, 3:4] + (1 - rgba[:, :, 3:4]) * 0.5
        image = Image.fromarray((rgb * 255.0).astype(np.uint8))
        if device != "cpu":
            torch.cuda.reset_peak_memory_stats()
        t1 = time.time()
        with torch.no_grad(), torch.autocast("cuda", dtype=torch.float16, enabled=args.half and device != "cpu"):
            codes = model([image], device=device)
        t2 = time.time()
        with torch.no_grad():
            meshes = model.extract_mesh(codes.float(), True, resolution=args.resolution, threshold=args.threshold)
        t3 = time.time()
        mesh = meshes[0]
        mesh.export(args.out / f"{path.stem}.ply")
        peak = torch.cuda.max_memory_allocated() / 2**20 if device != "cpu" else 0
        held = torch.cuda.max_memory_reserved() / 2**20 if device != "cpu" else 0
        print(f"{path.stem}: codes {t2 - t1:.1f} s, mesh {t3 - t2:.1f} s, {len(mesh.vertices)} vertices, "
              f"{len(mesh.faces)} triangles, peak {peak:.0f} MiB allocated, {held:.0f} MiB reserved", flush=True)


if __name__ == "__main__":
    main()
