#!/usr/bin/env python3
"""The fixtures' models (docs/CONTENT.md 14.8): doors, chests and keys as things that open.

    scripts/art/fixtures.py [KEY ...] [--out DIR]     assets/fixtures/src/<key>.glb
    scripts/art/fixtures.py --check                   exit 1 unless the committed files are
                                                      what the recipes make, byte for byte

Then `gm-tools fixtures build`. Run it with the versions of scripts/art/requirements.txt (the
pictures inside the files are Pillow's work).

The generated library's chest and keys are closed lumps, and a lump cut open has ragged rims:
so a piece is built here of clean faces to the generated piece's own measures, and PAINTED FROM
ITS PICTURE: a flat patch of the picture (a side's planks, the lock, the iron) is taken off it
through the camera it was painted from and laid on the faces. A repaint of the same picture
(`chest_warden`) is therefore the same chest in other colours, with no new shape.

Space (docs/CONTENT.md 14.8): units, 32 a metre, +X the front, +Y the left, +Z up; a part's
origin is on its hinge. The .glb is glTF's (metres, +Y up, the front along +Z). Needs numpy and
Pillow; no GPU, no Blender. The same pictures give the same bytes: nothing reads a clock or a
random source.
"""
import io
import json
import math
import struct
import sys
import zlib
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
HERE = ROOT / "scripts/art/fixtures"        # pictures.toml says where each picture and shape is from


# -- pictures ----------------------------------------------------------------------------

def picture(name):
    """One of ours, or `tile:` one of the world's."""
    path = ROOT / "assets/textures/src" / f"{name[5:]}.png" if name.startswith("tile:") else HERE / "pictures" / f"{name}.png"
    return np.asarray(Image.open(path).convert("RGB")).astype(float) / 255


def to_linear(c):
    return np.where(c <= 0.04045, c / 12.92, ((np.maximum(c, 0) + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def sampled(image, x, y):
    h, w = image.shape[:2]
    x, y = np.clip(x - 0.5, 0, w - 1.001), np.clip(y - 0.5, 0, h - 1.001)
    x0, y0 = x.astype(int), y.astype(int)
    fx, fy = (x - x0)[:, None], (y - y0)[:, None]
    return ((image[y0, x0] * (1 - fx) + image[y0, x0 + 1] * fx) * (1 - fy)
            + (image[y0 + 1, x0] * (1 - fx) + image[y0 + 1, x0 + 1] * fx) * fy)


class Eye:
    """The camera the chest's picture was painted from, found once on the generated shape
    (`find_eye` of the library's `pc/model.py`): in the shape's own metres, its front at -Y."""

    def __init__(self, **k):
        for name, value in k.items():
            setattr(self, name, np.array(value) if isinstance(value, list) else value)

    def pixel(self, p):
        q = p - self.middle
        k = self.far / (self.far - q @ self.back)
        return self.x0 + (q @ self.right) * k * self.scale, self.y0 - (q @ self.up) * k * self.scale


CHEST_EYE = Eye(
    back=[-0.5864039787, -0.7050741477, 0.3987490689], right=[0.7721134925, -0.6353712774, 0.0120039455],
    up=[0.2448900336, 0.3149186976, 0.9169815076], middle=[0.0001170983, -0.0001973576, 0.3101553865],
    far=2.1116230049, scale=472.2528922706, x0=259.2074801615, y0=223.2051365400)

SS = 3


def grid(w, h):
    """The middles of a chart's texels, finer: u to the right, v up, 0 to 1."""
    return np.meshgrid((np.arange(w * SS) + 0.5) / (w * SS), 1 - (np.arange(h * SS) + 0.5) / (h * SS))


def down(a, w, h):
    return a.reshape(h, SS, w, SS, 3).mean((1, 3))


def lifted(pic, eye, place, w, h):
    """A patch of a picture as it lies on the thing: `place(u, v)` is a point of the shape."""
    u, v = grid(w, h)
    p = np.stack(np.broadcast_arrays(*place(u, v)), -1).reshape(-1, 3).astype(float)
    return down(to_linear(sampled(pic, *eye.pixel(p))).reshape(h * SS, w * SS, 3), w, h)


def cropped(pic, box, w, h, turn=False):
    """A rectangle of a flat picture, x0 y0 x1 y1 in its pixels; turned: its height along u."""
    u, v = grid(w, h)
    if turn:
        u, v = v, u
    x0, y0, x1, y1 = box
    return down(to_linear(sampled(pic, (x0 + (x1 - x0) * u).ravel(), (y1 + (y0 - y1) * v).ravel())).reshape(h * SS, w * SS, 3), w, h)


def noise(x, y, seed):
    """Smooth noise 0..1 from a hash of the grid's corners."""
    xi, yi = np.floor(x).astype(np.int64), np.floor(y).astype(np.int64)
    fx, fy = x - xi, y - yi

    def h(a, b):
        n = (a * 374761393 + b * 668265263 + seed * 982451653) & 0xFFFFFFFF
        n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
        return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    return (h(xi, yi) * (1 - fx) + h(xi + 1, yi) * fx) * (1 - fy) + (h(xi, yi + 1) * (1 - fx) + h(xi + 1, yi + 1) * fx) * fy


def light(c):
    return c @ np.array([0.2126, 0.7152, 0.0722])


def levelled(a, to, keep=0.35):
    """A patch's slow light taken out (what of it is wider than a sixth of the patch; `keep` of it
    stays) and its middle lightness brought to `to`."""
    l = light(a)
    h, w = l.shape
    slow = np.asarray(Image.fromarray(l.astype(np.float32)).resize((3, 3), Image.BOX).resize((w, h), Image.BICUBIC)).astype(float)
    a = a * ((slow.mean() / np.maximum(slow, 1e-4)) ** (1 - keep))[:, :, None]
    return a * (to / max(np.median(light(a)), 1e-4))


def shaded(a, left=0.0, right=0.0, bottom=0.0, top=0.0, much=0.55):
    """Dark towards the edges that something stands proud of: widths in shares of the patch."""
    h, w = a.shape[:2]
    u, v = (np.arange(w) + 0.5) / w, 1 - (np.arange(h) + 0.5) / h
    k = np.ones((h, w))
    for at, wide in ((np.broadcast_to(u, (h, w)), left), (np.broadcast_to(1 - u, (h, w)), right),
                     (np.broadcast_to(v[:, None], (h, w)), bottom), (np.broadcast_to(1 - v[:, None], (h, w)), top)):
        if wide:
            k = np.minimum(k, 1 - much * np.clip(1 - at / wide, 0, 1) ** 1.5)
    return a * k[:, :, None]


def iron(colour, w, h, units, seed=1, edge=1.0, worn=1.45, sides="lrbt", deep=0.16):
    """A plate of iron, painted: its own colour a little uneven, a soft fall of light down it and
    a worn, lighter line along the edges named. `units` is what it covers, across and up."""
    u, v = grid(w, h)
    x, y = u * units[0], v * units[1]
    l = 1 + deep * (v - 0.5) + 0.20 * (noise(x * 0.35, y * 0.35, seed) - 0.5) + 0.14 * (noise(x * 1.3, y * 1.3, seed + 7) - 0.5)
    near = np.full(u.shape, 1e9)
    for side, d in (("l", x), ("r", units[0] - x), ("b", y), ("t", units[1] - y)):
        if side in sides:
            near = np.minimum(near, d)
    rough = 0.75 + 0.5 * noise(x * 0.9, y * 0.9, seed + 3)
    l = l * (1 + (worn - 1) * np.clip(1.4 - near / (0.45 * edge * rough), 0, 1)) * (1 - 0.16 * np.clip(1 - np.abs(near - 1.0 * edge) / (0.5 * edge), 0, 1))
    return down(np.asarray(colour)[None, None, :] * l[:, :, None], w, h)


def over(a, b, mask):
    return a * (1 - mask[:, :, None]) + b * mask[:, :, None]


def keyhole(a, units, at, size, dark=0.012, plate=None):
    """A keyhole painted on a plate: a round hole with a slot that widens under it, a lighter lip."""
    h, w = a.shape[:2]
    u, v = grid(w, h)
    x, y = u * units[0] - at[0], v * units[1] - at[1]

    def soft(d):
        return down(np.repeat(np.clip(0.5 - d * w / units[0] * 1.2, 0, 1)[:, :, None], 3, 2), w, h)[:, :, 0]
    slot = np.maximum(np.abs(x) - (0.30 + 0.12 * np.clip(-y / size, 0, 2)) * size, np.maximum(y, -y - 1.75 * size))
    hole = np.minimum(np.hypot(x, y) - 0.62 * size, slot)
    if plate is not None:
        round_ = np.hypot(x, (y + 0.45 * size) * 0.72) - 1.75 * size
        a = over(a, np.broadcast_to(np.asarray(plate) * 0.45, a.shape), soft(round_ - 0.18 * size))
        fall = down(np.repeat((1.12 - 0.22 * np.clip((x - y) / size / 2, -1, 1))[:, :, None], 3, 2), w, h)
        a = over(a, np.asarray(plate) * fall, soft(round_))
    a = over(a, a * 1.5, soft(hole - 0.22 * size))
    return over(a, np.full(a.shape, dark), soft(hole))


# -- the atlas ---------------------------------------------------------------------------

class Atlas:
    """Charts on a square sheet, in rows as they come, the tallest first; two texels of their own
    edge round each."""
    PAD = 2

    def __init__(self, side):
        self.side, self.charts = side, {}

    def add(self, name, pixels):
        self.charts[name] = pixels

    def pack(self):
        self.at, x, y, row, p = {}, 0, 0, 0, self.PAD
        page = np.full((self.side, self.side, 3), np.nan)
        for name, a in sorted(self.charts.items(), key=lambda kv: (-kv[1].shape[0], -kv[1].shape[1], kv[0])):
            h, w = a.shape[0] + 2 * p, a.shape[1] + 2 * p
            # The first row with room for it, else a new one.
            for r in self.rows if hasattr(self, "rows") else []:
                if r[0] + w <= self.side and h <= r[2]:
                    x, y = r[0], r[1]
                    r[0] += w
                    break
            else:
                self.rows = getattr(self, "rows", [])
                y = sum(r[2] for r in self.rows)
                if y + h > self.side or w > self.side:
                    raise SystemExit(f"fixtures: no room for `{name}` ({w} x {h}) at {y} of {self.side}")
                self.rows.append([w, y, h])
                x = 0
            page[y:y + h, x:x + w] = np.pad(a, ((p, p), (p, p), (0, 0)), mode="edge")
            self.at[name] = (x + p, y + p, a.shape[1], a.shape[0])
        fill = np.nanmean(page.reshape(-1, 3), 0)
        self.used = float(np.isfinite(page[:, :, 0]).mean())
        self.page = np.where(np.isnan(page), fill, page)
        return self

    def uv(self, name, u, v):
        x, y, w, h = self.at[name]
        return (x + 0.25 + u * (w - 0.5)) / self.side, (y + 0.25 + (1 - v) * (h - 0.5)) / self.side


# -- faces -------------------------------------------------------------------------------

class Mesh:
    def __init__(self, atlas):
        self.atlas, self.points, self.tris = atlas, [], []

    def poly(self, points, uvs, chart, normals=None):
        """A flat convex face, its corners counter-clockwise from outside; uvs in the chart."""
        p = np.array(points, float)
        n = np.zeros(3)
        for i in range(1, len(p) - 1):
            n += np.cross(p[i] - p[0], p[i + 1] - p[0])
        n /= max(np.linalg.norm(n), 1e-12)
        at = len(self.points)
        for i, (q, (u, v)) in enumerate(zip(p, uvs)):
            m = n if normals is None else np.array(normals[i], float) / np.linalg.norm(normals[i])
            self.points.append((*q, *m, *self.atlas.uv(chart, u, v)))
        self.tris += [(at, at + i, at + i + 1) for i in range(1, len(p) - 1)]

    def rect(self, corner, across, up, chart, part=(0, 0, 1, 1), normals=None):
        """A rectangle seen from outside: its lower left corner, its way across, its way up."""
        c, a, b = (np.array(k, float) for k in (corner, across, up))
        u0, v0, u1, v1 = part
        self.poly([c, c + a, c + a + b, c + b], [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], chart, normals)

    def side(self, way, at, lo, hi, chart, part=(0, 0, 1, 1)):
        """A face square to an axis: `way` is "+x".."-z", `at` where on it, lo and hi its other
        two coordinates in the axes' order."""
        (a0, b0), (a1, b1) = lo, hi
        w, h = a1 - a0, b1 - b0
        corner, across, up = {
            "+x": ((at, a0, b0), (0, w, 0), (0, 0, h)), "-x": ((at, a1, b0), (0, -w, 0), (0, 0, h)),
            "+y": ((a1, at, b0), (-w, 0, 0), (0, 0, h)), "-y": ((a0, at, b0), (w, 0, 0), (0, 0, h)),
            "+z": ((a0, b1, at), (0, -h, 0), (w, 0, 0)), "-z": ((a0, b0, at), (0, h, 0), (w, 0, 0)),
        }[way]
        self.rect(corner, across, up, chart, part)

    def box(self, lo, hi, charts):
        """The faces of a box that have a chart: {"+x": chart or (chart, part), ...}."""
        for way, chart in charts.items():
            chart, part = chart if isinstance(chart, tuple) else (chart, (0, 0, 1, 1))
            axis = "xyz".index(way[1])
            rest = [i for i in range(3) if i != axis]
            self.side(way, (hi if way[0] == "+" else lo)[axis], [lo[i] for i in rest], [hi[i] for i in rest], chart, part)

    def stud(self, at, out, chart, r=0.8, h=0.6, n=6):
        """A rivet's head: a low cone cut off, its light side up."""
        out = np.array(out, float)
        a = np.array([0, 0, 1.0]) if abs(out[2]) < 0.9 else np.array([1.0, 0, 0])
        b = np.cross(a, out)
        at = np.array(at, float)
        ring = [(math.cos(2 * math.pi * (i + 0.5) / n), math.sin(2 * math.pi * (i + 0.5) / n)) for i in range(n)]
        low = [at + r * (c * a + s * b) for c, s in ring]
        top = [at + out * h + 0.55 * r * (c * a + s * b) for c, s in ring]
        for i in range(n):
            j = (i + 1) % n
            (c0, s0), (c1, s1) = ring[i], ring[j]
            n0, n1 = (np.array(out) * 0.7 + c0 * a + s0 * b), (np.array(out) * 0.7 + c1 * a + s1 * b)
            f = [low[j], low[i], top[i], top[j]]
            uv = [(0.5 - 0.5 * s1, 0.5 + 0.5 * c1), (0.5 - 0.5 * s0, 0.5 + 0.5 * c0), (0.5 - 0.27 * s0, 0.5 + 0.27 * c0), (0.5 - 0.27 * s1, 0.5 + 0.27 * c1)]
            self.poly(f, uv, chart, [n1, n0, n0 * 0.3 + out, n1 * 0.3 + out])
        self.poly(top[::-1], [(0.5 - 0.27 * s, 0.5 + 0.27 * c) for c, s in ring][::-1], chart)

    def bar(self, a, b, r, n, chart, part=(0, 0, 1, 1), caps=(None, None), up=(0, 0, 1)):
        """A round bar from a to b; the chart runs along it (u) and round it (v)."""
        a, b, up = (np.array(k, float) for k in (a, b, up))
        way = (b - a) / np.linalg.norm(b - a)
        s = np.cross(way, up)
        s /= np.linalg.norm(s)
        t = np.cross(s, way)
        ring = [math.cos(2 * math.pi * i / n) * s + math.sin(2 * math.pi * i / n) * t for i in range(n)]
        u0, v0, u1, v1 = part
        for i in range(n):
            p, q = ring[i], ring[(i + 1) % n]
            w0, w1 = v0 + (v1 - v0) * i / n, v0 + (v1 - v0) * (i + 1) / n
            self.poly([a + p * r, b + p * r, b + q * r, a + q * r], [(u0, w0), (u1, w0), (u1, w1), (u0, w1)], chart, [p, p, q, q])
        for end, chart_, turn in ((a, caps[0], 1), (b, caps[1], -1)):
            if chart_:
                self.poly([end + k * r for k in ring][::turn], [(0.5 + 0.5 * math.cos(2 * math.pi * i / n), 0.5 + 0.5 * math.sin(2 * math.pi * i / n)) for i in range(n)][::turn], chart_)

    def ring(self, middle, r, tube, n, m, chart, flat=1.0, stretch=1.0):
        """A ring in the plane of X and Z: `n` steps round it, `m` round its bar, whose width
        along Y is `flat` of its height."""
        middle = np.array(middle, float)

        def at(i, j):
            a, b = 2 * math.pi * i / n, 2 * math.pi * (j + 0.5) / m
            out = np.array([math.cos(a), 0, math.sin(a)])
            k = np.array([stretch, 1, 1])
            normal = math.cos(b) * out + math.sin(b) * np.array([0, 1.0, 0])
            return middle + (out * (r + tube * math.cos(b)) + np.array([0, tube * flat * math.sin(b), 0])) * k, normal
        for i in range(n):
            for j in range(m):
                q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)]
                u0, u1, v0, v1 = i / n, (i + 1) / n, j / m, (j + 1) / m
                self.poly([k[0] for k in q], [(u0, v0), (u0, v1), (u1, v1), (u1, v0)], chart, [k[1] for k in q])

    def moved(self, by):
        self.points = [(p[0] + by[0], p[1] + by[1], p[2] + by[2], *p[3:]) for p in self.points]
        return self


# -- the file ----------------------------------------------------------------------------

def png(rgb):
    """The atlas in 256 colours: what block compression keeps of it anyway, in half the bytes."""
    img = Image.fromarray(rgb).quantize(256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    index, table = np.asarray(img), np.asarray(img.getpalette()[:768], np.uint8)
    h, w = index.shape

    def chunk(tag, body):
        return struct.pack(">I", len(body)) + tag + body + struct.pack(">I", zlib.crc32(tag + body))
    rows = b"".join(b"\0" + index[y].tobytes() for y in range(h))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 3, 0, 0, 0)) + chunk(b"sRGB", b"\0")
            + chunk(b"PLTE", table.tobytes()) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def glb(key, mesh, atlas):
    """One mesh, one material, one picture, as the scenery pipeline writes them."""
    def pad(b, fill):
        return b + fill * ((4 - len(b) % 4) % 4)
    one, index = np.unique(np.round(np.array(mesh.points, float), 5), axis=0, return_inverse=True)
    tris = index.reshape(-1)[np.array(mesh.tris)]
    # The game's axes to glTF's: the front +X is +Z there, the left +Y is +X.
    p, n = ((one[:, k][:, [1, 2, 0]]) for k in (slice(0, 3), slice(3, 6)))
    p, n = (p / 32).astype("<f4"), n.astype("<f4")
    t = np.rint(np.clip(one[:, 6:], 0, 1) * 65535).astype("<u2")
    i = tris.astype("<u2").reshape(-1)
    image = png(np.rint(to_srgb(atlas.page) * 255).astype(np.uint8))
    parts = [p.tobytes(), n.tobytes(), t.tobytes(), pad(i.tobytes(), b"\0"), pad(image, b"\0")]
    sizes = [len(parts[0]), len(parts[1]), len(parts[2]), i.nbytes, len(image)]
    views, at = [], 0
    for k, c in enumerate(parts):
        view = {"buffer": 0, "byteOffset": at, "byteLength": sizes[k]}
        if k < 4:
            view["target"] = 34963 if k == 3 else 34962
        views.append(view)
        at += len(c)
    doc = {
        "asset": {"version": "2.0", "generator": "gamengine scripts/art/fixtures.py"},
        "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": key}],
        "meshes": [{"name": key, "primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}, "indices": 3, "material": 0}]}],
        "materials": [{"name": key, "doubleSided": False,
                       "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0.0, "roughnessFactor": 1.0}}],
        "textures": [{"source": 0, "sampler": 0}],
        "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071}],
        "images": [{"bufferView": 4, "mimeType": "image/png"}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": len(p), "type": "VEC3",
             "min": [float(x) for x in p.min(0)], "max": [float(x) for x in p.max(0)]},
            {"bufferView": 1, "componentType": 5126, "count": len(p), "type": "VEC3"},
            {"bufferView": 2, "componentType": 5123, "normalized": True, "count": len(p), "type": "VEC2"},
            {"bufferView": 3, "componentType": 5123, "count": int(i.size), "type": "SCALAR"}],
        "bufferViews": views, "buffers": [{"byteLength": at}],
    }
    js = pad(json.dumps(doc, separators=(",", ":"), sort_keys=True).encode(), b" ")
    body = b"".join(parts)
    return (struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(body)) + struct.pack("<II", len(js), 0x4E4F534A) + js
            + struct.pack("<II", len(body), 0x004E4942) + body)


# -- a chest ------------------------------------------------------------------------------
# To the generated chest's measures (0.71 x 0.58 x 0.62 m) at 1.28 times its size, its planks drawn
# out from 29 units to 38 between their irons: a party stands round it.

BOARD, BAND, CAP = 10.4, 11.0, 11.4        # half the depth: of the planks, of a band, of a corner's iron
LONG, LBAND, LCAP = 18.0, 18.6, 19.0       # half the length
RIM, WALL = 16.0, 1.6
BACK = -CAP                                # the hinge's line: the outermost of the back


def between(a, b, t):
    return a + (b - a) * t


def chest_paint(name, look):
    """The patches of a chest's picture, light taken out."""
    pic = picture(name)
    out = {
        # The right side is the best lit and has no lock before it: its boards are every side's.
        "wood": lifted(pic, CHEST_EYE, lambda u, v: (-0.324 + 0 * u, between(0.200, -0.135, u), between(0.080, 0.286, v)), 200, 62),
        "arch": lifted(pic, CHEST_EYE, lambda u, v: (between(-0.225, 0.046, u), 0.008 - 0.243 * np.cos(between(0.20, 1.72, v)), 0.362 + 0.243 * np.sin(between(0.20, 1.72, v))), 180, 84),
        "band": lifted(pic, CHEST_EYE, lambda u, v: (between(-0.23, 0.22, u), -0.250 + 0 * u, between(0.014, 0.058, v)), 30, 8),
        "cap": lifted(pic, CHEST_EYE, lambda u, v: (between(-0.350, -0.285, u), -0.268 + 0 * u, between(0.010, 0.075, v)), 16, 16),
        "plate": lifted(pic, CHEST_EYE, lambda u, v: (between(-0.082, -0.03, u), -0.276 + 0 * u, between(0.235, 0.255, v)), 12, 8),
    }
    wood = light(out["wood"])
    to = np.median(wood) * look.get("wood", 1.0)
    paint = {"wood": levelled(out["wood"], to), "arch": levelled(out["arch"], to * 1.05)}
    for k in ("band", "cap", "plate"):
        c = np.median(out[look.get(k + "_as", k)].reshape(-1, 3), 0)
        grey = light(c)
        c = grey + (c - grey) * look.get(k + "_vivid", 1.0)
        paint[k] = np.clip(c * look.get(k, 1.0), 0, 1)
    return paint


def chest_body(key, name, look):
    paint = chest_paint(name, look)
    a = Atlas(256)
    a.add("wood", shaded(paint["wood"], 0.05, 0.05, 0.10, 0.14))
    a.add("strip", iron(paint["band"], 200, 16, (36, 2.9), 1, sides="bt"))
    a.add("post", iron(paint["band"], 18, 62, (3.2, 11), 2, sides="lr"))
    a.add("cap", iron(paint["cap"], 34, 34, (4.4, 4.4), 3))
    a.add("stud", iron(paint["cap"] * 1.35, 10, 10, (1.6, 1.6), 4, sides=""))
    plate = iron(paint["plate"] * 1.1, 66, 52, (8.4, 6.6), 5)
    a.add("lock", keyhole(plate, (8.4, 6.6), (4.2, 3.7), 1.05, plate=look["scutcheon"]))
    inside = paint["wood"] * np.array(look.get("inside", (0.62, 0.55, 0.50)))
    deep = np.linspace(0.95, 0.34, 54)[:, None, None]
    a.add("within", shaded(np.asarray(resized(inside, 150, 54)), 0.10, 0.10) * deep)
    # The floor a little lighter than the walls at their foot: a light that stands on it lights it.
    a.add("floor", shaded(np.asarray(resized(inside, 100, 48)) * 0.70, 0.18, 0.18, 0.30, 0.30))
    a.add("edge", shaded(resized(paint["wood"][24:40], 150, 10) * 1.1, bottom=0.25, much=0.6))
    a.pack()
    m = Mesh(a)
    # The boards, as far as the irons leave them seen.
    for s, way in ((1, "+x"), (-1, "-x")):
        m.side(way, s * BOARD, (-LONG, 2.6), (LONG, 13.4), "wood")
    for s, way in ((1, "+y"), (-1, "-y")):
        m.side(way, s * LONG, (-BOARD, 2.6), (BOARD, 13.4), "wood", (0.18, 0, 0.18 + 0.58, 1))
    # The foot's band, the rim's, a post at each corner.
    for z0, z1 in ((0.0, 2.8), (13.2, RIM)):
        for s in (1, -1):
            m.side("+x" if s > 0 else "-x", s * BAND, (-LBAND, z0), (LBAND, z1), "strip")
            m.side("+y" if s > 0 else "-y", s * LBAND, (-BAND, z0), (BAND, z1), "strip", (0, 0, 0.61, 1))
        up, at = ("+z", z1) if z0 == 0 else ("-z", z0)
        for s in (1, -1):
            x0, x1 = sorted((s * BOARD, s * BAND))
            y0, y1 = sorted((s * LONG, s * LBAND))
            m.side(up, at, (x0, -LBAND), (x1, LBAND), "strip", (0, 0.8, 1, 0.95))
            m.side(up, at, (-BOARD, y0), (BOARD, y1), "strip", (0, 0.8, 0.6, 0.95))
    for sx in (1, -1):
        for sy in (1, -1):
            y0, y1 = sorted((sy * (LBAND - 0.1), sy * (LBAND - 3.4)))
            x0, x1 = sorted((sx * (BAND - 0.1), sx * (BAND - 3.4)))
            m.side("+x" if sx > 0 else "-x", sx * (BAND - 0.1), (y0, 2.8), (y1, 13.2), "post")
            m.side("+y" if sy > 0 else "-y", sy * (LBAND - 0.1), (x0, 2.8), (x1, 13.2), "post")
            m.side("-y" if sy > 0 else "+y", sy * (LBAND - 3.4), *sorted_pair(sx * BOARD, sx * (BAND - 0.1), 2.8, 13.2), "post", (0, 0, 0.2, 1))
            m.side("-x" if sx > 0 else "+x", sx * (BAND - 3.4), *sorted_pair(sy * LONG, sy * (LBAND - 0.1), 2.8, 13.2), "post", (0, 0, 0.2, 1))
            corner(m, sx, sy, 0.0, 4.3, top=True, bottom=False)
            corner(m, sx, sy, 12.0, RIM, top=False, bottom=True)
            for z in (2.15, 14.0):
                m.stud((sx * CAP, sy * (LCAP - 2.2), z), (sx, 0, 0), "stud")
                m.stud((sx * (CAP - 2.2), sy * LCAP, z), (0, sy, 0), "stud")
    rim(m, RIM, "+z")
    # The lock, and what the lid leaves open.
    m.box((BOARD, -4.2, 8.4), (12.6, 4.2, 15.0), {"+x": "lock", "+y": ("post", (0, 0, 0.8, 0.6)), "-y": ("post", (0, 0, 0.8, 0.6)), "+z": ("strip", (0, 0.4, 0.3, 0.95)), "-z": ("strip", (0, 0, 0.3, 0.3))})
    ix, iy = BOARD - WALL, LONG - WALL
    m.side("-x", ix, (-iy, WALL), (iy, RIM), "within")
    m.side("+x", -ix, (-iy, WALL), (iy, RIM), "within")
    m.side("-y", iy, (-ix, WALL), (ix, RIM), "within", (0.2, 0, 0.74, 1))
    m.side("+y", -iy, (-ix, WALL), (ix, RIM), "within", (0.2, 0, 0.74, 1))
    m.side("+z", WALL, (-ix, -iy), (ix, iy), "floor")
    # The hinge: a pin the whole length, on the line the lid turns about, so that no slit opens
    # between the two however far it is thrown back; its three knuckles a little thicker.
    m.bar((BACK, -LBAND + 0.6, RIM), (BACK, LBAND - 0.6, RIM), 0.62, 6, "strip", (0, 0.3, 1, 0.7), ("stud", "stud"))
    for y in (-12.0, 0.0, 12.0):
        m.bar((BACK, y - 2.2, RIM), (BACK, y + 2.2, RIM), 0.95, 6, "post", (0.2, 0, 0.8, 0.5), ("stud", "stud"))
    return m, a, {"keyhole": ([12.6, 0, 12.1], [1, 0, 0]), "inside": ([0, 0, WALL], [0, 0, 1])}


def sorted_pair(a0, a1, z0, z1):
    """Two corners of a face, whichever way round its first axis was given."""
    return (min(a0, a1), z0), (max(a0, a1), z1)


def resized(a, w, h):
    return np.stack([np.asarray(Image.fromarray(a[:, :, k].astype(np.float32)).resize((w, h), Image.BICUBIC)).astype(float) for k in range(3)], 2).clip(0)


def corner(m, sx, sy, z0, z1, top, bottom, x=(BOARD, CAP), y=(LONG, LCAP), size=4.4, middle=0.0, back=True):
    """The iron over a corner: its two faces, the edges that show, its ledge."""
    x_in, x_out, y_in, y_out = x[0], x[1], y[0], y[1]
    X = lambda k: middle + sx * k
    Y = lambda k: sy * k
    a, b = sorted((Y(y_out), Y(y_out - size)))
    m.side("+x" if sx > 0 else "-x", X(x_out), (a, z0), (b, z1), "cap")
    m.side("-y" if sy > 0 else "+y", Y(y_out - size), *sorted_pair(X(x_in), X(x_out), z0, z1), "cap", (0, 0, 0.2, 1))
    a, b = sorted((X(x_out), X(x_out - size)))
    m.side("+y" if sy > 0 else "-y", Y(y_out), (a, z0), (b, z1), "cap")
    m.side("-x" if sx > 0 else "+x", X(x_out - size), *sorted_pair(Y(y_in), Y(y_out), z0, z1), "cap", (0, 0, 0.2, 1))
    for way, z, there in (("+z", z1, top), ("-z", z0, bottom)):
        if there:
            x0, x1 = sorted((X(x_in), X(x_out)))
            y0, y1 = sorted((Y(y_out), Y(y_out - size)))
            m.side(way, z, (x0, y0), (x1, y1), "cap", (0, 0.8, 1, 1))
            x0, x1 = sorted((X(x_out - size), X(x_in)))
            y0, y1 = sorted((Y(y_in), Y(y_out)))
            m.side(way, z, (x0, y0), (x1, y1), "cap", (0, 0.8, 1, 1))


def rim(m, z, way, middle=0.0):
    """The flat of the box's edge or the lid's: iron without, the boards' own edge within."""
    ix, iy, k = BOARD - WALL, LONG - WALL, BOARD - 0.35
    ky = LONG - 0.35
    for s in (1, -1):
        x0, x1 = sorted((middle + s * ix, middle + s * k))
        m.side(way, z, (x0, -ky), (x1, ky), "edge")
        y0, y1 = sorted((s * iy, s * ky))
        turned(m, way, z, middle - ix, middle + ix, y0, y1, "edge", (0, 0, 0.5, 1))
        x0, x1 = sorted((middle + s * k, middle + s * BAND))
        m.side(way, z, (x0, -LBAND), (x1, LBAND), "strip", (0, 0.75, 1, 1))
        y0, y1 = sorted((s * ky, s * LBAND))
        turned(m, way, z, middle - k, middle + k, y0, y1, "strip", (0, 0.75, 0.5, 1))
        for sy in (1, -1):          # what the corners' irons stand proud
            x0, x1 = sorted((middle + s * BAND, middle + s * CAP))
            y0, y1 = sorted((sy * LCAP, sy * (LCAP - 4.4)))
            m.side(way, z, (x0, y0), (x1, y1), "cap", (0, 0.8, 1, 1))
            x0, x1 = sorted((middle + s * (CAP - 4.4), middle + s * BAND))
            y0, y1 = sorted((sy * LBAND, sy * LCAP))
            turned(m, way, z, x0, x1, y0, y1, "cap", (0, 0.8, 1, 1))


def turned(m, way, z, x0, x1, y0, y1, chart, part):
    """A level strip whose chart runs along X."""
    if way == "+z":
        m.rect((x0, y0, z), (x1 - x0, 0, 0), (0, y1 - y0, 0), chart, part)
    else:
        m.rect((x0, y1, z), (x1 - x0, 0, 0), (0, y0 - y1, 0), chart, part)


def chest_lid(key, name, look):
    """The lid, shut, its hinge at the origin: everything of it at x >= 0 and z >= 0."""
    paint = chest_paint(name, look)
    a = Atlas(256)
    a.add("arch", shaded(paint["arch"], 0.05, 0.05, 0.10))
    a.add("wood", shaded(paint["wood"][:, 30:158], 0.05, 0.05, 0.08))
    a.add("strip", iron(paint["band"], 200, 16, (36, 2.9), 1, sides="bt"))
    a.add("hoop", iron(paint["band"], 150, 20, (30, 3.8), 6, sides="bt", deep=0.05))
    a.add("cap", iron(paint["cap"], 34, 34, (4.4, 4.4), 3))
    a.add("stud", iron(paint["cap"] * 1.35, 10, 10, (1.6, 1.6), 4, sides=""))
    a.add("hasp", iron(paint["plate"] * 1.1, 60, 20, (8.4, 2.8), 8))
    inside = paint["wood"] * np.array(look.get("inside", (0.62, 0.55, 0.50)))
    # Thrown back, this is what faces the eye: a shade lighter than the outside.
    a.add("within", shaded(resized(inside, 112, 60) * 1.75, 0.10, 0.10))
    a.add("edge", shaded(resized(paint["wood"][24:40], 150, 10) * 1.1, bottom=0.25, much=0.6))
    a.pack()
    m = Mesh(a)
    c = -BACK                       # the middle of its depth
    N, Z = 10, 1.6                  # steps of the arch, and where it springs from

    def arch(rx, rz, i, n=N):
        t = math.pi * i / n
        return c + rx * math.cos(t), Z + rz * math.sin(t), (math.cos(t) / rx * rz, 0, math.sin(t))

    def shell(rx, rz, y0, y1, chart, part, n=N, inward=False, fold=False):
        for i in range(n):
            (xa, za, na), (xb, zb, nb) = arch(rx, rz, i, n), arch(rx, rz, i + 1, n)
            f = [(xa, y0, za), (xa, y1, za), (xb, y1, zb), (xb, y0, zb)]
            ta, tb = i / n, (i + 1) / n
            if fold:                # the picture shows the front half: the back is its mirror
                ta, tb = 1 - abs(1 - 2 * ta), 1 - abs(1 - 2 * tb)
            u0, v0, u1, v1 = part
            uv = [(u0, v0 + (v1 - v0) * ta), (u1, v0 + (v1 - v0) * ta), (u1, v0 + (v1 - v0) * tb), (u0, v0 + (v1 - v0) * tb)]
            no = [na, na, nb, nb]
            if inward:
                f, uv, no = f[::-1], uv[::-1], [tuple(-k for k in q) for q in no[::-1]]
            m.poly(f, uv, chart, no)
    H, B = 9.6, 0.6                 # the arch's height over its spring; how far a hoop stands proud
    shell(BOARD, H, -15.4, -1.4, "arch", (0, 0, 0.95, 1), fold=True)
    shell(BOARD, H, 1.4, 15.4, "arch", (0.05, 0, 1, 1), fold=True)
    for y0, y1 in ((-LBAND, -14.9), (-1.8, 1.8), (14.9, LBAND)):
        for i in range(N):
            (xa, za, na), (xb, zb, nb) = arch(BOARD + B, H + B, i), arch(BOARD + B, H + B, i + 1)
            (xc, zc, _), (xd, zd, _) = arch(BOARD, H, i), arch(BOARD, H, i + 1)
            u0, u1 = i / N, (i + 1) / N
            m.poly([(xa, y0, za), (xa, y1, za), (xb, y1, zb), (xb, y0, zb)], [(u0, 0), (u0, 1), (u1, 1), (u1, 0)], "hoop", [na, na, nb, nb])
            if y1 < LBAND:
                m.poly([(xa, y1, za), (xc, y1, zc), (xd, y1, zd), (xb, y1, zb)], [(u0, 0.8), (u0, 1), (u1, 1), (u1, 0.8)], "hoop")
            if y0 > -LBAND:
                m.poly([(xc, y0, zc), (xa, y0, za), (xb, y0, zb), (xd, y0, zd)], [(u0, 0), (u0, 0.2), (u1, 0.2), (u1, 0)], "hoop")
    # The ends: an iron hoop's face, and the boards a little behind it.
    R = 2.5
    for s in (1, -1):
        y, yb = s * LBAND, s * LONG
        for i in range(N):
            (xa, za, _), (xb, zb, _) = arch(BOARD + B, H + B, i), arch(BOARD + B, H + B, i + 1)
            (xc, zc, _), (xd, zd, _) = arch(BOARD - R, H - R, i), arch(BOARD - R, H - R, i + 1)
            u0, u1 = i / N, (i + 1) / N
            f = [(xa, y, za), (xb, y, zb), (xd, y, zd), (xc, y, zc)]
            m.poly(f[::-s], [(u0, 1), (u1, 1), (u1, 0), (u0, 0)][::-s], "hoop")
            f = [(xc, y, zc), (xd, y, zd), (xd, yb, zd), (xc, yb, zc)]
            m.poly(f[::-s], [(u0, 0.2), (u1, 0.2), (u1, 0), (u0, 0)][::-s], "hoop")
        f = [arch(BOARD - R, H - R, i)[:2] for i in range(N + 1)]
        uv = [(0.5 + 0.5 * s * (c - x) / (BOARD - R), (z - Z) / (H - R)) for x, z in f]
        m.poly([(x, yb, z) for x, z in f][::-s], uv[::-s], "wood")
    # The rim's band, its corners, the lock's upper leaf.
    for s in (1, -1):
        m.side("+x" if s > 0 else "-x", c + s * BAND, (-LBAND, 0), (LBAND, 2.8), "strip")
        m.side("+y" if s > 0 else "-y", s * LBAND + s * 0.02, (c - BAND, 0), (c + BAND, 2.8), "strip", (0, 0, 0.61, 1))
        x0, x1 = sorted((c + s * (BOARD - 0.4), c + s * BAND))
        m.side("+z", 2.8, (x0, -LBAND), (x1, LBAND), "strip", (0, 0.8, 1, 0.95))
        y0, y1 = sorted((s * (LONG - 0.1), s * LBAND))
        turned(m, "+z", 2.8, c - BOARD, c + BOARD, y0, y1, "strip", (0, 0.8, 0.6, 0.95))
        for sy in (1, -1):
            corner(m, s, sy, 0.0, 3.8, top=True, bottom=False, middle=c, x=(BOARD - 1.0, CAP), y=(LONG, LCAP))
            m.stud((c + s * (CAP - 2.2), sy * LCAP, 2.0), (0, sy, 0), "stud")
            if s > 0:
                m.stud((c + CAP, sy * (LCAP - 2.2), 2.0), (1, 0, 0), "stud")
    rim(m, 0.0, "-z", c)
    m.box((c + BOARD - 0.5, -4.2, 0.0), (c + 12.6, 4.2, 3.0), {"+x": "hasp", "+y": ("cap", (0, 0, 0.5, 0.7)), "-y": ("cap", (0, 0, 0.5, 0.7)), "+z": ("hasp", (0, 0.6, 1, 0.95)), "-z": ("hasp", (0, 0, 1, 0.3))})
    for y in (-3.0, 3.0):
        m.stud((c + 12.6, y, 1.5), (1, 0, 0), "stud", 0.6, 0.45)
    # The hollow of it.
    ix, iy, n = BOARD - WALL, LONG - WALL, 8
    for s in (1, -1):
        m.side("-x" if s > 0 else "+x", c + s * ix, (-iy, 0), (iy, Z), "within", (0, 0, 1, 0.12))
    shell(ix, H - WALL, -iy, iy, "within", (0, 0.12, 1, 1), n, inward=True)
    for s in (1, -1):
        f = [(c + ix, 0.0), *[arch(ix, H - WALL, i, n)[:2] for i in range(n + 1)], (c - ix, 0.0)]
        uv = [(0.5 + 0.3 * (x - c) / ix, 0.9 * z / (H + Z)) for x, z in f]
        m.poly([(x, s * iy, z) for x, z in f][::s], uv[::s], "within")
    return m, a, {}


# -- a door's leaf ------------------------------------------------------------------------
# 96 wide with its hanging post, 160 high, 8 thick, the same on both faces: turned half round it is
# the other leaf of a pair, and it may turn either way about its post.

BANDS = [(0, 8.8), (50.4, 59.6), (103.6, 112.8), (151.2, 160)]     # as the picture has them


def leaf(key, name, look):
    pic = picture(name)
    H, W, T = 160.0, 92.0, 4.0
    bands = BANDS
    fields = [(bands[i][1], bands[i + 1][0]) for i in range(len(bands) - 1)]
    a = Atlas(256)
    wood = cropped(pic, look["boards"], 250, 108)
    wood = levelled(wood, np.median(light(wood)) * look.get("wood", 1.0), 0.6)
    a.add("wood", shaded(wood, right=0.03, bottom=0.07, top=0.09))
    metal = np.median(cropped(pic, look["metal"], 60, 8).reshape(-1, 3), 0) * look.get("iron", 1.0)
    a.add("band", iron(metal, 250, 25, (92, 9.2), 1, sides="bt"))
    a.add("post", resized(np.transpose(wood[:, 60:84], (1, 0, 2)), 180, 22) * 0.92)
    a.add("lock", keyhole(iron(metal * 1.12, 66, 70, (15, 16), 5), (15, 16), (7.5, 9.0), 1.75, plate=look["scutcheon"]))
    a.add("stud", iron(metal * 1.3, 12, 12, (3, 3), 4, sides=""))
    a.add("iron", iron(metal * 1.1, 30, 40, (6, 8), 9))
    a.pack()
    m = Mesh(a)
    P, B = 2.5, 3.4                 # half the thickness: of the planks, of a band
    for s, way in ((1, "+x"), (-1, "-x")):
        for i, (z0, z1) in enumerate(fields):
            k = (z1 - z0) / max(b - c for c, b in fields)
            part = (0, 0, 1, k) if i % 2 == 0 else (0, k, 1, 0)
            # A field's boards run the same way on both faces and are not its neighbour's.
            if (s > 0) == (i != 1):
                part = (part[2], part[1], part[0], part[3])
            m.side(way, s * P, (0, z0), (W, z1), "wood", part)
        for z0, z1 in bands:
            m.side(way, s * B, (0, z0), (W, z1), "band")
            for up, z in (("+z", z1), ("-z", z0)):
                if 0 < z < H:
                    a0, a1 = sorted((s * P, s * B))
                    m.side(up, z, (a0, 0), (a1, W), "band", (0, 0.8, 1, 0.95) if up == "+z" else (0, 0.05, 1, 0.2))
            for y in (8, 46, 70):
                m.stud((s * B, y, (z0 + z1) / 2), (s, 0, 0), "stud", 1.7, 0.6)
        # The lock, and a ring to pull by.
        m.side(way, s * 3.7, (75.5, 33.0), (90.5, 49.0), "lock")
        a0, a1 = sorted((s * P, s * 3.7))
        for w, at, lo_, hi_ in (("+y", 90.5, (a0, 33), (a1, 49)), ("-y", 75.5, (a0, 33), (a1, 49)), ("+z", 49.0, (a0, 75.5), (a1, 90.5)), ("-z", 33.0, (a0, 75.5), (a1, 90.5))):
            m.side(w, at, lo_, hi_, "iron", (0, 0, 0.2, 1))
    # The free edge, the head and the foot.
    edge(m, W, P, B, bands, H)
    for way, z in (("+z", H), ("-z", 0.0)):
        m.side(way, z, (-B, 0), (B, W), "band", (0, 0.1, 1, 0.9))
    m.bar((0, 0, 0), (0, 0, H), T, 12, "post", (0, 0, 1, 1), ("iron", "iron"), up=(1, 0, 0))
    ring_y, ring_z = 83.0, 78.0
    for s in (1, -1):
        r = Mesh(a)
        r.ring((0, 0, 0), 5.6, 0.85, 12, 4, "iron", flat=0.8)
        # From the plane of X and Z to the leaf's own, Y and Z.
        turn = lambda q: (s * (3.25 + q[1]), ring_y + s * -q[0], ring_z - 5.6 + q[2])
        spin = lambda n: (s * n[1], -s * n[0], n[2])
        at = len(m.points)
        m.points += [(*turn(p[:3]), *spin(p[3:6]), *p[6:]) for p in r.points]
        m.tris += [(i + at, j + at, k + at) for i, j, k in r.tris]
        lo_, hi_ = sorted((s * P, s * 4.0))
        m.box((lo_, ring_y - 1.8, ring_z - 1.4), (hi_, ring_y + 1.8, ring_z + 2.6), {("+x" if s > 0 else "-x"): "stud", "+y": "stud", "-y": "stud", "+z": "stud", "-z": "stud"})
    return m, a, {"keyhole": ([-3.7, 83, 42], [-1, 0, 0])}


def edge(m, w, p, b, bands, h):
    """The leaf's free edge: a board on end, the bands' ends proud of it on either face."""
    z = 0.0
    for z0, z1 in [*bands, (h, h)]:
        if z0 > z:
            m.poly([(p, w, z), (-p, w, z), (-p, w, z0), (p, w, z0)], [(z / h, 0.3), (z / h, 0.5), (z0 / h, 0.5), (z0 / h, 0.3)], "post")
        if z1 > z0:
            m.poly([(b, w, z0), (-b, w, z0), (-b, w, z1), (b, w, z1)], [(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)], "iron")
        z = z1


# -- the broad stair's posts ---------------------------------------------------------------

def posts(key, name, look):
    """Two posts of dressed stone that narrow a mouth of 256 to the 192 a pair of leaves shuts:
    one model, its origin the middle of the sill."""
    stone, trim = picture(name), picture("tile:dng_trim")
    a = Atlas(256)
    n = stone.shape[0]
    grade = np.array(look.get("grade", (1, 1, 1)))
    a.add("shaft", shaded(cropped(stone, (0, 0, n * 0.42, n), 80, 232) * grade, 0.10, 0.10, much=0.35))
    a.add("flank", shaded(cropped(stone, (n * 0.45, 0, n * 0.70, n), 44, 232) * grade, 0.10, 0.10, much=0.35))
    t = trim.shape[0]
    a.add("block", iron(np.median(cropped(trim, (0, 0, t, t), 40, 40).reshape(-1, 3), 0) * 1.0, 84, 40, (34, 17), 21, edge=1.6, worn=1.35))
    a.add("ledge", iron(np.median(cropped(trim, (0, 0, t, t), 40, 40).reshape(-1, 3), 0) * 1.1, 84, 12, (34, 5), 22, sides=""))
    a.pack()
    m = Mesh(a)
    D = 7.0
    for s in (1, -1):
        y0, y1 = sorted((s * 96.0, s * 128.0))
        for way in ("+x", "-x"):
            m.side(way, D if way == "+x" else -D, (y0, 14), (y1, 148), "shaft")
        m.side("-y" if s > 0 else "+y", s * 96.0, (-D, 14), (D, 148), "flank")
        m.side("+y" if s > 0 else "-y", s * 128.0, (-D, 14), (D, 148), "flank")
        # A foot and a head, proud of the shaft on the two faces; the way through stays clear.
        for z0, z1 in ((0.0, 15.0), (146.0, 160.0)):
            m.box((-D - 2, y0, z0), (D + 2, y1, z1), {"+x": "block", "-x": "block", "+y": ("block", (0, 0, 0.55, 1)), "-y": ("block", (0, 0, 0.55, 1)),
                                                     "+z": "ledge", "-z": "ledge"})
    return m, a, {}


# -- keys ----------------------------------------------------------------------------------

def key_plain(key, name, look):
    """The library's old key, larger than life: its ring at the origin, its shaft along +X, its
    bit down."""
    pic = picture(name)
    colour = np.median(cropped(pic, look["shaft"], 8, 40).reshape(-1, 3), 0) * np.array(look.get("light", 1.0))
    a = Atlas(128)
    a.add("ring", iron(colour, 100, 26, (18, 4), 1, sides="", deep=0.55))
    a.add("shaft", iron(colour, 100, 22, (9, 3), 2, sides="", deep=0.45))
    a.add("bit", iron(colour * 1.05, 40, 40, (3.5, 3.5), 3, edge=0.5))
    a.pack()
    m = Mesh(a)
    m.ring((0, 0, 0), 2.55, 0.62, 16, 6, "ring", flat=1.0)
    m.bar((2.7, 0, 0), (12.2, 0, 0), 0.62, 6, "shaft", caps=(None, "bit"))
    m.bar((3.1, 0, 0), (4.5, 0, 0), 1.05, 8, "shaft", (0, 0, 0.15, 1), ("bit", "bit"))
    all_ = lambda part: {w: ("bit", part) for w in ("+x", "-x", "+y", "-y", "-z")}
    m.box((8.3, -0.42, -3.6), (9.5, 0.42, -0.3), all_((0, 0, 0.35, 1)))
    m.box((10.3, -0.42, -3.6), (11.5, 0.42, -0.3), all_((0.65, 0, 1, 1)))
    m.box((9.5, -0.42, -2.0), (10.3, 0.42, -0.3), {w: ("bit", (0.35, 0.4, 0.65, 1)) for w in ("+y", "-y", "-z")})
    return m, a, {"tip": ([12.2, 0, 0], [1, 0, 0])}


def key_shape(key, name, look):
    """A key of the library's own shape (its .glb, standing on its bit's end, its front along +Z
    of glTF), laid as the contract lays a key: `bow` metres up it is the origin."""
    data = (HERE / "shapes" / f"{name}.glb").read_bytes()
    n = struct.unpack_from("<I", data, 12)[0]
    doc, body = json.loads(data[20:20 + n]), data[28 + n:]

    def read(i, kind, wide):
        acc = doc["accessors"][i]
        view = doc["bufferViews"][acc["bufferView"]]
        return np.frombuffer(body, kind, acc["count"] * (wide if acc["type"] != "SCALAR" else 1), view["byteOffset"]).reshape(-1, wide)
    p, q, uv, tris = read(0, "<f4", 3), read(1, "<f4", 3), read(2, "<u2", 2) / 65535, read(3, "<u2", 3)
    view = doc["bufferViews"][4]
    im = Image.open(io.BytesIO(body[view["byteOffset"]:view["byteOffset"] + view["byteLength"]])).convert("RGB")
    a = Atlas(im.width)
    a.page = to_linear(np.asarray(im).astype(float) / 255)
    a.used = 1.0
    long = look["long"] / np.ptp(p[:, 1])
    # Down its length to +X, its bit (+X there) to -Z, its front to +Y.
    lay = lambda k: np.stack([-k[:, 1], k[:, 2], -k[:, 0]], 1)
    at = lay(p - np.array([look.get("aside", 0.0), look["bow"], 0.0])) * long * np.array([1, look.get("thick", 1.0), 1])
    way = lay(q) / np.array([1, look.get("thick", 1.0), 1])
    way /= np.linalg.norm(way, axis=1)[:, None]
    m = Mesh(a)
    m.points = [(*x, *y, *z) for x, y, z in zip(at, way, uv)]
    m.tris = [tuple(int(k) for k in t) for t in tris]
    return m, a, {"tip": ([round(float(at[:, 0].max()), 2), 0, 0], [1, 0, 0])}


# The plate round a keyhole is the brightest thing on a door or a chest: what the eye looks for.
BRASS, GOLD = (0.50, 0.34, 0.11), (0.66, 0.42, 0.09)
WARDEN = dict(scutcheon=GOLD, wood=1.7, band=1.25, cap=0.9, cap_as="plate", inside=(1.0, 0.55, 0.55))
RECIPES = {
    "chest_plain": (chest_body, "chest", dict(scutcheon=BRASS, band=2.0, cap=1.8)),
    "chest_plain_lid": (chest_lid, "chest", dict(scutcheon=BRASS, band=2.0, cap=1.8)),
    "chest_warden": (chest_body, "chest_warden", WARDEN),
    "chest_warden_lid": (chest_lid, "chest_warden", WARDEN),
    "door_dungeon_leaf": (leaf, "leaf_oak", dict(
        boards=(12, 233, 373, 396), metal=(50, 203, 180, 215), iron=1.35, wood=1.15, scutcheon=BRASS)),
    "door_warden_leaf": (leaf, "leaf_warden", dict(
        boards=(52, 206, 460, 464), metal=(80, 186, 430, 194), iron=0.75, wood=1.5, scutcheon=GOLD)),
    "door_dungeon_posts": (posts, "tile:altar_stone", dict(grade=(0.55, 0.55, 0.56))),
    "key_brass": (key_plain, "key_brass", dict(shaft=(238, 220, 256, 440), light=(1.22, 0.98, 0.8))),
    "key_skull": (key_shape, "key_skull", dict(long=16.0, bow=0.145, thick=0.75)),
}


def made(key):
    make, name, look = RECIPES[key]
    mesh, atlas, points = make(key, name, look)
    return glb(key, mesh, atlas), mesh, atlas, points


def main():
    args = sys.argv[1:]
    out = ROOT / "assets/fixtures/src"
    if args == ["--check"]:
        wrong = [key for key in RECIPES if not (out / f"{key}.glb").is_file() or (out / f"{key}.glb").read_bytes() != made(key)[0]]
        for key in wrong:
            print(f"fixtures: {key}.glb is not what its recipe makes: run scripts/art/fixtures.py {key}")
        sys.exit(1 if wrong else 0)
    if "--out" in args:
        i = args.index("--out")
        out = Path(args[i + 1])
        del args[i:i + 2]
    out.mkdir(parents=True, exist_ok=True)
    for key in args or RECIPES:
        data, mesh, atlas, points = made(key)
        (out / f"{key}.glb").write_bytes(data)
        p = np.array(mesh.points)
        print(f"{key}: {len(mesh.tris)} triangles, {len(data)} bytes, atlas {atlas.side} ({atlas.used:.0%} used), "
              f"{np.round(p[:, :3].min(0), 2).tolist()} to {np.round(p[:, :3].max(0), 2).tolist()} {points or ''}")


if __name__ == "__main__":
    main()
