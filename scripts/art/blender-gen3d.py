# Generated models (CONTENT.md 7.8) from the generator's raw mesh to the kit's standard, in
# Blender 3.3 headless; run by scripts/art/gen3d/finish.py, which writes the spec:
#
#   blender -b --python scripts/art/blender-gen3d.py -- SPEC.json
#
# A raw mesh is what an image-to-3D model gives: a quarter of a million triangles of
# marching cubes with a colour at every vertex, lit as its picture was, with crumbs floating
# beside it. For each piece of the spec this script
#
#   1. reads the .ply itself (no importer: nothing turns or rescales it behind our back)
#      and turns it to Blender's axes (+Z up, the picture's viewer on -Y); the row's own
#      `turn` comes after the colours (3), which ask where the viewer stood, and with it
#      a scenery piece is stood level (a thing pictured from above comes out tipped);
#   2. drops the crumbs (every island under a fiftieth of the faces);
#   3. flattens its colours: a palette of the row's `colours` (k-means in Oklab from a fixed
#      start), every vertex given its nearest; a vertex the picture's viewer could not see
#      takes what the viewer saw at its mirror image (the generator guesses a back, and
#      guesses it dark); then the majority of its neighbours' a few times over, so that a
#      colour is an area with an edge and not a noise;
#   4. makes the low mesh: relaxed (the cubes' steps), collapsed to the row's `triangles`;
#   5. scales it to the row's `height` and stands it as its kind is held: a scenery piece
#      on the middle of its footprint, a prop with the fist's place on the origin and its
#      length along +Z, a plate as the knight pack's are (+Y up, facing +Z), mirrored to a
#      pair when the row says so;
#   6. a prop or a scenery piece: unwraps the low mesh and paints its atlas texel by texel
#      from the nearest point of the raw mesh: its area's flat colour, `keep` of the soft
#      gradient its own colour had, and the raw mesh's ambient occlusion (the detail the
#      low mesh has lost is painted, as in a hand-painted kit); writes the .glb as the
#      scenery pipeline does (its container, its PNG: the same bytes every time).
#      A plate: every low face takes the colour most of the raw mesh under it has; written
#      as an .obj with a material a colour, which is what a `plate` marker reads;
#   7. renders the raw mesh and the finished one side by side (`<key>_look.png`).
#
# Nothing here reads the clock, a random source or the machine's name.
import importlib.util
import json
import math
import os
import struct
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location('blender_scenery', os.path.join(HERE, 'blender-scenery.py'))
S = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(S)

CRUMB = 0.02            # an island under this share of the faces is dropped
VOTES = 8               # rounds of the neighbours' majority
AO = 0.5                # how much of the paint the occlusion darkens


def log(*a):
    print('GEN3D', *a)
    sys.stdout.flush()


# -- the raw mesh ------------------------------------------------------------------------

def read_ply(path):
    """Positions, colours (0..1, as stored: sRGB) and triangles of a binary .ply as
    trimesh writes it."""
    with open(path, 'rb') as f:
        data = f.read()
    end = data.index(b'end_header\n') + len(b'end_header\n')
    head = data[:end].decode().splitlines()
    assert 'format binary_little_endian 1.0' in head, 'a binary little-endian .ply'
    kinds = {'float': '<f4', 'float32': '<f4', 'double': '<f8', 'uchar': 'u1', 'uint8': 'u1', 'int': '<i4', 'uint': '<u4'}
    counts, fields, face_kinds, at = {}, [], None, None
    for line in head:
        w = line.split()
        if w[:1] == ['element']:
            at = w[1]
            counts[at] = int(w[2])
        elif w[:1] == ['property'] and at == 'vertex':
            fields.append((w[2], kinds[w[1]]))
        elif w[:2] == ['property', 'list'] and at == 'face':
            face_kinds = (kinds[w[2]], kinds[w[3]])
    vt = np.dtype(fields)
    verts = np.frombuffer(data, dtype=vt, count=counts['vertex'], offset=end)
    ft = np.dtype([('n', face_kinds[0]), ('v', face_kinds[1], (3,))])
    faces = np.frombuffer(data, dtype=ft, count=counts['face'], offset=end + vt.itemsize * counts['vertex'])
    assert (faces['n'] == 3).all(), 'triangles'
    pos = np.stack([verts['x'], verts['y'], verts['z']], axis=1).astype(np.float64)
    col = np.stack([verts['red'], verts['green'], verts['blue']], axis=1).astype(np.float64) / 255.0
    return pos, col, faces['v'].astype(np.int64)


def turned(pos, degrees):
    m = np.array(Euler([math.radians(a) for a in degrees], 'XYZ').to_matrix())
    return pos @ m.T


def islands(n, tris):
    """The island of every vertex (the least vertex index in it)."""
    parent = np.arange(n)
    while True:
        low = np.minimum.reduce([parent[tris[:, 0]], parent[tris[:, 1]], parent[tris[:, 2]]])
        before = parent.copy()
        for k in range(3):
            np.minimum.at(parent, tris[:, k], low)
        parent = parent[parent]
        if (parent == before).all():
            return parent


def without_crumbs(pos, col, tris):
    isle = islands(len(pos), tris)
    of_face = isle[tris[:, 0]]
    names, sizes = np.unique(of_face, return_counts=True)
    keep = names[sizes >= CRUMB * len(tris)]
    tris = tris[np.isin(of_face, keep)]
    used = np.unique(tris)
    remap = np.full(len(pos), -1)
    remap[used] = np.arange(len(used))
    return pos[used], col[used], remap[tris], len(names) - len(keep)


# -- colour ------------------------------------------------------------------------------

def oklab(srgb):
    c = S.to_linear(srgb)
    l = 0.4122214708 * c[:, 0] + 0.5363325363 * c[:, 1] + 0.0514459929 * c[:, 2]
    m = 0.2119034982 * c[:, 0] + 0.6806995451 * c[:, 1] + 0.1073969566 * c[:, 2]
    s = 0.0883024619 * c[:, 0] + 0.2817188376 * c[:, 1] + 0.6299787005 * c[:, 2]
    l, m, s = np.cbrt(l), np.cbrt(m), np.cbrt(s)
    return np.stack([0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
                     1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
                     0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s], axis=1)


def vivid(srgb, by):
    """Colours with their chroma times `by` (Oklab), their lightness kept: a generator's
    colours are a photograph's, a kit's are a painter's."""
    lab = oklab(srgb)
    lab[:, 1:] *= by
    l = lab[:, 0] + 0.3963377774 * lab[:, 1] + 0.2158037573 * lab[:, 2]
    m = lab[:, 0] - 0.1055613458 * lab[:, 1] - 0.0638541728 * lab[:, 2]
    s = lab[:, 0] - 0.0894841775 * lab[:, 1] - 1.2914855480 * lab[:, 2]
    l, m, s = l ** 3, m ** 3, s ** 3
    lin = np.stack([4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
                    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
                    -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s], axis=1)
    return S.to_srgb(np.clip(lin, 0.0, 1.0))


def palette(col, k, light=1.0):
    """k colours for the mesh and every vertex's: k-means in Oklab (lightness weighed by
    `light`: under 1 a lit and a shaded side of one paint fall together), started from the
    mean and then, k - 1 times, the colour farthest from every centre so far."""
    lab = oklab(col) * np.array([light, 1.0, 1.0])
    centres = [lab.mean(axis=0)]
    for _ in range(k - 1):
        d = np.min([((lab - c) ** 2).sum(axis=1) for c in centres], axis=0)
        centres.append(lab[int(np.argmax(d))])
    centres = np.array(centres)
    for _ in range(40):
        label = np.argmin(((lab[:, None, :] - centres[None, :, :]) ** 2).sum(axis=2), axis=1)
        new = np.array([lab[label == i].mean(axis=0) if (label == i).any() else centres[i] for i in range(k)])
        if np.abs(new - centres).max() < 1e-6:
            break
        centres = new
    # A cell's colour is its members' median, which no highlight pulls.
    # A cell's colour is its members' at three fifths of the way up their lightness: no
    # highlight pulls it, and the raw mesh's shaded and guessed sides do not darken it.
    colours = []
    for i in range(k):
        mine = col[label == i] if (label == i).any() else col
        order = np.argsort(oklab(mine)[:, 0])
        a, b = int(len(order) * 0.5), max(int(len(order) * 0.5) + 1, int(len(order) * 0.75))
        colours.append(mine[order[a:b]].mean(axis=0))
    return np.array(colours), label


def voted(label, k, tris, rounds):
    """Every vertex takes the label most of itself and its neighbours have."""
    edges = np.unique(np.sort(np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]]), axis=1), axis=0)
    n = len(label)
    for _ in range(rounds):
        count = np.zeros((n, k))
        count[np.arange(n), label] += 1.5
        np.add.at(count, (edges[:, 0], label[edges[:, 1]]), 1.0)
        np.add.at(count, (edges[:, 1], label[edges[:, 0]]), 1.0)
        label = np.argmax(count, axis=1)
    return label


def back_as_front(pos, tris, col, label, colours, how, away=0.15):
    """A generator sees one side of a thing and guesses the rest, darker and duller than it
    saw. Every vertex that faces away from the picture's viewer (who stands on -Y) takes
    the label and the colour of a seen vertex near its mirror image in the thing's middle
    plane: the back of a basket is painted as its front is, the far wall of a crate
    as the near one."""
    a, b, c = pos[tris[:, 0]], pos[tris[:, 1]], pos[tris[:, 2]]
    fn = np.cross(b - a, c - a)
    vn = np.zeros_like(pos)
    for k in range(3):
        np.add.at(vn, tris[:, k], fn)
    vn /= np.maximum(np.linalg.norm(vn, axis=1), 1e-12)[:, None]
    seen = np.nonzero(vn[:, 1] < -away)[0]
    if len(seen) == 0:
        return label, col, 0
    tree = KDTree(len(seen))
    for n, i in enumerate(seen):
        tree.insert(Vector(pos[i]), n)
    tree.balance()
    middle = (pos[:, 1].min() + pos[:, 1].max()) / 2
    label, col = label.copy(), col.copy()
    hidden = np.nonzero(vn[:, 1] > away)[0]
    flip = np.array([1.0, -1.0, 1.0])
    # `auto`: a hidden vertex with a colour of its own (a red cloth is red behind too, if
    # darker) keeps its label and is painted its area's plain colour; a grey one, which
    # only its lightness could tell apart and its lightness is the guess, takes the
    # mirror's. `mirror`: all of them do.
    chroma = np.linalg.norm(oklab(col)[:, 1:], axis=1)
    moved = 0
    for i in hidden:
        if how == 'auto' and chroma[i] >= 0.04:
            col[i] = colours[label[i]]
            continue
        moved += 1
        # Of the dozen seen vertices nearest the mirror image, the one that faces as the
        # mirror image does: a crate's far wall is its near wall's, not the fish's.
        near = tree.find_n(Vector((pos[i, 0], 2 * middle - pos[i, 1], pos[i, 2])), 12)
        n = max(near, key=lambda hit: float(vn[seen[hit[1]]] @ (vn[i] * flip)) - 0.02 * hit[2] / (near[0][2] + 1e-9))[1]
        label[i], col[i] = label[seen[n]], col[seen[n]]
    return label, col, moved


def edges_of(tris):
    return np.unique(np.sort(np.concatenate([tris[:, [0, 1]], tris[:, [1, 2]], tris[:, [2, 0]]]), axis=1), axis=0)


def smoothed(value, tris, rounds):
    """A value at every vertex averaged with its neighbours', `rounds` times."""
    edges = edges_of(tris)
    n = len(value)
    for _ in range(rounds):
        total = value.copy()
        count = np.ones(n)
        np.add.at(total, edges[:, 0], value[edges[:, 1]])
        np.add.at(total, edges[:, 1], value[edges[:, 0]])
        np.add.at(count, edges[:, 0], 1.0)
        np.add.at(count, edges[:, 1], 1.0)
        value = total / count
    return value


def tone(col, label, k, tris, keep, rounds):
    """How much lighter or darker than its area's colour every vertex is painted: the raw
    colour's lightness over its area's median, held to a narrow band and smoothed until
    only the soft gradient a painter would leave is left. `keep` is how much of it stays."""
    light = oklab(col)[:, 0]
    t = np.ones(len(col))
    for i in range(k):
        mine = label == i
        if mine.any():
            t[mine] = light[mine] / max(1e-6, float(np.median(light[mine])))
    t = smoothed(np.clip(t, 0.8, 1.15), tris, rounds)
    return (1.0 + keep * (t - 1.0)) ** 3      # Oklab's lightness is the cube root of light


def occlusion(scene, high, piece):
    """Ambient occlusion at every vertex of the raw mesh (Cycles, baked to the points): the
    grooves of a weave and the gaps between loaves, which the low mesh has not, are painted
    into the atlas from it, as a painter shades what he does not model."""
    me = high.data
    attr = me.color_attributes.new('ao', 'FLOAT_COLOR', 'POINT')
    me.color_attributes.active_color = attr
    mat = bpy.data.materials.new('ao')
    mat.use_nodes = True
    me.materials.append(mat)
    lo, hi = S.bounds(me)
    scene.world.light_settings.distance = piece.get('ao_reach', 0.3) * (hi.z - lo.z)
    ground = None
    if piece['kind'] == 'scenery':
        gm = bpy.data.meshes.new('ground')
        gm.from_pydata([(-50, -50, lo.z - 0.002), (50, -50, lo.z - 0.002), (50, 50, lo.z - 0.002), (-50, 50, lo.z - 0.002)], [], [(0, 1, 2, 3)])
        ground = bpy.data.objects.new('ground', gm)
        scene.collection.objects.link(ground)
    S.only(high)
    scene.cycles.samples = S.AO_SAMPLES
    scene.render.bake.target = 'VERTEX_COLORS'
    bpy.ops.object.bake(type='AO', target='VERTEX_COLORS')
    scene.render.bake.target = 'IMAGE_TEXTURES'
    if ground is not None:
        bpy.data.objects.remove(ground)
    out = np.empty(len(me.vertices) * 4, dtype=np.float32)
    attr = me.color_attributes['ao']
    attr.data.foreach_get('color', out)
    me.materials.clear()
    return np.clip(out.reshape(-1, 4)[:, 0].astype(np.float64), 0.0, 1.0)


def tilt_of(pos, reach=50):
    """A generator takes its picture as seen from straight in front: a thing pictured from
    a little above (so that a crate shows what is in it) comes out tipped towards the
    viewer by that much. The angle about the left-right axis, in whole degrees, that stands
    it on the most of itself: the turn after which the most vertices lie in the lowest
    fiftieth of its height."""
    best, most = 0, -1
    for deg in range(-reach, reach + 1):
        a = math.radians(deg)
        z = pos[:, 1] * math.sin(a) + pos[:, 2] * math.cos(a)
        low = z.min()
        n = int((z < low + 0.02 * (z.max() - low)).sum())
        if n > most or (n == most and abs(deg) < abs(best)):
            best, most = deg, n
    return best


# -- meshes ------------------------------------------------------------------------------

def mesh_object(name, pos, tris):
    me = bpy.data.meshes.new(name)
    me.vertices.add(len(pos))
    me.vertices.foreach_set('co', np.asarray(pos, dtype=np.float32).reshape(-1))
    me.loops.add(len(tris) * 3)
    me.loops.foreach_set('vertex_index', np.asarray(tris, dtype=np.int32).reshape(-1))
    me.polygons.add(len(tris))
    me.polygons.foreach_set('loop_start', np.arange(0, len(tris) * 3, 3, dtype=np.int32))
    me.polygons.foreach_set('loop_total', np.full(len(tris), 3, dtype=np.int32))
    me.update(calc_edges=True)
    me.validate()
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def outward(o):
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(o.data)
    bm.free()


def arrays(o):
    me = o.data
    pos = np.empty(len(me.vertices) * 3, dtype=np.float32)
    me.vertices.foreach_get('co', pos)
    me.calc_loop_triangles()
    tris = np.empty(len(me.loop_triangles) * 3, dtype=np.int32)
    me.loop_triangles.foreach_get('vertices', tris)
    return pos.reshape(-1, 3).astype(np.float64), tris.reshape(-1, 3).astype(np.int64)


def low_mesh(high, piece):
    """The raw mesh relaxed and collapsed to the piece's triangles."""
    S.only(high)
    bpy.ops.object.duplicate()
    o = bpy.context.view_layer.objects.active
    o.name = piece['key']
    relax = int(piece.get('relax', 4))
    if relax:
        mod = o.modifiers.new('relax', 'SMOOTH')
        mod.factor = 0.5
        mod.iterations = relax
        bpy.ops.object.modifier_apply(modifier='relax')
    for _ in range(8):
        n = S.triangles(o.data)
        if n <= piece['triangles']:
            break
        mod = o.modifiers.new('dec', 'DECIMATE')
        mod.ratio = max(0.001, piece['triangles'] / n * 0.985)
        mod.use_collapse_triangulate = True
        bpy.ops.object.modifier_apply(modifier='dec')
    else:
        raise RuntimeError('cannot reach %d triangles' % piece['triangles'])
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-6, edges=bm.edges[:])
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(o.data)
    bm.free()
    return o


class Raw:
    """The raw mesh as the low one asks it for colour: the nearest point's. `flat` is every
    vertex's label, `paint` its finished colour in linear light."""

    def __init__(self, pos, tris, flat, paint):
        self.pos, self.tris = pos, tris
        self.tree = BVHTree.FromPolygons([tuple(p) for p in pos], [tuple(int(i) for i in t) for t in tris])
        self.flat, self.paint = flat, paint

    def at(self, p):
        """(the label, the colour in linear light) at the raw mesh's point nearest `p`."""
        where, _, face, _ = self.tree.find_nearest(Vector(p))
        a, b, c = self.tris[face]
        pa, pb, pc = self.pos[a], self.pos[b], self.pos[c]
        w = np.array(where)
        v0, v1, v2 = pb - pa, pc - pa, w - pa
        d00, d01, d11, d20, d21 = v0 @ v0, v0 @ v1, v1 @ v1, v2 @ v0, v2 @ v1
        den = d00 * d11 - d01 * d01 or 1.0
        wb = (d11 * d20 - d01 * d21) / den
        wc = (d00 * d21 - d01 * d20) / den
        ws = np.clip(np.array([1.0 - wb - wc, wb, wc]), 0.0, 1.0)
        ws = ws / (ws.sum() or 1.0)
        return self.flat[(a, b, c)[int(np.argmax(ws))]], (self.paint[[a, b, c]] * ws[:, None]).sum(axis=0)


def place(o, piece, transform_raw):
    """Scale to the row's height and stand as the kind is held; the same transform is
    returned for the raw mesh, which the colours are asked of."""
    lo, hi = S.bounds(o.data)
    kind = piece['kind']
    scale = piece['height'] / (hi.z - lo.z)
    if kind == 'prop':
        # The fist's place: the middle of the shaft's section at `grip` of the length.
        z = lo.z + (hi.z - lo.z) * piece.get('grip', 0.4)
        band = (hi.z - lo.z) * 0.03
        near = [v.co for v in o.data.vertices if abs(v.co.z - z) < band] or [v.co for v in o.data.vertices]
        at = Vector((sum(v.x for v in near) / len(near), sum(v.y for v in near) / len(near), z))
    elif kind == 'scenery':
        at = Vector(((lo.x + hi.x) / 2, (lo.y + hi.y) / 2, lo.z))
    else:
        at = (lo + hi) / 2
    m = Matrix.Diagonal(Vector((scale, scale, scale, 1.0))) @ Matrix.Translation(-at)
    if kind == 'prop' and piece.get('girth', 1.0) != 1.0:
        # A generator fattens what is thin: a shaft is taken in across its length.
        g = piece['girth']
        m = Matrix.Diagonal(Vector((g, g, 1.0, 1.0))) @ m
    if kind == 'prop':
        # As the hand holds it: an ability's prop has no `fit` (CONTENT.md 3.1), so the lean
        # a row of items.toml would give it (the staff's is -20 about Y) is the mesh's.
        m = Euler([math.radians(a) for a in piece.get('hold', (0, 0, 0))], 'XYZ').to_matrix().to_4x4() @ m
    o.data.transform(m)
    o.data.update()
    transform_raw(np.array(m))


# -- the atlas of a prop or a scenery piece -------------------------------------------------

def covered_texels(o, side):
    """For every texel a face of the low mesh covers: (row, column, the point in space)."""
    me = o.data
    uv = me.uv_layers['atlas'].data
    out = {}
    for p in me.polygons:
        ls = list(p.loop_indices)
        pts = [np.array(me.vertices[me.loops[li].vertex_index].co) for li in ls]
        t = np.array([[uv[li].uv[0] * side, (1.0 - uv[li].uv[1]) * side] for li in ls])
        x0, y0 = np.floor(t.min(axis=0) - 1).astype(int)
        x1, y1 = np.ceil(t.max(axis=0) + 1).astype(int)
        x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, side - 1), min(y1, side - 1)
        if x1 < x0 or y1 < y0:
            continue
        ys, xs = np.mgrid[y0:y1 + 1, x0:x1 + 1]
        q = np.stack([xs.reshape(-1) + 0.5, ys.reshape(-1) + 0.5], axis=1)
        a, b, c = t
        den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(den) < 1e-12:
            continue
        wa = ((b[1] - c[1]) * (q[:, 0] - c[0]) + (c[0] - b[0]) * (q[:, 1] - c[1])) / den
        wb = ((c[1] - a[1]) * (q[:, 0] - c[0]) + (a[0] - c[0]) * (q[:, 1] - c[1])) / den
        wc = 1.0 - wa - wb
        # A texel whose centre is within a texel of the face takes it too: the island's rim.
        slack = 1.0 / max(1e-9, math.sqrt(abs(den)))
        inside = (wa >= -slack) & (wb >= -slack) & (wc >= -slack)
        depth = np.minimum(np.minimum(wa, wb), wc)
        for i in np.nonzero(inside)[0]:
            key = (int(ys.reshape(-1)[i]), int(xs.reshape(-1)[i]))
            w = np.clip(np.array([wa[i], wb[i], wc[i]]), 0.0, 1.0)
            w = w / w.sum()
            if key not in out or depth[i] > out[key][0]:
                out[key] = (depth[i], pts[0] * w[0] + pts[1] * w[1] + pts[2] * w[2])
    return out


def spread(rgb, covered, rounds):
    """Covered texels' colours pushed `rounds` texels outward into what nothing covers."""
    rgb, covered = rgb.copy(), covered.copy()
    for _ in range(rounds):
        total = np.zeros_like(rgb)
        count = np.zeros(covered.shape)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            c = np.roll(covered, (dy, dx), axis=(0, 1))
            r = np.roll(rgb, (dy, dx), axis=(0, 1))
            total += r * c[:, :, None]
            count += c
        fresh = ~covered & (count > 0)
        rgb[fresh] = total[fresh] / count[fresh][:, None]
        covered |= fresh
    return rgb, covered


def atlas(o, piece, raw):
    side = piece['texture']
    margin = max(2, side // 32)
    me = o.data
    layer = me.uv_layers.new(name='atlas')
    me.uv_layers.active = layer
    S.only(o)
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.smart_project(angle_limit=math.radians(piece.get('angle', 66.0)), island_margin=piece.get('island_margin', 0.012),
                             area_weight=0.0, correct_aspect=True, scale_to_bounds=False)
    bpy.ops.object.mode_set(mode='OBJECT')
    texels = covered_texels(o, side)
    rgb = np.zeros((side, side, 3))
    covered = np.zeros((side, side), bool)
    for (y, x), (_, p) in sorted(texels.items()):
        rgb[y, x] = raw.at(p)[1]
        covered[y, x] = True
    rgb, reached = spread(rgb, covered, margin)
    rgb[~reached] = rgb[covered].mean(axis=0)
    out = np.empty((side, side, 4), dtype=np.uint8)
    out[:, :, :3] = np.clip(np.rint(S.to_srgb(rgb) * 255.0), 0, 255).astype(np.uint8)
    out[:, :, 3] = 255
    return S.png(out, False), int(covered.sum())


def hand_glb(key, pos, nrm, tex, tris, image):
    """The scenery's container with a prop's axes: `S.geometry` wrote glTF's (+Y up); a
    prop's file is hand space as it stands (+Z the business end), so they are turned back."""
    pos = [(p[0], -p[2], p[1]) for p in pos]
    nrm = [(n[0], -n[2], n[1]) for n in nrm]
    return S.glb(key, pos, nrm, tex, tris, image, False, False)


# -- a plate -----------------------------------------------------------------------------

def plate_obj(o, piece, raw, colours, out_dir):
    """An .obj as the knight pack's plates are: +Y up, facing +Z, a material a colour."""
    me = o.data
    k = len(colours)
    labels = []
    for p in me.polygons:
        pts = [np.array(me.vertices[i].co) for i in p.vertices]
        count = np.zeros(k)
        # Seven points of the face ask the raw mesh; the most common answer is the face's.
        for w in ((1 / 3, 1 / 3, 1 / 3), (0.6, 0.2, 0.2), (0.2, 0.6, 0.2), (0.2, 0.2, 0.6), (0.45, 0.45, 0.1), (0.45, 0.1, 0.45), (0.1, 0.45, 0.45)):
            count[raw.at(pts[0] * w[0] + pts[1] * w[1] + pts[2] * w[2])[0]] += 1
        labels.append(int(np.argmax(count)))
    pos = [np.array(v.co) for v in me.vertices]
    faces = [(tuple(p.vertices), labels[p.index]) for p in me.polygons]
    if piece.get('pair'):
        # The other shoulder's: mirrored across, `pair` metres between the two.
        lo = min(p[0] for p in pos)
        shift = piece['pair'] / 2 - lo
        pos = [p + np.array([shift, 0, 0]) for p in pos]
        n = len(pos)
        pos += [p * np.array([-1, 1, 1]) for p in pos]
        faces += [((f[0] + n, f[2] + n, f[1] + n), lab) for f, lab in faces]
    names = [f'{piece["key"]}_{i}' for i in range(k)]
    key = piece['key']
    with open(os.path.join(out_dir, key + '.mtl'), 'w') as f:
        f.write(f'# {key}: scripts/art/blender-gen3d.py\n')
        for name, c in zip(names, colours):
            f.write(f'\nnewmtl {name}\nKd {c[0]:.6f} {c[1]:.6f} {c[2]:.6f}\nd 1.000000\nillum 1\n')
    with open(os.path.join(out_dir, key + '.obj'), 'w') as f:
        f.write(f'# {key}: scripts/art/blender-gen3d.py\nmtllib {key}.mtl\no {key}\n')
        for p in pos:
            # Blender's (x, y, z) with the front -Y is the pack's (x, z, -y).
            f.write(f'v {p[0]:.5f} {p[2]:.5f} {-p[1]:.5f}\n')
        f.write('s 1\n')
        for i, name in enumerate(names):
            mine = [fc for fc, lab in faces if lab == i]
            if mine:
                f.write(f'usemtl {name}\n')
                for a, b, c in mine:
                    f.write(f'f {a + 1} {b + 1} {c + 1}\n')
    used = sorted(set(lab for _, lab in faces))
    return len(faces), len(pos), used, labels


# -- the look ----------------------------------------------------------------------------

def emission(name, attribute=None, image=None):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new('ShaderNodeOutputMaterial')
    bsdf = nt.nodes.new('ShaderNodeBsdfDiffuse')
    nt.links.new(bsdf.outputs[0], out.inputs['Surface'])
    if attribute:
        a = nt.nodes.new('ShaderNodeAttribute')
        a.attribute_name = attribute
        nt.links.new(a.outputs['Color'], bsdf.inputs['Color'])
    if image:
        t = nt.nodes.new('ShaderNodeTexImage')
        t.image = image
        t.interpolation = 'Linear'
        nt.links.new(t.outputs['Color'], bsdf.inputs['Color'])
    return mat


def paint_vertices(o, colours_per_vertex):
    """A colour attribute `col` on the points, in linear light (what Cycles reads)."""
    me = o.data
    attr = me.attributes.new('col', 'FLOAT_COLOR', 'POINT')
    lin = S.to_linear(np.asarray(colours_per_vertex, dtype=np.float64))
    rgba = np.concatenate([lin, np.ones((len(lin), 1))], axis=1).astype(np.float32)
    attr.data.foreach_set('color', rgba.reshape(-1))


def look(scene, shown, path, size=420):
    """`shown` objects side by side, seen from the front three-quarter and from behind.
    (Called last: it moves the meshes about.)"""
    for o in bpy.data.objects:
        o.hide_render = o not in shown
    width = 0.0
    for o in shown:
        lo, hi = S.bounds(o.data)
        o.data.transform(Matrix.Translation(-(lo + hi) / 2))
        width = max(width, (hi - lo).length)
    for i, o in enumerate(shown):
        o.location = Vector((i * width * 1.05, 0, 0))
    scene.cycles.samples = 24
    scene.render.resolution_x = size * len(shown)
    scene.render.resolution_y = size
    scene.render.film_transparent = False
    scene.world.use_nodes = True
    bg = scene.world.node_tree.nodes['Background']
    bg.inputs[0].default_value = (0.42, 0.42, 0.46, 1)
    bg.inputs[1].default_value = 0.9
    sun = bpy.data.lights.new('sun', 'SUN')
    sun.energy = 2.2
    so = bpy.data.objects.new('sun', sun)
    scene.collection.objects.link(so)
    so.rotation_euler = (math.radians(50), math.radians(10), math.radians(-30))
    cam = bpy.data.cameras.new('cam')
    cam.type = 'ORTHO'
    cam.ortho_scale = width * 1.05 * len(shown)
    co = bpy.data.objects.new('cam', cam)
    scene.collection.objects.link(co)
    scene.camera = co
    rot = Euler((math.radians(72), 0, 0), 'XYZ')
    co.rotation_euler = rot
    co.location = Vector((width * 1.05 * (len(shown) - 1) / 2, 0, 0)) + rot.to_matrix() @ Vector((0, 0, 10 * width))
    for name, yaw in (('front', 35.0), ('back', 215.0)):
        for o in shown:
            o.rotation_euler = (0, 0, math.radians(yaw))
        scene.render.filepath = path[:-4] + '_' + name + '.png'
        bpy.ops.render.render(write_still=True)


# -- one piece ---------------------------------------------------------------------------

def make(piece, out_dir):
    scene = S.reset()
    key = piece['key']
    pos, col, tris = read_ply(piece['raw'])
    # The generator's frame (TripoSR: +Z up, the picture's viewer on +X) to Blender's.
    pos = turned(pos, piece.get('frame', (0, 0, -90)))
    raw_n = len(tris)
    pos, col, tris, crumbs = without_crumbs(pos, col, tris)
    high = mesh_object(key + '_raw', pos, tris)
    outward(high)
    pos, tris = arrays(high)
    seen = col
    k = piece['colours']
    colours, label = palette(col, k, piece.get('light', 0.2))
    colours = vivid(colours, piece.get('vivid', 1.0))
    if piece.get('back', 'auto') in ('auto', 'mirror'):
        label, col, moved = back_as_front(pos, tris, col, label, colours, piece.get('back', 'auto'))
        log('BACK %s %d of %d vertices painted as their mirror image is' % (key, moved, len(pos)))
    label = voted(label, k, tris, piece.get('votes', VOTES))
    # The row's own turn, now that the colours no longer ask where the viewer stood.
    turn = Euler([math.radians(a) for a in piece.get('turn', (0, 0, 0))], 'XYZ').to_matrix().to_4x4()
    if piece['kind'] == 'scenery' and piece.get('level', True):
        tilt = piece['tilt'] if 'tilt' in piece else tilt_of(pos)
        log('LEVEL %s stood up by %d degrees' % (key, tilt))
        turn = turn @ Euler((math.radians(tilt), 0, 0), 'XYZ').to_matrix().to_4x4()
    high.data.transform(turn)
    pos = pos @ np.array(turn.to_3x3()).T
    low = low_mesh(high, piece)
    state = {'pos': pos}

    def transform_raw(m):
        state['pos'] = state['pos'] @ m[:3, :3].T + m[:3, 3]
        high.data.transform(Matrix(m.tolist()))
    place(low, piece, transform_raw)
    # The raw mesh's finished paint: its area's colour, the soft gradient, the occlusion.
    shade = np.ones(len(pos))
    strength = piece.get('ao', AO)
    if piece['kind'] != 'plate' and strength > 0:
        shade = smoothed(occlusion(scene, high, piece), tris, 1)
        shade = 1.0 - strength + strength * shade
    paint = S.to_linear(colours)[label] * tone(col, label, k, tris, piece.get('keep', 0.6), piece.get('soft', 12))[:, None] * shade[:, None]
    raw = Raw(state['pos'], tris, label, paint)
    for p in low.data.polygons:
        p.use_smooth = True
    low.data.use_auto_smooth = True
    low.data.auto_smooth_angle = math.radians(piece.get('smooth', 50.0))
    n_tris = S.triangles(low.data)
    if piece['kind'] == 'plate':
        n_faces, n_verts, used, labels = plate_obj(low, piece, raw, colours, out_dir)
        log('MADE %s plate raw=%d crumbs=%d triangles=%d vertices=%d colours=%d' % (key, raw_n, crumbs, n_faces, n_verts, len(used)))
        # For the look: the faces' colours as an attribute.
        attr = low.data.attributes.new('col', 'FLOAT_COLOR', 'FACE')
        lin = S.to_linear(colours)
        attr.data.foreach_set('color', np.concatenate([lin[labels], np.ones((len(labels), 1))], axis=1).astype(np.float32).reshape(-1))
        low.data.materials.clear()
        low.data.materials.append(emission('look_low', attribute='col'))
    else:
        image, texels = atlas(low, piece, raw)
        pos_w, nrm, tex, tri_w = S.geometry(low, piece.get('smooth', 50.0))
        if piece['kind'] == 'prop':
            data = hand_glb(key, pos_w, nrm, tex, tri_w, image)
        else:
            data = S.glb(key, pos_w, nrm, tex, tri_w, image, False, False)
        with open(os.path.join(out_dir, key + '.glb'), 'wb') as f:
            f.write(data)
        with open(os.path.join(out_dir, key + '_atlas.png'), 'wb') as f:
            f.write(image)
        lo = [min(p[i] for p in pos_w) for i in range(3)]
        hi = [max(p[i] for p in pos_w) for i in range(3)]
        log('MADE %s %s raw=%d crumbs=%d triangles=%d vertices=%d texels=%d png=%d glb=%d lo=%.3f,%.3f,%.3f hi=%.3f,%.3f,%.3f' % (
            key, piece['kind'], raw_n, crumbs, len(tri_w), len(pos_w), texels, len(image), len(data), *lo, *hi))
        img = bpy.data.images.load(os.path.join(out_dir, key + '_atlas.png'))
        low.data.materials.clear()
        low.data.materials.append(emission('look_low', image=img))
    if piece.get('look', True):
        paint_vertices(high, seen)
        high.data.materials.append(emission('look_raw', attribute='col'))
        flat = mesh_object(key + '_flat', state['pos'], tris)
        paint_vertices(flat, S.to_srgb(paint))
        flat.data.materials.append(emission('look_flat', attribute='col'))
        look(scene, [high, flat, low], os.path.join(out_dir, key + '_look.png'))
    log('COLOURS %s %s' % (key, ' '.join('#%02x%02x%02x' % tuple(int(round(c * 255)) for c in rgb) for rgb in colours)))
    return n_tris


def main():
    spec = json.load(open(sys.argv[sys.argv.index('--') + 1]))
    failed = []
    for piece in spec['pieces']:
        try:
            make(piece, spec['out'])
        except Exception as e:  # one bad piece must not hide the others
            import traceback
            traceback.print_exc()
            log('FAILED', piece['key'], repr(e))
            failed.append(piece['key'])
    log('DONE', len(spec['pieces']) - len(failed), 'made,', len(failed), 'failed', ' '.join(failed))
    if failed:
        sys.exit(1)


if __name__ == '__main__':
    main()
