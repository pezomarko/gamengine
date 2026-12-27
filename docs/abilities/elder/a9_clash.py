"""A9 (2026-12-25): do the book and the wand pass through her, or through each other? Her mesh skinned as
the GPU skins it, the props placed by `prop_attach` (the wand) and `prop_attach_left` (the book), every
frame of a clip (or of a row's frames before it is baked). The props' volumes, in prop space:

- the book: its box, 8.5 by 6.8 by 2.4 u (x -4.26..4.26, y -0.51..6.24, z -1.22..1.22), read from the
  built mesh; its twelve edges;
- the wand: along its X in bins of 1 u, the extents of its section (a7_clash.Shape), from the butt
  (x -4.25) to the tip (11.2); its centre line.

Tests a frame: her skinned vertices inside a prop's volume grown by a margin (0.4 u: a graze; 0: in),
and the prop's lines (the book's edges, the wand's centre line) crossing her skin's triangles; the
wand's points inside the book. The hand that holds a prop is left out of that prop's tests (the left
hand and the left forearm within 3.5 u of the book's grip; the right hand and the right forearm within
4 u of the wand's grip). Each hit is named by the heaviest joint of the vertices (the part of her).

    python3 -I a9_clash.py ROOT KEY [KEY ...] [--margin M]       the baked clips
"""
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a9_fk  # noqa: E402

F, S = a9_fk.F, a9_fk.S
sys.path.insert(0, os.path.join(a9_fk.HERE, '..', 'soldier'))
import a7_clash  # noqa: E402

LEFT = ('hand_l', 'prop_l')
RIGHT = ('hand_r', 'prop_r')


def inverse_rt(m):
    return a7_clash.inverse_rt(m)


def seg_tri(p0, p1, a, b, c):
    return a7_clash.seg_tri(p0, p1, a, b, c)


class Clash:
    def __init__(self, body, margin=0.4):
        self.body = body
        self.margin = margin
        self.wand = a7_clash.Shape(body.wand)
        (x0, x1), (y0, y1), (z0, z1) = body.book_box
        self.box = (x0, x1, y0, y1, z0, z1)
        c = [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]
        self.book_edges = [(c[i], c[j]) for i in range(8) for j in range(i + 1, 8)
                           if sum(1 for k in range(3) if c[i][k] != c[j][k]) == 1]
        self.wand_line = [(body.BUTT, body.TIP)]
        self.wand_points = [(x, 0.0, 0.0) for x in [body.BUTT[0] + 0.5 * i for i in range(32)] if x <= body.TIP[0]]

    def book_depth(self, q, margin):
        x0, x1, y0, y1, z0, z1 = self.box
        d = min(q[0] - (x0 - margin), (x1 + margin) - q[0], q[1] - (y0 - margin), (y1 + margin) - q[1],
                q[2] - (z0 - margin), (z1 + margin) - q[2])
        return d if d > 0 else 0.0

    def frame(self, rot, off, margin=None, book=True, wand=True):
        """rot: 24 rotations; off: the body's offset in units."""
        margin = self.margin if margin is None else margin
        body = self.body
        sk = body.skin(rot, off)
        sv = S.skinned(body.verts, sk)
        ar, al = F.attach_right(body.piv, sk), F.attach_left(body.piv, sk)
        grip_r, grip_l = F.m_pt(ar, (0, 0, 0)), F.m_pt(al, (0, 0, 0))
        parts = body.part
        out = {'book_in': {}, 'book_deep': 0.0, 'book_through': {}, 'wand_in': {}, 'wand_through': {}, 'wand_book': 0}
        if book:
            back = inverse_rt(al)
            for i, p in sv.items():
                part = parts[i]
                if part in LEFT or (part == 'forearm_l' and math.dist(p, grip_l) < 3.5):
                    continue
                d = self.book_depth(F.m_pt(back, p), margin)
                if d > 0:
                    out['book_in'][part] = out['book_in'].get(part, 0) + 1
                    out['book_deep'] = max(out['book_deep'], d - margin)
            lines = [(F.m_pt(al, a), F.m_pt(al, b)) for a, b in self.book_edges]
            out['book_through'] = self.through(lines, sv, lambda i, p: parts[i] in LEFT or
                                               (parts[i] == 'forearm_l' and math.dist(p, grip_l) < 3.5))
        if wand:
            back = inverse_rt(ar)
            for i, p in sv.items():
                part = parts[i]
                if part in RIGHT or (part == 'forearm_r' and math.dist(p, grip_r) < 4.0):
                    continue
                if self.wand.inside(F.m_pt(back, p), margin):
                    out['wand_in'][part] = out['wand_in'].get(part, 0) + 1
            lines = [(F.m_pt(ar, a), F.m_pt(ar, b)) for a, b in self.wand_line]
            out['wand_through'] = self.through(lines, sv, lambda i, p: parts[i] in RIGHT or
                                               (parts[i] == 'forearm_r' and math.dist(p, grip_r) < 4.0))
        if book and wand:
            bb = inverse_rt(al)
            out['wand_book'] = sum(1 for q in self.wand_points if self.book_depth(F.m_pt(bb, F.m_pt(ar, q)), 0.3) > 0)
        return out

    def through(self, lines, sv, skip):
        lo = [min(min(a[k], b[k]) for a, b in lines) - 1 for k in range(3)]
        hi = [max(max(a[k], b[k]) for a, b in lines) + 1 for k in range(3)]
        hits = {}
        parts = self.body.part
        for t in self.body.tris:
            a, b, c = sv[t[0]], sv[t[1]], sv[t[2]]
            if any(max(a[k], b[k], c[k]) < lo[k] or min(a[k], b[k], c[k]) > hi[k] for k in range(3)):
                continue
            if skip(t[0], a) or skip(t[1], b) or skip(t[2], c):
                continue
            for p0, p1 in lines:
                if seg_tri(p0, p1, a, b, c) is not None:
                    part = parts[t[0]]
                    hits[part] = hits.get(part, 0) + 1
                    break
        return hits


def summary(r):
    bits = []
    for what in ('book_in', 'book_through', 'wand_in', 'wand_through'):
        if r[what]:
            bits.append(what + ' ' + ', '.join(f'{p} {n}' for p, n in sorted(r[what].items())))
    if r['book_in']:
        bits.append(f'book {r["book_deep"]:.2f} u deep past the margin')
    if r['wand_book']:
        bits.append(f'wand in the book {r["wand_book"]} points')
    return '; '.join(bits)


def run(body, frames, fps=30, label='', margin=0.4, book=True, wand=True, quiet=False):
    """frames: [(rot21, offset in hips' heights)]. Returns [(t, summary)] of the frames that meet."""
    c = Clash(body, margin)
    bad = []
    for f in range(len(frames)):
        rot, off = frames[f]
        r = c.frame(list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * body.hips_z for x in off), margin, book, wand)
        s = summary(r)
        if s:
            bad.append((f / fps, s))
    if not quiet:
        print(f'== {label}: {len(frames)} frames; margin {margin} u; frames where a prop meets her or the other prop: {len(bad)}')
        for t, s in bad:
            print(f'  t={t:4.2f}: {s}')
    return bad


def main():
    root = sys.argv[1]
    margin = float(sys.argv[sys.argv.index('--margin') + 1]) if '--margin' in sys.argv else 0.4
    model = sys.argv[sys.argv.index('--model') + 1] if '--model' in sys.argv else 'elder'
    body = a9_fk.Elder(root, model)
    skip = {sys.argv[sys.argv.index(a) + 1] for a in ('--margin', '--model') if a in sys.argv}
    for key in [a for a in sys.argv[2:] if not a.startswith('--') and a not in skip]:
        clip = body.clip(key)
        run(body, clip.frames, clip.fps, key, margin, wand='--no-wand' not in sys.argv, book='--no-book' not in sys.argv)


if __name__ == '__main__':
    main()
