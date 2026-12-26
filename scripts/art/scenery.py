#!/usr/bin/env python3
"""The scenery pipeline (docs/CONTENT.md 14): every model of the world's scenery, from the
CC0 kits of scripts/art/sources.toml to the files the game reads.

    scripts/art/scenery.py [KEY ...]      every model, or the ones named
    scripts/art/scenery.py --list         the recipes
    scripts/art/scenery.py --row KEY      a row for a new model, to paste into the table

For each model: Blender (scripts/art/blender.sh: 3.3.1 in Docker, by digest) joins the kit parts
of its recipe below, decimates to the triangle budget, stands the model on the origin, bakes
one atlas, and writes assets/scenery/src/<key>.glb (scripts/art/blender-scenery.py). Then
`gm-tools art build` ingests every .glb into assets/built/content/world/scenery/ and writes
the measured columns of assets/scenery/scenery.toml, and `gm-tools art check` proves the
table. The same sources and recipes give the same bytes: nothing here or in Blender's
script reads a clock or a random source.

Needs the kits in the cache (scripts/art/fetch-sources.sh; $GM_ART_CACHE), Docker (or
GM_BLENDER, as blender.sh says), and cargo (or GM_TOOLS=path/to/gm-tools).

Recipes are in Blender's axes: metres, +Z up, the front of a thing is -Y (the game's +X),
+X is the thing's left (the game's +Y). A kit file keeps the kit's size unless the recipe
scales it: the kits are in metres and a man-sized dummy in them is 1.86 m.
"""
import json
import math
import os
import shutil
import subprocess
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CACHE = os.environ.get('GM_ART_CACHE') or os.path.join(
    os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache'), 'gamengine', 'art')
WORK = os.environ.get('GM_ART_WORK') or os.path.join(ROOT, 'target', 'scenery')
OUT = os.path.join(ROOT, 'assets', 'scenery', 'src')
JOBS = int(os.environ.get('GM_ART_JOBS', '4'))

# The kits by the short names the recipes use: the source's key in sources.toml and where
# its .gltf files (with their textures beside them) are once unpacked.
KITS = {
    'fp': ('quaternius-fantasy-props', 'Exports/glTF'),
    'mv': ('quaternius-medieval-village', 'Medieval Village MegaKit[Standard]/glTF'),
    'sn': ('quaternius-stylized-nature', 'glTF'),
}

# Rectangles of the kits' sheets the made parts are textured from: x0, y0, x1, y1 as a
# picture is read (0 to 1, y down), and how many metres the rectangle's long and short
# sides stand for (a face smaller than that takes that much of it; a larger one is
# stretched over all of it).
WOOD = ('mv:T_WoodTrim_BaseColor.png', (0.0, 0.01, 1.0, 0.14), (3.0, 0.4))
WOOD_DARK = ('mv:T_WoodTrim_BaseColor.png', (0.0, 0.33, 1.0, 0.45), (3.0, 0.4))
PLANK = ('fp:T_Trim_Furniture_BaseColor.png', (0.0, 0.14, 1.0, 0.24), (3.0, 0.3))
IRON = ('fp:T_Trim_Metal_BaseColor.png', (0.02, 0.02, 0.6, 0.1), (2.0, 0.25))
STONE = ('mv:T_RockTrim_BaseColor.png', (0.0, 0.34, 1.0, 0.56), (3.0, 0.6))
ROPE = ('fp:T_Trim_Furniture_BaseColor.png', (0.0, 0.915, 1.0, 0.985), (1.2, 0.08))
CLOTH = ('fp:T_Trim_Cloth_BaseColor.png', (0.035, 0.05, 0.19, 0.47), (1.6, 0.6))
STRAW = ('fp:T_Trim_Props_BaseColor.png', (0.0, 0.005, 1.0, 0.055), (2.0, 0.2))
COAL = ('fp:T_Trim_Metal_BaseColor.png', (0.62, 0.74, 0.72, 0.84), (0.5, 0.5))
BARK = ('sn:Bark_NormalTree.png', (0.0, 0.0, 1.0, 0.5), (1.0, 0.5))


def _face_uv(a, b, sheet):
    """Corners (0,0) (1,0) (1,1) (0,1) of a face `a` by `b` metres into the sheet's
    rectangle: the face's long side along the rectangle's long side."""
    _, (x0, y0, x1, y1), (long_m, short_m) = sheet
    w, h = x1 - x0, y1 - y0
    wide = w >= h
    fa = min(1.0, max(a, b) / long_m)
    fb = min(1.0, min(a, b) / short_m)
    fu, fv = (fa, fb) if wide else (fb, fa)
    along_u = (a >= b) == wide
    out = []
    for s, t in ((0, 0), (1, 0), (1, 1), (0, 1)):
        p, q = (s, t) if along_u else (t, s)
        out.append((x0 + p * fu * w, y0 + q * fv * h))
    return out


def box(lo, hi, sheet, **kw):
    """An axis-aligned box of a sheet's material; `kw` places it (turn, move, tint)."""
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    v = [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0),
         (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]
    faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    dx, dy, dz = x1 - x0, y1 - y0, z1 - z0
    dims = [(dy, dx), (dx, dy), (dx, dz), (dy, dz), (dx, dz), (dy, dz)]
    return dict(verts=v, faces=faces, uvs=[_face_uv(a, b, sheet) for a, b in dims], tex=sheet[0], **kw)


def prism(points, z0, z1, sheet, **kw):
    """A convex outline in the XY plane (counter-clockwise, seen from above) raised from
    z0 to z1: a post of any section, a pointed board laid flat."""
    n = len(points)
    v = [(x, y, z0) for x, y in points] + [(x, y, z1) for x, y in points]
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))]
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    w, d = max(xs) - min(xs), max(ys) - min(ys)
    cap = _face_uv(w, d, sheet)
    (ax, ay), (bx, by), (cx, cy), (ex, ey) = cap

    def at(x, y):
        s, t = (x - min(xs)) / (w or 1.0), (y - min(ys)) / (d or 1.0)
        return (ax + s * (bx - ax) + t * (ex - ax), ay + s * (by - ay) + t * (ey - ay))
    uvs = [[at(*points[i]) for i in reversed(range(n))], [at(*p) for p in points]]
    for i in range(n):
        j = (i + 1) % n
        faces.append((i, j, n + j, n + i))
        side = math.hypot(points[j][0] - points[i][0], points[j][1] - points[i][1])
        uvs.append(_face_uv(side, z1 - z0, sheet))
    return dict(verts=v, faces=faces, uvs=uvs, tex=sheet[0], **kw)


def cylinder(r, z0, z1, sheet, n=8, at=(0.0, 0.0), r1=None, caps=True, **kw):
    """An upright n-gon post (r1: the radius at the top, for a taper; caps=False: open at
    both ends, a trunk whose foot is in the ground and whose top is inside its crown)."""
    r1 = r if r1 is None else r1
    ring = [(math.cos(2 * math.pi * i / n), math.sin(2 * math.pi * i / n)) for i in range(n)]
    v = [(at[0] + r * c, at[1] + r * s, z0) for c, s in ring] + [(at[0] + r1 * c, at[1] + r1 * s, z1) for c, s in ring]
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] if caps else []
    _, (x0, y0, x1, y1), _ = sheet
    cu, cv, rad = (x0 + x1) / 2, (y0 + y1) / 2, min(x1 - x0, y1 - y0) / 2
    disc = [(cu + rad * c, cv + rad * s) for c, s in ring]
    uvs = [list(reversed(disc)), disc] if caps else []
    side = 2 * r * math.sin(math.pi / n)
    for i in range(n):
        j = (i + 1) % n
        faces.append((i, j, n + j, n + i))
        uvs.append(_face_uv(side, z1 - z0, sheet))
    return dict(verts=v, faces=faces, uvs=uvs, tex=sheet[0], smooth=n >= 8, **kw)


def kit(name, **kw):
    return dict(file=name, **kw)


def panel(points, sheet, across=0, up=2, **kw):
    """A flat many-cornered face (a cloth's hang with its point) showing the sheet's
    rectangle: `across` and `up` are the axes of the face the picture is laid along."""
    _, (x0, y0, x1, y1), _ = sheet
    a = [p[across] for p in points]
    b = [p[up] for p in points]
    wa, wb = (max(a) - min(a)) or 1.0, (max(b) - min(b)) or 1.0
    uvs = [(x0 + (p[across] - min(a)) / wa * (x1 - x0), y1 - (p[up] - min(b)) / wb * (y1 - y0)) for p in points]
    return dict(verts=list(points), faces=[tuple(range(len(points)))], uvs=[uvs], tex=sheet[0], **kw)


# A white of a kit's sheet: the middle of a stripe of the fantasy kit's cloth sheet whose every
# texel is 255 255 255 (x 440 to 455, y 0 to 489 of its 2,048; the rectangle keeps clear of its
# edges by more than the bake's filter reaches), so that a made face bakes to its `tint` alone:
# one flat colour, as the blocked-out world is painted.
WHITE = ('fp:T_Trim_Cloth_BaseColor.png', (444 / 2048, 200 / 2048, 452 / 2048, 290 / 2048), (1.0, 1.0))


def flat(r, g, b):
    """The `tint` that bakes WHITE to the sRGB colour r g b (the bake multiplies in linear light)."""
    def linear(c):
        c /= 255.0
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return tuple(round(linear(c), 5) for c in (r, g, b))


def ring(r, z, n=8, at=(0.0, 0.0), turn=0.0, out=None):
    """n corners about `at` at the height z, the first `turn` degrees round from +X, each at
    the radius r times its `out` (a crown that is not round, so that turned copies differ)."""
    out = out or [1.0] * n
    return [(at[0] + r * k * math.cos(math.radians(turn + 360.0 * i / n)),
             at[1] + r * k * math.sin(math.radians(turn + 360.0 * i / n)), z) for i, k in enumerate(out)]


def hull(rings, sheet, apex=None, **kw):
    """A closed faceted solid through rings of n corners each, from the lowest up, every ring
    turned half a step from the one below so that the faces between are triangles: a flat face
    under the first ring, and over the last a flat face or, with `apex` (x, y, z), a point. One
    ring and an apex is a cone (a pine's tier); more rings are a crown. Every face has its own
    normal; the solid is closed, so that a renderer may cull its back faces."""
    n = len(rings[0])
    v = [p for r in rings for p in r] + ([tuple(apex)] if apex else [])
    faces = [tuple(reversed(range(n)))]
    for k in range(len(rings) - 1):
        lo, hi = k * n, (k + 1) * n
        for i in range(n):
            j = (i + 1) % n
            # The lower edge i..j with the upper corner i over it; the upper edge i..j with
            # the lower corner j under it.
            faces += [(lo + i, lo + j, hi + i), (lo + j, hi + j, hi + i)]
    top = (len(rings) - 1) * n
    if apex:
        faces += [(top + i, top + (i + 1) % n, len(v) - 1) for i in range(n)]
    else:
        faces.append(tuple(range(top, top + n)))

    def uv(face):
        pts = [v[i] for i in face]
        if len(pts) == 3:
            a, b, c = pts
            mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2)
            q = _face_uv(math.dist(a, b), math.dist(mid, c), sheet)
            return [q[0], q[1], ((q[2][0] + q[3][0]) / 2, (q[2][1] + q[3][1]) / 2)]
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        w, d = (max(xs) - min(xs)) or 1.0, (max(ys) - min(ys)) or 1.0
        (ax, ay), (bx, by), _, (ex, ey) = _face_uv(w, d, sheet)
        return [(ax + (x - min(xs)) / w * (bx - ax) + (y - min(ys)) / d * (ex - ax),
                 ay + (x - min(xs)) / w * (by - ay) + (y - min(ys)) / d * (ey - ay)) for x, y, _ in pts]
    return dict(verts=v, faces=faces, uvs=[uv(f) for f in faces], tex=sheet[0], **kw)


IRON_DARK = (0.34, 0.35, 0.40)


def portcullis(chained):
    """One bay of a portcullis, 2 m wide and 5 m high: four square bars with points, flat
    bars across every half metre. Bays stand side by side at 64 units; raised, a bay is
    put higher. Chained: two chains corner to corner and a lock where they cross."""
    parts = []
    for i in range(4):
        x = -0.75 + 0.5 * i
        parts.append(box((x - 0.035, -0.035, 0.22), (x + 0.035, 0.035, 5.0), IRON, tint=IRON_DARK))
        parts.append(cylinder(0.006, 0.0, 0.22, IRON, n=4, at=(x, 0.0), r1=0.05, tint=IRON_DARK))
    for k in range(1, 11):
        z = 0.5 * k
        parts.append(box((-1.0, -0.02, z - 0.045), (1.0, 0.02, z + 0.045), IRON, tint=IRON_DARK))
    if chained:
        # Links: small bars end to end along each diagonal, every other one turned on edge.
        (x0, z0), (x1, z1) = (-0.92, 0.75), (0.92, 2.75)
        for sx in (1, -1):
            n = 26
            angle = math.degrees(math.atan2(z1 - z0, (x1 - x0) * sx))
            for i in range(n):
                t = (i + 0.5) / n
                thin = (0.022, 0.045) if i % 2 else (0.045, 0.022)
                parts.append(box((-0.06, -thin[0], -thin[1]), (0.06, thin[0], thin[1]), IRON,
                                 tint=(0.5, 0.5, 0.54), turn=(0, -angle, 0),
                                 move=(sx * (x0 + (x1 - x0) * t), -0.075, z0 + (z1 - z0) * t)))
        parts.append(box((-0.19, -0.17, 1.50), (0.19, -0.07, 1.88), IRON, tint=(0.66, 0.52, 0.24)))
        parts.append(box((-0.13, -0.14, 1.88), (-0.08, -0.09, 2.06), IRON, tint=(0.5, 0.5, 0.54)))
        parts.append(box((0.08, -0.14, 1.88), (0.13, -0.09, 2.06), IRON, tint=(0.5, 0.5, 0.54)))
        parts.append(box((-0.13, -0.14, 2.01), (0.13, -0.09, 2.06), IRON, tint=(0.5, 0.5, 0.54)))
    return parts


def signpost():
    """A post with four pointed arms, one to each side: the square's, and the road's."""
    parts = [box((-0.07, -0.07, 0.0), (0.07, 0.07, 2.75), WOOD_DARK),
             cylinder(0.11, 2.75, 2.83, WOOD_DARK, n=4, r1=0.02, turn=(0, 0, 45))]
    outline = [(0.0, -0.13), (0.78, -0.13), (0.98, 0.0), (0.78, 0.13), (0.0, 0.13)]
    for k, height in enumerate((2.42, 2.12, 2.27, 1.97)):
        # The board stands on edge, its point away from the post, a hand off the post's face.
        a = math.radians(90 * k)
        parts.append(prism(outline, -0.025, 0.025, WOOD, turn=(90, 0, 90 * k),
                           move=(0.10 * math.cos(a), 0.10 * math.sin(a), height)))
    return parts


def sign_arm():
    """One pointed board on edge, reaching along the model's +X from a post at the origin:
    a town's signpost is a `sign_post` and one of these a place it names, each turned the
    way its place lies (the board is 40 units by 10, the size the words are drawn at)."""
    outline = [(0.0, -0.15), (1.03, -0.15), (1.25, 0.0), (1.03, 0.15), (0.0, 0.15)]
    # (Blender's -Y is the model's +X.)
    return [prism(outline, -0.025, 0.025, WOOD, turn=(90, 0, -90), move=(0.0, -0.07, 0.15))]


def rack_long():
    """The Yard's long rack: a beam on the ground, three posts and two rails 180 units
    long, and what a newcomer may try leaning on them: blades, axes and staves."""
    half = 2.8125
    parts = [box((-half, -0.125, 0.0), (half, 0.125, 0.375), WOOD_DARK)]
    for x in (-half, -0.125, half - 0.25):
        parts.append(box((x, -0.125, 0.375), (x + 0.25, 0.125, 2.625), WOOD_DARK))
    for z in (1.125, 2.0):
        parts.append(box((-half, -0.03, z), (half, 0.09, z + 0.19), WOOD))
    bays = [-2.35, -1.95, -1.55, -1.15, -0.75, -0.35, 0.35, 0.75, 1.15, 1.55, 1.95, 2.35]
    for i, x in enumerate(bays):
        if i % 3 == 0:
            parts.append(kit('fp:Sword_Bronze', turn=(163, 0, 0), move=(x, -0.13, 1.42)))
        elif i % 3 == 1:
            parts.append(cylinder(0.045, 0.375, 2.72, WOOD, n=6, at=(x, -0.17), r1=0.035))
        else:
            parts.append(kit('fp:Axe_Bronze', scale=1.3, turn=(-17, 0, 0), move=(x, -0.3, 0.9)))
    return parts


def campfire():
    """A ring of stones, a bed of ash and five logs leaning together. The fire is the
    map's (`gm_flame`)."""
    parts = [cylinder(0.5, 0.0, 0.025, COAL, n=10, tint=(0.35, 0.32, 0.3))]
    stones = ('sn:Pebble_Square_1', 'sn:Pebble_Round_3', 'sn:Pebble_Square_1', 'sn:Pebble_Round_1')
    for i in range(9):
        a = 2 * math.pi * i / 9
        parts.append(kit(stones[i % 4], centre=True, scale=(0.62, 0.62, 1.9), turn=(0, 0, 40 * i + 15),
                         move=(0.6 * math.cos(a), 0.6 * math.sin(a), 0.0)))
    for i in range(5):
        a = math.radians(72 * i + 10)
        # Leaning 32 degrees towards the middle from a foot 0.34 m out.
        parts.append(cylinder(0.065, 0.0, 0.72, BARK, n=7, turn=(32, 0, math.degrees(a)),
                              move=(-0.34 * math.sin(a), 0.34 * math.cos(a), 0.06)))
    return parts


def rubble():
    """Fallen blocks at a pillar's foot, darker than the kit's pale brick: in the
    dungeon's light they stood out of floors that are darker stone than they."""
    spots = [(0.0, 0.0, 0.0, 15, 0), (0.44, 0.10, 0.0, 80, 0), (-0.40, 0.24, 0.0, -30, 0),
             (0.12, -0.42, 0.0, 50, 0), (-0.32, -0.30, 0.0, 110, 0), (0.22, 0.06, 0.26, -20, 8),
             (0.60, -0.38, 0.0, 10, 0), (-0.66, -0.10, 0.03, 70, 20), (-0.12, 0.52, 0.0, 140, 0)]
    return [kit('mv:Prop_Brick%d' % (1 + i % 4), centre=True, scale=1.3, turn=(tilt, 0, yaw), move=(x, y, z),
                tint=(0.6, 0.58, 0.56))
            for i, (x, y, z, yaw, tilt) in enumerate(spots)]


TRUNK, PINES, CANOPY = flat(92, 72, 56), flat(44, 68, 48), flat(60, 84, 44)


def bo_pine():
    """The blocked-out woods' pine: a six-sided trunk and three seven-sided tiers, 48
    triangles in two flat colours. At its true size (stored at half, below) it keeps inside
    the measures the woods' rules were drawn to: 512 units tall, the crown 96 out from the
    trunk, a trunk of 10, the lowest tier from 80 up. Three tiers read more as a conifer
    than two at the same triangles (rendered at 10, 100 and 600 m). Each tier's corners are
    pulled in unevenly and the upper two lean off the axis, so that turned copies differ."""
    tiers = [  # radius, base, apex (m); the base's centre, the apex's; turn; each corner out
        (3.0, 2.5, 9.2, (0.0, 0.0), (0.0, 0.0), 0.0, [1.0, 0.86, 0.95, 0.9, 1.0, 0.84, 0.93]),
        (2.35, 6.0, 12.6, (0.12, 0.05), (0.12, 0.05), 360 / 14, [0.92, 1.0, 0.85, 0.97, 0.88, 1.0, 0.9]),
        (1.65, 9.6, 16.0, (0.2, 0.08), (0.3, 0.12), 0.0, [1.0, 0.9, 0.95, 0.85, 1.0, 0.92, 0.88]),
    ]
    parts = [cylinder(10 / 32, 0.0, 3.0, WHITE, n=6, caps=False, tint=TRUNK)]
    for r, z0, z1, at, top, turn, out in tiers:
        parts.append(hull([ring(r, z0, 7, at, turn, out)], WHITE, apex=(top[0], top[1], z1), tint=PINES))
    return parts


def bo_tree():
    """The blocked-out broadleaf, at its true size (stored at half, below): an eight-sided
    trunk of 11 units, seen to 128, and an eight-sided faceted crown from 128 to 384 units,
    144 out at its widest: 62 triangles in two flat colours, the crown's rings uneven and its
    top off the axis."""
    crown = [ring(2.0, 4.0, 8),
             ring(4.5, 6.6, 8, turn=22.5, out=[1.0, 0.9, 0.97, 0.88, 1.0, 0.92, 0.95, 0.86]),
             ring(4.2, 9.5, 8, turn=45.0, out=[0.9, 1.0, 0.86, 0.96, 0.9, 1.0, 0.88, 0.94])]
    return [cylinder(11 / 32, 0.0, 4.25, WHITE, n=8, caps=False, tint=TRUNK),
            hull(crown, WHITE, apex=(0.35, -0.2, 12.0), tint=CANOPY)]


def recipes():
    """Every model: its parts, its triangle budget and atlas side, how it stands."""
    r = {}

    def model(key, parts, triangles=1500, texture=256, **kw):
        if isinstance(parts, (str, dict)):
            parts = [parts]
        parts = [kit(p) if isinstance(p, str) else p for p in parts]
        r[key] = dict(key=key, parts=parts, triangles=triangles, texture=texture, **kw)

    # The Yard.
    model('barrel', 'fp:Barrel')
    model('crate', kit('mv:Prop_Crate', scale=0.8))
    model('crate_big', kit('fp:Crate_Wooden', scale=1.25))
    model('weapon_stand', [
        'fp:WeaponStand',
        # Two swords point down and an axe head up, leaning on the top bar.
        kit('fp:Sword_Bronze', turn=(163, 0, 0), move=(-0.42, -0.10, 0.92)),
        kit('fp:Sword_Bronze', turn=(163, 0, 0), move=(-0.06, -0.10, 0.92)),
        kit('fp:Axe_Bronze', scale=1.3, turn=(-17, 0, 0), move=(0.40, -0.256, 0.50)),
    ], triangles=3000, texture=512, hero=True)
    model('tool_rack', [
        'fp:Peg_Rack',
        kit('fp:Pickaxe_Bronze', move=(-0.26, -0.10, -0.30)),
        kit('fp:Axe_Bronze', move=(0.32, -0.07, -0.20)),
    ], mount='wall')
    model('dummy', 'fp:Dummy')
    model('hay_target', [
        box((-0.65, -0.28, 0.0), (0.65, 0.28, 0.55), STRAW),
        box((-0.62, -0.26, 0.55), (0.62, 0.26, 1.1), STRAW),
        kit('fp:Shield_Wooden', scale=1.35, move=(0.0, -0.25, 0.62)),
    ])
    model('rack_long', rack_long(), origin=(0.0, 0.0, 0.0))
    model('bench', 'fp:Bench')
    # Post centres 2 m apart: lengths stand end to end at 64 units, sharing a post.
    model('fence', kit('mv:Prop_WoodenFence_Single', scale=(2.0 / 1.94, 1.0, 1.0)))
    model('banner_yard', kit('fp:Banner_1', turn=(0, 0, -90), hsv=(0.62, 0.95, 1.75), regrade_only=['MI_Banner']),
          mount='wall')
    # The square.
    model('well_roof', [
        box((-1.07, -0.07, 0.0), (-0.93, 0.07, 2.3), WOOD_DARK),
        box((0.93, -0.07, 0.0), (1.07, 0.07, 2.3), WOOD_DARK),
        cylinder(0.06, -1.0, 1.0, WOOD, n=8, turn=(0, 90, 0), move=(0.0, 0.0, 1.45)),
        cylinder(0.014, 0.96, 1.45, ROPE, n=5),
        kit('fp:Bucket_Wooden_1', move=(0.0, 0.0, 0.68)),
        kit('mv:Roof_RoundTile_2x1', centre=True, scale=(0.56, 1.36, 0.4), turn=(0, 0, 90), move=(0.0, 0.0, 2.16)),
    ], origin=(0.0, 0.0, 0.0), triangles=3000, texture=512, hero=True)
    model('signpost', signpost(), origin=(0.0, 0.0, 0.0))
    # A signpost of any number of arms, each its own way: the town's (LOOK.md 17).
    model('sign_post', [box((-0.09, -0.09, 0.0), (0.09, 0.09, 3.0), WOOD_DARK),
                        cylinder(0.14, 3.0, 3.1, WOOD_DARK, n=4, r1=0.02, turn=(0, 0, 45))],
          origin=(0.0, 0.0, 0.0))
    model('sign_arm', sign_arm(), origin=(0.0, 0.0, 0.0))
    model('cart', 'mv:Prop_Wagon', triangles=3000, texture=512, hero=True)
    model('lantern_post', [
        box((-0.07, -0.07, 0.0), (0.07, 0.07, 3.16), WOOD_DARK),
        box((-0.17, -0.17, 0.0), (0.17, 0.17, 0.32), STONE),
        kit('fp:Lantern_Wall', move=(0.0, -0.07, 1.72)),
    ], origin=(0.0, 0.0, 0.0))
    model('bucket', 'fp:Bucket_Wooden_1')
    # The smithy.
    model('anvil', 'fp:Anvil')
    model('anvil_log', 'fp:Anvil_Log')
    model('workbench', 'fp:Workbench')
    model('chimney', 'mv:Prop_Chimney')
    # The market.
    model('stall', 'fp:Stall_Empty', triangles=3000, texture=512, hero=True)
    model('stall_cart', 'fp:Stall_Cart_Empty', triangles=3000, texture=512, hero=True)
    model('sack', 'fp:Bag')
    model('apple_crate', kit('fp:FarmCrate_Apple', scale=1.3))
    model('table', 'fp:Table_Large')
    # Gates and walls.
    model('portcullis', portcullis(False))
    model('portcullis_chained', portcullis(True))
    model('torch', 'fp:Torch_Metal', mount='wall')
    model('lantern', 'fp:Lantern_Wall', mount='wall')
    model('brazier', [
        prism([(0.46 * math.cos(math.radians(45 * i + 22.5)), 0.46 * math.sin(math.radians(45 * i + 22.5)))
               for i in range(8)], 0.0, 0.34, STONE),
        kit('fp:Cauldron', scale=0.9, move=(0.0, 0.0, 0.34)),
        cylinder(0.36, 0.86, 0.9, COAL, n=10, tint=(0.3, 0.26, 0.25)),
    ])
    model('banner_red', kit('fp:Banner_1', turn=(0, 0, -90)), mount='wall')
    model('banner_blue', kit('fp:Banner_2', turn=(0, 0, -90)), mount='wall')
    model('sign_hanging', [
        kit('fp:Banner_1', drop=['MI_Banner'], turn=(0, 0, -90)),
        # A board on two iron straps under the arm, edge on to the wall.
        box((0.56, -0.025, -0.32), (1.46, 0.025, 0.30), PLANK, turn=(0, 0, -90)),
        box((0.70, -0.012, 0.30), (0.74, 0.012, 0.50), IRON, tint=IRON_DARK, turn=(0, 0, -90)),
        box((1.28, -0.012, 0.30), (1.32, 0.012, 0.50), IRON, tint=IRON_DARK, turn=(0, 0, -90)),
    ], mount='wall')
    model('door', 'mv:Door_4_Round', mount='wall')
    model('fence_iron', 'mv:Prop_MetalFence_Simple')
    # Trees, a bush, a rock.
    leaf = {'Leaves_Pine': (0.5, 0.0, 1.0, 1.0)}
    model('pine_a', kit('sn:Pine_5', scale=0.9), cutout=True, shared=leaf, rest=(0.0, 0.0, 0.5, 1.0), foot=(0.0, 0.0))
    model('pine_b', 'sn:Pine_1', cutout=True, shared=leaf, rest=(0.0, 0.0, 0.5, 1.0), foot=(0.0, 0.0))
    # A dead tree is thin limbs: at 1,500 triangles they were shards from close by (seen in
    # the town, 2026-12-24), so it has a hero's 3,000; its bark a notch lighter and warmer
    # than the kit's charcoal, which read as burnt.
    model('tree_bare', kit('sn:DeadTree_1', scale=0.8, tint=(1.6, 1.42, 1.25)), foot=(0.0, 0.0),
          triangles=3000, hero=True, ao=0.45, fill='near')
    model('bush', kit('sn:Bush_Common', hsv=(0.83, 0.75, 0.62)), cutout=True,
          shared={'Leaves_TwistedTree': (0.0, 0.0, 1.0, 1.0)})
    model('rock_a', kit('sn:Rock_Medium_1', scale=0.5))
    # The dungeon.
    model('bedroll', kit('fp:Bed_Twin1', keep=['MI_Trim_Cloth'], centre=True, scale=(0.65, 0.85, 0.5),
                         hsv=(0.08, 0.85, 0.8), tint=(0.92, 0.82, 0.66)))
    model('campfire_logs', campfire(), origin=(0.0, 0.0, 0.0))
    red = (0.5, 0.07, 0.07)
    model('altar_cloth', [
        # Over a block 2 m wide and 1 m deep, the origin the middle of its top: across the
        # top, down the front to a point, a hand down the back.
        panel([(-0.45, -0.5, 0.012), (0.45, -0.5, 0.012), (0.45, 0.5, 0.012), (-0.45, 0.5, 0.012)], CLOTH, 0, 1, tint=red),
        panel([(-0.45, -0.512, 0.012), (-0.45, -0.512, -0.5), (0.0, -0.512, -0.72), (0.45, -0.512, -0.5),
               (0.45, -0.512, 0.012)], CLOTH, 0, 2, tint=red),
        panel([(0.45, 0.512, 0.012), (0.45, 0.512, -0.3), (-0.45, 0.512, -0.3), (-0.45, 0.512, 0.012)], CLOTH, 0, 2, tint=red),
        kit('fp:Chalice', scale=1.6, move=(0.0, 0.0, 0.012)),
        kit('fp:Candle_1', scale=2.2, move=(-0.33, -0.3, 0.012)),
        kit('fp:Candle_1', scale=2.2, turn=(0, 0, 90), move=(0.33, -0.3, 0.012)),
        kit('fp:Candle_1', scale=2.6, turn=(0, 0, 180), move=(-0.33, 0.3, 0.012)),
        kit('fp:Candle_1', scale=2.6, turn=(0, 0, 270), move=(0.33, 0.3, 0.012)),
    ], mount='drape', origin=(0.0, 0.0, 0.0), ground=False)
    model('shrine_bowl', kit('fp:Pot_1', scale=1.3))
    model('table_tipped', kit('fp:Table_Large', turn=(90, 0, 0)))
    model('rubble', rubble())
    # The blocked-out zones' trees, placed by rule in their thousands: opaque, a few dozen
    # faceted triangles in two flat colours on the smallest atlas the format holds, no
    # occlusion baked into it (the colours stay the palette's), closed and one-sided so that
    # a renderer culls their backs. Their islands lie far apart in the atlas: at the usual
    # margin (0.012 of the side, under a texel at 64) a crown's edge read the trunk's brown
    # and the trunk the crown's green. Made in metres at their true size and stored at
    # half of it: a model reaches at most 256 units from its origin (gm-model's MAX_EXTENT),
    # so a map stands them at twice its rule's scale.
    blocked = dict(origin=(0.0, 0.0, 0.0), texture=64, ao=0.0, fill='near', two_sided=False, scale=0.5,
                   island_margin=0.16)
    model('bo_pine', bo_pine(), **blocked)
    model('bo_tree', bo_tree(), **blocked)
    valley_growth(model)
    valley_things(model)
    # A far crown is made from its tree's .glb: its sources are the tree's, and it needs to
    # know which of the tree's atlas is leaves.
    for m in r.values():
        if m.get('crown'):
            tree = r[m['crown']['tree']]
            m['crown']['rects'] = sorted(tree['shared'].values())
            m['sources'] = sources_of(tree)
    return r


# The valley's trees (docs/CONTENT.md 14.6d). Each is made at its size at scale 1 and stored
# at half of it, as the blocked-out trees are (a model reaches at most 256 units from its
# origin), so a map stands it at twice its rule's scale; its far crown is in the same space.
# Leaves keep the kit's cards (cutouts, the picture in the atlas's right half, the bark in
# the left); a tree whose cards do not fit its class keeps a share of them (`cards`), every
# so many by the file's order. Leaves are graded towards the land's `leaves` tile (55 85 36
# at its mean), each kind a notch its own way; bark of the common trees as the `bark` tile
# grades it, so that a trunk and a log agree.
LEAF_RECT, BARK_RECT = (0.5, 0.0, 1.0, 1.0), (0.0, 0.0, 0.5, 1.0)
# The `bark` tile's grade (0.92 0.96 1.0, x0.86, saturation 0.72 on the picture's sRGB), as a
# multiply in linear light and a saturation.
BARK_TINT, BARK_HSV = (0.597, 0.656, 0.718), (0.5, 0.72, 1.0)


def tree(file, leaves, bark, leaf_hsv, bark_tint=BARK_TINT, bark_hsv=BARK_HSV, leaf_tint=None):
    """A kit tree as two parts, its bark and its leaves, each graded its own way."""
    return [kit(file, keep=[bark], tint=bark_tint, hsv=bark_hsv),
            kit(file, keep=[leaves], hsv=leaf_hsv, **({'tint': leaf_tint} if leaf_tint else {}))]


# A conifer's far crown (2026-12-25, W14): made, not hulled from the leaf points as the broad
# trees' are, because a hull of directions from the needles' middle rounds a cone into a pear
# and four lumps stack into blobs (W12b: bulkier than a slim tiered pine, round from 300 m).
# Three stacked seven-sided cones on a six-sided trunk, as the blocked-out pine is (which read
# as a conifer at 10, 100 and 600 m, W7), fitted to the pine's needles as its own .glb holds
# them in its stored space: each tier's foot at a height of the needles' profile, its radius
# the 90th percentile of their distance from the trunk's line there, its middle theirs; painted
# flat in the needles' colour with no occlusion, opaque and one-sided: 56 triangles. Tiers:
# (foot, radius, top, x, y) in metres, Blender's axes; `size` draws the radii in or out and
# `gain` the paint's light, set as the broad crowns' are (LOOK.md 16.8).
PINE_CROWNS = {
    'pine_a': dict(tiers=[(1.8, 2.4, 4.6, -0.1, 0.5), (3.6, 2.15, 6.4, 0.1, 0.85), (5.4, 1.85, 7.9, 0.35, 1.05)],
                   trunk=0.2, needles=(58, 87, 15), bark=(98, 66, 50), size=0.956, gain=0.951),
    'pine_b': dict(tiers=[(2.5, 2.1, 5.0, -0.2, 0.3), (4.0, 1.6, 6.4, 0.0, 0.35), (5.4, 1.2, 7.35, 0.0, 0.3)],
                   trunk=0.13, needles=(55, 88, 12), bark=(108, 72, 56), size=1.083, gain=0.915),
    'pine_c': dict(tiers=[(2.0, 1.85, 4.6, -0.2, 0.25), (3.6, 1.45, 6.0, 0.0, 0.35), (5.2, 1.1, 7.2, 0.0, 0.3)],
                   trunk=0.14, needles=(45, 69, 13), bark=(92, 72, 66), size=1.0, gain=1.0),
}
CONE_OUTS = ([1.0, 0.88, 0.96, 0.9, 1.0, 0.85, 0.94], [0.93, 1.0, 0.87, 0.97, 0.9, 1.0, 0.9],
             [1.0, 0.9, 0.95, 0.86, 1.0, 0.92, 0.9])
CONE_MODEL = dict(texture=64, origin=(0.0, 0.0, 0.0), ao=0.0, fill='near', two_sided=False, island_margin=0.16)


def conifer_crown(tiers, trunk, needles, bark, size, gain):
    green = tuple(c * gain for c in flat(*needles))
    # The trunk leans from the foot to the lowest tier's middle, its ends level (none dips
    # under the ground).
    parts = [hull([ring(trunk, 0.0, 6), ring(trunk * 0.7, tiers[0][0] + 0.3, 6, at=(tiers[0][3], tiers[0][4]))], WHITE,
                  tint=tuple(c * gain for c in flat(*bark)))]
    for k, (foot, radius, top, x, y) in enumerate(tiers):
        parts.append(hull([ring(radius * size, foot, 7, at=(x, y), turn=360 / 14 * (k % 2), out=CONE_OUTS[k])], WHITE,
                          apex=(x, y, top), tint=green))
    return parts


def valley_growth(model):
    """The valley's seven trees, their far crowns, a flowering bush and a fern."""
    def grown(key, parts, leaves, scale, crown, cards=None, **kw):
        model(key, parts, cutout=True, shared={leaves: LEAF_RECT}, rest=BARK_RECT, foot=(0.0, 0.0),
              fill='near', scale=scale, **({'cards': cards} if cards is not None else {}), **kw)
        # The far crown: four lumps of the tree's own leaves, each a closed hull of 16
        # triangles, with sky between them as the tree has, over a trunk of eight, painted
        # from the tree (CONTENT.md 14.6d). `crown` is the lumps' size and the paint's light,
        # set by what captures of tree and crown at the change measured: the same pixels
        # covered and the same light, front-lit and back-lit, at seven of the tree's heights
        # (LOOK.md 16.8), since the mips keep the leaves' share (2026-12-25).
        if isinstance(crown, dict):
            # A conifer's: made (above).
            model(key + '_crown', conifer_crown(**crown), **CONE_MODEL)
            return
        size, gain = crown
        model(key + '_crown', [], crown=dict(tree=key, lumps=4, rings=2, n=4, cone=0.86, percentile=95, trunk=4,
                                             size=size, gain=gain),
              texture=64, origin=(0.0, 0.0, 0.0), ao=0.0, two_sided=False, island_margin=0.08)
    # The broad trees' bark is welded before it is collapsed (2026-12-26, G2): the kit's bark
    # is split at every hard edge (TwistedTree_1: 12,768 of its 17,202 edges open, 286
    # welded), so a collapse to a quarter of it shrank each face alone and a trunk seen close
    # was a tangle of dark shards (the land's views V05, V31, V32). The pine keeps nine tenths
    # of its bark and was whole; it is left as it was.
    broad = dict(weld=True)
    # The oaks: the kit's big twisted trees (16 to 17 m), their autumn red turned to a deep
    # summer green, half their cards (they fit no class with all), a hero's 3,000 triangles.
    # Scale 1 is 0.9 of the kit's: 15 m and 14.5 m.
    tw = ('Leaves_TwistedTree', 'Bark_TwistedTree')
    grown('oak', tree('sn:TwistedTree_1', *tw, (0.786, 0.83, 0.236), bark_tint=None, bark_hsv=None),
          tw[0], 0.45, (0.926, 0.788), cards=0.5, triangles=3000, texture=512, hero=True, **broad)
    grown('oak_b', tree('sn:TwistedTree_3', *tw, (0.775, 0.83, 0.264), bark_tint=None, bark_hsv=None),
          tw[0], 0.45, (1.045, 0.772), cards=0.5, triangles=3000, texture=512, hero=True, **broad)
    nt = ('Leaves_NormalTree', 'Bark_NormalTree')
    # The broadleaves among the oaks: 13 m and 11.5 m at scale 1 (1.4 and 1.5 of the kit's).
    grown('broadleaf', tree('sn:CommonTree_4', *nt, (0.535, 0.81, 0.46)), nt[0], 0.7, (0.982, 0.716), **broad)
    grown('broadleaf_b', tree('sn:CommonTree_2', *nt, (0.535, 0.83, 0.42)), nt[0], 0.75, (1.005, 0.816), cards=0.4,
          **broad)
    # The orchard's and the garden's fruit tree: 4.6 m at scale 1 (0.65 of the kit's).
    grown('orchard_tree', tree('sn:CommonTree_5', *nt, (0.524, 0.84, 0.62)), nt[0], 0.325, (1.014, 0.793), cards=0.6,
          **broad)
    # The stream's alder, paler and greyer than the woods so that the stream's line reads
    # from afar: 11.3 m at scale 1.
    grown('alder', tree('sn:CommonTree_3', *nt, (0.513, 0.69, 0.85)), nt[0], 0.6, (1.02, 0.722), cards=0.5, **broad)
    # The slopes' third pine (with pine_a and pine_b, whose needles it keeps): 14.3 m, a
    # hero for its bark.
    grown('pine_c', tree('sn:Pine_4', 'Leaves_Pine', 'Bark_NormalTree', (0.5, 1.0, 1.0)), 'Leaves_Pine', 0.7,
          PINE_CROWNS['pine_c'], triangles=3000, texture=512, hero=True)
    # The wood's edge and the gardens: the kit's flowering bush as it is (1,368 triangles,
    # its flowers its own), at its own size; the wood's floor: the fern, `detail`.
    model('bush_flowers', [kit('sn:Bush_Common_Flowers', hsv=(0.535, 0.81, 0.46), regrade_only=['Leaves_NormalTree'])],
          cutout=True, shared={'Leaves_NormalTree': LEAF_RECT}, rest=BARK_RECT, fill='near')
    model('fern', kit('sn:Fern_1', hsv=(0.553, 0.97, 0.56)), cutout=True, shared={'Leaves': (0.0, 0.0, 1.0, 1.0)},
          fill='near')


# The valley's things (docs/CONTENT.md 14.6e): what its landmarks need to be read as what they
# are, made of the kits' own sheets as the town's things are. More rectangles of the sheets:
# the village kit's coursed stone (five courses) and its rough stone, its round tiles.
ASHLAR = ('mv:T_RockTrim_BaseColor.png', (0.0, 0.6, 1.0, 0.98), (3.75, 1.5))
ROUGH = ('mv:T_RockTrim_BaseColor.png', (0.0, 0.0, 1.0, 0.29), (3.0, 0.9))
TILES = ('mv:T_RoundTiles_BaseColor.png', (0.0, 0.0, 1.0, 1.0), (1.5, 1.5))
CANVAS = (0.82, 0.74, 0.6)
LOG = dict(tint=(0.597, 0.656, 0.718), hsv=(0.5, 0.72, 1.0))
HAY = (1.0, 0.86, 0.62)


def beam(a, b, w, sheet, d=None, **kw):
    """A square beam `w` across (or `w` by `d`) from the point a to the point b."""
    d = w if d is None else d
    v = [b[i] - a[i] for i in range(3)]
    length = math.sqrt(sum(c * c for c in v))
    tilt = math.degrees(math.acos(max(-1.0, min(1.0, v[2] / length))))
    yaw = math.degrees(math.atan2(v[1], v[0]))
    return box((-w / 2, -d / 2, 0.0), (w / 2, d / 2, length), sheet, turn=(0, tilt, yaw), move=tuple(a), **kw)


def rod(a, b, r, sheet, n=6, **kw):
    """A round pole of radius r from the point a to the point b."""
    v = [b[i] - a[i] for i in range(3)]
    length = math.sqrt(sum(c * c for c in v))
    tilt = math.degrees(math.acos(max(-1.0, min(1.0, v[2] / length))))
    yaw = math.degrees(math.atan2(v[1], v[0]))
    return cylinder(r, 0.0, length, sheet, n=n, turn=(0, tilt, yaw), move=tuple(a), **kw)


def oval(a, b, z, n=8, at=(0.0, 0.0), turn=0.0, out=None):
    """n corners of an ellipse a by b (half-axes along X and Y) at the height z."""
    out = out or [1.0] * n
    return [(at[0] + a * k * math.cos(math.radians(turn + 360.0 * i / n)),
             at[1] + b * k * math.sin(math.radians(turn + 360.0 * i / n)), z) for i, k in enumerate(out)]


def log_seat():
    """A seat by a fire: a log 1.8 m long and 0.44 m across lying along the model's Y, its
    ends cut, on two stones, so that its top is a seat's height (0.47 m: 15 units)."""
    r = 0.22
    return [cylinder(r, -0.9, 0.9, BARK, n=9, caps=False, turn=(0, 90, 0), move=(0.0, 0.0, r + 0.03), **LOG),
            cylinder(r * 0.94, -0.905, -0.895, WOOD, n=9, turn=(0, 90, 0), move=(0.0, 0.0, r + 0.03)),
            cylinder(r * 0.94, 0.895, 0.905, WOOD, n=9, turn=(0, 90, 0), move=(0.0, 0.0, r + 0.03)),
            kit('sn:Pebble_Square_2', centre=True, scale=(0.9, 1.2, 1.0), move=(-0.55, 0.0, 0.0)),
            kit('sn:Pebble_Round_2', centre=True, scale=(0.9, 1.1, 1.2), turn=(0, 0, 70), move=(0.6, 0.02, 0.0))]


def camp_tripod():
    """Three poles lashed together over the fire, a chain from where they meet and a pot on
    it, its bottom 0.75 m up: the fire is the map's, under it (`campfire_logs`)."""
    parts = []
    for i in range(3):
        a = math.radians(90 + 120 * i)
        parts.append(rod((1.0 * math.cos(a), 1.0 * math.sin(a), 0.0), (0.12 * math.cos(a), 0.12 * math.sin(a), 1.92),
                         0.035, BARK, n=5, **LOG))
    parts.append(cylinder(0.06, 1.62, 1.82, ROPE, n=6))
    parts.append(cylinder(0.012, 1.18, 1.75, IRON, n=4, tint=IRON_DARK))
    parts.append(kit('fp:Cauldron', scale=0.42, move=(0.0, 0.0, 0.75)))
    return parts


def shrine():
    """A wayside shrine, the rest place's sign: a pillar of coursed stone 0.8 m square on a
    step, a niche in its front with a bowl and a candle (the light's thing: the flame stands
    at the wick, below), a cornice, a small gabled roof of tiles 1.4 m square with its gable
    to the front, a stone knob on the front gable."""
    s = 0.4
    parts = [box((-0.52, -0.52, 0.0), (0.52, 0.52, 0.16), STONE),
             box((-s, -s, 0.16), (s, s, 1.2), ASHLAR),
             # The niche, 0.5 wide, 0.55 high and 0.3 deep, its floor at 1.2 m.
             box((-s, -s + 0.3, 1.2), (s, s, 1.75), ASHLAR),
             box((-s, -s, 1.2), (-0.25, -s + 0.3, 1.75), ASHLAR),
             box((0.25, -s, 1.2), (s, -s + 0.3, 1.75), ASHLAR),
             box((-0.3, -s - 0.06, 1.14), (0.3, -s + 0.3, 1.2), STONE),
             box((-s, -s, 1.75), (s, s, 2.3), ASHLAR),
             box((-0.47, -0.47, 2.3), (0.47, 0.47, 2.4), STONE)]
    # The roof: two slabs from a ridge along the model's X (Blender's Y) at 2.85 m to eaves
    # 0.7 m out at 2.4 m; a gable of stone under each end.
    pitch = math.degrees(math.atan2(0.45, 0.7))
    run = math.hypot(0.7, 0.45) + 0.04
    tile = dict(tint=(0.56, 0.6, 0.66), hsv=(0.5, 0.12, 0.85))
    parts.append(box((0.0, -0.72, 0.0), (run, 0.72, 0.05), TILES, turn=(0, pitch, 0), move=(0.0, 0.0, 2.85), **tile))
    parts.append(box((-run, -0.72, 0.0), (0.0, 0.72, 0.05), TILES, turn=(0, -pitch, 0), move=(0.0, 0.0, 2.85), **tile))
    for y in (-0.47, 0.47):
        parts.append(prism([(-0.47, 0.0), (0.47, 0.0), (0.47, 0.15), (0.0, 0.45), (-0.47, 0.15)], -0.03, 0.03, ASHLAR,
                           turn=(90, 0, 0), move=(0.0, y, 2.4)))
    parts.append(cylinder(0.07, 2.86, 3.02, STONE, n=6, r1=0.03, at=(0.0, -0.66)))
    parts.append(box((-0.03, -0.72, 2.84), (0.03, 0.72, 2.9), STONE))
    # In the niche: a bowl and a candle.
    parts.append(kit('fp:Pot_1', scale=0.42, move=(0.08, -0.22, 1.2)))
    parts.append(kit('fp:Candle_1', scale=1.5, move=(-0.13, -0.24, 1.2)))
    return parts


def mill_wheel():
    """The mill's wheel, 5 m across and 1.2 m wide (W4's): two rims of sixteen felloes,
    eight spokes a side, sixteen paddles between the rims, a hub and its axle. Its plane is
    the model's XZ (along the race), its axle the model's Y (Blender's X); still (E20)."""
    big, ring_t, half = 2.5, 0.2, 0.6
    parts = []
    n = 16
    chord = 2 * big * math.sin(math.pi / n) + 0.04
    for side in (-half + 0.05, half - 0.05):
        for k in range(n):
            a = 360.0 * (k + 0.5) / n
            parts.append(box((-0.05, -chord / 2, big - ring_t), (0.05, chord / 2, big), WOOD_DARK,
                             turn=(a, 0, 0), move=(side, 0.0, big)))
        for k in range(8):
            a = 360.0 * k / 8
            parts.append(box((-0.045, -0.06, 0.3), (0.045, 0.06, big - ring_t + 0.02), WOOD_DARK,
                             turn=(a, 0, 0), move=(side, 0.0, big)))
    for k in range(n):
        a = 360.0 * k / n
        parts.append(box((-half + 0.1, -0.03, big - 0.62), (half - 0.1, 0.03, big + 0.04), WOOD,
                         turn=(a, 0, 0), move=(0.0, 0.0, big)))
    parts.append(cylinder(0.34, -0.45, 0.45, WOOD_DARK, n=8, turn=(0, 90, 0), move=(0.0, 0.0, big)))
    parts.append(cylinder(0.11, -0.95, 0.95, IRON, n=8, turn=(0, 90, 0), move=(0.0, 0.0, big), tint=IRON_DARK))
    return parts


def sluice():
    """The head race's sluice at the weir: two posts and a beam over an opening of 1.4 m,
    a gate of planks raised a hand in the posts' grooves, its rod through the beam to a
    windlass on it."""
    w = 0.7
    parts = [box((-w - 0.24, -0.12, 0.0), (-w, 0.12, 2.1), WOOD_DARK),
             box((w, -0.12, 0.0), (w + 0.24, 0.12, 2.1), WOOD_DARK),
             box((-w - 0.4, -0.16, 2.1), (w + 0.4, 0.16, 2.34), WOOD_DARK)]
    for i in range(4):
        x0 = -w + 0.35 * i
        parts.append(box((x0, -0.05, 0.18), (x0 + 0.35, 0.05, 1.18), PLANK))
    parts.append(box((-w, -0.07, 1.0), (w, 0.07, 1.12), WOOD_DARK))
    parts.append(cylinder(0.03, 1.12, 2.62, IRON, n=5, tint=IRON_DARK))
    parts.append(cylinder(0.09, -0.3, 0.3, WOOD, n=8, turn=(0, 90, 0), move=(0.0, 0.0, 2.5)))
    for x in (-0.33, 0.33):
        parts.append(box((x - 0.04, -0.1, 2.34), (x + 0.04, 0.1, 2.6), WOOD_DARK))
    parts.append(box((0.3, -0.02, 2.48), (0.36, 0.02, 2.82), WOOD))
    return parts


def haystack():
    """A haystack 3.8 m across and 3.6 m high: a stack swelling from its foot, its top
    drawn in to a point round a pole, a few wisps uneven (the corners pulled in and out so
    that turned copies differ)."""
    rings = [ring(1.72, 0.0, 10, out=[1.0, 0.95, 1.0, 0.97, 1.02, 0.96, 1.0, 0.98, 0.95, 1.0]),
             ring(1.9, 0.75, 10, turn=18, out=[1.0, 0.97, 1.03, 0.96, 1.0, 1.02, 0.97, 1.0, 0.98, 1.01]),
             ring(1.86, 1.7, 10, out=[0.98, 1.0, 0.96, 1.02, 1.0, 0.97, 1.03, 0.98, 1.0, 0.97]),
             ring(1.45, 2.5, 10, turn=18, out=[1.0, 0.95, 1.0, 1.04, 0.97, 1.0, 0.96, 1.02, 1.0, 0.98]),
             ring(0.85, 3.1, 10, out=[1.0, 1.05, 0.95, 1.0, 1.02, 0.96, 1.0, 1.03, 0.97, 1.0])]
    return [hull(rings, STRAW, apex=(0.05, -0.04, 3.55), tint=HAY),
            cylinder(0.05, 3.3, 4.05, BARK, n=5, r1=0.03)]


def trough():
    """A farmyard's water trough of planks, 2 m long, 0.6 m wide and 0.55 m high, the water
    in it a hand under its rim."""
    p = []
    p.append(box((-1.0, -0.3, 0.06), (1.0, -0.24, 0.55), PLANK))
    p.append(box((-1.0, 0.24, 0.06), (1.0, 0.3, 0.55), PLANK))
    p.append(box((-1.0, -0.24, 0.06), (-0.93, 0.24, 0.55), PLANK))
    p.append(box((0.93, -0.24, 0.06), (1.0, 0.24, 0.55), PLANK))
    p.append(box((-0.93, -0.24, 0.06), (0.93, 0.24, 0.44), WHITE, tint=flat(46, 62, 66)))
    for x in (-0.75, 0.75):
        p.append(box((x - 0.07, -0.36, 0.0), (x + 0.07, 0.36, 0.08), WOOD_DARK))
    return p


def beehives():
    """Three straw skeps on a plank on two stones: the farm's bees."""
    p = [box((-0.95, -0.24, 0.36), (0.95, 0.24, 0.42), PLANK)]
    for x in (-0.7, 0.7):
        p.append(box((x - 0.14, -0.2, 0.0), (x + 0.14, 0.2, 0.36), ROUGH))
    for i, x in enumerate((-0.6, 0.0, 0.6)):
        rings = [ring(0.25, 0.42, 9, turn=10 * i), ring(0.26, 0.58, 9, turn=10 * i + 20), ring(0.21, 0.76, 9, turn=10 * i),
                 ring(0.12, 0.88, 9, turn=10 * i + 20)]
        rings = [[(px + x, py, pz) for px, py, pz in r] for r in rings]
        p.append(hull(rings, STRAW, apex=(x, 0.0, 0.93), tint=HAY))
        p.append(box((x - 0.05, -0.255, 0.42), (x + 0.05, -0.2, 0.48), WHITE, tint=flat(26, 20, 14)))
    return p


VINE_LEAF, VINE_STAKE, GRAPES = flat(62, 90, 38), flat(88, 70, 52), flat(66, 44, 74)


def vine_row():
    """Four metres of a vineyard's row on a terrace: three stakes and a wire, the vines'
    leaves over it as two uneven masses from 0.5 to 1.7 m, bunches under them. Opaque and
    one-sided in flat colours on a 64 atlas, as the blocked-out trees are: a terrace holds
    hundreds (the rule places them), so they cost what a bush's crown would."""
    p = [cylinder(0.045, 0.0, 1.75, WHITE, n=5, at=(x, 0.0), tint=VINE_STAKE) for x in (-1.95, 0.0, 1.95)]
    for k, x in enumerate((-0.98, 0.98)):
        o = [1.0, 0.9, 1.05, 0.92, 1.0, 0.95, 1.04, 0.9] if k else [0.94, 1.0, 0.9, 1.04, 0.92, 1.0, 0.95, 1.02]
        rings = [oval(0.8, 0.16, 0.5, at=(x, 0.0), out=o), oval(0.98, 0.34, 0.95, at=(x, 0.02), turn=22.5, out=o[::-1]),
                 oval(0.95, 0.3, 1.42, at=(x, -0.02), out=o), oval(0.6, 0.14, 1.72, at=(x, 0.0), turn=22.5)]
        p.append(hull(rings, WHITE, tint=VINE_LEAF))
        for g in (-0.45, 0.4):
            # A bunch hangs point down: a cone turned over (a turn keeps its faces outward).
            p.append(hull([ring(0.08, 0.0, 5)], WHITE, apex=(0.0, 0.0, 0.2), turn=(180, 0, 0),
                          move=(x + g, -0.3 + 0.04 * k, 0.72), tint=GRAPES))
    return p


def gate_leaf():
    """One leaf of a gate, 2 m wide and 4.5 m high: six planks on edge, three iron bands
    across its face (the model's +X), two ledges and a brace behind; it stands where the
    land's leaf stands, open or shut (W10 5.9: the monastery's gate; two side by side close
    a watch post's gate)."""
    p = []
    for i in range(6):
        x0 = -1.0 + i / 3.0
        p.append(box((x0, -0.06, 0.0), (x0 + 1 / 3.0, 0.06, 4.5), WOOD_DARK, tint=(0.82, 0.8, 0.78)))
    for z in (0.55, 2.2, 3.85):
        p.append(box((-1.0, -0.085, z), (1.0, -0.06, z + 0.13), IRON, tint=IRON_DARK))
    for z in (0.7, 3.65):
        p.append(box((-0.95, 0.06, z), (0.95, 0.12, z + 0.2), PLANK))
    p.append(beam((-0.85, 0.09, 0.85), (0.85, 0.09, 3.7), 0.16, PLANK, d=0.06))
    return p


def well_ring():
    """A well's kerb, eight-sided, 1.75 m across and 0.9 m high, of coursed stone under a
    coping, the water dark in it: it stands between the posts of `well_roof` (outer radius
    28 units)."""
    def course(r0, r1, z0, z1, sheet):
        out = []
        for k in range(8):
            a0, a1 = math.radians(45.0 * k), math.radians(45.0 * (k + 1))
            pts = [(r0 * math.cos(a0), r0 * math.sin(a0)), (r1 * math.cos(a0), r1 * math.sin(a0)),
                   (r1 * math.cos(a1), r1 * math.sin(a1)), (r0 * math.cos(a1), r0 * math.sin(a1))]
            out.append(prism(pts, z0, z1, sheet))
        return out
    k = 1.0 / math.cos(math.pi / 8)   # corner radius over the side's distance
    return (course(0.6 * k, 0.86 * k, 0.0, 0.78, ASHLAR) + course(0.57 * k, 0.89 * k, 0.78, 0.9, STONE)
            + [cylinder(0.62 * k, 0.3, 0.32, WHITE, n=8, tint=flat(24, 34, 38))])


def crane():
    """The Old Quarry's crane at its true size (stored at half, below): a derrick, a mast
    12 m high on crossed sleepers with four braces, a boom from the mast's foot slanting out
    9.5 m along the model's +X to 10.5 m up, held from the mast's head by a stay, the rope
    from the boom's head to a cut block slung 5 m up, a windlass at the foot with the rope
    round it, two back stays to the ground."""
    p = [box((-2.2, -0.2, 0.0), (2.2, 0.2, 0.4), WOOD_DARK), box((-0.2, -2.2, 0.0), (0.2, 2.2, 0.4), WOOD_DARK),
         box((-0.28, -0.28, 0.0), (0.28, 0.28, 12.0), WOOD_DARK)]
    for x, y in ((1.9, 0.0), (-1.9, 0.0), (0.0, 1.9), (0.0, -1.9)):
        p.append(beam((x, y, 0.4), (x * 0.1, y * 0.1, 3.4), 0.18, WOOD_DARK))
    # Blender's -Y is the model's +X: the boom reaches 9.5 m that way.
    head = (0.0, -9.5, 10.5)
    p.append(beam((0.0, -0.35, 1.6), head, 0.32, WOOD_DARK))
    p.append(rod((0.0, -0.2, 11.8), (0.0, -9.35, 10.75), 0.03, ROPE, n=4))
    p.append(rod((0.0, -9.45, 10.35), (0.0, -9.45, 6.4), 0.03, ROPE, n=4))
    p.append(box((-0.6, -10.1, 5.2), (0.6, -8.8, 6.1), ASHLAR, tint=(0.95, 0.92, 0.86)))
    for x in (-0.4, 0.4):
        p.append(box((x - 0.025, -10.12, 5.18), (x + 0.025, -8.78, 6.12), ROPE))
        p.append(rod((x, -9.45, 6.12), (0.0, -9.45, 6.45), 0.02, ROPE, n=4))
    for x in (-1.0, 1.0):
        p.append(rod((0.0, 0.1, 11.9), (x * 3.5, 4.5, 0.02), 0.025, ROPE, n=4))
        p.append(box((x * 3.5 - 0.05, 4.45, 0.0), (x * 3.5 + 0.05, 4.55, 0.35), WOOD))
    # The windlass at the foot, on the boom's side: two A-frames and a drum with rope round it.
    for x in (-0.75, 0.75):
        p.append(beam((x, -0.9, 0.4), (x, -1.4, 1.4), 0.12, WOOD_DARK))
        p.append(beam((x, -1.9, 0.4), (x, -1.4, 1.4), 0.12, WOOD_DARK))
    p.append(cylinder(0.24, -0.7, 0.7, ROPE, n=8, turn=(0, 90, 0), move=(0.0, -1.4, 1.35)))
    p.append(box((0.68, -1.44, 0.95), (0.74, -1.36, 1.75), WOOD))
    p.append(rod((0.0, -1.6, 1.4), (0.0, -9.4, 10.3), 0.025, ROPE, n=4))
    return p


def cut_blocks():
    """A cut block of the quarry's stone, 2 by 1 by 1 m, and a smaller one fallen against
    it: what the quarry was for."""
    return [box((-1.0, -0.5, 0.0), (1.0, 0.5, 1.0), STONE, tint=(1.05, 1.0, 0.92)),
            box((-0.45, -0.32, 0.0), (0.45, 0.32, 0.55), STONE, tint=(1.0, 0.96, 0.88), turn=(0, 0, 24), move=(0.35, -1.0, 0.0))]


def spoil_heap():
    """The quarry's spoil: a low heap of broken stone 5 m across and 1.8 m high, a few
    larger pieces at its foot."""
    rings = [ring(2.6, 0.0, 9, out=[1.0, 0.86, 0.95, 1.04, 0.9, 1.0, 0.84, 0.97, 0.92]),
             ring(2.05, 0.65, 9, turn=20, out=[0.92, 1.0, 0.86, 0.98, 1.05, 0.9, 1.0, 0.88, 0.96]),
             ring(1.25, 1.35, 9, out=[1.0, 0.9, 1.04, 0.86, 0.95, 1.0, 0.9, 1.06, 0.88])]
    return [hull(rings, ROUGH, apex=(0.25, -0.15, 1.8), tint=(0.95, 0.92, 0.86)),
            kit('sn:Pebble_Square_3', centre=True, scale=2.6, turn=(0, 0, 30), move=(2.3, 0.6, 0.0)),
            kit('sn:Pebble_Square_5', centre=True, scale=2.2, turn=(0, 0, 80), move=(-1.6, -1.9, 0.0)),
            kit('sn:Pebble_Round_4', centre=True, scale=2.4, turn=(0, 0, 140), move=(-2.2, 1.3, 0.0))]


def beacon():
    """A watch tower's beacon: an iron basket 1.2 m square on four legs, filled with split
    logs laid crosswise on a bed of coals, raised so that it stands over the tower's parapet
    (1 m) and shows from the road; the fire is the map's (`gm_flame` over it)."""
    p = []
    h0, h1, s = 1.2, 1.85, 0.6
    for x in (-s, s):
        for y in (-s, s):
            p.append(box((x - 0.045, y - 0.045, 0.0), (x + 0.045, y + 0.045, h1 + 0.1), IRON, tint=IRON_DARK))
    # Two rings of bars bracing the legs under the basket.
    for z in (0.45, h0):
        for sx, sy in ((1, 0), (0, 1)):
            for side in (-s, s):
                lo = (-s, side - 0.03, z) if sx else (side - 0.03, -s, z)
                hi = (s, side + 0.03, z + 0.05) if sx else (side + 0.03, s, z + 0.05)
                p.append(box(lo, hi, IRON, tint=IRON_DARK))
    for sx, sy in ((1, 0), (0, 1)):
        for side in (-s, s):
            lo = (-s, side - 0.03, h1 - 0.05) if sx else (side - 0.03, -s, h1 - 0.05)
            hi = (s, side + 0.03, h1) if sx else (side + 0.03, s, h1)
            p.append(box(lo, hi, IRON, tint=IRON_DARK))
    for k in range(5):
        t = -s + 0.2 + 0.2 * k
        p.append(box((t - 0.02, -s, h0), (t + 0.02, s, h0 + 0.04), IRON, tint=IRON_DARK))
        p.append(box((t - 0.015, -s - 0.015, h0), (t + 0.015, -s + 0.015, h1), IRON, tint=IRON_DARK))
        p.append(box((t - 0.015, s - 0.015, h0), (t + 0.015, s + 0.015, h1), IRON, tint=IRON_DARK))
    p.append(box((-s + 0.03, -s + 0.03, h0 + 0.04), (s - 0.03, s - 0.03, h0 + 0.12), COAL, tint=(0.32, 0.28, 0.26)))
    for k in range(4):
        z = h0 + 0.2 + 0.15 * k
        for j in (-1, 1):
            off = 0.25 * j
            if k % 2:
                p.append(cylinder(0.075, -0.55, 0.55, BARK, n=6, turn=(0, 90, 0), move=(0.0, off, z), **LOG))
            else:
                p.append(cylinder(0.075, -0.55, 0.55, BARK, n=6, turn=(90, 0, 0), move=(off, 0.0, z), **LOG))
    return p


def tent():
    """A ridge tent of canvas, 3 m long (the model's X) and 2.5 m wide, its ridge 1.9 m:
    two poles and a ridge pole, the two slopes pegged to the ground, the back closed, the
    front's door flaps tied back on a dark opening; guy ropes to pegs at each end."""
    L, hw, top = 1.5, 1.25, 1.9
    p = [panel([(hw, -L, 0.05), (hw, L, 0.05), (0.0, L, top), (0.0, -L, top)], CLOTH, 1, 0, tint=CANVAS),
         panel([(0.0, -L, top), (0.0, L, top), (-hw, L, 0.05), (-hw, -L, 0.05)], CLOTH, 1, 0, tint=CANVAS),
         panel([(hw, L, 0.05), (-hw, L, 0.05), (0.0, L, top)], CLOTH, 0, 2, tint=CANVAS),
         panel([(-hw, -L, 0.05), (hw, -L, 0.05), (0.0, -L, top)], CLOTH, 0, 2, tint=(0.7, 0.62, 0.5)),
         panel([(-0.55, -L - 0.01, 0.05), (0.55, -L - 0.01, 0.05), (0.0, -L - 0.01, 1.45)], WHITE, 0, 2,
               tint=flat(30, 26, 22))]
    for side in (1, -1):
        p.append(panel([(side * 0.55, -L - 0.02, 0.05), (side * 0.95, -L - 0.25, 0.05), (side * 0.1, -L - 0.04, 1.5)],
                       CLOTH, 0, 2, tint=CANVAS))
    for y in (-L, L):
        p.append(cylinder(0.04, 0.0, top + 0.12, WOOD, n=5, at=(0.0, y)))
        p.append(rod((0.0, y, top + 0.05), (0.0, y + (1.3 if y > 0 else -1.3), 0.02), 0.012, ROPE, n=4))
        p.append(box((-0.03, y + (1.3 if y > 0 else -1.3) - 0.03, 0.0), (0.03, y + (1.3 if y > 0 else -1.3) + 0.03, 0.2), WOOD))
    p.append(cylinder(0.035, -L - 0.08, L + 0.08, WOOD, n=5, turn=(90, 0, 0), move=(0.0, 0.0, top + 0.02)))
    return p


def palisade():
    """Two metres of a camp's palisade along the model's Y: seven sharpened stakes 2.1 to
    2.4 m high, a rail behind them at 1.4 m."""
    p = []
    heights = (2.25, 2.1, 2.35, 2.2, 2.3, 2.12, 2.28)
    for i, h in enumerate(heights):
        x = -0.86 + 0.287 * i
        p.append(cylinder(0.13, 0.0, h, BARK, n=6, at=(x, 0.0), **LOG))
        p.append(cylinder(0.13, h, h + 0.32, WOOD, n=6, at=(x, 0.0), r1=0.015, caps=False))
    p.append(box((-1.0, 0.13, 1.32), (1.0, 0.25, 1.46), WOOD_DARK))
    return p


def rock(file, scale, tint=None, turn=0):
    return kit(file, centre=True, scale=scale, turn=(0, 0, turn), **({'tint': tint} if tint else {}))


# A ground cover's cards (the kit's pictures) in the atlas: one picture over it all, or two
# side by side.
WHOLE, LEFT, RIGHT = (0.0, 0.0, 1.0, 1.0), (0.0, 0.0, 0.5, 1.0), (0.5, 0.0, 1.0, 1.0)


def valley_things(model):
    """The valley's things (docs/CONTENT.md 14.6e), in the order a newcomer meets them."""
    near = dict(fill='near')
    # The far crowns of the two pines the old family has, in their trees' own space (they are
    # not stored at half), so that the land may stand them with pine_c on the slopes.
    for t in ('pine_a', 'pine_b'):
        model(t + '_crown', conifer_crown(**PINE_CROWNS[t]), **CONE_MODEL)
    # Rest here: the fire's seats and its pot; the shrine.
    model('log_seat', log_seat(), foot=(0.0, 0.0), texture=128, **near)
    model('camp_tripod', camp_tripod(), foot=(0.0, 0.0), texture=128, **near)
    model('shrine', shrine(), foot=(0.0, 0.0), **near)
    # The mill.
    model('mill_wheel', mill_wheel(), foot=(0.0, 0.0), **near)
    model('sluice', sluice(), foot=(0.0, 0.0), texture=128, **near)
    # The farm.
    model('haystack', haystack(), foot=(0.0, 0.0), texture=128, **near)
    model('trough', trough(), foot=(0.0, 0.0), texture=128, **near)
    model('beehives', beehives(), foot=(0.0, 0.0), texture=128, **near)
    model('vine_row', vine_row(), foot=(0.0, 0.0), texture=64, ao=0.0, fill='near', two_sided=False,
          island_margin=0.16)
    # The monastery's outside.
    model('gate_leaf', gate_leaf(), foot=(0.0, 0.0), **near)
    model('well_ring', well_ring(), foot=(0.0, 0.0), texture=128, **near)
    # The quarry.
    model('crane', crane(), foot=(0.0, 0.0), scale=0.5, **near)
    model('cut_blocks', cut_blocks(), texture=128, **near)
    model('spoil_heap', spoil_heap(), texture=128, **near)
    # The watch posts.
    model('beacon', beacon(), foot=(0.0, 0.0), texture=128, **near)
    # The camps.
    model('tent', tent(), foot=(0.0, 0.0), **near)
    model('palisade', palisade(), foot=(0.0, 0.0), texture=128, **near)
    # Rocks in four sizes, from the kit's three (rock_a is the first's at half).
    model('rock_small', rock('sn:Rock_Medium_2', 0.2, turn=40), texture=128, **near)
    model('rock_b', rock('sn:Rock_Medium_3', 0.42, turn=-25), **near)
    model('boulder', rock('sn:Rock_Medium_2', 0.9, turn=110), **near)
    model('crag', rock('sn:Rock_Medium_3', 1.6, turn=200), **near)
    # Ground cover, `detail`: the kit's cards at a size that lies under a body's knee.
    cover = dict(cutout=True, fill='near')
    model('grass_tuft', kit('sn:Grass_Common_Short', scale=0.5, hsv=(0.47, 0.9, 1.45)), shared={'Grass': WHOLE}, **cover)
    model('grass_tall', kit('sn:Grass_Wispy_Tall', scale=0.5, hsv=(0.5, 0.85, 0.78)), shared={'Grass': WHOLE}, **cover)
    model('flowers', kit('sn:Flower_3_Group', scale=0.34), shared={'Leaves': LEFT, 'Flowers': RIGHT}, **cover)
    model('reeds', kit('sn:Grass_Common_Tall', scale=0.62, hsv=(0.49, 0.8, 1.2)), shared={'Grass': WHOLE}, **cover)
    model('pebbles', [kit('sn:Pebble_Round_1', centre=True, scale=0.9, move=(0.0, 0.0, 0.0)),
                      kit('sn:Pebble_Square_2', centre=True, scale=0.8, turn=(0, 0, 50), move=(0.38, 0.22, 0.0)),
                      kit('sn:Pebble_Round_4', centre=True, scale=0.7, turn=(0, 0, 120), move=(-0.3, 0.3, 0.0)),
                      kit('sn:Pebble_Square_6', centre=True, scale=0.6, turn=(0, 0, 200), move=(0.1, -0.4, 0.0))],
          texture=128, **near)
    model('mushrooms', kit('sn:Mushroom_Common', scale=0.85), texture=128, **near)


def sources_of(m):
    """What a recipe is made of, as the table's `source` column lists it (a far crown: what
    its tree is made of)."""
    if 'sources' in m:
        return m['sources']
    return sorted({p.get('file') or p['tex'].rsplit('.', 1)[0] for p in m['parts']})


def table():
    with open(os.path.join(ROOT, 'assets', 'scenery', 'scenery.toml'), 'rb') as f:
        return {key: row for key, row in tomllib.load(f).items() if key != 'kit'}


def starter_row(m):
    """A table to paste into scenery.toml for a new model: the columns the recipe knows,
    the measured ones at zero for `gm-tools art build` to write, no boxes yet."""
    lines = [f'[{m["key"]}]',
             'source = [' + ', '.join(f'"{s}"' for s in sources_of(m)) + ']',
             'licence = "CC0-1.0"', 'place = ""']
    if m.get('hero'):
        lines.append('hero = true')
    if m.get('mount'):
        lines.append(f'mount = "{m["mount"]}"')
    lines += ['triangles = 0', 'texture = 0', 'bytes = 0', 'etc_bytes = 0', 'cutout = false',
              'mins = [0, 0, 0]', 'maxs = [0, 0, 0]', 'blocks = false', 'boxes = []', '']
    return '\n'.join(lines)


def agree(wanted, all_recipes):
    """The table's hand-written columns that repeat a recipe must say what it says."""
    rows = table()
    wrong = []
    for k in wanted:
        m, row = all_recipes[k], rows.get(k)
        if row is None:
            wrong.append(f'{k}: no row in assets/scenery/scenery.toml (scripts/art/scenery.py --row {k} prints one to start from)')
            continue
        if row['source'] != sources_of(m):
            wrong.append(f'{k}: the table\'s source is {row["source"]}; the recipe\'s is {sources_of(m)}')
        if bool(row.get('hero')) != bool(m.get('hero')):
            wrong.append(f'{k}: the table and the recipe disagree on `hero`')
        if row.get('mount', 'ground') != m.get('mount', 'ground'):
            wrong.append(f'{k}: the table and the recipe disagree on `mount`')
    if wrong:
        sys.exit('scenery: ' + '\nscenery: '.join(wrong))


def kit_dirs():
    with open(os.path.join(ROOT, 'scripts', 'art', 'sources.toml'), 'rb') as f:
        keys = {s['key'] for s in tomllib.load(f)['source']}
    dirs = {}
    for short, (key, sub) in KITS.items():
        d = os.path.join(CACHE, key, 'unpacked', sub)
        if key not in keys or not os.path.isdir(d):
            sys.exit(f'scenery: the kit `{key}` is not in the cache ({d}); run scripts/art/fetch-sources.sh')
        dirs[short] = d
    return dirs


def bake(models, kits):
    """Blender over the models, split over JOBS containers; the .glb files land in WORK. A
    far crown is made from its tree's .glb, so the crowns go in a second round, after
    every tree: a crown whose tree is not being baked reads the tree's committed file."""
    os.makedirs(WORK, exist_ok=True)
    first = [m for m in models if not m.get('crown')]
    crowns = [m for m in models if m.get('crown')]
    baking = {m['key'] for m in first}
    for m in crowns:
        tree = m['crown']['tree']
        if tree not in baking:
            shutil.copyfile(os.path.join(OUT, tree + '.glb'), os.path.join(WORK, tree + '.glb'))
    for wave, group in enumerate((first, crowns)):
        if group:
            bake_wave(group, kits, wave)


def bake_wave(models, kits, wave):
    shares = [models[i::JOBS] for i in range(JOBS) if models[i::JOBS]]
    procs = []
    for n, share in enumerate(shares):
        spec = os.path.join(WORK, f'spec{wave}{n}.json')
        with open(spec, 'w') as f:
            json.dump({'kits': kits, 'out': WORK, 'models': share}, f, indent=1, sort_keys=True)
        # The pipelines' one Blender (scripts/art/blender.sh: the image by its digest, no
        # network, the scripts and the cache read-only).
        cmd = [os.path.join(ROOT, 'scripts', 'art', 'blender.sh'),
               os.path.join(ROOT, 'scripts', 'art', 'blender-scenery.py'), spec]
        log = open(os.path.join(WORK, f'blender{wave}{n}.log'), 'w')
        env = dict(os.environ, GM_ART_WORK=WORK, GM_ART_CACHE=CACHE)
        procs.append((subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT, env=env), log))
    failed = False
    for n, (p, log) in enumerate(procs):
        failed |= p.wait() != 0
        log.close()
        for line in open(os.path.join(WORK, f'blender{wave}{n}.log'), errors='replace'):
            if line.startswith('SCENERY') or 'Traceback' in line or line.startswith(('  File', 'Error')):
                print('   ', line.rstrip())
    if failed:
        sys.exit(f'scenery: Blender failed; the logs are in {WORK}')


def main():
    args = sys.argv[1:]
    all_recipes = recipes()
    if args == ['--list']:
        for key, m in all_recipes.items():
            parts = ', '.join(p.get('file', 'made') for p in m['parts']) or f"the far crown of {m['crown']['tree']}"
            print(f'{key:20} {m["triangles"]:5} {m["texture"]:4}  {parts}')
        return
    if args[:1] == ['--row']:
        for k in args[1:] or list(all_recipes):
            print(starter_row(all_recipes[k]))
        return
    bake_only = '--bake-only' in args
    wanted = [a for a in args if not a.startswith('--')] or list(all_recipes)
    unknown = [k for k in wanted if k not in all_recipes]
    if unknown:
        sys.exit(f'scenery: no recipe for {", ".join(unknown)}')
    if not bake_only:
        agree(wanted, all_recipes)
    print(f'== scenery: {len(wanted)} models through Blender ({JOBS} at a time)')
    bake([all_recipes[k] for k in wanted], kit_dirs())
    os.makedirs(OUT, exist_ok=True)
    for k in wanted:
        shutil.copyfile(os.path.join(WORK, k + '.glb'), os.path.join(OUT, k + '.glb'))
    if bake_only:
        return
    tools = [os.environ['GM_TOOLS']] if os.environ.get('GM_TOOLS') else ['cargo', 'run', '-q', '-p', 'gm-tools', '--locked', '--']
    print('== scenery: gm-tools art build')
    for step in (['art', 'build'], ['art', 'check', '--built', 'assets/built/content/world']):
        if subprocess.run(tools + step, cwd=ROOT).returncode != 0:
            sys.exit(f'scenery: gm-tools {" ".join(step)} failed')


if __name__ == '__main__':
    main()
