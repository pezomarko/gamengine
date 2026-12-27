"""A7 (2026-12-24): the SOLVE places of the draft's seven keyed clips solved on his own skeleton. A
key is the base clip's own rotation of a bone times the turn the key adds (so a key never sets a
bone to the bind pose), or an arm found by a7_arms.py's search for targets: the sword's grip and
the blade's line, the shield's centre and its face, a fist, the musket's muzzle and the left hand
at it. Writes WORK/solved/<clip>-k.json (merged by a7_write.py like an arm's keys). Read-only on
the repository.

    python3 -I a7_keys.py ROOT WORK CLIP [CLIP ...]
"""
import json
import math
import os
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_arms  # noqa: E402
import a7_fk  # noqa: E402
import a7_rows  # noqa: E402

F = a7_fk.F
B = a7_fk.B
FPS = 30
SOLVED = 'cache/art-work/A7/solved'
MUZZLE = (1.0, 33.9, 1.3)


def unit(v):
    n = math.sqrt(sum(c * c for c in v)) or 1.0
    return tuple(c / n for c in v)


def turned(q, text, rows):
    return F.qnorm(F.qmul(q, rows.turns(text)))


class Keys:
    def __init__(self, root, work, key, row):
        self.root, self.key = root, key
        self.body = a7_fk.Soldier(root)
        self.rows = a7_rows.Rows(root, work)
        self.row = dict(row)
        self.row.pop('pose', None)
        self.base = self.rows.frames(self.row)
        self.keys = {}          # frame -> {bone: quat or [x, y, z]}

    def own(self, f, bone):
        return self.base[f][0][B[bone]]

    def set(self, t, bone, q):
        self.keys.setdefault(int(round(t * FPS)), {})[bone] = q

    def frames_now(self):
        texts = {f / FPS: {b: (a7_rows.text_of(q, 1) if b != 'offset' else q) for b, q in bones.items()}
                 for f, bones in self.keys.items()}
        row = dict(self.row)
        row['pose'] = [dict({'at': t}, **b) for t, b in sorted(texts.items())]
        return self.rows.frames(row), row

    def solve_arm(self, t, side, targets, start=None, weight=1.0):
        """The arm at a key time, its targets reached on the pose the other keys give."""
        f = int(round(t * FPS))
        frames, row = self.frames_now()
        s = a7_arms.Solver(self.body, self.rows, row, side, sword=targets.get('sword', True),
                           shield=targets.get('shield', True))
        s.base = frames
        bones = a7_arms.ARM[side]
        ref = [frames[f][0][B[b]] for b in bones] if start is None else start

        def target(solver, f2, arm, sk, st):
            c = {}
            ar, al = F.attach_right(self.body.piv, sk), F.attach_left(self.body.piv, sk)
            if 'GRIP' in targets:
                c['grip'] = 4.0 * weight * math.dist(F.m_pt(ar, (0, 0, 0)), targets['GRIP']) ** 2
            if 'DIR' in targets:
                d = unit(tuple(a - b for a, b in zip(F.m_pt(ar, a7_fk.TIP), F.m_pt(ar, (0, 0, 0)))))
                c['dir'] = 200.0 * weight * (1 - sum(x * y for x, y in zip(d, unit(targets['DIR']))))
            if 'SHIELD' in targets:
                c['shield_at'] = 4.0 * weight * math.dist(F.m_pt(al, a7_fk.SHIELD_C), targets['SHIELD']) ** 2
            if 'NORMAL' in targets:
                n = F.m_dir(al, (0.0, 0.0, 1.0))
                c['normal'] = 200.0 * weight * (1 - sum(x * y for x, y in zip(n, unit(targets['NORMAL']))))
            if 'FIST_R' in targets:
                c['fist_r'] = 4.0 * weight * math.dist(self.body.at(sk, 'prop_r'), targets['FIST_R']) ** 2
            if 'FIST_L' in targets:
                c['fist_l'] = 4.0 * weight * math.dist(self.body.at(sk, 'prop_l'), targets['FIST_L']) ** 2
            if 'MUZZLE_DIR' in targets:
                m0, m1 = F.m_pt(ar, (1.0, 0.0, 1.3)), F.m_pt(ar, MUZZLE)
                d = unit(tuple(a - b for a, b in zip(m1, m0)))
                c['muzzle'] = 200.0 * weight * (1 - sum(x * y for x, y in zip(d, unit(targets['MUZZLE_DIR']))))
            if 'BUTT' in targets:
                c['butt'] = 2.0 * weight * math.dist(F.m_pt(ar, (1.0, -12.0, 0.0)), targets['BUTT']) ** 2
            return c

        s.target = target
        arm, cost = s.search(f, ref, ref, steps=(24.0, 12.0, 6.0, 3.0, 1.5, 0.75), sweeps=4)
        total, parts = s.cost(f, arm, ref, parts=True)
        print(f'  {self.key} {t:.2f} {side}: cost {total:.2f} ' + ' '.join(f'{k} {v:.2f}' for k, v in parts.items() if v > 0.01))
        for b, q in zip(bones, arm):
            self.set(t, b, q)
        return arm

    def points(self, t):
        frames, _ = self.frames_now()
        rot, off = frames[int(round(t * FPS))]
        return self.body.points(list(rot) + [(0, 0, 0, 1)] * 3, tuple(x * self.body.hips_z for x in off))

    def write(self):
        texts = {}
        for f, bones in sorted(self.keys.items()):
            texts[f'{f / FPS:.4f}'] = {b: (a7_rows.text_of(q, 1) if b != 'offset' else [round(x, 4) for x in q])
                                     for b, q in bones.items()}
        path = os.path.join(SOLVED, f'{self.key}-k.json')
        json.dump({'clip': self.key, 'side': 'k', 'keys': texts}, open(path, 'w'), indent=1)
        print('wrote', path, len(texts), 'keys')


def idle_arm(body, clip, side):
    g = body.clip(clip).frames[0][0]
    return [g[B[b]] for b in a7_arms.ARM[side]]


def lunge(k):
    """The Thrust: from the armed idle the fist drawn back beside his ribs, the blade levelled
    ahead, the chest turned to his right (the shield shoulder leads); at the strike the fist going
    forward, the blade level; out at 0.27; back to the armed idle."""
    rows, n = k.rows, len(k.base)
    for t, dz in ((0.0, 0), (0.0667, -9), (0.1333, -9), (0.2, -3), (0.3, 0), (0.6, 0), ((n - 1) / FPS, 0)):
        f = int(round(t * FPS))
        for b in ('spine', 'chest'):
            k.set(t, b, turned(k.own(f, b), f'rz({dz})', rows))
    arm0 = idle_arm(k.body, 'idle_blade', 'r')
    for b, q in zip(a7_arms.ARM['r'], arm0):
        k.set(0.0, b, q)
        k.set((n - 1) / FPS, b, q)
    # Drawn back fast (by 0.07 s of the clip) and held to the strike, so that the first drawn
    # frames of the wind-up already show it.
    k.solve_arm(0.0667, 'r', {'GRIP': (-5.0, -13.0, 36.0), 'DIR': (1.0, 0.08, 0.06)}, start=arm0)
    k.solve_arm(0.1333, 'r', {'GRIP': (-6.0, -13.0, 36.5), 'DIR': (1.0, 0.08, 0.06)})
    k.solve_arm(0.2, 'r', {'GRIP': (10.0, -8.0, 41.0), 'DIR': (1.0, 0.06, 0.06)})
    k.solve_arm(0.2667, 'r', {'GRIP': (21.0, -6.0, 43.0), 'DIR': (1.0, 0.0, 0.0)})
    k.solve_arm(0.3, 'r', {'GRIP': (21.0, -6.0, 42.5), 'DIR': (1.0, 0.0, -0.02)})
    k.solve_arm(0.5, 'r', {'GRIP': (14.0, -8.0, 39.0), 'DIR': (1.0, 0.0, 0.25)}, weight=0.5)
    k.solve_arm(0.7333, 'r', {'GRIP': (6.0, -11.0, 35.0), 'DIR': (0.6, 0.0, 0.8)}, weight=0.5)


def bash_drawn(k):
    """The Shield Bash: the shield cocked back and up beside his left shoulder by the strike, its
    face turned forward, the chest turned to his left; driven forward to before his chest after
    it, the face straight ahead; the library's own from the rest mark on."""
    rows, n = k.rows, len(k.base)
    for t, dz in ((0.0, 0), (0.0667, 12), (0.1, 12), (0.1333, 8), (0.2, -5), (0.2667, 0), (0.5, 0), ((n - 1) / FPS, 0)):
        f = int(round(t * FPS))
        for b in ('spine', 'chest'):
            k.set(t, b, turned(k.own(f, b), f'rz({dz})', rows))
    for t in (0.0, 0.2667, 0.3667, 0.5, 0.6333, (n - 1) / FPS):
        f = int(round(t * FPS))
        for b in a7_arms.ARM['l']:
            k.set(t, b, k.own(f, b))
    k.solve_arm(0.0667, 'l', {'SHIELD': (0.0, 14.0, 42.0), 'NORMAL': (0.55, 0.83, 0.0)})
    k.solve_arm(0.1, 'l', {'SHIELD': (-1.0, 14.0, 42.0), 'NORMAL': (0.55, 0.83, 0.0)})
    k.solve_arm(0.1333, 'l', {'SHIELD': (3.0, 10.0, 41.5), 'NORMAL': (0.8, 0.6, 0.0)})
    k.solve_arm(0.2, 'l', {'SHIELD': (16.0, -2.0, 40.0), 'NORMAL': (1.0, 0.0, 0.0)}, start=[k.own(6, b) for b in a7_arms.ARM['l']])


def punch_drawn(k):
    """The Fists: the right fist drawn back to his chin in the wind-up, the chest turned to his
    right; the library's own cross from the strike."""
    rows, n = k.rows, len(k.base)
    for t, dz in ((0.0, 0), (0.1333, -6), (0.2, 0), (0.3, 0), ((n - 1) / FPS, 0)):
        f = int(round(t * FPS))
        for b in ('spine', 'chest'):
            k.set(t, b, turned(k.own(f, b), f'rz({dz})', rows))
    for t in (0.0, 0.2, 0.2333, 0.2667, 0.3, 0.4, 0.5333, 0.6667, 0.8, (n - 1) / FPS):
        f = int(round(t * FPS))
        for b in a7_arms.ARM['r']:
            k.set(t, b, k.own(f, b))
    p = k.points(0.1333)
    lib = p['FIST_R']
    k.solve_arm(0.1333, 'r', {'FIST_R': (lib[0] - 5.0, lib[1] + 1.0, lib[2] + 2.5), 'sword': False})


def hit_heavy(k):
    """The heavy flinch (laid over any stance): the chest and head thrown back, the arms out and
    up, the body a little down; the idle's own pose at 0.00 and at its end."""
    rows, n = k.rows, len(k.base)
    turn = {'spine': 'ry(-6)', 'chest': 'ry(-8)', 'head': 'ry(-14)', 'upper_arm_r': 'rx(-25)', 'upper_arm_l': 'rx(25)'}
    for t, w in ((0.0, 0.0), (0.0667, 1.0), (0.1333, 1.0), ((n - 1) / FPS, 0.0)):
        f = int(round(t * FPS))
        for b, text in turn.items():
            ang = float(text[3:-1]) * w
            k.set(t, b, turned(k.own(f, b), f'{text[:2]}({ang})', rows))
    for t, z in ((0.0, 0.0), (0.0667, -0.033), (0.1333, -0.033), ((n - 1) / FPS, 0.0)):
        k.set(t, 'offset', [0.0, 0.0, z])


def shield_jolt(k):
    """A blow blocked: the shield jolted 3 u nearer his chest and tipped 8 deg back at 0.03 s,
    back by the end (laid over the guard: what moves is what counts)."""
    rows, n = k.rows, len(k.base)
    for t in (0.0, (n - 1) / FPS):
        f = int(round(t * FPS))
        for b in ('forearm_l', 'hand_l', 'chest'):
            k.set(t, b, k.own(f, b))
    f = 1
    p0 = k.body.points(list(k.base[f][0]) + [(0, 0, 0, 1)] * 3, tuple(x * k.body.hips_z for x in k.base[f][1]))
    chest = p0['chest']
    want = tuple(a + 3.0 * d for a, d in zip(p0['SHIELD'], unit(tuple(c - s for c, s in zip(chest, p0['SHIELD'])))))
    k.set(1 / FPS, 'hand_l', turned(k.own(f, 'hand_l'), 'ry(-8)', rows))
    k.set(1 / FPS, 'chest', turned(k.own(f, 'chest'), 'ry(-3)', rows))
    # The forearm brought in about the elbow: the turn whose shield is nearest 3 u nearer.
    best = None
    for a in range(-30, 31):
        q = turned(k.own(f, 'forearm_l'), f'rz({a})', rows)
        k.set(1 / FPS, 'forearm_l', q)
        d = math.dist(k.points(1 / FPS)['SHIELD'], want)
        if best is None or d < best[0]:
            best = (d, a, q)
    k.set(1 / FPS, 'forearm_l', best[2])
    print(f'  shield_jolt: forearm rz({best[1]}) puts the shield {best[0]:.1f} u from 3 u nearer his chest')


def shot_kick(k):
    """The musket's kick after its tick: the arms back, the muzzle tipped up, the head back; the
    aim again by the end."""
    rows, n = k.rows, len(k.base)
    for t in (0.0, (n - 1) / FPS):
        f = int(round(t * FPS))
        for b in ('upper_arm_r', 'forearm_r', 'hand_r', 'head'):
            k.set(t, b, k.own(f, b))
    f = 1
    k.set(1 / FPS, 'head', turned(k.own(f, 'head'), 'ry(-2)', rows))
    p = k.points(1 / FPS)
    ar = p['ar']
    m0, m1 = F.m_pt(ar, (1.0, 0.0, 1.3)), F.m_pt(ar, MUZZLE)
    d = unit(tuple(a - b for a, b in zip(m1, m0)))
    up = math.radians(8)
    horiz = math.sqrt(d[0] ** 2 + d[1] ** 2) or 1.0
    el = math.atan2(d[2], horiz) + up
    want_dir = (d[0] / horiz * math.cos(el), d[1] / horiz * math.cos(el), math.sin(el))
    grip = F.m_pt(ar, (0, 0, 0))
    k.solve_arm(1 / FPS, 'r', {'GRIP': (grip[0] - 3.0, grip[1], grip[2] + 0.5), 'MUZZLE_DIR': want_dir, 'sword': False, 'shield': True})
    # The left hand stays where the aim holds it: the barrel slides back through it in the
    # recoil (moved with the grip, the shield on that forearm went into the right hand).


def reload_musket(k):
    """The musket's reload as others see it: dipped, the muzzle up 50 deg with the butt at his
    right hip; the left hand to the belt for a cartridge and to the muzzle; three strokes of the
    ramrod; levelled; the aim."""
    rows, n = k.rows, len(k.base)
    for t in (0.0, (n - 1) / FPS):
        f = int(round(t * FPS))
        for b in ('upper_arm_r', 'forearm_r', 'hand_r', 'upper_arm_l', 'forearm_l', 'hand_l'):
            k.set(t, b, k.own(f, b))
    k.solve_arm(0.3, 'r', {'MUZZLE_DIR': (0.35, 0.05, 0.94), 'BUTT': (7.0, -3.0, 28.0), 'sword': False, 'shield': False})
    up = [k.keys[9][b] for b in a7_arms.ARM['r']]
    for t in (2.3,):
        for b, q in zip(a7_arms.ARM['r'], up):
            k.set(t, b, q)
    p = k.points(0.3)
    # The muzzle (33.9 u out) is beyond his left hand's reach (17.9 u from the shoulder) with
    # the musket up and its butt at his hip (the draft's): the musket is held upright before his
    # middle, its butt at his belly, and the strokes are made on the barrel between 25 % and 50 %
    # of the way from the grip to the muzzle.
    grip, muzzle = F.m_pt(p['ar'], (1.0, 0.0, 1.3)), F.m_pt(p['ar'], MUZZLE)
    at = tuple(g + 0.25 * (m - g) for g, m in zip(grip, muzzle))
    over = tuple(g + 0.50 * (m - g) for g, m in zip(grip, muzzle))
    print('  reload: the barrel at 25 %', a7_fk.fmt(at), 'at 50 %', a7_fk.fmt(over), 'the muzzle', a7_fk.fmt(muzzle),
          'the left shoulder', a7_fk.fmt(p['upper_arm_l']))
    for t, place in ((0.3, at), (0.5, (6.0, 9.0, 30.0)), (0.7, at), (0.9, over), (1.1, at), (1.3, over), (1.5, at),
                     (1.7, over), (2.1, at)):
        k.solve_arm(t, 'l', {'FIST_L': place}, weight=1.0)
    f = int(round(2.6 * FPS))
    for b in a7_arms.ARM['r'] + a7_arms.ARM['l']:
        k.set(2.6, b, k.own(f, b))


TASKS = {'lunge': lunge, 'bash_drawn': bash_drawn, 'punch_drawn': punch_drawn, 'hit_heavy': hit_heavy,
         'shield_jolt': shield_jolt, 'shot_kick': shot_kick, 'reload_musket': reload_musket}


def main():
    root, work = sys.argv[1], sys.argv[2]
    table = {c['key']: c for c in tomllib.load(open(os.path.join(root, 'assets/content/anims.toml'), 'rb'))['clip']}
    for key in sys.argv[3:]:
        print('==', key)
        k = Keys(root, work, key, table[key])
        TASKS[key](k)
        k.write()


if __name__ == '__main__':
    main()
