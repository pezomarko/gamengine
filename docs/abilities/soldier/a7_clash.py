"""A7 (2026-12-24): do the sword and the shield pass through him, or through each other? His mesh
skinned as the GPU skins it (a7_fk.skinned), the props placed by `prop_attach` and
`prop_attach_left`, every frame of a clip (or of a row's frames before it is baked). The props'
volumes are their built meshes', in prop space:

- the sword: along its X in bins of 1 u, the extents of its section along Y (the edge) and Z
  (the flat): the blade 4.2 to 1.4 u wide and 0.4 thick, the guard 6 u across, the grip;
- the shield: along its X (its 20.6 u length) in bins of 1 u, the extents along Y (its 16 u
  width) of its face, which lies between z 2 and 4.5 (the boss); the strap and the handle
  under it (z under 2) are where the forearm goes and are not counted.

Two tests a frame: his skinned vertices inside a prop's volume (grown by a margin), and the
blade's centre line and two edges, and the shield's rim, crossing his skin's triangles. The
hand that holds a prop is left out of that prop's tests (the right hand and the right forearm
within 4 u of the grip for the sword; the left hand and the left forearm for the shield, which
is strapped to it). The sword against the shield: the blade's points inside the shield's
volume. Each hit is named by the heaviest joint of the vertices (the part of him).

    python3 -I a7_clash.py ROOT KEY [KEY ...]            the baked clips
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_fk  # noqa: E402

F = a7_fk.F
B = a7_fk.B


class Shape:
    """A prop's volume from its built mesh: along prop X in bins of 1 u, the extents of the
    vertices along Y and Z (`zmin`: only vertices at or over it count)."""

    def __init__(self, verts, zmin=None):
        self.bins = {}
        for p, _, _ in verts:
            if zmin is not None and p[2] < zmin:
                continue
            k = int(math.floor(p[0]))
            lo_y, hi_y, lo_z, hi_z = self.bins.get(k, (1e9, -1e9, 1e9, -1e9))
            self.bins[k] = (min(lo_y, p[1]), max(hi_y, p[1]), min(lo_z, p[2]), max(hi_z, p[2]))
        ks = sorted(self.bins)
        self.lo, self.hi = ks[0], ks[-1] + 1
        xs = [p[0] for p, _, _ in verts if zmin is None or p[2] >= zmin]
        self.xmin, self.xmax = min(xs), max(xs)
        # Close the gaps between bins (a bin without vertices takes its neighbours' extents).
        for k in range(self.lo, self.hi):
            if k not in self.bins:
                a = max(j for j in ks if j < k)
                b = min(j for j in ks if j > k)
                ea, eb = self.bins[a], self.bins[b]
                self.bins[k] = (min(ea[0], eb[0]), max(ea[1], eb[1]), min(ea[2], eb[2]), max(ea[3], eb[3]))

    def inside(self, q, margin=0.0):
        if q[0] < self.xmin - margin or q[0] > self.xmax + margin:
            return False
        k = int(math.floor(q[0]))
        e = self.bins.get(min(max(k, self.lo), self.hi - 1))
        return e[0] - margin <= q[1] <= e[1] + margin and e[2] - margin <= q[2] <= e[3] + margin


def inverse_rt(m):
    r = [[m[j][i] for j in range(3)] for i in range(3)]
    t = [-sum(r[i][k] * m[k][3] for k in range(3)) for i in range(3)]
    return [r[0] + [t[0]], r[1] + [t[1]], r[2] + [t[2]], [0.0, 0.0, 0.0, 1.0]]


def seg_tri(p0, p1, a, b, c):
    """Moller-Trumbore: where the segment p0-p1 crosses the triangle abc (its parameter), or None."""
    e1 = (b[0] - a[0], b[1] - a[1], b[2] - a[2])
    e2 = (c[0] - a[0], c[1] - a[1], c[2] - a[2])
    d = (p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2])
    h = (d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0])
    det = e1[0] * h[0] + e1[1] * h[1] + e1[2] * h[2]
    if abs(det) < 1e-9:
        return None
    inv = 1.0 / det
    s = (p0[0] - a[0], p0[1] - a[1], p0[2] - a[2])
    u = inv * (s[0] * h[0] + s[1] * h[1] + s[2] * h[2])
    if u < 0 or u > 1:
        return None
    q = (s[1] * e1[2] - s[2] * e1[1], s[2] * e1[0] - s[0] * e1[2], s[0] * e1[1] - s[1] * e1[0])
    v = inv * (d[0] * q[0] + d[1] * q[1] + d[2] * q[2])
    if v < 0 or u + v > 1:
        return None
    t = inv * (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2])
    return t if 0.0 <= t <= 1.0 else None


class Clash:
    def __init__(self, body, margin=0.4):
        self.body = body
        self.margin = margin
        self.sword = Shape(body.sword)
        self.shield = Shape(body.shield, zmin=1.9)
        # The blade's centre line and edges, and the shield's rim, in prop space.
        self.blade_lines = [((6.1, 0.0, 0.0), (31.2, 0.0, 0.0)), ((6.1, 2.0, 0.0), (30.0, 0.7, 0.0)),
                            ((6.1, -2.0, 0.0), (30.0, -0.7, 0.0))]
        rim = []
        ks = sorted(self.shield.bins)
        for k in ks:
            e = self.shield.bins[k]
            rim.append((k + 0.5, e[0], 3.2))
        for k in reversed(ks):
            e = self.shield.bins[k]
            rim.append((k + 0.5, e[1], 3.2))
        self.shield_rim = [(rim[i], rim[(i + 1) % len(rim)]) for i in range(len(rim))]
        self.blade_points = [(x, y, 0.0) for x in [6.5 + 0.5 * i for i in range(50)] for y in (-1.5, 0.0, 1.5)
                             if self.sword.inside((x, y, 0.0))]

    def frame(self, rot, off, sword=True, shield=True):
        body = self.body
        sk = body.skin(rot, off)
        sv = a7_fk.skinned(body.verts, sk)
        ar, al = F.attach_right(body.piv, sk), F.attach_left(body.piv, sk)
        grip, grip_l = F.m_pt(ar, (0, 0, 0)), F.m_pt(al, (0, 0, 0))
        out = {'sword_in': {}, 'sword_through': {}, 'shield_in': {}, 'shield_through': {}, 'sword_shield': 0}
        parts = body.part
        if sword:
            back = inverse_rt(ar)
            for i, p in sv.items():
                part = parts[i]
                if part in ('hand_r', 'prop_r') or (part == 'forearm_r' and math.dist(p, grip) < 4.0):
                    continue
                if self.sword.inside(F.m_pt(back, p), self.margin):
                    out['sword_in'][part] = out['sword_in'].get(part, 0) + 1
            lines = [(F.m_pt(ar, a), F.m_pt(ar, b)) for a, b in self.blade_lines]
            out['sword_through'] = self.through(lines, sv, ('hand_r', 'prop_r', 'forearm_r'))
        if shield:
            back = inverse_rt(al)
            for i, p in sv.items():
                part = parts[i]
                if part in ('hand_l', 'prop_l', 'forearm_l'):
                    continue
                if self.shield.inside(F.m_pt(back, p), self.margin):
                    out['shield_in'][part] = out['shield_in'].get(part, 0) + 1
            lines = [(F.m_pt(al, a), F.m_pt(al, b)) for a, b in self.shield_rim]
            out['shield_through'] = self.through(lines, sv, ('hand_l', 'prop_l', 'forearm_l'))
        if sword and shield:
            back = inverse_rt(al)
            out['sword_shield'] = sum(1 for q in self.blade_points if self.shield.inside(F.m_pt(back, F.m_pt(ar, q)), 0.2))
        return out

    def through(self, lines, sv, skip):
        lo = [min(min(a[k], b[k]) for a, b in lines) - 1 for k in range(3)]
        hi = [max(max(a[k], b[k]) for a, b in lines) + 1 for k in range(3)]
        hits = {}
        parts = self.body.part
        for t in self.body.tris:
            if parts[t[0]] in skip or parts[t[1]] in skip or parts[t[2]] in skip:
                continue
            a, b, c = sv[t[0]], sv[t[1]], sv[t[2]]
            if any(max(a[k], b[k], c[k]) < lo[k] or min(a[k], b[k], c[k]) > hi[k] for k in range(3)):
                continue
            for p0, p1 in lines:
                if seg_tri(p0, p1, a, b, c) is not None:
                    part = parts[t[0]]
                    hits[part] = hits.get(part, 0) + 1
                    break
        return hits


def summary(r):
    bits = []
    for what in ('sword_in', 'sword_through', 'shield_in', 'shield_through'):
        if r[what]:
            bits.append(what + ' ' + ', '.join(f'{p} {n}' for p, n in sorted(r[what].items())))
    if r['sword_shield']:
        bits.append(f'sword in the shield {r["sword_shield"]} points')
    return '; '.join(bits)


def run(body, frames, fps=30, label='', sword=True, shield=True, every=1):
    """frames: [(rot21, offset in hips' heights)]."""
    c = Clash(body)
    bad = []
    for f in range(0, len(frames), every):
        rot, off = frames[f]
        rot = list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3
        off = tuple(x * body.hips_z for x in off)
        r = c.frame(rot, off, sword, shield)
        s = summary(r)
        if s:
            bad.append((f / fps, s))
    print(f'== {label}: {len(frames)} frames; frames where a prop meets him or the other prop: {len(bad)}')
    for t, s in bad:
        print(f'  t={t:4.2f}: {s}')
    return bad


def main():
    root = sys.argv[1]
    body = a7_fk.Soldier(root)
    sword = '--no-sword' not in sys.argv
    for key in [a for a in sys.argv[2:] if not a.startswith('--')]:
        clip = body.clip(key)
        run(body, clip.frames, clip.fps, key + ('' if sword else ' (no sword)'), sword=sword)


if __name__ == '__main__':
    main()
