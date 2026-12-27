"""A7 (2026-12-24): one arm of a clip keyed again on his own body, so that what it holds clears him.

The library's mannequin holds nothing in its left hand: its free fist swings across his chest, over
his head, onto a two-handed hilt; with the Soldier's heater shield on that arm the shield lies flat
on his shoulder, across his chin, through his neck, his forearm or his shin (a7_clash.py over the
baked clips). And with a sword in the right hand some of the library's own moves (the guard broken,
the getting up) put the blade through him. So an arm is keyed through the whole clip (a keyed bone
is the keys' in every frame: clips.py `changed`), at key times a little apart, each key found by a
search that starts from a reference motion (the library's own arm, or a carried shield) and moves
the arm only as far as it must:

- the prop outside his body (his skinned vertices but that arm's own, inside the prop's volume
  grown by a margin, A7 a7_clash.Shape), outside the other prop, and the other arm outside it;
- for the shield: not lying flat (its face's normal within 55 degrees of level), not before his
  face (from the front its plate would hide it), not over his head;
- the elbow a hinge bending forward (the forearm's turn off the hinge's plane small), the wrist
  within a wrist's bend and twist;
- the least change from the reference (degrees, bone by bone).

The search is coordinate descent on a turn of each of the three bones (a rotation vector in the
bone's own frame, after the reference's), at one frame; every baked frame is checked afterwards
(a7_clash.py) and a key is added where the eased path between two clear keys is not clear.

    import a7_arms; s = a7_arms.Solver(body, rows, row, side='l'); keys = s.solve(times, reference)
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_clash  # noqa: E402
import a7_fk  # noqa: E402
import a7_rows  # noqa: E402

F = a7_fk.F
B = a7_fk.B
ARM = {'l': ('upper_arm_l', 'forearm_l', 'hand_l'), 'r': ('upper_arm_r', 'forearm_r', 'hand_r')}
OWN = {'l': ('upper_arm_l', 'forearm_l', 'hand_l', 'prop_l'), 'r': ('upper_arm_r', 'forearm_r', 'hand_r', 'prop_r')}
GRID = 3.0


def qmul(a, b):
    return F.qmul(a, b)


def qconj(q):
    return (-q[0], -q[1], -q[2], q[3])


def rotvec(v):
    """A rotation vector in degrees as a quaternion."""
    a = math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
    if a < 1e-9:
        return (0.0, 0.0, 0.0, 1.0)
    s = math.sin(math.radians(a) / 2) / a
    return (v[0] * s, v[1] * s, v[2] * s, math.cos(math.radians(a) / 2))


def swing_twist(q, axis):
    """q's twist about `axis` and the swing that remains, in degrees (signed twist)."""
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


class Static:
    """One frame's body without the solved arm: its skinned vertices in a grid, and the other
    prop's points."""

    def __init__(self, solver, rot, off):
        body = solver.body
        self.rot, self.off = rot, off
        sk = body.skin(rot, off)
        self.sk = sk
        keep = solver.static_idx
        sv = a7_fk.skinned(body.verts, sk, keep)
        self.grid = {}
        for i, p in sv.items():
            self.grid.setdefault((int(math.floor(p[0] / GRID)), int(math.floor(p[1] / GRID)), int(math.floor(p[2] / GRID))),
                                 []).append(p)
        if True:
            self.tris = {}
            for t in body.tris:
                if t[0] in sv and t[1] in sv and t[2] in sv:
                    a, b, c = sv[t[0]], sv[t[1]], sv[t[2]]
                    m = tuple((a[k] + b[k] + c[k]) / 3 for k in range(3))
                    self.tris.setdefault(tuple(int(math.floor(x / 6.0)) for x in m), []).append((a, b, c))
        self.head = body.at(sk, 'head')
        self.neck = body.at(sk, 'neck')
        self.chest = body.at(sk, 'chest')
        # The other prop, as the frame places it.
        if solver.side == 'l':
            ar = F.attach_right(body.piv, sk)
            self.other = [F.m_pt(ar, q) for q in solver.clash.blade_points] if solver.sword else []
        else:
            al = F.attach_left(body.piv, sk)
            self.other_m = a7_clash.inverse_rt(al) if solver.shield else None

    def near(self, centre, r):
        cx, cy, cz = (int(math.floor(c / GRID)) for c in centre)
        k = int(math.ceil(r / GRID))
        out = []
        for ix in range(cx - k, cx + k + 1):
            for iy in range(cy - k, cy + k + 1):
                for iz in range(cz - k, cz + k + 1):
                    out.extend(self.grid.get((ix, iy, iz), ()))
        return out


def depth_in(shape, q, margin):
    """How far a point (prop space) is inside the shape grown by `margin` (0 outside)."""
    if q[0] < shape.xmin - margin or q[0] > shape.xmax + margin:
        return 0.0
    k = int(math.floor(q[0]))
    e = shape.bins.get(min(max(k, shape.lo), shape.hi - 1))
    d = min(q[1] - (e[0] - margin), (e[1] + margin) - q[1], q[2] - (e[2] - margin), (e[3] + margin) - q[2],
            q[0] - (shape.xmin - margin), (shape.xmax + margin) - q[0])
    return max(0.0, d)


class Solver:
    def __init__(self, body, rows, row, side='l', sword=True, shield=True, margin=1.2):
        self.body, self.rows, self.side = body, rows, side
        self.sword, self.shield = sword, shield
        self.margin = margin
        self.clash = a7_clash.Clash(body)
        self.row = dict(row)
        self.bones = ARM[side]
        own = OWN[side]
        self.static_idx = {i for i, part in enumerate(body.part) if part not in own}
        self.arm_idx = [i for i, part in enumerate(body.part) if part in own and part != own[0]][::3]
        # The arm's own skin that its prop must not cut into: the upper arm (the forearm is the
        # shield's strap, the hand the grip); for the sword also the forearm away from the grip.
        self.upper_idx = [i for i, part in enumerate(body.part) if part == own[0]][::2]
        self.fore_idx = [i for i, part in enumerate(body.part) if part == own[1]][::2]
        self.base = rows.frames(self.row)
        self.statics = {}

    def static(self, f):
        if f not in self.statics:
            rot, off = self.base[f]
            self.statics[f] = Static(self, list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * self.body.hips_z for x in off))
        return self.statics[f]

    def pose(self, f, arm):
        rot = list(self.base[f][0]) + [(0.0, 0.0, 0.0, 1.0)] * 3
        for b, q in zip(self.bones, arm):
            rot[B[b]] = q
        return rot

    def cost(self, f, arm, ref, parts=False):
        body = self.body
        st = self.static(f)
        rot = self.pose(f, arm)
        off = st.off
        sk = body.skin(rot, off)
        c = {}
        # The least change from the reference.
        c['change'] = 0.002 * sum(a7_rows.qangle(a, b) ** 2 for a, b in zip(arm, ref))
        # The elbow: a hinge (its turn about the hinge axis), bending forward; the wrist.
        fore, hand = arm[1], arm[2]
        axis = (0.0, 1.0, 0.0)
        tw_f, sw_f, swq = swing_twist(fore, axis)
        hinge = (0.0, 0.0, -1.0) if self.side == 'l' else (0.0, 0.0, 1.0)
        # The swing's axis against the hinge's: the part of the swing off the hinge.
        sa = math.sqrt(swq[0] ** 2 + swq[1] ** 2 + swq[2] ** 2) or 1.0
        along = (swq[0] * hinge[0] + swq[1] * hinge[1] + swq[2] * hinge[2]) / sa
        flex = sw_f * (1 if along >= 0 else -1)
        off_hinge = sw_f * math.sqrt(max(0.0, 1 - along * along))
        c['elbow'] = 0.05 * max(0.0, off_hinge - 25.0) ** 2 + 0.2 * max(0.0, -5.0 - flex) ** 2 + 0.05 * max(0.0, flex - 145.0) ** 2
        c['forearm_twist'] = 0.02 * max(0.0, abs(tw_f) - 85.0) ** 2
        tw_h, sw_h, _ = swing_twist(hand, axis)
        lim_tw, lim_sw = (35.0, 35.0) if self.side == 'l' else (50.0, 60.0)
        c['wrist'] = 0.05 * max(0.0, abs(tw_h) - lim_tw) ** 2 + 0.05 * max(0.0, sw_h - lim_sw) ** 2
        if self.side == 'l' and self.shield:
            al = F.attach_left(body.piv, sk)
            back = a7_clash.inverse_rt(al)
            centre = F.m_pt(al, a7_fk.SHIELD_C)
            n = F.m_dir(al, (0.0, 0.0, 1.0))
            pen = 0.0
            for p in st.near(centre, 15.0):
                d = depth_in(self.clash.shield, F.m_pt(back, p), self.margin)
                if d:
                    pen += d * d
            c['shield_in_body'] = 20.0 * pen
            pen = 0.0
            for p in st.other:
                d = depth_in(self.clash.shield, F.m_pt(back, p), 0.6)
                if d:
                    pen += d * d
            c['blade_in_shield'] = 20.0 * pen
            # The shield's rim crossing his skin between vertices.
            lines = [(F.m_pt(al, a), F.m_pt(al, b)) for a, b in self.clash.shield_rim]
            cells = set()
            for p0, p1 in lines:
                for q in (p0, p1):
                    cells.add(tuple(int(math.floor(x / 6.0)) for x in q))
            grown = set()
            for cx, cy, cz in cells:
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        for dz in (-1, 0, 1):
                            grown.add((cx + dx, cy + dy, cz + dz))
            crossings = 0
            for cell in grown:
                for a, b, cc in st.tris.get(cell, ()):
                    for p0, p1 in lines:
                        if a7_clash.seg_tri(p0, p1, a, b, cc) is not None:
                            crossings += 1
                            break
            c['shield_through_body'] = 30.0 * crossings
            sv = a7_fk.skinned(body.verts, sk, set(self.upper_idx))
            pen = 0.0
            for p in sv.values():
                d = depth_in(self.clash.shield, F.m_pt(back, p), 0.6)
                if d:
                    pen += d * d
            c['shield_in_own_arm'] = 20.0 * pen
            # His own arm against the blade.
            if self.sword:
                ar = F.attach_right(body.piv, st.sk)
                bb = a7_clash.inverse_rt(ar)
                sv = a7_fk.skinned(body.verts, sk, set(self.arm_idx))
                pen = 0.0
                for p in sv.values():
                    d = depth_in(self.clash.sword, F.m_pt(bb, p), 0.6)
                    if d:
                        pen += d * d
                c['arm_in_blade'] = 20.0 * pen
            # Not flat, not before the face, not over the head.
            c['flat'] = 40.0 * max(0.0, abs(n[2]) - 0.57) ** 2
            h = st.head
            fwd = (centre[0] - h[0], centre[1] - h[1])
            lateral = abs(centre[1] - h[1])
            face = max(0.0, 12.0 - lateral) * max(0.0, 9.0 - abs(centre[2] - h[2])) if centre[0] > h[0] - 2 else 0.0
            c['face'] = 0.5 * face
            c['high'] = 0.5 * max(0.0, centre[2] - (st.neck[2] - 2.0)) ** 2
            del fwd
        if self.side == 'r' and self.sword:
            ar = F.attach_right(body.piv, sk)
            back = a7_clash.inverse_rt(ar)
            mid = F.m_pt(ar, (18.0, 0.0, 0.0))
            pen = 0.0
            for p in st.near(mid, 19.0):
                d = depth_in(self.clash.sword, F.m_pt(back, p), 0.6)
                if d:
                    pen += d * d
            c['blade_in_body'] = 20.0 * pen
            # The thin blade crossing his skin between vertices: its centre line and edges
            # against the triangles near it.
            lines = [(F.m_pt(ar, a), F.m_pt(ar, b)) for a, b in self.clash.blade_lines]
            cells = set()
            for p0, p1 in lines:
                for k in range(9):
                    q = tuple(p0[i] + (p1[i] - p0[i]) * k / 8 for i in range(3))
                    cx, cy, cz = (int(math.floor(x / 6.0)) for x in q)
                    for dx in (-1, 0, 1):
                        for dy in (-1, 0, 1):
                            for dz in (-1, 0, 1):
                                cells.add((cx + dx, cy + dy, cz + dz))
            crossings = 0
            for cell in cells:
                for a, b, cc in st.tris.get(cell, ()):
                    for p0, p1 in lines:
                        if a7_clash.seg_tri(p0, p1, a, b, cc) is not None:
                            crossings += 1
                            break
            c['blade_through_body'] = 30.0 * crossings
            grip = F.m_pt(ar, (0.0, 0.0, 0.0))
            sv = a7_fk.skinned(body.verts, sk, set(self.upper_idx) | set(self.fore_idx))
            pen = 0.0
            for p in sv.values():
                if math.dist(p, grip) < 4.0:
                    continue
                d = depth_in(self.clash.sword, F.m_pt(back, p), 0.6)
                if d:
                    pen += d * d
            c['blade_in_own_arm'] = 20.0 * pen
            if st.other_m is not None:
                pen = 0.0
                for q in self.clash.blade_points:
                    d = depth_in(self.clash.shield, F.m_pt(st.other_m, F.m_pt(ar, q)), 0.6)
                    if d:
                        pen += d * d
                c['blade_in_shield'] = 20.0 * pen
                sv = a7_fk.skinned(body.verts, sk, set(self.arm_idx))
                pen = 0.0
                for p in sv.values():
                    d = depth_in(self.clash.shield, F.m_pt(st.other_m, p), 0.4)
                    if d:
                        pen += d * d
                c['arm_in_shield'] = 20.0 * pen
        for k, v in self.extra_costs(f, arm, sk, st).items():
            c[k] = v
        total = sum(c.values())
        return (total, c) if parts else total

    def extra_costs(self, f, arm, sk, st):
        """Targets of a key (overridden by a caller): {name: cost}."""
        fn = getattr(self, 'target', None)
        return fn(self, f, arm, sk, st) if fn else {}

    def search(self, f, start, ref, steps=(24.0, 12.0, 6.0, 3.0, 1.5, 0.75), sweeps=3):
        """Coordinate descent on a rotation vector a bone (degrees) after `start`."""
        deltas = [[0.0, 0.0, 0.0] for _ in range(3)]

        def arm_of(ds):
            return [F.qnorm(qmul(s, rotvec(d))) for s, d in zip(start, ds)]

        best = self.cost(f, arm_of(deltas), ref)
        for step in steps:
            for _ in range(sweeps):
                improved = False
                for b in range(3):
                    for k in range(3):
                        for sgn in (1.0, -1.0):
                            trial = [list(d) for d in deltas]
                            trial[b][k] += sgn * step
                            c = self.cost(f, arm_of(trial), ref)
                            if c < best - 1e-9:
                                best, deltas, improved = c, trial, True
                if not improved:
                    break
        return arm_of(deltas), best
