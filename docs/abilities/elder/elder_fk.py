"""A8 (2026-12-25): the Elder posed exactly as the client poses her, from the bundle's own files:
her model (assets/built/content/avatars/elder.gmm), the wand and the focus (the closed spellbook)
as built (props/wand.gmm, props/focus.gmm), the clips (assets/content/anims/<key>.gmk with their
marks from anims.toml). The maths is ../soldier/fkbase.py (A6's copy of A5's a5_fk.py: gm-model
`Clip::sample`, `pose::skin_matrices`, `prop_attach`, `prop_attach_left`, the grips) and the
skinning of ../soldier/a7_fk.py. Read-only on the repository. Pure Python.

    python3 -I elder_fk.py ROOT                 her body, the props' points, the clips her kit plays
    python3 -I elder_fk.py ROOT KEY [KEY ...]   every frame's anchors of each clip, and the clash

ROOT is a checkout (main at 673404b5 was used: the checkout).
Model space: +X forward, +Y left, +Z up, units (32 a metre), the origin on the floor between her feet.
"""
import math
import os
import sys
sys.dont_write_bytecode = True   # leave no cache in the other seats' folders

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'soldier'))
import fkbase as F  # noqa: E402
import a7_fk as S  # noqa: E402

B = F.B


def extents(verts):
    xs = [p[0] for p, _, _ in verts]
    ys = [p[1] for p, _, _ in verts]
    zs = [p[2] for p, _, _ in verts]
    return (min(xs), max(xs)), (min(ys), max(ys)), (min(zs), max(zs))


class Elder:
    def __init__(self, root):
        self.root = root
        built = os.path.join(root, 'assets/built/content')
        self.m = F.gmm(os.path.join(built, 'avatars/elder.gmm'))
        self.verts, self.tris = S.mesh(os.path.join(built, 'avatars/elder.gmm'))
        self.piv, self.mask = self.m['pivots'], self.m['mask']
        self.hips_z = self.piv[B['hips']][2]
        self.wand, self.wand_tris = S.mesh(os.path.join(built, 'props/wand.gmm'))
        self.book, self.book_tris = S.mesh(os.path.join(built, 'props/focus.gmm'))
        self.rows = F.load_root(root)
        self.cache = {}
        # The wand's tip: its vertex furthest from the grip (the prop's origin).
        far = max(self.wand, key=lambda v: v[0][0] ** 2 + v[0][1] ** 2 + v[0][2] ** 2)
        self.TIP = far[0]
        # The wand's axis: the mean of the vertices beyond half its length, as a direction.
        L = math.sqrt(sum(c * c for c in self.TIP))
        outer = [p for p, _, _ in self.wand if math.sqrt(sum(c * c for c in p)) > 0.5 * L]
        self.WAND_MID = tuple(sum(p[i] for p in outer) / len(outer) for i in range(3))
        (x0, x1), (y0, y1), (z0, z1) = extents(self.book)
        self.book_box = ((x0, x1), (y0, y1), (z0, z1))
        self.BOOK = ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)

    def clip(self, key):
        if key not in self.cache:
            self.cache[key] = F.clip(self.root, self.rows, key)
        return self.cache[key]

    def skin(self, rot, off):
        return F.skin(self.piv, self.mask, rot, off)

    def at(self, sk, name):
        return F.m_pt(sk[B[name]], self.piv[B[name]])

    def points(self, rot, off):
        sk = self.skin(rot, off)
        ar, al = F.attach_right(self.piv, sk), F.attach_left(self.piv, sk)
        (x0, x1), (y0, y1), (z0, z1) = self.book_box
        p = {'skin': sk, 'ar': ar, 'al': al,
             'TIP': F.m_pt(ar, self.TIP), 'GRIP': F.m_pt(ar, (0, 0, 0)), 'WAND_MID': F.m_pt(ar, self.WAND_MID),
             'BOOK': F.m_pt(al, self.BOOK),
             # the book's three axes in the world: the prop's X, Y, Z
             'BOOK_X': F.m_dir(al, (1.0, 0.0, 0.0)), 'BOOK_Y': F.m_dir(al, (0.0, 1.0, 0.0)),
             'BOOK_Z': F.m_dir(al, (0.0, 0.0, 1.0)),
             'PALM_R': self.at(sk, 'prop_r'), 'PALM_L': self.at(sk, 'prop_l')}
        for n in ('hips', 'chest', 'neck', 'head', 'upper_arm_l', 'upper_arm_r', 'hand_l', 'hand_r',
                  'foot_l', 'foot_r'):
            p[n] = self.at(sk, n)
        return p

    def pose_at(self, key, s):
        return self.clip(key).sample(s, self.hips_z)

    def book_clash(self, p, skinned=None):
        """Her skinned vertices inside the book's box (in the book's own space), the hands' own
        bones (hand_l, forearm_l, prop_l) left out: the hand holds the book."""
        al = p['al']
        inv = invert(al)
        (x0, x1), (y0, y1), (z0, z1) = self.book_box
        sk = p['skin']
        pts = skinned if skinned is not None else S.skinned(self.verts, sk)
        n = 0
        for i, q in pts.items():
            j = S.heaviest(self.verts[i][1], self.verts[i][2])
            if j in ('hand_l', 'forearm_l', 'prop_l'):
                continue
            b = F.m_pt(inv, q)
            if x0 <= b[0] <= x1 and y0 <= b[1] <= y1 and z0 <= b[2] <= z1:
                n += 1
        return n


def invert(m):
    """The inverse of a rigid 4x4 (rotation and translation), rows."""
    r = [[m[j][i] for j in range(3)] for i in range(3)]
    t = [m[0][3], m[1][3], m[2][3]]
    it = [-(r[i][0] * t[0] + r[i][1] * t[1] + r[i][2] * t[2]) for i in range(3)]
    return [r[0] + [it[0]], r[1] + [it[1]], r[2] + [it[2]], [0.0, 0.0, 0.0, 1.0]]


def bearing(p):
    return math.degrees(math.atan2(p[1], p[0]))


def fmt(v, w=5, d=1):
    return '(' + ', '.join(f'{c:{w}.{d}f}' for c in v) + ')'


def overview(body):
    piv = body.piv
    print(f'her model: frame {body.m["frame"]}, mask {body.mask:#x}, {len(body.verts)} vertices, {len(body.tris)} triangles')
    (x0, x1), (y0, y1), (z0, z1) = extents(body.verts)
    print(f'  rest-pose mesh extents x {x0:.1f}..{x1:.1f} y {y0:.1f}..{y1:.1f} z {z0:.1f}..{z1:.1f} (height {z1:.1f} u)')
    for n in ('hips', 'spine', 'chest', 'neck', 'head', 'clavicle_l', 'upper_arm_l', 'forearm_l', 'hand_l', 'prop_l',
              'clavicle_r', 'upper_arm_r', 'forearm_r', 'hand_r', 'prop_r', 'thigh_l', 'foot_l'):
        print(f'  pivot {n:12s} {fmt(piv[B[n]])}')
    sh = piv[B['upper_arm_r']]
    fist = piv[B['prop_r']]
    print(f'  shoulder off the centre line {abs(sh[1]):.1f} u; shoulder to prop_r {math.dist(sh, fist):.1f} u')
    print(f'wand: {len(body.wand)} vertices, {len(body.wand_tris)} triangles, extents {extents(body.wand)}')
    print(f'  TIP (furthest from the grip) {fmt(body.TIP, 5, 2)}, length {math.sqrt(sum(c * c for c in body.TIP)):.1f} u; '
          f'outer half mean {fmt(body.WAND_MID, 5, 2)}')
    print(f'book (focus): {len(body.book)} vertices, {len(body.book_tris)} triangles, box {body.book_box}')
    bx = [b - a for a, b in body.book_box]
    print(f'  size {bx[0]:.1f} x {bx[1]:.1f} x {bx[2]:.1f} u, centre {fmt(body.BOOK, 5, 2)}')
    rows = [r for r in body.rows.values()]
    print(f'clips with rows: {len(rows)}')


def run_clip(body, key):
    c = body.clip(key)
    print(f'== {key}: {len(c.frames)} frames, {c.seconds():.2f} s, strike {c.strike}, rest {c.rest}')
    worst = 0
    for f in range(len(c.frames)):
        t = f / c.fps
        p = body.points(*body.pose_at(key, t))
        n = body.book_clash(p)
        worst = max(worst, n)
        mark = ' <- strike' if c.strike is not None and abs(t - c.strike) < 0.5 / c.fps else ''
        print(f'  {t:4.2f} tip {fmt(p["TIP"])} b {bearing(p["TIP"]):6.1f} | grip {fmt(p["GRIP"])} | book {fmt(p["BOOK"])} '
              f'face {fmt(p["BOOK_Z"], 5, 2)} | palm_l {fmt(p["PALM_L"])} | head {fmt(p["head"])} | in her {n}{mark}')
    print(f'  most of her vertices inside the book in a frame: {worst}')


def main():
    root = sys.argv[1]
    body = Elder(root)
    if len(sys.argv) == 2:
        overview(body)
        return
    for key in sys.argv[2:]:
        run_clip(body, key)


if __name__ == '__main__':
    main()
