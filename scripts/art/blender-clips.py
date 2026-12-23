# Sample clips of Quaternius' Universal Animation Library (CC0) for the standard rig
# (MODELS.md 2, 9.1): for every frame of a clip and every driven bone, the bone's rotation
# as a GLOBAL delta from the library's T-pose (its `A_TPose` clip, which is its bind pose),
# in glTF's world axes (+Y up, facing +Z), and the pelvis' translation from the T-pose in
# metres. Our rig is pivots only, so nothing else of the library's skeleton is needed:
# scripts/art/clips.py turns the deltas into the engine's local rotations and writes the
# committed `assets/content/anims/<key>.gmk`.
#
#   blender -b --python scripts/art/blender-clips.py -- LIBRARY.glb OUT.json CLIP[,CLIP...]
#
# Run on the library's `_RM` twin (root motion left in) the same script measures how far a
# loop travels (`travel`, metres along the facing): the stride a body's feet must cover.
# Blender 3.3 headless (the pipeline's Docker image). The scene runs at 30 frames a second,
# the library's own rate, so every sample is a key of the source.
import json
import math
import sys

import bpy
from mathutils import Matrix

argv = sys.argv[sys.argv.index('--') + 1:]
lib, out, clips = argv[0], argv[1], argv[2].split(',')
FPS = 30
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.scene.render.fps = FPS
bpy.ops.import_scene.gltf(filepath=lib)
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
scene = bpy.context.scene

# Our bone -> the library's. `chest` takes `spine_03`: the clavicles hang from it, and the
# vertices of `spine_02` are folded onto our chest at ingestion.
MAP = {'hips': 'pelvis', 'spine': 'spine_01', 'chest': 'spine_03', 'neck': 'neck_01', 'head': 'Head'}
for s in 'lr':
    MAP.update({f'clavicle_{s}': f'clavicle_{s}', f'upper_arm_{s}': f'upperarm_{s}',
                f'forearm_{s}': f'lowerarm_{s}', f'hand_{s}': f'hand_{s}', f'thigh_{s}': f'thigh_{s}',
                f'shin_{s}': f'calf_{s}', f'foot_{s}': f'foot_{s}', f'toe_{s}': f'ball_{s}'})
# Blender (Z up, facing -Y) to glTF (Y up, facing +Z).
P = Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0)))
ad = arm.animation_data
for track in ad.nla_tracks:
    track.mute = True


def action(name):
    """The importer names an action `<clip>_<armature>`."""
    for a in bpy.data.actions:
        if a.name == name or a.name == f'{name}_{arm.name}':
            return a
    found = sorted((a.name for a in bpy.data.actions if a.name.startswith(name + '_')), key=len)
    if not found:
        sys.exit(f'blender-clips: no clip `{name}` in {lib}')
    return bpy.data.actions[found[0]]


def world(frame, act):
    ad.action = act
    scene.frame_set(frame)
    bpy.context.view_layer.update()
    m = {std: (arm.matrix_world @ arm.pose.bones[src].matrix) for std, src in MAP.items()}
    m['root'] = arm.matrix_world @ arm.pose.bones['root'].matrix
    return m


tpose = world(0, action('A_TPose'))
rest = {std: arm.matrix_world @ arm.data.bones[src].matrix_local for std, src in MAP.items()}
worst = max((tpose[b].to_3x3().normalized() @ rest[b].to_3x3().normalized().inverted()).to_quaternion().angle
            for b in MAP)
print('BIND-vs-TPOSE worst angle %.2f deg' % math.degrees(worst))
res = {'fps': FPS, 'pelvis_rest': list(P @ tpose['hips'].translation), 'clips': {}}
for name in clips:
    act = action(name)
    first, last = int(round(act.frame_range[0])), int(round(act.frame_range[1]))
    frames, hand = [], []
    start = None
    for f in range(first, last + 1):
        w = world(f, act)
        if start is None:
            start = w['root'].translation.copy()
        row = {}
        for b in MAP:
            g = w[b].to_3x3().normalized() @ tpose[b].to_3x3().normalized().inverted()
            q = (P @ g @ P.transposed()).to_quaternion()
            row[b] = [round(q.x, 6), round(q.y, 6), round(q.z, 6), round(q.w, 6)]
        d = P @ (w['hips'].translation - tpose['hips'].translation)
        row['offset'] = [round(d.x, 6), round(d.y, 6), round(d.z, 6)]
        frames.append(row)
        hand.append(P @ w['hand_r'].translation)
    travel = P @ (w['root'].translation - start)
    # How fast the right hand moves, frame to frame (metres a second): where it peaks is
    # where a blow lands, which is what `strike` in anims.toml is set from.
    speed = [0.0] + [round((hand[i] - hand[i - 1]).length * FPS, 3) for i in range(1, len(hand))]
    res['clips'][name] = {'frames': frames, 'travel': [round(travel.x, 5), round(travel.y, 5), round(travel.z, 5)],
                          'hand_speed': speed}
    print('CLIP', name, len(frames), 'frames, travel %.3f m' % travel.length)
json.dump(res, open(out, 'w'))
print('DONE', out)
