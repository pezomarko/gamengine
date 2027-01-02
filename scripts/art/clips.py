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

Needs python 3.11 (tomllib), scripts/art/blender.sh (Docker with the pipelines' Blender
image, or GM_BLENDER), and the libraries unpacked in the art cache ($GM_ART_CACHE, default
~/.cache/gamengine/art; rows `quaternius-ual` and `quaternius-ual2` of
scripts/art/sources.toml). Work files go to $GM_ART_WORK (default a temporary directory),
never into the repository.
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


def blender(lib, out, names, work):
    """scripts/art/blender.sh: the pipelines' one Blender, by digest, the cache read-only."""
    if os.environ.get('GM_CLIPS_REUSE') and os.path.isfile(out):
        # A work directory kept between runs has the samples of the last one: tuning a
        # row's cut or keys needs no Blender. Never the way the committed files are made.
        got = json.load(open(out))
        if all(n in got['clips'] for n in names):
            return got
    env = dict(os.environ, GM_ART_CACHE=CACHE, GM_ART_WORK=work)
    cmd = [os.path.join(ROOT, 'scripts/art/blender.sh'), os.path.join(ROOT, 'scripts/art/blender-clips.py'),
           lib, out, ','.join(names)]
    r = subprocess.run(cmd, capture_output=True, text=True, env=env)
    for line in r.stdout.splitlines():
        if line.startswith(('CLIP', 'BIND', 'blender-clips')):
            print('   ', line)
    if r.returncode != 0 or not os.path.isfile(out):
        sys.exit('clips: Blender failed:\n' + (r.stdout + r.stderr)[-2000:])
    return json.load(open(out))


def axis(name, degrees):
    """A rotation about a model axis, as gm-model's `rx`, `ry`, `rz`."""
    half = math.radians(degrees) / 2
    q = [0.0, 0.0, 0.0, math.cos(half)]
    q['xyz'.index(name)] = math.sin(half)
    return tuple(q)


def turns(text):
    """`ry(-80) rx(90)`: the product of the rotations, left to right, as the procedural
    poses of gm-model/src/anim.rs write them."""
    q = (0.0, 0.0, 0.0, 1.0)
    for part in text.split():
        if not (len(part) > 4 and part[0] == 'r' and part[1] in 'xyz' and part[2] == '(' and part[-1] == ')'):
            sys.exit(f'clips: `{part}` is not rx(..), ry(..) or rz(..)')
        q = mul(q, axis(part[1], float(part[3:-1])))
    return q


def nlerp(a, b, t):
    if sum(x * y for x, y in zip(a, b)) < 0:
        b = tuple(-x for x in b)
    q = [x + (y - x) * t for x, y in zip(a, b)]
    n = math.sqrt(sum(c * c for c in q))
    return tuple(c / n for c in q)


def locals_of(sampled, pelvis):
    """Every sampled frame as the engine's pose: a rotation per driven bone relative to
    its parent's posed frame, in the game's axes, and the body's offset in hips' heights."""
    out = []
    for fr in sampled:
        g = [to_game(fr[b]) for b in BONES]
        rot = [g[i] if PARENT[i] < 0 else mul(conj(g[PARENT[i]]), g[i]) for i in range(len(BONES))]
        o = fr['offset']
        out.append((rot, (o[2] / pelvis, o[0] / pelvis, o[1] / pelvis)))
    return out


def bone(name, clip):
    if name not in BONES:
        sys.exit(f'clips: {clip}: `{name}` is not a driven bone')
    return BONES.index(name)


def rotate(q, v):
    x, y, z, w = q
    tx, ty, tz = 2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx)


def arc(a, b):
    """The shortest turn that takes direction `a` to direction `b` (unit vectors)."""
    d = sum(x * y for x, y in zip(a, b))
    if d < -0.9999:
        return (0.0, 0.0, 1.0, 0.0)
    c = (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    q = (c[0], c[1], c[2], 1.0 + d)
    n = math.sqrt(sum(x * x for x in q))
    return tuple(x / n for x in q)


def unit(v):
    n = math.sqrt(sum(x * x for x in v)) or 1.0
    return tuple(x / n for x in v)


# The striker's skeleton (gm_model::rig::rest_pivots for a capsule 14 wide and 56 high),
# in model units: what the left hand's reach is solved on. Another frame's arm is within
# a few units of it.
def pivots():
    r, h = 14.0, 56.0
    p = {'hips': (0, 0, .52 * h), 'spine': (0, 0, .60 * h), 'chest': (0, 0, .70 * h), 'neck': (0, 0, .845 * h),
         'head': (0, 0, .885 * h)}
    for s, side in (('l', 1.0), ('r', -1.0)):
        sh, az, leg = .62 * r, .815 * h, side * .30 * r
        p['clavicle_' + s] = (0, side * .12 * r, az)
        p['upper_arm_' + s] = (0, side * sh, az)
        p['forearm_' + s] = (0, side * (sh + .155 * h), az)
        p['hand_' + s] = (0, side * (sh + .300 * h), az)
        p['thigh_' + s], p['shin_' + s] = (0, leg, .50 * h), (0, leg, .275 * h)
        p['foot_' + s], p['toe_' + s] = (0, leg, .05 * h), (.09 * h, leg, .015 * h)
    return [p[b] for b in BONES], .05 * h


PIVOTS, PALM = pivots()
# The grip (gm_model::pose::grip_right): a prop's business end in the right hand's frame,
# across the forearm and tipped twelve degrees to the elbow; a prop its fit lays along the
# arm (a spear, a crossbow) points out of the fist, away from the elbow.
PROP = {'across': (math.cos(math.radians(12)), math.sin(math.radians(12)), 0.0), 'along': (0.0, -1.0, 0.0)}


def skeleton(rot, off):
    """Every driven bone's rotation and pivot in model space, in a pose."""
    g, at = [None] * len(BONES), [None] * len(BONES)
    for i, parent in enumerate(PARENT):
        if parent < 0:
            g[i], at[i] = rot[i], tuple(a + b * PIVOTS[0][2] for a, b in zip(PIVOTS[i], off))
        else:
            g[i] = mul(g[parent], rot[i])
            arm = rotate(g[parent], tuple(a - b for a, b in zip(PIVOTS[i], PIVOTS[parent])))
            at[i] = tuple(a + b for a, b in zip(at[parent], arm))
    return g, at


def eased(keys, t):
    """A value keyed at times, eased from key to key and held outside them."""
    before = [k for k in keys if k[0] <= t]
    after = [k for k in keys if k[0] > t]
    if not before:
        return after[0][1], after[0][1], 0.0
    if not after:
        return before[-1][1], before[-1][1], 0.0
    (t0, a), (t1, b) = before[-1], after[0]
    u = (t - t0) / (t1 - t0)
    return a, b, u * u * (3 - 2 * u)


def through(keys, t, span):
    """The value at `t` on the smooth way through the keys inside `span` (cubic between two
    keys, its speed at each the mean of what comes and goes): what is swung does not stop at
    the keys on its way. It leaves the first from rest and comes to the last at full speed."""
    keys = [k for k in keys if span[0] - 1e-6 <= k[0] <= span[1] + 1e-6]
    even = [keys[0][1]]
    for _, v in keys[1:]:
        # (A rotation's four numbers and their negatives are one rotation: the nearer.)
        near = len(v) < 4 or sum(x * y for x, y in zip(even[-1], v)) >= 0
        even.append(v if near else tuple(-x for x in v))
    at = [k[0] for k in keys]

    def speed(i):
        if i == 0:
            return tuple(0.0 for _ in even[0])
        a, b = i - 1, min(i + 1, len(at) - 1)
        return tuple((y - x) / (at[b] - at[a]) for x, y in zip(even[a], even[b]))

    i = next(i for i in range(len(at) - 1) if t < at[i + 1] or i == len(at) - 2)
    long = at[i + 1] - at[i]
    u = (t - at[i]) / long
    h = (2 * u ** 3 - 3 * u ** 2 + 1, (u ** 3 - 2 * u ** 2 + u) * long,
         3 * u ** 2 - 2 * u ** 3, (u ** 3 - u ** 2) * long)
    parts = zip(even[i], speed(i), even[i + 1], speed(i + 1))
    return tuple(sum(k * x for k, x in zip(h, p)) for p in parts)


def left_hand(frames, spec, fps, clip):
    """The left hand brought to what the right hand holds: `at` units along the prop's
    business end from the grip (a number, or [seconds, units] keys), the prop lying
    `on = "across"` the forearm or `"along"` it. The left arm's two bones are solved to
    reach there with the elbow down and out (or towards `elbow`, a direction in the
    chest's frame); a point out of reach is reached for."""
    way = PROP.get(spec.get('on', 'across'))
    if way is None:
        sys.exit(f'clips: {clip}: left_hand.on is "across" or "along"')
    at = spec['at']
    keys = [(0.0, float(at))] if not isinstance(at, list) else [(float(t), float(d)) for t, d in at]
    hand_r, up_l, fore_l, hand_l = (BONES.index(b) for b in ('hand_r', 'upper_arm_l', 'forearm_l', 'hand_l'))
    first = math.dist(PIVOTS[up_l], PIVOTS[fore_l])
    second = math.dist(PIVOTS[fore_l], PIVOTS[hand_l]) + PALM
    out = []
    for f, (rot, off) in enumerate(frames):
        a, b, u = eased(keys, f / fps)
        g, pos = skeleton(rot, off)
        grip = tuple(p + q for p, q in zip(pos[hand_r], rotate(g[hand_r], (0.0, -PALM, 0.0))))
        want = tuple(p + q * (a + (b - a) * u) for p, q in zip(grip, rotate(g[hand_r], way)))
        shoulder = pos[up_l]
        reach = tuple(w - s for w, s in zip(want, shoulder))
        far = min(max(math.sqrt(sum(x * x for x in reach)), 1.0), (first + second) * 0.999)
        along = unit(reach)
        # The elbow stands off the line from the shoulder to the hand, down and out to the
        # left of the chest, by the triangle's height.
        near = (first * first - second * second + far * far) / (2 * far)
        height = math.sqrt(max(first * first - near * near, 0.0))
        chest = g[BONES.index('chest')]
        pole = rotate(chest, tuple(spec.get('elbow', (-0.2, 0.6, -1.0))))
        side = sum(x * y for x, y in zip(pole, along))
        pole = unit(tuple(x - y * side for x, y in zip(pole, along)))
        elbow = tuple(s + along[i] * near + pole[i] * height for i, s in enumerate(shoulder))
        hand = tuple(s + along[i] * far for i, s in enumerate(shoulder))
        rot = list(rot)
        parent = g[PARENT[up_l]]
        upper = mul(arc(rotate(parent, (0.0, 1.0, 0.0)), unit(tuple(e - s for e, s in zip(elbow, shoulder)))), parent)
        fore = mul(arc(rotate(upper, (0.0, 1.0, 0.0)), unit(tuple(h - e for h, e in zip(hand, elbow)))), upper)
        rot[up_l] = mul(conj(parent), upper)
        rot[fore_l] = mul(conj(upper), fore)
        # The palm lies on the prop: the hand keeps the forearm's line.
        rot[hand_l] = (0.0, 0.0, 0.0, 1.0)
        out.append((rot, off))
    return out


def mirrored(frames):
    """Left and right exchanged: a turn (x, y, z, w) seen in the body's mirror is
    (-x, y, -z, w), and a left bone takes its right twin's."""
    twin = [BONES.index(b[:-1] + ('r' if b.endswith('_l') else 'l')) if b[-2:] in ('_l', '_r') else i
            for i, b in enumerate(BONES)]
    out = []
    for rot, off in frames:
        out.append(([(-rot[t][0], rot[t][1], -rot[t][2], rot[t][3]) for t in twin], (off[0], -off[1], off[2])))
    return out


def changed(frames, row, fps):
    """What a row changes in its source's motion, in this order: `mirror` (left and right
    exchanged), `turn` (a constant turn of a bone in its own frame, in every frame),
    `pose` (keys: bones set outright at times, eased from key to key, a bone in any key
    being the keys' for the whole clip; `offset` is the body's, in hips' heights, added to
    the source's; between the two moments of `through` the keys are passed without a stop),
    `point` (the right wrist turned, the same in every frame, so that at
    the moment `at` the prop points where the body faces, or `to`, a direction in model
    space: a blade that runs on from the arm of a stab, a wand that points at what it is
    cast at, a bow that stands upright; `roll` turns it about itself as well), `left_hand` (the left hand brought to the prop
    in the right), `flip` (left and right exchanged at the end: what was keyed on the right
    hand is the left's)."""
    if row.get('mirror'):
        frames = mirrored(frames)
    for name, text in (row.get('turn') or {}).items():
        b, q = bone(name, row['key']), turns(text)
        frames = [([mul(r, q) if i == b else r for i, r in enumerate(rot)], off) for rot, off in frames]
    keys = sorted(row.get('pose') or [], key=lambda k: k['at'])
    named = sorted({n for k in keys for n in k if n != 'at'})
    span = row.get('through')
    for name in named:
        if name == 'offset':
            mine = [(k['at'], tuple(k[name])) for k in keys if name in k]
            out = []
            for f, (rot, off) in enumerate(frames):
                if span and span[0] <= f / fps < span[1]:
                    here = through(mine, f / fps, span)
                else:
                    a, b, u = eased(mine, f / fps)
                    here = tuple(x + (y - x) * u for x, y in zip(a, b))
                out.append((rot, tuple(o + x for o, x in zip(off, here))))
            frames = out
            continue
        b = bone(name, row['key'])
        mine = [(k['at'], turns(k[name])) for k in keys if name in k]
        out = []
        for f, (rot, off) in enumerate(frames):
            if span and span[0] <= f / fps < span[1]:
                q = unit(through(mine, f / fps, span))
            else:
                q = nlerp(*eased(mine, f / fps))
            out.append(([q if i == b else r for i, r in enumerate(rot)], off))
        frames = out
    if 'point' in row:
        spec = row['point']
        way = PROP.get(spec.get('on', 'across'))
        if way is None:
            sys.exit(f'clips: {row["key"]}: point.on is "across" or "along"')
        moment = frames[min(int(round(spec['at'] * fps)), len(frames) - 1)]
        b = BONES.index('hand_r')
        ahead = rotate(conj(skeleton(*moment)[0][b]), unit(tuple(spec.get('to', (1.0, 0.0, 0.0)))))
        q = arc(way, unit(ahead))
        if 'roll' in spec:
            # Turned about itself as well: which way a bow's string faces.
            half = math.radians(spec['roll']) / 2
            q = mul(q, tuple(c * math.sin(half) for c in way) + (math.cos(half),))
        frames = [([mul(r, q) if i == b else r for i, r in enumerate(rot)], off) for rot, off in frames]
    if 'left_hand' in row:
        frames = left_hand(frames, row['left_hand'], fps, row['key'])
    if row.get('flip'):
        # Keyed on the right hand, for what the left holds (a bow): exchanged at the end.
        frames = mirrored(frames)
    return frames


def packed(frames):
    out = []
    for rot, off in frames:
        data = b''.join(pack_quat(q) for q in rot)
        data += struct.pack('<3h', *[max(-32767, min(32767, int(round(c * OFFSET_ONE)))) for c in off])
        out.append(data)
    return out


def written(frames, fps, stride=0.0):
    """A clip's file: its head and the packed frames (`Clip::from_source` of gm-model reads it)."""
    blob = b'GMKC' + struct.pack('<BBHf', 1, fps, len(frames), stride) + b''.join(frames)
    assert len(blob) == 12 + len(frames) * FRAME_BYTES
    return blob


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
        got = blender(plain, os.path.join(work, f'{lib}.json'), names, work)
        pelvis = got['pelvis_rest'][1]
        for n in names:
            sampled[(lib, n)] = (got['clips'][n], pelvis)
        loops = sorted(n for (l, n), loop in parts.items() if l == lib and loop)
        if loops:
            moved = blender(moving, os.path.join(work, f'{lib}_rm.json'), loops, work)
            for n in loops:
                t = moved['clips'][n]['travel']
                travel[(lib, n)] = math.sqrt(sum(x * x for x in t)) / pelvis
    for c in clips:
        source = c['source'] if isinstance(c['source'], list) else [c['source']]
        frames, stride, speeds = [], 0.0, []
        for k, s in enumerate(source):
            lib, name = s.split(':')
            got, pelvis = sampled[(lib, name)]
            part = locals_of(got['frames'], pelvis)
            # A part begins where the one before it ended: its first frame is that frame.
            frames += part[1:] if k else part
            speeds += got['hand_speed'][1:] if k else got['hand_speed']
            stride += travel.get((lib, name), 0.0)
        fps = 30
        if 'cut' in c:
            # One span of the source in seconds, or several played one after the other
            # (a held part left out: the spans' ends should be the same pose).
            spans = c['cut'] if isinstance(c['cut'][0], list) else [c['cut']]
            kept, fast = [], []
            for k, (a, b) in enumerate(spans):
                first, last = int(round(a * fps)), int(round(b * fps))
                kept += frames[first + (1 if k else 0):last + 1]
                fast += speeds[first + (1 if k else 0):last + 1]
            frames, speeds = kept, fast
        frames = packed(changed(frames, c, fps))
        if len(frames) > MOST_FRAMES:
            sys.exit(f'clips: {c["key"]}: {len(frames)} frames; a clip has at most {MOST_FRAMES}')
        blob = written(frames, fps, stride)
        path = os.path.join(ROOT, 'assets/content/anims', c['key'] + '.gmk')
        open(path, 'wb').write(blob)
        peak = max(range(len(speeds)), key=lambda i: speeds[i])
        print(f'{c["key"]:12s} {len(frames):3d} frames {(len(frames) - 1) / fps:5.2f} s {len(blob):6d} bytes'
              f'  stride {stride:5.2f}  the right hand is fastest at frame {peak} ({peak / fps:.2f} s)')
        if os.environ.get('GM_CLIPS_SPEEDS'):
            print('     hand m/s:', ' '.join(f'{s:.1f}' for s in speeds))
    print('CLIPS-DONE')


if __name__ == '__main__':
    main()
