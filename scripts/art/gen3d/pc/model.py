#!/usr/bin/env python3
"""A generator's raw shape to a finished piece of the library, without Blender: numpy, scipy,
fast_simplification (MIT), xatlas (MIT) and Embree (Apache-2.0) through trimesh (MIT).

    model.py clay SPEC.json     the raw meshes cleaned, stood, cut down, unwrapped; and a sheet
                                of clay views of each for the painter (paint.py)
    model.py bake SPEC.json     the painted sheets laid back on the pieces: <key>.glb, and a
                                look at it from its front and its back (<key>_look.png)

SPEC.json: {"work": DIR, "pieces": [{"key", "shape", "kind", "triangles", "height", ...}]}.
`shape` names the piece whose raw mesh is used (a repainted variant's is its base's); a clay
sheet is made once a shape. Under DIR: raw/<shape>.ply in, low/<shape>.npz and
clay/<shape>.png between, painted/<key>.png in, done/<key>.glb out. What is there is skipped
unless the piece says `"again": true`. The same input gives the same bytes: nothing reads a
clock or a random source.
"""
import json
import math
import struct
import sys
import time
import zlib
from pathlib import Path

import fast_simplification
import numpy as np
import trimesh
import xatlas
from PIL import Image
from scipy import ndimage
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree

TILE = 512              # a clay view's side
GROUND = 200            # the sheet's ground, 0..255: what the painter leaves plain
CLAY = 0.80
FINE = 2                # how much finer than its atlas a piece is painted
# What a piece may cost goes by its longest side and by how it is seen: never nearer than two
# metres, a weapon in a hand. (longest side in metres, steps of triangles, atlas side, how much
# of the full shape's outline must stay.) The first step that keeps the outline is taken, so a
# plain sword gets 300 and a lantern, whose ring breaks at 300, gets more. Measured in the
# game's renderer, docs/CONTENT.md 7.9.5: under the first step of each class the surface goes
# lumpy (a statue's hands, a chest's round lid) even where the outline would still pass.
CLASSES = {
    "tiny": (0.35, (150, 200, 250, 300), 128, 0.955),
    "hand": (0.60, (300, 400, 500, 600), 128, 0.97),
    "furniture": (1.40, (400, 500, 650, 800), 256, 0.98),
    "large": (math.inf, (1000, 1250, 1500), 256, 0.98),
}
CRUMB = 0.01            # a loose part under this share of the faces is dropped
AO_RAYS, AO = 40, 0.35


def say(*words):
    print(*words, flush=True)


# -- meshes ------------------------------------------------------------------------------

def read_ply(path):
    data = Path(path).read_bytes()
    end = data.index(b"end_header\n") + len(b"end_header\n")
    head = data[:end].decode().splitlines()
    kinds = {"float": "<f4", "double": "<f8", "uchar": "u1", "int": "<i4", "uint": "<u4"}
    count, fields, at = {}, [], None
    for line in head:
        w = line.split()
        if w[0] == "element":
            at = w[1]
            count[at] = int(w[2])
        elif w[0] == "property" and at == "vertex":
            fields.append((w[2], kinds[w[1]]))
    vt = np.dtype(fields)
    v = np.frombuffer(data, vt, count["vertex"], end)
    ft = np.dtype([("n", "u1"), ("v", "<i4", (3,))])
    f = np.frombuffer(data, ft, count["face"], end + vt.itemsize * count["vertex"])
    return np.stack([v["x"], v["y"], v["z"]], 1).astype(np.float64), f["v"].astype(np.int64)


def used_only(v, f):
    used, inv = np.unique(f, return_inverse=True)
    return v[used], inv.reshape(-1, 3)


def islands(v, f):
    """Which connected part each face belongs to."""
    n = len(v)
    a, b = np.concatenate([f[:, 0], f[:, 1]]), np.concatenate([f[:, 1], f[:, 2]])
    _, label = connected_components(coo_matrix((np.ones(len(a)), (a, b)), (n, n)), directed=False)
    return label[f[:, 0]]


def without_crumbs(v, f):
    part = islands(v, f)
    size = np.bincount(part)
    keep = np.nonzero(size >= CRUMB * len(f))[0]
    v, g = used_only(v, f[np.isin(part, keep)])
    return v, g, int((size > 0).sum() - len(keep))


def volume(v, f):
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    return float((np.cross(a, b) * c).sum() / 6)


def face_normals(v, f):
    n = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    area = np.linalg.norm(n, axis=1)
    return n / np.maximum(area, 1e-12)[:, None], area / 2


def vertex_normals(v, f):
    n = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    out = np.zeros_like(v)
    for k in range(3):
        np.add.at(out, f[:, k], n)
    return out / np.maximum(np.linalg.norm(out, axis=1), 1e-12)[:, None]


def corner_normals(v, f, degrees):
    """A normal a corner: its own face's and those of the faces at the same point that turn
    less than `degrees` from it, by their area."""
    fn, area = face_normals(v, f)
    limit = math.cos(math.radians(degrees))
    round_point = [[] for _ in range(len(v))]
    for i, tri in enumerate(f):
        for p in tri:
            round_point[p].append(i)
    out = np.empty((len(f), 3, 3))
    for i, tri in enumerate(f):
        for k, p in enumerate(tri):
            near = np.array(round_point[p])
            near = near[fn[near] @ fn[i] >= limit]
            n = (fn[near] * area[near, None]).sum(0) if len(near) else fn[i]
            out[i, k] = n / max(np.linalg.norm(n), 1e-12)
    return out


def rotation(degrees):
    """Turns about x, then y, then z."""
    m = np.eye(3)
    for axis, a in enumerate(degrees):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        i, j = [(1, 2), (2, 0), (0, 1)][axis]
        r = np.eye(3)
        r[i, i], r[i, j], r[j, i], r[j, j] = c, -s, s, c
        m = r @ m
    return m


def smoothed(v, f, rounds, keep=0.5, back=-0.53):
    """Taubin's: the marching cubes' steps go, the size stays."""
    n = len(v)
    a, b = np.concatenate([f[:, 0], f[:, 1], f[:, 2]]), np.concatenate([f[:, 1], f[:, 2], f[:, 0]])
    m = coo_matrix((np.ones(len(a) * 2), (np.concatenate([a, b]), np.concatenate([b, a]))), (n, n)).tocsr()
    deg = np.maximum(np.asarray(m.sum(1)).ravel(), 1)[:, None]
    for _ in range(rounds):
        for step in (keep, back):
            v = v + step * (m @ v / deg - v)
    return v


def cut_down(v, f, target):
    for aim in (target, int(target * 0.94), int(target * 0.88), int(target * 0.8)):
        lv, lf = fast_simplification.simplify(v.astype(np.float32), f.astype(np.int32), target_count=aim, agg=5)
        lv = lv.astype(np.float64)
        # Points that fell together are one, flat faces go.
        _, first, inv = np.unique(np.round(lv, 6), axis=0, return_index=True, return_inverse=True)
        lf = inv.reshape(-1)[lf]
        lv = lv[first]
        lf = lf[(lf[:, 0] != lf[:, 1]) & (lf[:, 1] != lf[:, 2]) & (lf[:, 0] != lf[:, 2])]
        lf = lf[face_normals(lv, lf)[1] > 1e-9]
        _, one = np.unique(np.sort(lf, 1), axis=0, return_index=True)
        lf = lf[np.sort(one)]
        if len(lf) <= target:
            return used_only(lv, lf)
    raise RuntimeError(f"cannot reach {target} triangles")


def class_of(piece, v):
    longest = float((v.max(0) - v.min(0)).max())
    if piece["kind"] == "prop" and longest > CLASSES["tiny"][0]:
        return "hand"
    return next(name for name, (most, *_) in CLASSES.items() if longest <= most)


def cut_to_class(v, f, rays, piece):
    """The shape at the first step of its class that keeps its outline (or at the row's own
    `triangles`), what it keeps, the class, and the atlas's side."""
    name = class_of(piece, rays.v)
    _, steps, side, keep = CLASSES[name]
    best = None
    for step in (piece["triangles"],) if "triangles" in piece else steps:
        try:
            lv, lf = cut_down(v, f, step)
        except RuntimeError:
            continue        # so many separate parts do not go into so few triangles
        if volume(lv, lf) < 0:
            lf = lf[:, ::-1]
        best = lv, lf, outline(rays, lv, lf)
        if best[2] >= keep:
            break
    if best is None:
        raise RuntimeError(f"does not go into the {name} class's {steps[-1]} triangles")
    return (*best, name, piece.get("texture", side))


def stood(v, piece):
    """Turned as the row says, scaled to its height, on its origin: a scenery piece on the
    middle of its footprint, a prop (its length along +Z) with the fist's place there."""
    v = v @ rotation(piece.get("turn", (0, 0, 0))).T
    lo, hi = v.min(0), v.max(0)
    v = v * (piece["height"] / (hi[2] - lo[2]))
    lo, hi = v.min(0), v.max(0)
    if piece["kind"] == "prop":
        girth = piece.get("girth", 1.0)
        z = lo[2] + (hi[2] - lo[2]) * piece.get("grip", 0.4)
        near = np.abs(v[:, 2] - z) < 0.03 * (hi[2] - lo[2])
        at = v[near] if near.any() else v
        origin = np.array([(at[:, 0].min() + at[:, 0].max()) / 2, (at[:, 1].min() + at[:, 1].max()) / 2, z])
        return (v - origin) * np.array([girth, girth, 1.0])
    return v - np.array([(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2]])


# -- rays --------------------------------------------------------------------------------

class Rays:
    def __init__(self, v, f):
        self.v, self.f = v, f
        self.normal = vertex_normals(v, f)
        self.size = float(np.linalg.norm(v.max(0) - v.min(0)))
        # How deep each point lies in a groove (or stands out: less than nothing), in sizes.
        self.dent = ((smoothed(v, f, 6, 0.5, 0.0) - v) * self.normal).sum(1) / self.size
        self.scene = trimesh.ray.ray_pyembree.RayMeshIntersector(trimesh.Trimesh(v, f, process=False))

    def first(self, origin, way):
        """The face each ray meets first (-1: none), and where on it."""
        face = np.concatenate([self.scene.intersects_first(o, w) for o, w in
                               zip(np.array_split(origin, len(origin) // 400000 + 1), np.array_split(way, len(origin) // 400000 + 1))])
        hit = face >= 0
        where = np.zeros_like(origin)
        a = self.v[self.f[face[hit], 0]]
        n = np.cross(self.v[self.f[face[hit], 1]] - a, self.v[self.f[face[hit], 2]] - a)
        den = (n * way[hit]).sum(1)
        t = ((a - origin[hit]) * n).sum(1) / np.where(np.abs(den) < 1e-15, 1e-15, den)
        where[hit] = origin[hit] + way[hit] * t[:, None]
        return face, where

    def free(self, origin, way):
        return self.scene.intersects_first(origin, way) < 0

    def shading(self, face, where):
        """The smooth normal at points of faces."""
        a, b, c = (self.v[self.f[face, k]] for k in range(3))
        w = weights(where, a, b, c)
        n = sum(self.normal[self.f[face, k]] * w[:, k, None] for k in range(3))
        return n / np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]

    def depth_of(self, face, where):
        w = weights(where, *(self.v[self.f[face, k]] for k in range(3)))
        return sum(self.dent[self.f[face, k]] * w[:, k] for k in range(3))

    def occlusion(self, where, normal, ground, reach):
        """How much of the half-sphere over each point is open (cosine-weighted), 0..1."""
        k = np.arange(AO_RAYS) + 0.5
        r, phi = np.sqrt(k / AO_RAYS), k * math.pi * (3 - math.sqrt(5))
        local = np.stack([r * np.cos(phi), r * np.sin(phi), np.sqrt(1 - r * r)], 1)
        side = np.where(np.abs(normal[:, :1]) < 0.9, [[1.0, 0, 0]], [[0, 1.0, 0]])
        t = np.cross(normal, side)
        t /= np.linalg.norm(t, axis=1)[:, None]
        b = np.cross(normal, t)
        start = where + normal * (self.size * 0.002)
        open_ = np.zeros(len(where))
        for lx, ly, lz in local:
            way = t * lx + b * ly + normal * lz
            face, at = self.first(start, way)
            far = np.linalg.norm(at - start, axis=1)
            open_ += np.where(face >= 0, np.clip(far / reach, 0, 1), 1.0)
            if ground is not None:
                down = way[:, 2] < -1e-6
                fall = np.where(down, (ground - start[:, 2]) / np.where(down, way[:, 2], 1.0), np.inf)
                under = down & (fall >= 0) & (fall < reach) & ((face < 0) | (far > fall))
                open_[under] -= (np.where(face >= 0, np.clip(far / reach, 0, 1), 1.0) - np.clip(fall / reach, 0, 1))[under]
        return np.clip(open_ / AO_RAYS, 0, 1)


def weights(p, a, b, c):
    """Barycentric weights of points in their triangles, clamped."""
    v0, v1, v2 = b - a, c - a, p - a
    d00, d01, d11 = (v0 * v0).sum(1), (v0 * v1).sum(1), (v1 * v1).sum(1)
    d20, d21 = (v2 * v0).sum(1), (v2 * v1).sum(1)
    den = d00 * d11 - d01 * d01
    den = np.where(np.abs(den) < 1e-20, 1e-20, den)
    y, z = (d11 * d20 - d01 * d21) / den, (d00 * d21 - d01 * d20) / den
    w = np.clip(np.stack([1 - y - z, y, z], 1), 0, 1)
    return w / np.maximum(w.sum(1), 1e-12)[:, None]


# -- the views ---------------------------------------------------------------------------

def views_of(piece):
    """The clay sheet's views: (azimuth from the front, elevation), degrees. A round thing is
    seen from four sides from a little above; a flat one (a blade, a shield, a sign) straight
    on from its two faces and from its two edges."""
    if piece.get("views"):
        return [tuple(v) for v in piece["views"]]
    if piece.get("flat"):
        return [(0, 6), (180, 6)]
    return [(35, 24), (125, 24), (215, 24), (305, 24)]


def camera(view, v):
    az, el = (math.radians(a) for a in view)
    # The front is -Y; an azimuth of 90 stands on the piece's own left (+X seen from the front's right).
    back = np.array([math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)])
    right = np.array([math.cos(az), math.sin(az), 0.0])
    up = np.cross(back, right)
    middle = (v.min(0) + v.max(0)) / 2
    return back, right, up, middle


def fit(views, v, fill=0.86):
    """One scale for all the views of a piece: the widest of them fills `fill` of its tile."""
    most = 0
    for view in views:
        _, right, up, middle = camera(view, v)
        q = v - middle
        most = max(most, np.abs(q @ right).max(), np.abs(q @ up).max())
    return TILE * fill / 2 / most


def look_from(rays, view, scale, side=TILE):
    """What a view sees: per pixel the face (-1: ground) and the point."""
    back, right, up, middle = camera(view, rays.v)
    ys, xs = np.mgrid[0:side, 0:side]
    x, y = (xs.ravel() + 0.5 - side / 2) / scale, (side / 2 - ys.ravel() - 0.5) / scale
    origin = middle + x[:, None] * right + y[:, None] * up + back * rays.size * 2
    return rays.first(origin, np.broadcast_to(-back, origin.shape).copy())


def project(points, view, scale, v):
    back, right, up, middle = camera(view, v)
    q = points - middle
    return TILE / 2 + (q @ right) * scale, TILE / 2 - (q @ up) * scale, back


def grid(n):
    cols = 1 if n == 1 else 2
    return cols, (n + cols - 1) // cols


def lit(normal, back, right, up):
    """The clay's light: from the viewer's upper left, a fill from the right, a sky."""
    key = back * 0.75 - right * 0.45 + up * 0.55
    fill = back * 0.6 + right * 0.8
    n = normal
    one = np.clip(n @ (key / np.linalg.norm(key)), 0, 1)
    two = np.clip(n @ (fill / np.linalg.norm(fill)), 0, 1)
    return 0.34 + 0.52 * one + 0.16 * two


def outline(rays, v, f, side=160):
    """How much of the shape's outline a cut keeps: from eight sides, the share that both cover
    of what either covers; the worst of the eight. A ring that broke or a corner that went
    shows here, whatever the paint does."""
    views = [(a, 15) for a in range(20, 380, 45)]
    scale = fit(views, rays.v) * side / TILE
    low = Rays(v, f)
    worst = 1.0
    for view in views:
        back, right, up, middle = camera(view, rays.v)
        ys, xs = np.mgrid[0:side, 0:side]
        x, y = (xs.ravel() + 0.5 - side / 2) / scale, (side / 2 - ys.ravel() - 0.5) / scale
        origin = middle + x[:, None] * right + y[:, None] * up + back * rays.size * 2
        way = np.broadcast_to(-back, origin.shape).copy()
        a, b = ~rays.free(origin, way), ~low.free(origin, way)
        worst = min(worst, (a & b).sum() / max(1, (a | b).sum()))
    return worst


def clay_sheet(rays, views, scale):
    cols, rows = grid(len(views))
    sheet = np.full((rows * TILE, cols * TILE, 3), GROUND, np.uint8)
    masks = []
    for i, view in enumerate(views):
        back, right, up, _ = camera(view, rays.v)
        face, where = look_from(rays, view, scale)
        hit = face >= 0
        n = rays.shading(face[hit], where[hit])
        shade = np.zeros(TILE * TILE)
        shade[hit] = CLAY * lit(n, back, right, up)
        # The creases drawn a little darker: what the painter has to go by.
        tile = shade.reshape(TILE, TILE)
        depth = np.zeros(TILE * TILE)
        depth[hit] = where[hit] @ back / rays.size
        depth, mask = depth.reshape(TILE, TILE), hit.reshape(TILE, TILE)
        bump = depth - ndimage.gaussian_filter(np.where(mask, depth, 0), 4) / np.maximum(ndimage.gaussian_filter(mask.astype(float), 4), 1e-6)
        tile = tile * np.clip(1 + bump * 14, 0.6, 1.1)
        rgb = np.where(mask[:, :, None], np.clip(tile, 0, 1)[:, :, None] * 255 * np.array([1.0, 0.985, 0.96]), GROUND)
        y, x = (i // cols) * TILE, (i % cols) * TILE
        sheet[y:y + TILE, x:x + TILE] = rgb.astype(np.uint8)
        masks.append(mask)
    return sheet, masks


# -- the atlas ---------------------------------------------------------------------------

def unwrap(v, f, side):
    """The low mesh's own atlas: charts, packed into a square of `side` texels."""
    for weight in (2.0, 1.0, 0.5):
        atlas = xatlas.Atlas()
        atlas.add_mesh(v.astype(np.float32), f.astype(np.uint32))
        chart, pack = xatlas.ChartOptions(), xatlas.PackOptions()
        chart.normal_deviation_weight = weight
        chart.max_iterations = 4
        pack.resolution = side
        pack.padding = 2
        pack.bilinear = True
        pack.bruteForce = True
        pack.create_image = False
        # The largest scale at which everything fits on one page.
        lo, hi = 1.0, 4096.0
        area = face_normals(v, f)[1].sum()
        guess = side / math.sqrt(area) * 0.8
        best = None
        for k in range(9):
            pack.texels_per_unit = guess
            atlas.generate(chart, pack)
            if atlas.atlas_count == 1 and max(atlas.width, atlas.height) <= side:
                best = (atlas[0], guess, atlas.chart_count, atlas.width, atlas.height)
                lo = guess
                guess = min(guess * 1.12, (lo + hi) / 2) if hi < 4096 else guess * 1.12
            else:
                hi = guess
                guess = (lo + hi) / 2 if best else guess * 0.85
        if best:
            break
    (points, faces, uv), texels, charts, w, h = best
    # xatlas gives the coordinates in shares of the page it made: here in shares of the square.
    uv = uv * np.array([w, h]) / side
    return points.astype(np.int64), faces.astype(np.int64), uv.astype(np.float64), texels, charts


def covered(uv, faces, side):
    """For every texel a face covers (its rim included): the face and the weights."""
    owner = np.full((side, side), -1, np.int64)
    depth = np.full((side, side), -np.inf)
    w = np.zeros((side, side, 3))
    pts = uv[faces] * side
    for i, (a, b, c) in enumerate(pts):
        x0, y0 = np.floor(np.minimum(np.minimum(a, b), c) - 1).astype(int)
        x1, y1 = np.ceil(np.maximum(np.maximum(a, b), c) + 1).astype(int)
        x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, side - 1), min(y1, side - 1)
        if x1 < x0 or y1 < y0:
            continue
        den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(den) < 1e-12:
            continue
        ys, xs = np.mgrid[y0:y1 + 1, x0:x1 + 1]
        px, py = xs + 0.5, ys + 0.5
        wa = ((b[1] - c[1]) * (px - c[0]) + (c[0] - b[0]) * (py - c[1])) / den
        wb = ((c[1] - a[1]) * (px - c[0]) + (a[0] - c[0]) * (py - c[1])) / den
        wc = 1 - wa - wb
        least = np.minimum(np.minimum(wa, wb), wc)
        slack = 0.8 / math.sqrt(abs(den))
        better = (least >= -slack) & (least > depth[y0:y1 + 1, x0:x1 + 1])
        ty, tx = ys[better], xs[better]
        owner[ty, tx] = i
        depth[ty, tx] = least[better]
        w[ty, tx] = np.stack([wa[better], wb[better], wc[better]], 1)
    w = np.clip(w, 0, 1)
    return owner, w / np.maximum(w.sum(2), 1e-12)[:, :, None]


def to_linear(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def sampled(image, x, y):
    """Bilinear, clamped."""
    h, w = image.shape[:2]
    x, y = np.clip(x - 0.5, 0, w - 1.001), np.clip(y - 0.5, 0, h - 1.001)
    x0, y0 = x.astype(int), y.astype(int)
    fx, fy = x - x0, y - y0
    if image.ndim == 3:
        fx, fy = fx[:, None], fy[:, None]
    return ((image[y0, x0] * (1 - fx) + image[y0, x0 + 1] * fx) * (1 - fy)
            + (image[y0 + 1, x0] * (1 - fx) + image[y0 + 1, x0 + 1] * fx) * fy)


# -- the file ----------------------------------------------------------------------------

def png(rgb):
    """The atlas in 256 colours: what the game's block compression keeps of it anyway, in half
    the bytes."""
    img = Image.fromarray(rgb).quantize(256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    index = np.asarray(img)
    table = np.asarray(img.getpalette()[:768], np.uint8)
    h, w = index.shape

    def chunk(tag, body):
        return struct.pack(">I", len(body)) + tag + body + struct.pack(">I", zlib.crc32(tag + body))
    rows = b"".join(b"\0" + index[y].tobytes() for y in range(h))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 3, 0, 0, 0))
            + chunk(b"sRGB", b"\0") + chunk(b"PLTE", table.tobytes()) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def glb(key, pos, nrm, tex, tris, image):
    """One mesh, one material, one picture: as the scenery pipeline writes them."""
    def pad(b, fill):
        return b + fill * ((4 - len(b) % 4) % 4)
    p, n = (np.asarray(a, "<f4") for a in (pos, nrm))
    t = np.rint(np.clip(np.asarray(tex), 0, 1) * 65535).astype("<u2")
    i = np.asarray(tris, "<u2").reshape(-1)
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
        "asset": {"version": "2.0", "generator": "gamengine gen3d library"},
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


# -- the two steps -----------------------------------------------------------------------

def clay(work, piece):
    shape = piece["shape"]
    v, f = read_ply(work / "raw" / f"{shape}.ply")
    if volume(v, f) < 0:
        f = f[:, ::-1]
    raw = len(f)
    v, f, crumbs = without_crumbs(v, f)
    v = stood(smoothed(v, f, piece.get("relax", 3)), piece)
    # The rays go to a mesh of forty thousand faces at most: the look of the raw one, a tenth of the time.
    hv, hf = cut_down(v, f, 40000) if len(f) > 40000 else (v, f)
    rays = Rays(hv, hf)
    lv, lf, kept, class_, side = cut_to_class(v, f, rays, piece)
    from_, faces, uv, texels, charts = unwrap(lv, lf, side)
    normals = corner_normals(lv, from_[faces], piece.get("smooth", 40))
    views = views_of(piece)
    scale = fit(views, hv)
    sheet, _ = clay_sheet(rays, views, scale)
    (work / "clay").mkdir(exist_ok=True)
    (work / "low").mkdir(exist_ok=True)
    Image.fromarray(sheet).save(work / "clay" / f"{shape}.png")
    np.savez_compressed(work / "low" / f"{shape}.npz", hv=hv.astype(np.float32), hf=hf.astype(np.int32), lv=lv, lf=from_[faces],
                        uv=uv, uf=faces, normals=normals, views=np.array(views, float), scale=scale, side=side)
    size = hv.max(0) - hv.min(0)
    say(f"clay: {shape} raw={raw} parts={crumbs} class={class_} triangles={len(faces)} outline={kept:.3f} side={side} charts={charts} size={size[0]:.3f}x{size[1]:.3f}x{size[2]:.3f}")


# -- the picture's camera -----------------------------------------------------------------

class Eye:
    """The camera a picture was painted from, as far as the shape tells: an azimuth and an
    elevation, how near it stands (`near`: the piece's size over the distance; 0 is a parallel
    projection), a roll, and where the piece's box lies in the picture."""

    def __init__(self, v, box, az, el, near=0.25, roll=0.0, dx=0.0, dy=0.0, grow=0.0):
        self.back, right, up, self.middle = camera((az, el), v)
        c, s = math.cos(math.radians(roll)), math.sin(math.radians(roll))
        self.right, self.up = right * c + up * s, up * c - right * s
        self.size = float(np.linalg.norm(v.max(0) - v.min(0)))
        self.far = self.size / max(near, 1e-3)
        x, y = self.flat(v)
        x0, x1, y0, y1 = x.min(), x.max(), y.min(), y.max()
        bx0, bx1, by0, by1 = box
        self.scale = math.sqrt((bx1 - bx0) * (by1 - by0) / max((x1 - x0) * (y1 - y0), 1e-12)) * (1 + grow)
        # The longer side is the surer one: a thin thing's width is all error.
        long_ = (by1 - by0) / (y1 - y0) if (y1 - y0) >= (x1 - x0) else (bx1 - bx0) / (x1 - x0)
        self.scale = 0.3 * self.scale + 0.7 * long_ * (1 + grow)
        self.x0 = (bx0 + bx1) / 2 - self.scale * (x0 + x1) / 2 + dx
        self.y0 = (by0 + by1) / 2 + self.scale * (y0 + y1) / 2 + dy

    def flat(self, v):
        q = v - self.middle
        k = self.far / (self.far - q @ self.back)
        return (q @ self.right) * k, (q @ self.up) * k

    def pixel(self, v):
        x, y = self.flat(v)
        return self.x0 + x * self.scale, self.y0 - y * self.scale

    def way(self, points):
        """From points towards the eye."""
        w = self.middle + self.back * self.far - points
        return w / np.linalg.norm(w, axis=1)[:, None]

    def rays(self, side, step):
        """One a cell of a grid over a picture of `side` pixels, a cell every `step`."""
        ys, xs = np.mgrid[0:side // step, 0:side // step]
        x = ((xs.ravel() + 0.5) * step - self.x0) / self.scale
        y = (self.y0 - (ys.ravel() + 0.5) * step) / self.scale
        on = self.middle + x[:, None] * self.right + y[:, None] * self.up
        way = -self.way(on)
        return on - way * self.size * 1.6, way


def creases(rays, face, where, way, n):
    """Where the seen surface turns or steps, 0..1 a cell."""
    hit = (face >= 0).reshape(n, n)
    normal = np.zeros((n * n, 3))
    normal[face >= 0] = rays.shading(face[face >= 0], where[face >= 0])
    depth = np.where(face >= 0, (where * way).sum(1), 0).reshape(n, n) / rays.size
    normal = normal.reshape(n, n, 3)
    e = np.zeros((n, n))
    for ax in (0, 1):
        turn = np.linalg.norm(np.diff(normal, axis=ax), axis=2)
        step = np.abs(np.diff(depth, axis=ax)) * 12
        d = np.minimum(turn + step, 1.5)
        both = np.logical_and(np.take(hit, range(n - 1), ax), np.take(hit, range(1, n), ax))
        pad = [(0, 0), (0, 0)]
        pad[ax] = (0, 1)
        e = np.maximum(e, np.pad(d * both, pad))
    return hit, ndimage.gaussian_filter(e, 1.0)


class Picture:
    def __init__(self, path):
        im = np.asarray(Image.open(path).convert("RGBA")).astype(np.float64) / 255
        self.rgb, self.alpha = im[:, :, :3], im[:, :, 3]
        self.side = im.shape[0]
        ys, xs = np.nonzero(self.alpha > 0.5)
        self.box = (xs.min(), xs.max() + 1, ys.min(), ys.max() + 1)
        self.at = {}

    def cells(self, step):
        """The mask and the inner edges at one cell every `step` pixels."""
        if step not in self.at:
            n = self.side // step
            small = Image.fromarray(np.rint(np.dstack([self.rgb * self.alpha[:, :, None], self.alpha]) * 255).astype(np.uint8), "RGBA")
            a = np.asarray(small.resize((n, n), Image.BOX)).astype(np.float64) / 255
            mask = a[:, :, 3] > 0.5
            lab = np.cbrt(to_linear(a[:, :, :3] / np.maximum(a[:, :, 3:], 1e-3)))
            e = np.zeros((n, n))
            for ax in (0, 1):
                d = np.abs(np.diff(lab, axis=ax)).max(2)
                both = np.logical_and(np.take(mask, range(n - 1), ax), np.take(mask, range(1, n), ax))
                pad = [(0, 0), (0, 0)]
                pad[ax] = (0, 1)
                e = np.maximum(e, np.pad(np.minimum(d, 0.35) * both, pad))
            self.at[step] = mask, ndimage.gaussian_filter(e, 1.0)
        return self.at[step]


def likeness(rays, picture, eye, step):
    """How well a camera explains the picture: the outlines' overlap, and how the shape's
    creases lie on the picture's edges. (total, overlap, creases)"""
    n = picture.side // step
    mask, edge = picture.cells(step)
    origin, way = eye.rays(picture.side, step)
    # Only the cells round the piece are asked.
    bx0, bx1, by0, by1 = (k / step for k in picture.box)
    ys, xs = np.mgrid[0:n, 0:n]
    ask = ((xs > bx0 - 4) & (xs < bx1 + 3) & (ys > by0 - 4) & (ys < by1 + 3)).ravel()
    face, where = np.full(n * n, -1), np.zeros((n * n, 3))
    face[ask], where[ask] = rays.first(origin[ask], way[ask])
    hit, crease = creases(rays, face, where, way, n)
    overlap = (hit & mask).sum() / max(1, (hit | mask).sum())
    core = ndimage.binary_erosion(hit & mask, iterations=1)
    match = 0.0
    if core.sum() > 30:
        p, q = edge[core], crease[core]
        p, q = p - p.mean(), q - q.mean()
        match = float((p * q).sum() / max(1e-9, math.sqrt((p * p).sum() * (q * q).sum())))
    return overlap + 0.45 * match, overlap, match


def find_eye(rays, picture, piece):
    """The camera of the picture: a coarse look round the piece, then the best few refined."""
    v = rays.v[:: max(1, len(rays.v) // 6000)]
    flat = piece.get("flat")
    azimuths = range(-60, 61, 6) if flat else range(-180, 180, 9)
    heights = (-6, 4, 14) if flat else (4, 14, 24, 34, 46)
    # The model was taught to stand things with their front to the picture's viewer: a camera
    # behind the piece has to be clearly better (a barrel fits from everywhere).
    def behind(az):
        return 0.09 * max(0.0, abs((az + 180) % 360 - 180) - 50) / 130
    found = []
    for az in azimuths:
        for el in heights:
            t, _, _ = likeness(rays, picture, Eye(v, picture.box, az, el), 6)
            found.append((t - behind(az), az, el))
    found.sort(reverse=True)
    starts = []
    for t, az, el in found:
        if all(abs((az - a + 180) % 360 - 180) > 12 or abs(el - e) > 12 for a, e in starts):
            starts.append((az, el))
        if len(starts) == 4:
            break

    def climb(x, sizes, step, rounds):
        """Each number moved up and down while it helps, by ever smaller steps."""
        def ask(x):
            return likeness(rays, picture, Eye(v, picture.box, *x), step)[0] - behind(x[0]) - 0.002 * abs(x[3])
        best, sizes = ask(x), list(sizes)
        for _ in range(rounds):
            moved = False
            for k in range(len(x)):
                for sign in (1, -1):
                    y = list(x)
                    y[k] += sign * sizes[k]
                    if k == 2:
                        y[2] = min(max(y[2], 0.02), 0.6)
                    t = ask(y)
                    if t > best + 1e-5:
                        x, best, moved = y, t, True
                        break
            if not moved:
                sizes = [s / 2 for s in sizes]
        return best, x

    ranked = sorted((climb([az, el, 0.25, 0.0], [4, 4, 0.1, 1.5], 5, 7) for az, el in starts), reverse=True)
    best = ranked[0][1] + [0.0, 0.0, 0.0]
    _, best = climb(best, [1, 1, 0.05, 0.7, 2, 2, 0.01], 4, 7)
    eye = Eye(rays.v, picture.box, *best)
    return eye, best, likeness(rays, picture, eye, 4)


# -- colour ------------------------------------------------------------------------------

def to_lab(srgb):
    c = to_linear(srgb)
    l, m, s = (np.cbrt(np.maximum(c @ np.array(k), 0)) for k in ((0.4122214708, 0.5363325363, 0.0514459929),
               (0.2119034982, 0.6806995451, 0.1073969566), (0.0883024619, 0.2817188376, 0.6299787005)))
    return np.stack([0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s, 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
                     0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s], 1)


def from_lab(lab):
    l, m, s = (lab @ np.array(k) for k in ((1, 0.3963377774, 0.2158037573), (1, -0.1055613458, -0.0638541728), (1, -0.0894841775, -1.2914855480)))
    l, m, s = l ** 3, m ** 3, s ** 3
    return to_srgb(np.stack([4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
                             -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s], 1))


def paints(lab, k=7):
    """Which of `k` paints each colour is, by its hue and how strong it is for its lightness:
    the lit and the shaded side of one plank are one paint (k-means from a fixed start: the
    colour farthest from those chosen so far, while one is far enough to be a paint of its
    own: a barrel is of two, not of `k`)."""
    x = np.concatenate([lab[:, :1] * 0.12, lab[:, 1:] / (lab[:, :1] + 0.12) * 0.7], 1)
    some = x[:: max(1, len(x) // 6000)]
    centres = [some.mean(0)]
    for _ in range(k - 1):
        apart = np.sqrt(np.min([((some - c) ** 2).sum(1) for c in centres], 0))
        # The hundredth colour from the farthest: one stray pixel is no paint.
        far = np.argsort(apart)[-max(1, len(some) // 100)]
        if apart[far] < 0.05:
            break
        centres.append(some[far])
    centres = np.array(centres)
    for _ in range(25):
        near = np.argmin(((some[:, None] - centres[None]) ** 2).sum(2), 1)
        centres = np.array([some[near == i].mean(0) if (near == i).any() else centres[i] for i in range(len(centres))])
    return np.argmin(((x[:, None] - centres[None]) ** 2).sum(2), 1)


def unlit(lab, normal, much=0.9):
    """The picture's light taken out of its paint: within each paint, what of the lightness
    goes with the way the surface faces is the light's, and `much` of it goes."""
    out = lab.copy()
    group = paints(lab)
    for i in np.unique(group):
        mine = group == i
        if mine.sum() < 60:
            continue
        n = normal[mine]
        a = np.concatenate([n, n[:, :1] * n[:, 1:2], n[:, :1] ** 2, n[:, 2:] ** 2, np.ones((len(n), 1))], 1)
        l = lab[mine, 0]
        fit = np.linalg.solve(a.T @ a + np.eye(a.shape[1]) * 0.02 * len(a), a.T @ l)
        light = a[:, :-1] @ fit[:-1]
        out[mine, 0] = l - much * (light - np.median(light))
    return as_strong(out, lab)


def as_strong(new, old):
    """A paint made lighter is as strong for its lightness as it was: a brown stays brown."""
    new[:, 1:] *= np.clip(new[:, :1] / np.maximum(old[:, :1], 0.05), 0.5, 2.2)
    return new


def drawn_out(pos, nrm, full, piece):
    """A long shaft from a short one. The shape generator cannot see a thing ten times as long
    as it is thick (a spear's shaft is five pixels of its picture and comes out in pieces), so a
    staff is pictured stout, its shaft three times as long as its head, and made slender here:
    the shaft made `shaft` metres thick and drawn out until the length is the row's `height`;
    the head, which would be a pinhead to such a shaft, is left `head` times as large. Its
    rings and its foot keep their shape. It is measured on the `full` shape: a cut one has too
    few points on its shaft to tell where the shaft ends."""
    lo, hi = full[:, 2].min(), full[:, 2].max()
    at = (full[:, 2] - lo) / (hi - lo)
    levels = np.linspace(0.04, 0.96, 93)
    width = np.array([np.ptp(full[np.abs(at - t) < 0.02][:, :2], axis=0).max() if (np.abs(at - t) < 0.02).sum() > 2 else np.nan for t in levels])
    ok = np.isfinite(width)
    width = np.interp(levels, levels[ok], width[ok])
    shaft = float(np.median(width[(levels > 0.08) & (levels < 0.5)]))
    # The neck: where from below the thing is first wider than a shaft with a ring on it.
    wide = np.nonzero((width > 1.7 * shaft) & (levels > 0.3))[0]
    neck = piece.get("neck") or (levels[wide[0]] - 0.03 if len(wide) else 0.7)
    foot = 0.1
    big = piece.get("head", 1.4)
    scale = piece["shaft"] * big / shaft
    z = (pos[:, 2] - lo) / (hi - lo)
    pos = pos * scale
    # Round the shaft's own axis, thinner up to a little below the neck.
    axis = np.median(full[at < neck][:, :2], axis=0) * scale if (at < neck).any() else np.zeros(2)
    thin = 1 / big + (1 - 1 / big) * np.clip((z - neck + 0.02) / 0.06, 0, 1)
    pos[:, :2] = axis + (pos[:, :2] - axis) * thin[:, None]
    lo, size = lo * scale, (hi - lo) * scale
    much = max(1.0, (piece["height"] - size * (1 - (neck - foot))) / (size * (neck - foot)))
    h = pos[:, 2] - lo
    a, b = foot * size, neck * size
    drawn = np.where(h < a, h, np.where(h < b, a + (h - a) * much, h + (b - a) * (much - 1)))
    inside = (h >= a) & (h <= b)
    nrm = nrm.copy()
    nrm[inside, 2] /= much
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1), 1e-9)[:, None]
    pos[:, 2] = drawn
    z = drawn.max() * piece.get("grip", 0.4)
    near = np.abs(drawn - z) < 0.12 * drawn.max()
    at = pos[near] if near.any() else pos
    pos -= np.array([(at[:, 0].min() + at[:, 0].max()) / 2, (at[:, 1].min() + at[:, 1].max()) / 2, z])
    return pos, nrm, much


def bake(work, piece):
    key, shape = piece["key"], piece["shape"]
    d = np.load(work / "low" / f"{shape}.npz")
    hv, hf, lv, lf, uv, uf, normals = (d[k] for k in ("hv", "hf", "lv", "lf", "uv", "uf", "normals"))
    hv, hf = hv.astype(np.float64), hf.astype(np.int64)
    rays = Rays(hv, hf)
    picture = Picture(work / "cut" / f"{key}.png")
    # A repainted variant's picture stands as its base's does: the base's camera is its own.
    kept = work / "low" / f"{shape}.eye.json"
    if kept.exists() and not piece.get("again"):
        told = json.loads(kept.read_text())
        eye, fitted = Eye(hv, told["box"], *told["eye"]), told["fit"]
    else:
        eye, numbers, fitted = find_eye(rays, picture, piece)
        kept.write_text(json.dumps({"eye": [float(x) for x in numbers], "box": [int(x) for x in picture.box], "fit": [float(x) for x in fitted]}))
    # Painted at twice the atlas's side and averaged down: an edge of the picture is an edge.
    wide = int(d["side"])
    owner, w = covered(uv, uf, wide * FINE)
    ty, tx = np.nonzero(owner >= 0)
    face, ww = owner[ty, tx], w[ty, tx]
    at = (lv[lf[face]] * ww[:, :, None]).sum(1)
    where, normal, dent = under(rays, lv, lf, face, at)
    # What the picture saw.
    px, py = eye.pixel(where)
    way = eye.way(where)
    face_on = (normal * way).sum(1)
    ok = face_on > 0.1
    start = where + normal * rays.size * 0.003
    ok[ok] = rays.free(start[ok], way[ok])
    inside = ndimage.distance_transform_edt(picture.alpha > 0.9)
    depth = sampled(inside, px, py)
    sure = np.where(ok, np.clip((face_on - 0.1) / 0.35, 0, 1) * np.clip(depth / 5, 0, 1), 0)
    # Beside something nearer the picture may show that and not this (it lies a pixel or two off
    # the shape): what is seen through a gap is not to be believed, nor painted with.
    origin, look = eye.rays(picture.side, 2)
    met, spot = rays.first(origin, look)
    stand = eye.middle + eye.back * eye.far
    n = picture.side // 2
    away = np.where(met >= 0, np.linalg.norm(spot - stand, axis=1), np.inf).reshape(n, n)
    nearest = ndimage.minimum_filter(away, 5)
    cell = nearest[np.clip(py / 2, 0, n - 1).astype(int), np.clip(px / 2, 0, n - 1).astype(int)]
    # What lies behind what the picture met is not seen: by a twentieth of the size (the cut
    # shape is not the full one), by less for a board, whose straps are close behind it.
    board = str(piece.get("back", "")).startswith("#")
    sure *= np.clip(1.5 - (np.linalg.norm(where - stand, axis=1) - cell) / ((0.015 if board else 0.05) * rays.size), 0, 1)
    seen = sure > 0.05
    if seen.sum() < 0.05 * len(seen):
        raise RuntimeError("the picture shows nothing of the piece")
    lab = np.zeros((len(where), 3))
    lab[seen] = to_lab(sampled(picture.rgb, px[seen], py[seen]))
    lab[seen] = unlit(lab[seen], normal[seen], piece.get("unlit", 0.9))
    # How open each point lies (asked at one texel of the atlas in four): the occlusion that is
    # painted in below, and a warning to the fill: a dark gap's paint is no paint for a side.
    ground = hv[:, 2].min() - 0.002 * rays.size if piece["kind"] == "scenery" else None
    few = (ty % FINE == 0) & (tx % FINE == 0)
    open_ = np.ones(owner.shape)
    open_[ty[few], tx[few]] = rays.occlusion(where[few], normal[few], ground, 0.35 * rays.size)
    lies = open_[ty - ty % FINE, tx - tx % FINE]
    lab, how = filled(lab, sure, where, normal, dent, lies, rays.size, piece)
    if board:
        # A shield's back, a sign's: what does not face the front and was not seen is plain, its
        # straps and all.
        plain = to_lab(np.array([[int(piece["back"][i:i + 2], 16) / 255 for i in (1, 3, 5)]]))[0]
        away = np.clip((normal[:, 1] + 0.1) / 0.3, 0, 1)
        far, _ = cKDTree(where[seen]).query(where)
        away = np.maximum(away, np.clip(far / (0.012 * rays.size) - 1, 0, 1)) * (~seen)
        lab = lab * (1 - away[:, None]) + plain * away[:, None]
    dark = piece.get("ao", AO)
    lab[:, 1:] *= piece.get("vivid", 1.0)
    page = np.zeros(owner.shape + (3,))
    page[ty, tx] = to_linear(from_lab(lab))
    side = (wide, FINE, wide, FINE)
    have = (owner >= 0).reshape(side).sum((1, 3))
    page = page.reshape(side + (3,)).sum((1, 3)) / np.maximum(have, 1)[:, :, None]
    # Half a texel at the least: a sliver at a chart's rim is its neighbour's.
    empty = have < FINE * FINE / 2
    if empty.all():
        empty = have == 0
    page *= (1 - dark + dark * open_[::FINE, ::FINE])[:, :, None]
    _, (iy, ix) = ndimage.distance_transform_edt(empty, return_indices=True)
    rgb = np.rint(to_srgb(page[iy, ix]) * 255).astype(np.uint8)
    image = png(rgb)
    # One vertex a (point of the atlas, normal).
    corner = np.concatenate([lv[lf.reshape(-1)], normals.reshape(-1, 3), uv[uf.reshape(-1)]], 1)
    one, index = np.unique(np.round(corner, 5), axis=0, return_inverse=True)
    pos, nrm, tex = one[:, :3], one[:, 3:6], one[:, 6:]
    if piece.get("shaft"):
        pos, nrm, much = drawn_out(pos, nrm, d["hv"].astype(np.float64), piece)
        say(f"bake: {key} shaft drawn out {much:.2f} times")
    if piece["kind"] == "scenery":
        # glTF's axes: +Y up, the front (-Y here) along +Z.
        pos, nrm = (np.stack([a[:, 0], a[:, 2], -a[:, 1]], 1) for a in (pos, nrm))
    data = glb(key, pos, nrm, tex, index.reshape(-1, 3), image)
    (work / "done").mkdir(exist_ok=True)
    (work / "done" / f"{key}.glb").write_bytes(data)
    preview(work, piece, lv, lf, uv, uf, normals, rgb, picture, eye, rays)
    say(f"bake: {key} triangles={len(lf)} vertices={len(one)} glb={len(data)} png={len(image)} seen={seen.mean():.2f} "
        f"mirrored={how[0]:.2f} guessed={how[1]:.2f} overlap={fitted[1]:.3f} creases={fitted[2]:.2f}")


def under(rays, lv, lf, face, at):
    """The full mesh's point and normal under points of the low one: along the low one's
    normal, else the nearest vertex."""
    fn = face_normals(lv, lf)[0][face]
    out = rays.size * 0.03
    hit, where = rays.first(at + fn * out, -fn)
    lost = (hit < 0) | (np.linalg.norm(where - at, axis=1) > out * 1.5)
    normal, dent = np.empty_like(where), np.zeros(len(where))
    normal[~lost] = rays.shading(hit[~lost], where[~lost])
    dent[~lost] = rays.depth_of(hit[~lost], where[~lost])
    if lost.any():
        _, near = cKDTree(rays.v).query(at[lost])
        where[lost], normal[lost], dent[lost] = rays.v[near], rays.normal[near], rays.dent[near]
    return where, normal, dent


def turns_of(q, piece):
    """The turns and mirrorings a thing may look the same after, likeliest first, as (where a
    point goes, which way it faces then): left for right, front for back, both; and for one as
    wide as it is deep, every twelfth of a turn (a barrel; a chest and a lantern at the
    quarters: a turn that does not fit its shape finds no surface where it leads and is not
    taken). A row's `back = "side"` says that the front is the only one of its kind (a chest's
    lock, a bookcase's books): behind it looks as at its sides, stretched to fit."""
    flips = [np.diag([-1.0, 1, 1]), np.diag([1.0, -1, 1]), np.diag([-1.0, -1, 1])]
    span = q.max(0) - q.min(0)
    if piece.get("back") == "side":
        out = [(flips[0], flips[0])]
        s = np.diag([1 / span[0], 1 / span[1], 1.0])
        for a in (90, 270):
            for f in (np.eye(3), flips[1]):
                r = rotation((0, 0, a)) @ f
                out.append((np.linalg.inv(s) @ r @ s, r))
        return out
    out = [(t, t) for t in flips]
    if 0.8 < span[0] / max(span[1], 1e-9) < 1.25:
        out += [(r, r) for r in (rotation((0, 0, a)) for a in (90, 270, 30, 330, 60, 300, 120, 240, 150, 210))]
    return out


def calmed(lab, at, seen, seen_at):
    """Gathered paint without its blots: every point takes the middle (channel by channel) of
    the paint round it, on its own surface. The far side of a thing is painted in plain areas
    with edges, which is what a hand would do there."""
    both, places = np.concatenate([lab, seen]), np.concatenate([at, seen_at])
    some = np.arange(0, len(both), max(1, len(both) // 9000))
    _, near = cKDTree(places[some]).query(at, k=min(11, len(some)))
    return np.median(both[some][near], axis=1)


def evened(lab, at, seen, size, much=0.85):
    """Paint brought together from several places, its lightness made one: where a stretch of
    one paint is lighter or darker than that paint is on the whole where the picture saw it,
    `much` of the difference goes. (The grain stays: it is the stretch that is compared.)"""
    both = np.concatenate([seen, lab])
    group = paints(both)
    whole, mine = group[:len(seen)], group[len(seen):]
    out = lab.copy()
    for g in np.unique(mine):
        i = np.nonzero(mine == g)[0]
        if len(i) < 40:
            continue
        level = np.median(seen[whole == g, 0]) if (whole == g).sum() > 60 else np.median(lab[i, 0])
        few = i[:: max(1, len(i) // 3000)]
        dist, near = cKDTree(at[few]).query(at[i], k=min(40, len(few)), distance_upper_bound=0.05 * size)
        there = np.isfinite(dist)
        near = np.minimum(near, len(few) - 1)
        stretch = (lab[few, 0][near] * there).sum(1) / np.maximum(there.sum(1), 1)
        out[i, 0] = lab[i, 0] - much * (stretch - level)
    return as_strong(out, lab)


def filled(lab, sure, where, normal, dent, lies, size, piece):
    """The colours of what the picture did not show. A thing is mostly the same on its other
    sides: an unseen point asks the seen ones where a turn or a mirroring takes it, and takes
    the paint of the turn whose surface lies and faces as its own does and which the picture
    saw most squarely; its neighbours have a say in which, so that a side is painted of one
    piece. What no turn explains takes the paint round it."""
    seen = sure > 0.05
    middle = np.array([(where[:, 0].min() + where[:, 0].max()) / 2, (where[:, 1].min() + where[:, 1].max()) / 2, 0])
    if piece["kind"] == "prop":
        middle = np.zeros(3)            # a haft's own middle, whatever its head reaches out to
    q = where - middle
    # Two points are as far apart as they lie and as their surfaces face: 18 degrees count as
    # much as a sixtieth of the size.
    pull = 0.055 * size
    todo = np.nonzero(~seen)[0]
    out = lab.copy()
    if len(todo) == 0:
        return out, (0.0, 0.0)
    colours, worth = lab[seen], sure[seen] * np.clip((lies[seen] - 0.3) / 0.4, 0.08, 1)
    # And as they lie in a groove or out of one: a dark line of the picture goes to a groove.
    dent = np.clip(dent, -0.01, 0.01)[:, None] * 2.5 * size
    tree = cKDTree(np.concatenate([q[seen], normal[seen] * pull, dent[seen]], 1))
    mine, facing, deep = q[todo], normal[todo], dent[todo]

    def ask(points, way, reach, k=6):
        """The paint of the seen points within `reach`, how far the nearest is, how squarely seen."""
        dist, near = tree.query(np.concatenate([points, way * pull, deep], 1), k=min(k, len(colours)), distance_upper_bound=reach)
        there = np.isfinite(dist)
        near = np.minimum(near, len(colours) - 1)
        w = np.where(there, worth[near] / (dist + 0.004 * size) ** 2, 0)
        total = np.maximum(w.sum(1), 1e-12)
        return (colours[near] * w[:, :, None]).sum(1) / total[:, None], dist[:, 0], (worth[near] * w).sum(1) / total
    turns = turns_of(q, piece)
    reach = 0.016 * size
    paint, cost = [], []
    for i, (move, turn) in enumerate(turns):
        c, dist, square = ask(mine @ move.T, facing @ turn.T, reach)
        paint.append(c)
        cost.append(np.where(np.isfinite(dist), np.maximum(dist, 0.009 * size) / size / (0.35 + square) * (1 + 0.03 * i), np.inf))
    paint, cost = np.stack(paint), np.stack(cost)
    # The neighbours' say: what each turn costs, averaged over the points near by (a turn that
    # explains nothing there costs what a poor fit does).
    few = np.arange(0, len(todo), max(1, len(todo) // 5000))
    spots = cKDTree(np.concatenate([mine[few], facing[few] * pull], 1))
    dist, round_ = spots.query(np.concatenate([mine, facing * pull], 1), k=min(50, len(few)), distance_upper_bound=0.075 * size)
    there = np.isfinite(dist)
    round_ = np.minimum(round_, len(few) - 1)
    many = np.maximum(there.sum(1), 1)
    dear = 0.1
    shared = np.stack([(np.minimum(c, dear)[few][round_] * there).sum(1) / many for c in cost])
    pick = np.argmin(np.where(np.isfinite(cost), 0.2 * cost + shared, np.inf), 0)
    at = np.arange(len(todo))
    mixed, wild = paint[pick, at], ~np.isfinite(cost[pick, at])
    # Close to a seen point of the same facing, that one: no seam round the picture's edge.
    near, dist, _ = ask(mine, facing, 0.02 * size, 8)
    beside = np.isfinite(dist)
    mixed[beside] = near[beside]
    wild &= ~beside
    # A patch that a turn explains amid paint that none does is an accident of level (the ground
    # of a keyhole lies as deep as the planks do on the back): it goes with what is round it.
    share = (wild[few][round_] * there).sum(1) / many
    accident = ~beside & ~wild & (share > 0.5)
    wild |= accident
    # The rim of such a patch is of two minds (a plate's edge where there is no plate): it
    # does not say what the patch is painted with.
    share = (wild[few][round_] * there).sum(1) / many
    rim = ~wild & ~beside & (share > 0.3)
    if wild.any():
        firm = ~wild & ~rim
        known = np.concatenate([q[seen], mine[firm]])
        way = np.concatenate([normal[seen], facing[firm]])
        have = np.concatenate([colours, mixed[firm]])
        trust = np.concatenate([worth, 0.5 * np.clip((lies[todo][firm] - 0.3) / 0.4, 0.08, 1)])
        lie = np.concatenate([dent[seen], deep[firm]])
        some = slice(None, None, max(1, len(known) // 12000))
        known, way, have, trust, lie = (a[some] for a in (known, way, have, trust, lie))
        # Things are painted in layers from the foot up: what is as high counts as nearer.
        tall = np.array([1.0, 1.0, 2.0])
        dist, n2 = cKDTree(np.concatenate([known * tall, way * pull, lie], 1)).query(
            np.concatenate([mine[wild] * tall, facing[wild] * pull, deep[wild]], 1), k=min(16, len(known)))
        w = trust[n2] ** 1.5 / (dist + 0.01 * size) ** 2 + 1e-9
        mixed[wild] = (have[n2] * w[:, :, None]).sum(1) / w.sum(1)[:, None]
    mixed = calmed(mixed, np.concatenate([mine, facing * pull, deep], 1), colours, np.concatenate([q[seen], normal[seen] * pull, dent[seen]], 1))
    out[todo] = evened(mixed, mine, lab[seen], size)
    # A soft join: where the picture saw a surface aslant its paint gives way to firmer paint
    # close by.
    edge = seen & (sure < 0.6)
    if edge.any() and (sure >= 0.6).any():
        firm_paint = lab[sure >= 0.6]
        t2 = cKDTree(np.concatenate([q[sure >= 0.6], normal[sure >= 0.6] * pull], 1))
        dist, n2 = t2.query(np.concatenate([q[edge], normal[edge] * pull], 1), k=min(4, len(firm_paint)), distance_upper_bound=0.05 * size)
        close = np.isfinite(dist[:, 0])[:, None]
        w = np.where(np.isfinite(dist), 1 / (dist + 0.004 * size), 0)
        firm = (firm_paint[np.minimum(n2, len(firm_paint) - 1)] * w[:, :, None]).sum(1) / np.maximum(w.sum(1), 1e-12)[:, None]
        mix = ((sure[edge] - 0.05) / 0.55)[:, None]
        out[edge] = np.where(close, out[edge] * mix + firm * (1 - mix), out[edge])
    n = len(where)
    return out, (float((~wild).sum()) / n, float(wild.sum()) / n)


def preview(work, piece, lv, lf, uv, uf, normals, rgb, picture, eye, full, side=320):
    """For a quick look, side by side: the picture; the shape's creases from the camera that
    was found, over it; the finished piece from there, from its front quarter and its back's."""
    step = 4
    n = picture.side // step
    origin, way = eye.rays(picture.side, step)
    face, where = full.first(origin, way)
    _, crease = creases(full, face, where, way, n)
    under_ = picture.rgb * picture.alpha[:, :, None] + 0.38 * (1 - picture.alpha[:, :, None])
    big = np.asarray(Image.fromarray((np.clip(crease * 1.6, 0, 1) * 255).astype(np.uint8)).resize((picture.side,) * 2, Image.BILINEAR)) / 255
    edge = ndimage.binary_dilation((face >= 0).reshape(n, n)) ^ (face >= 0).reshape(n, n)
    edge = np.asarray(Image.fromarray((edge * 255).astype(np.uint8)).resize((picture.side,) * 2, Image.BILINEAR)) / 255
    over = under_ * (1 - big[:, :, None]) + np.array([0.1, 1, 0.3]) * big[:, :, None]
    over = over * (1 - edge[:, :, None]) + np.array([1, 0.1, 0.9]) * edge[:, :, None]
    tiles = [np.asarray(Image.fromarray((np.clip(t, 0, 1) * 255).astype(np.uint8)).resize((side, side), Image.LANCZOS)) for t in (under_, over)]
    rays = Rays(lv, lf)

    def finished(origin, way, back, right, up):
        face, where = rays.first(origin, way)
        hit = face >= 0
        tri = face[hit]
        w = weights(where[hit], *(lv[lf[tri, k]] for k in range(3)))
        t = (uv[uf[tri]] * w[:, :, None]).sum(1) * len(rgb)
        nn = (normals[tri] * w[:, :, None]).sum(1)
        nn /= np.maximum(np.linalg.norm(nn, axis=1), 1e-9)[:, None]
        colour = to_linear(sampled(rgb.astype(float) / 255, t[:, 0], t[:, 1])) * (lit(nn, back, right, up) * 1.15)[:, None]
        tile = np.full((len(face), 3), 96, np.uint8)
        tile[hit] = np.rint(to_srgb(colour) * 255)
        m = int(round(math.sqrt(len(face))))
        return np.asarray(Image.fromarray(tile.reshape(m, m, 3)).resize((side, side), Image.LANCZOS))
    tiles.append(finished(*eye.rays(picture.side, 1), eye.back, eye.right, eye.up))
    for view in ((35, 20), (215, 20)):
        back, right, up, middle = camera(view, lv)
        scale = fit([view], lv) * side / TILE
        ys, xs = np.mgrid[0:side, 0:side]
        on = middle + ((xs.ravel() + 0.5 - side / 2) / scale)[:, None] * right + ((side / 2 - ys.ravel() - 0.5) / scale)[:, None] * up
        tiles.append(finished(on + back * rays.size * 2, np.broadcast_to(-back, on.shape).copy(), back, right, up))
    Image.fromarray(np.concatenate(tiles, 1)).save(work / "done" / f"{piece['key']}_look.png")


def main():
    step = {"clay": clay, "bake": bake}[sys.argv[1]]
    spec = json.loads(Path(sys.argv[2]).read_text())
    work = Path(spec["work"]).expanduser()
    failed, done = [], set()
    for piece in spec["pieces"]:
        there = work / ("clay" if step is clay else "done") / (f"{piece['shape']}.png" if step is clay else f"{piece['key']}.glb")
        if there.exists() and not piece.get("again") or (step is clay and piece["shape"] in done):
            continue
        done.add(piece["shape"])
        t = time.time()
        try:
            step(work, piece)
            say(f"{sys.argv[1]}: {piece['key']} in {time.time() - t:.1f} s")
        except Exception as e:  # one bad piece must not hide the others
            say(f"{sys.argv[1]}: FAILED {piece['key']} {type(e).__name__}: {e}")
            failed.append(piece["key"])
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
