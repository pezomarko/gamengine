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


def hull(rings, sheet, apex=None, open_foot=False, **kw):
    """A closed faceted solid through rings of n corners each, from the lowest up, every ring
    turned half a step from the one below so that the faces between are triangles: a flat face
    under the first ring, and over the last a flat face or, with `apex` (x, y, z), a point. One
    ring and an apex is a cone (a pine's tier); more rings are a crown. Every face has its own
    normal; the solid is closed, so that a renderer may cull its back faces. `open_foot`: no
    face under the first ring, for a thing whose foot stands on the ground and is never seen
    from below (a crop's head, a herb's clump: the triangles go where they are seen)."""
    n = len(rings[0])
    v = [p for r in rings for p in r] + ([tuple(apex)] if apex else [])
    faces = [] if open_foot else [tuple(reversed(range(n)))]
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
    valley_trees(model)
    valley_giants(model)
    valley_things(model)
    valley_houses(model)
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


# The forest's models (docs/CONTENT.md 14.6h, 2026-12-30): old trees of 25 to 35 m, three more
# kinds by site, two dead trunks and a light bush, each living tree with its far crown. An old
# tree is a kit tree grown (`grow`, blender-scenery.py): taller and wider, its bole thickened
# less so that the trunk stays in proportion, its leaf cards moved whole and only a little
# larger. Stored at a quarter of its size (a model reaches at most 256 units from its origin: a
# tree of 30 m at a third would be 320), so a land stands it at four times its rule's scale.
OLD_STORED = 0.25
# The bark's islands packed closer (`island_margin` 0.004 for 0.012: two texels at 512, one at the
# second level) and for the bark half's shape (`aspect`), as the giants' (2026-12-30, TB-234 and
# TB-236): every tree of 14.6h, which no land places yet. The dead trunks bake to the whole atlas
# (no bark half to shape), so they take the margin alone; the light bush is leaf cards only. The
# seven trees of 14.6d keep 0.012 and no `aspect` until the forest's land moves their bytes.
MARGIN = 0.004
CLOSE = dict(island_margin=MARGIN, aspect=True)
TW = ('Leaves_TwistedTree', 'Bark_TwistedTree')
NT = ('Leaves_NormalTree', 'Bark_NormalTree')


def broad_crown(model, key, size, gain, lumps=4, **kw):
    model(key + '_crown', [], crown=dict(tree=key, lumps=lumps, rings=2, n=4, cone=0.86, percentile=95, trunk=4,
                                         size=size, gain=gain, **kw),
          texture=64, origin=(0.0, 0.0, 0.0), ao=0.0, two_sided=False, island_margin=0.08)


def valley_trees(model):
    """The forest's old trees, kinds by site, dead trunks and light bush (CONTENT.md 14.6h)."""
    def tree_model(key, parts, leaves, scale, **kw):
        model(key, parts, cutout=True, shared={leaves: LEAF_RECT}, rest=BARK_RECT, foot=(0.0, 0.0), fill='near',
              scale=scale, weld=True, **kw)

    def old(file, leaf_hsv, height, spread, trunk, bole, cards):
        g = dict(height=height, spread=spread, trunk=trunk, bole=bole, ease=2.5)
        return [kit(file, keep=[TW[1]], grow=g),
                kit(file, keep=[TW[0]], hsv=leaf_hsv, grow=dict(g, cards=cards))]
    # The old oak: the oak's own kit tree grown to 28 m and 26 m across, a broad crown that
    # covers ground, its trunk 2.4 m across at a body's height (the kit's 2.1 m times 1.15).
    tree_model('oak_old', old('sn:TwistedTree_1', (0.79, 0.85, 0.22), 1.68, 1.9, 1.15, 2.5, 1.32), TW[0],
               OLD_STORED, triangles=3000, texture=512, hero=True, **CLOSE)
    broad_crown(model, 'oak_old', 1.03, 0.777, lumps=6)
    # The tall old tree, an ash's habit: the kit's upright forked tree grown to 30 m and 16 m
    # across, a high domed crown on a clear bole, its leaves a lighter, yellower green.
    tree_model('ash_old', old('sn:TwistedTree_2', (0.745, 0.78, 0.31), 1.59, 1.52, 1.2, 4.4, 1.25), TW[0],
               OLD_STORED, triangles=3000, texture=512, hero=True, **CLOSE)
    broad_crown(model, 'ash_old', 1.022, 0.8, lumps=6)
    # Wet ground's second kind beside the alder: a birch, the kit's small round tree on a tall
    # clear trunk (the habit it has), its bark pale and grey (the bark tile's grade, then
    # nearly all colour taken out and lifted), its leaves a light yellow-green, 12.4 m.
    tree_model('birch', [kit('sn:CommonTree_1', keep=[NT[1]], hsv=(0.5, 0.12, 1.0), tint=(2.2, 2.2, 2.15)),
                         kit('sn:CommonTree_1', keep=[NT[0]], hsv=(0.5, 0.88, 0.8))], NT[0], 0.85, cards=0.45, **CLOSE)
    broad_crown(model, 'birch', 1.124, 0.99)
    # The forest's edge: the kit's leaning twisted tree, its crown reaching low (an edge tree
    # has light from the side), a fresher green than the wood's, 13 m; a hero's triangles for
    # its twisted bark, so the rule places it sparingly among the edge's bushes and young trees.
    tree_model('edge_tree', [kit('sn:TwistedTree_4', keep=[TW[1]]),
                             kit('sn:TwistedTree_4', keep=[TW[0]], hsv=(0.775, 0.84, 0.29))],
               TW[0], 0.35, cards=0.55, triangles=3000, texture=512, hero=True, **CLOSE)
    broad_crown(model, 'edge_tree', 1.012, 0.768)
    # The foothills' slopes: a full-skirted fir, darker than the three pines, 14.8 m.
    tree_model('fir', tree('sn:Pine_2', 'Leaves_Pine', 'Bark_NormalTree', (0.53, 0.8, 0.62)), 'Leaves_Pine', 1.0, **CLOSE)
    # Its far crown: three stacked cones as the pines' (LOOK.md 16.8), fitted to its needles
    # (the 90th percentile of their reach in each tier's band, times 1.29, the ratio pine_c's
    # committed tiers stand to the same fit), painted in their mean colour.
    model('fir_crown', conifer_crown(tiers=[(1.8, 2.66, 4.27, -0.23, 0.14), (3.34, 1.99, 5.81, 0.04, 0.37),
                                            (4.88, 1.47, 7.35, -0.06, 0.36)],
                                     trunk=0.16, needles=(37, 69, 29), bark=(92, 72, 66), size=1.028, gain=0.944),
          **CONE_MODEL)
    # Dead trunks: a standing snag, the kit's tall dead tree's trunk and four limbs, 14 m; a
    # fallen trunk, the lower half of the same kind of trunk broken off (`below`), lying along
    # the model's x, 7.4 m: laid, then rolled 310 degrees about its line and tilted 2.1, the
    # turn at which its bent trunk lies flattest (at most 6 cm stored under it, measured). Light, because a model with
    # no crown is drawn as itself as far as the crowns are (LOOK.md 16.8). Bark as the bare
    # tree's, a notch lighter and warmer than the kit's charcoal.
    dead = dict(tint=(1.6, 1.42, 1.25))
    model('snag', kit('sn:DeadTree_5', pieces=5, **dead), foot=(0.0, 0.0), scale=0.425, weld=True,
          triangles=700, ao=0.45, fill='near', island_margin=MARGIN)
    model('log_fallen', kit('sn:DeadTree_5', pieces=1, below=8.0, scale=0.8, turn=(-93.25, -49.95, 2.49), **dead), scale=0.5,
          weld=True, triangles=300, ao=0.45, fill='near', island_margin=MARGIN)
    # The understorey's light bush: the bush's cards, two in five of them, each a third larger.
    model('bush_light', kit('sn:Bush_Common', hsv=(0.83, 0.75, 0.62), grow=dict(height=1.0, spread=1.0, cards=1.35)),
          cutout=True, shared={'Leaves_TwistedTree': (0.0, 0.0, 1.0, 1.0)}, cards=0.4, triangles=400)


# The valley's giants (docs/CONTENT.md 14.6i, 2026-12-30): ten trees of 42 to 50 m that a
# player steers by (the land's design places them), two models: a giant oak and the court's
# lime. Grown as the old trees are, stored at a sixth (a fifth would put a tree of 46 m at 294
# units; a sixth holds 48 m), so a land stands them at six times the rule's scale. Their far
# crowns have more lumps than a common tree's: a giant is looked at for two kilometres. A body
# stands against a giant's bole: it keeps the kit's shape and three times the limbs' texels
# (`bole`), the bark's islands are packed closer (`island_margin`) and the occlusion looks 3 m
# (`ao_distance`), not 6.
GIANT_STORED = 1.0 / 6.0
# The bole's bark in its one material (2026-12-30, TB-234): the kit's ridges half as many
# (`uv_scale`), shaded in by the height its normal map gives (`relief`), a third lighter, the
# islands packed for the bark half's shape (`aspect`) and the occlusion weaker (`ao`): the bole
# from near black and smooth to a grey trunk with broad ridges. Not bark at arm's length: that
# takes a second material (CONTENT.md 14.6k).
GIANT_BARK = dict(relief=0.5, uv_scale=0.5, hsv=(0.5, 1.0, 1.45))


def valley_giants(model):
    """The valley's two giant trees and their far crowns (CONTENT.md 14.6i)."""
    def giant(key, file, leaf_hsv, grow, cards, share, crown, bole, mirror=False):
        m = dict(scale=(-1.0, 1.0, 1.0)) if mirror else {}
        model(key, [kit(file, keep=[TW[1]], grow=grow, **m, **GIANT_BARK), kit(file, keep=[TW[0]], hsv=leaf_hsv, grow=dict(grow, cards=cards), **m)],
              cutout=True, shared={TW[0]: LEAF_RECT}, rest=BARK_RECT, foot=(0.0, 0.0), fill='near', scale=GIANT_STORED,
              weld=True, cards=share, triangles=3000, texture=512, hero=True, bole=bole, island_margin=MARGIN, ao_distance=0.5,
              aspect=True, ao=0.4)
        size, gain, lumps = crown
        broad_crown(model, key, size, gain, lumps=lumps, line=True)
    # The giant oak: the kit's broad gnarled tree (oak_old's), mirrored and grown taller than
    # it is broad (oak_old is 28 m by 24), to 46 m and 29 m across on a trunk 3.9 m across.
    giant('oak_giant', 'sn:TwistedTree_1', (0.78, 0.84, 0.25),
          dict(height=2.75, spread=2.22, trunk=1.55, bole=2.5, ease=2.5), 2.2, 0.8, (0.993, 0.784, 10),
          dict(top=7.0, keep=True, texels=3.0), mirror=True)
    # The court's lime: a broad, dense, rounded crown on a short thick trunk, a fresher green:
    # the kit's upright tree with the rounded crown, its bole kept short (`low`: 4 m) while
    # its crown grows to 41 m and 29 m across, its trunk 3.9 m across.
    giant('lime_giant', 'sn:TwistedTree_3', (0.74, 0.8, 0.34),
          dict(height=2.79, low=1.6, spread=2.55, trunk=2.0, bole=2.5, ease=2.0), 2.4, 0.8, (0.979, 0.751, 10),
          dict(top=4.5, keep=True, texels=3.0))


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


# The kitchen garden's rows (2027-01-01, board card TB-285): made as vine_row is, opaque and
# one-sided in flat colours on a 64 atlas, four metres of a row along the model's Y, so that
# rows placed end to end every 4 m run on without a gap. The plants' feet stand on a bed's
# top and are never seen from below: no face under them.
CABBAGE_LEAF, CABBAGE_HEAD = flat(58, 98, 66), flat(138, 176, 126)
# How each plant of a row differs from the next: its size, a hand off the row's line, the
# corners of its rings pulled in and out (turned copies and neighbours differ).
ROW_SIZES = (1.0, 0.9, 1.08, 0.95, 1.04, 0.88, 1.0)
ROW_OFFS = (0.0, 0.04, -0.03, 0.02, -0.04, 0.03, -0.01)
ROW_OUTS = ([1.0, 0.86, 1.1, 0.92, 1.04, 0.88, 1.12], [0.9, 1.08, 0.94, 1.12, 0.86, 1.02, 0.96],
            [1.1, 0.92, 1.0, 0.86, 1.08, 0.96, 0.9])


def cabbage_row():
    """Four metres of a kitchen garden's row of cabbages: seven heads 4/7 m apart along the
    model's Y, each a pale head 0.38 m across in a rosette of dark outer leaves 0.55 m across,
    0.25 m high, no two alike."""
    p = []
    for i, (s, dy) in enumerate(zip(ROW_SIZES, ROW_OFFS)):
        x, o = -12.0 / 7.0 + 4.0 * i / 7.0, ROW_OUTS[i % 3]
        p.append(hull([ring(0.28 * s, 0.0, 7, at=(x, dy), turn=13 * i, out=o)], WHITE,
                      apex=(x, dy, 0.13 * s), open_foot=True, tint=CABBAGE_LEAF))
        # The head round, not pointed: its widest ring high and its top a low point over it.
        p.append(hull([ring(0.15 * s, 0.03, 6, at=(x, dy), turn=9 * i),
                       ring(0.19 * s, 0.15 * s, 6, at=(x, dy), turn=9 * i + 30)], WHITE,
                      apex=(x, dy, 0.25 * s), open_foot=True, tint=CABBAGE_HEAD))
    return p


# The herbs of a monastery's garden, each a flat colour and a shape of its own, so that a clump
# reads as a plant from 3 m (the tester's look at the first form, faceted mounds, 2027-01-01:
# "mossy rocks"): lavender's grey-green tuft under upright purple spikes, sage's rosette of pale
# leaves, marigold's green bush with its orange flowers carried over it, chives' upright blades
# with lilac heads. PARSLEY stays the basket's heap.
LAVENDER, LAVENDER_FLOWER = flat(112, 130, 108), flat(128, 94, 188)
SAGE = flat(146, 162, 132)
MARIGOLD, MARIGOLD_FLOWER = flat(70, 118, 52), flat(240, 140, 30)
PARSLEY = flat(64, 124, 42)
CHIVES, CHIVE_FLOWER = flat(78, 138, 56), flat(196, 134, 196)


def _spike(x, y, z0, z1, r, lean, tint, turn=0.0):
    """A thin upright cone of three faces from z0 to its point at z1, leaning `lean` (dx, dy)."""
    return hull([ring(r, z0, 3, at=(x, y), turn=turn)], WHITE, apex=(x + lean[0], y + lean[1], z1),
                open_foot=True, tint=tint)


def _tuft(x, y, r, h, tint, i, n=6):
    """A low rounded tuft of leaves: two rings and a low point, no face under it."""
    o = ROW_OUTS[i % 3][:n]
    return hull([ring(r, 0.0, n, at=(x, y), turn=17 * i, out=o),
                 ring(r * 1.06, h * 0.55, n, at=(x, y), turn=17 * i + 180.0 / n, out=o[::-1])], WHITE,
                apex=(x, y, h), open_foot=True, tint=tint)


def herb_row():
    """Four metres of a herb bed's row: seven clumps 4/7 m apart along the model's Y, soil between
    them, the herbs by turns lavender, sage, marigold, chives, lavender, sage, marigold (a row
    placed turned about runs the other way, so that rows side by side differ). Lavender: a tuft
    0.36 m across under five upright spikes to 0.55 m, purple over their top third. Sage: a
    rosette of seven pale leaves to 0.3 m. Marigold: a bush 0.4 m across and 0.22 m high, three
    orange flowers on stalks over it at 0.32 m. Chives: seven upright blades to 0.38 m, two lilac
    heads on them."""
    kinds = ('lavender', 'sage', 'marigold', 'chives', 'lavender', 'sage', 'marigold')
    p = []
    for i, (kind, s, dy) in enumerate(zip(kinds, ROW_SIZES, ROW_OFFS)):
        x = -12.0 / 7.0 + 4.0 * i / 7.0
        rot = 17.0 * i
        around = [(math.cos(math.radians(rot + a)), math.sin(math.radians(rot + a))) for a in range(0, 360, 72)]
        if kind == 'lavender':
            p.append(_tuft(x, dy, 0.18 * s, 0.2 * s, LAVENDER, i))
            for k, (c, sn) in enumerate(around):
                sx, sy = x + 0.08 * s * c, dy + 0.08 * s * sn
                top = (0.5 + 0.05 * ((k * 3 + i) % 3)) * s
                lean = (0.06 * c, 0.06 * sn)
                p.append(_spike(sx, sy, 0.12 * s, top * 0.7, 0.014, (lean[0] * 0.7, lean[1] * 0.7), LAVENDER, 40 * k))
                p.append(_spike(sx + lean[0] * 0.66, sy + lean[1] * 0.66, top * 0.64, top, 0.03, (lean[0] * 0.34, lean[1] * 0.34),
                                LAVENDER_FLOWER, 40 * k))
        elif kind == 'sage':
            for k in range(7):
                a = math.radians(rot + 360.0 * k / 7)
                c, sn = math.cos(a), math.sin(a)
                # A leaf: a flat lozenge from the middle out and up to its tip.
                base = (x + 0.03 * c, dy + 0.03 * sn)
                p.append(hull([oval(0.05, 0.025, 0.02, n=4, at=base, turn=math.degrees(a))], WHITE,
                              apex=(x + 0.2 * s * c, dy + 0.2 * s * sn, (0.22 + 0.04 * (k % 3)) * s),
                              open_foot=True, tint=SAGE))
        elif kind == 'marigold':
            p.append(_tuft(x, dy, 0.2 * s, 0.22 * s, MARIGOLD, i))
            for k, a in enumerate((20, 140, 260)):
                c, sn = math.cos(math.radians(a + rot)), math.sin(math.radians(a + rot))
                fx, fy = x + 0.1 * s * c, dy + 0.1 * s * sn
                p.append(_spike(fx, fy, 0.16 * s, 0.3 * s, 0.012, (0.0, 0.0), MARIGOLD, a))
                # The flower: a wide low cone facing up, over the leaves.
                p.append(hull([ring(0.065, 0.29 * s, 5, at=(fx, fy), turn=a)], WHITE, apex=(fx, fy, 0.34 * s),
                              open_foot=True, tint=MARIGOLD_FLOWER))
        else:
            for k in range(7):
                a = math.radians(rot + 360.0 * k / 7)
                c, sn = math.cos(a), math.sin(a)
                p.append(_spike(x + 0.05 * c, dy + 0.05 * sn, 0.0, (0.32 + 0.03 * (k % 3)) * s, 0.016,
                                (0.05 * c, 0.05 * sn), CHIVES, 30 * k))
            for k in (1, 4):
                a = math.radians(rot + 360.0 * k / 7)
                hx, hy = x + 0.1 * math.cos(a), dy + 0.1 * math.sin(a)
                z = (0.32 + 0.03 * (k % 3)) * s
                p.append(hull([ring(0.04, z - 0.03, 4, at=(hx, hy))], WHITE, apex=(hx, hy, z + 0.05),
                              open_foot=True, tint=CHIVE_FLOWER))
    return p


# The rest of the kitchen garden and the house's fields (2027-01-01, board card TB-285), in the
# same flat colours on a 64 atlas.
POLE, BEAN_LEAF, BEAN_FLOWER = flat(104, 82, 58), flat(58, 104, 46), flat(196, 52, 38)
BEAN_LEAF_LIGHT = flat(76, 124, 56)
GRAIN, GRAIN_EAR = flat(214, 180, 96), flat(184, 146, 70)
GRAIN_PALE = flat(226, 198, 124)
HABIT, SACKCLOTH, STRAW_HAT = flat(92, 70, 54), flat(172, 152, 114), flat(198, 166, 98)
BARROW_WOOD, BARROW_DARK, WICKER = flat(132, 100, 68), flat(84, 64, 46), flat(168, 126, 74)
SCARECROW_COAT, SCARECROW_PATCH = flat(128, 104, 74), flat(86, 98, 112)


def bean_row():
    """Four metres of a row of runner beans on poles: five A-frames of two poles 0.8 m apart
    along the model's Y, crossed at 1.9 m, each grown over by two rounded lumps of leaves, one to
    0.9 m and a lighter one over it to 1.7 m, scarlet flowers on them; the poles' crossed tips
    show over the leaves."""
    p = []
    for i, x in enumerate((-1.6, -0.8, 0.0, 0.8, 1.6)):
        for side in (1, -1):
            p.append(rod((x, 0.32 * side, 0.0), (x, -0.1 * side, 2.15), 0.03, WHITE, n=4, tint=POLE))
        o = ROW_OUTS[i % 3]
        off = 0.05 if i % 2 else -0.05
        p.append(hull([oval(0.26, 0.3, 0.04, n=7, at=(x, off), turn=11 * i, out=o),
                       oval(0.37, 0.38, 0.45, n=7, at=(x, off), turn=11 * i + 25, out=o[::-1]),
                       oval(0.25, 0.26, 0.8, n=7, at=(x, off), turn=11 * i, out=o)], WHITE,
                      apex=(x + 0.03, off, 0.9), open_foot=True, tint=BEAN_LEAF))
        p.append(hull([oval(0.24, 0.24, 0.75, n=7, at=(x + 0.05, -off), turn=11 * i + 12, out=o[::-1]),
                       oval(0.33, 0.29, 1.2, n=7, at=(x + 0.03, -off), turn=11 * i + 37, out=o),
                       oval(0.2, 0.18, 1.56, n=7, at=(x, -off), turn=11 * i + 12, out=o[::-1])], WHITE,
                      apex=(x - 0.02, -off * 0.5, 1.69), open_foot=True, tint=BEAN_LEAF_LIGHT))
        for k, (dx, fz) in enumerate(((-0.18, 0.62), (0.16, 1.22), (0.02, 1.45))):
            fy = (0.37 if (i + k) % 2 else -0.37) * (1.0 - 0.25 * (fz - 0.6))
            p.append(hull([ring(0.06, fz, 3, at=(x + dx, fy * 0.88), turn=40 * k)], WHITE,
                          apex=(x + dx, fy * 1.1, fz + 0.07), open_foot=True, tint=BEAN_FLOWER))
    return p


def _quad(a, b, c, d, tint):
    """One flat face through four corners (counter-clockwise seen from outside) in a flat colour."""
    pts = [a, b, c, d]
    xs, ys, zs = [q[0] for q in pts], [q[1] for q in pts], [q[2] for q in pts]
    spans = [max(xs) - min(xs), max(ys) - min(ys), max(zs) - min(zs)]
    flat_axis = spans.index(min(spans))
    across, up = [k for k in range(3) if k != flat_axis]
    return panel(pts, WHITE, across, up, tint=tint)


def grain_strip():
    """Eight metres of a strip of standing grain along the model's Y, 2 m across (the model's
    X), 0.65 to 0.85 m high (TB-329: the first form, faceted sides in two bands, read as "a
    flat yellow wall, a box, not wheat", and from the walk beside the bed it stood over a
    body's eye): four rows of tufts 0.44 m apart along it, each tuft three stalks leaning out
    from its foot, two of them under a ripe ear, the bed's soil seen between them, no tuft
    height or lean like its neighbours'. The strips of a field lie side by side."""
    p = []
    rows = (-0.75, -0.25, 0.25, 0.75)
    n = 18
    for j, y0 in enumerate(rows):
        for i in range(n):
            k = j * n + i
            x0 = -3.85 + 7.7 * (i + 0.5 * (j % 2)) / n
            y = y0 + 0.08 * (((k * 7) % 5) - 2) / 2.0
            top = 0.65 + 0.2 * (((k * 11) % 7) / 6.0)
            for s in range(3):
                a = math.radians(120 * s + 37 * k)
                lean = (0.12 * math.cos(a), 0.12 * math.sin(a))
                z1 = top - 0.06 * s
                tint = GRAIN_PALE if (k + s) % 3 == 0 else GRAIN
                p.append(_spike(x0, y, 0.0, z1, 0.035, lean, tint, turn=40 * s + 13 * k))
                if s < 2:
                    ex, ey = x0 + lean[0] * 0.92, y + lean[1] * 0.92
                    p.append(hull([ring(0.045, z1 - 0.2, 3, at=(ex, ey), turn=60 * s + 17 * k)], WHITE,
                                  apex=(ex + lean[0] * 0.3, ey + lean[1] * 0.3, z1 + 0.06), open_foot=True,
                                  tint=GRAIN_EAR))
    return p


def _face(pts, outward, tint):
    """One flat face through `pts` in a flat colour, its corners put counter-clockwise seen from
    the side `outward` (a vector) points to, so that its one side shows there."""
    a, b, c = pts[0], pts[1], pts[2]
    u = [b[k] - a[k] for k in range(3)]
    v = [c[k] - a[k] for k in range(3)]
    n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    if sum(n[k] * outward[k] for k in range(3)) < 0:
        pts = pts[::-1]
    xs = [[q[k] for q in pts] for k in range(3)]
    spans = [max(s) - min(s) for s in xs]
    across, up = [k for k in range(3) if k != spans.index(min(spans))]
    return panel(pts, WHITE, across, up, tint=tint)


GRAIN_STALK = flat(176, 142, 72)


def grain_stand():
    """A stand of standing grain for the body of a field (TB-288): 8 m along the model's Y and 4 m
    across its X, drawn where a field is seen from beyond a few metres, the real strips
    (grain_strip, 1,080 triangles for 8 by 2 m) along every edge a body reaches. Four rows along
    it 1 m apart, each a ridge of stalks 0.7 m across at its foot leaning in to a ragged crest
    0.7 to 0.88 m high (no straight side anywhere: TB-288's tester, of a first form with a mass
    and a wall, "like a thick plate laid on the ground"), the field's soil seen in the 0.3 m
    between the rows, from above and from inside; eight ears over each row's crest. No face
    under it (it stands on the ground); stands side by side and end to end are one field. Here
    the recipe's x is the model's Y (along) and its y the model's -X."""
    p = []
    L, HALF, STEPS = 4.0, 0.35, 8
    for r, yc in enumerate((-1.5, -0.5, 0.5, 1.5)):
        crest = []
        for i in range(STEPS + 1):
            x = -L + 2 * L * i / STEPS
            z = 0.7 + 0.18 * (((i * 5 + r * 3) % 7) / 6.0)
            dy = 0.06 * (((i * 3 + r) % 3) - 1)
            crest.append((x, yc + dy, z))
        tint = GRAIN_PALE if r % 2 else GRAIN
        for side in (1.0, -1.0):
            yb = yc + HALF * side
            for i in range(STEPS):
                xa, xb = crest[i][0], crest[i + 1][0]
                p.append(_face([(xa, yb, 0.0), (xb, yb, 0.0), crest[i + 1], crest[i]], (0, side, 0.3),
                               tint if i % 2 else GRAIN_STALK))
        for end, c in ((1.0, crest[-1]), (-1.0, crest[0])):
            p.append(_face([(c[0], yc - HALF, 0.0), (c[0], yc + HALF, 0.0), c], (end, 0, 0), GRAIN_STALK))
        for i in range(STEPS):
            k = r * STEPS + i
            a = crest[i]
            x = a[0] + 0.5 + 0.15 * (((k * 7) % 5) - 2) / 2.0
            z = (crest[i][2] + crest[i + 1][2]) / 2.0
            lean = (0.1 * math.cos(math.radians(47 * k)), 0.1 * math.sin(math.radians(47 * k)))
            p.append(_spike(x, yc, z - 0.08, z + 0.12 + 0.06 * ((k * 13) % 3), 0.06, lean,
                            GRAIN_EAR if k % 3 else GRAIN_PALE, turn=23 * k))
    return p


def sheaf():
    """A stook of the harvest: six sheaves of grain, each tied at its waist, stood leaning together,
    1 m high and 0.8 m across at the foot."""
    p = []
    for k in range(6):
        a = 60.0 * k + 15.0
        rings = [ring(0.12, 0.0, 5, turn=7 * k), ring(0.07, 0.42, 5, turn=7 * k + 36), ring(0.15, 0.84, 5, turn=7 * k)]
        p.append(hull(rings, WHITE, apex=(0.0, 0.0, 1.0), open_foot=True, tint=GRAIN,
                      turn=(0, 14, a + 180.0), move=(0.27 * math.cos(math.radians(a)), 0.27 * math.sin(math.radians(a)), 0.0)))
    return p


def scarecrow():
    """A field's scarecrow: a post 2 m high, a crossbar 1.7 m wide for its arms along the
    model's Y, an old coat of faded brown to the knees over it, a blue patch on it, its sleeves
    0.2 m thick along the bar with straw sticking out at the cuffs, a sackcloth head
    and a broad straw hat (TB-329: the first form read as "a thin dark post with a small round
    head, no arms")."""
    p = [box((-0.05, -0.05, 0.0), (0.05, 0.05, 2.0), WHITE, tint=POLE),
         box((-0.86, -0.04, 1.5), (0.86, 0.04, 1.58), WHITE, tint=POLE),
         hull([oval(0.36, 0.2, 0.6, n=6), oval(0.26, 0.16, 1.1, n=6, turn=30), oval(0.32, 0.18, 1.6, n=6)],
              WHITE, tint=SCARECROW_COAT),
         box((0.08, -0.205, 1.0), (0.26, -0.195, 1.2), WHITE, tint=SCARECROW_PATCH)]
    for s in (1, -1):
        p.append(box((min(0.22 * s, 0.8 * s), -0.1, 1.42), (max(0.22 * s, 0.8 * s), 0.1, 1.64), WHITE, tint=SCARECROW_COAT))
        p.append(hull([ring(0.09, 0.0, 5)], WHITE, apex=(0.0, 0.0, 0.2), turn=(0, 90 * s, 0), move=(0.78 * s, 0.0, 1.53),
                      tint=STRAW_HAT))
    p.append(hull([ring(0.13, 1.6, 6), ring(0.18, 1.74, 6, turn=30), ring(0.15, 1.9, 6)], WHITE,
                  apex=(0.0, 0.0, 1.96), tint=SACKCLOTH))
    p.append(cylinder(0.38, 1.92, 1.95, WHITE, n=8, tint=STRAW_HAT))
    p.append(hull([ring(0.17, 1.95, 6)], WHITE, apex=(0.02, 0.0, 2.2), tint=STRAW_HAT))
    return p


def barrow():
    """A wheelbarrow of planks: a tray 0.6 m wide over one wheel at its front (the model's +X),
    two handles to its back, two legs; three cabbages in it from the beds."""
    p = [box((-0.3, -0.42, 0.32), (0.3, 0.38, 0.36), WHITE, tint=BARROW_WOOD),
         box((-0.3, -0.42, 0.36), (-0.26, 0.38, 0.62), WHITE, tint=BARROW_WOOD),
         box((0.26, -0.42, 0.36), (0.3, 0.38, 0.62), WHITE, tint=BARROW_WOOD),
         box((-0.26, -0.42, 0.36), (0.26, -0.38, 0.6), WHITE, tint=BARROW_WOOD),
         box((-0.26, 0.34, 0.36), (0.26, 0.38, 0.62), WHITE, tint=BARROW_WOOD),
         cylinder(0.22, -0.04, 0.04, WHITE, n=8, turn=(0, 90, 0), move=(0.0, -0.6, 0.22), tint=BARROW_DARK)]
    for s in (1, -1):
        p.append(beam((0.22 * s, -0.62, 0.24), (0.3 * s, 0.95, 0.56), 0.05, WHITE, tint=BARROW_DARK))
        p.append(box((0.22 * s - 0.03, 0.22, 0.0), (0.22 * s + 0.03, 0.28, 0.33), WHITE, tint=BARROW_DARK))
    for k, (x, y) in enumerate(((-0.12, -0.18), (0.12, 0.0), (-0.08, 0.18))):
        p.append(hull([ring(0.15, 0.42, 6, at=(x, y), turn=20 * k), ring(0.16, 0.54, 6, at=(x, y), turn=20 * k + 30)],
                      WHITE, apex=(x, y, 0.64), open_foot=True, tint=CABBAGE_HEAD))
    return p


def basket():
    """A round wicker basket 0.5 m across and 0.3 m high, heaped with herbs, a few marigolds."""
    p = [hull([ring(0.2, 0.0, 8), ring(0.25, 0.3, 8, turn=22.5)], WHITE, open_foot=True, tint=WICKER),
         hull([ring(0.24, 0.29, 7)], WHITE, apex=(0.02, 0.0, 0.43), open_foot=True, tint=PARSLEY)]
    for a in (30, 150, 270):
        x, y = 0.12 * math.cos(math.radians(a)), 0.12 * math.sin(math.radians(a))
        p.append(hull([ring(0.05, 0.34, 3, at=(x, y), turn=a)], WHITE, apex=(x, y, 0.42), open_foot=True,
                      tint=MARIGOLD_FLOWER))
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


def timber_stack():
    """Squared timber for the church's roof (TB-290): beams 0.26 m square and 5 m long along
    the model's Y, five, four and three in three layers on three dark bearers, two long boards
    on top; fresh sawn, lighter than old wood, the sawn ends darker. 0.96 m high, 1.44 m across."""
    fresh, ends = dict(hsv=(0.5, 0.62, 1.2)), dict(hsv=(0.5, 0.8, 0.8))
    p = [box((x - 0.08, -0.72, 0.0), (x + 0.08, 0.72, 0.14), WOOD_DARK) for x in (-2.0, 0.0, 2.0)]
    layers = (((-0.6, 0.05), (-0.3, -0.08), (0.0, 0.0), (0.3, 0.1), (0.6, -0.04)),
              ((-0.45, -0.1), (-0.15, 0.06), (0.15, -0.02), (0.45, 0.09)),
              ((-0.3, 0.07), (0.0, -0.05), (0.3, 0.12)))
    for k, layer in enumerate(layers):
        z = 0.14 + 0.26 * k
        for y, off in layer:
            p.append(box((-2.48 + off, y - 0.125, z), (2.48 + off, y + 0.125, z + 0.26), WOOD, **fresh))
            for x0 in (-2.5 + off, 2.48 + off):     # the sawn ends, darker: end grain
                p.append(box((x0, y - 0.12, z + 0.005), (x0 + 0.02, y + 0.12, z + 0.255), WOOD, **ends))
    for y in (-0.16, 0.16):
        p.append(box((-1.4, y - 0.15, 0.92), (2.2, y + 0.15, 0.96), PLANK))
    return p


def scaffold():
    """A mason's scaffold against a wall (TB-290: the church's front after the fire): two rows
    of pole standards 1.4 m apart, four to a row 2 m apart along the model's Y (6 m of wall),
    ledgers and putlogs (into the wall) at lifts of 2, 4 and 6 m, a deck of three planks on
    each lift, a rail over each deck, braces zigzag across the face (+X), a ladder up to the
    first deck (at the model's +Y end), two dressed blocks on it; before its middle bay a mortar
    tub with a hoe in it. The wall is at the model's back, 0.9 m behind the origin (X -0.9);
    7 m high."""
    p = []
    rows = (0.7, -0.7)                      # Blender Y: the back row (to the wall) and the face
    for x in (-3.0, -1.0, 1.0, 3.0):
        for y in rows:
            p.append(cylinder(0.065, 0.0, 7.0, BARK, n=6, at=(x, y), **LOG))
    for z in (2.0, 4.0, 6.0):
        for y in rows:
            p.append(rod((-3.15, y, z), (3.15, y, z), 0.05, BARK, n=5, **LOG))
        for x in (-3.0, -1.0, 1.0, 3.0):
            p.append(box((x - 0.045, -0.78, z + 0.05), (x + 0.045, 0.95, z + 0.14), WOOD_DARK))
        for yc in (-0.45, 0.0, 0.45):
            p.append(box((-3.1, yc - 0.21, z + 0.14), (3.1, yc + 0.21, z + 0.185), PLANK))
        p.append(rod((-3.15, -0.7, z + 0.95), (3.15, -0.7, z + 0.95), 0.04, BARK, n=4, **LOG))
    for (x0, z0), (x1, z1) in (((-3.0, 0.2), (-1.0, 2.0)), ((-1.0, 2.0), (1.0, 4.0)), ((1.0, 4.0), (3.0, 6.0))):
        p.append(rod((x0, -0.77, z0), (x1, -0.77, z1), 0.04, BARK, n=4, **LOG))
    # The ladder against the face between the standards at 1 and 3 m.
    foot, top = (-1.55, 0.0), (-0.8, 2.9)
    for xr in (1.78, 2.22):
        p.append(rod((xr, foot[0], foot[1]), (xr, top[0], top[1]), 0.035, WOOD, n=4))
    for k in range(8):
        t = (k + 0.6) / 9.0
        y, z = foot[0] + (top[0] - foot[0]) * t, foot[1] + (top[1] - foot[1]) * t
        p.append(box((1.78, y - 0.022, z - 0.022), (2.22, y + 0.022, z + 0.022), WOOD))
    # Two dressed blocks on the first deck.
    for x0, x1 in ((0.2, 0.75), (-0.55, -0.05)):
        p.append(box((x0, -0.3, 2.185), (x1, 0.15, 2.5), STONE, tint=(1.05, 1.0, 0.92)))
    # The mortar tub before the face: planks round a grey bed, a hoe leaning in it.
    tx0, tx1, ty0, ty1 = -0.45, 0.45, -1.62, -1.0
    p += [box((tx0, ty0, 0.0), (tx1, ty0 + 0.05, 0.32), PLANK), box((tx0, ty1 - 0.05, 0.0), (tx1, ty1, 0.32), PLANK),
          box((tx0, ty0 + 0.05, 0.0), (tx0 + 0.05, ty1 - 0.05, 0.32), PLANK),
          box((tx1 - 0.05, ty0 + 0.05, 0.0), (tx1, ty1 - 0.05, 0.32), PLANK),
          box((tx0 + 0.05, ty0 + 0.05, 0.02), (tx1 - 0.05, ty1 - 0.05, 0.27), WHITE, tint=flat(178, 172, 160))]
    p.append(rod((0.15, -1.3, 0.25), (0.7, -1.9, 1.45), 0.02, WOOD, n=4))
    p.append(box((0.04, -1.38, 0.22), (0.26, -1.22, 0.36), IRON, tint=IRON_DARK))
    return p


def woodpile():
    """Firewood split and stacked against a wall (TB-290: the court's buildings): a stack 2.3 m
    long along the model's Y, 0.84 m deep and 1.25 m high on two log rails, the log ends to the
    front (+X) and the back, a post at each corner and a cover of two boards over it sloping to
    the front; the back at the model's -X, 0.45 m behind the origin."""
    p = [box((-1.15, -0.42, 0.12), (1.15, 0.42, 1.36), WHITE, tint=flat(48, 36, 26))]
    for y in (-0.25, 0.25):
        p.append(rod((-1.3, y, 0.07), (1.3, y, 0.07), 0.07, BARK, n=6, **LOG))
    for x in (-1.24, 1.24):
        for y in (-0.38, 0.38):
            p.append(box((x - 0.05, y - 0.05, 0.0), (x + 0.05, y + 0.05, 1.52 - 0.1 * (y < 0)), WOOD_DARK))
    # The cover: two boards from the back (1.55 m) to the front (1.42 m), the ends over the posts.
    for x0, x1 in ((-1.36, 0.0), (0.0, 1.36)):
        p.append(box((x0, -0.55, 0.0), (x1, 0.55, 0.035), PLANK, turn=(7, 0, 0), move=(0.0, 0.0, 1.49)))
    # The log ends: seven courses, a hexagon each, proud of the core's faces front and back,
    # no two alike in size or tone.
    tones = ((1.3, 1.16, 0.92), (1.18, 1.02, 0.8), (1.38, 1.24, 1.0), (1.1, 0.96, 0.78))
    k = 0
    for row_i in range(7):
        z = 0.22 + 0.165 * row_i
        off = 0.0 if row_i % 2 == 0 else 0.09
        n = 13 if row_i % 2 == 0 else 12
        for i in range(n):
            x = -1.08 + off + 0.18 * i
            r = 0.078 + 0.012 * ((k * 7) % 5) / 4.0
            tint = tones[(k * 5 + row_i) % 4]
            turn = 17.0 * ((k * 3) % 4)
            for y, sgn in ((-0.425, 1), (0.425, -1)):
                pts = [(x + r * math.cos(math.radians(turn + sgn * 60 * j)), y,
                        z + r * math.sin(math.radians(turn + sgn * 60 * j))) for j in range(6)]
                p.append(panel(pts, WOOD, 0, 2, tint=tint))
            k += 1
    return p


def wayside_cross():
    """A wayside cross of stone (TB-290: the church road and the way to the cloister): two
    square steps (1.3 and 0.9 m, 0.25 m each), a socket stone, a shaft 0.24 m square to 3.3 m,
    arms 1.2 m across at 2.45 m along the model's Y, so that its face is to the front (+X)."""
    pale = dict(tint=(1.08, 1.04, 0.96))
    return [box((-0.65, -0.65, 0.0), (0.65, 0.65, 0.25), STONE),
            box((-0.45, -0.45, 0.25), (0.45, 0.45, 0.5), ASHLAR),
            box((-0.24, -0.24, 0.5), (0.24, 0.24, 0.92), ASHLAR, **pale),
            box((-0.12, -0.12, 0.92), (0.12, 0.12, 3.3), STONE, **pale),
            box((-0.6, -0.11, 2.45), (0.6, 0.11, 2.69), STONE, **pale)]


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


# The Warden's people's colours (START.md 9: black iron and rust): a sooted black cloth and a
# rust red, flat paints as the blocked-out world's.
CAMP_BLACK, CAMP_RUST = flat(30, 28, 28), flat(138, 60, 34)


def war_banner():
    """A camp's standard (2026-12-27, G11): what marks the Warden's people's camps over their
    tents and at the edge of their wood. A pole 4.8 m high, sooted, held in a cairn of three
    stones, a black-iron spike on it and a black-iron bar across at 4.5 m; from the bar a rust
    cloth 1.4 m wide with black edges down its sides and a black band at its foot, ending in two
    black tails at 1.5 m (rust carries against the woods' greens; at a few paces it is black iron
    and rust). The cloth hangs across the model's Y, seen from the front (+X) and the back."""
    w, e, top, foot, tail = 0.7, 0.12, 4.45, 2.1, 1.5
    p = [cylinder(0.06, 0.0, 4.8, WOOD_DARK, n=6, tint=(0.45, 0.42, 0.4)),
         hull([ring(0.08, 4.8, n=6)], IRON, apex=(0.0, 0.0, 5.08), tint=IRON_DARK),
         box((-w - 0.06, -0.035, top), (w + 0.06, 0.035, top + 0.08), IRON, tint=IRON_DARK)]
    for x0, x1 in ((-w, -w + e), (w - e, w)):
        p.append(panel([(x0, 0.0, foot), (x1, 0.0, foot), (x1, 0.0, top), (x0, 0.0, top)], WHITE, 0, 2, tint=CAMP_BLACK))
    p.append(panel([(-w + e, 0.0, foot + 0.18), (w - e, 0.0, foot + 0.18), (w - e, 0.0, top), (-w + e, 0.0, top)], WHITE, 0, 2, tint=CAMP_RUST))
    p.append(panel([(-w + e, 0.0, foot), (w - e, 0.0, foot), (w - e, 0.0, foot + 0.18), (-w + e, 0.0, foot + 0.18)], WHITE, 0, 2, tint=CAMP_BLACK))
    p.append(panel([(-w, 0.0, tail), (-0.02, 0.0, foot), (-w, 0.0, foot)], WHITE, 0, 2, tint=CAMP_BLACK))
    p.append(panel([(w, 0.0, tail), (w, 0.0, foot), (0.02, 0.0, foot)], WHITE, 0, 2, tint=CAMP_BLACK))
    p += [kit('sn:Pebble_Round_1', centre=True, scale=1.1, move=(0.16, 0.08, 0.0)),
          kit('sn:Pebble_Square_2', centre=True, scale=0.9, turn=(0, 0, 50), move=(-0.15, 0.12, 0.0)),
          kit('sn:Pebble_Round_4', centre=True, scale=1.0, turn=(0, 0, 120), move=(0.0, -0.17, 0.0))]
    return p


# The cloister's writing room (2027-01-02, board card TB-297): a book, a bookcase, a lectern and
# a desk, made as the crops are, each face a flat colour over WHITE on a small atlas. A book's
# leather is one of six colours by turns; its pages a parchment that shows at its edges.
DESK_WOOD, DESK_DARK = flat(122, 86, 54), flat(76, 53, 34)
PARCHMENT, INK, QUILL = flat(232, 220, 188), flat(24, 22, 26), flat(226, 224, 214)
LEATHERS = (flat(104, 64, 38), flat(128, 44, 36), flat(52, 78, 52), flat(46, 58, 98), flat(150, 112, 64),
            flat(84, 40, 56))


def open_book(w, d, **kw):
    """A book lying open, `w` across its two pages and `d` along them: its cover under two
    blocks of pages a little apart at the spine (kw turns and moves it whole)."""
    return [box((-w / 2, -d / 2, 0.0), (w / 2, d / 2, 0.01), WHITE, tint=LEATHERS[1], **kw),
            box((-w / 2 + 0.01, -d / 2 + 0.01, 0.01), (-0.005, d / 2 - 0.01, 0.03), WHITE, tint=PARCHMENT, **kw),
            box((0.005, -d / 2 + 0.01, 0.01), (w / 2 - 0.01, d / 2 - 0.01, 0.03), WHITE, tint=PARCHMENT, **kw)]


def lectern():
    """A reading stand 1.2 m high: a cross foot, a post, a board sloped down to the reader (the
    model's +X) with a lip at its low edge, a book open on it."""
    p = [box((-0.26, -0.05, 0.0), (0.26, 0.05, 0.05), WHITE, tint=DESK_DARK),
         box((-0.05, -0.26, 0.0), (0.05, 0.26, 0.05), WHITE, tint=DESK_DARK),
         box((-0.045, -0.045, 0.05), (0.045, 0.045, 1.05), WHITE, tint=DESK_DARK)]
    top = dict(turn=(30, 0, 0), move=(0.0, 0.0, 1.08))
    p.append(box((-0.3, -0.22, -0.03), (0.3, 0.22, 0.0), WHITE, tint=DESK_WOOD, **top))
    p.append(box((-0.3, -0.25, -0.03), (0.3, -0.22, 0.045), WHITE, tint=DESK_DARK, **top))
    p += open_book(0.44, 0.3, **top)
    return p


def writing_desk():
    """A scriptorium's desk for one: four legs and a shelf, a top sloped down to the writer (the
    model's +X), a ledge at its high back with an inkhorn and a quill in it, a book open on the
    top; his stool before it."""
    p = []
    for x in (-0.42, 0.42):
        for y, h in ((-0.22, 0.79), (0.22, 0.9)):
            p.append(box((x - 0.03, y - 0.03, 0.0), (x + 0.03, y + 0.03, h), WHITE, tint=DESK_DARK))
    p.append(box((-0.45, -0.25, 0.28), (0.45, 0.25, 0.31), WHITE, tint=DESK_WOOD))
    top = dict(turn=(15, 0, 0), move=(0.0, 0.0, 0.87))
    p.append(box((-0.47, -0.27, -0.03), (0.47, 0.27, 0.0), WHITE, tint=DESK_WOOD, **top))
    p += open_book(0.4, 0.28, **top)
    p.append(box((-0.47, 0.26, 0.9), (0.47, 0.34, 0.94), WHITE, tint=DESK_DARK))
    p.append(cylinder(0.028, 0.94, 1.0, WHITE, n=6, at=(0.32, 0.3), tint=INK))
    p.append(box((-0.004, -0.004, 0.0), (0.004, 0.004, 0.24), WHITE, tint=QUILL, turn=(0, -20, 0),
                 move=(0.32, 0.3, 0.96)))
    p.append(box((-0.17, -0.72, 0.42), (0.17, -0.44, 0.46), WHITE, tint=DESK_WOOD))
    for x in (-0.13, 0.13):
        for y in (-0.68, -0.48):
            p.append(box((x - 0.025, y - 0.025, 0.0), (x + 0.025, y + 0.025, 0.42), WHITE, tint=DESK_DARK))
    return p


def bookcase():
    """A book press 1.2 m wide, 0.36 m deep and 2.2 m high: sides, back, top, base and four
    shelves of dark wood, five rows of books standing on them in six leathers, a gap here and
    there, their spines to the front (the model's +X). A row ends where its next book would not
    fit (a count of books, never a width left over)."""
    W, D, H = 0.6, 0.18, 2.2
    p = [box((-W, -D, 0.0), (-W + 0.04, D, H), WHITE, tint=DESK_DARK),
         box((W - 0.04, -D, 0.0), (W, D, H), WHITE, tint=DESK_DARK),
         box((-W + 0.04, D - 0.03, 0.1), (W - 0.04, D, H - 0.04), WHITE, tint=DESK_DARK),
         box((-W, -D, H - 0.04), (W, D, H), WHITE, tint=DESK_DARK),
         box((-W + 0.04, -D, 0.0), (W - 0.04, D, 0.1), WHITE, tint=DESK_DARK)]
    for z in (0.5, 0.9, 1.3, 1.7):
        p.append(box((-W + 0.04, -D, z), (W - 0.04, D - 0.03, z + 0.03), WHITE, tint=DESK_DARK))
    widths = (0.045, 0.06, 0.04, 0.07, 0.05, 0.055, 0.065)
    heights = (0.26, 0.3, 0.24, 0.32, 0.28, 0.22, 0.34)
    front = -D + 0.02
    for row, z0 in enumerate((0.1, 0.53, 0.93, 1.33, 1.73)):
        x = -W + 0.045 + 0.012 * row
        for i in range(40):
            w = widths[(i + 3 * row) % 7]
            if x + w > W - 0.045:
                break
            if (i + 2 * row) % 11 == 7:
                x += 0.05
                continue
            h, d = heights[(2 * i + row) % 7], 0.2 + 0.02 * ((i + row) % 3)
            p.append(box((x, front, z0), (x + w - 0.004, front + d, z0 + h), WHITE,
                         tint=LEATHERS[(5 * i + 2 * row) % 6]))
            x += w
    return p


def books():
    """Three books lying one on another, each turned a little, their pages showing at the
    fore-edge, and a fourth open beside them."""
    p, z = [], 0.0
    for k, (w, d, t, a) in enumerate(((0.24, 0.32, 0.05, 0), (0.22, 0.3, 0.045, 12), (0.2, 0.27, 0.04, -9))):
        p.append(box((-w / 2, -d / 2, z), (w / 2, d / 2, z + t), WHITE, tint=LEATHERS[(k + 2) % 6], turn=(0, 0, a)))
        p.append(box((-w / 2 + 0.01, -d / 2 + 0.01, z + 0.007), (w / 2 + 0.004, d / 2 - 0.01, z + t - 0.007), WHITE,
                     tint=PARCHMENT, turn=(0, 0, a)))
        z += t
    p += open_book(0.4, 0.28, turn=(0, 0, 8), move=(0.36, 0.02, 0.0))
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
    # The kitchen garden's rows (TB-285), as vine_row.
    model('cabbage_row', cabbage_row(), foot=(0.0, 0.0), texture=64, ao=0.0, fill='near', two_sided=False,
          island_margin=0.16)
    # The herbs' small faces of five colours: a 128 atlas and a small margin (on 64 and 0.16
    # a marigold's flowers baked grey and the spikes half green).
    model('herb_row', herb_row(), foot=(0.0, 0.0), texture=128, ao=0.0, fill='near', two_sided=False,
          island_margin=0.02)
    flat_kw = dict(foot=(0.0, 0.0), texture=64, ao=0.0, fill='near', two_sided=False, island_margin=0.16)
    many = dict(flat_kw, texture=128, island_margin=0.02)
    model('bean_row', bean_row(), **many)
    model('grain_strip', grain_strip(), **many)
    # The body of the house's fields behind the strips (TB-288).
    model('grain_stand', grain_stand(), **many)
    model('sheaf', sheaf(), **flat_kw)
    model('scarecrow', scarecrow(), **flat_kw)
    model('barrow', barrow(), **flat_kw)
    model('basket', basket(), **flat_kw)
    # The monastery's outside.
    model('gate_leaf', gate_leaf(), foot=(0.0, 0.0), **near)
    model('well_ring', well_ring(), foot=(0.0, 0.0), texture=128, **near)
    # The quarry.
    model('crane', crane(), foot=(0.0, 0.0), scale=0.5, **near)
    model('cut_blocks', cut_blocks(), texture=128, **near)
    model('spoil_heap', spoil_heap(), texture=128, **near)
    # The builders' yard at the church (TB-290).
    model('timber_stack', timber_stack(), foot=(0.0, 0.0), texture=128, **near)
    model('scaffold', scaffold(), foot=(0.0, 0.0), **near)
    # The court's firewood against its buildings (TB-290).
    model('woodpile', woodpile(), foot=(0.0, 0.0), texture=128, **near)
    # The church road's and the cloister way's wayside crosses (TB-290).
    model('wayside_cross', wayside_cross(), foot=(0.0, 0.0), texture=128, **near)
    # The watch posts.
    model('beacon', beacon(), foot=(0.0, 0.0), texture=128, **near)
    # The camps.
    model('tent', tent(), foot=(0.0, 0.0), **near)
    model('palisade', palisade(), foot=(0.0, 0.0), texture=128, **near)
    model('war_banner', war_banner(), foot=(0.0, 0.0), texture=128, **near)
    # Rocks in four sizes, from the kit's three (rock_a is the first's at half).
    model('rock_small', rock('sn:Rock_Medium_2', 0.2, turn=40), texture=128, **near)
    model('rock_b', rock('sn:Rock_Medium_3', 0.42, turn=-25), **near)
    model('boulder', rock('sn:Rock_Medium_2', 0.9, turn=110), **near)
    model('crag', rock('sn:Rock_Medium_3', 1.6, turn=200), **near)
    # Ground cover, `detail`: the kit's cards at a size that lies under a body's knee.
    # The kit's grass sheet runs from the tips' yellow-green to black at the root, and a tuft
    # read as a dark speck on the meadow (G5, 2026-12-26): the root is lifted to a shadowed
    # grass (`floor`, about two thirds of the meadow tile's mean; the dry grass greener) and the cards' occlusion is light.
    cover = dict(cutout=True, fill='near', ao=0.15)
    ROOT_GREEN, ROOT_STRAW = (0.11, 0.18, 0.045), (0.11, 0.11, 0.05)
    model('grass_tuft', kit('sn:Grass_Common_Short', scale=0.5, hsv=(0.47, 0.9, 1.45), floor=ROOT_GREEN), shared={'Grass': WHOLE}, **cover)
    model('grass_tall', kit('sn:Grass_Wispy_Tall', scale=0.5, hsv=(0.5, 0.85, 0.95), tint=(0.8, 1.0, 0.75), floor=ROOT_STRAW), shared={'Grass': WHOLE}, **cover)
    model('flowers', kit('sn:Flower_3_Group', scale=0.34), shared={'Leaves': LEFT, 'Flowers': RIGHT}, **cover)
    model('reeds', kit('sn:Grass_Common_Tall', scale=0.62, hsv=(0.49, 0.8, 1.2), floor=ROOT_GREEN), shared={'Grass': WHOLE}, **cover)
    model('pebbles', [kit('sn:Pebble_Round_1', centre=True, scale=0.9, move=(0.0, 0.0, 0.0)),
                      kit('sn:Pebble_Square_2', centre=True, scale=0.8, turn=(0, 0, 50), move=(0.38, 0.22, 0.0)),
                      kit('sn:Pebble_Round_4', centre=True, scale=0.7, turn=(0, 0, 120), move=(-0.3, 0.3, 0.0)),
                      kit('sn:Pebble_Square_6', centre=True, scale=0.6, turn=(0, 0, 200), move=(0.1, -0.4, 0.0))],
          texture=128, **near)
    model('mushrooms', kit('sn:Mushroom_Common', scale=0.85), texture=128, **near)
    # The cloister's writing room (TB-297), in flat colours as the crops; the bookcase's hundred
    # books on a 128 atlas and a small margin, as the herbs' small faces.
    books_kw = dict(origin=(0.0, 0.0, 0.0), texture=64, ao=0.0, fill='near', two_sided=False, island_margin=0.16)
    model('lectern', lectern(), **books_kw)
    model('writing_desk', writing_desk(), **books_kw)
    model('bookcase', bookcase(), **dict(books_kw, texture=128, island_margin=0.02))
    model('books', books(), **books_kw)


# The valley's buildings (docs/CONTENT.md 14.6f, 2026-12-26, G1): the Green's cottages, the
# farms' houses, byres and barns, the mill's house, the monastery's gatehouse and the passes'
# watch tower, each standing over the land's box of its building, which stays its collider
# and is no longer drawn. Made in the game's axes (+X along the ridge, which is the box's
# `len`; +Y the model's left, the side its door is on; +Z up; metres) and turned into
# Blender's by `_b`. A model's foot is a plinth under its floor, so that it stands on the
# land's slopes: the floor is `plinth` metres over the origin.
#
# Whole sheets of the village kit repeat across their edges: a face takes the picture at the
# size given here (metres the whole picture stands for), its coordinates running on past 1,
# so that stones and tiles keep their size on a wall of 18 m.
PLASTER = ('mv:T_Plaster_BaseColor.png', 3.0)
FIELDSTONE = ('mv:T_UnevenBrick_BaseColor.png', 2.4)
DRESSED = ('mv:T_Brick_BaseColor.png', 4.5)
PANTILES = ('mv:T_RoundTiles_BaseColor.png', 3.0)
# Bands of the trim sheets run their sheet's whole width and repeat along it: the rows y0..y1,
# the metres the sheet's width stands for along the band, and the band's width across. A face
# wider than that is cut into bands (`_banded`). The straw's strokes run down a roof's slope,
# its binding across it; the boards' grain runs up a wall.
STRAW_BAND = ('fp:T_Trim_Props_BaseColor.png', 0.008, 0.082, 1.4, 0.45)
BOARDS = ('mv:T_WoodTrim_BaseColor.png', 0.33, 0.6, 3.0, 0.9)
GLASS, GAP, SOOT = flat(30, 34, 40), flat(24, 20, 16), flat(20, 18, 17)
# The straw graded to the land's `thatch` tile (138 114 66 at its mean): weathered, not new.
THATCH_TINT = (0.47, 0.41, 0.33)
STRAW_TONES = (1.0, 0.86, 1.1, 0.93, 0.8, 1.04, 0.9, 1.14, 0.84)
# Shutters' paints.
SAGE, BLUE, OXBLOOD = flat(104, 122, 100), flat(84, 100, 120), flat(122, 60, 48)
SLATE = dict(tint=(0.56, 0.6, 0.66), hsv=(0.5, 0.12, 0.85))


def _b(p):
    """A point of the game's axes (+X the front, +Y the left, +Z up) in Blender's."""
    return (p[1], -p[0], p[2])


def _dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def _unit(a):
    n = math.sqrt(_dot(a, a)) or 1.0
    return tuple(x / n for x in a)


def _normal(pts):
    """A flat face's normal by Newell's sum: its corners run counter-clockwise round it."""
    n = [0.0, 0.0, 0.0]
    for i, p in enumerate(pts):
        q = pts[(i + 1) % len(pts)]
        n[0] += (p[1] - q[1]) * (p[2] + q[2])
        n[1] += (p[2] - q[2]) * (p[0] + q[0])
        n[2] += (p[0] - q[0]) * (p[1] + q[1])
    return _unit(n)


def _axes(n):
    """A face's picture axes: across it level, and up it (up the slope of a roof)."""
    if abs(n[2]) > 0.95:
        return (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)
    u = _unit((-n[1], n[0], 0.0))
    return u, (n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0])


def _uv(pts, sheet, n):
    u, v = _axes(n)
    pu, pv = [_dot(p, u) for p in pts], [_dot(p, v) for p in pts]
    if len(sheet) == 2:
        return [(a / sheet[1], -b / sheet[1]) for a, b in zip(pu, pv)]
    if len(sheet) == 5:
        _, y0, y1, along, across = sheet
        lo = min(pu)
        return [(b / along, y0 + (y1 - y0) * min(1.0, (a - lo) / across)) for a, b in zip(pu, pv)]
    # A rectangle of a sheet, as `box` lays it: the face's long side along the rectangle's,
    # stretched over all of it when the face is larger than the metres it stands for.
    _, (x0, y0, x1, y1), (long_m, short_m) = sheet
    a, b = (max(pu) - min(pu)) or 1e-6, (max(pv) - min(pv)) or 1e-6
    w, h = x1 - x0, y1 - y0
    fl, fs = min(1.0, max(a, b) / long_m), min(1.0, min(a, b) / short_m)
    out = []
    for qu, qv in zip(pu, pv):
        s, t = (qu - min(pu)) / a, (max(pv) - qv) / b
        along, cross = (s, t) if a >= b else (t, s)
        out.append((x0 + along * fl * w, y0 + cross * fs * h) if w >= h else (x0 + cross * fs * w, y0 + along * fl * h))
    return out


def faces(polys, sheet, away=None, **kw):
    """Flat faces of one sheet, each a list of corners in the game's axes; with `away`, a
    point each face's front is turned from (its corners reversed if they run the other way)."""
    verts, fs, uvs = [], [], []
    for pts in polys:
        n = _normal(pts)
        if away is not None:
            mid = [sum(p[k] for p in pts) / len(pts) for k in range(3)]
            if _dot(n, [mid[k] - away[k] for k in range(3)]) < 0:
                pts, n = pts[::-1], tuple(-c for c in n)
        fs.append(tuple(range(len(verts), len(verts) + len(pts))))
        verts += [_b(p) for p in pts]
        uvs.append(_uv(pts, sheet, n))
    return dict(verts=verts, faces=fs, uvs=uvs, tex=sheet[0], **kw)


def _banded(quad, width):
    """A quad (a0, a1, b1, b0: a0..a1 across, a0..b0 along) cut across into bands no wider
    than `width`, so that a band of a trim sheet covers each."""
    a0, a1, b1, b0 = quad
    n = max(1, math.ceil(math.dist(a0, a1) / width - 1e-6))
    lerp = (lambda p, q, t: tuple(p[k] + (q[k] - p[k]) * t for k in range(3)))
    return [[lerp(a0, a1, i / n), lerp(a0, a1, (i + 1) / n), lerp(b0, b1, (i + 1) / n), lerp(b0, b1, i / n)]
            for i in range(n)]


BOX_SIDES = ('-z', '+z', '+x', '+y', '-x', '-y')


def blk(lo, hi, sheet, skip=(), **kw):
    """An axis-aligned block in the game's axes, the faces `skip` names left out (a block on a
    wall has no back)."""
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    sides = {'-z': [(x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0)],
             '+z': [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)],
             '+x': [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)],
             '-x': [(x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)],
             '+y': [(x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1)],
             '-y': [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)]}
    return faces([sides[k] for k in BOX_SIDES if k not in skip], sheet, **kw)


def gbeam(a, b, w, sheet, d=None, **kw):
    """`beam` between two points of the game's axes."""
    return beam(_b(a), _b(b), w, sheet, d=d, **kw)


# A wall's own frame: s along it to the right of one who faces it from outside, d out of it,
# z up; `half` is the wall's distance from the middle.
BACK = {'+y': '-y', '-y': '+y', '+x': '-x', '-x': '+x'}


def wpt(side, half, s, d, z):
    return {'+y': (-s, half + d, z), '-y': (s, -half - d, z), '+x': (half + d, s, z), '-x': (-half - d, -s, z)}[side]


def wquad(side, half, s0, s1, z0, z1, sheet, d=0.0, **kw):
    """A face on a wall from s0 to s1 and z0 to z1, d out of it (cut into bands for a trim)."""
    q = [wpt(side, half, s0, d, z0), wpt(side, half, s1, d, z0), wpt(side, half, s1, d, z1), wpt(side, half, s0, d, z1)]
    return faces(_banded(q, sheet[4]) if len(sheet) == 5 else [q], sheet, **kw)


def wblk(side, half, s0, s1, d0, d1, z0, z1, sheet, **kw):
    """A block standing out of a wall, from d0 to d1 off it; its back left out."""
    a, b = wpt(side, half, s0, d0, z0), wpt(side, half, s1, d1, z1)
    return blk(tuple(map(min, a, b)), tuple(map(max, a, b)), sheet, skip=(BACK[side],) + tuple(kw.pop('skip', ())), **kw)


def window(side, half, s, z, w, h, frame=WOOD_DARK, shutters=None, sill=STONE, bars=False):
    """A window on a wall, its foot z: a frame standing out of the wall, the glass in it, a
    cross of glazing bars (or upright bars for a byre's opening), a stone sill, and shutters
    folded back against the wall either side when `shutters` is a tint."""
    f = 0.08
    p = [wblk(side, half, s - w / 2 - f, s + w / 2 + f, 0.0, 0.07, z - f, z + h + f, frame),
         wquad(side, half, s - w / 2, s + w / 2, z, z + h, WHITE, d=0.075, tint=GAP if bars else GLASS)]
    if bars:
        for k in range(1, 4):
            x = s - w / 2 + w * k / 4
            p.append(wblk(side, half, x - 0.04, x + 0.04, 0.075, 0.1, z, z + h, frame))
    else:
        p.append(wblk(side, half, s - 0.025, s + 0.025, 0.075, 0.1, z, z + h, frame))
        p.append(wblk(side, half, s - w / 2, s + w / 2, 0.075, 0.1, z + h * 0.58 - 0.025, z + h * 0.58 + 0.025, frame))
    if sill:
        p.append(wblk(side, half, s - w / 2 - f - 0.06, s + w / 2 + f + 0.06, 0.0, 0.15, z - f - 0.07, z - f, sill))
    if shutters:
        # Painted boards: a flat paint, a ledge across each.
        for k in (-1, 1):
            x0 = s + k * (w / 2 + f)
            x1 = x0 + k * w / 2
            p.append(wblk(side, half, min(x0, x1), max(x0, x1), 0.0, 0.04, z, z + h, WHITE, tint=shutters))
            for zz in (0.18, h - 0.26):
                p.append(wblk(side, half, min(x0, x1) + 0.03, max(x0, x1) - 0.03, 0.04, 0.06, z + zz, z + zz + 0.08, WHITE,
                              tint=tuple(c * 0.7 for c in shutters)))
    return p


def door(side, half, s, z, w, h, frame=WOOD_DARK, leaf=WOOD, tint=(0.62, 0.5, 0.42), step=STONE, split=False):
    """A door: two jambs and a lintel standing out of the wall, a leaf of four planks set back
    between them with two iron straps (a stable door: an upper and a lower leaf), a step."""
    f = 0.12
    p = [wblk(side, half, s - w / 2 - f, s - w / 2, 0.0, 0.1, z, z + h, frame),
         wblk(side, half, s + w / 2, s + w / 2 + f, 0.0, 0.1, z, z + h, frame),
         wblk(side, half, s - w / 2 - f, s + w / 2 + f, 0.0, 0.11, z + h, z + h + 0.16, frame)]
    shades = (1.0, 0.9, 0.96, 0.86, 1.0, 0.92)
    n = max(3, round(w / 0.3))
    for k in range(n):
        x0 = s - w / 2 + w * k / n
        p.append(wblk(side, half, x0, x0 + w / n, 0.0, 0.05, z, z + h, leaf, tint=tuple(c * shades[k % 6] for c in tint)))
    for zz in ((0.35, h * 0.47, h * 0.53, h - 0.45) if split else (0.4, h - 0.45)):
        p.append(wblk(side, half, s - w / 2 + 0.05, s + w / 2 - 0.05, 0.05, 0.07, z + zz, z + zz + 0.07, IRON, tint=IRON_DARK))
    if split:
        p.append(wblk(side, half, s - w / 2, s + w / 2, 0.05, 0.12, z + h * 0.49, z + h * 0.53, frame))
    if step:
        p.append(wblk(side, half, s - w / 2 - 0.2, s + w / 2 + 0.2, 0.0, 0.42, z - 0.35, z + 0.12, step))
    return p


def _straw(quads, sheet, **kw):
    """Thatch: quads (a foot's two corners, then the head's: a0, a1, b1, b0), each showing the
    straw band from its foot to its head (the strokes up the slope), facing up."""
    _, y0, y1, _, _ = sheet
    verts, fs, uvs = [], [], []
    for q in quads:
        uv = [(0.95, y0), (0.95, y1), (0.35, y1), (0.35, y0)]
        if _normal(q)[2] < 0:
            q, uv = q[::-1], uv[::-1]
        fs.append(tuple(range(len(verts), len(verts) + 4)))
        verts += [_b(c) for c in q]
        uvs.append(uv)
    return dict(verts=verts, faces=fs, uvs=uvs, tex=sheet[0], **kw)


def _pitch(hw, rise, t):
    """The slope k of a roof slab of thickness t whose underside rests on wall plates `hw` out
    from the ridge's line and whose top reaches `rise` over the plates at the ridge."""
    k = rise / hw
    for _ in range(30):
        k = (rise - t * math.sqrt(1.0 + k * k)) / hw
    return k


def gable_roof(L, hw, ze, zr, roof, t, o, v, cap=None):
    """A pitched roof along X over walls `hw` out from the ridge's line: two slabs (their tops
    of tiles or straw, their eaves' edge, the overhangs' undersides and the verges' edges),
    a ridge cap. The underside inside the walls is not made (nobody sees it); the gables'
    walls close it. Returns the parts and the underside's height at y = 0."""
    k = _pitch(hw, zr - ze, t)
    th = t * math.sqrt(1.0 + k * k)
    ye, x0, x1 = hw + o, -L / 2 - v, L / 2 + v
    zu = (lambda y: ze + (hw - abs(y)) * k)
    zt = (lambda y: zu(y) + th)
    sheet, kw = roof
    straw = len(sheet) == 5
    edge, ekw = (sheet, kw) if straw else (WOOD_DARK, {})
    # Thatch is laid in two courses, the upper's foot standing `lip` proud of the lower; its
    # straw runs up each course from its foot (the band's clean part, its binding left out),
    # and each band down the slope is a shade of its own, so that the roof reads as straw in
    # bundles and not as boards (a course every 0.8 m read as boards).
    n = 2 if straw else 1
    lip = 0.07 if straw else 0.0
    ys = [ye, ye * 0.45, 0.0] if straw else [ye, 0.0]
    p = []
    for s in (1, -1):
        if straw:
            for i in range(n):
                foot, head = ys[i], ys[i + 1]
                quad = [(x0, s * foot, zt(foot) + lip), (x1, s * foot, zt(foot) + lip), (x1, s * head, zt(head)),
                        (x0, s * head, zt(head))]
                for j, band in enumerate(_banded(quad, sheet[4])):
                    tone = STRAW_TONES[(7 * j + 3 * i + (s > 0)) % len(STRAW_TONES)]
                    p.append(_straw([band], sheet, **dict(kw, tint=tuple(c * tone for c in kw['tint']))))
                if i:
                    p.append(faces(_banded([(x0, s * foot, zt(foot)), (x1, s * foot, zt(foot)), (x1, s * foot, zt(foot) + lip),
                                            (x0, s * foot, zt(foot) + lip)], 0.7), edge, away=(0, 0, ze), **ekw))
        else:
            top = [(x0, s * ye, zt(ye)), (x1, s * ye, zt(ye)), (x1, 0.0, zr), (x0, 0.0, zr)]
            p.append(faces([top], sheet, away=(0, 0, -100), **kw))
        p.append(faces(_banded([(x0, s * ye, zu(ye)), (x1, s * ye, zu(ye)), (x1, s * ye, zt(ye) + lip),
                                (x0, s * ye, zt(ye) + lip)], 0.7), edge, away=(0, 0, ze), **ekw))
        under = [[(x0, s * hw, ze), (x1, s * hw, ze), (x1, s * ye, zu(ye)), (x0, s * ye, zu(ye))]]
        for e in (-1, 1):
            xa, xb = e * L / 2, e * (L / 2 + v)
            under.append([(xa, 0.0, zu(0)), (xb, 0.0, zu(0)), (xb, s * hw, ze), (xa, s * hw, ze)])
            p.append(faces([[(xb, s * ys[i + 1], zu(ys[i + 1])), (xb, s * ys[i], zu(ys[i])), (xb, s * ys[i], zt(ys[i]) + lip),
                             (xb, s * ys[i + 1], zt(ys[i + 1]))] for i in range(n)], edge, away=(0, 0, zr - 2), **ekw))
        p.append(faces(under, WOOD_DARK, away=(0, 0, zr + 100), tint=(0.75, 0.72, 0.7)))
    if cap:
        # A cap along the ridge: two slanted faces meeting over it, closed at the ends.
        c, h, csheet, ckw = cap
        a, b = zr - c * k + 0.02, zr + h
        for s in (1, -1):
            q = [(x0 - 0.05, s * c, a), (x1 + 0.05, s * c, a), (x1 + 0.05, 0.0, b), (x0 - 0.05, 0.0, b)]
            p.append(faces(_banded(q, csheet[4]) if len(csheet) == 5 else [q], csheet, away=(0, 0, zr - 1), **ckw))
        p.append(faces([[(e * (x1 + 0.05), -c, a), (e * (x1 + 0.05), c, a), (e * (x1 + 0.05), 0.0, b)] for e in (-1, 1)],
                       csheet, away=(0, 0, zr - 1), **ckw))
    return p, zu(0)


def house(L, W, plinth, eaves, ridge, walls, roof, upper=None, split=None, jetty=0.0, base=0.5, slab=0.2,
          overhang=0.45, verge=0.3, cap=None, openings=(), chimneys=(), frame=None):
    """A building of one or two storeys under a pitched roof along X, L by W at its walls, its
    floor `plinth` over the origin, its eaves and ridge `eaves` and `ridge` over the floor.
    `walls` is the sheet and grade of its walls (the lower storey's, to `split` over the floor,
    when `upper` is given: the upper storey's, standing `jetty` out over the long sides);
    plastered walls stand on a course of field stone `base` over the floor, down to the
    plinth's foot. `openings` are windows and doors (side, kind, along, foot, width, height,
    options); `chimneys` (x, y, w, d, top over the floor) rise through the roof; `frame` (a
    tint) puts the upper storey's timbers on it: posts, rails and braces."""
    P, E, R = plinth, plinth + eaves, plinth + ridge
    Z = P + split if upper else E
    hw = W / 2 + (jetty if upper else 0.0)
    p = []
    lower_sheet, lower_kw = walls
    stone_lower = lower_sheet is FIELDSTONE or lower_sheet is DRESSED

    def storey(z0, z1, sheet, kw, wy):
        for side, half, span in (('+y', wy, L / 2), ('-y', wy, L / 2), ('+x', L / 2, wy), ('-x', L / 2, wy)):
            p.append(wquad(side, half, -span, span, z0, z1, sheet, **kw))

    if stone_lower:
        storey(0.0, Z, lower_sheet, lower_kw, W / 2)
    else:
        storey(P + base, Z, lower_sheet, lower_kw, W / 2)
        # The course of field stone, a hand proud of the wall, and its top.
        storey(0.0, P + base, FIELDSTONE, {}, W / 2 + 0.04)
        q = 0.04
        p.append(faces([[(-L / 2 - q, -W / 2 - q, P + base), (L / 2 + q, -W / 2 - q, P + base), (L / 2, -W / 2, P + base),
                         (-L / 2, -W / 2, P + base)],
                        [(L / 2 + q, W / 2 + q, P + base), (-L / 2 - q, W / 2 + q, P + base), (-L / 2, W / 2, P + base),
                         (L / 2, W / 2, P + base)],
                        [(L / 2 + q, -W / 2 - q, P + base), (L / 2 + q, W / 2 + q, P + base), (L / 2, W / 2, P + base),
                         (L / 2, -W / 2, P + base)],
                        [(-L / 2 - q, W / 2 + q, P + base), (-L / 2 - q, -W / 2 - q, P + base), (-L / 2, -W / 2, P + base),
                         (-L / 2, W / 2, P + base)]], STONE, away=(0, 0, -100)))
    up_sheet, up_kw = upper if upper else walls
    if upper:
        storey(Z, E, up_sheet, up_kw, hw)
        if jetty:
            # The jetty: the upper storey's floor standing out over the long sides on joists.
            for s in (1, -1):
                p.append(faces([[(-L / 2, s * W / 2, Z), (L / 2, s * W / 2, Z), (L / 2, s * hw, Z), (-L / 2, s * hw, Z)]],
                               WOOD_DARK, away=(0, 0, Z + 10), tint=(0.8, 0.78, 0.76)))
                n = int(L / 0.6)
                for i in range(n + 1):
                    x = -L / 2 + 0.15 + (L - 0.3) * i / n
                    p.append(blk((x - 0.07, min(s * W / 2, s * hw), Z - 0.18), (x + 0.07, max(s * W / 2, s * hw), Z), WOOD_DARK,
                                 skip=('+z', '+y' if s < 0 else '-y')))
    roof_parts, zu0 = gable_roof(L, hw, E, R, roof, slab, overhang, verge, cap)
    p += roof_parts
    # The gables, up to the roof's underside.
    p.append(faces([[(e * L / 2, -e * hw, E), (e * L / 2, e * hw, E), (e * L / 2, 0.0, zu0)] for e in (1, -1)]
                   if len(up_sheet) != 5 else
                   [band for e in (1, -1) for band in _gable_bands(e * L / 2, hw, E, zu0, up_sheet[4])],
                   up_sheet, away=(0, 0, E), **up_kw))
    if frame:
        p += timbers(L, hw, Z, E, zu0, frame, [o[:3] + (P + o[3],) + o[4:] for o in openings])
    for c in chimneys:
        x, y, w, d, top = c
        p.append(blk((x - w / 2, y - d / 2, E - 0.5), (x + w / 2, y + d / 2, P + top - 0.15), FIELDSTONE, skip=('-z',)))
        p.append(blk((x - w / 2 - 0.08, y - d / 2 - 0.08, P + top - 0.15), (x + w / 2 + 0.08, y + d / 2 + 0.08, P + top), STONE))
        p.append(faces([[(x - w / 2 + 0.1, y - d / 2 + 0.1, P + top + 0.005), (x + w / 2 - 0.1, y - d / 2 + 0.1, P + top + 0.005),
                         (x + w / 2 - 0.1, y + d / 2 - 0.1, P + top + 0.005),
                         (x - w / 2 + 0.1, y + d / 2 - 0.1, P + top + 0.005)]],
                       WHITE, away=(0, 0, -100), tint=SOOT))
    for o in openings:
        side, kind, s, z, w, h = o[:6]
        opt = o[6] if len(o) > 6 else {}
        half = (hw if P + z >= Z else W / 2) if side in ('+y', '-y') else L / 2
        if kind == 'door':
            p += door(side, half, s, P + z, w, h, **opt)
        else:
            p += window(side, half, s, P + z, w, h, **opt)
    return p


def _gable_bands(x, hw, ze, zu0, width):
    """A gable's triangle cut into upright bands no wider than `width`, meeting at its peak."""
    n = max(1, math.ceil(hw / width - 1e-6))
    zt = (lambda y: ze + (zu0 - ze) * (1.0 - abs(y) / hw))
    out = []
    for i in range(n):
        for s in (1, -1):
            ya, yb = s * hw * i / n, s * hw * (i + 1) / n
            out.append([(x, ya, ze), (x, yb, ze), (x, yb, zt(yb)), (x, ya, zt(ya))])
    return out


def timbers(L, hw, z0, z1, zu0, tint, openings):
    """A timber frame on an upper storey's plaster: a sill beam and a wall plate, posts at the
    corners, beside the windows and between, a rail at the windows' feet, braces from the
    corner posts; on each gable a king post and two struts. Every timber stands 5 cm proud.
    `openings` give their feet as heights over the origin here."""
    p, d, t = [], 0.05, 0.13
    wood = dict(tint=tint)
    for side, half, span in (('+y', hw, L / 2), ('-y', hw, L / 2), ('+x', L / 2, hw), ('-x', L / 2, hw)):
        p.append(wblk(side, half, -span, span, 0.0, d, z0, z0 + 0.2, WOOD_DARK, **wood))
        p.append(wblk(side, half, -span, span, 0.0, d, z1 - 0.18, z1, WOOD_DARK, **wood))
        wins = [o for o in openings if o[0] == side and o[1] == 'window' and o[3] >= z0]
        posts = {-span + t / 2, span - t / 2}
        for o in wins:
            posts |= {o[2] - o[4] / 2 - 0.08 - t / 2, o[2] + o[4] / 2 + 0.08 + t / 2}
        # Posts between, no more than 1.4 m apart, where no window is.
        edges = sorted(posts)
        for a, b in zip(edges, edges[1:]):
            gap = b - a
            inside = any(a > o[2] - o[4] / 2 - 0.3 and b < o[2] + o[4] / 2 + 0.3 for o in wins)
            if gap > 1.6 and not inside:
                n = math.ceil(gap / 1.4)
                posts |= {a + gap * k / n for k in range(1, n)}
        for x in sorted(posts):
            p.append(wblk(side, half, x - t / 2, x + t / 2, 0.0, d, z0 + 0.2, z1 - 0.18, WOOD_DARK, **wood))
        rail = (z0 + z1) / 2 if not wins else min(o[3] for o in wins) - 0.25
        p.append(wblk(side, half, -span, span, 0.0, d * 0.8, rail - 0.07, rail + 0.07, WOOD_DARK, **wood))
        for e in (-1, 1):
            # A brace from the corner post's foot up to the plate, a metre and a half in.
            a = wpt(side, half, e * (span - t), d / 2, z0 + 0.2)
            b = wpt(side, half, e * (span - 1.5), d / 2, z1 - 0.18)
            if not any(abs(o[2] - e * (span - 0.8)) < o[4] / 2 + 0.9 for o in wins):
                p.append(gbeam(a, b, 0.12, WOOD_DARK, d=d, **wood))
    for e in (1, -1):
        side = '+x' if e > 0 else '-x'
        p.append(wblk(side, L / 2, -t / 2, t / 2, 0.0, d, z1, zu0 - 0.1, WOOD_DARK, **wood))
        for s in (1, -1):
            a = wpt(side, L / 2, s * hw * 0.62, d / 2, z1)
            b = wpt(side, L / 2, s * 0.1, d / 2, z1 + (zu0 - z1) * 0.7)
            p.append(gbeam(a, b, 0.12, WOOD_DARK, d=d, **wood))
    return p


def boarded(L, W, z0, z1, battens=0.9):
    """Battens over the joints of a boarded wall's bands, every `battens` metres along each
    side (a board wall of one band a face reads as one plank)."""
    p = []
    for side, half, span in (('+y', W / 2, L / 2), ('-y', W / 2, L / 2), ('+x', L / 2, W / 2), ('-x', L / 2, W / 2)):
        n = max(1, math.ceil(2 * span / battens - 1e-6))
        for k in range(1, n):
            x = -span + 2 * span * k / n
            # 16 cm: a batten of 10 cm is under two texels of a hero's atlas, and the bake's
            # fill gave some the colour of the island beside it (the mill's took the straw's).
            p.append(wblk(side, half, x - 0.08, x + 0.08, 0.0, 0.04, z0, z1, WOOD_DARK, skip=('-z', '+z')))
    return p


TILES_RED = (PANTILES, {})
TILES_DARK = (PANTILES, dict(tint=(0.72, 0.6, 0.56), hsv=(0.5, 0.85, 0.95)))
TILES_WARM = (PANTILES, dict(tint=(1.0, 0.92, 0.82)))
THATCH = (STRAW_BAND, dict(tint=THATCH_TINT))
TILE_CAP = (0.26, 0.17, PANTILES, dict(tint=(0.6, 0.5, 0.48)))
THATCH_CAP = (0.5, 0.28, STRAW_BAND, dict(tint=(0.34, 0.3, 0.24)))


def cottage():
    """A cottage of the Green (W10 5.3): 10 by 7 m, two storeys of warm plaster on a course of
    field stone, eaves at 5 m and ridge at 8 m, red clay tiles; the door in the middle of its
    front between two windows, three windows over them, shutters of a sage green, a chimney
    near the west gable."""
    w = dict(shutters=SAGE)
    o = [('+y', 'door', 0.0, 0.0, 1.1, 2.2),
         ('+y', 'window', -2.8, 0.9, 0.9, 1.1, w), ('+y', 'window', 2.8, 0.9, 0.9, 1.1, w),
         ('+y', 'window', -2.8, 3.3, 0.8, 1.0, w), ('+y', 'window', 0.0, 3.3, 0.8, 1.0, w),
         ('+y', 'window', 2.8, 3.3, 0.8, 1.0, w),
         ('-y', 'window', -2.4, 0.9, 0.9, 1.1, w), ('-y', 'window', 2.4, 0.9, 0.9, 1.1), ('-y', 'window', 0.0, 3.3, 0.8, 1.0, w),
         ('+x', 'window', 0.0, 3.4, 0.7, 0.9), ('+x', 'window', 1.3, 0.9, 0.8, 1.0, w), ('-x', 'window', 0.0, 3.4, 0.7, 0.9)]
    p = house(10.0, 7.0, 0.8, 5.0, 8.0, (PLASTER, {}), TILES_RED, cap=TILE_CAP, openings=o,
              chimneys=[(-3.4, -0.7, 0.8, 0.7, 8.9)])
    # A beam across the front and back at the upper floor, as the house's storeys are told.
    for side in ('+y', '-y'):
        p.append(wblk(side, 3.5, -5.0, 5.0, 0.0, 0.06, 0.8 + 2.85, 0.8 + 3.0, WOOD_DARK))
    return p


def cottage_b():
    """The Green's second cottage, so that two side by side are not copies: the same box, its
    ground storey of field stone to 2.7 m, an upper storey of pale plaster in a dark timber
    frame standing a hand out over the long sides (the door off the middle under it), darker
    tiles, shutters of a dull red, a chimney near the east gable."""
    w = dict(shutters=OXBLOOD)
    o = [('+y', 'door', -2.6, 0.0, 1.1, 2.2), ('+y', 'window', 0.4, 0.9, 1.3, 1.1, w), ('+y', 'window', 3.0, 0.9, 0.8, 1.1, w),
         ('+y', 'window', -2.6, 3.3, 0.8, 1.0), ('+y', 'window', 0.6, 3.3, 0.8, 1.0), ('+y', 'window', 3.0, 3.3, 0.8, 1.0),
         ('-y', 'window', 1.8, 0.9, 0.9, 1.1, w), ('-y', 'window', -1.6, 3.3, 0.8, 1.0),
         ('+x', 'window', -1.2, 0.9, 0.8, 1.0, w), ('-x', 'window', 0.0, 3.4, 0.7, 0.9)]
    p = house(10.0, 7.0, 0.8, 5.0, 8.0, (FIELDSTONE, {}), TILES_DARK, upper=(PLASTER, dict(hsv=(0.5, 0.75, 1.08))),
              split=2.7, jetty=0.25, cap=TILE_CAP, openings=o, chimneys=[(3.3, 0.6, 0.8, 0.7, 8.8)],
              frame=(0.55, 0.5, 0.48))
    return p


def hood(side, half, s, z, w, out=0.75, rise=0.3, tiles=TILES_RED):
    """A small roof of tiles over a door: a slab leaning out from the wall, its edges, two
    brackets under it."""
    sheet, kw = tiles
    top = [wpt(side, half, s + w / 2, 0.0, z + rise), wpt(side, half, s - w / 2, 0.0, z + rise),
           wpt(side, half, s - w / 2, out, z), wpt(side, half, s + w / 2, out, z)]
    low = [(x, y, zz - 0.08) for x, y, zz in top]
    p = [faces([top], sheet, away=wpt(side, half, s, -2.0, z - 2.0), **kw),
         faces([low], WOOD_DARK, away=wpt(side, half, s, 2.0, z + 3.0)),
         faces([[low[2], low[3], top[3], top[2]], [low[1], low[2], top[2], top[1]], [low[3], low[0], top[0], top[3]]],
               WOOD_DARK, away=wpt(side, half, s, 0.0, z))]
    for e in (-1, 1):
        x = s + e * (w / 2 - 0.12)
        p.append(gbeam(wpt(side, half, x, 0.03, z - 0.5), wpt(side, half, x, out - 0.12, z - 0.06), 0.08, WOOD_DARK))
    return p


def farmhouse():
    """A farm's house (W10 5.5): 12 by 7 m, eaves 5.5 m and ridge 9 m, its ground storey of field
    stone, its upper storey a timber frame over warm plaster standing out over the long sides,
    red tiles, two chimneys; the door in the middle of the yard's side under a small roof."""
    w = dict(shutters=BLUE)
    o = [('+y', 'door', 0.0, 0.0, 1.2, 2.2), ('+y', 'window', -3.6, 0.9, 1.0, 1.2, w), ('+y', 'window', -1.8, 0.9, 0.9, 1.2, w),
         ('+y', 'window', 2.0, 0.9, 1.0, 1.2, w), ('+y', 'window', 4.0, 0.9, 0.9, 1.2, w),
         ('+y', 'window', -4.0, 3.7, 0.9, 1.1), ('+y', 'window', -1.4, 3.7, 0.9, 1.1), ('+y', 'window', 1.4, 3.7, 0.9, 1.1),
         ('+y', 'window', 4.0, 3.7, 0.9, 1.1),
         ('-y', 'window', -3.0, 0.9, 0.9, 1.2, w), ('-y', 'window', 2.6, 0.9, 0.9, 1.2, w), ('-y', 'window', -2.0, 3.7, 0.9, 1.1),
         ('-y', 'window', 2.0, 3.7, 0.9, 1.1),
         ('+x', 'window', 0.0, 3.8, 0.8, 1.0), ('+x', 'window', 0.0, 0.9, 0.9, 1.1, w), ('-x', 'window', 0.0, 3.8, 0.8, 1.0)]
    p = house(12.0, 7.0, 0.6, 5.5, 9.0, (FIELDSTONE, dict(tint=(1.02, 0.98, 0.92))), TILES_WARM, upper=(PLASTER, {}),
              split=3.0, jetty=0.3, cap=TILE_CAP, openings=o,
              chimneys=[(-4.6, 0.6, 0.9, 0.8, 9.9), (4.4, -0.7, 0.8, 0.7, 9.6)], frame=(0.5, 0.45, 0.42))
    p += hood('+y', 3.5, 0.0, 0.6 + 2.4, 1.9, out=0.85, tiles=TILES_WARM)
    return p


def byre():
    """A farm's byre or stable (W10 5.5): 10 by 6 m, eaves 3 m and ridge 5.5 m, field stone under
    a thick thatch; a stable door of two leaves and a cart's wider door on the yard's side, small
    barred openings, a loft door in the east gable."""
    o = [('+y', 'door', -2.4, 0.0, 1.3, 2.1, dict(split=True)), ('+y', 'door', 2.2, 0.0, 2.2, 2.3, dict(step=None)),
         ('+y', 'window', 0.0, 1.3, 0.7, 0.5, dict(bars=True, sill=None)),
         ('-y', 'window', -2.5, 1.3, 0.7, 0.5, dict(bars=True, sill=None)),
         ('-y', 'window', 2.5, 1.3, 0.7, 0.5, dict(bars=True, sill=None)),
         ('+x', 'door', 0.0, 3.0, 1.0, 1.2, dict(step=None)), ('-x', 'window', 0.0, 1.3, 0.7, 0.5, dict(bars=True, sill=None))]
    return house(10.0, 6.0, 0.6, 3.0, 5.5, (FIELDSTONE, dict(tint=(1.04, 0.98, 0.9))), THATCH, slab=0.4, overhang=0.55,
                 verge=0.3, cap=THATCH_CAP, openings=o)


def barn():
    """A farm's barn (W10 5.5): 18 by 9 m, eaves 6 m and ridge 9 m, upright boards of dark timber
    with battens on a plinth of field stone, a thick thatch; great double doors in the middle of
    the yard's side (a cart drives through), a smaller pair opposite, a door to the side and a
    hay door high in each gable."""
    P, plinth_top = 1.3, 1.3 + 0.8
    p = house(18.0, 9.0, P, 6.0, 9.0, (BOARDS, dict(tint=(0.86, 0.8, 0.76))), THATCH, slab=0.42, overhang=0.6, verge=0.35,
              cap=THATCH_CAP, base=0.8)
    # The plinth: field stone to 0.8 m over the floor, under the boards (house() put plastered
    # walls' stone course there; boards stand on it the same way).
    p += boarded(18.0, 9.0, plinth_top, P + 6.0)
    for side, s, w, h in (('+y', 0.0, 4.2, 4.6), ('-y', 0.0, 3.4, 4.0)):
        p += double_door(side, 4.5, s, P, w, h)
    p += door('+y', 4.5, 6.2, P + 0.0, 1.1, 2.2)
    p += door('+y', 4.5, -6.2, P + 0.0, 1.1, 2.2)
    for side in ('+x', '-x'):
        p += door(side, 9.0, 0.0, P + 6.3, 1.4, 1.5, step=None)
    return p


def double_door(side, half, s, z, w, h):
    """A barn's great door: a frame, two leaves of planks with ledges and a brace each, standing
    shut over the opening."""
    f = 0.18
    p = [wblk(side, half, s - w / 2 - f, s - w / 2, 0.0, 0.12, z, z + h, WOOD_DARK),
         wblk(side, half, s + w / 2, s + w / 2 + f, 0.0, 0.12, z, z + h, WOOD_DARK),
         wblk(side, half, s - w / 2 - f, s + w / 2 + f, 0.0, 0.13, z + h, z + h + 0.25, WOOD_DARK)]
    for e in (-1, 1):
        a, b = (s - w / 2, s) if e < 0 else (s, s + w / 2)
        p.append(wquad(side, half, a, b, z + 0.05, z + h, BOARDS, d=0.06, tint=(0.78, 0.66, 0.54)))
        for zz in (0.5, h / 2, h - 0.6):
            p.append(wblk(side, half, a + 0.08, b - 0.08, 0.06, 0.11, z + zz, z + zz + 0.16, WOOD_DARK))
        p.append(gbeam(wpt(side, half, a + 0.15, 0.085, z + 0.6), wpt(side, half, b - 0.15, 0.085, z + h / 2), 0.13, WOOD_DARK,
                       d=0.05))
    return p


def mill_house():
    """The mill's house (W10 5.4): 12 by 9 m, eaves 6 m and ridge 10 m, a storey of field stone
    and over it a storey of dark boards with battens, a thick thatch; its door on +Y (the
    yard: the house's north-west wall, placed half round from its box), small windows, a loft
    door in the east gable under a hoist beam with its rope; on -Y, where the wheel turns in
    the race, the axle's bearing and the axle's end through the wall."""
    P, E = 1.5, 6.0
    bars = dict(bars=True, sill=None)
    o = [('+y', 'door', -1.5, 0.0, 1.6, 2.3), ('+y', 'window', 2.4, 1.0, 0.8, 0.8, bars),
         ('+y', 'window', -4.2, 1.0, 0.8, 0.8, bars),
         ('+y', 'window', -1.5, 3.9, 0.9, 1.0), ('+y', 'window', 2.8, 3.9, 0.9, 1.0),
         ('-y', 'window', -3.6, 1.2, 0.7, 0.7, bars), ('-y', 'window', 3.6, 3.9, 0.9, 1.0), ('-y', 'window', -2.4, 3.9, 0.9, 1.0),
         ('-x', 'window', 0.0, 1.1, 0.8, 0.8, bars), ('-x', 'window', 0.0, 4.2, 0.9, 1.0),
         ('+x', 'window', -2.4, 1.1, 0.8, 0.8, bars),
         ('+x', 'door', 0.0, 6.3, 1.2, 1.4, dict(step=None))]
    p = house(12.0, 9.0, P, E, 10.0, (FIELDSTONE, dict(tint=(0.98, 0.95, 0.92))), THATCH,
              upper=(BOARDS, dict(tint=(0.8, 0.74, 0.7))),
              split=3.0, slab=0.45, overhang=0.6, verge=0.35, cap=THATCH_CAP, openings=o)
    p += boarded(12.0, 9.0, P + 3.0, P + E)
    # A beam under the boards, where the timber storey stands on the stone one.
    for side, half, span in (('+y', 4.5, 6.0), ('-y', 4.5, 6.0), ('+x', 6.0, 4.5), ('-x', 6.0, 4.5)):
        p.append(wblk(side, half, -span, span, 0.0, 0.08, P + 2.86, P + 3.06, WOOD_DARK))
    # The hoist: a beam out of the east gable over the loft door, a rope and a hook.
    z = P + 8.5
    p.append(blk((5.2, -0.12, z - 0.12), (7.3, 0.12, z + 0.12), WOOD_DARK))
    p.append(gbeam((6.0, 0.0, z - 0.12), (5.9, 0.0, z - 1.0), 0.1, WOOD_DARK))
    p.append(rod(_b((7.1, 0.0, z - 0.12)), _b((7.1, 0.0, P + 6.0)), 0.02, ROPE, n=4))
    p.append(blk((7.04, -0.06, P + 5.82), (7.16, 0.06, P + 6.0), IRON, tint=IRON_DARK))
    # The wheel's side: a stone bearing on the wall and the axle's end through it.
    axle = P + 0.28
    p.append(wblk('-y', 4.5, -0.45, 0.45, 0.0, 0.35, axle - 0.5, axle + 0.35, STONE))
    p.append(rod(_b((0.0, -4.5, axle)), _b((0.0, -5.4, axle)), 0.12, IRON, n=8, tint=IRON_DARK))
    return p


def shifted(parts, d):
    """Parts moved by d (the game's axes): a tower made about the origin, stood beside another."""
    b = _b(d)
    for p in parts:
        m = p.get('move', (0.0, 0.0, 0.0))
        p['move'] = (m[0] + b[0], m[1] + b[1], m[2] + b[2])
    return parts


def pyramid(half, ze, zr, roof, o=0.35, t=0.18):
    """A pyramid roof over a square tower `half` out from its middle: four slopes of `roof`
    from eaves `o` out to a point at zr, their edges, the overhang's underside, a finial."""
    sheet, kw = roof
    k = (zr - ze) / half
    h, zu = half + o, ze - o * k
    th = t * math.sqrt(1.0 + k * k)
    c = [(-h, -h), (h, -h), (h, h), (-h, h)]
    p = [faces([[(c[i][0], c[i][1], zu + th), (c[(i + 1) % 4][0], c[(i + 1) % 4][1], zu + th), (0.0, 0.0, zr)] for i in range(4)],
               sheet, away=(0, 0, ze - 10), **kw),
         faces([[(c[i][0], c[i][1], zu), (c[(i + 1) % 4][0], c[(i + 1) % 4][1], zu),
                 (c[(i + 1) % 4][0], c[(i + 1) % 4][1], zu + th),
                 (c[i][0], c[i][1], zu + th)] for i in range(4)], STONE, away=(0, 0, zu + th / 2)),
         faces([[(c[i][0] * half / h, c[i][1] * half / h, ze), (c[(i + 1) % 4][0] * half / h, c[(i + 1) % 4][1] * half / h, ze),
                 (c[(i + 1) % 4][0], c[(i + 1) % 4][1], zu), (c[i][0], c[i][1], zu)] for i in range(4)], WOOD_DARK,
               away=(0, 0, zr + 10), tint=(0.7, 0.68, 0.66)),
         cylinder(0.07, zr - 0.2, zr + 0.55, IRON, n=6, tint=IRON_DARK),
         cylinder(0.15, zr + 0.3, zr + 0.42, IRON, n=6, r1=0.1, tint=IRON_DARK)]
    return p


def tower(half, top, plinth, sides, slits=(), door_side=None, stone=(DRESSED, {})):
    """A square tower `half` out from its middle, from its foot to `top`: dressed stone on a
    proud plinth with a sloped top, a string course, arrow slits (side, along, foot, height),
    a door of planks in a stone surround on `door_side`. `sides` are the faces it is seen on
    (a face against a wall is still made: the wall stands in front of it)."""
    sheet, kw = stone
    P = plinth
    p = []
    for side in sides:
        # The bands round the corners on the Y faces only: blocks of two faces that overlapped
        # at a corner left faces in one plane there.
        e = 1.0 if side in ('+y', '-y') else 0.0
        p.append(wquad(side, half, -half, half, 0.0, top, sheet, **kw))
        p.append(wblk(side, half, -half - 0.14 * e, half + 0.14 * e, 0.0, 0.14, 0.0, P + 0.55, STONE))
        p.append(faces([[wpt(side, half, -half - 0.14 * e, 0.14, P + 0.55), wpt(side, half, half + 0.14 * e, 0.14, P + 0.55),
                         wpt(side, half, half, 0.0, P + 0.75), wpt(side, half, -half, 0.0, P + 0.75)]], STONE,
                       away=wpt(side, half, 0.0, -2.0, P)))
        p.append(wblk(side, half, -half - 0.1 * e, half + 0.1 * e, 0.0, 0.1, P + 5.0, P + 5.22, STONE))
    for side, s, z, h in slits:
        p.append(wblk(side, half, s - 0.2, s + 0.2, 0.0, 0.06, P + z - 0.12, P + z + h + 0.12, STONE))
        p.append(wquad(side, half, s - 0.07, s + 0.07, P + z, P + z + h, WHITE, d=0.065, tint=GAP))
    if door_side:
        p += door(door_side, half, 0.0, P, 1.2, 2.3, frame=STONE, leaf=WOOD_DARK, tint=(0.9, 0.86, 0.82))
        p.append(wblk(door_side, half, -0.95, 0.95, 0.0, 0.14, P + 2.46, P + 2.8, STONE))
    return p


def arch(x0, x1, y, spring, crown, depth, ring=0.4):
    """A segmental arch from x0 to x1 springing at `spring` and rising to `crown`, through a
    head `depth` thick (y - depth/2 .. y + depth/2) whose underside is at `crown`: the arch's
    underside, the head's face filled down to it either side, and a ring of voussoirs standing
    a hand proud on each face."""
    c, r = (x1 - x0) / 2, crown - spring
    R = (c * c + r * r) / (2 * r)
    zc, a0 = crown - R, math.asin(c / R)
    n = 10
    pts = [((x0 + x1) / 2 + R * math.sin(-a0 + 2 * a0 * i / n), zc + R * math.cos(-a0 + 2 * a0 * i / n)) for i in range(n + 1)]
    ya, yb = y - depth / 2, y + depth / 2
    p = [faces([[(pts[i][0], ya, pts[i][1]), (pts[i + 1][0], ya, pts[i + 1][1]), (pts[i + 1][0], yb, pts[i + 1][1]),
                 (pts[i][0], yb, pts[i][1])] for i in range(n)], DRESSED, away=(0, y, crown + 5))]
    for yy in (ya, yb):
        out = -1 if yy == ya else 1
        p.append(faces([[(pts[i][0], yy, pts[i][1]), (pts[i + 1][0], yy, pts[i + 1][1]), (pts[i + 1][0], yy, crown + 0.001),
                         (pts[i][0], yy, crown + 0.001)] for i in range(n)], DRESSED, away=(0, yy - out, crown)))
        rk = R + ring
        p.append(faces([[(pts[i][0], yy + out * 0.04, pts[i][1]), (pts[i + 1][0], yy + out * 0.04, pts[i + 1][1]),
                         ((x0 + x1) / 2 + rk * math.sin(-a0 + 2 * a0 * (i + 1) / n), yy + out * 0.04,
                          zc + rk * math.cos(-a0 + 2 * a0 * (i + 1) / n)),
                         ((x0 + x1) / 2 + rk * math.sin(-a0 + 2 * a0 * i / n), yy + out * 0.04,
                          zc + rk * math.cos(-a0 + 2 * a0 * i / n))]
                        for i in range(n)], ASHLAR, away=(0, yy - out, zc), tint=(1.08, 1.05, 1.0)))
    return p


def gatehouse():
    """The monastery's gate (W10 5.9): two towers 5 by 5 m either side of an opening 4 m wide,
    9 m to their eaves under pyramid roofs of slate to 12 m, and over the opening a head the
    wall's thickness deep from 5 to 9 m with a segmental arch under it; dressed stone, a
    string course, arrow slits, a coping. The origin is the opening's middle; +X along the
    wall; the same seen from outside and from the court (the leaves are the dressing's)."""
    P = 1.0
    p = []
    for e in (-1, 1):
        outer = '+x' if e > 0 else '-x'
        t = tower(2.5, P + 9.0, P, ('+y', '-y', '+x', '-x'),
                  slits=[('+y', 0.0, 2.6, 1.1), ('-y', 0.0, 2.6, 1.1), ('+y', 0.0, 6.3, 1.0), ('-y', 0.0, 6.3, 1.0),
                         (outer, 1.3, 6.3, 1.0), (outer, -1.3, 6.3, 1.0)])
        # A corbelled cornice under the eaves.
        for side in ('+y', '-y', '+x', '-x'):
            w = 2.72 if side in ('+y', '-y') else 2.5
            t.append(wblk(side, 2.5, -w, w, 0.0, 0.22, P + 8.7, P + 9.0, STONE))
            for k in range(6):
                s = -2.1 + 0.84 * k
                t.append(wblk(side, 2.5, s - 0.12, s + 0.12, 0.0, 0.2, P + 8.35, P + 8.7, STONE))
        t += pyramid(2.5, P + 9.0, P + 12.0, (PANTILES, SLATE))
        p += shifted(t, (e * 4.5, 0.0, 0.0))
    # The head over the opening, its faces from the arch's crown up, its top a coping.
    p.append(faces([[(-2.0, s * 0.6, P + 5.0), (2.0, s * 0.6, P + 5.0), (2.0, s * 0.6, P + 8.8), (-2.0, s * 0.6, P + 8.8)]
                    for s in (1, -1)], DRESSED, away=(0, 0, P + 7)))
    p.append(blk((-2.0, -0.72, P + 8.8), (2.0, 0.72, P + 9.05), STONE, skip=('-x', '+x')))
    p += arch(-2.0, 2.0, 0.0, P + 4.2, P + 5.0, 1.2)
    return p


def watch_tower():
    """A pass's watch tower (W10 4.2): 5 by 5 m, its top 11 m over its ground with a parapet
    0.5 m thick and 1 m high standing out over the faces on corbels, merlons on it; dressed
    stone gone grey, a plinth, a string course, arrow slits, a shut door on +Y (the valley's
    side; its outer face is on the pass wall's inner face). The beacon is the dressing's, on
    its top. The origin is the tower's middle, its top `plinth` + 11 m over it."""
    P = 1.0
    grey = (DRESSED, dict(tint=(0.92, 0.94, 0.98), hsv=(0.5, 0.8, 1.0)))
    p = tower(2.5, P + 11.0, P, ('+y', '-y', '+x', '-x'),
              slits=[('+y', -1.2, 4.0, 1.1), ('+y', 1.2, 7.5, 1.1), ('-y', 0.0, 7.5, 1.1), ('+x', 0.0, 4.0, 1.1),
                     ('+x', 0.0, 8.0, 1.1), ('-x', 0.0, 4.0, 1.1), ('-x', 0.0, 8.0, 1.1)],
              door_side='+y', stone=grey)
    ho, hi, z0, z1 = 2.8, 2.3, P + 11.0, P + 12.0
    for side in ('+y', '-y', '+x', '-x'):
        # The parapet's outer face, its inner face, its top; the corbels under it.
        p.append(wquad(side, ho, -ho, ho, z0 - 0.35, z1, *grey[:1], **grey[1]))
        q = [wpt(side, hi, -hi, 0.0, z0), wpt(side, hi, hi, 0.0, z0), wpt(side, hi, hi, 0.0, z1), wpt(side, hi, -hi, 0.0, z1)]
        p.append(faces([q], grey[0], away=wpt(side, hi, 0.0, 3.0, z0), **grey[1]))
        p.append(faces([[wpt(side, hi, -hi, 0.0, z1), wpt(side, hi, hi, 0.0, z1), wpt(side, ho, ho, 0.0, z1),
                         wpt(side, ho, -ho, 0.0, z1)]], STONE, away=(0, 0, z0)))
        p.append(faces([[wpt(side, 2.5, -2.5, 0.0, z0 - 0.35), wpt(side, 2.5, 2.5, 0.0, z0 - 0.35),
                         wpt(side, ho, ho, 0.0, z0 - 0.35),
                         wpt(side, ho, -ho, 0.0, z0 - 0.35)]], STONE, away=(0, 0, z0 + 5)))
        for k in range(7):
            s = -2.1 + 0.7 * k
            p.append(wblk(side, 2.5, s - 0.13, s + 0.13, 0.0, 0.3, z0 - 0.95, z0 - 0.35, STONE))
        # Merlons low enough that the beacon's basket shows over them from the road (W14 raised
        # it over the parapet for that); the X faces' stop at the Y faces' corner merlons.
        c = ho if side in ('+y', '-y') else hi
        for s0, s1 in ((-c, -1.75), (-0.5, 0.5), (1.75, c)):
            a, b = wpt(side, hi, s0, 0.0, z1), wpt(side, ho, s1, 0.0, z1 + 0.35)
            p.append(blk(tuple(map(min, a, b)), tuple(map(max, a, b)), grey[0], skip=('-z',), **grey[1]))
    # The top the beacon stands on.
    p.append(faces([[(-hi, -hi, z0), (hi, -hi, z0), (hi, hi, z0), (-hi, hi, z0)]], STONE, away=(0, 0, z0 - 5),
                   tint=(0.8, 0.78, 0.76)))
    return p


# The Dungeon's own stone (the `dng_block` tile is the village kit's brick sheet cooled: 98 94
# 91 at its mean), its pale ashlar and its dark trim.
DNG = (DRESSED, dict(tint=(0.42, 0.47, 0.575)))
DNG_PALE = (DRESSED, dict(hsv=(0.5, 0.3, 1.25), tint=(0.95, 0.96, 1.0)))
DNG_TRIM = dict(tint=(0.42, 0.43, 0.5))


def dungeon_front():
    """The Dungeon's door at the Old Quarry (W10 5.6): a front of the Dungeon's dark stone 14 m
    wide, 4 m deep and 9 m high from its sill, two piers either side of an opening 4 by 5 m
    under a round arch whose voussoirs are dark and pale by turns with a keystone standing
    out, pilasters, a deep cornice and a raised crown over the arch. The opening is left open
    onto the land's dark mouth half a metre behind the face. The origin is the front's
    middle at its foot; its face is on +Y."""
    P, top, yf, ym = 1.0, 10.0, 2.0, 1.5
    sheet, kw = DNG
    R, zc = 2.0, P + 3.0
    n = 11
    ang = [math.pi - math.pi * i / n for i in range(n + 1)]
    intr = [(R * math.cos(a), zc + R * math.sin(a)) for a in ang]
    p = [faces([[(-7.0, yf, 0.0), (-2.0, yf, 0.0), (-2.0, yf, top), (-7.0, yf, top)],
                [(2.0, yf, 0.0), (7.0, yf, 0.0), (7.0, yf, top), (2.0, yf, top)],
                [(-2.0, yf, P + 5.0), (2.0, yf, P + 5.0), (2.0, yf, top), (-2.0, yf, top)]] +
               [[(intr[i][0], yf, intr[i][1]), (intr[i + 1][0], yf, intr[i + 1][1]), (intr[i + 1][0], yf, P + 5.001),
                 (intr[i][0], yf, P + 5.001)] for i in range(n)], sheet, away=(0, 0, 4), **kw),
         faces([[(e * 7.0, -2.0, 0.0), (e * 7.0, yf, 0.0), (e * 7.0, yf, top), (e * 7.0, -2.0, top)] for e in (1, -1)] +
               [[(-7.0, -2.0, 0.0), (7.0, -2.0, 0.0), (7.0, -2.0, top), (-7.0, -2.0, top)]], sheet, away=(0, 0, 4), **kw),
         faces([[(-7.0, -2.0, top), (7.0, -2.0, top), (7.0, yf, top), (-7.0, yf, top)]], STONE, away=(0, 0, 0), **DNG_TRIM)]
    # The opening's jambs and the arch's underside, back to the dark mouth: each face turned
    # from a point inside the stone beside it.
    for e in (1, -1):
        p.append(faces([[(e * 2.0, ym, 0.0), (e * 2.0, yf, 0.0), (e * 2.0, yf, zc), (e * 2.0, ym, zc)]], sheet,
                       away=(e * 4.0, 1.75, zc), **kw))
    for i in range(n):
        am = (ang[i] + ang[i + 1]) / 2
        p.append(faces([[(intr[i][0], ym, intr[i][1]), (intr[i + 1][0], ym, intr[i + 1][1]), (intr[i + 1][0], yf, intr[i + 1][1]),
                         (intr[i][0], yf, intr[i][1])]], sheet,
                       away=(2 * R * math.cos(am), 1.75, zc + 2 * R * math.sin(am)), **kw))
    # The plinth either side of the opening, and along the sides.
    for x0, x1 in ((-7.15, -2.0), (2.0, 7.15)):
        p.append(blk((x0, yf, 0.0), (x1, yf + 0.15, P + 0.5), STONE, skip=('-y', '-z'), **DNG_TRIM))
    for e in (1, -1):
        side = '+x' if e > 0 else '-x'
        p.append(wblk(side, 7.0, -2.0, yf, 0.0, 0.15, 0.0, P + 0.5, STONE, **DNG_TRIM) if e > 0 else
                 wblk(side, 7.0, -yf, 2.0, 0.0, 0.15, 0.0, P + 0.5, STONE, **DNG_TRIM))
    # Pilasters, the cornice, the crown over the arch.
    for x0, x1 in ((-7.0, -6.2), (-3.0, -2.0), (2.0, 3.0), (6.2, 7.0)):
        p.append(blk((x0, yf, P + 0.5), (x1, yf + 0.15, P + 8.4), STONE, skip=('-y', '-z', '+z'), **DNG_TRIM))
    p.append(blk((-7.3, yf, P + 8.4), (7.3, yf + 0.35, P + 8.8), STONE, skip=('-y',), **DNG_TRIM))
    p.append(blk((-7.2, yf, P + 8.8), (7.2, yf + 0.2, top), STONE, skip=('-y', '+z'), **DNG_TRIM))
    for e in (1, -1):
        p.append(blk((min(e * 7.0, e * 7.3), -2.0, P + 8.4), (max(e * 7.0, e * 7.3), yf, P + 8.8), STONE,
                     skip=('-x' if e > 0 else '+x', '+y'), **DNG_TRIM))
    p.append(blk((-3.2, 1.0, top), (3.2, yf, top + 1.3), sheet, skip=('-z',), **kw))
    p.append(blk((-3.4, 0.9, top + 1.3), (3.4, yf + 0.15, top + 1.55), STONE, skip=(), **DNG_TRIM))
    p.append(blk((-2.6, yf, top + 0.3), (2.6, yf + 0.06, top + 1.0), DNG_PALE[0], skip=('-y',), **DNG_PALE[1]))
    # The voussoirs, dark and pale by turns, standing a hand proud; the keystone further.
    for i in range(n):
        a0, a1 = ang[i], ang[i + 1]
        key = i == n // 2
        r1 = R + (1.25 if key else 0.8)
        pr = 0.3 if key else 0.18
        q = [(R * math.cos(a0), zc + R * math.sin(a0)), (R * math.cos(a1), zc + R * math.sin(a1)),
             (r1 * math.cos(a1), zc + r1 * math.sin(a1)), (r1 * math.cos(a0), zc + r1 * math.sin(a0))]
        stone = DNG_PALE if i % 2 == 0 else DNG
        y1 = yf + pr
        p.append(faces([[(q[0][0], y1, q[0][1]), (q[1][0], y1, q[1][1]), (q[2][0], y1, q[2][1]), (q[3][0], y1, q[3][1])],
                        [(q[0][0], yf, q[0][1]), (q[1][0], yf, q[1][1]), (q[1][0], y1, q[1][1]), (q[0][0], y1, q[0][1])],
                        [(q[3][0], yf, q[3][1]), (q[2][0], yf, q[2][1]), (q[2][0], y1, q[2][1]), (q[3][0], y1, q[3][1])],
                        [(q[0][0], yf, q[0][1]), (q[3][0], yf, q[3][1]), (q[3][0], y1, q[3][1]), (q[0][0], y1, q[0][1])],
                        [(q[1][0], yf, q[1][1]), (q[2][0], yf, q[2][1]), (q[2][0], y1, q[2][1]), (q[1][0], y1, q[1][1])]],
                       stone[0],
                       away=((R + r1) / 2 * math.cos((a0 + a1) / 2), yf - 1.0, zc + (R + r1) / 2 * math.sin((a0 + a1) / 2)),
                       **stone[1]))
    return p


def mill_bridge():
    """The mill bridge at the pond's head (W10 5.7): over the land's deck (19.8 by 5.2 m, its top
    walked) and its two parapets (0.6 m thick, 1.1 m high) a bridge of dressed stone: the deck
    paved with field stone exactly at the deck's top, the parapets under a coping, a course
    along the deck's sides, and under it a flat segmental arch of 14 m with a ring of
    voussoirs, springing at the water and rising to the deck's underside, its abutments going
    down into the banks. The origin is the deck's middle 3 m under its top."""
    Z, L, hw, pin = 3.0, 9.9, 2.61, 2.02
    p = [faces([[(-L, -pin, Z), (L, -pin, Z), (L, pin, Z), (-L, pin, Z)]], FIELDSTONE, away=(0, 0, 0), tint=(1.1, 1.06, 1.0))]
    for e in (1, -1):
        y0, y1 = sorted((e * pin, e * hw))
        p.append(blk((-L, y0, Z), (L, y1, Z + 0.95), DRESSED, skip=('-z', '+z')))
        p.append(blk((-L - 0.05, y0 - 0.05, Z + 0.95), (L + 0.05, y1 + 0.05, Z + 1.12), STONE, skip=()))
        yc0, yc1 = sorted((e * hw, e * (hw + 0.1)))
        p.append(blk((-L - 0.05, yc0, Z - 0.3), (L + 0.05, yc1, Z), STONE))
    # The arch: its underside, the faces either side filled up to the deck, the abutments.
    c, crown, spring = 7.0, Z - 1.0, Z - 2.4
    r = crown - spring
    R = (c * c + r * r) / (2 * r)
    zc, a0 = crown - R, math.asin(c / R)
    n = 12
    pts = [(R * math.sin(-a0 + 2 * a0 * i / n), zc + R * math.cos(-a0 + 2 * a0 * i / n)) for i in range(n + 1)]
    p.append(faces([[(pts[i][0], -hw, pts[i][1]), (pts[i + 1][0], -hw, pts[i + 1][1]), (pts[i + 1][0], hw, pts[i + 1][1]),
                     (pts[i][0], hw, pts[i][1])] for i in range(n)], DRESSED, away=(0, 0, Z + 30)))
    for e in (1, -1):
        y = e * hw
        p.append(faces([[(pts[i][0], y, pts[i][1]), (pts[i + 1][0], y, pts[i + 1][1]), (pts[i + 1][0], y, Z), (pts[i][0], y, Z)]
                        for i in range(n)] +
                       [[(-L, y, 0.0), (-c, y, 0.0), (-c, y, Z), (-L, y, Z)], [(c, y, 0.0), (L, y, 0.0), (L, y, Z), (c, y, Z)]],
                       DRESSED, away=(0, 0, 1.0)))
        rk = R + 0.5
        p.append(faces([[(pts[i][0], y + e * 0.05, pts[i][1]), (pts[i + 1][0], y + e * 0.05, pts[i + 1][1]),
                         (rk * math.sin(-a0 + 2 * a0 * (i + 1) / n), y + e * 0.05,
                          zc + rk * math.cos(-a0 + 2 * a0 * (i + 1) / n)),
                         (rk * math.sin(-a0 + 2 * a0 * i / n), y + e * 0.05, zc + rk * math.cos(-a0 + 2 * a0 * i / n))]
                        for i in range(n)], ASHLAR, away=(0, 0, 1.0), tint=(1.06, 1.03, 0.98)))
    # The abutments' inner faces under the springs, and the bridge's ends.
    for e in (1, -1):
        p.append(faces([[(e * c, -hw, 0.0), (e * c, hw, 0.0), (e * c, hw, spring), (e * c, -hw, spring)]], DRESSED,
                       away=(e * 9.0, 0, 0)))
    p.append(faces([[(e * L, -hw, 0.0), (e * L, hw, 0.0), (e * L, hw, Z), (e * L, -hw, Z)] for e in (1, -1)],
                   DRESSED, away=(0, 0, 1.0)))
    return p


EARTH, TURF = (PLASTER, dict(tint=(0.62, 0.48, 0.32))), (PLASTER, dict(tint=(0.4, 0.52, 0.24)))


def range_butt():
    """The Training Yard's butt (W10 5.3): behind the range's last target, a bank 14 m long and
    2.5 m deep, 2.5 m high: three courses of straw bales across its face (+Y), staggered, and
    over and behind them earth under turf, posts at its ends; all inside its box. Its foot is
    1 m under the ground (the origin)."""
    P = 1.0
    p = []
    for k in range(3):
        z0, z1 = P + 0.5 * k, P + 0.5 * (k + 1)
        off = 0.6 if k == 1 else 0.0
        xs = [-7.0] + [-7.0 + off + 1.2 * i for i in range(1, 12) if -7.0 + off + 1.2 * i < 7.0] + [7.0]
        for i, (x0, x1) in enumerate(zip(xs, xs[1:])):
            tone = (1.0, 0.92, 1.06, 0.95, 0.88, 1.02)[(i + 2 * k) % 6]
            p.append(blk((x0 + 0.02, 0.7, z0 - (P if k == 0 else 0.0)), (x1 - 0.02, 1.25, z1 - 0.02), STRAW,
                         skip=('-y',) + (('-z',) if k == 0 else ()), tint=tuple(c * tone for c in HAY)))
    sheet, kw = EARTH
    sec = [(-1.25, 0.0), (0.7, 0.0), (0.7, P + 1.5), (0.45, P + 2.5), (-0.45, P + 2.5)]
    p.append(faces([[(-7.0, 0.7, P + 1.5), (7.0, 0.7, P + 1.5), (7.0, 0.45, P + 2.5), (-7.0, 0.45, P + 2.5)],
                    [(-7.0, -0.45, P + 2.5), (7.0, -0.45, P + 2.5), (7.0, -1.25, 0.0), (-7.0, -1.25, 0.0)]], sheet,
                   away=(0, 0, P), **kw))
    p.append(faces([[(e * 7.0, y, z) for y, z in sec] for e in (1, -1)], sheet, away=(0, 0, P), **kw))
    p.append(faces([[(-7.0, 0.45, P + 2.5), (7.0, 0.45, P + 2.5), (7.0, -0.45, P + 2.5), (-7.0, -0.45, P + 2.5)]], TURF[0],
                   away=(0, 0, 0), **TURF[1]))
    for e in (1, -1):
        for y in (-0.85, 1.05):
            p.append(blk((e * 7.0 - 0.09, y - 0.09, 0.0), (e * 7.0 + 0.09, y + 0.09, P + 2.65), WOOD_DARK))
    return p


def crate_stack():
    """The crouch course's crates (W10 5.3): four of the village kit's crates, 1.5 m square,
    in a block 3 by 3 m whose top is the land's crates' top (52 units over the ground: a
    jump does not reach it, a crouched jump does), each turned its own way. Its foot is 8
    units under the ground (the origin), as the box's is."""
    p = []
    for k, (x, y) in enumerate(((-0.75, -0.75), (0.75, -0.75), (0.75, 0.75), (-0.75, 0.75))):
        p.append(kit('mv:Prop_Crate', centre=True, scale=(1.5 / 1.0836, 1.5 / 1.0836, 1.875 / 1.0596),
                     turn=(0, 0, 90 * k), move=_b((x, y, 0.0)), tint=(1.0 - 0.05 * (k % 2), 0.97, 0.94)))
    return p


def street_arch():
    """The arch over the heart's street (W10 5.3), between the Yard and the Green: two piers 4
    by 3 m to 7 m either side of an opening 8 m wide, a head over it from 5 m whose underside
    is a segmental arch springing at 3.5 m with a ring of pale voussoirs, imposts, plinths,
    a coping and a raised block over the middle. The same from both sides; the origin is the
    opening's middle; +X along the arch."""
    P = 1.0
    sheet, kw = DRESSED, dict(tint=(1.02, 0.99, 0.95))
    p = []
    for e in (1, -1):
        x0, x1 = sorted((e * 4.0, e * 8.0))
        quads = [[(x0, -1.5, 0.0), (x1, -1.5, 0.0), (x1, -1.5, P + 7.0), (x0, -1.5, P + 7.0)],
                 [(x0, 1.5, 0.0), (x1, 1.5, 0.0), (x1, 1.5, P + 7.0), (x0, 1.5, P + 7.0)],
                 [(e * 8.0, -1.5, 0.0), (e * 8.0, 1.5, 0.0), (e * 8.0, 1.5, P + 7.0), (e * 8.0, -1.5, P + 7.0)],
                 [(e * 4.0, -1.5, 0.0), (e * 4.0, 1.5, 0.0), (e * 4.0, 1.5, P + 3.5), (e * 4.0, -1.5, P + 3.5)]]
        p.append(faces(quads, sheet, away=(e * 6.0, 0.0, P + 3.0), **kw))
        # The plinth and the impost, round the pier's three outer faces and its inner face.
        for z0, z1, d in ((0.0, P + 0.6, 0.14), (P + 3.3, P + 3.55, 0.12)):
            p.append(blk((x0 - d, -1.5 - d, z0), (x1 + d, 1.5 + d, z1), STONE))
    # The head: its faces from the arch's crown up, the arch under it.
    p.append(faces([[(-4.0, s * 1.5, P + 5.0), (4.0, s * 1.5, P + 5.0), (4.0, s * 1.5, P + 7.0), (-4.0, s * 1.5, P + 7.0)]
                    for s in (1, -1)], sheet, away=(0, 0, P + 6.0), **kw))
    p += arch(-4.0, 4.0, 0.0, P + 3.5, P + 5.0, 3.0, ring=0.6)
    p.append(blk((-8.2, -1.7, P + 7.0), (8.2, 1.7, P + 7.3), STONE))
    p.append(blk((-2.4, -0.7, P + 7.3), (2.4, 0.7, P + 8.1), sheet, skip=('-z',), **kw))
    p.append(blk((-2.6, -0.85, P + 8.1), (2.6, 0.85, P + 8.3), STONE))
    return p


def porter_lodge():
    """The porter's lodge inside the monastery's wall west of the gate (W10 5.9): 8 by 5 m, one
    storey of pale plaster on field stone, eaves 3 m and ridge 5.5 m, slate; its door on +Y
    (the court) at the end nearer the gate, a window beside it and one in each gable, a
    small chimney. Its back is a hand from the wall's inner face."""
    w = dict(shutters=BLUE)
    o = [('+y', 'door', -2.2, 0.0, 1.0, 2.1), ('+y', 'window', 1.2, 0.9, 0.9, 1.0, w),
         ('+x', 'window', 0.0, 0.9, 0.8, 0.9, w), ('-x', 'window', 0.0, 0.9, 0.8, 0.9)]
    slate = (PANTILES, SLATE)
    return house(8.0, 5.0, 0.6, 3.0, 5.5, (PLASTER, dict(hsv=(0.5, 0.75, 1.08))), slate,
                 cap=(0.24, 0.15, PANTILES, dict(tint=(0.44, 0.47, 0.52), hsv=(0.5, 0.12, 0.85))), openings=o,
                 chimneys=[(-2.9, -0.5, 0.6, 0.55, 6.2)])


# The monastery's last buildings, the quarry's shelter and the footbridge (CONTENT.md 14.6g,
# 2026-12-26, G4), in G1's way. The monastery's are the porter's lodge's family: pale plaster,
# field stone, slate. The two halls stand on the court's east edge, where the ground falls
# from the court's level to their east ends (the guest hall's 3.8 m, the infirmary's 2.2 m):
# their doors are where the ground meets them, their lower windows only where the ground is
# under them, and their plinths reach under the lowest ground of their footprints.
MONK_PLASTER = (PLASTER, dict(hsv=(0.5, 0.75, 1.08)))
MONK_SLATE = (PANTILES, SLATE)
SLATE_CAP = (0.24, 0.15, PANTILES, dict(tint=(0.44, 0.47, 0.52), hsv=(0.5, 0.12, 0.85)))


def along(side, x):
    """The along-wall coordinate `s` of a point at x (on a long side) or y (on a gable)."""
    return {'+y': -x, '-y': x, '+x': x, '-x': -x}[side]


def string_course(L, W, z, gaps=()):
    """A course of stone a hand proud round a building at z over the origin, broken at
    `gaps` (side, s0, s1) where a door passes through it."""
    p = []
    for side, half, span in (('+y', W / 2, L / 2), ('-y', W / 2, L / 2), ('+x', L / 2, W / 2), ('-x', L / 2, W / 2)):
        cuts = sorted((a, b) for s, a, b in gaps if s == side)
        e = 0.1 if side in ('+y', '-y') else 0.0
        s0 = -span - e
        for a, b in cuts + [(span + e, span + e)]:
            if a > s0:
                p.append(wblk(side, half, s0, a, 0.0, 0.1, z, z + 0.2, STONE))
            s0 = b
    return p


def guest_hall():
    """The monastery's guest hall (W10 5.9): 40 by 14 m on the court's east edge, a storey of
    field stone (an undercroft where the ground falls away east) to 3.2 m over its floor and
    a storey of pale plaster over it to the eaves at 6.5 m under a string course, slate to the
    ridge at 10.5 m, three chimneys. Its door from the court is in the west gable (-X) at the
    court's level (2.2 m over the floor), under a small roof; a second door on +Y (the yard
    between it and the infirmary) where the ground meets the floor; a cellar door in the east
    gable at the ground. A row of upper windows on both long sides, lower ones east of the
    court's bank. The origin is the box's middle, the floor 2.6 m over it; stored at a third."""
    P, split = 2.6, 3.2
    up, low = (1.0, 1.4), (0.9, 1.0)
    o = []
    for x in (-16, -12, -8, -4, 0, 4, 8, 12, 16):
        o += [('+y', 'window', along('+y', x), 4.0) + up, ('-y', 'window', along('-y', x), 4.0) + up]
    o += [('+y', 'window', along('+y', x), 1.2) + low for x in (8, 12, 16)]
    o += [('-y', 'window', along('-y', x), 1.2) + low for x in (4, 8, 12, 16)]
    o += [('+y', 'door', along('+y', 4.0), 0.2, 1.4, 2.4),
          ('-x', 'door', 0.0, 2.2, 1.4, 2.4, dict(step=None)),
          ('-x', 'window', 3.6, 3.5, 1.0, 1.3), ('-x', 'window', -3.6, 3.5, 1.0, 1.3), ('-x', 'window', 0.0, 7.3, 0.9, 1.1),
          ('+x', 'door', 0.0, -1.5, 1.6, 2.2, dict(step=None)),
          ('+x', 'window', 3.0, 4.0) + up, ('+x', 'window', -3.0, 4.0) + up,
          ('+x', 'window', 4.2, 1.2) + low, ('+x', 'window', -4.2, 1.2) + low, ('+x', 'window', 0.0, 7.3, 0.9, 1.1)]
    p = house(40.0, 14.0, P, 6.5, 10.5, (FIELDSTONE, dict(tint=(1.02, 0.99, 0.94))), MONK_SLATE, upper=MONK_PLASTER,
              split=split, cap=SLATE_CAP, overhang=0.5, verge=0.35, openings=o,
              chimneys=[(-12.0, 0.9, 1.0, 0.8, 11.6), (2.0, -0.9, 1.0, 0.8, 11.6), (14.0, 0.9, 1.0, 0.8, 11.6)])
    p += string_course(40.0, 14.0, P + split - 0.1, gaps=[('-x', -0.82, 0.82)])
    p += hood('-x', 20.0, 0.0, P + 2.2 + 2.4 + 0.3, 2.0, out=0.9, tiles=MONK_SLATE)
    p += hood('+y', 7.0, along('+y', 4.0), P + 0.2 + 2.4 + 0.2, 2.0, out=0.9, tiles=MONK_SLATE)
    return p


def buttress(side, half, s, z0, z1, w=0.6, d=0.5, sheet=STONE):
    """A stone buttress against a wall from z0 to z1, its top sloping back into the wall."""
    a, b = wpt(side, half, s - w / 2, 0.0, z1), wpt(side, half, s + w / 2, 0.0, z1)
    c, e = wpt(side, half, s + w / 2, d, z1 - d), wpt(side, half, s - w / 2, d, z1 - d)
    return [wblk(side, half, s - w / 2, s + w / 2, 0.0, d, z0, z1 - d, sheet, skip=('+z',)),
            faces([[e, c, b, a]], sheet, away=wpt(side, half, s, -1.0, z0)),
            faces([[e, a, wpt(side, half, s - w / 2, 0.0, z1 - d)], [c, wpt(side, half, s + w / 2, 0.0, z1 - d), b]], sheet,
                  away=wpt(side, half, s, d / 2, z1 - d))]


def infirmary():
    """The monastery's infirmary (W10 5.9): 40 by 14 m behind the guest hall, two storeys of pale
    plaster on a course of field stone 1.3 m high, eaves 6.5 m and ridge 10.5 m, slate, two
    chimneys; tall windows below between buttresses of field stone, smaller ones above; on +Y (the yard
    it shares with the guest hall: placed half round, so +Y is south) a door in the middle
    under a small roof; on +X (the court: the west gable, so placed) a door at the court's
    level, 1.1 m over the floor; in the east gable (its chapel's end) a tall window, and a
    stone cross on its apex. The origin is the box's middle, the floor 1.7 m over it; stored
    at a third."""
    P = 1.7
    tall, small = (1.1, 1.7), (0.8, 1.0)
    o = []
    for x in (-17.5, -12.5, -7.5, -2.5, 2.5, 7.5, 12.5, 17.5):
        o += [('+y', 'window', along('+y', x), 1.5) + tall, ('-y', 'window', along('-y', x), 1.5) + tall]
    for x in (-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0):
        o += [('+y', 'window', along('+y', x), 4.4) + small, ('-y', 'window', along('-y', x), 4.4) + small]
    o += [('+y', 'door', 0.0, 0.0, 1.4, 2.4),
          ('+x', 'door', 0.0, 1.1, 1.4, 2.4, dict(step=None)),
          ('+x', 'window', 3.8, 1.9, 1.0, 1.5), ('+x', 'window', -3.8, 1.9, 1.0, 1.5),
          ('+x', 'window', 2.6, 4.4) + small, ('+x', 'window', -2.6, 4.4) + small, ('+x', 'window', 0.0, 7.3, 0.8, 1.0),
          ('-x', 'window', 0.0, 1.6, 1.4, 3.2), ('-x', 'window', 3.4, 4.4) + small, ('-x', 'window', -3.4, 4.4) + small]
    p = house(40.0, 14.0, P, 6.5, 10.5, MONK_PLASTER, MONK_SLATE, base=1.3, cap=SLATE_CAP, overhang=0.5, verge=0.35,
              openings=o, chimneys=[(8.0, -0.9, 0.9, 0.8, 11.4), (-6.0, 0.9, 0.9, 0.8, 11.4)])
    for side in ('+y', '-y'):
        for x in (-15.0, -10.0, -5.0, 5.0, 10.0, 15.0):
            p += buttress(side, 7.0, along(side, x), 0.0, P + 3.2, w=0.9, d=0.7, sheet=FIELDSTONE)
    p += hood('+y', 7.0, 0.0, P + 2.4 + 0.3, 2.0, out=0.9, tiles=MONK_SLATE)
    p += hood('+x', 20.0, 0.0, P + 1.1 + 2.4 + 0.3, 2.0, out=0.9, tiles=MONK_SLATE)
    # The cross on the east gable's apex: a shaft and its arms of dressed stone.
    top = P + 10.5 + 0.1
    p.append(blk((-20.45, -0.12, top - 0.4), (-20.15, 0.12, top + 1.1), STONE))
    p.append(blk((-20.45, -0.45, top + 0.45), (-20.15, 0.45, top + 0.72), STONE))
    return p


def monastery_barn():
    """The monastery's barn (W10 5.9): 36 by 12 m, one tall storey of dark boards with battens on
    a plinth of field stone, eaves 7 m and ridge 11 m, a thick thatch; two threshing floors,
    each with a pair of great doors on +Y (the court's side: placed half round from its box,
    so +Y is east) and a smaller pair opposite (a cart drives through), a door near each end
    of +Y, a hay door high in each gable, slits for air in the boards. The origin is the box's
    middle, the floor 1.3 m over it; stored at a third."""
    P, L, W = 1.3, 36.0, 12.0
    p = house(L, W, P, 7.0, 11.0, (BOARDS, dict(tint=(0.86, 0.8, 0.76))), THATCH, slab=0.45, overhang=0.65, verge=0.4,
              cap=THATCH_CAP, base=0.8)
    p += boarded(L, W, P + 0.8, P + 7.0, battens=1.2)
    for x in (-9.0, 9.0):
        p += double_door('+y', W / 2, along('+y', x), P, 4.4, 5.2)
        p += double_door('-y', W / 2, along('-y', x), P, 3.6, 4.4)
    for x in (-16.0, 16.0):
        p += door('+y', W / 2, along('+y', x), P, 1.1, 2.2)
    for side in ('+x', '-x'):
        p += door(side, L / 2, 0.0, P + 7.3, 1.6, 1.6, step=None)
    # Slits for air, each between two battens (which stand every 1.2 m from the corners).
    for side in ('+y', '-y'):
        for x in (-13.8, -4.2, 0.6, 4.2, 13.8):
            s = along(side, x)
            p.append(wquad(side, W / 2, s - 0.1, s + 0.1, P + 3.0, P + 4.8, WHITE, d=0.045, tint=GAP))
    return p


def quarry_shelter():
    """The Old Quarry's shelter (W10 5.6): 6 by 4 m, a hut of dark boards with battens on a low
    course of field stone, eaves 2.6 m and ridge 3.8 m, thatch; its door on +Y (to the pit), a
    small barred opening beside it and one in each gable. The origin is the box's middle, the
    floor 0.5 m over it; at its own size."""
    bars = dict(bars=True, sill=None)
    o = [('+y', 'door', along('+y', 1.3), 0.0, 1.0, 1.9, dict(step=None)),
         ('+y', 'window', along('+y', -1.2), 1.0, 0.7, 0.5, bars),
         ('+x', 'window', 0.0, 1.0, 0.6, 0.5, bars), ('-x', 'window', 0.0, 1.0, 0.6, 0.5, bars)]
    p = house(6.0, 4.0, 0.5, 2.6, 3.8, (BOARDS, dict(tint=(0.8, 0.74, 0.7))), THATCH, slab=0.3, overhang=0.45, verge=0.3,
              cap=(0.35, 0.2, STRAW_BAND, dict(tint=(0.34, 0.3, 0.24))), base=0.4, openings=o)
    p += boarded(6.0, 4.0, 0.5 + 0.4, 0.5 + 2.6)
    return p


def footbridge():
    """The footbridge by the east gate (W10 5.7): over the land's deck (16.1 by 2.7 m, its top
    walked) and its two rails (1.0 m high) a bridge of timber: planks across the deck exactly
    at the deck's top, its edges and underside, a beam under each side, posts every 2 m with
    a handrail and a middle rail, two trestles in the stream (two legs, a cap and two braces
    each) and a sill of field stone under each end in the banks. The origin is the deck's
    middle 3 m under its top; +X along the deck; stored at half."""
    Z, L, hw, rail = 3.0, 8.05, 1.345, 1.234
    old = dict(tint=(0.72, 0.68, 0.64))
    p = []
    n = 27
    for i in range(n):
        x0, x1 = -L + 2 * L * i / n, -L + 2 * L * (i + 1) / n
        tone = (1.0, 0.88, 0.96, 0.84, 1.02, 0.92)[i % 6]
        p.append(faces([[(x0, -hw, Z), (x1, -hw, Z), (x1, hw, Z), (x0, hw, Z)]], WOOD, away=(0, 0, 0),
                       tint=(0.82 * tone, 0.74 * tone, 0.66 * tone)))
    p.append(faces([[(-L, s * hw, Z - 0.4), (L, s * hw, Z - 0.4), (L, s * hw, Z), (-L, s * hw, Z)] for s in (1, -1)] +
                   [[(e * L, -hw, Z - 0.4), (e * L, hw, Z - 0.4), (e * L, hw, Z), (e * L, -hw, Z)] for e in (1, -1)],
                   WOOD_DARK, away=(0, 0, Z - 0.2)))
    p.append(faces([[(-L, -hw, Z - 0.4), (L, -hw, Z - 0.4), (L, hw, Z - 0.4), (-L, hw, Z - 0.4)]], WOOD_DARK,
                   away=(0, 0, Z + 5), tint=(0.62, 0.58, 0.54)))
    for s in (1, -1):
        p.append(blk((-L, s * 1.0 - 0.13, Z - 0.75), (L, s * 1.0 + 0.13, Z - 0.4), WOOD_DARK, **old))
        for k in range(9):
            x = -8.0 + 2.0 * k
            p.append(blk((x - 0.07, s * rail - 0.07, Z), (x + 0.07, s * rail + 0.07, Z + 1.05), WOOD_DARK, skip=('-z',)))
        p.append(blk((-L, s * rail - 0.07, Z + 0.93), (L, s * rail + 0.07, Z + 1.05), WOOD))
        p.append(blk((-L, s * rail - 0.04, Z + 0.45), (L, s * rail + 0.04, Z + 0.53), WOOD_DARK, skip=('-x', '+x')))
    for x in (-4.5, 4.5):
        for y in (-1.05, 1.05):
            p.append(blk((x - 0.12, y - 0.12, 0.0), (x + 0.12, y + 0.12, Z - 1.0), WOOD_DARK, skip=('-z',), **old))
        p.append(blk((x - 0.15, -1.35, Z - 1.0), (x + 0.15, 1.35, Z - 0.75), WOOD_DARK, **old))
        for e in (1, -1):
            p.append(gbeam((x, e * 1.05, 0.4), (x, -e * 1.05, Z - 1.1), 0.14, WOOD_DARK, d=0.1, **old))
    for e in (1, -1):
        x0, x1 = sorted((e * (L - 0.8), e * (L + 0.1)))
        p.append(blk((x0, -1.55, Z - 1.4), (x1, 1.55, Z - 0.75), FIELDSTONE, skip=('-z',)))
    return p


def bell_tower():
    """The monastery's bell tower east of the church (W10 5.9): a shaft 8 by 8 m of pale dressed
    stone to 30 m over its floor, on a plinth, with string courses, slits and a door to the
    church (-X); a belfry to 36 m of corner piers (2 m) and a middle pier (1 m) on each face,
    so two openings a face, under a cornice; the beam across it at 33 m that the land's bell
    hangs from; a spire of slate to 42 m. The origin is the shaft's middle, the floor 1 m over
    it; stored at a sixth (43 m high: a model reaches at most 256 units from its origin)."""
    P, h, top = 1.0, 4.0, 31.0
    stone = (DRESSED, dict(tint=(1.06, 1.04, 1.0), hsv=(0.5, 0.7, 1.12)))
    p = tower(h, top, P, ('+y', '-y', '+x', '-x'),
              slits=[(s, 0.0, z, 1.4) for s in ('+y', '-y', '+x') for z in (9.0, 17.0)] + [('-x', 0.0, 17.0, 1.4)],
              door_side='-x', stone=stone)
    for z in (P + 14.0, P + 23.0):
        p += string_course(2 * h, 2 * h, z)
    # The belfry's floor (the shaft's top), its piers and the cornice over them.
    p.append(faces([[(-h, -h, top), (h, -h, top), (h, h, top), (-h, h, top)]], STONE, away=(0, 0, top - 5)))
    # A corner pier 2 m square at each corner, a middle pier 1 m wide and 2 m deep on each face
    # (as the land's boxes), so that no two blocks share a face.
    for ex in (-1, 1):
        for ey in (-1, 1):
            x0, x1 = sorted((ex * (h - 2.0), ex * h))
            y0, y1 = sorted((ey * (h - 2.0), ey * h))
            p.append(blk((x0, y0, top), (x1, y1, top + 6.0), stone[0], skip=('-z', '+z'), **stone[1]))
    for side in ('+y', '-y', '+x', '-x'):
        a, b = wpt(side, h, -0.5, -2.0, top), wpt(side, h, 0.5, 0.0, top + 6.0)
        p.append(blk(tuple(map(min, a, b)), tuple(map(max, a, b)), stone[0], skip=('-z', '+z'), **stone[1]))
        e = 0.25 if side in ('+y', '-y') else 0.0
        p.append(wblk(side, h, -h - e, h + e, 0.0, 0.25, top + 5.6, top + 6.0, STONE))
    p.append(faces([[(-h, -h, top + 5.99), (-h, h, top + 5.99), (h, h, top + 5.99), (h, -h, top + 5.99)]], STONE,
                   away=(0, 0, top + 10)))
    p.append(blk((-2.0, -0.2, top + 3.0), (2.0, 0.2, top + 3.4), WOOD_DARK))
    p += pyramid(h, top + 6.0, top + 12.0, MONK_SLATE)
    return p


def valley_houses(model):
    """The valley's buildings (docs/CONTENT.md 14.6f), in the brief's order. Each is a hero
    (3,000 triangles, a 512 atlas: a building is seen from 5 m and from 200 m) but the byre;
    each but the byre is over 8 m high and stored at half (placed at 2)."""
    house_kw = dict(origin=(0.0, 0.0, 0.0), fill='near', triangles=3000, texture=512, hero=True, scale=0.5)
    model('cottage', cottage(), **house_kw)
    model('cottage_b', cottage_b(), **house_kw)
    model('farmhouse', farmhouse(), **house_kw)
    model('byre', byre(), origin=(0.0, 0.0, 0.0), fill='near')
    model('barn', barn(), **house_kw)
    model('mill_house', mill_house(), **house_kw)
    model('gatehouse', gatehouse(), **house_kw)
    model('watch_tower', watch_tower(), **house_kw)
    model('dungeon_front', dungeon_front(), **house_kw)
    model('mill_bridge', mill_bridge(), **house_kw)
    # The Training Yard's butt and the crouch course's crates, at their own size.
    model('range_butt', range_butt(), origin=(0.0, 0.0, 0.0), fill='near')
    model('crate_stack', crate_stack(), origin=(0.0, 0.0, 0.0), fill='near')
    # The heart's arch over the street; the porter's lodge by the monastery's gate.
    model('street_arch', street_arch(), **house_kw)
    model('porter_lodge', porter_lodge(), origin=(0.0, 0.0, 0.0), fill='near')
    # The monastery's two halls, 40 m long: stored at a third (a model reaches at most 256
    # units from its origin), placed at 3 (G4).
    third = dict(house_kw, scale=1.0 / 3.0)
    model('guest_hall', guest_hall(), **third)
    model('infirmary', infirmary(), **third)
    # The monastery's barn (36 m: at a third), the quarry's shelter (at its own size) and
    # the footbridge (16 m: at half).
    model('monastery_barn', monastery_barn(), **third)
    model('quarry_shelter', quarry_shelter(), origin=(0.0, 0.0, 0.0), fill='near')
    model('footbridge', footbridge(), **house_kw)
    # The bell tower, 43 m from its foot to its spire's point: at a sixth.
    model('bell_tower', bell_tower(), **dict(house_kw, scale=1.0 / 6.0))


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
