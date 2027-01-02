#!/usr/bin/env python3
"""A generated humanoid on the game's rig (docs/CONTENT.md 7.10), without Blender:

    creature.py KEY --work DIR [--raw FILE.npz] [--keep]

Reads the row KEY of assets/gen3d/creatures/creatures.toml and the raw shape a generator made
(`v` metres or any unit, +Y up, the face on +Z; `f`; `c` the colour of every vertex, sRGB
bytes), and writes assets/content/models/creatures/KEY.glb: cut down to the row's triangles,
one atlas, the standard rig's 54 bones (MODELS.md 2) and weights, in the T-pose every clip of
the game is made against. In order:

1. the solid: the shape as voxels, and in them the joints (where an arm leaves the trunk, where
   it is thinnest before the hand, where the legs part). A row may overrule any of them.
2. its own hands are taken off at the wrist and a body of the game's are put on
   (`hands = "brute"`), a generator's fingers being four, or six, or one lump, and the game
   closing five round every haft (MODELS.md 9.2).
3. the cut (quadric, the head spared), the weights (bone heat: each bone warms the skin it
   sees, and the warmth spreads over the skin), then the limbs turned straight into the T-pose.
4. the size: the head's joint where the frame's is, the crown under the frame's ceiling.
5. the atlas: every texel takes the raw shape's colour at the place it lies on, darkened where
   little sky reaches.

Needs numpy, scipy, Pillow, fast_simplification, xatlas, embreex (setup-library.sh's venv-gen2).
"""
import argparse
import hashlib
import json
import math
import struct
import sys
import time
import tomllib
from io import BytesIO
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage
from scipy.sparse import coo_matrix, diags
from scipy.sparse.csgraph import connected_components
from scipy.sparse.linalg import splu
from scipy.spatial import cKDTree

sys.dont_write_bytecode = True      # no __pycache__ beside the scripts
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(HERE / "pc")]
import model as gen3d  # noqa: E402  (the library's finisher: the unwrap, the covered texels, the PNG)

ROWS = ROOT / "assets/gen3d/creatures/creatures.toml"
MODELS = ROOT / "assets/content/models"
# A frame's mannequin (gm-tools model template): the head's joint and the height, metres.
FRAMES = {"colossus": (1.659, 1.875), "striker": (1.549, 1.75), "caster": (1.549, 1.75), "infiltrator": (1.438, 1.625)}
CEILING = 1.13          # of the frame's height: 1.15 is refused (MODELS.md 4)
FINGERS = ("thumb", "index", "middle", "ring", "pinky")
BODY = ["hips", "spine", "chest", "neck", "head",
        "clavicle_l", "upper_arm_l", "forearm_l", "hand_l", "clavicle_r", "upper_arm_r", "forearm_r", "hand_r",
        "thigh_l", "shin_l", "foot_l", "toe_l", "thigh_r", "shin_r", "foot_r", "toe_r", "prop_r", "prop_l", "prop_back"]
BONES = BODY + [f"{f}_0{i}_{s}" for s in "lr" for f in FINGERS for i in (1, 2, 3)]
PARENT = {"hips": None, "spine": "hips", "chest": "spine", "neck": "chest", "head": "neck", "prop_back": "chest"}
for _s in "lr":
    PARENT.update({f"clavicle_{_s}": "chest", f"upper_arm_{_s}": f"clavicle_{_s}", f"forearm_{_s}": f"upper_arm_{_s}",
                   f"hand_{_s}": f"forearm_{_s}", f"prop_{_s}": f"hand_{_s}", f"thigh_{_s}": "hips", f"shin_{_s}": f"thigh_{_s}",
                   f"foot_{_s}": f"shin_{_s}", f"toe_{_s}": f"foot_{_s}"})
    for _f in FINGERS:
        PARENT.update({f"{_f}_01_{_s}": f"hand_{_s}", f"{_f}_02_{_s}": f"{_f}_01_{_s}", f"{_f}_03_{_s}": f"{_f}_02_{_s}"})
SIDE = {"l": 1.0, "r": -1.0}


class Lap:
    """What each step took, for the one who waits."""
    def __init__(self):
        self.at = time.time()

    def done(self, what):
        say(f"{what}: {time.time() - self.at:.1f} s")
        self.at = time.time()


lap = Lap()


def say(*words):
    print("creature:", *words, flush=True)


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def smooth_normals(v, f):
    """A vertex's normal, its faces' by their size; never nought (the ingest would put its own)."""
    n = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    out = np.stack([np.bincount(f.ravel(), np.repeat(n[:, k], 3), len(v)) for k in range(3)], 1)
    size = np.linalg.norm(out, axis=1)
    out[size < 1e-12] = [0, 1, 0]
    return unit(out)


def turn(a, b):
    """The shortest turn that takes direction a to b."""
    a, b = unit(np.asarray(a, float)), unit(np.asarray(b, float))
    axis, c = np.cross(a, b), float(a @ b)
    s = np.linalg.norm(axis)
    if s < 1e-9:
        return np.eye(3)
    k = axis / s
    m = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
    return np.eye(3) + s * m + (1 - c) * m @ m


# -- the solid and its joints ------------------------------------------------------------

class Solid:
    """The shape as filled voxels: what its skin shuts off from the outside."""

    def __init__(self, v, f, cells=190):
        rng = np.random.default_rng(1)
        self.pitch = h = np.ptp(v[:, 1]) / cells
        a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
        area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
        n = int(6 * area.sum() / h ** 2)
        at = rng.choice(len(f), n, p=area / area.sum())
        r1, r2 = np.sqrt(rng.random(n)), rng.random(n)
        pts = (1 - r1)[:, None] * a[at] + (r1 * (1 - r2))[:, None] * b[at] + (r1 * r2)[:, None] * c[at]
        self.low = v.min(0) - 3 * h
        size = np.ceil((v.max(0) + 3 * h - self.low) / h).astype(int) + 1
        skin = np.zeros(size, bool)
        i = ((pts - self.low) / h).astype(int)
        skin[i[:, 0], i[:, 1], i[:, 2]] = True
        skin = ndimage.binary_closing(skin, iterations=1)
        label, _ = ndimage.label(~skin)
        self.full = label != label[0, 0, 0]

    def at(self, axis, i):
        return self.low[axis] + (i + 0.5) * self.pitch

    def index(self, axis, x):
        return int(np.clip((x - self.low[axis]) / self.pitch, 0, self.full.shape[axis] - 1))


def follow(slices, start, step, stop, mask):
    """From slice to slice, the one patch that goes on from the last: [(i, mask)]."""
    out, i = [(start, mask)], start + step
    while i != stop:
        label, n = ndimage.label(slices(i))
        if n == 0:
            break
        hit = np.bincount(label[ndimage.binary_dilation(mask, iterations=2)], minlength=n + 1)
        hit[0] = 0
        if hit.max() == 0:
            break
        mask = np.isin(label, np.nonzero(hit > 0.25 * hit.max())[0])
        out.append((i, mask))
        i += step
    return out


def joints_of(solid, row):
    """Where the rig's joints lie in the shape, {bone: point}. The figure the picture was painted
    over says where about (figure.py: its joints are known), drawn to this shape's arms and
    crown; the shape itself says the rest: the thinnest place before the hand, the middle of
    every limb. A row may overrule any of them."""
    import figure
    full, h = solid.full, solid.pitch
    rows = np.nonzero(full.any((0, 2)))[0]
    foot, crown = solid.at(1, rows[0]) - h / 2, solid.at(1, rows[-1]) + h / 2
    high, mid = crown - foot, solid.index(0, 0.0)
    fv, _, fj = figure.figure(row.get("build", {}))
    j, notes, arms, legs = {}, {}, {}, {}

    def smooth(a, n=3):
        return ndimage.uniform_filter1d(np.asarray(a, float), n, mode="nearest")

    for s, sign in SIDE.items():        # the arms, from their tips inwards
        d = int(sign)
        xs = np.nonzero(full.any((1, 2)))[0]
        tip = xs[-1] if d > 0 else xs[0]
        half = abs(tip - mid)
        ends = full[min(tip, tip - d * max(2, half // 8)):max(tip, tip - d * max(2, half // 8)) + 1]
        level = int(np.nonzero(ends)[1].mean())
        band = int(0.1 * high / h)

        def arm(i):
            cut = np.zeros_like(full[i])
            cut[max(0, level - band):level + band] = full[i][max(0, level - band):level + band]
            return cut if abs(tip - i) < 0.45 * half else full[i]
        begin = tip - d * 2
        path = follow(arm, begin, -d, mid, arm(begin))
        arms[s] = {"x": np.array([solid.at(0, i) for i, _ in path]), "area": smooth([m.sum() for _, m in path], 5) * h * h,
                   "mid": [np.array([0, solid.at(1, np.nonzero(m)[0].mean()), solid.at(2, np.nonzero(m)[1].mean())]) for _, m in path],
                   "tip": abs(solid.at(0, tip)) + h / 2}
    # The figure's heights to this shape's: the ground, the arms' line and the crown agree.
    far = float(np.abs(fv[:, 0]).max())

    def on_arm(s, x):
        a = arms[s]
        k = int(np.argmin(np.abs(a["x"] - x)))
        return a["mid"][k] + [x, 0, 0]
    line = np.mean([on_arm(s, SIDE[s] * abs(fj[f"forearm_{s}"][0]) * arms[s]["tip"] / far)[1] for s in "lr"])

    def lift(y):
        return float(np.interp(y, [0, fj["upper_arm_l"][1], fv[:, 1].max()], [foot, line, crown]))
    # Painters give a creature larger hands than the figure's: its wrist is where the arm, which
    # ends in a band or a cuff, falls off to the hand; the same share of both arms.
    ends = []
    for a in arms.values():
        near = np.nonzero(np.abs(np.abs(a["x"]) - row.get("wrist", 0.77) * a["tip"]) < 0.03 * high)[0]
        step = int(0.012 * high / h)
        fall = a["area"][np.minimum(near + step, len(a["area"]) - 1)] - a["area"][np.maximum(near - step, 0)]
        ends.append(abs(a["x"][near[np.argmax(fall)]]) / a["tip"])
    for s, sign in SIDE.items():
        a, grow = arms[s], arms[s]["tip"] / far
        wrist = int(np.argmin(np.abs(np.abs(a["x"]) - np.mean(ends) * a["tip"])))
        j[f"hand_{s}"] = on_arm(s, a["x"][wrist])
        shoulder = sign * abs(fj[f"upper_arm_{s}"][0]) * grow * row.get("shoulder", 1.0)
        j[f"upper_arm_{s}"] = on_arm(s, shoulder + sign * 0.035 * high)
        j[f"upper_arm_{s}"][0] = shoulder
        j[f"forearm_{s}"] = on_arm(s, shoulder + 0.52 * (a["x"][wrist] - shoulder))
        notes[f"hand_{s}"] = float(a["tip"] - abs(a["x"][wrist]))          # how long its own hand is
        notes[f"wrist_{s}"] = float(math.sqrt(a["area"][wrist] / math.pi))
        # The leg, up and down from a fifth of the height.
        begin = solid.index(1, foot + 0.2 * high)
        label, n = ndimage.label(full[:, begin])
        places, sizes = (fn(full[:, begin], label, range(1, n + 1)) for fn in (ndimage.center_of_mass, ndimage.sum))
        mine = [(sizes[k], k + 1) for k in range(n) if (places[k][0] - mid) * sign > 0]
        if not mine:
            raise SystemExit("creature: no leg on a side at a fifth of the height: the legs are one")
        leg = label == max(mine)[1]
        up = follow(lambda i: full[:, i], begin, 1, full.shape[1], leg)
        whole = [(i, m) for i, m in up if not m[mid - 1:mid + 2].any(1).all()]     # until it meets the other
        legs[s] = dict(whole + follow(lambda i: full[:, i], begin, -1, 0, leg))

        def heart(y):
            i = min(legs[s], key=lambda i: abs(solid.at(1, i) - y))
            p, q = np.nonzero(legs[s][i])
            return np.array([solid.at(0, p.mean()), y, solid.at(2, q.mean())])
        for bone in ("thigh", "shin"):
            j[f"{bone}_{s}"] = heart(lift(fj[f"{bone}_{s}"][1]))
        # (At the joint's own height the foot is cut lengthwise: its middle is the instep.)
        j[f"foot_{s}"] = heart(foot + 0.12 * high)
        j[f"foot_{s}"][1] = foot + 0.07 * high
        # (Where the legs meet, what is left of one lies close to the middle.)
        j[f"thigh_{s}"][0] = sign * max(abs(j[f"thigh_{s}"][0]), 0.85 * abs(j[f"shin_{s}"][0]))
        ground = np.nonzero(legs[s][min(legs[s], key=lambda i: abs(solid.at(1, i) - foot - 0.02 * high))])
        front = solid.at(2, ground[1].max())
        ankle = j[f"foot_{s}"]
        j[f"toe_{s}"] = np.array([solid.at(0, ground[0].mean()), foot + 0.02 * high, ankle[2] + 0.62 * (front - ankle[2])])
        notes[f"parted_{s}"] = float((solid.at(1, max(legs[s])) - foot) / high)
    for bone in ("upper_arm", "forearm"):          # a shoulder plate on one side moves one middle
        for k in (1, 2):
            j[f"{bone}_l"][k] = j[f"{bone}_r"][k] = (j[f"{bone}_l"][k] + j[f"{bone}_r"][k]) / 2
    spine = (j["upper_arm_l"] + j["upper_arm_r"]) / 2, (j["thigh_l"] + j["thigh_r"]) / 2
    for bone in ("hips", "spine", "chest", "neck", "head"):
        y = lift(fj[bone][1])
        t = float(np.clip((y - spine[1][1]) / (spine[0][1] - spine[1][1]), 0, 1))
        j[bone] = np.array([0, y, spine[1][2] + t * (spine[0][2] - spine[1][2])])
    for s in "lr":
        j[f"clavicle_{s}"] = np.array([0.2 * j[f"upper_arm_{s}"][0], j[f"upper_arm_{s}"][1], spine[0][2]])
    for bone, at in row.get("joints", {}).items():       # shares of the height; "" keeps what was found
        for k, value in enumerate(at):
            if value != "":
                j[bone][k] = value * high + (foot if k == 1 else 0)
    notes.update(foot=float(foot), high=float(high), crown=float(crown), line=float((line - foot) / high))
    return j, notes


def chart(v, f, j, path, side=700):
    """The skin from the front and from its left, with what was found on it: the one picture a
    person looks at before believing a new row."""
    from embreex import rtcore_scene as rtcs
    from embreex.mesh_construction import TriangleMesh
    from PIL import ImageDraw
    scene = rtcs.EmbreeScene()
    TriangleMesh(scene, v[f].astype(np.float32))
    n = gen3d.face_normals(v, f)[0]
    low, high = v.min(0), v.max(0)
    span, mid = 1.08 * max(high[0] - low[0], high[1] - low[1]), (low + high) / 2
    page = Image.new("RGB", (2 * side, side))
    for k, (right, back) in enumerate(((np.array([1.0, 0, 0]), np.array([0, 0, 1.0])), (np.array([0, 0, -1.0]), np.array([1.0, 0, 0])))):
        g = ((np.arange(side) + 0.5) / side - 0.5) * span
        x, y = np.meshgrid(g, -g)
        from_ = mid + x.reshape(-1, 1) * right + y.reshape(-1, 1) * [0, 1, 0] + 3 * back
        hit = scene.run(from_.astype(np.float32), np.tile(-back, (len(from_), 1)).astype(np.float32))
        lit = np.where(hit >= 0, 70 + 140 * np.clip(n[hit] @ unit(back + 0.5 * right + [0, 0.5, 0]), 0, 1), 25)
        tile = Image.fromarray(lit.reshape(side, side).astype(np.uint8)).convert("RGB")
        draw = ImageDraw.Draw(tile)
        put = {b: (float(((p - mid) @ right / span + 0.5) * side), float((0.5 - (p - mid)[1] / span) * side)) for b, p in j.items()}
        for b, at in put.items():
            if PARENT.get(b) in put:
                draw.line([put[PARENT[b]], at], fill=(255, 210, 60))
            draw.ellipse([at[0] - 3, at[1] - 3, at[0] + 3, at[1] + 3], fill=(255, 60, 40) if not b.endswith("_r") else (60, 160, 255))
        page.paste(tile, (k * side, 0))
    page.save(path)


# -- the cut -----------------------------------------------------------------------------

def inside(v, f, low, pitch, size):
    """Which voxels are inside: an odd number of walls lies before them, by the word of most of
    the three axes (a ray that is left inside at its end has met a hole, and has none).
    TRELLIS.2's faces look either way at random and its bodies are open where nobody looks
    (under a loincloth), so neither their normals nor a flood can be asked."""
    from embreex import rtcore_scene as rtcs
    from embreex.mesh_construction import TriangleMesh
    scene = rtcs.EmbreeScene()
    TriangleMesh(scene, v[f].astype(np.float32))
    votes = np.zeros(size, np.int8)
    for axis in range(3):
        one, two = [k for k in range(3) if k != axis]
        p, q = np.meshgrid(np.arange(size[one]), np.arange(size[two]), indexing="ij")
        from_ = np.zeros((p.size, 3))
        from_[:, one], from_[:, two] = low[one] + (p.ravel() + 0.503) * pitch, low[two] + (q.ravel() + 0.497) * pitch
        from_[:, axis] = low[axis] - pitch
        way = np.zeros(3)
        way[axis] = 1
        walls = np.zeros((p.size, size[axis] + 1), np.int16)
        alive = np.arange(p.size)
        for _ in range(64):
            d = scene.run(from_[alive].astype(np.float32), np.tile(way, (len(alive), 1)).astype(np.float32), query="DISTANCE")
            hit = d < 1e30
            alive = alive[hit]
            if not len(alive):
                break
            from_[alive, axis] += d[hit]
            k = np.ceil((from_[alive, axis] - low[axis]) / pitch - 0.5).astype(int)
            np.add.at(walls, (alive, np.clip(k, 0, size[axis])), 1)
            from_[alive, axis] += 0.02 * pitch
        odd = np.cumsum(walls, 1)[:, :size[axis]] % 2
        sure = walls.sum(1) % 2 == 0          # a ray that ends up inside has met a hole: it has no word
        say_ = np.where(sure[:, None], 2 * odd - 1, 0).astype(np.int8).reshape(size[one], size[two], size[axis])
        votes += np.moveaxis(say_, 2, axis)
    return ndimage.gaussian_filter(votes.astype(np.float32), 1.5) > 0


def on_its_soles(full):
    """What the painter laid under the feet, a shadow the sculptor made a sheet or a crumb of,
    taken away: the slices from the lowest up that are far wider than those a hundredth of
    the height above, then those that hold less than a third of a foot. How many."""
    area = full.sum((0, 2)).astype(float)
    rows = np.nonzero(area)[0]
    low, tall = rows[0], rows[-1] - rows[0]
    up, foot = max(1, tall // 100), low + tall // 12
    while low < foot and area[low] > 1.5 * area[low + up]:
        low += 1
    while area[low] < 0.35 * area[low:foot].max():
        low += 1
    full[:, :low] = False
    return int(low - rows[0])


def filled(v, f, cells):
    """The shape as one solid of voxels, 4 mm of a man's height each: what its faces enclose
    and the faces themselves."""
    solid = Solid(v, f, cells)
    deep = inside(v, f, solid.low, solid.pitch, solid.full.shape)
    full = ndimage.binary_closing(solid.full | deep, iterations=1)
    label, _ = ndimage.label(~full)
    solid.full = label != label[0, 0, 0]
    swept = on_its_soles(solid.full)
    label, n = ndimage.label(solid.full)
    size = np.bincount(label.ravel())
    size[0] = 0
    solid.full = np.isin(label, np.nonzero(size >= 0.004 * size.sum())[0])
    say(f"filled: {solid.full.mean():.3f} of the box, {deep.mean():.3f} of it behind an odd wall, "
        f"{swept} voxels of floor swept from under it")
    return solid


def without_hands(solid, j, notes):
    """The solid with its own hands off at the wrists: a flat end, which the game's go into."""
    full = solid.full.copy()
    at = np.stack(np.meshgrid(*[solid.at(k, np.arange(full.shape[k])) for k in range(3)], indexing="ij"), -1)
    for s, sign in SIDE.items():
        w = j[f"hand_{s}"]
        way = unit(w - j[f"forearm_{s}"])
        full &= ~(((at - w) @ way > 0) & (at[..., 0] * sign > 0) & (np.abs(at[..., 1] - w[1]) < 0.12 * notes["high"]))
    return full


def one_skin(solid, full):
    """The solid's outside as one closed skin, which a cut can join and warmth can cross."""
    from skimage import measure
    a, b, _, _ = measure.marching_cubes(ndimage.gaussian_filter(full.astype(np.float32), 0.8), 0.5)
    a = (a + 0.5) * solid.pitch + solid.low
    b = b.astype(np.int64)
    if gen3d.volume(a, b) < 0:
        b = b[:, ::-1].copy()
    return gen3d.used_only(a, b)


def swollen(v, centre, more):
    """The shape with its head `more` times as large about the neck: what is asked for the head
    (triangles, texels) is asked by size."""
    t = np.clip((v[:, 1] - centre[1]) / (0.06 * np.ptp(v[:, 1])), 0, 1)
    return centre + (v - centre) * (1 + (more - 1) * t * t * (3 - 2 * t))[:, None]


def cut_down(v, f, target, centre, more):
    """To `target` triangles, the head cut while it is swollen and drawn back."""
    import fast_simplification
    lv, lf = swollen(v, centre, more).astype(np.float32), np.ascontiguousarray(f, np.int32)
    for push in (4, 5, 6, 7, 8, 9, 9, 9):           # it stops short of the target: asked again, harder
        if len(lf) <= target * 1.01:
            break
        lv, lf = fast_simplification.simplify(lv, lf, target_count=int(target), agg=push)
    off, span = lv.astype(np.float64) - centre, 0.06 * np.ptp(v[:, 1])
    a, b = np.zeros(len(lv)), np.ones(len(lv))         # how much of the way from the neck it was
    for _ in range(40):
        m = (a + b) / 2
        t = np.clip(m * off[:, 1] / span, 0, 1)
        less = m * (1 + (more - 1) * t * t * (3 - 2 * t)) < 1
        a, b = np.where(less, m, a), np.where(less, b, m)
    lv, lf = centre + off * ((a + b) / 2)[:, None], lf.astype(np.int64)
    return gen3d.used_only(lv, lf[gen3d.face_normals(lv, lf)[1] > 1e-10 * np.ptp(v[:, 1]) ** 2])


# -- the weights -------------------------------------------------------------------------

def segments(j, crown):
    """Every bone that holds skin as a line, {bone: (from, to)}."""
    out = {"hips": ("hips", "spine"), "spine": ("spine", "chest"), "chest": ("chest", "neck"), "neck": ("neck", "head")}
    for s in "lr":
        out.update({f"clavicle_{s}": (f"clavicle_{s}", f"upper_arm_{s}"), f"upper_arm_{s}": (f"upper_arm_{s}", f"forearm_{s}"),
                    f"forearm_{s}": (f"forearm_{s}", f"hand_{s}"), f"thigh_{s}": (f"thigh_{s}", f"shin_{s}"),
                    f"shin_{s}": (f"shin_{s}", f"foot_{s}"), f"foot_{s}": (f"foot_{s}", f"toe_{s}")})
    lines = {b: (j[a], j[c]) for b, (a, c) in out.items()}
    lines["head"] = (j["head"], np.array([0, j["head"][1] + 0.8 * (crown - j["head"][1]), j["head"][2]]))
    for s in "lr":
        t, a = j[f"toe_{s}"], j[f"foot_{s}"]
        lines[f"toe_{s}"] = (t, t + np.array([0, 0, 0.5 * (t[2] - a[2])]))
    return lines


def heat(v, f, lines, calm=1.0):
    """Bone heat (Baran and Popovic 2007, what Blender calls automatic weights): a vertex is
    warmed by the nearest bone it sees through the inside, the more the nearer, and the
    warmth spreads over the skin. Solved here so that a part that sees no bone is given to
    the nearest and not refused."""
    from embreex import rtcore_scene as rtcs
    from embreex.mesh_construction import TriangleMesh
    names = list(lines)
    n = len(v)
    a = np.stack([lines[b][0] for b in names])
    d = np.stack([lines[b][1] for b in names]) - a
    t = np.einsum("vbk,bk->vb", v[:, None] - a[None], d) / np.maximum((d * d).sum(1), 1e-12)
    near = a[None] + np.clip(t, 0, 1)[:, :, None] * d[None]
    gap = np.linalg.norm(near - v[:, None], axis=2)
    scene = rtcs.EmbreeScene()
    TriangleMesh(scene, v[f].astype(np.float32))
    nrm = smooth_normals(v, f)
    best = gap.min(1)
    seen = np.zeros_like(gap, bool)
    eps = 1e-3 * np.ptp(v[:, 1])
    from_ = v - nrm * eps
    for b in range(len(names)):
        ask = gap[:, b] < 1.6 * best + 0.02 * np.ptp(v[:, 1])
        way = near[:, b] - from_
        dist = np.linalg.norm(way, axis=1)
        inward = (way * nrm).sum(1) < 0.25 * dist
        ask &= inward
        if ask.any():
            r = scene.run(from_[ask].astype(np.float32), unit(way[ask]).astype(np.float32), query="DISTANCE")
            seen[np.nonzero(ask)[0], b] = r >= dist[ask] * 0.98
    reach = np.where(seen, gap, np.inf)
    first = reach.min(1)
    share = np.where(reach <= first[:, None] * 1.0001, 1.0, 0.0)
    blind = ~np.isfinite(first)
    share[blind] = 0
    share /= np.maximum(share.sum(1, keepdims=True), 1)
    i, k, l = f.T
    e = [v[l] - v[k], v[i] - v[l], v[k] - v[i]]
    twice = np.maximum(np.linalg.norm(np.cross(e[0], e[1]), axis=1), 1e-14)
    cot = [-(e[1] * e[2]).sum(1) / twice, -(e[2] * e[0]).sum(1) / twice, -(e[0] * e[1]).sum(1) / twice]
    rows, cols, vals = [], [], []
    for (p, q), w in zip(((k, l), (l, i), (i, k)), cot):
        w = np.clip(w, 0.02, 20) / 2
        rows += [p, q]
        cols += [q, p]
        vals += [w, w]
    w = coo_matrix((np.concatenate(vals), (np.concatenate(rows), np.concatenate(cols))), (n, n)).tocsr()
    area = np.bincount(np.concatenate([i, k, l]), np.tile(twice / 6, 3), n)
    lap = diags(np.asarray(w.sum(1)).ravel()) - w
    warm = np.where(blind, 0, 1 / np.maximum(first, 1e-4) ** 2) / calm * area
    # An island that sees no bone at all is given whole to the nearest.
    _, part = connected_components(w, directed=False)
    for p in np.unique(part):
        its = part == p
        if warm[its].sum() == 0:
            b = int(np.argmin(gap[its].mean(0)))
            share[its, b] = 1
            warm[its] = area[its] * 1e6
    solve = splu((lap + diags(warm)).tocsc())
    out = np.clip(solve.solve(warm[:, None] * share), 0, None)
    return names, out / np.maximum(out.sum(1, keepdims=True), 1e-9), int(blind.sum())


def four(weights):
    """The four strongest of each vertex, shares of one."""
    order = np.argsort(-weights, axis=1)[:, :4]
    w = np.take_along_axis(weights, order, 1)
    w[w < 0.02] = 0
    return order, w / np.maximum(w.sum(1, keepdims=True), 1e-9)


# -- the pose ----------------------------------------------------------------------------

def straightened(j, stance):
    """The T-pose: {bone: (turn, old joint, new joint)} for the limbs; the trunk stays."""
    turns, new = {b: np.eye(3) for b in j}, {b: p.copy() for b, p in j.items()}
    for s, sign in SIDE.items():
        arm = [f"upper_arm_{s}", f"forearm_{s}", f"hand_{s}"]
        leg = [f"thigh_{s}", f"shin_{s}", f"foot_{s}", f"toe_{s}"]
        for k in range(2):
            turns[arm[k]] = turn(j[arm[k + 1]] - j[arm[k]], [sign, 0, 0])
            new[arm[k + 1]] = new[arm[k]] + turns[arm[k]] @ (j[arm[k + 1]] - j[arm[k]])
        turns[arm[2]] = turns[arm[1]]
        for k in range(2):
            d = unit(j[leg[k + 1]] - j[leg[k]])
            lean = math.degrees(math.asin(float(np.clip(d[0] * sign, -1, 1))))
            to = math.radians(np.clip(lean, -1, stance))
            turns[leg[k]] = turn(d, [sign * math.sin(to), -math.cos(to), 0])
            new[leg[k + 1]] = new[leg[k]] + turns[leg[k]] @ (j[leg[k + 1]] - j[leg[k]])
        new[leg[3]] = new[leg[2]] + j[leg[3]] - j[leg[2]]
    return turns, new


def posed(points, names, weights, j, turns, new, normals=None):
    out = np.zeros_like(points)
    nout = None if normals is None else np.zeros_like(points)
    for k, b in enumerate(names):
        w = weights[:, k:k + 1]
        at = w[:, 0] > 0
        out[at] += w[at] * ((points[at] - j[b]) @ turns[b].T + new[b])
        if normals is not None:
            nout[at] += w[at] * (normals[at] @ turns[b].T)
    return out if normals is None else (out, unit(nout))


# -- the hands of a body of the game -----------------------------------------------------

def read_glb(path):
    data = Path(path).read_bytes()
    n = struct.unpack_from("<I", data, 12)[0]
    return json.loads(data[20:20 + n]), data[28 + n:]


def accessor(doc, blob, i):
    a = doc["accessors"][i]
    view = doc["bufferViews"][a["bufferView"]]
    kind = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]]
    wide = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[a["type"]]
    at = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    step = view.get("byteStride", 0) or np.dtype(kind).itemsize * wide
    raw = np.frombuffer(blob, "u1", step * (a["count"] - 1) + np.dtype(kind).itemsize * wide, at)
    rows = np.lib.stride_tricks.as_strided(raw, (a["count"], np.dtype(kind).itemsize * wide), (step, 1))
    out = np.ascontiguousarray(rows).view(kind).reshape(a["count"], wide)
    if a.get("normalized"):
        out = out / {"u1": 255.0, "<u2": 65535.0}[kind]
    return out


class Hand:
    """One hand of a body of the game: its mesh, its joints about the wrist, its paint."""

    def __init__(self, name, s):
        home = next(p for p in (MODELS / "avatars" / f"{name}.glb", MODELS / "creatures" / f"{name}.glb") if p.exists())
        doc, blob = read_glb(home)
        skin = doc["skins"][0]
        names = [doc["nodes"][n]["name"] for n in skin["joints"]]
        bind = accessor(doc, blob, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
        place = {b: np.linalg.inv(m)[:3, 3] for b, m in zip(names, bind)}
        self.bones = [f"hand_{s}"] + [f"{f}_0{i}_{s}" for f in FINGERS for i in (1, 2, 3)]
        wrist = place[f"hand_{s}"]
        self.joints = {b: place[b] - wrist for b in [*self.bones, f"prop_{s}"]}
        # A finger's leaf bone is no bone of the rig: its skin is its last joint's.
        own = {b: k for k, b in enumerate(self.bones)}
        own.update({f"{f}_04_leaf_{s}": own[f"{f}_03_{s}"] for f in FINGERS})
        mine = np.array([b in own for b in names])
        as_bone = [own.get(b, 0) for b in names]
        vs, fs, ts, ws, at = [], [], [], [], 0
        for node in doc["nodes"]:
            if "mesh" not in node:
                continue
            for prim in doc["meshes"][node["mesh"]]["primitives"]:
                attr = prim["attributes"]
                v = accessor(doc, blob, attr["POSITION"]).astype(float)
                jn, w = accessor(doc, blob, attr["JOINTS_0"]).astype(int), accessor(doc, blob, attr["WEIGHTS_0"]).astype(float)
                f = accessor(doc, blob, prim["indices"]).reshape(-1, 3).astype(np.int64)
                held = (w * mine[jn]).sum(1)
                f = f[(held[f] > 0.45).all(1)]
                if not len(f):
                    continue
                dense = np.zeros((len(v), len(self.bones)))
                np.add.at(dense, (np.repeat(np.arange(len(v)), 4), np.array(as_bone)[jn].ravel()), (w * mine[jn]).ravel())
                vs.append(v)
                ts.append(accessor(doc, blob, attr["TEXCOORD_0"]).astype(float))
                ws.append(dense)
                fs.append(f + at)
                at += len(v)
        v, f = np.concatenate(vs), np.concatenate(fs)
        used, f = np.unique(f, return_inverse=True)
        f = f.reshape(-1, 3)
        self.v, self.f = v[used] - wrist, f
        self.uv, self.w = np.concatenate(ts)[used], np.concatenate(ws)[used]
        self.w /= np.maximum(self.w.sum(1, keepdims=True), 1e-9)
        self.only_hand()
        image = doc["bufferViews"][doc["images"][0]["bufferView"]]
        at = image.get("byteOffset", 0)
        self.image = np.asarray(Image.open(BytesIO(blob[at:at + image["byteLength"]])).convert("RGB")).astype(float) / 255
        self.long = float(np.abs(self.v[:, 0]).max())
        self.licence = home

    def only_hand(self):
        """A bracer's rim, which the hand carries a little, is no hand: what the fingers hang
        from is kept, the skin or the glove."""
        _, same = np.unique(np.round(self.v, 5), axis=0, return_inverse=True)
        same = same.ravel()
        part = gen3d.islands(np.zeros((same.max() + 1, 3)), same[self.f])
        finger = self.w[self.f][:, :, 1:].sum((1, 2)) > 1.5
        keep = np.isin(part, np.unique(part[finger]))
        used, f = np.unique(self.f[keep], return_inverse=True)
        self.f, self.v, self.uv, self.w = f.reshape(-1, 3), self.v[used], self.uv[used], self.w[used]

    def closed(self):
        """Every rim shut with a fan: a wrist thinner than the hand's must not show its inside.
        (Seams of the pack's mesh are welded first, so that they are no rims.)"""
        _, same = np.unique(np.round(self.v, 5), axis=0, return_inverse=True)
        same = same.ravel()
        g = same[self.f]
        e = np.concatenate([g[:, [0, 1]], g[:, [1, 2]], g[:, [2, 0]]])
        src = np.concatenate([self.f[:, [0, 1]], self.f[:, [1, 2]], self.f[:, [2, 0]]])
        key, back = e[:, 0] * len(same) + e[:, 1], e[:, 1] * len(same) + e[:, 0]
        rim = ~np.isin(key, back)
        if not rim.any():
            return
        part = connected_components(coo_matrix((np.ones(rim.sum()), (e[rim][:, 0], e[rim][:, 1])), (len(same), len(same))), directed=False)[1]
        v, uv, w, f = [self.v], [self.uv], [self.w], [self.f]
        n = len(self.v)
        for p in np.unique(part[e[rim][:, 0]]):
            edges = src[rim][part[e[rim][:, 0]] == p]
            if len(edges) < 5:
                continue
            ring = np.unique(edges)
            v.append(self.v[ring].mean(0, keepdims=True))
            uv.append(self.uv[ring[:1]])
            w.append(self.w[ring].mean(0, keepdims=True))
            f.append(np.stack([edges[:, 1], edges[:, 0], np.full(len(edges), n)], 1))
            n += 1
        self.v, self.uv, self.w, self.f = np.concatenate(v), np.concatenate(uv), np.concatenate(w), np.concatenate(f)


# -- the paint ---------------------------------------------------------------------------

def nearest(source, values, points, facing=None, k=6):
    """What the nearest few of `source` hold, at each point, the nearer the more. With `facing`
    (their normals, the points' normals) those that look another way hardly count: a skirt's
    inside is not the leg behind it."""
    dist, at = cKDTree(source).query(points, k=k, workers=-1)
    w = 1 / (dist ** 2 + 1e-9)
    if facing is not None:
        w *= np.clip(np.einsum("nkd,nd->nk", facing[0][at], facing[1]), 0.02, 1) ** 2
    return (values[at] * (w / w.sum(1, keepdims=True))[:, :, None]).sum(1)


def outermost(v, f, c, points, normals, out=0.006, deep=0.02):
    """The raw shape's colour as one who looks at each point sees it: what a ray from a little
    outside meets first (an eye lies deeper than the lids the voxels closed over it). Where
    nothing is met, the nearest."""
    from embreex import rtcore_scene as rtcs
    from embreex.mesh_construction import TriangleMesh
    scene = rtcs.EmbreeScene()
    TriangleMesh(scene, v[f].astype(np.float32))
    got = scene.run((points + out * normals).astype(np.float32), (-normals).astype(np.float32), output=1)
    hit = (got["primID"] >= 0) & (got["tfar"] < out + deep)
    a, b = got["u"][hit][:, None], got["v"][hit][:, None]
    k = f[got["primID"][hit]]
    rgb = np.zeros((len(points), 3))
    rgb[hit] = (1 - a - b) * c[k[:, 0]] + a * c[k[:, 1]] + b * c[k[:, 2]]
    if not hit.all():
        rgb[~hit] = nearest(v, c, points[~hit])
    return rgb


def sky(v, f, points, normals, rays=48, far=0.35):
    """How open each point is, 0 to 1: the share of a cosine-spread bundle that meets nothing
    of the body within `far` of its height."""
    from embreex import rtcore_scene as rtcs
    from embreex.mesh_construction import TriangleMesh
    scene = rtcs.EmbreeScene()
    TriangleMesh(scene, v[f].astype(np.float32))
    tall = np.ptp(v[:, 1])
    side = unit(np.cross(normals, np.where(np.abs(normals[:, 1:2]) < 0.9, [[0.0, 1, 0]], [[1.0, 0, 0]])))
    other = np.cross(normals, side)
    lit = np.zeros(len(points))
    from_ = (points + normals * 2e-3 * tall).astype(np.float32)
    for k in range(rays):
        r, a = math.sqrt((k + 0.5) / rays), k * 2.399963
        way = normals * math.sqrt(1 - r * r) + side * r * math.cos(a) + other * r * math.sin(a)
        d = scene.run(from_, unit(way).astype(np.float32), query="DISTANCE")
        lit += np.clip(d / (far * tall), 0, 1)
    return lit / rays


def spread(image, known, rounds=12):
    """The colours run out over their charts' rims, for the filter and the mips."""
    image, known = image.copy(), known.copy()
    for _ in range(rounds):
        w = ndimage.uniform_filter(known.astype(float), 3)
        s = np.stack([ndimage.uniform_filter(image[:, :, k] * known, 3) for k in range(3)], 2)
        new = ~known & (w > 1e-6)
        image[new] = s[new] / w[new][:, None]
        known |= new
    gone = ~known
    if gone.any():
        image[gone] = image[known].mean(0)
    return image


# -- the file ----------------------------------------------------------------------------

def write_glb(path, name, pos, nrm, uv, joints, weights, tris, pivots, image):
    """One skinned mesh on the whole rig, one picture; every joint a plain offset from its
    parent (the game reads pivots and nothing else of a bone, MODELS.md 2)."""
    parts, views, accs = [], [], []

    def add(a, kind, comp, target=None, **more):
        raw = a.tobytes()
        at = sum(len(p) for p in parts)
        parts.append(raw + b"\0" * (-len(raw) % 4))
        views.append({"buffer": 0, "byteOffset": at, "byteLength": len(raw), **({"target": target} if target else {})})
        accs.append({"bufferView": len(views) - 1, "componentType": comp, "count": len(a), "type": kind, **more})
        return len(accs) - 1
    pos = pos.astype("<f4")
    attr = {"POSITION": add(pos, "VEC3", 5126, 34962, min=[float(x) for x in pos.min(0)], max=[float(x) for x in pos.max(0)]),
            "NORMAL": add(nrm.astype("<f4"), "VEC3", 5126, 34962),
            "TEXCOORD_0": add(np.rint(np.clip(uv, 0, 1) * 65535).astype("<u2"), "VEC2", 5123, 34962, normalized=True),
            "JOINTS_0": add(joints.astype("u1"), "VEC4", 5121, 34962),
            "WEIGHTS_0": add(whole(weights), "VEC4", 5121, 34962, normalized=True)}
    index = add(tris.astype("<u2").reshape(-1, 1), "SCALAR", 5123, 34963)
    bind = np.tile(np.eye(4), (len(BONES), 1, 1))
    bind[:, 3, :3] = [-pivots[b] for b in BONES]          # column-major, as glTF writes a matrix
    ibm = add(bind.reshape(-1, 16).astype("<f4"), "MAT4", 5126)
    at = sum(len(p) for p in parts)
    views.append({"buffer": 0, "byteOffset": at, "byteLength": len(image)})
    parts.append(image + b"\0" * (-len(image) % 4))
    nodes = [{"name": name, "mesh": 0, "skin": 0}, {"name": "rig", "children": [2]}]
    for b in BONES:
        up = PARENT[b]
        here = pivots[b] - (pivots[up] if up else 0)
        kids = [2 + k for k, c in enumerate(BONES) if PARENT[c] == b]
        nodes.append({"name": b, "translation": [round(float(x), 6) for x in here], **({"children": kids} if kids else {})})
    doc = {"asset": {"version": "2.0", "generator": "gamengine gen3d creature"}, "scene": 0, "scenes": [{"nodes": [0, 1]}],
           "nodes": nodes, "skins": [{"joints": [2 + k for k in range(len(BONES))], "inverseBindMatrices": ibm}],
           "meshes": [{"name": name, "primitives": [{"attributes": attr, "indices": index, "material": 0}]}],
           "materials": [{"name": name, "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0.0, "roughnessFactor": 1.0}}],
           "textures": [{"source": 0}], "images": [{"bufferView": len(views) - 1, "mimeType": "image/png", "name": "atlas"}],
           "accessors": accs, "bufferViews": views, "buffers": [{"byteLength": sum(len(p) for p in parts)}]}
    js = json.dumps(doc, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    blob = b"".join(parts)
    Path(path).write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(js) + len(blob)) + struct.pack("<I4s", len(js), b"JSON") + js
                           + struct.pack("<I4s", len(blob), b"BIN\0") + blob)


def whole(weights):
    """Shares as bytes that add up to 255."""
    w = np.floor(weights * 255 + 0.5).astype(int)
    w[np.arange(len(w)), np.argmax(w, 1)] += 255 - w.sum(1)
    return np.clip(w, 0, 255).astype("u1")


# -- the whole ---------------------------------------------------------------------------

def made(row, raw, work):
    v, f = raw["v"].astype(float), raw["f"].astype(np.int64)
    c = raw["c"].astype(float) / 255
    # Crumbs away, its middle over the origin, its feet on the ground.
    part = gen3d.islands(v, f)
    size = np.bincount(part)
    f = f[size[part] >= 0.002 * len(f)]
    used, f = np.unique(f, return_inverse=True)
    v, c, f = v[used], c[used], f.reshape(-1, 3)
    if row.get("turn"):
        a = math.radians(row["turn"])
        v = v @ np.array([[math.cos(a), 0, -math.sin(a)], [0, 1, 0], [math.sin(a), 0, math.cos(a)]])
    low, high = v.min(0), v.max(0)
    v = (v - [(low[0] + high[0]) / 2, low[1], 0]) / (high[1] - low[1])
    say(f"{len(v)} vertices, {len(f)} triangles")
    solid = filled(v, f, row.get("cells", 420))          # cut and bound as this, painted from the whole
    j, notes = joints_of(solid, row)
    sv, sf = one_skin(solid, without_hands(solid, j, notes))
    say(f"one skin: {len(sf)} triangles, {len(np.unique(gen3d.islands(sv, sf)))} parts")
    shift = j["hips"][2]
    v[:, 2] -= shift
    sv[:, 2] -= shift
    j = {b: p - [0, 0, shift] for b, p in j.items()}
    lap.done("measured")
    say("found " + " ".join(f"{k}={x:.3f}" for k, x in notes.items()))
    chart(sv, sf, j, work / "joints.png")

    hands = {s: Hand(row["hands"], s) for s in "lr"}
    for hand in hands.values():
        hand.closed()
    spent = sum(len(h.f) for h in hands.values())
    mid_v, mid_f = cut_down(sv, sf, 60000, j["neck"], 1.0)
    lv, lf = cut_down(mid_v, mid_f, row["triangles"] - spent, j["neck"], row.get("head_share", 1.5))
    lap.done("cut")
    lines = segments(j, notes["crown"] - notes["foot"])
    names, mid_w, blind = heat(mid_v, mid_f, lines, row.get("calm", 1.0))
    own = smooth_normals(lv, lf)
    w = nearest(mid_v, mid_w, lv, (smooth_normals(mid_v, mid_f), own))
    order, top = four(w)
    w = np.zeros_like(w)
    np.put_along_axis(w, order, top, 1)
    say(f"{len(lf)} triangles and {spent} of the hands; {blind} of {len(mid_v)} vertices saw no bone")
    # The whole skin's normals, so that a cut surface is lit as the whole one.
    full = smooth_normals(sv, sf)
    ln = unit(nearest(sv, full, lv, (full, own)) + 0.3 * own)

    turns, new = straightened(j, row.get("stance", 4.0))
    tv, tn = posed(lv, names, w, j, turns, new, ln)

    # The size: the head's joint at the frame's, the crown under its ceiling.
    joint, ceiling = FRAMES[row["frame"]]
    ground = tv[:, 1].min()
    k = joint * row.get("tall", 1.0) / (new["head"][1] - ground)
    if (tv[:, 1].max() - tv[:, 1].min()) * k > CEILING * ceiling:
        k = CEILING * ceiling / np.ptp(tv[:, 1])
    tv = (tv - [0, ground, 0]) * k * np.array([1, 1, row.get("deep", 1.0)])
    new = {b: (p - [0, ground, 0]) * k * np.array([1, 1, row.get("deep", 1.0)]) for b, p in new.items()}
    lap.done("bound and posed")
    say(f"head joint {new['head'][1]:.3f} m (the frame's {joint}), crown {tv[:, 1].max():.3f} m (at most {1.15 * ceiling:.3f})")

    # The hands on.
    allv, alln, allw, allf = [tv], [tn], [np.zeros((len(tv), len(BONES)))], [lf]
    for b, name in enumerate(names):
        allw[0][:, BONES.index(name)] = w[:, b]
    at = len(tv)
    for s, hand in hands.items():
        grow = row.get("hand", 1.0) * notes[f"hand_{s}"] * k / hand.long
        grow = grow * np.array([1, row.get("fist", 1.0), row.get("fist", 1.0)])       # long, thick, broad
        place = new[f"hand_{s}"]
        for b, p in hand.joints.items():
            new[b] = place + p * grow
        hv = place + hand.v * grow
        allv.append(hv)
        alln.append(smooth_normals(hv, hand.f))
        d = np.zeros((len(hv), len(BONES)))
        for b, name in enumerate(hand.bones):
            d[:, BONES.index(name)] = hand.w[:, b]
        allw.append(d)
        allf.append(hand.f + at)
        at += len(hv)
        say(f"hand_{s}: {grow[0]:.2f} times as long and {grow[1]:.2f} as thick as the {row['hands']}'s, {len(hand.f)} triangles")
    new["prop_back"] = new["chest"] + np.array([0, 0.12, 0.0]) * ceiling / 1.75
    back = tv[(np.abs(tv[:, 0]) < 0.1) & (np.abs(tv[:, 1] - new["prop_back"][1]) < 0.08)]
    new["prop_back"][2] = back[:, 2].min() - 0.02 if len(back) else -0.14
    allv, alln, allw, allf = (np.concatenate(x) for x in (allv, alln, allw, allf))

    side = row.get("atlas", 512)
    points, tris, uv, texels, charts = gen3d.unwrap(swollen(allv, new["neck"], row.get("face", 2.0)), allf, side)
    say(f"atlas {side}: {texels / 100:.1f} texels a centimetre, {charts} charts, {len(points)} vertices, {len(tris)} triangles")
    lap.done("unwrapped")
    image = painted(row, (v, f, c), (allv, alln, allf, lv), hands, (points, tris, uv), side, j, notes)
    Image.fromarray(image).save(work / "atlas.png")
    lap.done("painted")
    order, top = four(allw)
    out = work / f"{row['key']}.glb"
    write_glb(out, row["key"], allv[points], alln[points], uv, order[points], top[points], tris, {b: new[b] for b in BONES}, gen3d.png(image))
    say(f"{out}: {len(tris)} triangles, {out.stat().st_size} bytes")
    return out


def painted(row, raw, body, hands, chart_, side, j, notes):
    """The atlas, painted at twice its side and halved."""
    v, f, c = raw
    allv, alln, allf, flat = body
    points, tris, uv = chart_
    big = side * 2
    owner, share = gen3d.covered(uv, tris, big)
    hit = owner >= 0
    face, w = owner[hit], share[hit]
    corner = points[tris[face]]
    n = unit((alln[corner] * w[:, :, None]).sum(1))
    at = (allv[corner] * w[:, :, None]).sum(1)
    rgb = np.zeros((len(face), 3))
    skin = corner[:, 0] < len(flat)
    # A cut face's place on the raw shape is looked for in the pose it was generated in.
    there = (flat[corner[skin]] * w[skin][:, :, None]).sum(1)
    facing = smooth_normals(flat, allf[:np.count_nonzero(allf[:, 0] < len(flat))])
    rgb[skin] = outermost(v, f, c, there, unit((facing[corner[skin]] * w[skin][:, :, None]).sum(1)))
    first = len(flat)
    for s, hand in hands.items():
        mine = (corner[:, 0] >= first) & (corner[:, 0] < first + len(hand.v))
        # The body's own picture of the hand, its light and dark, in this creature's colour.
        t = (hand.uv[corner[mine] - first] * w[mine][:, :, None]).sum(1)
        px = gen3d.sampled(hand.image, t[:, 0] * hand.image.shape[1], t[:, 1] * hand.image.shape[0])
        if "hand_colour" in row:
            want = np.array(row["hand_colour"], float) / 255
        else:
            d = np.linalg.norm(v - j[f"hand_{s}"], axis=1)
            own = (v[:, 0] * SIDE[s] > abs(j[f"hand_{s}"][0]) + 0.2 * notes[f"hand_{s}"]) & (d < notes[f"hand_{s}"])
            want = np.median(c[own], 0)
        grey = px.mean(1, keepdims=True)
        rgb[mine] = np.clip(want * (grey / grey.mean()) ** 0.8, 0, 1)
        first += len(hand.v)
    dark = row.get("dark", 0.45)
    light = 1 - dark + dark * np.clip(sky(allv, allf, at, n) * 1.15, 0, 1)
    page = np.zeros((big, big, 3))
    page[hit] = np.clip(rgb * light[:, None] * row.get("bright", 1.2), 0, 1)
    page = spread(page, hit)
    return np.rint(page.reshape(side, 2, side, 2, 3).mean((1, 3)) * 255).astype(np.uint8)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("key")
    ap.add_argument("--raw", type=Path)
    ap.add_argument("--work", type=Path, required=True)
    ap.add_argument("--keep", action="store_true", help="write it into the repository")
    args = ap.parse_args()
    row = next((r for r in tomllib.loads(ROWS.read_text())["creature"] if r["key"] == args.key), None)
    if row is None:
        sys.exit(f"creature: no row {args.key!r} in {ROWS}")
    work = args.work / args.key
    work.mkdir(parents=True, exist_ok=True)
    chosen = f"{args.key}-{row.get('picture', 1)}"
    raw = args.raw or args.work / "raw" / f"{chosen}-{row.get('sculpt', 1)}.npz"
    say(f"{raw}: sha256 {hashlib.sha256(raw.read_bytes()).hexdigest()}")
    out = made(row, np.load(raw), work)
    if args.keep:
        picture = args.work / "pic" / f"{chosen}.png"
        if picture.exists():
            Image.open(picture).convert("RGB").save(ROWS.parent / f"{args.key}.jpg", quality=90, optimize=True)
        home = MODELS / "creatures" / f"{args.key}.glb"
        home.write_bytes(out.read_bytes())
        say(f"kept as {home}")


if __name__ == "__main__":
    main()
