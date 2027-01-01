# Scenery models (CONTENT.md 14) baked from CC0 kit files, in Blender 3.3 headless; run by
# scripts/art/scenery.py, which writes the spec:
#
#   blender -b --python scripts/art/blender-scenery.py -- SPEC.json
#
# The spec names the kits' directories, the output directory and a list of models. A model
# is a list of parts (a kit's .gltf, or a mesh the pipeline made with UVs into a kit's
# texture), each scaled, turned and moved in Blender's axes (metres, +Z up, the front is
# -Y: a glTF file's +Z). The parts are joined, decimated to the model's triangle budget,
# stood on the origin, unwrapped to one new atlas and the kit materials' base colour (their
# texture times their vertex colours, which is how the kits tint apples and blades) is
# baked into it with a baked ambient occlusion multiplied in. The result is written here as
# a .glb with one mesh, one material and the atlas as an embedded PNG: this script writes
# the container and the PNG itself, so that the same spec gives the same bytes.
#
# Nothing here reads the clock, a random source or the machine's name. Cycles' samples are
# seeded by the scene's fixed seed.
#
# Two kinds of model are not a kit's parts joined: a tree may keep only a share of its leaf
# cards (`cards`, thin_cards), and a far crown (`crown`, make_crown) is made from its tree's
# own .glb, which must already be in the output directory: an opaque hull of the opaque
# texels of the tree's leaf cards over a trunk of a few triangles, painted with what a ray
# from outside meets of the tree.
import json
import math
import os
import struct
import sys
import zlib

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

AO_SAMPLES = 48
COLOUR_SAMPLES = 16
# The kits' metals are pale in base colour and get their weight from a metalness the game
# does not shade with: their base colour is multiplied by this instead.
METALS = ('MI_Trim_Metal', 'MI_Trim_Metal_Vertex', 'MI_MetalOrnaments')
METAL_TINT = (0.56, 0.58, 0.64)
# Rounding of what is written: a tenth of a millimetre, 1/8192 of the atlas, 1/1024 of a normal.
POS_Q, UV_Q, NRM_Q = 1e-4, 1.0 / 8192.0, 1.0 / 1024.0


def log(*a):
    print('SCENERY', *a)
    sys.stdout.flush()


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = 'CYCLES'
    s.cycles.device = 'CPU'
    s.cycles.use_denoising = False
    s.cycles.seed = 0
    s.cycles.use_animated_seed = False
    s.cycles.use_adaptive_sampling = False
    s.render.threads_mode = 'FIXED'
    s.render.threads = 4
    s.view_settings.view_transform = 'Standard'
    s.world = bpy.data.worlds.new('w')
    s.world.light_settings.distance = 1.0
    return s


def only(o):
    bpy.ops.object.select_all(action='DESELECT')
    o.select_set(True)
    bpy.context.view_layer.objects.active = o


def base_name(mat):
    n = mat.name
    return n.rsplit('.', 1)[0] if len(n) > 4 and n[-4] == '.' and n[-3:].isdigit() else n


def placement(part):
    s = part.get('scale', 1.0)
    s = (s, s, s) if isinstance(s, (int, float)) else s
    t = [math.radians(a) for a in part.get('turn', (0, 0, 0))]
    return (Matrix.Translation(Vector(part.get('move', (0, 0, 0))))
            @ Euler(t, 'XYZ').to_matrix().to_4x4()
            @ Matrix.Diagonal(Vector((s[0], s[1], s[2], 1.0))))


def bounds(me):
    lo = Vector((1e9,) * 3)
    hi = Vector((-1e9,) * 3)
    for v in me.vertices:
        lo = Vector(map(min, lo, v.co))
        hi = Vector(map(max, hi, v.co))
    return lo, hi


def import_file(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    new = [o for o in bpy.data.objects if o not in before]
    meshes = [o for o in new if o.type == 'MESH']
    if not meshes:
        raise RuntimeError('no mesh in ' + path)
    bpy.ops.object.select_all(action='DESELECT')
    for o in meshes:
        o.select_set(True)
        for m in list(o.modifiers):
            o.modifiers.remove(m)
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.object.parent_clear(type='CLEAR_KEEP_TRANSFORM')
    if len(meshes) > 1:
        bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    for x in new:
        if x.name in bpy.data.objects and x != o and x.type != 'MESH':
            bpy.data.objects.remove(x)
    return o


def filter_materials(o, keep, drop):
    if not keep and not drop:
        return
    bm = bmesh.new()
    bm.from_mesh(o.data)
    names = [base_name(m) for m in o.data.materials]
    gone = [f for f in bm.faces
            if (keep and names[f.material_index] not in keep) or names[f.material_index] in drop]
    bmesh.ops.delete(bm, geom=gone, context='FACES')
    bm.to_mesh(o.data)
    bm.free()


def colour_source(mat):
    """The socket that feeds the material's base colour, or its constant; and its alpha."""
    nt = mat.node_tree
    bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    base, alpha = bsdf.inputs['Base Color'], bsdf.inputs['Alpha']
    return (nt, bsdf, base.links[0].from_socket if base.links else None, tuple(base.default_value),
            alpha.links[0].from_socket if alpha.links else None, alpha.default_value)


def regrade(o, part):
    """A part's own colours: `tint` multiplies, `hsv` shifts the hue (0.5 is none) and
    scales saturation and value, and `floor` (linear rgb) lifts every channel darker than it
    to it, last. The materials are the part's own (each import makes its own), so nothing
    leaks to another part."""
    only_mats = part.get('regrade_only')
    for mat in o.data.materials:
        tint, hsv, floor = part.get('tint'), part.get('hsv'), part.get('floor')
        if only_mats and base_name(mat) not in only_mats:
            tint, hsv, floor = None, None, None
        if base_name(mat) in METALS and part.get('metal', True):
            tint = [a * b for a, b in zip(tint or (1.0, 1.0, 1.0), METAL_TINT)]
        if not tint and not hsv and not floor:
            continue
        nt, bsdf, src, const, _, _ = colour_source(mat)
        last = src
        if last is None:
            rgb = nt.nodes.new('ShaderNodeRGB')
            rgb.outputs[0].default_value = const
            last = rgb.outputs[0]
        if hsv:
            n = nt.nodes.new('ShaderNodeHueSaturation')
            n.inputs['Hue'].default_value = hsv[0]
            n.inputs['Saturation'].default_value = hsv[1]
            n.inputs['Value'].default_value = hsv[2]
            nt.links.new(last, n.inputs['Color'])
            last = n.outputs[0]
        if tint:
            n = nt.nodes.new('ShaderNodeMixRGB')
            n.blend_type = 'MULTIPLY'
            n.inputs['Fac'].default_value = 1.0
            n.inputs['Color2'].default_value = (tint[0], tint[1], tint[2], 1.0)
            nt.links.new(last, n.inputs['Color1'])
            last = n.outputs[0]
        if floor:
            n = nt.nodes.new('ShaderNodeMixRGB')
            n.blend_type = 'LIGHTEN'
            n.inputs['Fac'].default_value = 1.0
            n.inputs['Color2'].default_value = (floor[0], floor[1], floor[2], 1.0)
            nt.links.new(last, n.inputs['Color1'])
            last = n.outputs[0]
        nt.links.new(last, bsdf.inputs['Base Color'])


RELIEF = {}


def relief_image(img, base):
    """The shading of a kit's normal map as a picture (2026-12-30, TB-234): the height whose
    slopes the map's normals are (a Poisson solve over the tile, which repeats), its broad swells
    taken out (a high pass of an eighth of the tile), in standard deviations, and the sign that
    makes the ridges the base colour's lighter parts (the kits paint their furrows darker).
    Returned as linear values about 0: the caller scales it."""
    w, h = img.size
    a = np.empty(w * h * 4, dtype=np.float32)
    img.pixels.foreach_get(a)
    a = a.reshape(h, w, 4).astype(np.float64)                  # rows bottom first: v up, as +Y
    n = a[:, :, :3] * 2.0 - 1.0
    nz = np.maximum(n[:, :, 2], 0.2)
    gx, gy = -n[:, :, 0] / nz, -n[:, :, 1] / nz
    kx = 2.0 * np.pi * np.fft.fftfreq(w)[None, :]
    ky = 2.0 * np.pi * np.fft.fftfreq(h)[:, None]
    k2 = kx * kx + ky * ky
    k2[0, 0] = 1.0
    hf = (-1j * kx * np.fft.fft2(gx) - 1j * ky * np.fft.fft2(gy)) / k2
    hf[0, 0] = 0.0
    sigma = w / 8.0
    hf *= 1.0 - np.exp(-0.5 * k2 * sigma * sigma)
    height = np.real(np.fft.ifft2(hf))
    height /= max(height.std(), 1e-9)
    if base is not None and tuple(base.size) == (w, h):
        b = np.empty(w * h * 4, dtype=np.float32)
        base.pixels.foreach_get(b)
        lum = b.reshape(h, w, 4)[:, :, :3].astype(np.float64).mean(axis=2)
        c = float(np.corrcoef(lum.ravel(), height.ravel())[0, 1])
        if c < 0.0:
            height = -height
        log('RELIEF %s from %s: correlation with %s %.3f' % (img.name, 'height' if c >= 0 else '-height', base.name, c))
    return np.clip(height, -2.5, 2.5)


def relief(o, strength):
    """`relief` on a part (2026-12-30, TB-234): each of its materials with a normal map has its
    base colour multiplied by 1 + strength times the map's height (`relief_image`), so that the
    ridges the kit lights with its normal map are in the baked colour (the game shades a
    scenery model by its vertex normals alone: without it a kit's bark is a flat, smooth
    paint)."""
    for mat in o.data.materials:
        nt = mat.node_tree
        nmap = next((x for x in nt.nodes if x.type == 'NORMAL_MAP' and x.inputs['Color'].links), None)
        if nmap is None:
            continue
        tex = nmap.inputs['Color'].links[0].from_node
        bases = [x for x in nt.nodes if x.type == 'TEX_IMAGE' and x is not tex and x.image is not None
                 and x.image.colorspace_settings.name == 'sRGB']
        key = (tex.image.name, float(strength))
        if key not in RELIEF:
            height = relief_image(tex.image, bases[0].image if bases else None)
            w, h = tex.image.size
            shade = 1.0 + float(strength) * height
            pix = np.ones((h, w, 4), dtype=np.float32)
            pix[:, :, 0] = pix[:, :, 1] = pix[:, :, 2] = shade
            img = bpy.data.images.new('relief_%s_%g' % (tex.image.name, strength), w, h, alpha=False, float_buffer=True)
            img.colorspace_settings.name = 'Non-Color'
            img.pixels.foreach_set(pix.ravel())
            RELIEF[key] = img
        node = nt.nodes.new('ShaderNodeTexImage')
        node.image = RELIEF[key]
        node.interpolation = tex.interpolation
        if tex.inputs['Vector'].links:
            nt.links.new(tex.inputs['Vector'].links[0].from_socket, node.inputs['Vector'])
        _, bsdf, src, const, _, _ = colour_source(mat)
        mul = nt.nodes.new('ShaderNodeMixRGB')
        mul.blend_type = 'MULTIPLY'
        mul.inputs['Fac'].default_value = 1.0
        if src is not None:
            nt.links.new(src, mul.inputs['Color1'])
        else:
            mul.inputs['Color1'].default_value = const
        nt.links.new(node.outputs['Color'], mul.inputs['Color2'])
        nt.links.new(mul.outputs[0], bsdf.inputs['Base Color'])


def made_mesh(part, kits, n):
    """A mesh the pipeline made: vertices, faces, a UV per face corner into `tex`."""
    me = bpy.data.meshes.new('made%d' % n)
    me.from_pydata([tuple(v) for v in part['verts']], [], [tuple(f) for f in part['faces']])
    uv = me.uv_layers.new(name='UVMap')
    flat = [c for face in part['uvs'] for c in face]
    for i, c in enumerate(flat):
        uv.data[i].uv = (c[0], 1.0 - c[1])
    kit, name = part['tex'].split(':')
    mat = bpy.data.materials.new('made%d' % n)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = next(x for x in nt.nodes if x.type == 'BSDF_PRINCIPLED')
    tex = nt.nodes.new('ShaderNodeTexImage')
    tex.image = bpy.data.images.load(os.path.join(kits[kit], name))
    nt.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
    me.materials.append(mat)
    for p in me.polygons:
        p.use_smooth = bool(part.get('smooth'))
    me.update()
    o = bpy.data.objects.new('made%d' % n, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def pieces_of(bm):
    """The faces of a bmesh parted into pieces (faces joined by an edge), each with its area,
    largest first (ties by the first face's index: the same file gives the same order)."""
    bm.faces.ensure_lookup_table()
    seen, out = set(), []
    for f in bm.faces:
        if f.index in seen:
            continue
        stack, piece = [f], []
        seen.add(f.index)
        while stack:
            g = stack.pop()
            piece.append(g)
            for e in g.edges:
                for h in e.link_faces:
                    if h.index not in seen:
                        seen.add(h.index)
                        stack.append(h)
        out.append((sum(g.calc_area() for g in piece), -f.index, piece))
    out.sort(key=lambda p: (p[0], p[1]), reverse=True)
    return [p[2] for p in out]


def keep_pieces(o, n):
    """`pieces`: only the part's `n` largest pieces by area, its corners that share a place
    welded first (a kit's bark comes split at every hard edge). A dead tree's trunk is one
    piece and each limb another: a snag is its trunk and a few limbs (2026-12-30, TB-205)."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-4)
    gone = [f for piece in pieces_of(bm)[n:] for f in piece]
    bmesh.ops.delete(bm, geom=gone, context='FACES')
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()


def keep_below(o, z):
    """`below`: only the faces with a corner under `z` metres of the kit file (a trunk broken
    there: the faces across the break stay whole, so its end is ragged, and the bark tube is
    open, a hollow log) (2026-12-30, TB-205)."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    gone = [f for f in bm.faces if min(v.co.z for v in f.verts) >= z]
    bmesh.ops.delete(bm, geom=gone, context='FACES')
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()


def grow(o, spec):
    """`grow`: an old tree from a kit tree, in the kit file's own space (its origin the
    trunk's foot), before the part is placed (2026-12-30, TB-205). `height` times as tall and
    `spread` times as wide; but the bole, the trunk below `bole` metres of the kit file and
    easing back over `ease` metres above it, is thickened by `trunk` only, about its own line,
    so that the trunk and its roots stay in proportion. A leaf part says `cards`: each card
    (the faces its corners join) is moved whole, its middle to where the grown crown puts it,
    its size times `cards`: a leaf drawn at the crown's scale reads as a shingle (the oak at
    twice its size has leaf cards twice as large, which reads coarse, not old). `low`
    (2026-12-30, TB-206): the bole's own height factor, the crown above it then `height` times
    the kit's from the bole's top up, so that a crown grows tall on a trunk that stays short (a
    lime's habit)."""
    kh, ks = spec['height'], spec['spread']
    if spec.get('low') is None:
        def zmap(z):
            return z * kh
    else:
        kl, base = spec['low'], spec['bole']

        def zmap(z):
            return z * kl if z < base else base * kl + (z - base) * kh
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bm.verts.ensure_lookup_table()
    if spec.get('cards') is not None:
        kc = spec['cards']
        seen = set()
        for v in bm.verts:
            if v.index in seen:
                continue
            stack, card = [v], []
            seen.add(v.index)
            while stack:
                u = stack.pop()
                card.append(u)
                for e in u.link_edges:
                    w = e.other_vert(u)
                    if w.index not in seen:
                        seen.add(w.index)
                        stack.append(w)
            mid = sum((u.co for u in card), Vector()) / len(card)
            to = Vector((mid.x * ks, mid.y * ks, zmap(mid.z)))
            for u in card:
                u.co = to + (u.co - mid) * kc
    else:
        kt, top, ease = spec.get('trunk', ks), spec['bole'], spec.get('ease', 2.0)
        co = np.array([v.co[:] for v in bm.verts])
        # The bole's line: the middle of the bark in slices of about half a metre up to the
        # bole's top; above it the last slice's middle holds (the drawing-in has eased off).
        n = max(2, int(math.ceil(top / 0.5)))
        zs, mids = [], []
        for k in range(n):
            z0, z1 = top * k / n, top * (k + 1) / n
            s = co[(co[:, 2] >= z0) & (co[:, 2] < z1)]
            if len(s):
                zs.append((z0 + z1) / 2)
                mids.append(s[:, :2].mean(axis=0))
        zs, mids = np.array(zs), np.array(mids)
        for v in bm.verts:
            x, y, z = v.co
            t = min(1.0, max(0.0, (z - top) / ease)) if ease > 0 else float(z > top)
            t = t * t * (3.0 - 2.0 * t)
            s = (kt / ks) * (1.0 - t) + t
            mx, my = float(np.interp(z, zs, mids[:, 0])) * ks, float(np.interp(z, zs, mids[:, 1])) * ks
            v.co = Vector((mx + (x * ks - mx) * s, my + (y * ks - my) * s, zmap(z)))
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()


def build(model, kits):
    objs = []
    for n, part in enumerate(model['parts']):
        if 'file' in part:
            kit, name = part['file'].split(':')
            o = import_file(os.path.join(kits[kit], name + '.gltf'))
            filter_materials(o, part.get('keep'), part.get('drop', ()))
            if part.get('uv_scale'):
                # `uv_scale` (2026-12-30, TB-234): the kit's own coordinates times this, so that
                # a tiling picture repeats less often (a giant's bark ridges as wide as its
                # atlas can draw them).
                k = float(part['uv_scale'])
                for layer in o.data.uv_layers:
                    for d in layer.data:
                        d.uv = (d.uv.x * k, d.uv.y * k)
            if part.get('pieces'):
                keep_pieces(o, part['pieces'])
            if part.get('below') is not None:
                keep_below(o, part['below'])
            if part.get('grow'):
                grow(o, part['grow'])
            if part.get('centre'):
                lo, hi = bounds(o.data)
                o.data.transform(Matrix.Translation(Vector((-(lo.x + hi.x) / 2, -(lo.y + hi.y) / 2, -lo.z))))
        else:
            o = made_mesh(part, kits, n)
        regrade(o, part)
        if part.get('relief'):
            relief(o, part['relief'])
        o.data.transform(placement(part))
        if placement(part).determinant() < 0:
            o.data.flip_normals()
        o.data.update()
        objs.append(o)
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active
    o.data.transform(placement({'scale': model.get('scale', 1.0), 'turn': (0, 0, model.get('turn', 0.0))}))
    o.data.update()
    return o


def stand(o, model):
    """Stood on the origin: the middle of its footprint on the ground, or for a thing on a
    wall the foot of its back; or where the recipe says (`origin`, in the joined parts'
    own coordinates; `foot`, the same across and the lowest point up)."""
    # What no triangle uses must not count: a collapse leaves such points behind.
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-5, edges=bm.edges[:])
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bm.to_mesh(o.data)
    bm.free()
    lo, hi = bounds(o.data)
    at = model.get('origin')
    if at is None and model.get('foot') is not None:
        # A tree: its trunk's foot (the kit file's own origin, scaled), on the ground.
        at = (model['foot'][0], model['foot'][1], lo.z)
    if at is None:
        back = hi.y if model.get('mount') == 'wall' else (lo.y + hi.y) / 2
        at = ((lo.x + hi.x) / 2, back, lo.z)
    o.data.transform(Matrix.Translation(-Vector(at)))
    o.data.update()


def triangles(me):
    return sum(len(p.vertices) - 2 for p in me.polygons)


def triangulate(o):
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bm.to_mesh(o.data)
    bm.free()


def select_faces(o, wanted):
    """Make `o` active with exactly the faces `wanted` says selected, in face mode; returns
    whether any is."""
    only(o)
    me = o.data
    bpy.context.tool_settings.mesh_select_mode = (False, False, True)
    for v in me.vertices:
        v.select = False
    for e in me.edges:
        e.select = False
    some = False
    for p in me.polygons:
        p.select = bool(wanted(p))
        some |= p.select
    return some


def thin_cards(o, shared, share):
    """Keep `share` of the leaf cards: the faces of a shared material, a card being the faces
    its corners join. Cards are counted in the order of their first face, which is the kit
    file's order, and card i is kept when floor((i + 1) s) > floor(i s), in thousandths: a
    half keeps every second card, evenly through the crown. No random source: the same file
    keeps the same cards. Returns the cards there were and the cards kept."""
    names = [base_name(m) for m in o.data.materials]
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bm.faces.ensure_lookup_table()
    seen, cards = set(), []
    for f in bm.faces:
        if f.index in seen or names[f.material_index] not in shared:
            continue
        stack, card = [f], []
        seen.add(f.index)
        while stack:
            g = stack.pop()
            card.append(g)
            for v in g.verts:
                for h in v.link_faces:
                    if h.index not in seen and names[h.material_index] in shared:
                        seen.add(h.index)
                        stack.append(h)
        cards.append(card)
    s = int(round(share * 1000))
    gone = [f for i, card in enumerate(cards) if (i + 1) * s // 1000 == i * s // 1000 for f in card]
    kept = len(cards) - sum(1 for i in range(len(cards)) if (i + 1) * s // 1000 == i * s // 1000)
    bmesh.ops.delete(bm, geom=gone, context='FACES')
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()
    return len(cards), kept


def decimate(o, budget, shared, weld=False, keep=None):
    """Collapse to the budget. Faces of a shared material (leaf cards) are left whole: they
    are set aside as an object of their own while the rest is collapsed. `weld`: the rest's
    corners that share a place are first made one point (a kit tree's bark comes split at
    every hard edge, so that a collapse could only shrink each face alone, into shards).
    `keep` (2026-12-30, TB-206): corners lower than this height (the model's metres as
    stored) are collapsed last, so that a giant's bole and roots, which a body stands
    against, keep the kit's own shape and the limbs give up the triangles (Blender's
    collapse with an inverted group: the group's edges cost their length more)."""
    me = o.data
    if triangles(me) <= budget:
        return o
    names = [base_name(m) for m in me.materials]
    aside = None
    if any(names[p.material_index] in shared for p in me.polygons):
        select_faces(o, lambda p: names[p.material_index] in shared)
        before = set(bpy.data.objects)
        bpy.ops.object.mode_set(mode='EDIT')
        bpy.ops.mesh.separate(type='SELECTED')
        bpy.ops.object.mode_set(mode='OBJECT')
        aside = next(x for x in bpy.data.objects if x not in before)
    fixed = triangles(aside.data) if aside else 0
    if weld:
        bm = bmesh.new()
        bm.from_mesh(o.data)
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-4)
        bm.to_mesh(o.data)
        bm.free()
        o.data.update()
    only(o)
    if keep is not None:
        group = o.vertex_groups.new(name='keep')
        group.add([v.index for v in o.data.vertices if v.co.z < keep], 1.0, 'REPLACE')
    for _ in range(6):
        n = triangles(o.data)
        if n + fixed <= budget:
            break
        mod = o.modifiers.new('dec', 'DECIMATE')
        mod.ratio = max(0.02, (budget - fixed) / n * 0.985)
        mod.use_collapse_triangulate = True
        if keep is not None:
            mod.vertex_group = 'keep'
            mod.invert_vertex_group = True
            mod.vertex_group_factor = 1.0
        bpy.ops.object.modifier_apply(modifier='dec')
    else:
        raise RuntimeError('cannot reach %d triangles' % budget)
    if keep is not None:
        o.vertex_groups.remove(o.vertex_groups['keep'])
    if aside:
        bpy.ops.object.select_all(action='DESELECT')
        o.select_set(True)
        aside.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.join()
    return bpy.context.view_layer.objects.active


def unwrap(o, model, shared):
    """The new atlas layer: every face its own texels (smart projection), but the faces of
    a shared material, which keep their own coordinates inside the rectangle the model gives
    them (a tree's leaf cards all show the one leaf picture)."""
    me = o.data
    names = [base_name(m) for m in me.materials]
    layer = me.uv_layers.new(name='atlas')
    me.uv_layers.active = layer

    def free(p):
        return names[p.material_index] not in shared

    def project():
        bpy.ops.object.mode_set(mode='EDIT')
        bpy.ops.uv.smart_project(angle_limit=math.radians(model.get('angle', 66.0)),
                                 island_margin=model.get('island_margin', 0.012),
                                 area_weight=0.0, correct_aspect=True, scale_to_bounds=False)
        bpy.ops.object.mode_set(mode='OBJECT')
    bole = model.get('bole') or {}
    if bole.get('texels', 1.0) != 1.0:
        # `bole` (2026-12-30, TB-206): the faces lower than `top` (the model's metres before
        # its storing scale) are projected apart from the rest, given `texels` times the
        # rest's texels a metre, and both packed again together: a giant's bole is what a
        # body stands against, its limbs are seen from twenty metres and more.
        top = bole['top'] * model.get('scale', 1.0)
        sets = [lambda p: free(p) and p.center.z < top, lambda p: free(p) and p.center.z >= top]
        for wanted in sets:
            if select_faces(o, wanted):
                project()
        uv = me.uv_layers['atlas'].data

        def sizes(wanted):
            a3, a2 = 0.0, 0.0
            for p in me.polygons:
                if wanted(p):
                    c = [uv[li].uv for li in p.loop_indices]
                    a3 += p.area
                    a2 += 0.5 * abs(sum(c[i].x * c[i - 1].y - c[i - 1].x * c[i].y for i in range(len(c))))
            return a3, a2
        (l3, l2), (h3, h2) = sizes(sets[0]), sizes(sets[1])
        if l2 > 0.0 and h2 > 0.0:
            k = bole['texels'] * math.sqrt((l3 / l2) / (h3 / h2))
            for p in me.polygons:
                if sets[0](p):
                    for li in p.loop_indices:
                        uv[li].uv = uv[li].uv * k
            select_faces(o, free)
            bpy.ops.object.mode_set(mode='EDIT')
            ts = bpy.context.scene.tool_settings
            sync, ts.use_uv_select_sync = ts.use_uv_select_sync, True
            bpy.ops.uv.pack_islands(rotate=True, margin=model.get('island_margin', 0.012))
            ts.use_uv_select_sync = sync
            bpy.ops.object.mode_set(mode='OBJECT')
    elif select_faces(o, free):
        project()
    rest = model.get('rest', (0.0, 0.0, 1.0, 1.0))
    if model.get('aspect'):
        # `aspect` (2026-12-30, TB-234): the islands are packed into a square and the square is
        # laid into `rest`; a rectangle twice as tall as wide (a tree's bark half) halved every
        # texel's reach across, so that the bark had half the texels round the trunk that it
        # had up it. Stretched across by the rectangle's shape first and packed unturned, they
        # come out of it square.
        factor = (rest[3] - rest[1]) / (rest[2] - rest[0])
        uv = me.uv_layers['atlas'].data
        for p in me.polygons:
            if free(p):
                for li in p.loop_indices:
                    uv[li].uv = (uv[li].uv.x * factor, uv[li].uv.y)
        select_faces(o, free)
        bpy.ops.object.mode_set(mode='EDIT')
        ts = bpy.context.scene.tool_settings
        sync, ts.use_uv_select_sync = ts.use_uv_select_sync, True
        bpy.ops.uv.pack_islands(rotate=False, margin=model.get('island_margin', 0.012))
        ts.use_uv_select_sync = sync
        bpy.ops.object.mode_set(mode='OBJECT')
    uv = me.uv_layers['atlas'].data
    for p in me.polygons:
        r = shared.get(names[p.material_index], rest)
        for li in p.loop_indices:
            u, v = uv[li].uv
            if names[p.material_index] in shared:
                u, v = u % 1.0 if not 0.0 <= u <= 1.0 else u, v % 1.0 if not 0.0 <= v <= 1.0 else v
            # Rectangles are given with v down (as a picture is read); Blender's v is up.
            uv[li].uv = (r[0] + u * (r[2] - r[0]), (1.0 - r[3]) + v * (r[3] - r[1]))


def target_nodes(o, image):
    for mat in o.data.materials:
        nt = mat.node_tree
        node = nt.nodes.get('bake_target') or nt.nodes.new('ShaderNodeTexImage')
        node.name = 'bake_target'
        node.image = image
        for n in nt.nodes:
            n.select = False
        node.select = True
        nt.nodes.active = node


def emit(o, what):
    """Every material's surface becomes an emission of its base colour (`what` = colour),
    of white, or of its alpha: a bake of EMIT is then exactly that, unlit."""
    for mat in o.data.materials:
        nt, bsdf, src, const, asrc, aconst = colour_source(mat)
        em = nt.nodes.get('bake_emit') or nt.nodes.new('ShaderNodeEmission')
        em.name = 'bake_emit'
        for link in list(em.inputs['Color'].links):
            nt.links.remove(link)
        if what == 'colour':
            if src is not None:
                nt.links.new(src, em.inputs['Color'])
            else:
                em.inputs['Color'].default_value = const
        elif what == 'white':
            em.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
        elif asrc is not None:
            nt.links.new(asrc, em.inputs['Color'])
        else:
            em.inputs['Color'].default_value = (aconst, aconst, aconst, 1.0)
        out = next(n for n in nt.nodes if n.type == 'OUTPUT_MATERIAL' and n.is_active_output)
        nt.links.new(em.outputs[0], out.inputs['Surface'])


def pixels(image):
    w, h = image.size
    a = np.empty(w * h * 4, dtype=np.float32)
    image.pixels.foreach_get(a)
    return a.reshape(h, w, 4)[::-1]


def bake(scene, o, kind, side, colourspace, samples, margin):
    img = bpy.data.images.new('bake_' + kind, side, side, alpha=True)
    img.colorspace_settings.name = colourspace
    img.generated_color = (0.0, 0.0, 0.0, 0.0)
    target_nodes(o, img)
    only(o)
    scene.cycles.samples = samples
    scene.render.bake.margin = margin
    bpy.ops.object.bake(type='AO' if kind == 'ao' else 'EMIT', margin=margin, use_clear=True)
    return pixels(img)


def to_linear(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(np.maximum(c, 0.0), 1.0 / 2.4) - 0.055)


def spread(rgb, have):
    """`rgb` with every texel `have` does not hold filled from the nearest that it does:
    a ring at a time, each new texel the mean of its neighbours already filled."""
    rgb, have = rgb.copy(), have.copy()
    while not have.all():
        total = np.zeros_like(rgb)
        count = np.zeros(have.shape)
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            near = np.roll(have, step, axis=axis)
            colour = np.roll(rgb, step, axis=axis)
            # No wrapping round the atlas's edge.
            edge = [slice(None), slice(None)]
            edge[axis] = 0 if step == 1 else -1
            near[tuple(edge)] = False
            total += np.where(near[:, :, None], colour, 0.0)
            count += near
        new = ~have & (count > 0)
        if not new.any():
            break
        rgb[new] = total[new] / count[new][:, None]
        have |= new
    return rgb


def png(rgba, alpha):
    """An 8-bit PNG, RGB or RGBA, rows top first, filter 0, zlib 9."""
    h, w = rgba.shape[:2]
    data = rgba if alpha else rgba[:, :, :3]
    raw = b''.join(b'\x00' + data[y].tobytes() for y in range(h))

    def chunk(tag, body):
        return struct.pack('>I', len(body)) + tag + body + struct.pack('>I', zlib.crc32(tag + body) & 0xffffffff)
    head = struct.pack('>IIBBBBB', w, h, 8, 6 if alpha else 2, 0, 0, 0)
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', head) + chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b'')


def atlas(scene, o, model, shared):
    side = model['texture']
    margin = max(2, side // 32)
    cutout = bool(model.get('cutout'))
    # A ground under a standing thing, so that feet and undersides are occluded as they
    # will be in the world. It is not baked: it only shadows.
    ground = None
    if model.get('mount') != 'wall' and model.get('ground', True):
        gm = bpy.data.meshes.new('ground')
        gm.from_pydata([(-50, -50, -0.002), (50, -50, -0.002), (50, 50, -0.002), (-50, 50, -0.002)], [], [(0, 1, 2, 3)])
        ground = bpy.data.objects.new('ground', gm)
        scene.collection.objects.link(ground)
    # `ao_distance` (2026-12-30, TB-206): how far the occlusion looks, in the model's metres
    # as stored (1 by default: 2 m of a tree stored at a half, 6 m of a giant stored at a
    # sixth, which leaves a giant's bole black to a body's height).
    scene.world.light_settings.distance = model.get('ao_distance', 1.0)
    ao = bake(scene, o, 'ao', side, 'Non-Color', AO_SAMPLES, margin)[:, :, 0]
    scene.world.light_settings.distance = 1.0
    if ground is not None:
        bpy.data.objects.remove(ground)
    emit(o, 'colour')
    colour = bake(scene, o, 'colour', side, 'sRGB', COLOUR_SAMPLES, margin)
    covered = colour[:, :, 3] > 0.5
    rgb = to_linear(colour[:, :, :3].astype(np.float64))
    k = model.get('ao', 0.6)
    shade = 1.0 - k + k * np.clip(ao.astype(np.float64), 0.0, 1.0)
    # A shared rectangle is many faces' texels at once: no one face's occlusion is true of it.
    for r in shared.values():
        x0, y0, x1, y1 = [int(round(c * side)) for c in r]
        shade[y0:y1, x0:x1] = 1.0
    if model.get('fill') == 'near':
        # A model of thin limbs has faces smaller than a texel. The bake leaves what it
        # did not reach black, and a texel it reached in part dark by the part it missed:
        # a bake of white says how much of each texel was reached, the colour and the
        # occlusion are divided by it, and what was reached less than half takes the
        # colour of the nearest texel that was.
        emit(o, 'white')
        cover = bake(scene, o, 'cover', side, 'Non-Color', COLOUR_SAMPLES, margin)[:, :, 0]
        cover = np.clip(cover.astype(np.float64), 0.0, 1.0)
        whole = cover >= 0.5
        part = np.where(whole, cover, 1.0)
        rgb = rgb / part[:, :, None]
        shade = 1.0 - k + k * np.clip(ao.astype(np.float64) / part, 0.0, 1.0)
        rgb = spread(rgb * shade[:, :, None], whole)
    else:
        rgb = rgb * shade[:, :, None]
        # (Meant: what no face covers takes the mean of what is covered. The bake leaves
        # alpha 1 everywhere, so nothing is "not covered" and those texels stay black: under
        # the bake's margin of side/32 texels that is seen only where a face is smaller
        # than a texel. Kept as it is so that the models baked this way keep their bytes;
        # a new model says `fill='near'`.)
        mean = rgb[covered].mean(axis=0) if covered.any() else np.zeros(3)
        rgb[~covered] = mean
    out = np.empty((side, side, 4), dtype=np.uint8)
    out[:, :, :3] = np.clip(np.rint(to_srgb(rgb) * 255.0), 0, 255).astype(np.uint8)
    out[:, :, 3] = 255
    if cutout:
        emit(o, 'alpha')
        a = bake(scene, o, 'alpha', side, 'Non-Color', COLOUR_SAMPLES, margin)
        alpha = np.where(a[:, :, 3] > 0.5, a[:, :, 0], 0.0)
        out[:, :, 3] = np.clip(np.rint(alpha * 255.0), 0, 255).astype(np.uint8)
    return png(out, cutout)


def geometry(o, smooth_angle):
    """Vertices and triangles as they are written: glTF's axes (+Y up, the front +Z)."""
    me = o.data
    if smooth_angle is not None:
        only(o)
        bpy.ops.mesh.customdata_custom_splitnormals_clear()
        for p in me.polygons:
            p.use_smooth = True
        me.use_auto_smooth = True
        me.auto_smooth_angle = math.radians(smooth_angle)
    me.calc_normals_split()
    me.calc_loop_triangles()
    uv = me.uv_layers['atlas'].data
    index, pos, nrm, tex, tris = {}, [], [], [], []
    for t in me.loop_triangles:
        corner = []
        for li in t.loops:
            loop = me.loops[li]
            p = me.vertices[loop.vertex_index].co
            n = loop.normal
            c = uv[li].uv
            key = (round(p.x / POS_Q), round(p.y / POS_Q), round(p.z / POS_Q),
                   round(n.x / NRM_Q), round(n.y / NRM_Q), round(n.z / NRM_Q),
                   round(c[0] / UV_Q), round(c[1] / UV_Q))
            at = index.get(key)
            if at is None:
                at = len(pos)
                index[key] = at
                pos.append((key[0] * POS_Q, key[2] * POS_Q, -key[1] * POS_Q))
                length = math.sqrt(key[3] ** 2 + key[4] ** 2 + key[5] ** 2) or 1.0
                nrm.append((key[3] / length, key[5] / length, -key[4] / length))
                tex.append((min(1.0, max(0.0, key[6] * UV_Q)), min(1.0, max(0.0, 1.0 - key[7] * UV_Q))))
            corner.append(at)
        if len(set(corner)) == 3:
            tris.append(corner)
    return pos, nrm, tex, tris


def glb(key, pos, nrm, tex, tris, image, cutout, two_sided):
    def pad(b, fill):
        return b + fill * ((4 - len(b) % 4) % 4)
    p = np.array(pos, dtype='<f4')
    n = np.array(nrm, dtype='<f4')
    t = np.array(tex, dtype='<f4')
    wide = len(pos) > 65535
    i = np.array(tris, dtype='<u4' if wide else '<u2').reshape(-1)
    chunks = [p.tobytes(), n.tobytes(), t.tobytes(), pad(i.tobytes(), b'\x00'), pad(image, b'\x00')]
    views, at = [], 0
    for c in chunks:
        views.append({'buffer': 0, 'byteOffset': at, 'byteLength': len(c)})
        at += len(c)
    views[3]['byteLength'] = i.nbytes
    views[4]['byteLength'] = len(image)
    for v, target in zip(views[:4], (34962, 34962, 34962, 34963)):
        v['target'] = target
    material = {'name': key, 'doubleSided': bool(two_sided),
                'pbrMetallicRoughness': {'baseColorTexture': {'index': 0}, 'metallicFactor': 0.0, 'roughnessFactor': 1.0}}
    if cutout:
        material['alphaMode'] = 'MASK'
        material['alphaCutoff'] = 0.5
    doc = {
        'asset': {'version': '2.0', 'generator': 'gamengine scenery-pipeline'},
        'scene': 0, 'scenes': [{'nodes': [0]}], 'nodes': [{'mesh': 0, 'name': key}],
        'meshes': [{'name': key, 'primitives': [{'attributes': {'POSITION': 0, 'NORMAL': 1, 'TEXCOORD_0': 2},
                                                  'indices': 3, 'material': 0}]}],
        'materials': [material],
        'textures': [{'source': 0, 'sampler': 0}],
        'samplers': [{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 33071, 'wrapT': 33071}],
        'images': [{'bufferView': 4, 'mimeType': 'image/png'}],
        'accessors': [
            {'bufferView': 0, 'componentType': 5126, 'count': len(pos), 'type': 'VEC3',
             'min': [float(x) for x in p.min(axis=0)], 'max': [float(x) for x in p.max(axis=0)]},
            {'bufferView': 1, 'componentType': 5126, 'count': len(pos), 'type': 'VEC3'},
            {'bufferView': 2, 'componentType': 5126, 'count': len(pos), 'type': 'VEC2'},
            {'bufferView': 3, 'componentType': 5125 if wide else 5123, 'count': int(i.size), 'type': 'SCALAR'},
        ],
        'bufferViews': views,
        'buffers': [{'byteLength': at}],
    }
    js = pad(json.dumps(doc, separators=(',', ':'), sort_keys=True).encode(), b' ')
    body = b''.join(chunks)
    return (struct.pack('<III', 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(body))
            + struct.pack('<II', len(js), 0x4E4F534A) + js + struct.pack('<II', len(body), 0x004E4942) + body)


def make(model, kits, out_dir):
    scene = reset()
    key = model['key']
    o = build(model, kits)
    triangulate(o)
    source = triangles(o.data)
    shared = {k: tuple(v) for k, v in model.get('shared', {}).items()}
    if model.get('cards') is not None:
        had, kept = thin_cards(o, shared, model['cards'])
        log('CARDS %s kept %d of %d (%.3f)' % (key, kept, had, model['cards']))
    bole = model.get('bole') or {}
    keep = bole['top'] * model.get('scale', 1.0) if bole.get('keep') else None
    o = decimate(o, model['triangles'], shared, bool(model.get('weld')), keep)
    stand(o, model)
    unwrap(o, model, shared)
    image = atlas(scene, o, model, shared)
    smooth = model.get('smooth', 50.0 if triangles(o.data) < source else None)
    pos, nrm, tex, tris = geometry(o, smooth)
    data = glb(key, pos, nrm, tex, tris, image, bool(model.get('cutout')), model.get('two_sided', True))
    with open(os.path.join(out_dir, key + '.glb'), 'wb') as f:
        f.write(data)
    lo = [min(p[k] for p in pos) for k in range(3)]
    hi = [max(p[k] for p in pos) for k in range(3)]
    log('MADE %s source=%d triangles=%d vertices=%d png=%d glb=%d lo=%.3f,%.3f,%.3f hi=%.3f,%.3f,%.3f' % (
        key, source, len(tris), len(pos), len(image), len(data), lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]))


def read_glb(path):
    """A .glb this script wrote: positions in Blender's axes, the atlas coordinates as a
    picture is read (0 to 1, y down), the triangles, and the atlas (RGBA, 0 to 255, rows top
    first; the PNG is the one png() writes: 8 bits, filter 0, one IDAT)."""
    data = open(path, 'rb').read()
    jl = struct.unpack_from('<I', data, 12)[0]
    doc = json.loads(data[20:20 + jl])
    body = data[20 + jl + 8:]

    def view(i):
        v = doc['bufferViews'][i]
        return body[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']]
    acc = doc['accessors']
    gpos = np.frombuffer(view(acc[0]['bufferView']), dtype='<f4').reshape(-1, 3)
    uv = np.frombuffer(view(acc[2]['bufferView']), dtype='<f4').reshape(-1, 2).astype(np.float64)
    wide = acc[3]['componentType'] == 5125
    tris = np.frombuffer(view(acc[3]['bufferView']), dtype='<u4' if wide else '<u2').reshape(-1, 3).astype(np.int64)
    pos = np.stack([gpos[:, 0], -gpos[:, 2], gpos[:, 1]], axis=1).astype(np.float64)
    pngb = view(doc['images'][0]['bufferView'])
    at, idat, w, h, ch = 8, b'', 0, 0, 4
    while at < len(pngb):
        n, tag = struct.unpack_from('>I4s', pngb, at)
        chunk = pngb[at + 8:at + 8 + n]
        if tag == b'IHDR':
            w, h, _, kind = struct.unpack_from('>IIBB', chunk)
            ch = 4 if kind == 6 else 3
        elif tag == b'IDAT':
            idat += chunk
        at += 12 + n
    raw = np.frombuffer(zlib.decompress(idat), dtype=np.uint8).reshape(h, w * ch + 1)[:, 1:].reshape(h, w, ch)
    rgba = np.full((h, w, 4), 255, dtype=np.uint8)
    rgba[:, :, :ch] = raw
    return pos, uv, tris, rgba


def leaf_points(pos, uv, tris, rgba, rects, steps=10):
    """Points over the tree's leaf cards (the triangles whose atlas coordinates lie in a
    shared rectangle) where the leaf picture is opaque: a grid of each triangle's
    barycentric coordinates, read against the atlas's alpha."""
    h, w = rgba.shape[:2]
    leaf = np.zeros(len(tris), dtype=bool)
    for x0, y0, x1, y1 in rects:
        t = uv[tris]
        leaf |= ((t[:, :, 0] >= x0 - 1e-6) & (t[:, :, 0] <= x1 + 1e-6)
                 & (t[:, :, 1] >= y0 - 1e-6) & (t[:, :, 1] <= y1 + 1e-6)).all(axis=1)
    bary = np.array([(i / steps, j / steps, 1.0 - (i + j) / steps)
                     for i in range(steps + 1) for j in range(steps + 1 - i)])
    lt = tris[leaf]
    pts = np.einsum('kc,tcd->tkd', bary, pos[lt]).reshape(-1, 3)
    tuv = np.einsum('kc,tcd->tkd', bary, uv[lt]).reshape(-1, 2)
    px = np.clip((tuv[:, 0] * w).astype(np.int64), 0, w - 1)
    py = np.clip((tuv[:, 1] * h).astype(np.int64), 0, h - 1)
    return pts[rgba[py, px, 3] >= 128], leaf


def star_hull(points, rings, n, cone, percentile, turn):
    """A closed hull about the leaf points, lumpy where the crown is: corners on `rings`
    rings of `n` directions from the crown's middle (in the crown's own box, so that a pine
    is a cone and an oak an umbrella), each ring turned half a step from the one below, a
    corner under the lowest ring and one over the highest; each corner as far out along its
    direction as `percentile` of the leaf points within `cone` (a cosine) of it reach. The
    faces between are triangles: 2 n rings of them."""
    lo, hi = points.min(axis=0), points.max(axis=0)
    mid = (lo + hi) / 2
    half = np.maximum((hi - lo) / 2, 1e-3)
    q = (points - mid) / half
    qn = q / np.maximum(np.linalg.norm(q, axis=1, keepdims=True), 1e-9)

    def reach(d):
        d = np.asarray(d, dtype=np.float64)
        d = d / np.linalg.norm(d)
        c = qn @ d
        for k in (cone, cone - 0.1, cone - 0.25, -1.0):
            near = c >= k
            if near.sum() >= 8:
                break
        r = float(np.percentile(q[near] @ d, percentile))
        return mid + half * d * max(r, 0.25)
    verts = [reach((0.0, 0.0, -1.0))]
    for k in range(rings):
        el = -90.0 + 180.0 * (k + 1) / (rings + 1)
        for i in range(n):
            az = math.radians(turn + 360.0 * i / n + (180.0 / n) * k)
            e = math.radians(el)
            verts.append(reach((math.cos(e) * math.cos(az), math.cos(e) * math.sin(az), math.sin(e))))
    verts.append(reach((0.0, 0.0, 1.0)))
    faces = [(0, 1 + (i + 1) % n, 1 + i) for i in range(n)]
    for k in range(rings - 1):
        lo_, hi_ = 1 + k * n, 1 + (k + 1) * n
        for i in range(n):
            j = (i + 1) % n
            faces += [(lo_ + i, lo_ + j, hi_ + i), (lo_ + j, hi_ + j, hi_ + i)]
    top, apex = 1 + (rings - 1) * n, len(verts) - 1
    faces += [(top + i, top + (i + 1) % n, apex) for i in range(n)]
    return [tuple(v) for v in verts], faces


def clusters(points, k, rounds=12):
    """The points parted into k lumps by k-means, its centres seeded by the farthest point
    from those already chosen, from the first point: the same points give the same lumps."""
    if k <= 1:
        return np.zeros(len(points), dtype=np.int64)
    c = [points[0]]
    for _ in range(1, k):
        d = np.min([np.linalg.norm(points - q, axis=1) for q in c], axis=0)
        c.append(points[int(np.argmax(d))])
    c = np.array(c)
    for _ in range(rounds):
        lab = np.argmin(np.stack([np.linalg.norm(points - q, axis=1) for q in c]), axis=0)
        c = np.array([points[lab == j].mean(axis=0) if (lab == j).any() else c[j] for j in range(k)])
    return lab


def crown_trunk(pos, tris, leaf, bottom, sides, turn, line=False, hull=None):
    """The trunk under a far crown: an open prism of `sides` faces from the ground into the
    crown, as thick as the tree's own trunk where a body passes it (the bark's corners
    between a tenth and a third of the way up to the crown's lowest corner), on the trunk's
    own line. `line` (2026-12-30, TB-206): its top on the bark's own middle between two
    thirds of the way up and the crown's lowest corner, not on that corner, and as high as
    the first of the crown's lumps straight above it (`hull`, the lumps' corners and faces):
    a giant's crown of ten lumps has its lowest corner on a lump that hangs at its side, and
    a trunk drawn to it slants where the tree's stands, or stops short of the crown."""
    bark = np.unique(tris[~leaf].reshape(-1))
    p = pos[bark]
    if line:
        upper = p[(p[:, 2] >= 0.66 * bottom[2]) & (p[:, 2] <= bottom[2])]
        if len(upper) >= 3:
            bottom = (float(upper[:, 0].mean()), float(upper[:, 1].mean()), bottom[2])
        if hull is not None:
            bvh = BVHTree.FromPolygons([tuple(c) for c in hull[0]], [tuple(f) for f in hull[1]], all_triangles=True)
            hit = bvh.ray_cast(Vector((bottom[0], bottom[1], bottom[2] - 0.01)), Vector((0.0, 0.0, 1.0)))
            if hit[0] is not None:
                bottom = (bottom[0], bottom[1], float(hit[0].z))
    z0, z1 = 0.1 * bottom[2], 0.33 * bottom[2]
    slab = p[(p[:, 2] >= z0) & (p[:, 2] <= z1)]
    if len(slab) < 3:
        slab = p[p[:, 2] <= max(z1, np.percentile(p[:, 2], 10))]
    at = slab[:, :2].mean(axis=0)
    r = float(np.percentile(np.linalg.norm(slab[:, :2] - at, axis=1), 70))
    # A little into the crown, so that no gap shows between them from any side.
    top = bottom[2] + 0.3
    ring_lo = [(at[0] + r * math.cos(math.radians(turn + 360 * i / sides)),
                at[1] + r * math.sin(math.radians(turn + 360 * i / sides)), 0.0) for i in range(sides)]
    ring_hi = [(bottom[0] + 0.7 * r * math.cos(math.radians(turn + 360 * i / sides)),
                bottom[1] + 0.7 * r * math.sin(math.radians(turn + 360 * i / sides)), top) for i in range(sides)]
    verts = ring_lo + ring_hi
    faces = []
    for i in range(sides):
        j = (i + 1) % sides
        faces += [(i, j, sides + j), (i, sides + j, sides + i)]
    return verts, faces, r


def paint_crown(o, tree, side, sub, reach):
    """The far crown's atlas: for each texel a few points over it, each a ray from outside
    the crown (`reach` metres out along the face's normal) inward, through the tree's
    triangles, to the first that is opaque in the tree's own atlas; its colour there. The
    tree's colours as the game draws them, so the change from one to the other is a change
    of shape and not of paint. Texels a ray found nothing for, or no face covers, take the
    nearest that one did."""
    pos, uv, tris, rgba = tree
    th, tw = rgba.shape[:2]
    lin = to_linear(rgba[:, :, :3].astype(np.float64) / 255.0)
    bvh = BVHTree.FromPolygons([tuple(p) for p in pos], [tuple(int(i) for i in t) for t in tris], all_triangles=True)
    me = o.data
    me.calc_normals_split()
    me.calc_loop_triangles()
    layer = me.uv_layers['atlas'].data
    acc = np.zeros((side, side, 3))
    hits = np.zeros((side, side))
    span = float(np.linalg.norm(pos.max(axis=0) - pos.min(axis=0)))

    def colour(origin, d):
        start, gone = Vector(origin), 0.0
        limit = reach + span
        for _ in range(96):
            loc, _, idx, dist = bvh.ray_cast(start, d, limit - gone)
            if loc is None:
                return None
            a, b, c = (Vector(pos[i]) for i in tris[idx])
            v0, v1, v2 = b - a, c - a, loc - a
            d00, d01, d11 = v0.dot(v0), v0.dot(v1), v1.dot(v1)
            d20, d21 = v2.dot(v0), v2.dot(v1)
            den = d00 * d11 - d01 * d01 or 1e-12
            wb = (d11 * d20 - d01 * d21) / den
            wc = (d00 * d21 - d01 * d20) / den
            t = uv[tris[idx]]
            u = (1 - wb - wc) * t[0] + wb * t[1] + wc * t[2]
            x, y = min(tw - 1, max(0, int(u[0] * tw))), min(th - 1, max(0, int(u[1] * th)))
            if rgba[y, x, 3] >= 128:
                return lin[y, x]
            gone += dist + 1e-4
            start = loc + d * 1e-4
        return None
    for t in me.loop_triangles:
        P = [Vector(me.vertices[i].co) for i in t.vertices]
        N = [Vector(me.loops[li].normal) for li in t.loops]
        U = [(layer[li].uv[0] * side, (1.0 - layer[li].uv[1]) * side) for li in t.loops]
        (ax, ay), (bx, by), (cx, cy) = U
        den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        if abs(den) < 1e-12:
            continue
        for y in range(max(0, int(min(ay, by, cy))), min(side, int(max(ay, by, cy)) + 1)):
            for x in range(max(0, int(min(ax, bx, cx))), min(side, int(max(ax, bx, cx)) + 1)):
                for sy in range(sub):
                    for sx in range(sub):
                        px, py = x + (sx + 0.5) / sub, y + (sy + 0.5) / sub
                        w0 = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / den
                        w1 = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / den
                        w2 = 1.0 - w0 - w1
                        if min(w0, w1, w2) < -1e-6:
                            continue
                        p = P[0] * w0 + P[1] * w1 + P[2] * w2
                        n = (N[0] * w0 + N[1] * w1 + N[2] * w2).normalized()
                        c = colour(p + n * reach, -n)
                        if c is not None:
                            acc[y, x] += c
                            hits[y, x] += 1
    have = hits > 0
    rgb = np.where(have[:, :, None], acc / np.maximum(hits, 1)[:, :, None], 0.0)
    return spread(rgb, have), int(have.sum())


def make_crown(model, out_dir):
    """A far crown (`crown`: the tree's key and the hull's numbers) from the tree's .glb in
    `out_dir`, in the tree's own space (its origin, its size as stored): drawn in the tree's
    place where the tree is too far for its cards to be worth their cost."""
    reset()
    key, spec = model['key'], model['crown']
    tree = read_glb(os.path.join(out_dir, spec['tree'] + '.glb'))
    pos, uv, tris, rgba = tree
    pts, leaf = leaf_points(pos, uv, tris, rgba, [tuple(r) for r in spec['rects']])
    # One hull, or `lumps` of them (the leaf points parted by k-means, seeded by the farthest
    # points from the first: no random source), with sky between them as the tree has.
    lab = clusters(pts, spec.get('lumps', 1))
    verts, faces = [], []
    for j in range(lab.max() + 1):
        part = pts[lab == j]
        v, f = star_hull(part, spec.get('rings', 4), spec.get('n', 8), spec.get('cone', 0.86),
                         spec.get('percentile', 92.0), spec.get('turn', 0.0))
        # `size`: the hull drawn in about its middle, so that at the distance where it takes
        # over it covers what the tree's cards still cover there (they thin with distance).
        mid = (part.min(axis=0) + part.max(axis=0)) / 2
        v = [tuple(mid + (np.array(c) - mid) * spec.get('size', 1.0)) for c in v]
        faces += [tuple(len(verts) + i for i in t) for t in f]
        verts += v
    tverts, tfaces, radius = crown_trunk(pos, tris, leaf, min(verts, key=lambda c: c[2]), spec.get('trunk', 4),
                                         spec.get('turn', 0.0), bool(spec.get('line')), (verts, faces))
    base = len(verts)
    me = bpy.data.meshes.new(key)
    me.from_pydata(verts + tverts, [], faces + [tuple(base + i for i in f) for f in tfaces])
    me.materials.append(bpy.data.materials.new('crown'))
    me.update()
    o = bpy.data.objects.new(key, me)
    bpy.context.scene.collection.objects.link(o)
    smooth = model.get('smooth', 180.0)
    if smooth is not None:
        only(o)
        for p in me.polygons:
            p.use_smooth = True
        me.use_auto_smooth = True
        me.auto_smooth_angle = math.radians(smooth)
    unwrap(o, model, {})
    side = model['texture']
    rgb, painted = paint_crown(o, tree, side, spec.get('sub', 3), spec.get('reach', 1.0))
    # `gain`: the paint's light against the tree's as the game draws both (measured on
    # captures: a hull shows more of the outer, lit leaves than the cards between them).
    rgb = rgb * spec.get('gain', 1.0)
    out = np.empty((side, side, 4), dtype=np.uint8)
    out[:, :, :3] = np.clip(np.rint(to_srgb(rgb) * 255.0), 0, 255).astype(np.uint8)
    out[:, :, 3] = 255
    image = png(out, False)
    pos2, nrm, tex, tris2 = geometry(o, None)
    data = glb(key, pos2, nrm, tex, tris2, image, False, False)
    with open(os.path.join(out_dir, key + '.glb'), 'wb') as f:
        f.write(data)
    lo = [min(p[k] for p in pos2) for k in range(3)]
    hi = [max(p[k] for p in pos2) for k in range(3)]
    log('MADE %s crown of %s leafpoints=%d painted=%d trunk_r=%.3f triangles=%d vertices=%d png=%d glb=%d '
        'lo=%.3f,%.3f,%.3f hi=%.3f,%.3f,%.3f' % (key, spec['tree'], len(pts), painted, radius, len(tris2), len(pos2),
                                                 len(image), len(data), lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]))


def main():
    spec = json.load(open(sys.argv[sys.argv.index('--') + 1]))
    failed = []
    for model in spec['models']:
        try:
            if model.get('crown'):
                make_crown(model, spec['out'])
                continue
            make(model, spec['kits'], spec['out'])
        except Exception as e:  # one bad recipe must not hide the others
            import traceback
            traceback.print_exc()
            log('FAILED', model['key'], repr(e))
            failed.append(model['key'])
    log('DONE', len(spec['models']) - len(failed), 'made,', len(failed), 'failed', ' '.join(failed))
    if failed:
        sys.exit(1)


# (Run by Blender this is the main module; blender-gen3d.py imports it for its helpers.)
if __name__ == '__main__':
    main()
