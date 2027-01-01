# A person (BODIES.md 3.1, CONTENT.md 3.2): a DRESSED body and the armour cut for it, from
# Quaternius' CC0 packs *Universal Base Characters* (a base body, a hairstyle, the beard)
# and *Modular Character Outfits - Fantasy* (the Peasant and Ranger parts), in Blender 3.3
# headless. scripts/art/build.py writes the spec from a row of scripts/art/people.toml and
# runs this (scripts/art/blender.sh):
#
#   scripts/art/blender.sh scripts/art/blender-body.py SPEC.json
#
#   { "base": ".../Superhero_Female_FullBody.gltf", "out": "DIR", "budget": 8900,
#     "hair_share": 900, "hair": ".../Hair_Long.gltf", "beard": null, "head": 1.0,
#     "clothes": [ PART, ... ],
#     "markers": [ {"kind": "part", ...PART}, {"kind": "cape", ...}, {"kind": "rigid", ...} ],
#     "cuts": { "hood": {"parts": [PART, ...]}, "cape": {"cape": {...}}, ... } }
#
#   PART = { "role": "shirt", "file": ".../Female_Peasant_Body.gltf",
#            "objects": ["Peasant_Body"] or null,   the meshes of the file taken (name endings)
#            "material": "MI_Peasant" or null,      the faces taken (the pack's own skin goes)
#            "ratio": 0.3, "widen": 1.0,            decimation; a loose fit, about the spine
#            "inflate": [0.012], "clear": 0.012, "raise": 0.03 }   armour only, see below
#
# Every file is read where its pack has it (people.toml [dir]). Every part of both packs is
# skinned to one UE-style armature, so the parts are re-bound to the base body's armature
# and exported with it: `body.glb` (the person) and one file a cut share one skeleton and
# one set of rest pivots.
#
# The dress step. The clothes are part of the person's model and the skin they cover is
# cut, not hidden (cloth laid over the base's muscles came through at every bend): the
# legs and feet go whole, the head and neck stay whole, and a face of the torso or an arm
# goes when cloth lies along its normal (COVER) or just under it, except the ring of faces
# round an opening (a neckline, a cuff), which stays so that no hole shows. What is left of
# the skin is three materials for the atlas (gltf-atlas.py --crop): `skin_face` (the face's
# own island of the pack's texture), `skin_head` (the rest of the head and the neck),
# `skin_arms` (hands, arms, a neckline) and `skin_scalp` (the head under the hair, which
# the atlas paints in the hair's colour). `head` scales the head, its hair and its face
# about the neck (a boy's head is big for his body).
#
# Markers are what names a person at a glance: a part of the packs worn as it is (a
# shoulder plate, bracers, a belt; a hood, which is pushed out and cleared from the head as
# the armour's is), a cape of ours (cape_mesh: a short cape, a shawl, a mantle, by its
# numbers), a rigid thing bound whole to a bone (a quiver on the back), a plate (a
# flat-coloured .obj of the knight pack fitted to what a bone moves: a helm on the skull,
# shoulder plates on the chest; its colours go to `palette.json`, a cell each, for the
# atlas), a crest of ours (a fin along the top of the helm).
#
# The budget. Each part is decimated by its ratio; the skin takes what the budget leaves
# after them and the hair's share, the face spared; the hair takes what is then left.
#
# The armour. A cut is an overlay or the source of a patch (build.py): its parts are
# pushed out along their normals (`inflate`), cleared from the skin and the hair under
# them (`clear`), a waistband raised (`raise`), as the bare bodies' cuts were. Bones are
# renamed to MODELS.md 2; `prop_r`, `prop_l` (in the palms) and `prop_back` (behind the
# chest) are added. Everything is exported at the pack's size, without images: build.py
# packs the atlas (gltf-atlas.py) and scales the files to the person's frame
# (glb-retarget.py).
import json
import math
import sys
import bpy
import bmesh
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

argv = sys.argv[sys.argv.index('--') + 1:]
spec = json.load(open(argv[0]))
out = spec['out']
BUDGET = int(spec['budget'])
HAIR_SHARE = int(spec['hair_share'])
HEAD = float(spec.get('head', 1.0))
# How far along a skin face's normal cloth counts as covering it, and how far under it
# (the base is broader than the body the outfits were cut for: its chest stood proud of
# the shirt).
COVER, UNDER = 0.09, 0.035
TUCK = 0.03                # metres under the top of what it is worn under a part ends
SUNK = 0.015               # metres the ring of covered skin round an opening sinks under the cloth
SPECK = 0.006              # square metres: less bare skin than this in one patch is no opening
GLOVE = 0.0015             # metres a glove lies over the skin of the hand
GLOVE_FITS = 0.005         # and how far beside the hand's its fingers may be before it is moved
STUB = 0.012               # metres a finger's skin goes on inside a cut-off glove (its rim is oblique)
STUB_THIN = 0.7            # and how thin it is at its end in there: it must not come through
CUFF = 0.035               # metres a glove goes on behind the wrist, up the sleeve
CUFF_SUNK = 0.006          # and how far under the skin it ends in there: it must not come through
FACE_SPARED = 0.3          # the face's share of the skin's decimation (0 untouched, 1 as any)
FINGERS = ('index_', 'middle_', 'pinky_', 'ring_', 'thumb_')
SKINS = ('skin_face', 'skin_head', 'skin_arms', 'skin_scalp')     # the skin's materials, for the atlas
# The rig's names (MODELS.md 2) for the pack's; the bones are renamed at the end.
REN = {'pelvis': 'hips', 'spine_01': 'spine', 'spine_02': 'chest', 'neck_01': 'neck', 'Head': 'head'}
for _s in 'lr':
    REN.update({f'upperarm_{_s}': f'upper_arm_{_s}', f'lowerarm_{_s}': f'forearm_{_s}',
                f'calf_{_s}': f'shin_{_s}', f'ball_{_s}': f'toe_{_s}'})
PACK = {v: k for k, v in REN.items()}

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=spec['base'])
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
base_meshes = [o for o in bpy.data.objects if o.type == 'MESH']
body = max(base_meshes, key=lambda o: len(o.data.vertices))
eyes = bpy.data.objects['Eyes']
brows = bpy.data.objects['Eyebrows']
# Every body has fingers (MODELS.md 2 and 9.2): the game closes them round what is held.
wanting = [f'{f}0{i}_{s}' for s in 'lr' for f in FINGERS for i in (1, 2, 3) if f'{f}0{i}_{s}' not in arm.data.bones]
if wanting:
    raise RuntimeError('the base body lacks finger bones: ' + ', '.join(wanting)
                       + '. The rig needs thumb, index, middle, ring and pinky, three joints each, on both hands '
                       '(<finger>_01_l to <finger>_03_r, docs/MODELS.md 2), with the skin of the fingers weighted to '
                       'them. Rename the bones of the source to these names, add them in Blender where there are none, '
                       'or take a base that has them.')
for o in base_meshes:
    if o not in (body, eyes, brows):
        bpy.data.objects.remove(o)


def tris(o):
    o.data.update()
    return sum(len(p.vertices) - 2 for p in o.data.polygons)


def bring(part):
    """Import a part's file and bind the meshes it names to the base armature; the rest of
    the file and the part's own armature go, and the faces of another material."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=part['file'])
    new = [o for o in bpy.data.objects if o not in before]
    wanted = part.get('objects')
    meshes = [o for o in new if o.type == 'MESH'
              and (not wanted or any(o.name.split('.')[0].endswith(w) for w in wanted))]
    for o in [o for o in new if o not in meshes]:
        bpy.data.objects.remove(o)
    for o in meshes:
        o.parent = arm
        o.matrix_parent_inverse = arm.matrix_world.inverted()
        for m in o.modifiers:
            if m.type == 'ARMATURE':
                m.object = arm
        keep = part.get('material')
        gone = [i for i, s in enumerate(o.material_slots)
                if (keep and not s.material.name.startswith(keep)) or (not keep and 'Regular' in s.material.name)]
        if gone:
            bm = bmesh.new()
            bm.from_mesh(o.data)
            bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in gone], context='FACES')
            bm.to_mesh(o.data)
            bm.free()
        widen = float(part.get('widen', 1.0))
        if widen != 1.0:
            # A size up: wider and deeper about the spine, no taller.
            inv = o.matrix_world.inverted()
            for v in o.data.vertices:
                w = o.matrix_world @ v.co
                v.co = inv @ Vector((w.x * widen, w.y * widen, w.z))
    meshes.sort(key=lambda o: o.name)
    return meshes


def decimate(o, ratio, group=None):
    if ratio >= 1.0:
        return
    bpy.context.view_layer.objects.active = o
    m = o.modifiers.new('dec', 'DECIMATE')
    m.ratio = max(ratio, 0.02)
    if group:
        m.vertex_group = group
        m.vertex_group_factor = 1.0
    bpy.ops.object.modifier_apply(modifier='dec')


def inflate(o, by):
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bm.normal_update()
    for v in bm.verts:
        v.co += v.normal * by
    bm.to_mesh(o.data)
    bm.free()


def clear(o, target, margin, group=''):
    """Push every vertex of `o` (of its `group`) that lies inside `target` (or nearer its
    surface than `margin`) out to the surface and `margin` beyond it; the rest stay."""
    if not target.data.polygons:
        return
    bpy.context.view_layer.objects.active = o
    mod = o.modifiers.new('clear', 'SHRINKWRAP')
    mod.target = target
    mod.wrap_method = 'NEAREST_SURFACEPOINT'
    mod.wrap_mode = 'ABOVE_SURFACE'
    mod.offset = margin
    mod.vertex_group = group
    bpy.ops.object.modifier_apply(modifier=mod.name)


def raise_waist(o, above, by):
    """Stretch a waistband up: every vertex above `above` (metres, world) goes up `by`."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    for v in bm.verts:
        if (o.matrix_world @ v.co).z > above:
            v.co += o.matrix_world.inverted().to_3x3() @ Vector((0.0, 0.0, by))
    bm.to_mesh(o.data)
    bm.free()


def head_weight(o):
    """Per vertex, how much of it the head bone moves."""
    g = o.vertex_groups.get('Head')
    if g is None:
        return [0.0] * len(o.data.vertices)
    return [next((x.weight for x in v.groups if x.group == g.index), 0.0) for v in o.data.vertices]


def scale_head(o, factor):
    """Scale what the head bone moves about the head's pivot, by its weight."""
    if factor == 1.0:
        return
    pivot = arm.matrix_world @ arm.data.bones['Head'].head_local
    inv = o.matrix_world.inverted()
    for v, w in zip(o.data.vertices, head_weight(o)):
        if w > 0.0:
            p = o.matrix_world @ v.co
            v.co = inv @ (pivot + (p - pivot) * (1.0 + (factor - 1.0) * w))


# -- what is brought in ---------------------------------------------------------------------
# (The order of the imports is the order Blender numbers what two files both name.)
hair = bring({'file': spec['hair']}) if spec.get('hair') else []
beard = bring({'file': spec['beard']}) if spec.get('beard') else []
clothes = []                       # (part, meshes)
for part in spec['clothes']:
    clothes.append((part, bring(part)))
worn = []                          # the markers that are parts of the packs
for m in spec.get('markers', []):
    if m['kind'] == 'part':
        worn.append((m, bring(m)))
cuts = {}                          # name -> [(part, meshes)]
for name, cut in spec['cuts'].items():
    cuts[name] = [(part, bring(part)) for part in cut.get('parts', [])]
cloth = [o for _, ms in clothes + worn for o in ms]


def finger_of(moved):
    """The finger (its name in FINGERS, its side) that moves a face or a vertex more than all
    else does; none for the rest of the body."""
    score = {}
    for n, w in moved:
        f = next((f for f in FINGERS if n.startswith(f)), None)
        k = (f, n[-1]) if f else None
        score[k] = score.get(k, 0.0) + w
    return max(score, key=score.get) if score else None


class Line:
    """The line of a finger: from its knuckle along its bones."""

    def __init__(self, a, b):
        self.a, self.d = a, (b - a).normalized()

    def along(self, p):
        return (p - self.a).dot(self.d)


def finger_lines():
    return {(f, s): Line(*(arm.matrix_world @ arm.data.bones[f'{f}{j}_{s}'].head_local for j in ('01', '03')))
            for f in FINGERS for s in 'lr'}


def middle(points, line, end):
    """The middle of a finger's cross section over the last 15 mm before `end`: of its box
    (the packs' vertices are thicker on one side)."""
    near = [p for p in points if end - 0.015 < line.along(p) < end + 0.002] or points
    return Vector([(min(p[i] for p in near) + max(p[i] for p in near)) / 2 for i in range(3)])


def hand_share(moved):
    """How much of what moves a vertex is a hand and its fingers."""
    return sum(w for n, w in moved if n.startswith('hand_') or n.startswith(FINGERS))


def glove_of_skin(o, ends):
    """The hand of the glove `o` made anew: the skin of the hand it is on, from the wrist to
    where the glove ends on each finger (`ends`), GLOVE out of the skin, with the leather of
    the pack's glove on it (each face's from the nearest of the old one's). So it has the
    hand's own shape, bends where the hand bends, and opens at no web between two fingers,
    whatever hand it is; what the pack cut goes. The sleeve or the cuff it is one with stays."""
    groups = {g.index: g.name for g in o.vertex_groups}
    share = [hand_share([(groups[g.group], g.weight) for g in v.groups]) for v in o.data.vertices]
    old = [p.index for p in o.data.polygons if max(share[v] for v in p.vertices) > 0.5]
    uv = o.data.uv_layers.active
    at = [o.matrix_world @ v.co for v in o.data.vertices]
    tree = BVHTree.FromPolygons(at, [tuple(o.data.polygons[i].vertices) for i in old])
    had = sum(len(o.data.polygons[i].vertices) - 2 for i in old)

    new = body.copy()
    new.data = body.data.copy()
    bpy.context.scene.collection.objects.link(new)
    new.data.materials.clear()
    new.data.materials.append(o.material_slots[o.data.polygons[old[0]].material_index].material)
    bm = bmesh.new()
    bm.from_mesh(new.data)
    names = {g.index: g.name for g in new.vertex_groups}
    dv = bm.verts.layers.deform.verify()
    moved = lambda f: [(names[g], w / len(f.verts)) for v in f.verts for g, w in v[dv].items()]
    arms = [f for f in bm.faces
            if sum(w for n, w in moved(f) if n.startswith(('lowerarm_', 'hand_')) or n.startswith(FINGERS)) > 0.5]
    bmesh.ops.delete(bm, geom=list(set(bm.faces) - set(arms)), context='FACES')
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-5)
    lines, inv = finger_lines(), new.matrix_world.inverted()
    # From the wrist: a straight cut across the forearm, a little up the sleeve.
    bone = lambda n: arm.matrix_world @ arm.data.bones[n].head_local
    wrists = {s: Line(bone(f'hand_{s}'), bone(f'hand_{s}') * 2.0 - bone(f'lowerarm_{s}')) for s in 'lr'}
    side = lambda p: 'l' if (p - wrists['l'].a).length < (p - wrists['r'].a).length else 'r'
    for wrist in wrists.values():
        bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=inv @ (wrist.a - wrist.d * CUFF),
                               plane_no=(inv.to_3x3() @ wrist.d).normalized())

    def past(p):
        p = new.matrix_world @ p
        return wrists[side(p)].along(p)

    bmesh.ops.delete(bm, geom=[f for f in bm.faces if past(f.calc_center_median()) < -CUFF], context='FACES')
    for finger, end in ends.items():
        line = lines[finger]
        faces = [f for f in bm.faces if finger_of(moved(f)) == finger]
        edges = {e for f in faces for e in f.edges}
        verts = {v for f in faces for v in f.verts}
        bmesh.ops.bisect_plane(bm, geom=list(verts) + list(edges) + faces, plane_co=inv @ (line.a + line.d * end),
                               plane_no=(inv.to_3x3() @ line.d).normalized())
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if finger_of(moved(f)) == finger
                                   and line.along(new.matrix_world @ f.calc_center_median()) > end], context='FACES')
    bm.normal_update()
    for v in bm.verts:
        deep = min(max(-past(v.co) / CUFF, 0.0), 1.0)
        v.co += v.normal * (GLOVE - (GLOVE + CUFF_SUNK) * deep)
    for f in bm.faces:
        f.material_index = 0
        f.smooth = True
    bm.to_mesh(new.data)
    bm.free()
    decimate(new, had / max(tris(new), 1))

    # The leather. Each corner's place on the old glove's nearest face, in the picture; a face
    # whose corners fall on two pieces of the picture has all of them from the one nearest its
    # middle.
    while new.data.uv_layers:
        new.data.uv_layers.remove(new.data.uv_layers[0])
    out = new.data.uv_layers.new(name=uv.name)

    def picture(face, p):
        poly = o.data.polygons[old[face]]
        a, b, c = (at[v] for v in poly.vertices[:3])
        ua, ub, uc = (uv.data[l].uv for l in poly.loop_indices[:3])
        n = (b - a).cross(c - a)
        if n.length_squared < 1e-14:
            return ua.copy()
        p = p - n * ((p - a).dot(n) / n.length_squared)
        k = (b - a).cross(p - a).dot(n) / n.length_squared
        j = (p - a).cross(c - a).dot(n) / n.length_squared
        j, k = min(max(j, 0.0), 1.0), min(max(k, 0.0), 1.0)
        return ua + (ub - ua) * j + (uc - ua) * k

    for poly in new.data.polygons:
        corners = [new.matrix_world @ new.data.vertices[v].co for v in poly.vertices]
        uvs = [picture(tree.find_nearest(p)[2], p) for p in corners]
        far = max((a - b).length for a in uvs for b in uvs)
        if far > 0.05:
            face = tree.find_nearest(sum(corners, Vector()) / len(corners))[2]
            uvs = [picture(face, p) for p in corners]
        for l, u in zip(poly.loop_indices, uvs):
            out.data[l].uv = u

    bm = bmesh.new()
    bm.from_mesh(o.data)
    bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[bm.faces[i] for i in old], context='FACES')
    bm.to_mesh(o.data)
    bm.free()
    print('GLOVE', o.name, had, 'triangles of the pack\'s,', tris(new), 'of the hand\'s own')
    bpy.ops.object.select_all(action='DESELECT')
    new.select_set(True)
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.join()


def follow_fingers(meshes):
    """A glove sits on the hand in it and bends as its fingers do. The packs' gloves are cut
    for another hand (the man's thumb stood 2 cm beside its glove's) and weighed to other
    joints: moved over by their weights and weighed by the nearest skin they were torn and
    folded at the web of the thumb. So such a glove is laid over the hand by how far each
    finger's middle is from its own at the glove's end, for the leather to be found by, and its
    hand is made of the hand's own skin (`glove_of_skin`). A glove that fits (the woman's, to
    3 mm) is left as it is."""
    names = {g.index: g.name for g in body.vertex_groups}
    skin = {}
    for v in body.data.vertices:
        moved = [(names[g.group], g.weight) for g in v.groups]
        finger = finger_of(moved)
        if finger:
            skin.setdefault(finger, []).append(body.matrix_world @ v.co)
    lines = finger_lines()
    for o in meshes:
        groups = {g.index: g.name for g in o.vertex_groups}
        inv = o.matrix_world.inverted()
        gloved = {}
        for v in o.data.vertices:
            finger = finger_of([(groups[g.group], g.weight) for g in v.groups])
            if finger in skin:
                gloved.setdefault(finger, []).append(v.index)
        if not gloved:
            continue
        apart = {}
        for finger, line in lines.items():
            if finger not in gloved:
                continue
            at = [o.matrix_world @ o.data.vertices[i].co for i in gloved[finger]]
            end = max(line.along(p) for p in at)
            by = middle(skin[finger], line, end) - middle(at, line, end)
            apart[finger] = by - line.d * by.dot(line.d)
        worst = max(by.length for by in apart.values())
        print('GLOVE', o.name, '%.1f mm beside the hand at most' % (worst * 1000))
        if worst < GLOVE_FITS:
            continue
        for finger, by in apart.items():
            for v in o.data.vertices:
                w = sum(g.weight for g in v.groups if finger_of([(groups[g.group], 1.0)]) == finger)
                if w > 0.0:
                    v.co = inv @ (o.matrix_world @ v.co + by * w)
        glove_of_skin(o, {f: max(lines[f].along(o.matrix_world @ o.data.vertices[i].co) for i in ids)
                          for f, ids in gloved.items()})


follow_fingers(cloth + [o for parts in cuts.values() for _, ms in parts for o in ms])
# A part worn under another ends inside it (`under`): the peasant's trousers are gathered
# at the knee and wider than the ranger's boot, and came through its shaft in notches.
for part, ms in clothes:
    over = [o for p, os in clothes if p['role'] == part.get('under') for o in os]
    if not over:
        continue
    top = max((o.matrix_world @ v.co).z for o in over for v in o.data.vertices) - TUCK
    for o in ms:
        bm = bmesh.new()
        bm.from_mesh(o.data)
        gone = [f for f in bm.faces if all((o.matrix_world @ v.co).z < top for v in f.verts)]
        bmesh.ops.delete(bm, geom=gone, context='FACES')
        bm.to_mesh(o.data)
        bm.free()
# The clothes are decimated before the skin is cut: what covers the skin is the cloth as it
# will be drawn, not the pack's finer one (skin came through the coarser sleeve in specks).
for part, ms in clothes + worn:
    for o in ms:
        decimate(o, part['ratio'])
# A marker of the armour's kind (a hood worn as part of the person) is pushed out as the
# armour's cut is.
for part, ms in worn:
    for o in ms:
        for by in part.get('inflate', []):
            inflate(o, by)


# -- the skin under the clothes -------------------------------------------------------------
def region_of(names):
    """Which part of the body a face is, by the bones that move its vertices most."""
    score = {}
    for n, w in names:
        if n == 'Head':
            k = 'head'
        elif n == 'neck_01':
            k = 'neck'
        elif n.startswith(('thigh', 'calf', 'foot', 'ball')):
            k = 'legs'
        elif n.startswith(('upperarm', 'lowerarm', 'hand')) or n.startswith(FINGERS):
            k = 'arms'
        else:
            k = 'torso'
        score[k] = score.get(k, 0.0) + w
    return max(score, key=score.get)


def decimate_fingers(keep):
    """The fingers are cut to `keep` of their triangles by themselves, before the rest of the
    skin gives way to the budget: they bend, and at what the budget leaves they were shards."""
    names = {g.index for g in body.vertex_groups if g.name == 'decimate_fingers'}
    held = {v.index for v in body.data.vertices if any(g.group in names and g.weight > 0.5 for g in v.groups)}
    had = sum(len(p.vertices) - 2 for p in body.data.polygons if all(v in held for v in p.vertices))
    decimate(body, 1.0 - had * (1.0 - keep) / tris(body), 'decimate_fingers')
    print('SKIN fingers', had, 'to', round(had * keep))


def cut_skin():
    """Delete the skin the clothes cover; name what is left for the atlas.
    The head stays and the legs go. A face of an arm stays where it is bare. A face of the
    neck or the torso stays where it is bare and joined to the head by bare skin (a
    neckline; not a shoulder blade seen through an armhole). Round every opening a ring of
    covered faces stays, unless the cloth is under them (the base's muscles stood proud of
    the outfit: that skin goes)."""
    deps = bpy.context.evaluated_depsgraph_get()
    trees = [(BVHTree.FromObject(o, deps), o.matrix_world.inverted()) for o in cloth]
    names = {g.index: g.name for g in body.vertex_groups}
    bm = bmesh.new()
    bm.from_mesh(body.data)
    bm.verts.ensure_lookup_table()
    bm.faces.ensure_lookup_table()
    bm.normal_update()
    dv = bm.verts.layers.deform.verify()
    world = body.matrix_world

    # The line of each finger, and how far along it a glove goes.
    lines = finger_lines()

    def along(finger, p):
        return lines[finger].along(p)

    def reach_of(objects):
        out = {}
        for o in objects:
            groups = {g.index: g.name for g in o.vertex_groups}
            for v in o.data.vertices:
                finger = finger_of([(groups[g.group], g.weight) for g in v.groups])
                if finger:
                    out[finger] = max(out.get(finger, -1.0), along(finger, o.matrix_world @ v.co))
        return out

    gloved = {f'hand_{s}' for _, s in reach_of(cloth)}
    ends = reach_of([body])
    # (A whole glove, to within a fingertip, leaves nothing bare.)
    stubs = {k: math.inf if end > ends[k] - 0.02 else end for k, end in reach_of(cloth).items()}

    def hit(c, n, reach):
        for tree, m in trees:
            if tree.ray_cast(m @ c, (m.to_3x3() @ n).normalized(), reach)[0] is not None:
                return True
        return False

    region, covered, proud, fingers, tips = {}, set(), set(), {}, set()
    for f in bm.faces:
        moved = [(names[g], w) for v in f.verts for g, w in v[dv].items()]
        region[f.index] = region_of(moved)
        finger = finger_of(moved)
        if finger:
            fingers[f.index] = finger
            if all('_03_' in n or '_leaf_' in n for n, w in moved if w > 0.0):
                tips.add(f.index)
        if region[f.index] in ('head', 'legs'):
            continue
        c = world @ f.calc_center_median()
        n = (world.to_3x3() @ f.normal).normalized()
        if finger:
            # (Not by rays, which find the next finger's cloth: a finger is bare from a little
            # inside the end of its own glove on, all of it where no glove has any of it.)
            if along(finger, c) < stubs.get(finger, -1.0) - STUB:
                proud.add(f.index)
        elif region[f.index] == 'arms' and max(moved, key=lambda m: m[1])[0] in gloved:
            proud.add(f.index)          # (a palm in its glove: not a speck of it between two folds)
        elif hit(c, -n, UNDER):
            proud.add(f.index)
        elif hit(c + n * 0.001, n, COVER):
            covered.add(f.index)
    bare = {f.index for f in bm.faces if region[f.index] in ('neck', 'torso', 'arms')
            and f.index not in covered and f.index not in proud}
    # A speck of bare skin is no opening: a patch smaller than SPECK (a ray slipped between
    # two folds) goes with the skin round it. But a finger out of a cut-off glove is a small
    # patch of its own, and stays (the ranger's gloves had stumps until 2026-12-27).
    seen = set()
    for start in list(bare):
        if start in seen:
            continue
        patch, edge = {start}, [start]
        while edge:
            f = bm.faces[edge.pop()]
            for v in f.verts:
                for g in v.link_faces:
                    if g.index in bare and g.index not in patch:
                        patch.add(g.index)
                        edge.append(g.index)
        seen |= patch
        if sum(bm.faces[i].calc_area() for i in patch) < SPECK:
            bare -= {i for i in patch if i not in fingers} if patch & tips else patch
    # The neck and the torso: bare skin joined to the head by bare skin.
    reached = {f.index for f in bm.faces if region[f.index] == 'head'}
    edge = list(reached)
    while edge:
        f = bm.faces[edge.pop()]
        for v in f.verts:
            for g in v.link_faces:
                if g.index not in reached and g.index in bare and region[g.index] in ('neck', 'torso'):
                    reached.add(g.index)
                    edge.append(g.index)
    keep = reached | {i for i in bare if region[i] == 'arms'}
    ring = {f.index for f in bm.faces if f.index in covered
            and any(g.index in keep and region[g.index] != 'head' for v in f.verts for g in v.link_faces)}
    keep |= ring
    # The ring lies under the cloth, and stays there: a vertex of it that no bare face
    # shares sinks SUNK into the body (at a wrist the base's forearm is thicker than the
    # bracer cut for a slighter one, and the ring's torn edge stood out of it).
    shown = {v.index for f in bm.faces if f.index in keep and f.index not in ring for v in f.verts}
    for v in {v for i in ring for v in bm.faces[i].verts}:
        if v.index not in shown:
            v.co -= v.normal * SUNK
    # And a finger is thinner inside its glove.
    for v in {v for i in fingers if i in keep for v in bm.faces[i].verts}:
        finger = finger_of([(names[g], w) for g, w in v[dv].items()])
        w = world @ v.co
        deep = (stubs[finger] - along(finger, w)) / STUB if finger in stubs else 0.0
        if deep > 0.0:
            on = lines[finger].a + lines[finger].d * along(finger, w)
            v.co = world.inverted() @ (on + (w - on) * (1.0 + (STUB_THIN - 1.0) * min(deep * 4.0, 1.0)))
    gone = [f for f in bm.faces if f.index not in keep]
    bmesh.ops.delete(bm, geom=gone, context='FACES')
    loose = [v for v in bm.verts if not v.link_faces]
    bmesh.ops.delete(bm, geom=loose, context='VERTS')
    bm.verts.index_update()
    bm.faces.index_update()
    # The face: the UV island of the head that looks forward most (the pack's texture has
    # the face in an island of its own, the scalp, the ears and the neck in others).
    uv = bm.loops.layers.uv.verify()
    bm.faces.ensure_lookup_table()
    head_faces = [f for f in bm.faces
                  if region_of([(names[g], w) for v in f.verts for g, w in v[dv].items()]) in ('head', 'neck')]
    parent = {}

    def find(a):
        while parent.setdefault(a, a) != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    for f in head_faces:
        keys = [(l.vert.index, round(l[uv].uv.x, 5), round(l[uv].uv.y, 5)) for l in f.loops]
        for k in keys[1:]:
            parent[find(k)] = find(keys[0])
    forward = {}
    for f in head_faces:
        root = find((f.loops[0].vert.index, round(f.loops[0][uv].uv.x, 5), round(f.loops[0][uv].uv.y, 5)))
        n = body.matrix_world.to_3x3() @ f.normal
        forward[root] = forward.get(root, 0.0) + max(0.0, -n.y) * f.calc_area()
    face_island = max(forward, key=forward.get)
    skin = body.data.materials[0]
    mats = {}
    for key in SKINS:
        mats[key] = skin.copy()
        mats[key].name = key
    # The scalp: what of the head, out of the face, lies under the hair. The atlas paints
    # it in the hair's colour, so that what shows between two locks is hair's shadow and
    # not a pale skull.
    locks = [(BVHTree.FromObject(o, deps), o.matrix_world.inverted()) for o in hair]

    def under_hair(f):
        c = world @ f.calc_center_median()
        n = (world.to_3x3() @ f.normal).normalized()
        return any(tree.ray_cast(m @ (c + n * 0.001), (m.to_3x3() @ n).normalized(), 0.06)[0] is not None
                   for tree, m in locks)

    slot = {}
    head_set = set(head_faces)
    for f in bm.faces:
        if f in head_set:
            root = find((f.loops[0].vert.index, round(f.loops[0][uv].uv.x, 5), round(f.loops[0][uv].uv.y, 5)))
            slot[f.index] = 0 if root == face_island else 3 if under_hair(f) else 1
        else:
            slot[f.index] = 2
    for f in bm.faces:
        f.material_index = slot[f.index]
    body.data.materials.clear()
    for key in SKINS:
        body.data.materials.append(mats[key])
    # A finger is one skin again where the file split it along its texture's seam, or the seam
    # opens as it is decimated.
    held = [v for v in bm.verts if sum(w for g, w in v[dv].items() if names[g].startswith(FINGERS)) > 0.5]
    bmesh.ops.remove_doubles(bm, verts=held, dist=1e-5)
    bm.to_mesh(body.data)
    bm.free()
    # The decimation's groups: the fingers for themselves, the face spared.
    g, held = body.vertex_groups.new(name='decimate'), body.vertex_groups.new(name='decimate_fingers')
    face_verts = {v for p in body.data.polygons if p.material_index == 0 for v in p.vertices}
    of_finger = {g.index for g in body.vertex_groups if g.name.startswith(FINGERS)}
    for v in body.data.vertices:
        finger = sum(x.weight for x in v.groups if x.group in of_finger) > 0.5
        held.add([v.index], 1.0 if finger else 0.0, 'REPLACE')
        g.add([v.index], 0.0 if finger else FACE_SPARED if v.index in face_verts else 1.0, 'REPLACE')
    print('SKIN kept', tris(body), 'of which face', sum(len(p.vertices) - 2 for p in body.data.polygons if p.material_index == 0),
          'arms and neckline', sum(len(p.vertices) - 2 for p in body.data.polygons if p.material_index == 2))


# -- a habit, before the skin is cut --------------------------------------------------------
def hull2(points):
    """The convex hull of 2D points, counter-clockwise (monotone chain)."""
    pts = sorted(set(points))
    if len(pts) < 3:
        return pts

    def turn(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for p in pts:
        while len(lower) >= 2 and turn(lower[-2], lower[-1], p) <= 0:
            lower.pop()
        lower.append(p)
    for p in reversed(pts):
        while len(upper) >= 2 and turn(upper[-2], upper[-1], p) <= 0:
            upper.pop()
        upper.append(p)
    return lower[:-1] + upper[:-1]


def reach(hull, c, a):
    """How far from `c` (inside the convex polygon `hull`) the ray at the angle `a` leaves it."""
    dx, dy = math.cos(a), math.sin(a)
    best = 0.0
    for i in range(len(hull)):
        (ax, ay), (bx, by) = hull[i], hull[(i + 1) % len(hull)]
        ex, ey = bx - ax, by - ay
        den = dx * ey - dy * ex
        if abs(den) < 1e-12:
            continue
        t = ((ax - c[0]) * ey - (ay - c[1]) * ex) / den
        s = ((ax - c[0]) * dy - (ay - c[1]) * dx) / den
        if t > 0.0 and -1e-9 <= s <= 1.0 + 1e-9:
            best = max(best, t)
    return best


def smooth(a, b, x):
    """0 at `a`, 1 at `b`, smooth between (either way round)."""
    k = min(max((x - a) / (b - a), 0.0), 1.0)
    return k * k * (3.0 - 2.0 * k)


def habit_mesh(c, name='Habit'):
    """A habit of ours (2026-12-30, TB-215: the monastery's people), where a cape marker says
    `habit = true`: one closed cloth from the base of the neck to its hem, made before the skin
    is cut and counted as clothes, so the skin under it goes and nothing of a shirt, trousers or
    skin is left to come through it (a person's legs go whole: under a habit there is nothing
    but the shoes). The gown: rings of `N` corners round the body, each `margin` out of the
    convex outline of the body and its clothes at its height (the arms left out at the
    shoulders); from the armpits down never narrower than the ring above (it hangs; with a
    `belt`, drawn in to the body at the waist and hanging from the hips), below the hips
    flaring by `flare` to the hem at `bottom` (a share of the way from the neck to the ankle: 1
    the ankle, more towards the ground). Above the hips it is weighted to the spine
    and the pelvis by height; below them to each side's thigh and shin by height, the two sides
    blended across the middle, and less and less to the pelvis, so that it walks with the legs.
    Sleeves (`sleeves`, a share of the way from the shoulder to the wrist) widen to `cuff`
    metres at their mouths, weighted to the upper arm and the forearm; a cowl (`cowl`), the
    hood lying down, rolls round the neck and lies down the back; an apron (`apron`) hangs
    round the front from the waist, in the hem's band. A hood worn with it is laid over it
    (below the neck). Lined where its inside is
    seen (below the knees, the sleeves' mouths, the cowl). One material (MI_Cape): the swatch's
    hem at the gown's hem and the sleeves' cuffs."""
    B = {n: (arm.matrix_world @ arm.data.bones[n].head_local).copy()
         for n in ['pelvis', 'spine_01', 'spine_02', 'neck_01', 'thigh_l', 'thigh_r', 'calf_l', 'calf_r',
                   'foot_l', 'foot_r', 'upperarm_l', 'upperarm_r', 'lowerarm_l', 'lowerarm_r', 'hand_l', 'hand_r']}
    N, rows = int(c.get('corners', 20)), int(c.get('rows', 18))
    margin, skirt_margin = float(c.get('margin', 0.025)), float(c.get('skirt_margin', 0.04))
    top = B['neck_01'].z
    ankle = (B['foot_l'].z + B['foot_r'].z) / 2.0
    hem = top + (ankle - top) * float(c.get('bottom', 1.0))
    hip = (B['thigh_l'].z + B['thigh_r'].z) / 2.0
    knee = (B['calf_l'].z + B['calf_r'].z) / 2.0
    # A skirt long at the sides (`side_bottom`, 2026-12-30, TB-238: the prior's habit hitched up
    # front and back for work, its two sides hanging to the ankle): below the hips each corner of
    # a ring comes down by its share of the way from the hem to the sides' hem, all of it at the
    # sides, nothing in the middle of the front and of the back. An outline of his own: a gap
    # from the knees down between two long panels (a knee-length tunic over two legs was the
    # veteran's and the striker's; long at the back only, the back filled the gap seen from the
    # front and he read as a monk in a robe).
    side_hem = top + (ankle - top) * float(c['side_bottom']) if c.get('side_bottom') else None

    def drop(z, a):
        """Where a corner of the ring at the height `z` (the middle's) and the angle `a` lies."""
        if side_hem is None or z >= hip:
            return z
        t = (hip - z) / (hip - hem)
        return z - t * (hem - side_hem) * smooth(0.35, 0.85, abs(math.cos(a)))
    shoulder_x = (abs(B['upperarm_l'].x) + abs(B['upperarm_r'].x)) / 2.0
    armpit = (B['upperarm_l'].z + B['upperarm_r'].z) / 2.0 - 0.10
    flare = float(c.get('flare', 1.25))
    xl, xr = B['thigh_l'].x, B['thigh_r'].x
    # (Fitted to the body and its clothes but a hood: a hood lies on the habit, pushed out
    # over it after; wrapped in the habit's neck it read as long dark hair.)
    over = {id(o) for part, ms in worn if part.get('on_head') for o in ms}
    pts = [o.matrix_world @ v.co for o in [body] + cloth if id(o) not in over for v in o.data.vertices]

    def gown_weights(x, z):
        ch, s, pv = B['spine_02'].z, B['spine_01'].z, B['pelvis'].z
        if z >= ch:
            return {'spine_02': 1.0}
        if z >= s:
            k = (z - s) / (ch - s)
            return {'spine_02': k, 'spine_01': 1.0 - k}
        if z >= pv:
            k = (z - pv) / (s - pv)
            return {'spine_01': k, 'pelvis': 1.0 - k}
        legs = 0.95 * smooth(hip + 0.02, hip - 0.16, z)
        left = smooth(0.2, 0.8, (x - xr) / (xl - xr))
        shin = smooth(knee + 0.10, knee - 0.10, z)
        w = {'pelvis': 1.0 - legs}
        for side, share in (('l', left), ('r', 1.0 - left)):
            if share * legs > 0.0:
                w[f'thigh_{side}'] = legs * share * (1.0 - shin)
                w[f'calf_{side}'] = legs * share * shin
        return {k: v for k, v in w.items() if v > 1e-4}

    verts, uvs, weights, faces, lined = [], [], [], [], []

    def quad(a, b, cc, d, centre_of, line=False):
        """A face a b cc d, wound so that its normal points away from `centre_of(face middle)`;
        `line` adds the lining."""
        p = [Vector(verts[i]) for i in (a, b, cc, d)]
        n = (p[1] - p[0]).cross(p[2] - p[0])
        mid = sum(p, Vector()) / 4.0
        f = (a, b, cc, d) if n.dot(mid - centre_of(mid)) >= 0.0 else (d, cc, b, a)
        faces.append(f)
        if line:
            lined.append((f, centre_of))

    # The gown.
    # A ring on the neck, two close ones down the slope of the shoulders, then even to the hem.
    neck = B['neck_01'].z
    # (`collar`, 2026-12-30, TB-238: how far up the neck its top stands; brother Toma's comes up to
    # his hood: under the hood the neck's skin is cut, and at 3 cm a band of sky showed round his
    # throat between the two.)
    zs = [neck + float(c.get('collar', 0.03)), neck - 0.01, neck - 0.05]
    zs += [zs[-1] + (hem - zs[-1]) * r / (rows - 3) for r in range(1, rows - 2)]
    # A belt (`belt`): two rings 5 cm apart at the waist in the hem's colour, the gown drawn in to
    # the body there and hanging again from the hips below it (without, it hangs from the chest
    # as a barrel, and a bare forearm hung into it).
    belt = B['spine_01'].z if c.get('belt') else None
    if belt is not None:
        zs = sorted(zs + [belt + 0.025, belt - 0.025], reverse=True)
        rows = len(zs)
    angles = [math.pi / 2.0 + 2.0 * math.pi * k / N for k in range(N)]
    radii, centres, hang = [], [], None
    # Round the body the swatch's two edges meet at the seam down the back: kept off them, or
    # the atlas's neighbour bleeds in as a light line (seen down Toma's black back).
    U = lambda u: 0.04 + 0.92 * u

    def wide(z):
        """How far out from the middle a point counts at the height `z`: the neck alone on the
        neck, the shoulders short of their joints down to the armpits (the sleeves cover the
        joints: a gown out to them stood up in corners), the body without the arms (out in the
        T-pose at the shoulders' height) down to the hips, everything below."""
        return (0.10 if z >= neck - 0.005 else shoulder_x * 0.85 if z >= armpit
                else shoulder_x * 1.25 if z >= hip else 9.0)
    for z in zs:
        band = [p for p in pts if abs(p.z - z) < (0.02 if z >= armpit else 0.035) and abs(p.x) < wide(z)]
        flat = [(p.x, p.y) for p in band]
        cx = (min(q[0] for q in flat) + max(q[0] for q in flat)) / 2.0 if flat else 0.0
        cy = (min(q[1] for q in flat) + max(q[1] for q in flat)) / 2.0 if flat else B['pelvis'].y
        if centres and z < hip:
            cx, cy = centres[-1]            # the skirt hangs about the hips' middle
        h = hull2(flat)
        m = margin if z >= hip else skirt_margin
        fit = [(reach(h, (cx, cy), a) if len(h) >= 3 else 0.12) + m for a in angles]
        if z < armpit and belt is not None and z >= belt - 0.03:
            hang = None                     # to the belt, the body's own shape
        elif z < armpit:
            hang = fit if hang is None else [max(f, g) for f, g in zip(fit, hang)]
            fit = hang
        if z < hip:
            u = (hip - z) / (hip - hem)
            fit = [r * (1.0 + (flare - 1.0) * u ** 1.3) for r in fit]
        radii.append(fit)
        centres.append((cx, cy))
    base = len(verts)
    for r, z in enumerate(zs):
        cx, cy = centres[r]
        for k in range(N + 1):
            a = angles[k % N]
            x, y = cx + radii[r][k % N] * math.cos(a), cy + radii[r][k % N] * math.sin(a)
            verts.append((x, y, drop(z, a)))
            # (Its top kept off the swatch's top edge, as the seam is, TB-238: the atlas's neighbour
            # bleeds in at 1.0.)
            uvs.append((U(k / N), 0.04 if belt is not None and abs(z - belt) < 0.03 else 0.96 * (1.0 - r / (rows - 1))))
            weights.append(gown_weights(x, drop(z, a)))
    for r in range(rows - 1):
        axis = lambda p, r=r: Vector((centres[r][0], centres[r][1], p.z))
        for k in range(N):
            a = base + r * (N + 1) + k
            # (Long sides are seen from inside between the legs: lined from the hips.)
            quad(a, a + N + 1, a + N + 2, a + 1, axis, line=zs[r + 1] < (hip if side_hem is not None else knee))

    def gown_at(z, a):
        """The gown's radius and centre at the height `z` and the angle `a` (by its rings)."""
        k = min(range(N), key=lambda i: abs(math.remainder(angles[i] - a, 2.0 * math.pi)))
        for r in range(rows - 1):
            if zs[r] >= z >= zs[r + 1]:
                t = (zs[r] - z) / (zs[r] - zs[r + 1])
                return (radii[r][k] * (1 - t) + radii[r + 1][k] * t,
                        (centres[r][0] * (1 - t) + centres[r + 1][0] * t, centres[r][1] * (1 - t) + centres[r + 1][1] * t))
        return radii[0][k], centres[0]

    # The sleeves.
    share = float(c.get('sleeves', 0.0))
    for s in ('l', 'r') if share > 0.0 else ():
        d = (B[f'hand_{s}'] - B[f'upperarm_{s}']).normalized()
        # From inside the shoulder, narrow: its open end stays under the gown as the arm hangs.
        s0, s1 = B[f'upperarm_{s}'] - d * 0.04, B[f'hand_{s}']
        e1 = (Vector((0.0, 0.0, 1.0)) - d * d.z).normalized()
        e2 = d.cross(e1)
        length = (s1 - s0).length * share
        elbow = (B[f'lowerarm_{s}'] - s0).dot(d)
        srows, cuff = 8, float(c.get('cuff', 0.08))
        start = len(verts)
        ring = []
        for j in range(srows):
            t = j / (srows - 1)
            along = length * t
            # The arm's own thickness: what lies within 9 cm of its line, and not at the joint,
            # where the chest's points are as near.
            near = [(p - s0 - d * (p - s0).dot(d)).length for p in pts
                    if abs((p - s0).dot(d) - max(along, 0.06)) < 0.03 and (p - s0 - d * (p - s0).dot(d)).length < 0.09]
            fit = (max(near) if near else 0.05) + margin
            ring.append(max(fit, fit + (cuff - fit) * t ** 1.5) if j else fit * 0.6)
        for j in range(srows):
            t = j / (srows - 1)
            centre = s0 + d * length * t
            # (All of it the arm's: a first ring half the chest's folded up into a point over
            # the shoulder as the arm came down.)
            w = {f'upperarm_{s}': 1.0 - smooth(elbow - 0.05, elbow + 0.05, length * t),
                 f'lowerarm_{s}': smooth(elbow - 0.05, elbow + 0.05, length * t)}
            w = {k: v for k, v in w.items() if v > 1e-4}
            for k in range(N // 2 + 1):
                a = 2.0 * math.pi * k / (N // 2)
                p = centre + (e1 * math.cos(a) + e2 * math.sin(a)) * ring[j]
                verts.append(tuple(p))
                # (Off the swatch's top edge too: at 1.0 its first ring was a light point on each
                # shoulder's top, TB-238.)
                uvs.append((U(k / (N // 2)), 0.96 - 0.84 * t if j < srows - 1 else 0.0))
                weights.append(w)
        cols = N // 2 + 1
        for j in range(srows - 1):
            axis = lambda p, s0=s0, d=d: s0 + d * (p - s0).dot(d)
            for k in range(N // 2):
                a = start + j * cols + k
                quad(a, a + cols, a + cols + 1, a + 1, axis, line=j >= srows - 3)

    # The cowl: the hood lying down, a roll round the neck and down the back.
    if c.get('cowl'):
        crows, start = 5, len(verts)
        for j in range(crows):
            t = j / (crows - 1)
            for k in range(N + 1):
                a = angles[k % N]
                depth = 0.10 + 0.26 * max(0.0, math.sin(a)) ** 2      # deepest down the back (+Y)
                z = top + 0.03 - depth * t
                r, (cx, cy) = gown_at(z, a)
                r += 0.025 + 0.042 * math.sin(math.pi * min(t * 1.3, 1.0))
                x, y = cx + r * math.cos(a), cy + r * math.sin(a)
                verts.append((x, y, z))
                # Its edge in the hem's band, so that the hood lying down is seen on the habit.
                uvs.append((U(k / N), 0.95 - 0.7 * t if j < crows - 1 else 0.06))
                weights.append(gown_weights(x, z))
        for j in range(crows - 1):
            for k in range(N):
                a = start + j * (N + 1) + k
                axis = lambda p: Vector((centres[0][0], centres[0][1], p.z))
                quad(a, a + N + 1, a + N + 2, a + 1, axis, line=True)

    # An apron (`apron`, a share of the shoulders across): a panel down the front from the waist
    # to just above the hem, 1.5 cm out of the gown and weighted as the gown is there, in the
    # swatch's darker hem band (the prior's, a mason's).
    width = float(c.get('apron', 0.0))
    if width > 0.0:
        half, arows, start = shoulder_x * width, 7, len(verts)
        waist, foot = B['spine_01'].z, hem + 0.03     # (to a hand under the hem it stood out
                                                      # from the side as a blade)
        cols = 7
        prev = [None] * cols

        def front(z, dx):
            """How far forward the gown's front is at the height `z`, `dx` across from its middle
            (between its corners there)."""
            r0, (cx, cy) = gown_at(z, 1.5 * math.pi)
            pts2 = sorted((gown_at(z, a)[0] * math.cos(a), gown_at(z, a)[0] * math.sin(a))
                          for a in angles if math.sin(a) < -0.05)
            for (x0, y0), (x1, y1) in zip(pts2, pts2[1:]):
                if x0 <= dx <= x1:
                    return cx, cy + y0 + (y1 - y0) * (dx - x0) / max(x1 - x0, 1e-6)
            return cx, cy - r0
        for j in range(arows):
            z = waist + (foot - waist) * j / (arows - 1)
            for k in range(cols):
                x = -half + 2.0 * half * k / (cols - 1)
                cx, y = front(z, x)
                y -= 0.015                                    # round the gown, not a board on it
                if prev[k] is not None and y > prev[k]:
                    y = prev[k]                               # it hangs
                prev[k] = y
                verts.append((cx + x, y, z))
                uvs.append((k / (cols - 1), 0.09 - 0.07 * j / (arows - 1)))
                weights.append(gown_weights(cx + x, z))
        for j in range(arows - 1):
            for k in range(cols - 1):
                a = start + j * cols + k
                quad(a, a + cols, a + cols + 1, a + 1, lambda p: Vector((p.x, p.y + 1.0, p.z)))

    # The lining: the inner side as faces of their own, 3 mm in, wound the other way.
    for f, centre_of in lined:
        ids = []
        for i in f:
            p = Vector(verts[i])
            inward = (centre_of(p) - p)
            inward = inward.normalized() if inward.length > 1e-6 else Vector()
            verts.append(tuple(p + inward * 0.003))
            uvs.append(uvs[i])
            weights.append(weights[i])
            ids.append(len(verts) - 1)
        faces.append(tuple(reversed(ids)))
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    layer = me.uv_layers.new(name='UVMap')
    for poly in me.polygons:
        poly.use_smooth = True
        for li in poly.loop_indices:
            layer.data[li].uv = uvs[me.loops[li].vertex_index]
    mat = bpy.data.materials.get('MI_Cape') or bpy.data.materials.new('MI_Cape')
    mat.use_backface_culling = False
    me.materials.append(mat)
    ob = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(ob)
    ob.parent = arm
    ob.matrix_parent_inverse = arm.matrix_world.inverted()
    ob.modifiers.new('Armature', 'ARMATURE').object = arm
    groups = {}
    for i, w in enumerate(weights):
        for n, x in w.items():
            if n not in groups:
                groups[n] = ob.vertex_groups.new(name=n)
            groups[n].add([i], x, 'REPLACE')
    print('HABIT', name, len(faces), 'faces, hem at %.2f m, the hips at %.2f, the knees at %.2f' % (hem, hip, knee))
    return ob


habits = [habit_mesh(m) for m in spec.get('markers', []) if m['kind'] == 'cape' and m.get('habit')]
for h in habits:
    # A hood worn with a habit lies over it: what of it below the neck and inside the habit goes
    # out over it (the whole hood pushed to the habit's open neck went into it).
    below = (arm.matrix_world @ arm.data.bones['neck_01'].head_local).z - 0.02
    for part, ms in worn:
        if part.get('on_head'):
            for o in ms:
                g = o.vertex_groups.new(name='over_habit')
                for v in o.data.vertices:
                    g.add([v.index], 1.0 if (o.matrix_world @ v.co).z < below else 0.0, 'REPLACE')
                clear(o, h, 0.008, 'over_habit')
                o.vertex_groups.remove(g)
cloth += habits

cut_skin()

# -- the head's size ------------------------------------------------------------------------
for o in [body, eyes, brows] + hair + beard:
    scale_head(o, HEAD)
for part, ms in worn:
    if part.get('on_head'):
        for o in ms:
            scale_head(o, HEAD)
for name, parts in cuts.items():
    for part, ms in parts:
        if part.get('on_head'):
            for o in ms:
                scale_head(o, HEAD)


# -- the markers that are made --------------------------------------------------------------
def cape_mesh(c, name='Cape'):
    """A cape of ours (EQUIPMENT.md 5.3): a grid of cloth hung from the shoulder line down
    the back to `bottom` (a share of the way from the neck to the knee), each row as far out
    as the body's back is at that height and 2.5 cm more, never nearer than the row above
    (it hangs), its edges brought forward round the sides most at the shoulders (`wrap`);
    skinned by height to the chest, the spine and the hips. Two-sided, one material
    (MI_Cape, a swatch in the atlas), UVs across and down."""
    bone = {n: (arm.matrix_world @ arm.data.bones[n].head_local).copy()
            for n in ['pelvis', 'spine_01', 'spine_02', 'neck_01', 'upperarm_l', 'calf_l']}
    top = bone['neck_01'].z - 0.03
    knee = bone['calf_l'].z + 0.02
    bottom = top + (knee - top) * float(c.get('bottom', 1.0))
    half_top = abs(bone['upperarm_l'].x) * float(c.get('width', 0.80))
    half_bottom = half_top * float(c.get('flare', 1.35))
    wrap_by = float(c.get('wrap', 0.07))
    cols, rows = 9, int(c.get('rows', 13))
    pts = [o.matrix_world @ v.co for o in [body] + cloth for v in o.data.vertices]

    def weights_at(z):
        ch, s, h = bone['spine_02'].z, bone['spine_01'].z, bone['pelvis'].z
        if z >= ch:
            return {'spine_02': 1.0}
        if z >= s:
            k = (z - s) / (ch - s)
            return {'spine_02': k, 'spine_01': 1.0 - k}
        if z >= h:
            k = (z - h) / (s - h)
            return {'spine_01': k, 'pelvis': 1.0 - k}
        return {'pelvis': 1.0}

    verts, uvs, weights = [], [], []
    prev = None
    for r in range(rows):
        t = r / (rows - 1)
        z = top + (bottom - top) * t
        half = half_top + (half_bottom - half_top) * t
        band = [p.y for p in pts if abs(p.z - z) < 0.06 and abs(p.x) < half]
        y = (max(band) if band else (prev if prev is not None else bone['spine_02'].y)) + 0.025
        if prev is not None and y < prev:
            y = prev
        prev = y
        for col in range(cols):
            u = col / (cols - 1)
            wrap = (abs(u - 0.5) * 2.0) ** 2 * (wrap_by * (1.0 - t) + 0.015)
            verts.append(((u - 0.5) * 2.0 * half, y - wrap, z))
            uvs.append((u, 1.0 - t))
            weights.append(weights_at(z))
    faces = []
    for r in range(rows - 1):
        for col in range(cols - 1):
            a = r * cols + col
            faces.append((a, a + 1, a + cols + 1, a + cols))   # the normal out of the back (+Y)
    if c.get('lined'):
        # A lining (2026-12-30, TB-215: the monastery's habits), only where a marker asks for
        # it: the cloth's inner side as faces of its own, wound the other way, 3 mm nearer the
        # body. A person is drawn one-sided, so without it a cape is not seen from the front,
        # and a habit to the heels leaves the gap between the legs open in its outline.
        n, outer = len(verts), list(faces)
        verts += [(x, y - 0.003, z) for x, y, z in verts[:n]]
        uvs += uvs[:n]
        weights += weights[:n]
        faces += [tuple(n + i for i in reversed(f)) for f in outer]
    front = float(c.get('front', 0.0))
    if front > 0.0:
        # A scapular (2026-12-30, TB-215), only where a marker asks for it: a panel of the same
        # cloth down the front, `front` of the shoulders across, from the neck line to the
        # cape's bottom, on the body down to the hips (each row 1.5 cm in front of the body
        # at its height) and hanging below them (never farther back than the row above), its
        # faces out of the front (-Y), lined as the back is.
        half_f = abs(bone['upperarm_l'].x) * front
        base, prev = len(verts), None
        for r in range(rows):
            t = r / (rows - 1)
            z = top + (bottom - top) * t
            band = [p.y for p in pts if abs(p.z - z) < 0.04 and abs(p.x) < half_f]
            y = (min(band) if band else (prev if prev is not None else bone['spine_02'].y)) - 0.015
            if prev is not None and z < bone['pelvis'].z and y > prev:
                y = prev
            prev = y
            for col in range(cols):
                u = col / (cols - 1)
                verts.append(((u - 0.5) * 2.0 * half_f, y, z))
                uvs.append((u, 1.0 - t))
                weights.append(weights_at(z))
        panel = []
        for r in range(rows - 1):
            for col in range(cols - 1):
                a = base + r * cols + col
                panel.append((a + cols, a + cols + 1, a + 1, a))   # the normal out of the front (-Y)
        faces += panel
        if c.get('lined'):
            n = len(verts)
            verts += [(x, y + 0.003, z) for x, y, z in verts[base:n]]
            uvs += uvs[base:n]
            weights += weights[base:n]
            faces += [tuple(i - base + n for i in reversed(f)) for f in panel]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    layer = me.uv_layers.new(name='UVMap')
    for poly in me.polygons:
        for li in poly.loop_indices:
            layer.data[li].uv = uvs[me.loops[li].vertex_index]
    mat = bpy.data.materials.get('MI_Cape') or bpy.data.materials.new('MI_Cape')
    mat.use_backface_culling = False
    me.materials.append(mat)
    ob = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(ob)
    ob.parent = arm
    ob.matrix_parent_inverse = arm.matrix_world.inverted()
    ob.modifiers.new('Armature', 'ARMATURE').object = arm
    for n in ['spine_02', 'spine_01', 'pelvis']:
        g = ob.vertex_groups.new(name=n)
        for i, w in enumerate(weights):
            if n in w:
                g.add([i], w[n], 'REPLACE')
    return ob


def rigid(m):
    """A thing bound whole to one bone: scaled, turned (degrees, Blender's axes) and put
    with its origin at `at` (metres, the base body's space)."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=m['file'])
    new = [o for o in bpy.data.objects if o not in before]
    objs = [o for o in new if o.type == 'MESH']
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active
    o.parent = None
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    for other in [x for x in new if x is not o]:
        bpy.data.objects.remove(other)
    turn = Euler([a * 3.141592653589793 / 180.0 for a in m.get('turn', [0, 0, 0])], 'XYZ').to_matrix().to_4x4()
    o.data.transform(Matrix.Translation(Vector(m['at'])) @ turn @ Matrix.Scale(float(m.get('scale', 1.0)), 4))
    o.data.update()
    g = o.vertex_groups.new(name=PACK.get(m['bone'], m['bone']))
    g.add(list(range(len(o.data.vertices))), 1.0, 'REPLACE')
    o.modifiers.new('Armature', 'ARMATURE').object = arm
    o.parent = arm
    o.matrix_parent_inverse = arm.matrix_world.inverted()
    return o


PALETTE = []          # the plates' flat colours, a cell of the atlas each (palette.json)


def cell(colour):
    """A colour's cell of the palette (four a row, sixteen in all), as the UV of its middle."""
    colour = tuple(round(max(0.0, min(1.0, c)), 4) for c in colour)
    if colour not in PALETTE:
        PALETTE.append(colour)
    i = min(PALETTE.index(colour), 15)
    # (Blender's v runs up, the picture's rows down.)
    return ((i % 4) * 16 + 8) / 64, 1.0 - ((i // 4) * 16 + 8) / 64


def bone_box(bone):
    """The box of what a bone moves (the vertices it weighs more than half), over the skin
    and the clothes: a skull, a chest in its shirt."""
    name = PACK.get(bone, bone)
    lo, hi = Vector((1e9,) * 3), Vector((-1e9,) * 3)
    for o in [body] + cloth:
        g = o.vertex_groups.get(name)
        if g is None:
            continue
        for v in o.data.vertices:
            if any(x.group == g.index and x.weight > 0.5 for x in v.groups):
                w = o.matrix_world @ v.co
                lo, hi = Vector(map(min, lo, w)), Vector(map(max, hi, w))
    if lo.x > hi.x:
        raise RuntimeError(f'nothing is moved by {bone}')
    return lo, hi


def plate(m):
    """A flat-coloured .obj (the knight pack's helms and shoulder plates: Y up, facing +Z,
    which the importer turns to the rig's way) bound whole to one bone: `width` times as
    wide as what the bone moves, centred on it and moved `at` metres (x, y back, z up).
    Its materials' colours, times `tint` or replaced by name in `paint`, become cells of
    the palette; every face's UVs sit in its colour's cell, under one material, MI_Iron."""
    lo, hi = bone_box(m['bone'])
    before = set(bpy.data.objects)
    bpy.ops.import_scene.obj(filepath=m['obj'])
    objs = [o for o in bpy.data.objects if o not in before and o.type == 'MESH']
    bpy.ops.object.select_all(action='DESELECT')
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    decimate(o, float(m.get('ratio', 1.0)))
    xs = [v.co.copy() for v in o.data.vertices]
    plo = Vector([min(v[i] for v in xs) for i in range(3)])
    phi = Vector([max(v[i] for v in xs) for i in range(3)])
    scale = float(m['width']) * (hi.x - lo.x) / (phi.x - plo.x)
    move = (lo + hi) / 2 + Vector(m.get('at', [0, 0, 0])) - (plo + phi) / 2 * scale
    for v in o.data.vertices:
        v.co = v.co * scale + move
    tint, paint = m.get('tint', [1, 1, 1]), m.get('paint', {})
    cells = []
    for slot in o.material_slots:
        mat = slot.material
        c = (0.5, 0.5, 0.5)
        if mat is not None:
            c = tuple(mat.diffuse_color[:3])
            bsdf = next((n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None) if mat.use_nodes else None
            if bsdf is not None:
                c = tuple(bsdf.inputs['Base Color'].default_value[:3])
            name = mat.name.split('.')[0]
            c = tuple(paint[name]) if name in paint else tuple(x * t for x, t in zip(c, tint))
        cells.append(cell(c))
    index = [p.material_index for p in o.data.polygons]
    for uv in list(o.data.uv_layers):
        o.data.uv_layers.remove(uv)
    uv = o.data.uv_layers.new(name='UVMap')
    for p in o.data.polygons:
        at = cells[index[p.index]] if cells else cell((0.5, 0.5, 0.5))
        for li in p.loop_indices:
            uv.data[li].uv = at
    iron = bpy.data.materials.get('MI_Iron') or bpy.data.materials.new('MI_Iron')
    o.data.materials.clear()
    o.data.materials.append(iron)
    o.data.update()
    g = o.vertex_groups.new(name=PACK.get(m['bone'], m['bone']))
    g.add(list(range(len(o.data.vertices))), 1.0, 'REPLACE')
    o.modifiers.new('Armature', 'ARMATURE').object = arm
    o.parent = arm
    o.matrix_parent_inverse = arm.matrix_world.inverted()
    o.name = 'Plate_' + m['bone']
    print('PLATE', m['bone'], 'scale %.4f' % scale, tris(o))
    return o


def crest(m, helm):
    """A crest of ours: a fin along the middle of the helm's top, front to back over
    `length` of its depth, `height` metres at its highest, two fingers thick; one colour
    (MI_Crest, a swatch in the atlas); it rides the head."""
    xs = [helm.matrix_world @ v.co for v in helm.data.vertices]
    lo = Vector([min(v[i] for v in xs) for i in range(3)])
    hi = Vector([max(v[i] for v in xs) for i in range(3)])
    cx, half = (lo.x + hi.x) / 2, (hi.x - lo.x) * 0.2
    span = (hi.y - lo.y) * float(m['length'])
    y0 = (lo.y + hi.y) / 2 - span / 2 + float(m.get('back', 0.0))
    n, thick, height = 9, 0.018, float(m['height'])
    verts, faces = [], []
    for i in range(n):
        y = y0 + span * i / (n - 1)
        near = [v.z for v in xs if abs(v.x - cx) < half and abs(v.y - y) < span / (n - 1)]
        base = (max(near) if near else hi.z) - 0.02
        up = height * (0.35 + 0.65 * (1.0 - abs(2.0 * i / (n - 1) - 1.0) ** 2))
        for x in (cx - thick, cx + thick):
            verts += [(x, y, base), (x, y, base + up)]
    for i in range(n - 1):
        a, b = i * 4, (i + 1) * 4
        faces += [(a, b, b + 1, a + 1), (b + 2, a + 2, a + 3, b + 3), (a + 1, b + 1, b + 3, a + 3)]
    faces += [(0, 1, 3, 2), ((n - 1) * 4 + 2, (n - 1) * 4 + 3, (n - 1) * 4 + 1, (n - 1) * 4)]
    me = bpy.data.meshes.new('Crest')
    me.from_pydata(verts, [], faces)
    me.update()
    layer = me.uv_layers.new(name='UVMap')
    for poly in me.polygons:
        for li in poly.loop_indices:
            layer.data[li].uv = (0.5, 0.5)
    mat = bpy.data.materials.get('MI_Crest') or bpy.data.materials.new('MI_Crest')
    mat.use_backface_culling = False
    me.materials.append(mat)
    ob = bpy.data.objects.new('Crest', me)
    bpy.context.collection.objects.link(ob)
    ob.parent = arm
    ob.matrix_parent_inverse = arm.matrix_world.inverted()
    ob.modifiers.new('Armature', 'ARMATURE').object = arm
    g = ob.vertex_groups.new(name='Head')
    g.add(list(range(len(me.vertices))), 1.0, 'REPLACE')
    return ob


made = []
for m in spec.get('markers', []):
    if m['kind'] == 'cape' and not m.get('habit'):      # (a habit is made before the skin is cut)
        made.append(cape_mesh(m))
    elif m['kind'] == 'rigid':
        made.append(rigid(m))
    elif m['kind'] == 'plate':
        made.append(plate(m))
for m in spec.get('markers', []):
    if m['kind'] == 'crest':
        helm = next(o for o in made if o.name == 'Plate_head')
        made.append(crest(m, helm))
if PALETTE:
    with open(f'{out}/palette.json', 'w') as f:
        json.dump(PALETTE, f)

# -- the budget -----------------------------------------------------------------------------
decimate(eyes, spec['ratios']['eyes'])
decimate(brows, spec['ratios']['brows'])
for o in beard:
    decimate(o, spec['ratios']['beard'])
# A marker that says so lies over the clothes, not in them (a belt cut for a jerkin is
# inside a shirt). Never cleared from the skin: under a part the skin is cut, and a mesh
# with a hole in it has no outside to be pushed to.
for part, ms in worn:
    if part.get('clear'):
        for o in ms:
            # (The head is whole under a hood, as under the armour's.)
            for target in ([body] + hair if part.get('on_head') else [c for _, cs in clothes for c in cs]):
                clear(o, target, part['clear'])
small = sum(tris(o) for o in [eyes, brows] + beard + cloth + made)
hair_share = min(HAIR_SHARE, int(sum(tris(o) for o in hair) * spec['ratios']['hair']))
decimate_fingers(spec['ratios']['fingers'])
ratio = min(spec['ratios']['skin'], (BUDGET - small - hair_share) / max(1, tris(body)))
print('SKIN ratio %.3f of %d' % (ratio, tris(body)))
decimate(body, ratio, 'decimate')
rest = small + tris(body)
left = BUDGET - rest
for i, o in enumerate(hair):
    ratio = min(spec['ratios']['hair'], max(0.05, left / len(hair) / max(1, tris(o))))
    print('HAIR ratio %.3f of %d' % (ratio, tris(o)))
    decimate(o, ratio)

# -- the armour's cuts ----------------------------------------------------------------------
for name, parts in cuts.items():
    for part, ms in parts:
        for o in ms:
            decimate(o, part['ratio'])
            for by in part.get('inflate', []):
                inflate(o, by)
for name, parts in cuts.items():
    for part, ms in parts:
        for o in ms:
            if part.get('clear'):
                # The head is whole under a hood; under anything else the skin is cut, and
                # what is cleared is the clothes.
                for target in ([body] + hair if part.get('on_head') else [c for _, cs in clothes for c in cs]):
                    clear(o, target, part['clear'])
            if part.get('raise'):
                raise_waist(o, 1.0, part['raise'])
cape_cuts = {name: cape_mesh(cut['cape'], 'CapeCut') for name, cut in spec['cuts'].items() if 'cape' in cut}

# -- the rig: MODELS.md 2 names, and the prop bones -----------------------------------------
bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
eb = arm.data.edit_bones
for b in eb:
    if b.name in REN:
        b.name = REN[b.name]
for s in 'lr':
    hand, mid = eb[f'hand_{s}'], eb[f'middle_01_{s}']
    p = eb.new(f'prop_{s}')
    p.head = hand.head + (mid.head - hand.head) * 0.55
    p.tail = p.head + (mid.head - hand.head).normalized() * 0.04
    p.parent = hand
    p.use_connect = False
chest = eb['chest']
p = eb.new('prop_back')
p.head = chest.head + Vector((0.0, 0.14, 0.12))
p.tail = p.head + Vector((0.0, 0.0, 0.05))
p.parent = chest
p.use_connect = False
bpy.ops.object.mode_set(mode='OBJECT')

for o in sorted((o for o in bpy.data.objects if o.type == 'MESH'), key=lambda o: o.name):
    print('PART', o.name, tris(o))


def export(name, objs):
    bpy.ops.object.select_all(action='DESELECT')
    arm.select_set(True)
    for o in objs:
        o.select_set(True)
    bpy.ops.export_scene.gltf(filepath=f'{out}/{name}.glb', export_format='GLB', use_selection=True,
                              export_animations=False, export_skins=True, export_apply=True,
                              export_yup=True, export_def_bones=False, export_image_format='NONE',
                              export_colors=False)
    print('TRIS', name, sum(tris(o) for o in objs))


export('body', [body, eyes, brows] + hair + beard + cloth + made)
# The skin alone: what a helm is measured against (the skull, not the hair on it: sized by
# her buns, the elder's helm was a bucket).
export('head', [body])
for name, parts in cuts.items():
    objs = [o for _, ms in parts for o in ms] + ([cape_cuts[name]] if name in cape_cuts else [])
    export(name, objs)
print('DONE')
