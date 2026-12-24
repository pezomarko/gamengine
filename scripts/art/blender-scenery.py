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
    scales saturation and value. The materials are the part's own (each import makes its
    own), so nothing leaks to another part."""
    only_mats = part.get('regrade_only')
    for mat in o.data.materials:
        tint, hsv = part.get('tint'), part.get('hsv')
        if only_mats and base_name(mat) not in only_mats:
            tint, hsv = None, None
        if base_name(mat) in METALS and part.get('metal', True):
            tint = [a * b for a, b in zip(tint or (1.0, 1.0, 1.0), METAL_TINT)]
        if not tint and not hsv:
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
        nt.links.new(last, bsdf.inputs['Base Color'])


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


def build(model, kits):
    objs = []
    for n, part in enumerate(model['parts']):
        if 'file' in part:
            kit, name = part['file'].split(':')
            o = import_file(os.path.join(kits[kit], name + '.gltf'))
            filter_materials(o, part.get('keep'), part.get('drop', ()))
            if part.get('centre'):
                lo, hi = bounds(o.data)
                o.data.transform(Matrix.Translation(Vector((-(lo.x + hi.x) / 2, -(lo.y + hi.y) / 2, -lo.z))))
        else:
            o = made_mesh(part, kits, n)
        regrade(o, part)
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


def decimate(o, budget, shared):
    """Collapse to the budget. Faces of a shared material (leaf cards) are left whole: they
    are set aside as an object of their own while the rest is collapsed."""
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
    only(o)
    for _ in range(6):
        n = triangles(o.data)
        if n + fixed <= budget:
            break
        mod = o.modifiers.new('dec', 'DECIMATE')
        mod.ratio = max(0.02, (budget - fixed) / n * 0.985)
        mod.use_collapse_triangulate = True
        bpy.ops.object.modifier_apply(modifier='dec')
    else:
        raise RuntimeError('cannot reach %d triangles' % budget)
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
    any_free = select_faces(o, lambda p: names[p.material_index] not in shared)
    if any_free:
        bpy.ops.object.mode_set(mode='EDIT')
        bpy.ops.uv.smart_project(angle_limit=math.radians(model.get('angle', 66.0)),
                                 island_margin=model.get('island_margin', 0.012),
                                 area_weight=0.0, correct_aspect=True, scale_to_bounds=False)
        bpy.ops.object.mode_set(mode='OBJECT')
    rest = model.get('rest', (0.0, 0.0, 1.0, 1.0))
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
    ao = bake(scene, o, 'ao', side, 'Non-Color', AO_SAMPLES, margin)[:, :, 0]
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
    o = decimate(o, model['triangles'], shared)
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


def main():
    spec = json.load(open(sys.argv[sys.argv.index('--') + 1]))
    failed = []
    for model in spec['models']:
        try:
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
