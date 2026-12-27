"""The sword's tip through a library clip, estimated on the library's own skeleton (A6, 2026-12-24):
the hand's world rotation relative to its bind pose (the rig's T-pose, MODELS.md 9.1), applied to
the Soldier's own T-pose offset of the sword (his prop_r pivot from his hand_r pivot, the right grip,
the tip at (31.2, 0, 0) of the sword's built mesh). Read-only.

    python3 -I library_tip.py ART_CACHE EXTRACT CLIP [CLIP ...]

Checked against blade_fk.py on his own body for `slash` (Sword_Regular_A + _Rec): see the first
lines of library_tip.txt.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import library_clips as L  # noqa: E402
from fkbase import gmm, B, grip_right, m_pt, fmt  # noqa: E402

TIP = (31.2, 0.0, 0.0)


def qconj(q):
    return (-q[0], -q[1], -q[2], q[3])


def gl_to_game_vec(v):
    return (v[2], v[0], v[1])


def main():
    cache, root = sys.argv[1], sys.argv[2]
    names = sys.argv[3:]
    m = gmm(os.path.join(root, 'assets/built/content/avatars/striker.gmm'))
    piv = m['pivots']
    off = tuple(piv[B['prop_r']][i] - piv[B['hand_r']][i] for i in range(3))
    g = grip_right()
    tip_rest = tuple(off[i] + m_pt(g, TIP)[i] for i in range(3))   # from the hand pivot, his T-pose
    print(f'his T-pose: the tip {fmt(tip_rest)} from his hand pivot; the hand pivot {fmt(piv[B["hand_r"]])}')
    for lib in ('UAL1', 'UAL2'):
        js, binc = L.glb(os.path.join(cache, L.FILES[lib]))
        nodes = js['nodes']
        parent = {}
        for i, n in enumerate(nodes):
            for c in n.get('children', []):
                parent[c] = i
        byname = {n.get('name'): i for i, n in enumerate(nodes)}
        anims = {a['name']: a for a in js['animations']}
        hand = byname['hand_r']
        pelvis = byname['pelvis']

        def rest_world(i):
            n = nodes[i]
            tr = n.get('translation', (0, 0, 0))
            ro = n.get('rotation', (0, 0, 0, 1))
            if i in parent:
                pp, pq = rest_world(parent[i])
                return tuple(x + y for x, y in zip(pp, L.qrot(pq, tr))), L.qmul(pq, ro)
            return tuple(tr), tuple(ro)

        hp_rest, hq_rest = rest_world(hand)
        for name in names:
            a = anims.get(name)
            if a is None:
                continue
            chans = {}
            end = 0.0
            for ch in a['channels']:
                smp = a['samplers'][ch['sampler']]
                times = L.accessor(js, binc, smp['input'])
                vals = L.accessor(js, binc, smp['output'])
                end = max(end, times[-1])
                chans[(ch['target']['node'], ch['target']['path'])] = (times, vals)

            def world(i, t, c):
                if i in c:
                    return c[i]
                n = nodes[i]
                tr = n.get('translation', (0, 0, 0))
                ro = n.get('rotation', (0, 0, 0, 1))
                if (i, 'translation') in chans:
                    tr = L.sample(*chans[(i, 'translation')], t, False)
                if (i, 'rotation') in chans:
                    ro = L.sample(*chans[(i, 'rotation')], t, True)
                if i in parent:
                    pp, pq = world(parent[i], t, c)
                    out = (tuple(x + y for x, y in zip(pp, L.qrot(pq, tr))), L.qmul(pq, ro))
                else:
                    out = (tuple(tr), tuple(ro))
                c[i] = out
                return out

            print(f'\n== {name} ({lib}): {end:.2f} s; the tip estimated (units, his feet frame), its speed, its bearing about the pelvis')
            prev = None
            k = 0
            while k / 30.0 <= end + 1e-6:
                t = k / 30.0
                c = {}
                hp, hq = world(hand, t, c)
                pv, _ = world(pelvis, t, c)
                dq = L.qmul(hq, qconj(hq_rest))          # the hand's turn from its bind pose (glTF axes)
                # his tip offset in glTF axes: game (x, y, z) = gl (z, x, y), so gl = (y, z, x)
                tr_gl = (tip_rest[1] / L.U, tip_rest[2] / L.U, tip_rest[0] / L.U)
                tip_gl = tuple(hp[i] + L.qrot(dq, tr_gl)[i] for i in range(3))
                tip = L.to_game(tip_gl)
                hand_g = L.to_game(hp)
                pel = L.to_game(pv)
                v = 0.0 if prev is None else math.dist(tip, prev) * 30.0
                prev = tip
                b = math.degrees(math.atan2(tip[1] - pel[1], tip[0] - pel[0]))
                print(f'  {t:4.2f}: tip {fmt(tip)} v {v:5.0f} b {b:6.1f} | hand {fmt(hand_g)}')
                k += 1


if __name__ == '__main__':
    main()
