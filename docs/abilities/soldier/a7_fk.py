"""A7 (2026-12-24): the Soldier posed exactly as the client poses him, from the bundle's own files:
his model (assets/built/content/avatars/striker.gmm: the look `striker_mail`), the sword and the
shield as built (props/sword.gmm, props/shield.gmm), the clips (assets/content/anims/<key>.gmk with
their marks from anims.toml). The maths is fkbase.py's (A6's copy of A5's a5_fk.py: gm-model
`Clip::sample`, `pose::skin_matrices`, `prop_attach`, `prop_attach_left`, the grips), checked
against pose.rs on 2026-12-24. Read-only on the repository. Pure Python.

    python3 -I a7_fk.py ROOT KEY [KEY ...]     every frame's anchors of each clip

Model space: +X forward, +Y left, +Z up, units (32 a metre), the origin on the floor between his
feet. The prop points are SOLDIER-KIT.md 0.3's, measured on the built meshes: the sword's TIP
(31.2, 0, 0), MID (18.8, 0, 0), BASE (6.5, 0, 0), the grip at the origin, the edge along the
prop's Y; the shield's centre (0, 0, 2.1), its boss (0, 0, 4.5), its face's normal the prop's +Z,
the face a plate 20.6 (prop X) by 16 (prop Y) from z 2 to 4.5.
"""
import math
import os
import struct
import sys
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fkbase as F  # noqa: E402

B = F.B
NAMES = F.NAMES
PARENTS = F.PARENTS
TIP, MID, BASE = (31.2, 0.0, 0.0), (18.8, 0.0, 0.0), (6.5, 0.0, 0.0)
SHIELD_C, BOSS = (0.0, 0.0, 2.1), (0.0, 0.0, 4.5)
EYE = 46.0
# anim.rs: the fade into each stance, and the recovery's most speed.
FADE = {'idle': 0.12, 'windup': 0.07, 'swing': 0.05, 'recover': 0.16, 'cast': 0.12, 'parry': 0.06,
        'stagger': 0.06, 'down': 0.09, 'guard': 0.12, 'dead': 0.12}
RECOVER_MOST = 2.0


def mesh(path):
    """A `.gmm`'s vertices (position, joints, weights) and triangles."""
    b = open(path, 'rb').read()
    fmt = b[7]
    raw = zlib.decompress(b[12 + (32 if fmt == 2 else 0):])
    scale = struct.unpack('<3f', raw[0:12])
    o = 20 + 12 * 24
    nv, ni = struct.unpack('<II', raw[o:o + 8])
    o += 16
    verts = []
    for i in range(nv):
        x, y, z = struct.unpack('<3h', raw[o + 24 * i:o + 24 * i + 6])
        j = raw[o + 24 * i + 16:o + 24 * i + 20]
        w = raw[o + 24 * i + 20:o + 24 * i + 24]
        verts.append(((x / 32767 * scale[0], y / 32767 * scale[1], z / 32767 * scale[2]), tuple(j), tuple(w)))
    o += 24 * nv
    idx = struct.unpack(f'<{ni}H', raw[o:o + 2 * ni])
    return verts, [idx[k:k + 3] for k in range(0, ni, 3)]


def heaviest(j, w):
    return NAMES[max(zip(w, j))[1]]


def skinned(verts, sk, keep=None):
    """The vertices skinned as the characters' shader skins them (linear blend by the four
    joints' weights); `keep` an index set to skin only those."""
    out = {}
    for i, (p, j, w) in enumerate(verts):
        if keep is not None and i not in keep:
            continue
        acc0 = acc1 = acc2 = 0.0
        tot = sum(w) or 1
        for ji, wi in zip(j, w):
            if wi:
                m = sk[ji]
                f = wi / tot
                acc0 += (m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3]) * f
                acc1 += (m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3]) * f
                acc2 += (m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3]) * f
        out[i] = (acc0, acc1, acc2)
    return out


class Soldier:
    def __init__(self, root):
        self.root = root
        built = os.path.join(root, 'assets/built/content')
        self.m = F.gmm(os.path.join(built, 'avatars/striker.gmm'))
        self.verts, self.tris = mesh(os.path.join(built, 'avatars/striker.gmm'))
        self.part = [heaviest(j, w) for _, j, w in self.verts]
        self.piv, self.mask = self.m['pivots'], self.m['mask']
        self.hips_z = self.piv[B['hips']][2]
        self.sword, self.sword_tris = mesh(os.path.join(built, 'props/sword.gmm'))
        self.shield, self.shield_tris = mesh(os.path.join(built, 'props/shield.gmm'))
        self.rows = F.load_root(root)
        self.cache = {}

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
        p = {'skin': sk, 'ar': ar, 'al': al,
             'TIP': F.m_pt(ar, TIP), 'MID': F.m_pt(ar, MID), 'BASE': F.m_pt(ar, BASE), 'GRIP': F.m_pt(ar, (0, 0, 0)),
             'EDGE': F.m_dir(ar, (0.0, 1.0, 0.0)), 'FLAT': F.m_dir(ar, (0.0, 0.0, 1.0)),
             'SHIELD': F.m_pt(al, SHIELD_C), 'BOSS': F.m_pt(al, BOSS), 'SHIELD_N': F.m_dir(al, (0.0, 0.0, 1.0)),
             'SHIELD_UP': F.m_dir(al, (1.0, 0.0, 0.0)),
             'FIST_R': self.at(sk, 'prop_r'), 'FIST_L': self.at(sk, 'prop_l')}
        for n in ('hips', 'spine', 'chest', 'neck', 'head', 'upper_arm_r', 'forearm_r', 'hand_r', 'upper_arm_l',
                  'forearm_l', 'hand_l', 'thigh_l', 'shin_l', 'foot_l', 'toe_l', 'thigh_r', 'shin_r', 'foot_r', 'toe_r'):
            p[n] = self.at(sk, n)
        return p

    def pose_at(self, key, s):
        return self.clip(key).sample(s, self.hips_z)


def stance_seconds(clip, stance, t, act):
    """anim::clip_seconds: where in `clip` a stance `t` s old is, with the ability's times
    `act` = (windup, active, recover) in seconds (None: the clip's own)."""
    end = clip.seconds()
    s, r = clip.strike, clip.rest
    share = lambda of: min(t / of, 1.0) if of > 0 else 1.0
    if stance == 'windup':
        if s is None:
            return min(t, end)
        return share(act[0]) * s if act else min(t, s)
    if stance == 'swing':
        s0, r0 = (s or 0.0), (r if r is not None else end)
        return s0 + share(act[1]) * (r0 - s0) if act else min(s0 + t, r0)
    if stance == 'recover':
        r0 = r if r is not None else 0.0
        rate = min(max((end - r0) / act[2], 1.0), RECOVER_MOST) if act and act[2] > 0 else 1.0
        return min(r0 + t * rate, end)
    if stance == 'cast':
        if s is not None and act:
            if t < act[0]:
                return share(act[0]) * s
            return min(s + (t - act[0]), end)
        return min(t, end)
    if clip.looped:
        return t
    return min(t, end)


def ticks(ms, hz):
    return -(-ms * hz // 1000)


def blow_times(ability, hz):
    """(windup, active, recover) seconds of a blow at a rate, rounded up to ticks as gm-content
    rounds them (timeline.txt)."""
    w, a, r = ability
    return ticks(w, hz) / hz, ticks(a, hz) / hz, ticks(r, hz) / hz


def bearing(p):
    """About his vertical axis, 0 ahead, + to his left (degrees)."""
    return math.degrees(math.atan2(p[1], p[0]))


def fmt(v, w=5, d=1):
    return F.fmt(v, w, d)


def main():
    root = sys.argv[1]
    body = Soldier(root)
    piv = body.piv
    print(f'his model: frame {body.m["frame"]}, mask {body.mask:#x}, hips {body.hips_z:.2f}, head bone {piv[B["head"]][2]:.2f}, '
          f'{len(body.verts)} vertices, {len(body.tris)} triangles')
    for key in sys.argv[2:]:
        c = body.clip(key)
        print(f'== {key}: {len(c.frames)} frames, {c.seconds():.2f} s, strike {c.strike}, rest {c.rest}')
        for f in range(len(c.frames)):
            t = f / c.fps
            p = body.points(*body.pose_at(key, t))
            mark = (' <- strike' if c.strike is not None and abs(t - c.strike) < 1e-6 else '') + \
                   (' <- rest' if c.rest is not None and abs(t - c.rest) < 1e-6 else '')
            print(f'  {t:4.2f} tip {fmt(p["TIP"])} b {bearing(p["TIP"]):6.1f} | grip {fmt(p["GRIP"])} | shield {fmt(p["SHIELD"])} '
                  f'n {fmt(p["SHIELD_N"], 5, 2)} | fist_r {fmt(p["FIST_R"])} fist_l {fmt(p["FIST_L"])} | head z {p["head"][2]:4.1f} '
                  f'hips {fmt(p["hips"])} | feet {fmt(p["foot_l"])} {fmt(p["foot_r"])}{mark}')


if __name__ == '__main__':
    main()
