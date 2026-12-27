"""Where each blow's blade passes through its own arc (A6, 2026-12-24): for every sword clip of his
kit, the tip's bearing (0 ahead, + to his left), height and reach from his centre line at 1/120 s of
clip time through [strike - 0.05, rest + 0.05], and the moments it enters and leaves the row's arc;
from them the numbers the reach crescent of SOLDIER-KIT.md 2.2 is drawn with. Baked clips are posed
on his own body (fkbase.py); the two new rows are estimated on the library's skeleton with his
T-pose offsets (library_tip.py's method, within about 2 u of his body on `slash` and `cut`).

    python3 -I sweep_check.py ART_CACHE EXTRACT > sweep_check.txt
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fkbase import gmm, B, skin, attach_right, m_pt, load_root, clip, fmt  # noqa: E402
import library_clips as L  # noqa: E402
from library_tip import qconj  # noqa: E402
from fkbase import grip_right  # noqa: E402

TIP, BASE = (31.2, 0.0, 0.0), (6.5, 0.0, 0.0)
# (ability, arc half-angle, reach, clip key or library source, strike, rest, cut start)
BLOWS = [
    ('sword (slash)', 45, 72, 'slash', None, None, 0.0),
    ('sword_2 today (cut)', 55, 76, 'cut', None, None, 0.0),
    ('sword_2 proposed (backcut: Sword_Regular_B)', 55, 76, ('UAL2', 'Sword_Regular_B'), 0.20, 0.30, 0.0),
    ('sword_3 today (smash)', 35, 80, 'smash', None, None, 0.0),
    ('sword_3 proposed (cut)', 35, 80, 'cut', None, None, 0.0),
    ('overhead (smash)', 30, 80, 'smash', None, None, 0.0),
    ('thrust (stab)', 15, 84, 'stab', None, None, 0.0),
    ('break_armor today (slash)', 30, 80, 'slash', None, None, 0.0),
    ('break_armor proposed (round_cut: Sword_Regular_C from 0.23)', 30, 80, ('UAL2', 'Sword_Regular_C'), 0.60, 0.70, 0.23),
    ('illusion_slash proposed (wave_cut: slash, strike 0.25)', 45, 72, 'slash', 0.25, 0.33, 0.0),
]


class Library:
    def __init__(self, cache, lib, name, tip_rest):
        js, binc = L.glb(os.path.join(cache, L.FILES[lib]))
        self.nodes = js['nodes']
        self.parent = {}
        for i, n in enumerate(self.nodes):
            for c in n.get('children', []):
                self.parent[c] = i
        by = {n.get('name'): i for i, n in enumerate(self.nodes)}
        self.hand, self.pelvis, self.chest = by['hand_r'], by['pelvis'], by['spine_03']
        a = {x['name']: x for x in js['animations']}[name]
        self.chans = {}
        for ch in a['channels']:
            smp = a['samplers'][ch['sampler']]
            self.chans[(ch['target']['node'], ch['target']['path'])] = (L.accessor(js, binc, smp['input']), L.accessor(js, binc, smp['output']))
        self.rest_q = self.rest(self.hand)[1]
        self.tip_gl = (tip_rest[1] / L.U, tip_rest[2] / L.U, tip_rest[0] / L.U)

    def rest(self, i):
        n = self.nodes[i]
        tr, ro = n.get('translation', (0, 0, 0)), n.get('rotation', (0, 0, 0, 1))
        if i in self.parent:
            pp, pq = self.rest(self.parent[i])
            return tuple(x + y for x, y in zip(pp, L.qrot(pq, tr))), L.qmul(pq, ro)
        return tuple(tr), tuple(ro)

    def world(self, i, t, c):
        if i in c:
            return c[i]
        n = self.nodes[i]
        tr, ro = n.get('translation', (0, 0, 0)), n.get('rotation', (0, 0, 0, 1))
        if (i, 'translation') in self.chans:
            tr = L.sample(*self.chans[(i, 'translation')], t, False)
        if (i, 'rotation') in self.chans:
            ro = L.sample(*self.chans[(i, 'rotation')], t, True)
        if i in self.parent:
            pp, pq = self.world(self.parent[i], t, c)
            out = (tuple(x + y for x, y in zip(pp, L.qrot(pq, tr))), L.qmul(pq, ro))
        else:
            out = (tuple(tr), tuple(ro))
        c[i] = out
        return out

    def tip(self, t):
        c = {}
        hp, hq = self.world(self.hand, t, c)
        dq = L.qmul(hq, qconj(self.rest_q))
        tip = L.to_game(tuple(hp[k] + L.qrot(dq, self.tip_gl)[k] for k in range(3)))
        ch = L.to_game(self.world(self.chest, t, c)[0])
        return tip, ch


def main():
    cache, root = sys.argv[1], sys.argv[2]
    rows = load_root(root)
    m = gmm(os.path.join(root, 'assets/built/content/avatars/striker.gmm'))
    piv, mask = m['pivots'], m['mask']
    hips_z = piv[B['hips']][2]
    off = tuple(piv[B['prop_r']][i] - piv[B['hand_r']][i] for i in range(3))
    tip_rest = tuple(off[i] + m_pt(grip_right(), TIP)[i] for i in range(3))
    print('Bearing: 0 ahead, + to his left (his chest the centre); reach: from his centre line, horizontally.')
    for name, half, reach, src, strike, rest, cut0 in BLOWS:
        if isinstance(src, tuple):
            lib = Library(cache, src[0], src[1], tip_rest)
            s, r = strike - cut0, rest - cut0
            path = lambda t, lib=lib, cut0=cut0: lib.tip(t + cut0)
        else:
            c = clip(root, rows, src)
            s = strike if strike is not None else c.strike
            r = rest if rest is not None else c.rest

            def path(t, c=c):
                rot, o = c.sample(t, hips_z)
                sk = skin(piv, mask, rot, o)
                return m_pt(attach_right(piv, sk), TIP), m_pt(sk[B['chest']], piv[B['chest']])
        print(f'\n== {name}: arc +-{half} deg, reach {reach}; strike {s:.2f}, rest {r:.2f} (clip seconds)')
        samples = []
        t = max(0.0, s - 0.06)
        while t <= r + 0.08 + 1e-9:
            tip, ch = path(t)
            b = math.degrees(math.atan2(tip[1] - ch[1], tip[0] - ch[0]))
            out = math.hypot(tip[0] - ch[0], tip[1] - ch[1])
            samples.append((t, b, tip[2], out, tip))
            t += 1 / 120
        inside = [x for x in samples if abs(x[1]) <= half and x[0] >= s - 0.005 and x[0] <= r + 0.04]
        for t, b, z, out, tip in samples[::2]:
            mark = ' <- strike' if abs(t - s) < 1 / 240 else (' <- rest' if abs(t - r) < 1 / 240 else '')
            flag = ' in the arc' if abs(b) <= half else ''
            print(f'  {t:5.3f}: tip {fmt(tip)} bearing {b:6.1f} height {z:5.1f} out {out:5.1f}{flag}{mark}')
        if inside:
            first, last = inside[0], inside[-1]
            print(f'  in the arc from {first[0]:.3f} (bearing {first[1]:.0f}, height {first[2]:.0f}) to {last[0]:.3f} '
                  f'(bearing {last[1]:.0f}, height {last[2]:.0f}); tip out {min(x[3] for x in inside):.0f} to {max(x[3] for x in inside):.0f} u; '
                  f'it sweeps {"to his left (right to left)" if last[1] > first[1] else "to his right (left to right)"}')
        else:
            print('  the tip never passes inside the arc between the strike and the rest')


if __name__ == '__main__':
    main()
