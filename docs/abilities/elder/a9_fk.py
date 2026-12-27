"""A9 (2026-12-25): the Elder posed exactly as the client poses her, with the wand and the book, for
solving and checking her clips. Her model (assets/built/content/avatars/elder.gmm), the wand and the
focus as built (props/wand.gmm, props/focus.gmm), the clips (assets/content/anims/<key>.gmk with their
marks from anims.toml). The maths is ../soldier/fkbase.py (gm-model `Clip::sample`,
`pose::skin_matrices`, `prop_attach`, `prop_attach_left`, the grips) and the skinning of
../soldier/a7_fk.py. Read-only on the repository. Pure Python.

    python3 -I a9_fk.py ROOT KEY [KEY ...]     every frame's anchors of each clip

Model space: +X forward, +Y left, +Z up, units (32 a metre), the origin on the floor between her feet.
The prop points (ELDER-KIT.md 0.3, measured on the built meshes): the wand's TIP (11.2, -0.7, 0), its
butt at x -4.25, the grip at the origin; the book a box 8.5 (prop X) by 6.8 (prop Y, from -0.5 to 6.2)
by 2.4 (prop Z): BOOK its centre (0, 2.86, 0), BOOK_N its outer cover's normal (the prop's +Z),
BOOK_TOP the middle of its far edge (0, 6.24, 0), BOOK_UP the way from the spine to that edge (+Y).
"""
import math
import os
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'soldier'))
import fkbase as F  # noqa: E402
import a7_fk as S  # noqa: E402

B = F.B
NAMES = F.NAMES
FPS = 30
EYE = 46.0


class Elder:
    def __init__(self, root, model='elder'):
        self.root = root
        built = os.path.join(root, 'assets/built/content')
        self.m = F.gmm(os.path.join(built, f'avatars/{model}.gmm'))
        self.verts, self.tris = S.mesh(os.path.join(built, f'avatars/{model}.gmm'))
        self.part = [S.heaviest(j, w) for _, j, w in self.verts]
        self.piv, self.mask = self.m['pivots'], self.m['mask']
        self.hips_z = self.piv[B['hips']][2]
        self.wand, self.wand_tris = S.mesh(os.path.join(built, 'props/wand.gmm'))
        self.book, self.book_tris = S.mesh(os.path.join(built, 'props/focus.gmm'))
        self.rows = F.load_root(root)
        self.cache = {}
        far = max(self.wand, key=lambda v: v[0][0] ** 2 + v[0][1] ** 2 + v[0][2] ** 2)
        self.TIP = far[0]
        self.BUTT = (min(p[0] for p, _, _ in self.wand), 0.0, 0.0)
        xs = [p[0] for p, _, _ in self.book]
        ys = [p[1] for p, _, _ in self.book]
        zs = [p[2] for p, _, _ in self.book]
        self.book_box = ((min(xs), max(xs)), (min(ys), max(ys)), (min(zs), max(zs)))
        (x0, x1), (y0, y1), (z0, z1) = self.book_box
        self.BOOK = ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
        self.BOOK_TOP = (0.0, y1, 0.0)

    def clip(self, key):
        if key not in self.cache:
            self.cache[key] = F.clip(self.root, self.rows, key)
        return self.cache[key]

    def skin(self, rot, off):
        return F.skin(self.piv, self.mask, rot, off)

    def at(self, sk, name):
        return F.m_pt(sk[B[name]], self.piv[B[name]])

    def points(self, rot, off):
        """The anchors of a pose: rot the 24 rotations, off the body's offset in units."""
        sk = self.skin(rot, off)
        ar, al = F.attach_right(self.piv, sk), F.attach_left(self.piv, sk)
        p = {'skin': sk, 'ar': ar, 'al': al,
             'TIP': F.m_pt(ar, self.TIP), 'GRIP': F.m_pt(ar, (0.0, 0.0, 0.0)), 'BUTT': F.m_pt(ar, self.BUTT),
             'WAND_DIR': unit(F.m_dir(ar, self.TIP)),
             'BOOK': F.m_pt(al, self.BOOK), 'BOOK_TOP': F.m_pt(al, self.BOOK_TOP), 'BOOK_GRIP': F.m_pt(al, (0.0, 0.0, 0.0)),
             'BOOK_N': F.m_dir(al, (0.0, 0.0, 1.0)), 'BOOK_UP': F.m_dir(al, (0.0, 1.0, 0.0)),
             'BOOK_X': F.m_dir(al, (1.0, 0.0, 0.0)),
             'PALM_R': self.at(sk, 'prop_r'), 'PALM_L': self.at(sk, 'prop_l')}
        for n in ('hips', 'spine', 'chest', 'neck', 'head', 'upper_arm_r', 'forearm_r', 'hand_r', 'upper_arm_l',
                  'forearm_l', 'hand_l', 'thigh_l', 'shin_l', 'foot_l', 'toe_l', 'thigh_r', 'shin_r', 'foot_r', 'toe_r'):
            p[n] = self.at(sk, n)
        return p

    def frame_points(self, frame):
        """A clip frame (rot21, offset in hips' heights) as points."""
        rot, off = frame
        return self.points(list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * self.hips_z for x in off))

    def pose_at(self, key, s):
        return self.clip(key).sample(s, self.hips_z)


def unit(v):
    n = math.sqrt(sum(c * c for c in v)) or 1.0
    return tuple(c / n for c in v)


def fmt(v, w=5, d=1):
    return F.fmt(v, w, d)


def bearing(p):
    return math.degrees(math.atan2(p[1], p[0]))


def main():
    root = sys.argv[1]
    body = Elder(root)
    for key in sys.argv[2:]:
        c = body.clip(key)
        print(f'== {key}: {len(c.frames)} frames, {c.seconds():.2f} s, strike {c.strike}, rest {c.rest}')
        for f in range(len(c.frames)):
            t = f / c.fps
            p = body.points(*body.pose_at(key, t))
            mark = ' <- strike' if c.strike is not None and abs(t - c.strike) < 0.5 / c.fps else ''
            print(f'  {t:4.2f} tip {fmt(p["TIP"])} | grip {fmt(p["GRIP"])} | book {fmt(p["BOOK"])} n {fmt(p["BOOK_N"], 5, 2)} '
                  f'up {fmt(p["BOOK_UP"], 5, 2)} | head {fmt(p["head"])} | feet {fmt(p["foot_l"])} {fmt(p["foot_r"])}{mark}')


if __name__ == '__main__':
    main()
