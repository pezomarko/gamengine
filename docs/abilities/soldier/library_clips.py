"""The free animation libraries' clips that his kit may use, timed on the library's own skeleton
(A6, team Abilities, designer seat, 2026-12-24). Read-only: it reads the two libraries' .glb files
in the art cache (GM_ART_CACHE, as scripts/art/sources.toml names them) and nothing else.

    python3 -I library_clips.py cache/art > library_clips.txt

For each clip: its length, and every 1/30 s the right hand, the left hand, the right foot, the
head and the pelvis in the game's axes (+X forward, +Y left, +Z up; units, 32 a metre, the
library's metres x 32), the right hand's speed, and its bearing about the vertical axis through
the pelvis. The clips are retargeted to the game's rig by rotation (MODELS.md 9.1: the library's
bind pose is the rig's T-pose), so their timing, which is what a strike mark is, carries over;
the places are the library's mannequin's, not the Soldier's (blade_fk.py gives his).
"""
import json
import math
import os
import struct
import sys

CLIPS = {
    'UAL2': ['Sword_Regular_A', 'Sword_Regular_A_Rec', 'Sword_Regular_B', 'Sword_Regular_B_Rec', 'Sword_Regular_C',
             'Sword_Regular_Combo', 'Sword_Heavy_Combo', 'Sword_Dash', 'Shield_OneShot', 'Shield_Dash', 'Idle_Shield_Loop',
             'Idle_Shield_Break', 'Hit_Knockback', 'LayToIdle', 'Melee_Hook', 'Melee_Hook_Rec', 'Sword_Block'],
    'UAL1': ['Sword_Attack', 'Sword_Idle', 'Hit_Chest', 'Hit_Head', 'Death01', 'Punch_Cross', 'Punch_Jab', 'Pistol_Reload',
             'Pistol_Shoot', 'Pistol_Aim_Neutral', 'Roll'],
}
FILES = {
    'UAL1': 'quaternius-ual/unpacked/Universal Animation Library[Standard]/Unreal-Godot/UAL1_Standard.glb',
    'UAL2': 'quaternius-ual2/unpacked/Universal Animation Library 2[Standard]/Unreal-Godot/UAL2_Standard.glb',
}
WATCH = {'hand_r': 'hand_r', 'hand_l': 'hand_l', 'foot_r': 'foot_r', 'head': 'Head', 'pelvis': 'pelvis'}
U = 32.0


def glb(path):
    b = open(path, 'rb').read()
    assert b[:4] == b'glTF'
    o = 12
    js = binc = None
    while o < len(b):
        ln, kind = struct.unpack('<II', b[o:o + 8])
        chunk = b[o + 8:o + 8 + ln]
        if kind == 0x4E4F534A:
            js = json.loads(chunk)
        elif kind == 0x004E4942:
            binc = chunk
        o += 8 + ln
    return js, binc


def accessor(js, binc, i):
    a = js['accessors'][i]
    bv = js['bufferViews'][a['bufferView']]
    n = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}[a['type']]
    assert a['componentType'] == 5126, a
    off = bv.get('byteOffset', 0) + a.get('byteOffset', 0)
    stride = bv.get('byteStride', 4 * n)
    out = []
    for k in range(a['count']):
        s = off + k * stride
        v = struct.unpack('<' + 'f' * n, binc[s:s + 4 * n])
        out.append(v if n > 1 else v[0])
    return out


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)


def qrot(q, v):
    x, y, z, w = q
    tx, ty, tz = 2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx)


def slerpish(a, b, s):
    d = sum(x * y for x, y in zip(a, b))
    if d < 0:
        b = tuple(-c for c in b)
    q = tuple(x + (y - x) * s for x, y in zip(a, b))
    n = math.sqrt(sum(c * c for c in q))
    return tuple(c / n for c in q)


def sample(times, values, t, rot):
    if t <= times[0]:
        return values[0]
    if t >= times[-1]:
        return values[-1]
    lo, hi = 0, len(times) - 1
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if times[mid] <= t:
            lo = mid
        else:
            hi = mid
    s = (t - times[lo]) / (times[hi] - times[lo])
    a, b = values[lo], values[hi]
    if rot:
        return slerpish(a, b, s)
    return tuple(x + (y - x) * s for x, y in zip(a, b))


def to_game(p):
    # glTF of the Unreal-Godot export: +Y up, facing +Z, +X to the left. The game: +X forward, +Y left, +Z up.
    return (p[2] * U, p[0] * U, p[1] * U)


def main():
    cache = sys.argv[1]
    for lib, names in CLIPS.items():
        js, binc = glb(os.path.join(cache, FILES[lib]))
        nodes = js['nodes']
        parent = {}
        for i, n in enumerate(nodes):
            for c in n.get('children', []):
                parent[c] = i
        byname = {n.get('name'): i for i, n in enumerate(nodes)}
        anims = {a['name']: a for a in js['animations']}
        print(f'#### {lib}: {len(anims)} clips in {os.path.basename(FILES[lib])}')
        for name in names:
            a = anims.get(name)
            if a is None:
                print(f'== {name}: not in the library')
                continue
            chans = {}
            end = 0.0
            for ch in a['channels']:
                smp = a['samplers'][ch['sampler']]
                times = accessor(js, binc, smp['input'])
                vals = accessor(js, binc, smp['output'])
                end = max(end, times[-1])
                chans[(ch['target']['node'], ch['target']['path'])] = (times, vals)

            def world(i, t, cache_):
                if i in cache_:
                    return cache_[i]
                n = nodes[i]
                tr = n.get('translation', (0, 0, 0))
                ro = n.get('rotation', (0, 0, 0, 1))
                if (i, 'translation') in chans:
                    tr = sample(*chans[(i, 'translation')], t, False)
                if (i, 'rotation') in chans:
                    ro = sample(*chans[(i, 'rotation')], t, True)
                if i in parent:
                    pp, pq = world(parent[i], t, cache_)
                    p = tuple(x + y for x, y in zip(pp, qrot(pq, tr)))
                    q = qmul(pq, ro)
                else:
                    p, q = tuple(tr), tuple(ro)
                cache_[i] = (p, q)
                return p, q

            print(f'\n== {name} ({lib}): {end:.2f} s')
            prev = None
            k = 0
            peak = (0.0, 0.0)
            while k / 30.0 <= end + 1e-6:
                t = k / 30.0
                c = {}
                pts = {w: to_game(world(byname[n], t, c)[0]) for w, n in WATCH.items()}
                hr = pts['hand_r']
                pv = pts['pelvis']
                v = 0.0 if prev is None else math.dist(hr, prev) * 30.0
                prev = hr
                if v > peak[1]:
                    peak = (t, v)
                b = math.degrees(math.atan2(hr[1] - pv[1], hr[0] - pv[0]))
                print(f'  t {t:4.2f}: hand_r ({hr[0]:6.1f},{hr[1]:6.1f},{hr[2]:6.1f}) v {v:5.0f} b {b:6.1f} | hand_l '
                      f'({pts["hand_l"][0]:6.1f},{pts["hand_l"][1]:6.1f},{pts["hand_l"][2]:6.1f}) | foot_r '
                      f'({pts["foot_r"][0]:6.1f},{pts["foot_r"][1]:6.1f},{pts["foot_r"][2]:6.1f}) | head z {pts["head"][2]:5.1f} '
                      f'| pelvis ({pv[0]:6.1f},{pv[1]:6.1f},{pv[2]:6.1f})')
                k += 1
            print(f'  the right hand fastest at {peak[0]:.2f} s ({peak[1]:.0f} u/s)')


if __name__ == '__main__':
    main()
