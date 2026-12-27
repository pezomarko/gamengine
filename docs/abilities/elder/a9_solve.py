"""A9 (2026-12-25): one arm of one of her clips solved on her own skeleton for its targets, the book and
the wand kept out of her. A key is found by coordinate descent on a turn of each of the arm's three
bones (a rotation vector in the bone's own frame, after the start), at one frame of the row's frames
(clips.py's own bake of the row, the other arm's keys in), minimising:

- the targets: the wand's TIP at a point, the wand's way (DIR, grip to tip), the BOOK's centre at a
  point, its outer cover's normal (BOOK_N), the way from its spine to its far edge (BOOK_UP);
- the props out of her: her skinned vertices (but the solved arm's) inside the prop grown by `clear`
  units, the prop's lines (the book's edges, the wand's centre line) crossing her triangles, the arm's
  own upper arm and forearm inside its prop, the wand inside the book, the solved arm inside the other
  hand's prop;
- a body's joints: the elbow a hinge bending forward (A7's limits), the wrist within its bend and twist;
- the least change from the start (degrees, bone by bone).

    import a9_solve; s = a9_solve.Arm(body, frames, 'l'); arm, cost, parts = s.solve(f, start, targets)
"""
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a9_fk  # noqa: E402
import a9_clash  # noqa: E402

F, S = a9_fk.F, a9_fk.S
B = a9_fk.B
ARM = {'l': ('upper_arm_l', 'forearm_l', 'hand_l'), 'r': ('upper_arm_r', 'forearm_r', 'hand_r')}
OWN = {'l': ('upper_arm_l', 'forearm_l', 'hand_l', 'prop_l'), 'r': ('upper_arm_r', 'forearm_r', 'hand_r', 'prop_r')}
GRID = 3.0
CELL = 6.0


def qmul(a, b):
    return F.qmul(a, b)


def qconj(q):
    return (-q[0], -q[1], -q[2], q[3])


def rotvec(v):
    a = math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
    if a < 1e-9:
        return (0.0, 0.0, 0.0, 1.0)
    s = math.sin(math.radians(a) / 2) / a
    return (v[0] * s, v[1] * s, v[2] * s, math.cos(math.radians(a) / 2))


def qangle(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    x = aw * bx - ax * bw - ay * bz + az * by
    y = aw * by + ax * bz - ay * bw - az * bx
    z = aw * bz - ax * by + ay * bx - az * bw
    w = aw * bw + ax * bx + ay * by + az * bz
    return math.degrees(2 * math.atan2(math.sqrt(x * x + y * y + z * z), abs(w)))


def swing_twist(q, axis):
    x, y, z, w = q
    p = x * axis[0] + y * axis[1] + z * axis[2]
    t = (axis[0] * p, axis[1] * p, axis[2] * p, w)
    n = math.sqrt(sum(c * c for c in t)) or 1.0
    t = tuple(c / n for c in t)
    twist = math.degrees(2 * math.atan2(math.sqrt(t[0] ** 2 + t[1] ** 2 + t[2] ** 2) * (1 if p >= 0 else -1), t[3]))
    if twist > 180:
        twist -= 360
    if twist < -180:
        twist += 360
    sw = qmul(q, qconj(t))
    swing = math.degrees(2 * math.atan2(math.sqrt(sw[0] ** 2 + sw[1] ** 2 + sw[2] ** 2), abs(sw[3])))
    return twist, swing, sw


def joints(q_fore, q_hand, side):
    """(off-hinge degrees, flex degrees, forearm twist, wrist twist, wrist bend)."""
    axis = (0.0, 1.0, 0.0)
    tw_f, sw_f, swq = swing_twist(q_fore, axis)
    hinge = (0.0, 0.0, -1.0) if side == 'l' else (0.0, 0.0, 1.0)
    sa = math.sqrt(swq[0] ** 2 + swq[1] ** 2 + swq[2] ** 2) or 1.0
    along = (swq[0] * hinge[0] + swq[1] * hinge[1] + swq[2] * hinge[2]) / sa
    flex = sw_f * (1 if along >= 0 else -1)
    off_hinge = sw_f * math.sqrt(max(0.0, 1 - along * along))
    tw_h, sw_h, _ = swing_twist(q_hand, axis)
    return off_hinge, flex, tw_f, tw_h, sw_h


class Scene:
    """One frame without the solved arm: her other vertices in a grid, her other triangles in cells."""

    def __init__(self, arm, rot, off):
        body = arm.body
        self.rot, self.off = rot, off
        sk = body.skin(rot, off)
        self.sk = sk
        sv = S.skinned(body.verts, sk, arm.static_idx)
        self.grid = {}
        for i, p in sv.items():
            self.grid.setdefault(tuple(int(math.floor(c / GRID)) for c in p), []).append(p)
        self.tris = {}
        for t in body.tris:
            if t[0] in sv and t[1] in sv and t[2] in sv:
                a, b, c = sv[t[0]], sv[t[1]], sv[t[2]]
                m = tuple((a[k] + b[k] + c[k]) / 3 for k in range(3))
                self.tris.setdefault(tuple(int(math.floor(x / CELL)) for x in m), []).append((a, b, c))
        self.ar = F.attach_right(body.piv, sk)
        self.al = F.attach_left(body.piv, sk)

    def near(self, centre, r):
        cx, cy, cz = (int(math.floor(c / GRID)) for c in centre)
        k = int(math.ceil(r / GRID))
        out = []
        for ix in range(cx - k, cx + k + 1):
            for iy in range(cy - k, cy + k + 1):
                for iz in range(cz - k, cz + k + 1):
                    out.extend(self.grid.get((ix, iy, iz), ()))
        return out

    def crossings(self, lines):
        cells = set()
        for p0, p1 in lines:
            for k in range(5):
                q = tuple(p0[i] + (p1[i] - p0[i]) * k / 4 for i in range(3))
                cx, cy, cz = (int(math.floor(x / CELL)) for x in q)
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        for dz in (-1, 0, 1):
                            cells.add((cx + dx, cy + dy, cz + dz))
        n = 0
        for cell in cells:
            for a, b, c in self.tris.get(cell, ()):
                for p0, p1 in lines:
                    if a9_clash.seg_tri(p0, p1, a, b, c) is not None:
                        n += 1
                        break
        return n


class Arm:
    def __init__(self, body, frames, side, wand=True, book=True, clear=1.0):
        """frames: the row's frames as clips.py bakes them (rot21, offset in hips' heights)."""
        self.body, self.frames, self.side = body, frames, side
        self.wand_on, self.book_on = wand, book
        self.clear = clear
        self.clash = a9_clash.Clash(body)
        self.bones = ARM[side]
        own = OWN[side]
        self.static_idx = {i for i, part in enumerate(body.part) if part not in own}
        self.upper_idx = {i for i, part in enumerate(body.part) if part == own[0]}
        self.fore_idx = {i for i, part in enumerate(body.part) if part == own[1]}
        self.arm_idx = set(list(self.upper_idx)[::2]) | set(list(self.fore_idx)[::2]) | \
            {i for i, part in enumerate(body.part) if part == own[2]}
        self.scenes = {}
        self.weights = {}

    def scene(self, f):
        if f not in self.scenes:
            rot, off = self.frames[f]
            self.scenes[f] = Scene(self, list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * self.body.hips_z for x in off))
        return self.scenes[f]

    def pose(self, f, arm):
        rot = list(self.frames[f][0]) + [(0.0, 0.0, 0.0, 1.0)] * 3
        for b, q in zip(self.bones, arm):
            rot[B[b]] = q
        return rot

    def own_arm(self, f):
        return [self.frames[f][0][B[b]] for b in self.bones]

    def cost(self, f, arm, ref, targets, parts=False):
        body, st = self.body, self.scene(f)
        sk = body.skin(self.pose(f, arm), st.off)
        c = {}
        c['change'] = 0.002 * sum(qangle(a, b) ** 2 for a, b in zip(arm, ref)) * targets.get('stay', 1.0)
        off_hinge, flex, tw_f, tw_h, sw_h = joints(arm[1], arm[2], self.side)
        c['elbow'] = 0.05 * max(0.0, off_hinge - 25.0) ** 2 + 0.2 * max(0.0, -5.0 - flex) ** 2 + \
            0.05 * max(0.0, flex - 145.0) ** 2
        c['forearm_twist'] = 0.02 * max(0.0, abs(tw_f) - 85.0) ** 2
        lim_tw, lim_sw = targets.get('wrist', (50.0, 60.0))
        c['wrist'] = 0.05 * max(0.0, abs(tw_h) - lim_tw) ** 2 + 0.05 * max(0.0, sw_h - lim_sw) ** 2
        ar, al = F.attach_right(body.piv, sk), F.attach_left(body.piv, sk)
        w = targets.get('w', 1.0)
        if 'TIP' in targets:
            c['tip'] = 4.0 * w * math.dist(F.m_pt(ar, body.TIP), targets['TIP']) ** 2
        if 'DIR' in targets:
            d = a9_fk.unit(F.m_dir(ar, body.TIP))
            c['dir'] = 200.0 * w * (1 - sum(x * y for x, y in zip(d, a9_fk.unit(targets['DIR']))))
        if 'BOOK' in targets:
            c['book'] = 4.0 * w * math.dist(F.m_pt(al, body.BOOK), targets['BOOK']) ** 2
        if 'BOOK_N' in targets:
            n = F.m_dir(al, (0.0, 0.0, 1.0))
            c['book_n'] = 150.0 * w * (1 - sum(x * y for x, y in zip(n, a9_fk.unit(targets['BOOK_N']))))
        if 'BOOK_UP' in targets:
            n = F.m_dir(al, (0.0, 1.0, 0.0))
            c['book_up'] = 100.0 * w * (1 - sum(x * y for x, y in zip(n, a9_fk.unit(targets['BOOK_UP']))))
        if 'PALM_R' in targets:
            c['palm_r'] = 4.0 * w * math.dist(body.at(sk, 'prop_r'), targets['PALM_R']) ** 2
        clear = targets.get('clear', self.clear)
        grip_l, grip_r = F.m_pt(al, (0, 0, 0)), F.m_pt(ar, (0, 0, 0))
        book_back = a9_clash.inverse_rt(al)
        wand_back = a9_clash.inverse_rt(ar)
        if self.side == 'l' and self.book_on:
            centre = F.m_pt(al, body.BOOK)
            pen = 0.0
            for p in st.near(centre, 7.0 + clear):
                d = self.clash.book_depth(F.m_pt(book_back, p), clear)
                pen += d * d
            c['book_in_her'] = 20.0 * pen
            lines = [(F.m_pt(al, a), F.m_pt(al, b)) for a, b in self.clash.book_edges]
            c['book_through_her'] = 30.0 * st.crossings(lines)
            sv = S.skinned(body.verts, sk, self.upper_idx | self.fore_idx)
            pen = 0.0
            for i, p in sv.items():
                if i in self.fore_idx and math.dist(p, grip_l) < 3.5:
                    continue
                d = self.clash.book_depth(F.m_pt(book_back, p), 0.4)
                pen += d * d
            c['book_in_own_arm'] = 20.0 * pen
            if self.wand_on:
                pen = 0.0
                for q in self.clash.wand_points:
                    d = self.clash.book_depth(F.m_pt(book_back, F.m_pt(st.ar, q)), 0.6)
                    pen += d * d
                c['wand_in_book'] = 20.0 * pen
        if self.side == 'r' and self.wand_on:
            mid = F.m_pt(ar, (3.5, 0.0, 0.0))
            pen = 0.0
            for p in st.near(mid, 9.0 + clear):
                if self.clash.wand.inside(F.m_pt(wand_back, p), clear):
                    # depth: how far inside the grown section, by the distance to the axis
                    q = F.m_pt(wand_back, p)
                    pen += max(0.0, (1.3 + clear) - math.hypot(q[1], q[2])) ** 2
            c['wand_in_her'] = 20.0 * pen
            lines = [(F.m_pt(ar, a), F.m_pt(ar, b)) for a, b in self.clash.wand_line]
            c['wand_through_her'] = 30.0 * st.crossings(lines)
            sv = S.skinned(body.verts, sk, self.upper_idx | self.fore_idx)
            pen = 0.0
            for i, p in sv.items():
                if i in self.fore_idx and math.dist(p, grip_r) < 4.0:
                    continue
                q = F.m_pt(wand_back, p)
                if self.clash.wand.inside(q, 0.5):
                    pen += max(0.0, 1.8 - math.hypot(q[1], q[2])) ** 2
            c['wand_in_own_arm'] = 20.0 * pen
            if self.book_on:
                other_back = a9_clash.inverse_rt(st.al)
                pen = 0.0
                for q in self.clash.wand_points:
                    d = self.clash.book_depth(F.m_pt(other_back, F.m_pt(ar, q)), 0.6)
                    pen += d * d
                c['wand_in_book'] = 20.0 * pen
                sv = S.skinned(body.verts, sk, self.arm_idx)
                pen = 0.0
                for p in sv.values():
                    d = self.clash.book_depth(F.m_pt(other_back, p), 0.4)
                    pen += d * d
                c['arm_in_book'] = 20.0 * pen
        total = sum(c.values())
        return (total, c) if parts else total

    def solve(self, f, start, targets, ref=None, steps=(24.0, 12.0, 6.0, 3.0, 1.5, 0.75), sweeps=4):
        ref = start if ref is None else ref
        deltas = [[0.0, 0.0, 0.0] for _ in range(3)]

        def arm_of(ds):
            return [F.qnorm(qmul(s, rotvec(d))) for s, d in zip(start, ds)]

        best = self.cost(f, arm_of(deltas), ref, targets)
        for step in steps:
            for _ in range(sweeps):
                improved = False
                for b in range(3):
                    for k in range(3):
                        for sgn in (1.0, -1.0):
                            trial = [list(d) for d in deltas]
                            trial[b][k] += sgn * step
                            cst = self.cost(f, arm_of(trial), ref, targets)
                            if cst < best - 1e-9:
                                best, deltas, improved = cst, trial, True
                if not improved:
                    break
        arm = arm_of(deltas)
        total, parts = self.cost(f, arm, ref, targets, parts=True)
        return arm, total, parts


def report(label, total, parts):
    return f'{label}: cost {total:8.2f} ' + ' '.join(f'{k} {v:.2f}' for k, v in parts.items() if v > 0.01)
