# A thing on the standard rig (CONTENT.md 3.2): something the zone drives that is no
# person (the Yard's straw dummy on its post), in Blender 3.3 headless. scripts/art/build.py
# writes the spec from a [[thing]] row of scripts/art/people.toml and runs this
# (scripts/art/blender.sh):
#
#   scripts/art/blender.sh scripts/art/blender-thing.py SPEC.json
#
#   { "base": ".../Superhero_Male_FullBody.gltf",   whose armature it is given
#     "file": ".../dummy.glb",                      the thing: one mesh, one texture
#     "height": 1.86,                               metres it stands, on the ground
#     "bands": [["hips", 0.44], ["chest", 1.0]],    bone, and up to which share of its height
#     "out": "DIR" }
#
# The thing is bound whole, in bands of its height, to bones of a person's skeleton, so
# that it is a model like any other to the client, the animator and the ingest (the
# T-pose, the pivots, the envelope), and still moves as wood and straw do: nothing bends
# inside a band, a blow that rocks a chest rocks what is bound to it, and what kills a body
# lays it down. The bones are renamed to MODELS.md 2 and the prop bones added, as a
# person's are (blender-body.py). It writes DIR/body.glb with the thing's own texture.
import json
import sys
import bpy
from mathutils import Vector

argv = sys.argv[sys.argv.index('--') + 1:]
spec = json.load(open(argv[0]))
REN = {'pelvis': 'hips', 'spine_01': 'spine', 'spine_02': 'chest', 'neck_01': 'neck', 'Head': 'head'}
for _s in 'lr':
    REN.update({f'upperarm_{_s}': f'upper_arm_{_s}', f'lowerarm_{_s}': f'forearm_{_s}',
                f'calf_{_s}': f'shin_{_s}', f'ball_{_s}': f'toe_{_s}'})
PACK = {v: k for k, v in REN.items()}

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=spec['base'])
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
for o in [o for o in bpy.data.objects if o.type == 'MESH']:
    bpy.data.objects.remove(o)

before = set(bpy.data.objects)
bpy.ops.import_scene.gltf(filepath=spec['file'])
objs = [o for o in bpy.data.objects if o not in before and o.type == 'MESH']
bpy.ops.object.select_all(action='DESELECT')
for o in objs:
    o.select_set(True)
bpy.context.view_layer.objects.active = objs[0]
if len(objs) > 1:
    bpy.ops.object.join()
o = bpy.context.view_layer.objects.active
o.parent = None
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
for other in [x for x in bpy.data.objects if x not in before and x is not o]:
    bpy.data.objects.remove(other)
zs = [v.co.z for v in o.data.vertices]
low, tall = min(zs), max(zs) - min(zs)
scale = float(spec['height']) / tall
for v in o.data.vertices:
    v.co = Vector((v.co.x * scale, v.co.y * scale, (v.co.z - low) * scale))
o.data.update()
groups = {bone: o.vertex_groups.new(name=PACK.get(bone, bone)) for bone, _ in spec['bands']}
for v in o.data.vertices:
    share = v.co.z / float(spec['height'])
    bone = next((b for b, top in spec['bands'] if share <= top), spec['bands'][-1][0])
    groups[bone].add([v.index], 1.0, 'REPLACE')
o.modifiers.new('Armature', 'ARMATURE').object = arm
o.parent = arm
o.matrix_parent_inverse = arm.matrix_world.inverted()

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

bpy.ops.object.select_all(action='DESELECT')
arm.select_set(True)
o.select_set(True)
bpy.ops.export_scene.gltf(filepath=f'{spec["out"]}/body.glb', export_format='GLB', use_selection=True,
                          export_animations=False, export_skins=True, export_apply=True, export_yup=True,
                          export_def_bones=False, export_image_format='AUTO', export_colors=False)
print('TRIS thing', sum(len(p.vertices) - 2 for p in o.data.polygons))
print('DONE')
