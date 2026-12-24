#!/usr/bin/env python3
"""A picture on a plain ground to the object alone (RGBA), centred.

    cut.py OUT_DIR PICTURE.png... [--side 512] [--like PICTURE.png]

The ground is what the picture's edge reaches over pixels near the ground's colour (the
border's median, followed across a slow gradient), and every patch of just that colour which
the object encloses (the eye of a handle). Prints a line a picture: the share of the picture
the object covers and what is wrong with it, if anything: `EDGE` (it runs out of the picture),
`MANY` (more than one thing of size), `EMPTY`. `--like` is for a repainted variant: the
base's picture, whose outline and frame it is cut to, so that both lie alike on one shape.
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter
from scipy import ndimage

FILL = 0.82  # the object's longest side as a share of the picture's


def ground_of(rgb):
    """The ground's colour at every pixel: a plane through the border's pixels, a channel."""
    h, w, _ = rgb.shape
    ys, xs = np.mgrid[0:h, 0:w]
    edge = np.zeros((h, w), bool)
    edge[:6], edge[-6:], edge[:, :6], edge[:, -6:] = True, True, True, True
    px = rgb[edge]
    mid = np.median(px, axis=0)
    keep = np.abs(px - mid).max(axis=1) < 24
    a = np.stack([xs[edge] / w, ys[edge] / h, np.ones(edge.sum())], 1)[keep]
    fit = np.linalg.lstsq(a, px[keep], rcond=None)[0]
    return np.stack([xs / w, ys / h, np.ones((h, w))], -1) @ fit


def outline(img, tolerance=16):
    """The mask of the object, and what is wrong with it."""
    rgb = np.asarray(img.convert("RGB")).astype(np.float64)
    h, w, _ = rgb.shape
    off = np.abs(rgb - ground_of(rgb)).max(axis=2)
    label, _ = ndimage.label(off <= tolerance)
    border = np.unique(np.concatenate([label[0], label[-1], label[:, 0], label[:, -1]]))
    ground = np.isin(label, border[border > 0])
    # Enclosed ground: plainly the ground's own colour, flat, and not a speck.
    tight, m = ndimage.label((off <= 7) & ~ground)
    if m:
        ids = np.arange(1, m + 1)
        area = ndimage.sum(np.ones_like(off), tight, ids)
        rough = ndimage.standard_deviation(rgb.mean(axis=2), tight, ids)
        for i in ids[(area > 0.0012 * h * w) & (rough < 2.2)]:
            ground |= tight == i
    thing = ndimage.binary_opening(~ground, iterations=1)
    parts, n = ndimage.label(thing)
    if n == 0:
        return None, ["EMPTY"]
    sizes = ndimage.sum(thing, parts, np.arange(1, n + 1))
    wrong = []
    if (sizes > 0.12 * sizes.max()).sum() > 1:
        wrong.append("MANY")
    thing = np.isin(parts, np.nonzero(sizes > 0.02 * sizes.max())[0] + 1)
    if thing[0].any() or thing[-1].any() or thing[:, 0].any() or thing[:, -1].any():
        wrong.append("EDGE")
    return thing, wrong


def cut(img, side=512, like=None):
    thing, wrong = outline(img)
    if like is not None:
        base, _ = outline(like)
        # The base's outline, less a rim where the variant's own colours give way to ground.
        if thing is not None:
            same = (thing & base).sum() / max(1, (thing | base).sum())
            wrong = [] if same > 0.93 else [f"MOVED {same:.2f}"]
        thing = base
    if thing is None:
        return None, wrong, 0.0
    alpha = Image.fromarray((thing * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8))
    rgba = img.convert("RGB").copy()
    rgba.putalpha(alpha)
    rgba = rgba.crop(alpha.point(lambda v: 255 if v > 128 else 0).getbbox())
    scale = side * FILL / max(rgba.size)
    rgba = rgba.resize((max(1, round(rgba.width * scale)), max(1, round(rgba.height * scale))), Image.LANCZOS)
    page = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    page.paste(rgba, ((side - rgba.width) // 2, (side - rgba.height) // 2))
    return page, wrong, float(thing.mean())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path)
    ap.add_argument("pictures", nargs="+", type=Path)
    ap.add_argument("--side", type=int, default=512)
    ap.add_argument("--like", type=Path)
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    for path in args.pictures:
        page, wrong, share = cut(Image.open(path), args.side, Image.open(args.like) if args.like else None)
        if page is not None:
            page.save(args.out / path.name)
        print(f"cut: {path.stem} {share:.2f} {' '.join(wrong) or 'ok'}")
    sys.stdout.flush()


if __name__ == "__main__":
    main()
