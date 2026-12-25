#!/usr/bin/env python3
"""A picture to a shape, on the GPU: TripoSG (VAST-AI-Research, MIT, code and weights).

    shape.py OUT_DIR PICTURE.png... [--steps 20] [--guidance 7] [--seed 1] [--depth 8]

Each picture is RGBA, the object cut out (cut.py). Writes OUT_DIR/<name>.ply: geometry alone,
closed, standing upright with its front on -Y as the model's training set stands things
(turned here to +Z up). Its authors state 8 GB of GPU memory; a 6 GB card does it because the
three models take turns: the picture encoder over every picture, then the transformer, then
the decoder, each in 16-bit floats and off the card before the next. Every result is written
as it is done and what is there is skipped, so a run that was stopped goes on where it was.

Not used, on purpose: the repository's `flashvdm` decoder (Tencent's licence, not for the EU,
and `diso`, CC BY-NC) and its background remover (BRIA's, non-commercial).
"""
import argparse
import os
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("GM_AI", HERE.parent))
sys.path.insert(0, str(ROOT / "TripoSG"))
MODELS = ROOT / "models" / "triposg"

import numpy as np  # noqa: E402
import torch  # noqa: E402
from PIL import Image  # noqa: E402

GPU, HALF = "cuda:0", torch.float16

# A Pascal card's attention kernel is 25 times slower in 16-bit floats than in 32 (measured on
# the GTX 1060: 688 ms against 27): the weights stay in 16, the attention is done in 32.
_attention = torch.nn.functional.scaled_dot_product_attention


def attention(q, k, v, *args, **kwargs):
    return _attention(q.float(), k.float(), v.float(), *args, **kwargs).to(q.dtype)


torch.nn.functional.scaled_dot_product_attention = attention


def say(*words):
    print(*words, flush=True)


def framed(path, pad=0.1):
    """The object on white, a tenth of its longer side round it, square: as the model saw its
    training pictures."""
    im = Image.open(path).convert("RGBA")
    a = np.asarray(im)[:, :, 3]
    ys, xs = np.nonzero(a > 8)
    im = im.crop((xs.min(), ys.min(), xs.max() + 1, ys.max() + 1))
    side = int(round(max(im.size) * (1 + 2 * pad)))
    page = Image.new("RGBA", (side, side), (255, 255, 255, 255))
    page.alpha_composite(im, ((side - im.width) // 2, (side - im.height) // 2))
    return page.convert("RGB")


def half_weights():
    """The transformer in 16-bit floats, once (5.8 GB of 32-bit ones otherwise read each run)."""
    from triposg.models.transformers import TripoSGDiTModel
    home = MODELS / "transformer-fp16"
    if not (home / "config.json").exists():
        model = TripoSGDiTModel.from_pretrained(MODELS / "transformer", torch_dtype=HALF, low_cpu_mem_usage=True)
        model.save_pretrained(MODELS / "transformer-fp16.part")
        (MODELS / "transformer-fp16.part").rename(home)
        del model
    return TripoSGDiTModel.from_pretrained(home, torch_dtype=HALF, low_cpu_mem_usage=True)


@torch.no_grad()
def see(todo, store):
    from transformers import BitImageProcessor, Dinov2Model
    todo = [(n, p) for n, p in todo if not (store / f"{n}.seen.pt").exists()]
    if not todo:
        return
    eye = BitImageProcessor.from_pretrained(MODELS / "feature_extractor_dinov2")
    model = Dinov2Model.from_pretrained(MODELS / "image_encoder_dinov2", torch_dtype=HALF).to(GPU)
    for name, path in todo:
        pixels = eye(framed(path), return_tensors="pt").pixel_values.to(GPU, HALF)
        torch.save(model(pixels).last_hidden_state.cpu(), store / f"{name}.seen.pt")
    del model
    torch.cuda.empty_cache()


@torch.no_grad()
def dream(names, store, args):
    from diffusers.schedulers import FlowMatchEulerDiscreteScheduler  # noqa: F401
    from triposg.schedulers import RectifiedFlowScheduler
    names = [n for n in names if not (store / f"{n}.latent.pt").exists()]
    if not names:
        return
    t0 = time.time()
    model = half_weights().to(GPU).eval()
    say(f"shape: transformer loaded in {time.time() - t0:.1f} s")
    for name in names:
        t0 = time.time()
        scheduler = RectifiedFlowScheduler.from_pretrained(MODELS / "scheduler")
        scheduler.set_timesteps(args.steps, device=GPU)
        seen = torch.load(store / f"{name}.seen.pt").to(GPU, HALF)
        both = torch.cat([torch.zeros_like(seen), seen])
        rng = torch.Generator(device="cpu").manual_seed(args.seed)
        x = torch.randn((1, args.tokens, model.config.in_channels), generator=rng).to(GPU, HALF)
        for t in scheduler.timesteps:
            v = model(torch.cat([x, x]), t.expand(2), encoder_hidden_states=both, return_dict=False)[0]
            blank, want = v.chunk(2)
            x = scheduler.step(blank + args.guidance * (want - blank), t, x, return_dict=False)[0].to(HALF)
        torch.save(x.cpu(), store / f"{name}.latent.part")
        (store / f"{name}.latent.part").rename(store / f"{name}.latent.pt")
        say(f"shape: {name} dreamt in {time.time() - t0:.1f} s, peak {torch.cuda.max_memory_allocated() / 2**20:.0f} MiB")
    del model
    torch.cuda.empty_cache()


class Field:
    """The decoder over one latent: the self-attention once, then points by the hundred thousand."""

    def __init__(self, vae, latent):
        self.vae = vae
        x = vae.post_quant(latent)
        for block in vae.decoder.blocks[:-1]:
            x = block(x)
        self.kv = x

    def __call__(self, points, chunk=60000):
        d, out = self.vae.decoder, []
        for part in points.split(chunk):
            q = d.proj_query(self.vae.embedder(part.to(GPU, HALF)[None]))
            out.append(-d.proj_out(d.norm_out(d.blocks[-1](q, encoder_hidden_states=self.kv)))[0, :, 0].float())
        return torch.cat(out)


@torch.no_grad()
def solid(field, coarse, depth, level_=1.0, reach=1.005, band=6.0):
    """The field on a grid of 2^depth + 1 a side: whole at 2^coarse, then only round the
    surface at each finer grid. The field is a logit that runs out to ten and more away from
    the surface: a coarse point is asked again finer when it is within two of a change of
    sign, or when its own value says a surface is near (a blade thinner than a coarse cell
    changes no sign). The surface is where the field is `level_`: at nought a
    thin wall is torn (a tent's canvas) and a haft has gaps, at one they are whole and nothing
    else is thicker to the eye, at four a rim grows lumps."""
    n = 2 ** coarse + 1
    axis = torch.linspace(-reach, reach, n, device=GPU)
    grid = field(torch.stack(torch.meshgrid(axis, axis, axis, indexing="ij"), -1).view(-1, 3)).view(n, n, n) - level_
    asked = [grid.numel()]
    for level in range(depth - coarse):
        inside = (grid > 0).float()[None, None]
        width = 5 if level == 0 else 3
        near = torch.nn.functional.max_pool3d(inside, width, 1, width // 2) != -torch.nn.functional.max_pool3d(-inside, width, 1, width // 2)
        if level == 0:
            near |= torch.nn.functional.max_pool3d((grid.abs() < band).float()[None, None], 3, 1, 1) > 0
        n = 2 * n - 1
        fine = torch.nn.functional.interpolate(grid[None, None], size=(n, n, n), mode="trilinear", align_corners=True)[0, 0]
        near = torch.nn.functional.interpolate(near.float(), size=(n, n, n), mode="nearest")[0, 0] > 0
        at = near.nonzero()
        asked.append(len(at))
        fine[at[:, 0], at[:, 1], at[:, 2]] = field(at.float() / (n - 1) * 2 * reach - reach) - level_
        grid = fine
    return grid.cpu().numpy(), reach, asked


def write_ply(path, verts, faces):
    head = ("ply\nformat binary_little_endian 1.0\nelement vertex %d\nproperty float x\nproperty float y\nproperty float z\n"
            "element face %d\nproperty list uchar int vertex_indices\nend_header\n") % (len(verts), len(faces))
    rows = np.empty(len(faces), dtype=[("n", "u1"), ("v", "<i4", (3,))])
    rows["n"], rows["v"] = 3, faces
    part = path.with_suffix(".part")
    with open(part, "wb") as f:
        f.write(head.encode())
        f.write(verts.astype("<f4").tobytes())
        f.write(rows.tobytes())
    part.rename(path)


def carve(names, store, out, args):
    from skimage import measure
    from triposg.models.autoencoders import TripoSGVAEModel
    names = [n for n in names if not (out / f"{n}.ply").exists()]
    if not names:
        return
    vae = TripoSGVAEModel.from_pretrained(MODELS / "vae", torch_dtype=HALF).to(GPU).eval()
    for name in names:
        t0 = time.time()
        with torch.no_grad():
            grid, reach, asked = solid(Field(vae, torch.load(store / f"{name}.latent.pt").to(GPU, HALF)), args.coarse, args.depth, args.level)
        if not (grid > 0).any():
            say(f"shape: {name} EMPTY")
            continue
        t1 = time.time()
        verts, faces, _, _ = measure.marching_cubes(grid, 0.0)
        verts = verts / (grid.shape[0] - 1) * 2 * reach - reach
        # The model's axes are +Y up with the front on +Z: here +Z up, the front on -Y.
        verts = np.stack([verts[:, 0], -verts[:, 2], verts[:, 1]], 1)
        write_ply(out / f"{name}.ply", verts, faces[:, ::-1])
        say(f"shape: {name} carved in {t1 - t0:.1f} + {time.time() - t1:.1f} s, {len(verts)} vertices, {len(faces)} triangles, asked {asked}")
    del vae
    torch.cuda.empty_cache()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path)
    ap.add_argument("pictures", nargs="+", type=Path)
    ap.add_argument("--steps", type=int, default=20)
    ap.add_argument("--guidance", type=float, default=7.0)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--tokens", type=int, default=2048)
    ap.add_argument("--coarse", type=int, default=6)
    ap.add_argument("--depth", type=int, default=8)
    ap.add_argument("--level", type=float, default=1.0)
    args = ap.parse_args()
    store = args.out / "steps"
    store.mkdir(parents=True, exist_ok=True)
    todo = [(p.stem, p) for p in args.pictures if not (args.out / f"{p.stem}.ply").exists()]
    t0 = time.time()
    see(todo, store)
    say(f"shape: {len(todo)} pictures seen in {time.time() - t0:.1f} s")
    names = [n for n, _ in todo]
    dream(names, store, args)
    carve(names, store, args.out, args)


if __name__ == "__main__":
    main()
