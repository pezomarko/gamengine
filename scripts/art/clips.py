#!/usr/bin/env python3
"""The shared animation set's clips (MODELS.md 9.1) from Quaternius' Universal Animation
Library (CC0): every `[[clip]]` of assets/content/anims.toml with a `source` is sampled in
Blender (scripts/art/blender-clips.py), retargeted to the standard rig and written as
assets/content/anims/<key>.gmk. `gm-tools content build` packs those files into the
bundle's clips.gmk; CI needs neither Blender nor the library.

    scripts/art/fetch-sources.sh quaternius-ual quaternius-ual2
    scripts/art/clips.py [KEY ...]            (every clip by default)

The retarget is exact because the rig is pivots only (MODELS.md 2): a pose is a rotation
per bone in model axes relative to the T-pose, and the library's bind pose is that T-pose.
Blender gives each bone's rotation as a global delta G from the T-pose in glTF's axes; the
engine wants it relative to its parent's posed frame, in the game's axes:

    q_game = (q.z, q.x, q.y, q.w)             glTF (+Y up, facing +Z) to ours (+Z up, facing +X)
    R(bone) = G(parent)^-1 . G(bone)          parents by our rig; the hips keep G

and the pelvis' travel from the T-pose divided by the library's pelvis height, so that a
body multiplies it by its own hips' height. A loop's `stride` is how far the library's
root-motion twin carries the body in one loop, in the same unit.

Needs python 3.11 (tomllib), Docker with the pipeline's Blender image, and the libraries
unpacked in the art cache ($GM_ART_CACHE, default ~/.cache/gamengine/art; rows
`quaternius-ual` and `quaternius-ual2` of scripts/art/sources.toml). Work files go to
$GM_ART_WORK (default a temporary directory), never into the repository.
"""
import glob
import json
import math
import os
import struct
import subprocess
import sys
import tempfile
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CACHE = os.environ.get('GM_ART_CACHE') or os.path.join(
    os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache'), 'gamengine', 'art')
IMAGE = 'nytimes/blender@sha256:a9def1b911a226c027a3c2c7fabb0d46cf088aeb52b3b0b5be679083515670b7'
# A library by the name anims.toml uses: its row in sources.toml and its two files.
LIBS = {'ual1': ('quaternius-ual', 'UAL1_Standard.glb', 'UAL1_Standard_RM.glb'),
        'ual2': ('quaternius-ual2', 'UAL2_Standard.glb', 'UAL2_Standard_RM.glb')}
# The driven bones in the rig's order (gm_model::rig) and each one's parent there.
BONES = ['hips', 'spine', 'chest', 'neck', 'head', 'clavicle_l', 'upper_arm_l', 'forearm_l', 'hand_l',
         'clavicle_r', 'upper_arm_r', 'forearm_r', 'hand_r', 'thigh_l', 'shin_l', 'foot_l', 'toe_l',
         'thigh_r', 'shin_r', 'foot_r', 'toe_r']
PARENT = [-1, 0, 1, 2, 3, 2, 5, 6, 7, 2, 9, 10, 11, 0, 13, 14, 15, 0, 17, 18, 19]
FRAME_BYTES = len(BONES) * 6 + 6
OFFSET_ONE = 8192          # an offset of one hips' height
MOST_FRAMES = 600


def mul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)


def conj(q):
    return (-q[0], -q[1], -q[2], q[3])


def to_game(q):
    return (q[2], q[0], q[1], q[3])


def pack_quat(q):
    """Smallest three: the largest component is dropped (and made positive), the others
    are 15 bits each of [-1/sqrt 2, 1/sqrt 2], the dropped one's index in the two top bits."""
    n = math.sqrt(sum(c * c for c in q))
    q = [c / n for c in q]
    i = max(range(4), key=lambda k: abs(q[k]))
    if q[i] < 0:
        q = [-c for c in q]
    rest = [q[k] for k in range(4) if k != i]
    w = [max(1, min(32767, int(round(c * math.sqrt(2) * 16383)) + 16384)) for c in rest]
    return struct.pack('<3H', w[0] | ((i & 1) << 15), w[1] | ((i >> 1) << 15), w[2])


def library(name):
    key, plain, moving = LIBS[name]
    out = []
    for f in (plain, moving):
        found = glob.glob(os.path.join(glob.escape(os.path.join(CACHE, key, 'unpacked')), '**', f), recursive=True)
        if not found:
            sys.exit(f'clips: {f} is not under {CACHE}/{key}/unpacked: run scripts/art/fetch-sources.sh {key}')
        out.append(found[0])
    return out


def blender(lib, out, names):
    cmd = ['docker', 'run', '--rm', '--user', f'{os.getuid()}:{os.getgid()}',
           '-v', f'{ROOT}/scripts/art:/art:ro', '-v', f'{os.path.dirname(lib)}:/library:ro',
           '-v', f'{os.path.dirname(out)}:/work', IMAGE, 'blender', '-b', '--python', '/art/blender-clips.py',
           '--', f'/library/{os.path.basename(lib)}', f'/work/{os.path.basename(out)}', ','.join(names)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    for line in r.stdout.splitlines():
        if line.startswith(('CLIP', 'BIND', 'blender-clips')):
            print('   ', line)
    if r.returncode != 0 or not os.path.isfile(out):
        sys.exit('clips: Blender failed:\n' + (r.stdout + r.stderr)[-2000:])
    return json.load(open(out))


def frames_of(sampled, pelvis):
    out = []
    for fr in sampled:
        g = [to_game(fr[b]) for b in BONES]
        data = b''.join(pack_quat(g[i] if PARENT[i] < 0 else mul(conj(g[PARENT[i]]), g[i]))
                        for i in range(len(BONES)))
        o = fr['offset']
        game = (o[2], o[0], o[1])
        data += struct.pack('<3h', *[max(-32767, min(32767, int(round(c / pelvis * OFFSET_ONE)))) for c in game])
        out.append(data)
    return out


def main():
    table = tomllib.load(open(os.path.join(ROOT, 'assets/content/anims.toml'), 'rb'))
    want = set(sys.argv[1:])
    clips = [c for c in table['clip'] if not want or c['key'] in want]
    work = os.environ.get('GM_ART_WORK') or tempfile.mkdtemp(prefix='gm-clips-')
    os.makedirs(work, exist_ok=True)
    parts = {}          # (library, clip name) wanted, and whether its travel is too
    for c in clips:
        source = c['source'] if isinstance(c['source'], list) else [c['source']]
        for s in source:
            lib, name = s.split(':')
            parts[(lib, name)] = parts.get((lib, name), False) or c.get('loop', False)
    sampled, travel = {}, {}
    for lib in sorted({k[0] for k in parts}):
        plain, moving = library(lib)
        names = sorted(n for (l, n) in parts if l == lib)
        print(f'== {lib}: {len(names)} clips')
        got = blender(plain, os.path.join(work, f'{lib}.json'), names)
        pelvis = got['pelvis_rest'][1]
        for n in names:
            sampled[(lib, n)] = (got['clips'][n], pelvis)
        loops = sorted(n for (l, n), loop in parts.items() if l == lib and loop)
        if loops:
            moved = blender(moving, os.path.join(work, f'{lib}_rm.json'), loops)
            for n in loops:
                t = moved['clips'][n]['travel']
                travel[(lib, n)] = math.sqrt(sum(x * x for x in t)) / pelvis
    for c in clips:
        source = c['source'] if isinstance(c['source'], list) else [c['source']]
        frames, stride, speeds = [], 0.0, []
        for k, s in enumerate(source):
            lib, name = s.split(':')
            got, pelvis = sampled[(lib, name)]
            part = frames_of(got['frames'], pelvis)
            # A part begins where the one before it ended: its first frame is that frame.
            frames += part[1:] if k else part
            speeds += got['hand_speed'][1:] if k else got['hand_speed']
            stride += travel.get((lib, name), 0.0)
        if len(frames) > MOST_FRAMES:
            sys.exit(f'clips: {c["key"]}: {len(frames)} frames; a clip has at most {MOST_FRAMES}')
        fps = 30
        blob = b'GMKC' + struct.pack('<BBHf', 1, fps, len(frames), stride) + b''.join(frames)
        assert len(blob) == 12 + len(frames) * FRAME_BYTES
        path = os.path.join(ROOT, 'assets/content/anims', c['key'] + '.gmk')
        open(path, 'wb').write(blob)
        peak = max(range(len(speeds)), key=lambda i: speeds[i])
        print(f'{c["key"]:12s} {len(frames):3d} frames {(len(frames) - 1) / fps:5.2f} s {len(blob):6d} bytes'
              f'  stride {stride:5.2f}  the right hand is fastest at frame {peak} ({peak / fps:.2f} s)')
        if os.environ.get('GM_CLIPS_SPEEDS'):
            print('     hand m/s:', ' '.join(f'{s:.1f}' for s in speeds))
    print('CLIPS-DONE')


main()
