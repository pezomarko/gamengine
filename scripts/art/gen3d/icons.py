#!/usr/bin/env python3
"""An item's icon drawn from its own model (CONTENT.md 7.9), so that a thing looks the same in
the bag as in the hand: a proposal, wired into nothing.

    icons.py OUT_DIR KEY...         <key>.png of 128 pixels each, in the icon sheets' style
    icons.py --sheet FILE KEY...    the same beside painted icons of the sheet, at the sizes a
                                    player sees: to judge them by

The style is `assets/content/icons/PROMPTS.toml`'s: one thing, centred, lit from the upper
left, a crisp outline with a bright edge, on the sheet's plain very dark brown; a long thing
lies from the lower left to the upper right, out of the corner where a cell writes its key.
No GPU and no Blender: rays (Embree), as model.py's. $GM_ART_LIBRARY holds the models.
"""
import json
import math
import struct
import io
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE / "pc"))
import library  # noqa: E402
import model as M  # noqa: E402

SIDE, FINE = 128, 4
PAINTED = library.ROOT / "assets/content/icons/src"


def read_glb(path):
    data = Path(path).read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    doc, body = json.loads(data[20:20 + size]), data[28 + size:]

    def view(i):
        v = doc["bufferViews"][i]
        return body[v["byteOffset"]:v["byteOffset"] + v["byteLength"]]
    pos, nrm = (np.frombuffer(view(i), "<f4").reshape(-1, 3).astype(np.float64) for i in (0, 1))
    uv = np.frombuffer(view(2), "<u2").reshape(-1, 2) / 65535
    tris = np.frombuffer(view(3), "<u2").reshape(-1, 3).astype(np.int64)
    return pos, nrm, uv, tris, np.asarray(Image.open(io.BytesIO(view(4))).convert("RGB")).astype(np.float64) / 255


def ground():
    """The painted icons' own ground: the median of their borders."""
    edge = []
    for path in sorted(PAINTED.glob("ab_*.png"))[:30]:
        im = np.asarray(Image.open(path).convert("RGB"))
        edge.append(np.concatenate([im[:3].reshape(-1, 3), im[-3:].reshape(-1, 3)]))
    return np.median(np.concatenate(edge), axis=0) / 255


def draw(key, row, dark):
    pos, nrm, uv, tris, atlas = read_glb(library.STORE / "done" / f"{key}.glb")
    if row["kind"] == "prop":
        # Turned a little about its length, then laid from the lower left to the upper right.
        turn = M.rotation((0, 0, row.get("icon_turn", 25)))
        pos, nrm = pos @ turn.T, nrm @ turn.T
        a = math.radians(45)
        right = np.array([math.cos(a), 0, math.sin(a)])
        up = np.array([-math.sin(a), 0, math.cos(a)])
        if row["family"] == "shields":      # a shield stands
            right, up = np.array([1.0, 0, 0]), np.array([0, 0, 1.0])
        # The piece's +Z goes along `right + up`.
        back = np.array([0, -1.0, 0])
    else:
        pos, nrm = (np.stack([v[:, 0], -v[:, 2], v[:, 1]], 1) for v in (pos, nrm))
        back, right, up, _ = M.camera((row.get("icon_turn", 28), 20), pos)
    rays = M.Rays(pos, tris)
    q = np.stack([pos @ right, pos @ up], 1)
    lo, hi = q.min(0), q.max(0)
    n = SIDE * FINE
    scale = n * 0.80 / max(hi - lo)
    mid = (lo + hi) / 2
    ys, xs = np.mgrid[0:n, 0:n]
    x, y = (xs.ravel() + 0.5 - n / 2) / scale + mid[0], (n / 2 - ys.ravel() - 0.5) / scale + mid[1]
    depth = (pos @ back).max() + rays.size
    face, where = rays.first(x[:, None] * right + y[:, None] * up + depth * back, np.tile(-back, (n * n, 1)))
    hit = face >= 0
    tri = tris[face[hit]]
    w = M.weights(where[hit], *(pos[tri[:, k]] for k in range(3)))
    normal = (nrm[tri] * w[:, :, None]).sum(1)
    normal /= np.maximum(np.linalg.norm(normal, axis=1), 1e-9)[:, None]
    t = (uv[tri] * w[:, :, None]).sum(1) * atlas.shape[0]
    paint = M.to_linear(M.sampled(atlas, t[:, 0], t[:, 1]))
    key_way = back * 0.62 - right * 0.62 + up * 0.62
    key_way /= np.linalg.norm(key_way)
    half = key_way + back
    half /= np.linalg.norm(half)
    lit = 0.30 + 0.95 * np.clip(normal @ key_way, 0, 1) + 0.10 * np.clip(normal @ (right * 0.8 + back * 0.6), 0, 1)
    gleam = np.clip(normal @ half, 0, 1) ** 24 * 0.30
    lab = M.to_lab(M.to_srgb(paint * lit[:, None] + gleam[:, None] * (0.35 + 0.65 * paint)))
    # Bright enough to read at 38 dots: the light parts of every icon as light as one another's.
    top = np.percentile(lab[:, 0], 92)
    lab[:, 0] = np.clip(lab[:, 0] * min(1.45, 0.82 / max(top, 1e-3)), 0, 0.97)
    lab[:, 1:] *= 1.22
    page = np.zeros((n * n, 3))
    page[hit] = M.to_linear(M.from_lab(lab))
    page = page.reshape(n, n, 3)
    mask = hit.reshape(n, n)
    # The bright edge, a dot wide, where the outline faces the light; a dark one where it does not.
    soft = ndimage.gaussian_filter(mask.astype(float), FINE * 1.2)
    gy, gx = np.gradient(soft)
    length = np.maximum(np.hypot(gx, gy), 1e-6)
    facing = (gx + gy) / length / math.sqrt(2)      # the slope climbs into the piece: away from the upper left
    rim = mask & (ndimage.distance_transform_edt(mask) < FINE * 1.5)
    page[rim] += (np.clip(facing, 0, 1)[rim] ** 2 * 0.42)[:, None] * (0.45 + 0.55 * np.clip(page[rim] * 2, 0, 1))
    page[rim] *= (1 - 0.45 * np.clip(-facing, 0, 1)[rim])[:, None]
    # A breath of warm light behind it, as the painted ones have.
    far = np.hypot(xs - n / 2, ys - n / 2) / (n / 2)
    bed = M.to_linear(dark)[None, None] * (1 + 1.1 * np.clip(1 - far, 0, 1) ** 1.5)[:, :, None]
    alpha = mask.astype(float)[:, :, None]
    page = page * alpha + bed * (1 - alpha)
    small = page.reshape(SIDE, FINE, SIDE, FINE, 3).mean((1, 3))
    return Image.fromarray(np.rint(M.to_srgb(small) * 255).astype(np.uint8))


def sheet(out, icons):
    """Three lines: the painted sheet's own, then these; at 128, 76 (38 dots at 1440p) and 38."""
    own = [k for k in ("ab_sword", "ab_greataxe", "ab_shield_wall", "ab_staff", "it_kit", "it_ball", "ab_dagger", "ab_crossbow", "ab_bow", "ab_wand") if (PAINTED / f"{k}.png").exists()]
    lines = [("painted, in the game today", [(k, Image.open(PAINTED / f"{k}.png").convert("RGB")) for k in own]), ("drawn from the models", icons)]
    cell = 140
    width = cell * max(len(line) for _, line in lines) + 12
    page = Image.new("RGB", (width, len(lines) * 312), (35, 26, 20))
    pen, font = ImageDraw.Draw(page), ImageFont.load_default(14)
    for j, (title, line) in enumerate(lines):
        y = j * 312
        pen.text((10, y + 6), title, fill=(240, 200, 90), font=font)
        for i, (k, im) in enumerate(line):
            x, at = 10 + i * cell, y + 28
            for side in (128, 76, 38):
                page.paste(im.resize((side, side), Image.LANCZOS), (x, at))
                pen.rectangle((x - 1, at - 1, x + side, at + side), outline=(92, 74, 46))
                at += side + 6
            pen.text((x, at), k[:19], fill=(225, 215, 200), font=font)
    page.save(out)


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    rows = {r["key"]: r for r in library.plan()["pieces"]}
    dark = ground()
    icons = [(k, draw(k, rows[k], dark)) for k in sys.argv[3 if sys.argv[1] == "--sheet" else 2:]]
    if sys.argv[1] == "--sheet":
        sheet(sys.argv[2], icons)
    else:
        out = Path(sys.argv[1])
        out.mkdir(parents=True, exist_ok=True)
        for k, im in icons:
            im.save(out / f"{k}.png")


if __name__ == "__main__":
    main()
