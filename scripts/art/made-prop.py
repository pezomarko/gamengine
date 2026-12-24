#!/usr/bin/env python3
"""The props this project models itself (CONTENT.md 3.1, 7.3): what no CC0 pack has, drawn
from swept and lofted sections with one painted atlas (256 texels, 128 for what is never
seen closer than an arm away), straight into hand space.

    made-prop.py KEY OUT.glb        KEY: hammer, maul, practice_sword, thorn_staff,
                                    musket, pistol, focus

Hand space, in metres: the fist closes on the origin, +Z is the business end (a blade's
tip, a muzzle, a head), +X the way the knuckles strike (an edge, a hammer's face; for a gun,
which its row's `fit` lays along the arm, +X is its left side), +Y a gun's sights.

The same bytes every time: nothing reads a clock or a random source (the noise is a hash),
positions are rounded to a hundredth of a millimetre before they are written. Needs numpy
and Pillow (requirements.txt; build.py runs it in its venv).
"""
import io
import json
import math
import struct
import sys

import numpy as np
from PIL import Image

SIDE = 256
SMOOTH = math.cos(math.radians(48))     # two faces of a part at less than this share a normal

# The atlas: name -> (x, y, w, h) in texels, and how it is painted.
CELLS = {
    'wood': (0, 0, 128, 128), 'stone': (128, 0, 128, 128),
    'iron': (0, 128, 64, 64), 'brass': (64, 128, 64, 64), 'leather': (128, 128, 64, 64),
    'dark': (192, 128, 64, 64), 'pale': (0, 192, 64, 64), 'bark': (64, 192, 64, 64),
    'vine': (128, 192, 64, 64), 'venom': (192, 192, 32, 64), 'bone': (224, 192, 32, 64),
}


# -- the paint ---------------------------------------------------------------------------

def lattice(ix, iy, seed):
    h = (ix.astype(np.uint32) * np.uint32(374761393) + iy.astype(np.uint32) * np.uint32(668265263)
         + np.uint32(seed * 2654435761 & 0xffffffff))
    h = (h ^ (h >> np.uint32(13))) * np.uint32(1274126177)
    h = h ^ (h >> np.uint32(16))
    return (h & np.uint32(0xffff)).astype(np.float64) / 65535.0


def noise(w, h, fx, fy, seed):
    """Value noise, `fx` by `fy` cells over a w by h picture, 0 to 1."""
    y, x = np.mgrid[0:h, 0:w].astype(np.float64)
    x, y = x * fx / w, y * fy / h
    ix, iy = np.floor(x).astype(np.int64), np.floor(y).astype(np.int64)
    tx, ty = x - ix, y - iy
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
    a = lattice(ix, iy, seed) * (1 - tx) + lattice(ix + 1, iy, seed) * tx
    b = lattice(ix, iy + 1, seed) * (1 - tx) + lattice(ix + 1, iy + 1, seed) * tx
    return a * (1 - ty) + b * ty


def shade(colour, value):
    return np.clip(np.array(colour, dtype=np.float64)[None, None, :] * value[:, :, None], 0, 255)


def mix(a, b, t):
    return a * (1 - t[:, :, None]) + b * t[:, :, None]


def grain(w, h, base, line, seed, deep=0.6):
    """Wood: v runs along the grain, so the streaks are long in v and thin in u."""
    streak = noise(w, h, w / 5, 3, seed) * 0.6 + noise(w, h, w / 2.5, 7, seed + 1) * 0.4
    broad = noise(w, h, 4, 3, seed + 2)
    return mix(shade(base, 0.82 + 0.36 * broad), shade(line, 0.9 + 0.2 * broad), np.clip((streak - 0.45) * 2.4, 0, 1) * deep)


def metal(w, h, base, seed, rough=0.22):
    v = noise(w, h, 5, 5, seed) * 0.5 + noise(w, h, 14, 14, seed + 1) * 0.3 + noise(w, h, w / 2, 4, seed + 2) * 0.2
    return shade(base, 1 - rough + 2 * rough * v)


def paint(name, w, h):
    if name == 'wood':        # walnut
        return grain(w, h, (112, 72, 44), (60, 36, 22), 11)
    if name == 'pale':        # a waster's ash, knocked about
        return mix(grain(w, h, (190, 150, 98), (136, 98, 58), 21, 0.7), shade((112, 80, 48), np.ones((h, w))),
                   np.clip(noise(w, h, 9, 9, 24) - 0.74, 0, 1) * 2.5)
    if name == 'bark':        # a dead bough, green gone black
        return grain(w, h, (62, 62, 46), (24, 28, 22), 31, 0.85)
    if name == 'vine':
        return grain(w, h, (74, 104, 44), (38, 62, 26), 41, 0.7)
    if name == 'iron':
        return metal(w, h, (132, 136, 146), 51)
    if name == 'dark':        # blued or blackened iron
        return metal(w, h, (70, 72, 82), 61)
    if name == 'brass':
        return metal(w, h, (186, 142, 66), 71, 0.18)
    if name == 'leather':     # wound: a dark seam every sixth of the length, slanted
        y, x = np.mgrid[0:h, 0:w].astype(np.float64)
        turn = (y / h * 6 + x / w) % 1.0
        seam = np.clip(1 - np.minimum(turn, 1 - turn) * 9, 0, 1)
        return mix(shade((112, 66, 38), 0.8 + 0.4 * noise(w, h, 9, 9, 81)), shade((44, 26, 16), np.ones((h, w))), seam)
    if name == 'stone':       # cut granite: speckle, and cracks where two noises meet
        v = noise(w, h, 5, 5, 91) * 0.45 + noise(w, h, 18, 18, 92) * 0.3 + noise(w, h, 60, 60, 93) * 0.25
        crack = np.clip(1 - np.abs(noise(w, h, 6, 6, 94) - 0.5) * 26, 0, 1)
        return mix(shade((134, 130, 122), 0.66 + 0.62 * v), shade((62, 58, 54), np.ones((h, w))), crack * 0.75)
    if name == 'venom':       # bright at the heart
        y, _ = np.mgrid[0:h, 0:w].astype(np.float64)
        heart = 1 - np.abs(y / h - 0.45) * 1.3
        return mix(shade((60, 138, 34), np.ones((h, w))), shade((196, 246, 96), np.ones((h, w))),
                   np.clip(heart * 0.7 + noise(w, h, 5, 9, 95) * 0.4 - 0.2, 0, 1))
    y, _ = np.mgrid[0:h, 0:w].astype(np.float64)   # bone: a thorn, dark at the root (v = 0), pale at the point
    return mix(shade((86, 78, 44), np.ones((h, w))), shade((216, 204, 158), np.ones((h, w))), y / h)


def atlas(used, side):
    """The cells a prop uses, painted; the rest stay one flat grey, which costs nothing. A
    prop nobody sees closer than an arm away has the picture at half its side (`far`)."""
    img = np.full((SIDE, SIDE, 3), 96.0)
    for name in used:
        x, y, w, h = CELLS[name]
        img[y:y + h, x:x + w] = paint(name, w, h)
    if side < SIDE:
        n = SIDE // side
        img = img.reshape(side, n, side, n, 3).mean(axis=(1, 3))
    out = io.BytesIO()
    Image.fromarray(np.floor(img + 0.5).astype(np.uint8), 'RGB').save(out, 'PNG', optimize=False, compress_level=9)
    return out.getvalue()


# -- the shapes --------------------------------------------------------------------------

class Prop:
    def __init__(self):
        self.pos, self.nrm, self.uv, self.idx, self.used = [], [], [], [], []
        self.triangles = 0
        self.side = SIDE

    def part(self, faces, cell):
        """Triangles of ((x, y, z), (u, v)) corners, u and v 0 to 1 over the cell: normals
        are shared between the part's faces that meet at a shallow angle, and split at an edge."""
        if cell not in self.used:
            self.used.append(cell)
        x, y, w, h = CELLS[cell]
        flat = []
        for f in faces:
            p = [np.array(c[0], dtype=np.float64) for c in f]
            n = np.cross(p[1] - p[0], p[2] - p[0])
            if np.linalg.norm(n) > 1e-12:
                flat.append((f, n, n / np.linalg.norm(n)))
        if cell != 'bone' and sum(float(np.dot(f[0][0], np.cross(f[1][0], f[2][0]))) for f, _, _ in flat) < 0:
            raise ValueError(f'a part of {cell} is inside out')

        def at(p):
            return tuple(int(round(c * 1e5)) for c in p)
        meet = {}
        for f, n, unit in flat:
            for c in f:
                meet.setdefault(at(c[0]), []).append((n, unit))
        seen = {}
        for f, n, unit in flat:
            for c in f:
                s = sum((m for m, u in meet[at(c[0])] if float(u @ unit) > SMOOTH), np.zeros(3))
                s = s / np.linalg.norm(s)
                # Half a texel inside the cell, so a neighbour's colour never bleeds in.
                u = (x + 1 + min(max(c[1][0], 0), 1) * (w - 2)) / SIDE
                v = (y + 1 + min(max(c[1][1], 0), 1) * (h - 2)) / SIDE
                key = (at(c[0]), tuple(int(round(k * 1e4)) for k in s), int(round(u * 1e5)), int(round(v * 1e5)))
                if key not in seen:
                    seen[key] = len(self.pos)
                    self.pos.append([k / 1e5 for k in key[0]])
                    self.nrm.append([k / 1e4 for k in key[1]])
                    self.uv.append([key[2] / 1e5, key[3] / 1e5])
                self.idx.append(seen[key])
            self.triangles += 1

    def loft(self, rings, cell, caps=(True, True), v=(0.0, 1.0), u=(0.0, 1.0)):
        """A skin over closed rings of the same number of points, each ring counter-clockwise
        seen from the far end; v runs along, u around."""
        n, faces = len(rings[0]), []
        mids = [np.mean(np.array(r), axis=0) for r in rings]
        run = [0.0]
        for a, b in zip(mids, mids[1:]):
            run.append(run[-1] + float(np.linalg.norm(b - a)) + 1e-6)
        vs = [v[0] + (v[1] - v[0]) * r / run[-1] for r in run]
        us = [u[0] + (u[1] - u[0]) * i / n for i in range(n + 1)]
        for k in range(len(rings) - 1):
            a, b = rings[k], rings[k + 1]
            for i in range(n):
                j = (i + 1) % n
                q = ((a[i], (us[i], vs[k])), (a[j], (us[i + 1], vs[k])),
                     (b[j], (us[i + 1], vs[k + 1])), (b[i], (us[i], vs[k + 1])))
                faces += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
        for end, wanted in ((0, caps[0]), (-1, caps[1])):
            if not wanted:
                continue
            r = rings[end]
            span = max(float(np.linalg.norm(np.array(p) - mids[end])) for p in r) or 1.0
            axes = np.array(r[0]) - mids[end]
            axes = axes / (np.linalg.norm(axes) or 1.0)
            other = np.array(r[n // 4]) - mids[end]
            other = other - axes * float(other @ axes)
            other = other / (np.linalg.norm(other) or 1.0)
            def flat(p):
                d = np.array(p) - mids[end]
                return 0.5 + 0.45 * float(d @ axes) / span, 0.5 + 0.45 * float(d @ other) / span
            for i in range(1, n - 1):
                t = [(p, flat(p)) for p in (r[0], r[i], r[i + 1])]
                faces.append(tuple(t) if end == -1 else (t[0], t[2], t[1]))
        self.part(faces, cell)

    def sweep(self, path, sizes, cell, sides=8, square=0.0, caps=(True, True), v=(0.0, 1.0), turn=0.0):
        """A section of half width and half height `sizes[k]` carried along `path`: an
        ellipse, or with `square` towards 1 a box with rounded corners. The width stays
        level (along X) unless the path itself runs along X."""
        path = [np.array(p, dtype=np.float64) for p in path]
        rings = []
        for k, p in enumerate(path):
            t = path[min(k + 1, len(path) - 1)] - path[max(k - 1, 0)]
            t = t / np.linalg.norm(t)
            level = np.array([1.0, 0, 0]) if abs(t[0]) < 0.8 else np.array([0, 0, -1.0])
            up = np.cross(t, level)
            up = up / np.linalg.norm(up)
            level = np.cross(up, t)
            hw, hh = sizes[k] if isinstance(sizes[k], tuple) else (sizes[k], sizes[k])
            ring = []
            for i in range(sides):
                a = 2 * math.pi * (i + 0.5) / sides + turn
                c, s = math.cos(a), math.sin(a)
                fat = 1.0 / max(abs(c), abs(s)) ** square
                ring.append(tuple(p + level * (hw * c * fat) + up * (hh * s * fat)))
            rings.append(ring)
        self.loft(rings, cell, caps, v)

    def block(self, lo, hi, cell, bevel, along=2, v=(0.0, 1.0)):
        """A box with its edges cut, lofted along the axis `along`."""
        a, b = [(1, 2), (2, 0), (0, 1)][along]
        def ring(at, inset):
            (l0, l1), (h0, h1) = (lo[a] + inset, lo[b] + inset), (hi[a] - inset, hi[b] - inset)
            c = bevel
            pts = [(l0 + c, l1), (h0 - c, l1), (h0, l1 + c), (h0, h1 - c), (h0 - c, h1), (l0 + c, h1), (l0, h1 - c), (l0, l1 + c)]
            out = []
            for q in pts:
                p = [0.0, 0.0, 0.0]
                p[a], p[b], p[along] = q[0], q[1], at
                out.append(tuple(p))
            return out
        self.loft([ring(lo[along], bevel), ring(lo[along] + bevel, 0), ring(hi[along] - bevel, 0), ring(hi[along], bevel)],
                  cell, v=v)

    def spike(self, root, way, length, radius, cell, sides=4):
        """A cone of `sides` faces."""
        root, way = np.array(root, dtype=np.float64), np.array(way, dtype=np.float64)
        way = way / np.linalg.norm(way)
        side = np.cross(way, (0, 0, 1.0) if abs(way[2]) < 0.8 else (1.0, 0, 0))
        side = side / np.linalg.norm(side)
        other = np.cross(way, side)
        ring = [tuple(root + side * radius * math.cos(2 * math.pi * i / sides) + other * radius * math.sin(2 * math.pi * i / sides))
                for i in range(sides)]
        tip = tuple(root + way * length)
        self.part([((ring[i], (i / sides, 0.0)), (ring[(i + 1) % sides], ((i + 1) / sides, 0.0)), (tip, ((i + 0.5) / sides, 1.0)))
                   for i in range(sides)], cell)

    def turned(self, y_deg):
        """The whole turned about Y, as a row's `fit` would (an ability's prop has none)."""
        c, s = math.cos(math.radians(y_deg)), math.sin(math.radians(y_deg))
        for rows, places in ((self.pos, 5), (self.nrm, 4)):
            for r in rows:
                r[0], r[2] = round(r[0] * c + r[2] * s, places), round(-r[0] * s + r[2] * c, places)

    def far(self):
        self.side = SIDE // 2

    def scaled(self, s):
        for p in self.pos:
            p[:] = [round(c * s, 5) for c in p]

    def glb(self, name):
        pos, nrm, uv = (np.array(a, dtype='<f4') for a in (self.pos, self.nrm, self.uv))
        nrm = (nrm / np.linalg.norm(nrm, axis=1)[:, None]).astype('<f4')
        blobs = [pos.tobytes(), nrm.tobytes(), uv.tobytes(), np.array(self.idx, dtype='<u2').tobytes(), atlas(self.used, self.side)]
        views, data = [], b''
        for b in blobs:
            views.append({'buffer': 0, 'byteOffset': len(data), 'byteLength': len(b)})
            data += b + b'\0' * (-len(b) % 4)
        doc = {
            'asset': {'version': '2.0', 'generator': 'gamengine scripts/art/made-prop.py'},
            'scene': 0, 'scenes': [{'nodes': [0]}], 'nodes': [{'name': name, 'mesh': 0}],
            'meshes': [{'name': name, 'primitives': [{'attributes': {'POSITION': 0, 'NORMAL': 1, 'TEXCOORD_0': 2},
                                                      'indices': 3, 'material': 0}]}],
            'materials': [{'name': name, 'pbrMetallicRoughness': {'baseColorTexture': {'index': 0}, 'metallicFactor': 0}}],
            'textures': [{'source': 0}], 'images': [{'bufferView': 4, 'mimeType': 'image/png'}],
            'accessors': [
                {'bufferView': 0, 'componentType': 5126, 'count': len(pos), 'type': 'VEC3',
                 'min': [float(x) for x in pos.min(axis=0)], 'max': [float(x) for x in pos.max(axis=0)]},
                {'bufferView': 1, 'componentType': 5126, 'count': len(pos), 'type': 'VEC3'},
                {'bufferView': 2, 'componentType': 5126, 'count': len(pos), 'type': 'VEC2'},
                {'bufferView': 3, 'componentType': 5123, 'count': len(self.idx), 'type': 'SCALAR'}],
            'bufferViews': views, 'buffers': [{'byteLength': len(data)}]}
        text = json.dumps(doc, separators=(',', ':')).encode()
        text += b' ' * (-len(text) % 4)
        return (struct.pack('<4sII', b'glTF', 2, 28 + len(text) + len(data)) + struct.pack('<I4s', len(text), b'JSON') + text
                + struct.pack('<I4s', len(data), b'BIN\0') + data)


def straight(z0, z1, *more):
    return [(0, 0, z) for z in (z0, *more, z1)]


# -- the props ---------------------------------------------------------------------------

def hammer(k):
    """A smith's hammer: a square face to the knuckles, a wedge-shaped peen behind."""
    k.sweep(straight(-0.17, 0.52, -0.15, -0.06, 0.08, 0.30), [(.014, .011), (.019, .015), (.017, .013), (.016, .012), (.015, .011), (.016, .012)],
            'wood', 8)
    k.sweep(straight(-0.085, 0.075), [(.0205, .0165)] * 2, 'leather', 8)
    k.block((-0.045, -0.036, 0.40), (0.05, 0.036, 0.485), 'dark', 0.007, along=0)
    k.block((0.045, -0.044, 0.392), (0.115, 0.044, 0.493), 'iron', 0.010, along=0)     # the face
    # The peen: from the eye's square down to an edge that lies across the haft.
    rings = []
    for x, hy, hz in ((-0.13, 0.036, 0.008), (-0.12, 0.037, 0.013), (-0.04, 0.034, 0.040)):
        rings.append([(x, -hy, 0.4425 - hz), (x, hy, 0.4425 - hz), (x, hy, 0.4425 + hz), (x, -hy, 0.4425 + hz)])
    k.loft(rings, 'iron')
    k.sweep(straight(0.485, 0.50), [(.026, .021)] * 2, 'dark', 8)
    k.scaled(1.25)
    k.far()


def maul(k):
    """The Warden's: a block of the dungeon's own granite in irons on a haft as long as a man."""
    k.sweep(straight(-0.62, 1.52, -0.3, 0.1, 0.5, 0.9), [(.027, .025), (.029, .027), (.028, .026), (.028, .026), (.029, .027), (.030, .028)], 'wood', 8)
    k.sweep(straight(-0.66, -0.58), [.034, .038], 'dark', 8)                  # the butt's shoe
    k.spike((0, 0, -0.655), (0, 0, -1), 0.07, 0.03, 'dark', 6)
    k.sweep(straight(-0.20, 0.16), [.034, .034], 'leather', 8)                # where the fists go
    k.sweep(straight(0.42, 0.76), [.034, .034], 'leather', 8)
    for z in (-0.21, 0.16, 0.41, 0.76):
        k.sweep(straight(z, z + 0.02), [.039, .039], 'dark', 8)
    k.sweep(straight(0.98, 1.16), [.036, .056], 'dark', 8)                    # the socket
    # The block, its faces hewn: rings along X, the two ends a little narrower and not square.
    rings = []
    for x, y, z, lean in ((-0.36, .125, .135, .006), (-0.33, .165, .175, .004), (-0.12, .172, .182, -.004),
                          (0.12, .172, .180, .005), (0.33, .162, .176, -.004), (0.36, .125, .138, -.007)):
        c = 0.045
        pts = [(-y + c, -z), (y - c, -z), (y, -z + c), (y, z - c), (y - c, z), (-y + c, z), (-y, z - c), (-y, -z + c)]
        rings.append([(x, a + lean, 1.33 + b - lean) for a, b in pts])
    k.loft(rings, 'stone')
    for x in (-0.225, 0.165):                                                 # the irons
        c, y, z = 0.047, 0.181, 0.191
        pts = [(-y + c, -z), (y - c, -z), (y, -z + c), (y, z - c), (y - c, z), (-y + c, z), (-y, z - c), (-y, -z + c)]
        k.loft([[(x + dx, a, 1.33 + b) for a, b in pts] for dx in (0, 0.06)], 'dark')
        for sy in (-1, 1):                                                    # rivets
            for dz in (-0.1, 0.0, 0.1):
                k.spike((x + 0.03, sy * 0.180, 1.33 + dz), (0, sy, 0), 0.016, 0.017, 'iron', 6)
    k.block((-0.05, -0.05, 1.50), (0.05, 0.05, 1.555), 'dark', 0.012)         # the cap over the haft's end


def practice_sword(k):
    """A waster: an ash sword, blunt, its edges bruised."""
    blade = []
    for z, w, t in ((0.05, .030, .013), (0.12, .031, .013), (0.45, .029, .012), (0.70, .026, .010), (0.765, .016, .008), (0.785, .006, .005)):
        blade.append([(w, 0.35 * t, z), (0.35 * w, t, z), (-0.35 * w, t, z), (-w, 0.35 * t, z),
                      (-w, -0.35 * t, z), (-0.35 * w, -t, z), (0.35 * w, -t, z), (w, -0.35 * t, z)])
    k.loft(blade, 'pale')
    k.sweep([(-0.105, 0, 0.055), (-0.09, 0, 0.052), (0, 0, 0.048), (0.09, 0, 0.052), (0.105, 0, 0.055)],
            [.011, .015, .017, .015, .011], 'wood', 8)
    k.sweep(straight(-0.115, 0.04, -0.04), [(.014, .012), (.017, .014), (.015, .013)], 'leather', 8)
    k.sweep(straight(-0.155, -0.11, -0.145, -0.12), [.012, .022, .022, .013], 'wood', 8)
    k.sweep(straight(0.30, 0.335), [(.0325, .0155)] * 2, 'leather', 8)        # a split bound with a thong
    k.far()


def thorn_staff(k):
    """The venomer's: a dead bough in a live briar, three claws round a drop of venom."""
    def bough(z):
        return np.array([0.012 * math.sin(z * 7.0 + 0.6), 0.010 * math.sin(z * 5.2 + 2.0), z]) if abs(z) > 0.1 else np.array([0.006, 0.008, z])
    zs = [-0.72, -0.55, -0.38, -0.22, -0.1, 0.1, 0.26, 0.42, 0.58, 0.74, 0.86]
    k.sweep([bough(z) for z in zs], [.012, .019, .018, .021, .019, .019, .021, .020, .023, .026, .038], 'bark', 7)
    k.sweep([bough(-0.09), bough(0.09)], [.0225, .0225], 'leather', 8)
    # The briar, from under the hand's wrap to the head; thorns outward along it.
    for z0, z1, turns, start in ((0.10, 0.88, 3.25, 0.0), (-0.60, -0.10, 2.0, 1.2)):
        steps = int(turns * 9)
        path, rad = [], []
        for i in range(steps + 1):
            t = i / steps
            z, a = z0 + (z1 - z0) * t, start + 2 * math.pi * turns * t
            r = 0.025 + 0.012 * t if z0 > 0 else 0.023
            path.append(bough(z) + np.array([r * math.cos(a), r * math.sin(a), 0]))
            rad.append(0.0045 if i in (0, steps) else 0.0095)
            if i % 2 == 1 and i < steps:
                out = np.array([math.cos(a), math.sin(a), 0.45])
                k.spike(path[-1] + out * 0.003, out, 0.044 if z0 > 0 else 0.032, 0.008, 'bone', 4)
        k.sweep(path, rad, 'vine', 4)
    top = bough(0.86)
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.4
        way = np.array([math.cos(a), math.sin(a), 0])
        path = [top + way * r + np.array([0, 0, z]) for r, z in ((0.016, -0.06), (0.085, 0.02), (0.118, 0.11), (0.102, 0.20), (0.048, 0.275))]
        k.sweep(path, [.021, .021, .017, .012, .003], 'bark', 6)
        k.spike(path[2], way + np.array([0, 0, 0.3]), 0.055, 0.012, 'bone', 4)
    k.sweep([top + np.array([0, 0, z]) for z in (0.014, 0.065, 0.11, 0.155, 0.225)], [.008, .052, .063, .043, .003], 'venom', 7)
    k.turned(-20)                                                             # as the staff's own fit stands it
    k.far()


def lock(k, z, y, s, x):
    """A flintlock on a gun's right side (-X), its pan at (z, y), `s` times a musket's."""
    def p(dx, dy, dz):
        return (-(x + dx * s), y + dy * s, z + dz * s)
    plate = [(-0.075, -0.004), (-0.05, -0.016), (0.03, -0.017), (0.055, -0.006), (0.055, 0.010), (0.02, 0.013), (-0.05, 0.010)]
    k.loft([[p(d, a, b) for b, a in plate] for d in (0.0, 0.006)], 'iron')
    k.sweep([p(0.011, -0.004, -0.028), p(0.013, 0.018, -0.040), p(0.013, 0.036, -0.032), p(0.013, 0.048, -0.018)],
            [.0085 * s, .0065 * s, .0060 * s, .0075 * s], 'iron', 6)          # the cock
    k.block([min(a, b) for a, b in zip(p(0.004, 0.042, -0.020), p(0.022, 0.058, 0.004))],
            [max(a, b) for a, b in zip(p(0.004, 0.042, -0.020), p(0.022, 0.058, 0.004))], 'dark', 0.0025 * s)     # its jaws
    k.spike(p(0.013, 0.050, 0.002), (0, -0.25, 1), 0.016 * s, 0.0065 * s, 'bone', 4)                              # the flint
    k.sweep([p(0.010, 0.012, 0.034), p(0.010, 0.030, 0.026), p(0.010, 0.050, 0.026)], [(.008 * s, .004 * s)] * 3, 'iron', 6)  # the frizzen
    k.block([min(a, b) for a, b in zip(p(0.0, 0.006, 0.0), p(0.018, 0.016, 0.034))],
            [max(a, b) for a, b in zip(p(0.0, 0.006, 0.0), p(0.018, 0.016, 0.034))], 'brass', 0.003 * s)          # the pan


def barrel(k, y, z0, z1, r0, r1, sides=10):
    """The breech thicker, a swell at the muzzle, the bore dark."""
    k.sweep([(0, y, z) for z in (z0, z0 + 0.10 * (z1 - z0), z1 - 0.012, z1 - 0.010, z1)], [r0, r0 * 0.93, r1, r1 * 1.18, r1 * 1.18], 'dark', sides,
            caps=(True, False))
    ring = lambda r, z: [(r * math.cos(2 * math.pi * (i + 0.5) / sides), y + r * math.sin(2 * math.pi * (i + 0.5) / sides), z) for i in range(sides)]
    k.loft([ring(r1 * 1.18, z1), ring(r1 * 0.62, z1), ring(r1 * 0.55, z1 - 0.03)], 'dark', caps=(False, True), v=(0.0, 0.3))


def guard(k, z, y, s):
    """The trigger and the brass bow round it, `y` the stock's belly."""
    k.sweep([(0, y + 0.004, z - 0.052 * s), (0, y - 0.020 * s, z - 0.040 * s), (0, y - 0.029 * s, z - 0.010 * s), (0, y - 0.027 * s, z + 0.020 * s),
             (0, y - 0.012 * s, z + 0.040 * s), (0, y + 0.004, z + 0.052 * s)], [(.0055 * s, .0022 * s)] * 6, 'brass', 6)
    k.sweep([(0, y + 0.004, z + 0.004 * s), (0, y - 0.010 * s, z), (0, y - 0.021 * s, z + 0.005 * s)], [(.003 * s, .003 * s)] * 3, 'iron', 5)


def musket(k):
    """A flintlock musket: the wrist in the fist, the lock before it, three brass bands."""
    stock = [(-0.375, -0.062, .021, .060), (-0.34, -0.058, .0225, .062), (-0.26, -0.040, .0225, .050), (-0.17, -0.018, .020, .034),
             (-0.09, -0.004, .0165, .0225), (0.0, 0.004, .0165, .0205), (0.05, 0.010, .021, .023), (0.15, 0.012, .021, .021),
             (0.22, 0.015, .0175, .017), (0.60, 0.018, .0155, .0145), (0.93, 0.020, .014, .0125)]
    k.sweep([(0, y, z) for z, y, _, _ in stock], [(w, h) for _, _, w, h in stock], 'wood', 10, 0.35)
    k.sweep([(0, -0.0625, -0.387), (0, -0.0622, -0.372)], [(.0205, .061), (.0225, .063)], 'brass', 10, 0.35)      # the butt plate
    barrel(k, 0.036, 0.055, 1.06, 0.0155, 0.0115)
    k.sweep([(0, 0.030, 0.0), (0, 0.040, 0.03), (0, 0.040, 0.06)], [(.006, .004), (.010, .008), (.012, .012)], 'dark', 6)  # the tang
    for z in (0.32, 0.60, 0.88):
        k.sweep([(0, 0.0265, z), (0, 0.0265, z + 0.022)], [(.0185, .0235)] * 2, 'brass', 10, 0.35)
    k.sweep([(0, 0.0195, 0.925), (0, 0.021, 0.952)], [(.0152, .0138), (.0125, .011)], 'brass', 10, 0.35)          # the nose
    k.sweep([(0, -0.001, 0.20), (0, 0.004, 1.03)], [.0042, .0036], 'iron', 6)                                     # the ramrod
    k.block((-0.0022, 0.046, 1.005), (0.0022, 0.057, 1.022), 'brass', 0.0008)                                      # the sight
    lock(k, 0.085, 0.020, 1.0, 0.0205)
    guard(k, 0.055, -0.013, 1.1)
    side = [(0.03, 0.004), (0.07, 0.000), (0.135, 0.006), (0.135, 0.018), (0.07, 0.022), (0.03, 0.014)]
    k.loft([[(x, a, b) for b, a in reversed(side)] for x in (0.0195, 0.0235)], 'brass')                           # the side plate
    for z in (0.048, 0.118):
        k.spike((0.0235, 0.011, z), (1, 0, 0), 0.003, 0.005, 'iron', 6)


def pistol(k):
    """A horseman's flintlock: the butt drops through the fist to a brass cap."""
    path = [(-0.112, -0.108, .0165, .019), (-0.100, -0.088, .0165, .0185), (-0.075, -0.052, .0155, .0175), (-0.045, -0.018, .0155, .0185),
            (-0.008, 0.004, .0165, .021), (0.045, 0.012, .0175, .019), (0.10, 0.015, .0155, .0155), (0.262, 0.019, .0130, .0125)]
    k.sweep([(0, y, z) for z, y, _, _ in path], [(w, h) for _, _, w, h in path], 'wood', 10, 0.25)
    k.sweep([(0, -0.129, -0.121), (0, -0.122, -0.118), (0, -0.104, -0.1095)], [(.010, .011), (.0195, .0225), (.018, .0205)], 'brass', 10)
    barrel(k, 0.034, 0.010, 0.31, 0.0145, 0.0105)
    k.sweep([(0, 0.020, -0.035), (0, 0.034, -0.012), (0, 0.036, 0.015)], [(.005, .004), (.009, .008), (.011, .011)], 'dark', 6)
    k.sweep([(0, 0.0245, 0.228), (0, 0.0245, 0.246)], [(.0165, .0215)] * 2, 'brass', 10, 0.35)
    k.sweep([(0, 0.0015, 0.09), (0, 0.0055, 0.292)], [.0036, .0032], 'iron', 6)
    k.block((-0.002, 0.043, 0.283), (0.002, 0.051, 0.293), 'brass', 0.0007)
    lock(k, 0.034, 0.018, 0.72, 0.0168)
    guard(k, 0.012, -0.013, 0.95)


def focus(k):
    """The caster's focus: a closed book for one hand, in walnut boards with a leather spine,
    brass at the corners and a brass clasp. Its axes are the book's it replaced (the pack's
    spellbook, three times the size and pink): X through the covers, Y up the spine, Z from
    the spine to the fore-edge, the middle at the origin; the row's `fit` stands it in a hand."""
    t, h, w = 0.032, 0.13, 0.10
    k.block((-t + 0.007, -h + 0.008, -w + 0.006), (t - 0.007, h - 0.008, w - 0.008), 'pale', 0.002, along=1)   # the leaves
    for x0, x1 in ((-t, -t + 0.008), (t - 0.008, t)):                                                          # the boards
        k.block((x0, -h, -w + 0.004), (x1, h, w), 'wood', 0.003, along=1)
    k.block((-t - 0.003, -h - 0.002, -w - 0.006), (t + 0.003, h + 0.002, -w + 0.014), 'leather', 0.005, along=1)  # the spine
    for y0, y1 in ((-h - 0.003, -h + 0.034), (h - 0.034, h + 0.003)):                                          # the corners
        k.block((-t - 0.003, y0, w - 0.034), (t + 0.003, y1, w + 0.003), 'brass', 0.004, along=0)
    k.block((-t - 0.004, -0.016, w - 0.040), (t + 0.004, 0.016, w + 0.005), 'brass', 0.004, along=0)             # the clasp
    for x0, x1 in ((-t - 0.005, -t), (t, t + 0.005)):                                                          # a boss on each board
        k.block((x0, -0.028, -0.028), (x1, 0.028, 0.028), 'brass', 0.006, along=0)
    k.far()


PROPS = {f.__name__: f for f in (hammer, maul, practice_sword, thorn_staff, musket, pistol, focus)}


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in PROPS:
        sys.exit(__doc__)
    k = Prop()
    PROPS[sys.argv[1]](k)
    data = k.glb(sys.argv[1])
    with open(sys.argv[2], 'wb') as f:
        f.write(data)
    lo, hi = np.min(k.pos, axis=0), np.max(k.pos, axis=0)
    print(f'{sys.argv[1]}: {k.triangles} triangles, {len(k.pos)} vertices, {len(data)} bytes, bounds {lo} {hi}')


if __name__ == '__main__':
    main()
