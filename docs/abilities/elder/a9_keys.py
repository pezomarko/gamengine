"""A9 (2026-12-25): the SOLVE places of the Elder's nine clips (drafts/abilities/elder/clips.toml, A8)
solved on her own skeleton (a9_solve.py), every frame then checked against her skinned mesh and the
props (a9_clash.py) and keys added where the eased path between two clear keys is not clear. A key is
written for a frame (its time on the frame). A torso key is the clip's own rotation of the bone times the
turn the key adds, so no key sets a bone to the bind pose. Writes WORK/solved/<clip>.json: the row's
`turn` and its keys (a9_write.py writes them into anims.toml). Read-only on the repository.

    python3 -I a9_keys.py ROOT WORK CLIP [CLIP ...]

WORK holds samples/ual1.json (the Blender samples of the library clips the rows use) and solved/.
"""
import json
import math
import os
import sys
import time

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'soldier'))
import a9_fk  # noqa: E402
import a9_clash  # noqa: E402
import a9_solve  # noqa: E402
import a9_spec  # noqa: E402
import a7_rows  # noqa: E402

F = a9_fk.F
B = a9_fk.B
FPS = 30
ARM = a9_solve.ARM
LEGS = ('thigh_l', 'shin_l', 'foot_l', 'thigh_r', 'shin_r', 'foot_r')


def unit(v):
    return a9_fk.unit(v)


class Ctx:
    def __init__(self, root, work):
        self.root, self.work = root, work
        self.body = a9_fk.Elder(root)
        self.rows = a7_rows.Rows(root, os.path.join(work, 'samples'))
        self.solved = os.path.join(work, 'solved')
        os.makedirs(self.solved, exist_ok=True)

    def load(self, key):
        path = os.path.join(self.solved, key + '.json')
        return json.load(open(path)) if os.path.isfile(path) else None


class Clip:
    def __init__(self, ctx, key):
        self.ctx, self.key = ctx, key
        self.spec = next(c for c in a9_spec.CLIPS if c['key'] == key)
        self.turn = {}          # bone -> text
        self.keys = {}          # frame -> {bone: quat, or 'offset': [x, y, z]}
        self.log = []

    def row(self, with_keys=True):
        r = {k: v for k, v in self.spec.items() if k in ('key', 'source', 'cut', 'mirror', 'point', 'loop')}
        if self.turn:
            r['turn'] = dict(self.turn)
        if with_keys and self.keys:
            pose = []
            for f in sorted(self.keys):
                k = {'at': f / FPS}
                for b, q in self.keys[f].items():
                    k[b] = q if b == 'offset' else a7_rows.text_of(q, 1)
                pose.append(k)
            r['pose'] = pose
        return r

    def frames(self, with_keys=True):
        return self.ctx.rows.frames(self.row(with_keys))

    def base(self):
        return self.frames(with_keys=False)

    def n(self):
        return len(self.base())

    def set(self, t, bone, q):
        self.keys.setdefault(int(round(t * FPS)), {})[bone] = q

    def set_arm(self, t, side, arm):
        for b, q in zip(ARM[side], arm):
            self.set(t, b, q)

    def points(self, f, frames=None):
        frames = frames or self.frames()
        return self.ctx.body.frame_points(frames[f])

    def solve(self, t, side, targets, start=None, wand=True, book=True, clear=1.0):
        f = int(round(t * FPS))
        frames = self.frames()
        arm = a9_solve.Arm(self.ctx.body, frames, side, wand=wand, book=book, clear=clear)
        st = start or arm.own_arm(f)
        q, total, parts = arm.solve(f, st, targets)
        line = a9_solve.report(f'  {self.key} {f / FPS:.4f} {side}', total, parts)
        print(line, flush=True)
        self.log.append(line)
        self.set_arm(f / FPS, side, q)
        return q

    def check(self, margin=0.0, wand=True, book=True, quiet=False):
        return a9_clash.run(self.ctx.body, self.frames(), FPS, self.key, margin, book=book, wand=wand, quiet=quiet)

    def mend(self, side, wand=True, book=True, rounds=3, clear=0.8):
        """Frames that meet her get a key of their own: the arm solved there to keep its prop where the eased
        path puts it, out of her."""
        mine = (lambda s: 'book' in s) if side == 'l' else \
            (lambda s: 'wand_in' in s or 'wand_through' in s or 'wand in the book' in s)
        for rnd in range(rounds):
            bad = [(t, s) for t, s in self.check(0.0, wand, book, quiet=True) if mine(s)]
            print(f'  {self.key}: round {rnd}: {len(bad)} frames meet her at margin 0 by the {side} arm\'s prop', flush=True)
            if not bad:
                return
            frames = self.frames()
            for t, s in bad:
                f = int(round(t * FPS))
                p = self.ctx.body.frame_points(frames[f])
                targets = {'w': 0.3, 'clear': clear}
                if side == 'l':
                    targets.update({'BOOK': p['BOOK'], 'BOOK_N': p['BOOK_N']})
                else:
                    targets.update({'TIP': p['TIP'], 'DIR': p['WAND_DIR']})
                print(f'   {t:.2f}: {s}')
                self.solve(f / FPS, side, targets, wand=wand, book=book, clear=clear)

    def elbows(self, side, wand=True, book=True, rounds=2, most_off=30.0):
        """Frames where the eased path bends an elbow backwards (past -5 deg) or off its hinge by more than
        `most_off` get a key of their own, solved to keep the prop where the path puts it."""
        for rnd in range(rounds):
            frames = self.frames()
            bad = []
            for f, (rot, off) in enumerate(frames):
                off_hinge, flex, _, _, _ = a9_solve.joints(rot[B[ARM[side][1]]], rot[B[ARM[side][2]]], side)
                if flex < -5.0 or off_hinge > most_off:
                    bad.append((f, flex, off_hinge))
            print(f'  {self.key}: elbows round {rnd}: {len(bad)} frames of the {side} arm out of a hinge\'s range', flush=True)
            if not bad:
                return
            for f, flex, off_hinge in bad:
                p = self.ctx.body.frame_points(frames[f])
                targets = {'w': 0.3}
                if side == 'l':
                    targets.update({'BOOK': p['BOOK'], 'BOOK_N': p['BOOK_N']})
                else:
                    targets.update({'TIP': p['TIP'], 'DIR': p['WAND_DIR']})
                print(f'   frame {f}: bend {flex:.0f}, off the hinge {off_hinge:.0f}')
                self.solve(f / FPS, side, targets, wand=wand, book=book, clear=0.8)

    def write(self, extra=None):
        out = {'clip': self.key, 'turn': self.turn,
               'keys': {f'{f / FPS:.4f}': {b: (q if b == 'offset' else a7_rows.text_of(q, 1)) for b, q in bones.items()}
                        for f, bones in sorted(self.keys.items())},
               'log': self.log}
        if extra:
            out.update(extra)
        path = os.path.join(self.ctx.solved, self.key + '.json')
        json.dump(out, open(path, 'w'), indent=1)
        print('wrote', path, len(out['keys']), 'keys', flush=True)


def turned(q, text, rows):
    return F.qnorm(F.qmul(q, rows.turns(text)))


def idle_arms(ctx):
    """idle_focus's arms (local rotations) and their anchors at its frame 0."""
    c = Clip(ctx, 'idle_focus')
    got = ctx.load('idle_focus')
    c.turn = dict(got['turn'])
    fr = c.frames()
    p = ctx.body.frame_points(fr[0])
    arms = {s: [fr[0][0][B[b]] for b in ARM[s]] for s in 'lr'}
    return arms, p


# ---------------------------------------------------------------- idle_focus

def idle_focus(ctx):
    """A constant turn of each upper arm and wrist (`turn`, every frame: the library's breath kept) that
    clears the book off her left thigh and the wand off her right, by at least `clear`, at every 5th frame
    of the loop, with the least turn off the idle's own (rx(+-13) on the upper arms)."""
    body, rows = ctx.body, ctx.rows
    c = Clip(ctx, 'idle_focus')
    c.turn = {'upper_arm_r': 'rx(13)', 'upper_arm_l': 'rx(-13)'}
    base = c.frames()
    n = len(base)
    sample = list(range(0, n, 5))
    res = {}
    for side, bones, wants in (('l', ('upper_arm_l', 'hand_l'), {'clear': 1.0}), ('r', ('upper_arm_r', 'hand_r'), {'clear': 1.0})):
        arm = a9_solve.Arm(body, base, side, wand=True, book=True, clear=1.0)
        own = {f: arm.own_arm(f) for f in sample}

        def total(ds):
            s = 0.0
            for f in sample:
                a = list(own[f])
                a[0] = F.qnorm(F.qmul(a[0], a9_solve.rotvec(ds[0])))
                a[2] = F.qnorm(F.qmul(a[2], a9_solve.rotvec(ds[1])))
                s += arm.cost(f, a, own[f], dict(wants, stay=3.0))
            return s / len(sample)

        ds = [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]
        best = total(ds)
        print(f'idle_focus {side}: before {best:.2f}', flush=True)
        for step in (8.0, 4.0, 2.0, 1.0, 0.5):
            for _ in range(4):
                improved = False
                for b in range(2):
                    for k in range(3):
                        for sgn in (1.0, -1.0):
                            trial = [list(d) for d in ds]
                            trial[b][k] += sgn * step
                            cst = total(trial)
                            if cst < best - 1e-6:
                                best, ds, improved = cst, trial, True
                if not improved:
                    break
        print(f'idle_focus {side}: after {best:.2f} turn {ds}', flush=True)
        q_up = F.qnorm(F.qmul(rows.turns('rx(-13)' if side == 'l' else 'rx(13)'), a9_solve.rotvec(ds[0])))
        q_hand = a9_solve.rotvec(ds[1])
        c.turn[bones[0]] = a7_rows.text_of(q_up, 1)
        if a9_solve.qangle(q_hand, (0, 0, 0, 1)) > 0.2:
            c.turn[bones[1]] = a7_rows.text_of(q_hand, 1)
        res[side] = ds
    bad = c.check(0.0, quiet=True)
    graze = c.check(0.4, quiet=True)
    p = body.frame_points(c.frames()[0])
    print(f'idle_focus: frames meeting her at margin 0: {len(bad)}, within 0.4 u: {len(graze)}; book {a9_fk.fmt(p["BOOK"])} '
          f'n {a9_fk.fmt(p["BOOK_N"], 5, 2)}; tip {a9_fk.fmt(p["TIP"])}', flush=True)
    c.write({'deltas': res})


# ---------------------------------------------------------------- the casts

def ends(c, idle_p, sides, t_end, wand=True, book=True, clear=1.0, start=None):
    """The clip's first and last keys: each arm solved to hold its prop where the carried idle holds it."""
    for t in (0.0, t_end):
        for side in sides:
            if side == 'l':
                tg = {'BOOK': idle_p['BOOK'], 'BOOK_N': idle_p['BOOK_N'], 'BOOK_UP': idle_p['BOOK_UP']}
            else:
                tg = {'TIP': idle_p['TIP'], 'DIR': idle_p['WAND_DIR']}
            c.solve(t, side, tg, start=(start or {}).get(side), wand=wand, book=book, clear=clear)


def wand_zap(ctx, key='wand_zap'):
    arms, ip = idle_arms(ctx)
    c = Clip(ctx, key)
    n = c.n()
    last = (n - 1) / FPS
    ends(c, ip, 'l', last, start={'l': arms['l']})
    if key == 'wand_zap':
        c.solve(0.10, 'l', {'BOOK': (6.0, 8.0, 27.0), 'BOOK_N': (0.4, 0.9, 0.0)})
        c.solve(0.20, 'l', {'BOOK': (8.0, 8.0, 30.0), 'BOOK_N': (0.6, 0.8, 0.0)})
        c.solve(0.3333, 'l', {'BOOK': (6.0, 8.0, 27.0), 'BOOK_N': (0.4, 0.9, 0.0)})
    else:
        c.solve(0.10, 'l', {'BOOK': (7.0, 7.0, 31.0), 'BOOK_N': (0.7, 0.7, 0.1)})
        c.solve(0.20, 'l', {'BOOK': (10.0, 6.0, 37.0), 'BOOK_N': (0.95, 0.2, 0.2), 'BOOK_UP': (0.0, 0.0, 1.0)})
        c.solve(0.30, 'l', {'BOOK': (10.0, 6.0, 37.0), 'BOOK_N': (0.95, 0.2, 0.2), 'BOOK_UP': (0.0, 0.0, 1.0)})
    c.elbows('l')
    c.mend('l')
    c.write()


def mend_lift(ctx):
    wand_zap(ctx, 'mend_lift')


def purify_wash(ctx):
    arms, ip = idle_arms(ctx)
    c = Clip(ctx, 'purify_wash')
    last = (c.n() - 1) / FPS
    # The left arm first (the right is the library's), then the right with the book in place.
    ends(c, ip, 'l', last, start={'l': arms['l']})
    c.solve(0.0667, 'l', {'BOOK': (6.0, 5.0, 31.0), 'BOOK_N': (0.8, 0.6, 0.0)})
    c.solve(0.1333, 'l', {'BOOK': (9.0, 3.0, 36.0), 'BOOK_N': (1.0, 0.0, 0.0), 'BOOK_UP': (0.0, 0.0, 1.0)})
    c.solve(0.2667, 'l', {'BOOK': (6.0, 14.0, 30.0), 'BOOK_N': (0.0, 0.0, -1.0)})
    c.solve(0.4667, 'l', {'BOOK': (6.0, 14.0, 30.0), 'BOOK_N': (0.0, 0.0, -1.0)})
    ends(c, ip, 'r', last, start={'r': arms['r']})
    top = c.points(4)['BOOK_TOP']
    c.solve(0.0667, 'r', {'TIP': (8.0, -4.0, 34.0), 'DIR': (0.5, 0.3, 0.8)})
    c.solve(0.1333, 'r', {'TIP': (top[0], top[1] - 0.6, top[2] + 0.8), 'DIR': (0.3, 0.6, 0.75), 'clear': 0.6})
    c.solve(0.2667, 'r', {'TIP': (12.0, -20.0, 26.0), 'DIR': (0.53, -0.59, -0.62)})
    c.solve(0.4667, 'r', {'TIP': (12.0, -20.0, 26.0), 'DIR': (0.53, -0.59, -0.62)})
    c.elbows('l')
    c.elbows('r')
    c.mend('l')
    c.mend('r')
    c.write({'book_top_0.1333': top})


def torso(c, plan):
    """Keys of the spine and the chest at the plan's times: the clip's own rotation times a lean (ry,
    degrees: + forward), and the clip's own where the lean is 0."""
    base = c.base()
    for t, lean_spine, lean_chest in plan:
        f = int(round(t * FPS))
        for b, lean in (('spine', lean_spine), ('chest', lean_chest)):
            c.set(t, b, turned(base[f][0][B[b]], f'ry({lean})', c.ctx.rows))


def field_plant(ctx):
    arms, ip = idle_arms(ctx)
    c = Clip(ctx, 'field_plant')
    last = (c.n() - 1) / FPS
    torso(c, [(0.0, 0, 0), (0.20, 0, -4), (0.3333, 0, 4), (0.40, 4, 8), (0.60, 4, 8), (last, 0, 0)])
    ends(c, ip, 'r', last, start={'r': arms['r']})
    c.solve(0.20, 'r', {'TIP': (2.0, -12.0, 58.0), 'DIR': (0.1, -0.2, 0.97)})
    c.solve(0.3333, 'r', {'TIP': (22.0, -9.0, 44.0), 'DIR': (0.9, 0.0, 0.4)})
    c.solve(0.40, 'r', {'TIP': (20.0, -8.0, 28.0), 'DIR': (0.82, 0.0, -0.57)})
    c.solve(0.60, 'r', {'TIP': (20.0, -8.0, 28.0), 'DIR': (0.82, 0.0, -0.57)})
    # The book at her hip where the carried idle holds it, at every key time.
    for t in (0.0, 0.20, 0.3333, 0.40, 0.60, last):
        c.solve(t, 'l', {'BOOK': ip['BOOK'], 'BOOK_N': ip['BOOK_N'], 'w': 0.5}, start=arms['l'])
    c.elbows('l')
    c.elbows('r')
    c.mend('l')
    c.mend('r')
    c.write()


def field_raise(ctx):
    arms, ip = idle_arms(ctx)
    c = Clip(ctx, 'field_raise')
    last = (c.n() - 1) / FPS
    torso(c, [(0.0, 0, 0), (0.2667, 0, -5), (0.40, 0, 2), (0.6667, 0, 2), (last, 0, 0)])
    ends(c, ip, 'l', last, start={'l': arms['l']})
    c.solve(0.1333, 'l', {'BOOK': (9.0, 6.0, 36.0), 'BOOK_N': (0.8, 0.6, 0.0)})
    c.solve(0.2667, 'l', {'BOOK': (12.0, 5.0, 44.0), 'BOOK_N': (1.0, 0.0, 0.1), 'BOOK_UP': (0.0, 0.0, 1.0)})
    c.solve(0.40, 'l', {'BOOK': (12.0, 5.0, 44.0), 'BOOK_N': (1.0, 0.0, 0.1), 'BOOK_UP': (0.0, 0.0, 1.0)})
    c.solve(0.6667, 'l', {'BOOK': (12.0, 5.0, 44.0), 'BOOK_N': (1.0, 0.0, 0.1), 'BOOK_UP': (0.0, 0.0, 1.0)})
    ends(c, ip, 'r', last, start={'r': arms['r']})
    c.solve(0.1333, 'r', {'TIP': (10.0, -8.0, 50.0), 'DIR': (0.4, 0.0, 0.9)})
    c.solve(0.2667, 'r', {'TIP': (14.0, -6.0, 58.0), 'DIR': (0.5, 0.05, 0.86)})
    c.solve(0.40, 'r', {'TIP': (22.0, -5.0, 37.0), 'DIR': (0.92, 0.0, -0.38)})
    c.solve(0.6667, 'r', {'TIP': (22.0, -5.0, 37.0), 'DIR': (0.92, 0.0, -0.38)})
    c.elbows('l')
    c.elbows('r')
    c.mend('l')
    c.mend('r')
    c.write()


def flick_focus(ctx):
    arms, ip = idle_arms(ctx)
    c = Clip(ctx, 'flick_focus')
    last = (c.n() - 1) / FPS
    for t in (0.0, 0.20, 0.4667, 0.80, last):
        c.solve(t, 'l', {'BOOK': ip['BOOK'], 'BOOK_N': ip['BOOK_N'], 'BOOK_UP': ip['BOOK_UP'], 'w': 0.5}, start=arms['l'],
                wand=False)
    c.elbows('l', wand=False)
    c.mend('l', wand=False)
    c.write()


# ---------------------------------------------------------------- the guard

def qinv(q):
    return (-q[0], -q[1], -q[2], q[3])


def arc(a, b):
    a, b = unit(a), unit(b)
    d = sum(x * y for x, y in zip(a, b))
    cr = (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    q = (cr[0], cr[1], cr[2], 1.0 + d)
    n = math.sqrt(sum(c * c for c in q))
    return tuple(c / n for c in q)


def globals_of(rot):
    g = [None] * 24
    for i in range(24):
        g[i] = rot[i] if F.PARENTS[i] < 0 else F.qmul(g[F.PARENTS[i]], rot[i])
    return g


def dip(body, frame, drop, back=0.0):
    """A5's leg IK (a5_solve.py `quicken`): the hips `drop` units down (and `back` units back), the
    thighs, shins and feet turned so that each foot stays where the frame puts it, the knee bending
    the way the frame's knee points. Returns the six leg rotations and the offset key (hips' heights)."""
    piv, mask = body.piv, body.mask
    rot = list(frame[0]) + [(0.0, 0.0, 0.0, 1.0)] * 3
    off = tuple(x * body.hips_z for x in frame[1])
    sk0 = F.skin(piv, mask, rot, off)
    at0 = lambda n: F.m_pt(sk0[B[n]], piv[B[n]])  # noqa: E731
    g0 = globals_of(rot)
    off2 = (off[0] - back, off[1], off[2] - drop)
    r = list(rot)
    for side in 'lr':
        H0, K0, A0 = at0('thigh_' + side), at0('shin_' + side), at0('foot_' + side)
        H = (H0[0] - back, H0[1], H0[2] - drop)
        L1, L2 = math.dist(H0, K0), math.dist(K0, A0)
        ha = [A0[i] - H[i] for i in range(3)]
        far = math.sqrt(sum(c * c for c in ha))
        u = [c / far for c in ha]
        near = (L1 * L1 - L2 * L2 + far * far) / (2 * far)
        height = math.sqrt(max(L1 * L1 - near * near, 0.0))
        pole = [K0[i] - H0[i] for i in range(3)]
        side_c = sum(pole[i] * u[i] for i in range(3))
        pole = [pole[i] - u[i] * side_c for i in range(3)]
        pn = math.sqrt(sum(c * c for c in pole)) or 1.0
        pole = [pole[i] / pn for i in range(3)]
        if pn < 0.5:
            pole = [1.0, 0.0, 0.0]
        K = [H[i] + u[i] * near + pole[i] * height for i in range(3)]
        gt = F.qmul(arc([K0[i] - H0[i] for i in range(3)], [K[i] - H[i] for i in range(3)]), g0[B['thigh_' + side]])
        gs = F.qmul(arc([A0[i] - K0[i] for i in range(3)], [A0[i] - K[i] for i in range(3)]), g0[B['shin_' + side]])
        gf = g0[B['foot_' + side]]
        r[B['thigh_' + side]] = F.qnorm(F.qmul(qinv(g0[B['hips']]), gt))
        r[B['shin_' + side]] = F.qnorm(F.qmul(qinv(gt), gs))
        r[B['foot_' + side]] = F.qnorm(F.qmul(qinv(gs), gf))
    sk = F.skin(piv, mask, r, off2)
    at = lambda n: F.m_pt(sk[B[n]], piv[B[n]])  # noqa: E731
    moved = max(math.dist(at(n), at0(n)) for n in ('foot_l', 'foot_r', 'toe_l', 'toe_r'))
    return {n: r[B[n]] for n in LEGS}, [-back / body.hips_z, 0.0, -drop / body.hips_z], moved


def ward(ctx):
    arms, ip = idle_arms(ctx)
    c = Clip(ctx, 'ward')
    n = c.n()
    last = (n - 1) / FPS
    base = c.base()
    # The legs: the idle's own at 0, the crouch (the hips 2 u down, 0.5 u back) from the strike on.
    for t, drop in ((0.0, 0.0), (0.1333, 2.0), (last, 2.0)):
        f = int(round(t * FPS))
        legs, okey, moved = dip(ctx.body, base[f], drop, 0.5 if drop else 0.0)
        for b, q in legs.items():
            c.set(t, b, q)
        c.set(t, 'offset', [round(x, 4) for x in okey])
        print(f'  ward {t:.4f}: hips {drop} u down; the feet moved {moved:.3f} u; offset {okey}', flush=True)
    ends(c, ip, 'l', 0.0, start={'l': arms['l']})
    ends(c, ip, 'r', 0.0, start={'r': arms['r']})
    # The left arm across her chest, the book stood up before it; the wand drawn back low at her right hip.
    c.solve(0.1333, 'r', {'TIP': (6.0, -12.0, 24.0), 'DIR': (0.45, -0.1, -0.89)})
    c.solve(0.1333, 'l', {'BOOK': (12.0, 4.0, 38.0), 'BOOK_N': (1.0, 0.0, 0.0), 'BOOK_UP': (0.0, 0.0, 1.0)})
    c.solve(last, 'r', {'TIP': (6.0, -12.0, 24.0), 'DIR': (0.45, -0.1, -0.89)})
    c.solve(last, 'l', {'BOOK': (12.0, 4.0, 38.8), 'BOOK_N': (1.0, 0.0, 0.0), 'BOOK_UP': (0.0, 0.0, 1.0)})
    c.elbows('l')
    c.elbows('r')
    c.mend('l')
    c.mend('r')
    c.write()


def ward_jolt(ctx):
    """Deltas from its first frame (laid over the guard): the book knocked 3 u back toward her at 0.0333 s
    and back by 0.1667, the elbow bending; the guard's own arms at both ends."""
    w = Clip(ctx, 'ward')
    got = ctx.load('ward')
    for t, bones in got['keys'].items():
        for b, v in bones.items():
            w.keys.setdefault(int(round(float(t) * FPS)), {})[b] = v if b == 'offset' else ctx.rows.turns(v)
    wf = w.frames()
    c = Clip(ctx, 'ward_jolt')
    n = c.n()
    last = (n - 1) / FPS
    f0 = 4   # ward's strike frame: the guard held
    held = {s: [wf[f0][0][B[b]] for b in ARM[s]] for s in 'lr'}
    for t in (0.0, last):
        c.set_arm(t, 'l', held['l'])
        c.set_arm(t, 'r', held['r'])
    p = ctx.body.frame_points(wf[f0])
    want = (p['BOOK'][0] - 3.0, p['BOOK'][1], p['BOOK'][2])
    c.set_arm(1 / FPS, 'r', held['r'])
    c.solve(1 / FPS, 'l', {'BOOK': want, 'BOOK_N': p['BOOK_N'], 'BOOK_UP': p['BOOK_UP'], 'clear': 0.5}, start=held['l'])
    c.write({'book_held': p['BOOK'], 'book_jolted': want})


TASKS = {'idle_focus': idle_focus, 'wand_zap': wand_zap, 'mend_lift': mend_lift, 'purify_wash': purify_wash,
         'field_plant': field_plant, 'field_raise': field_raise, 'flick_focus': flick_focus, 'ward': ward,
         'ward_jolt': ward_jolt}


def main():
    root, work = sys.argv[1], sys.argv[2]
    ctx = Ctx(root, work)
    for key in sys.argv[3:]:
        s = time.time()
        print('==', key, flush=True)
        TASKS[key](ctx)
        print(f'== {key} done in {time.time() - s:.0f} s', flush=True)


if __name__ == '__main__':
    main()
