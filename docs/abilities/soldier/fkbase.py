"""The forward kinematics the client poses a body with, for the Soldier's kit (A6, team Abilities,
designer seat, 2026-12-24). A copy of the functions of ../sorceress/a5_fk.py (A5, which follows
gm-model `Clip::sample`, `pose::skin_matrices`, `pose::prop_attach`, `pose::grip_right`), with the
left grip (`pose::grip_left`, `prop_attach_left`) added for the shield, and `anim::clip_seconds`
for the blow's three stances. Read-only: it reads files extracted from the abilities branch
(`git archive skills/standard ...`) into a folder given on the command line. Pure Python.

Model space: +X forward, +Y left, +Z up, units (32 a metre), origin on the floor between the feet.
"""
import math
import os
import struct
import zlib

BONES = 24
DRIVEN = 21
NAMES = ['hips', 'spine', 'chest', 'neck', 'head', 'clavicle_l', 'upper_arm_l', 'forearm_l', 'hand_l',
         'clavicle_r', 'upper_arm_r', 'forearm_r', 'hand_r', 'thigh_l', 'shin_l', 'foot_l', 'toe_l',
         'thigh_r', 'shin_r', 'foot_r', 'toe_r', 'prop_r', 'prop_l', 'prop_back']
PARENTS = [-1, 0, 1, 2, 3, 2, 5, 6, 7, 2, 9, 10, 11, 0, 13, 14, 15, 0, 17, 18, 19, 12, 8, 2]
B = {n: i for i, n in enumerate(NAMES)}
FRAME_BYTES = DRIVEN * 6 + 6

# anim.rs fade_secs, RECOVER_MOST
FADE = {'windup': 0.07, 'swing': 0.05, 'recover': 0.16, 'parry': 0.06, 'stagger': 0.06, 'down': 0.09}
FADE_SECS = 0.12
RECOVER_MOST = 2.0


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)


def qnorm(q):
    n = math.sqrt(sum(c * c for c in q))
    return tuple(c / n for c in q)


def qlerp(a, b, s):
    d = sum(x * y for x, y in zip(a, b))
    bias = 1.0 if d >= 0.0 else -1.0
    return qnorm(tuple(x + (y * bias - x) * s for x, y in zip(a, b)))


def qrot(q, v):
    x, y, z, w = q
    tx, ty, tz = 2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx)


def m_rt(q, t):
    x, y, z, w = q
    return [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w), t[0]],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w), t[1]],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y), t[2]],
            [0.0, 0.0, 0.0, 1.0]]


def m_t(t):
    return m_rt((0.0, 0.0, 0.0, 1.0), t)


def m_mul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]


def m_pt(m, p):
    return tuple(m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3] for i in range(3))


def m_dir(m, d):
    return tuple(m[i][0] * d[0] + m[i][1] * d[1] + m[i][2] * d[2] for i in range(3))


def grip_right():
    s, c = math.sin(math.radians(12)), math.cos(math.radians(12))
    # Mat4::from_cols((c, s, 0), (s, -c, 0), (0, 0, -1)): rows below
    return [[c, s, 0.0, 0.0], [s, -c, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]


def grip_left():
    s, c = math.sin(math.radians(12)), math.cos(math.radians(12))
    # Mat4::from_cols((c, -s, 0), (s, c, 0), (0, 0, 1)): rows below
    return [[c, s, 0.0, 0.0], [-s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]


def gmm(path):
    """A `.gmm` (MODELS.md 5): its frame, bone mask, pivots and vertex positions."""
    b = open(path, 'rb').read()
    assert b[:4] == b'GMM1', path
    flags, frame, fmt = struct.unpack('<HBB', b[4:8])
    raw_len = struct.unpack('<I', b[8:12])[0]
    at = 12 + (32 if fmt == 2 else 0)
    raw = zlib.decompress(b[at:])
    assert len(raw) == raw_len
    scale = struct.unpack('<3f', raw[0:12])
    mask = struct.unpack('<I', raw[16:20])[0]
    piv = [struct.unpack('<3f', raw[20 + 12 * i:32 + 12 * i]) for i in range(BONES)]
    o = 20 + 12 * BONES
    nv, ni = struct.unpack('<II', raw[o:o + 8])
    o += 16
    verts = []
    for i in range(nv):
        x, y, z = struct.unpack('<3h', raw[o + 24 * i:o + 24 * i + 6])
        joints = raw[o + 24 * i + 16:o + 24 * i + 20]
        weights = raw[o + 24 * i + 20:o + 24 * i + 24]
        verts.append(((x / 32767 * scale[0], y / 32767 * scale[1], z / 32767 * scale[2]), tuple(joints), tuple(weights)))
    return {'frame': frame, 'mask': mask, 'pivots': piv, 'verts': verts, 'scale': scale}


def unpack_quat(b):
    w = struct.unpack('<3H', b)
    dropped = (w[0] >> 15) | ((w[1] >> 15) << 1)
    three = [((v & 0x7fff) - 16384.0) / (16383.0 * math.sqrt(2)) for v in w]
    last = math.sqrt(max(0.0, 1.0 - sum(c * c for c in three)))
    q, k = [], 0
    for i in range(4):
        if i == dropped:
            q.append(last)
        else:
            q.append(three[k])
            k += 1
    return qnorm(tuple(q))


class Clip:
    def __init__(self, path, strike=None, rest=None, looped=False):
        b = open(path, 'rb').read()
        assert b[:4] == b'GMKC'
        _, self.fps, n, self.stride = struct.unpack('<BBHf', b[4:12])
        self.frames = []
        for f in range(n):
            o = 12 + f * FRAME_BYTES
            rot = [unpack_quat(b[o + 6 * i:o + 6 * i + 6]) for i in range(DRIVEN)]
            off = tuple(v / 8192 for v in struct.unpack('<3h', b[o + 126:o + 132]))
            self.frames.append((rot, off))
        self.strike = None if strike is None else round(strike * self.fps) / self.fps
        self.rest = None if rest is None else round(rest * self.fps) / self.fps
        self.looped = looped

    def seconds(self):
        return (len(self.frames) - 1) / self.fps

    def sample(self, s, hips_z):
        last = len(self.frames) - 1
        if self.looped:
            f = (s * self.fps) % last
        else:
            f = min(max(s, 0.0) * self.fps, last)
        i = min(int(math.floor(f)), last)
        j = min(i + 1, last)
        t = f - i
        (a, ao), (b, bo) = self.frames[i], self.frames[j]
        rot = [qlerp(a[k], b[k], t) for k in range(DRIVEN)] + [(0.0, 0.0, 0.0, 1.0)] * 3
        off = tuple((x + (y - x) * t) * hips_z for x, y in zip(ao, bo))
        return rot, off

    def blow_seconds(self, stance, t, windup, active, recover):
        """anim::clip_seconds for WINDUP, SWING, RECOVER with the ability's own times (s)."""
        end = self.seconds()
        s = self.strike if self.strike is not None else 0.0
        r = self.rest if self.rest is not None else end
        share = lambda of: min(t / of, 1.0) if of > 0 else 1.0
        if stance == 'windup':
            return share(windup) * s
        if stance == 'swing':
            return s + share(active) * (r - s)
        rate = min(max((end - r) / recover, 1.0), RECOVER_MOST) if recover > 0 else 1.0
        return min(r + t * rate, end)


def skin(pivots, mask, rot, off):
    out = [None] * BONES
    for b in range(BONES):
        parent = m_t(off) if PARENTS[b] < 0 else out[PARENTS[b]]
        if not mask & (1 << b):
            out[b] = parent
        else:
            q, p = rot[b], pivots[b]
            qp = qrot(q, p)
            out[b] = m_mul(parent, m_rt(q, (p[0] - qp[0], p[1] - qp[1], p[2] - qp[2])))
    return out


def attach_right(pivots, sk):
    return m_mul(m_mul(sk[B['prop_r']], m_t(pivots[B['prop_r']])), grip_right())


def attach_left(pivots, sk):
    return m_mul(m_mul(sk[B['prop_l']], m_t(pivots[B['prop_l']])), grip_left())


def fmt(v, w=5, d=1):
    return '(' + ', '.join(f'{c:{w}.{d}f}' for c in v) + ')'


def load_root(root):
    import tomllib
    rows = {c['key']: c for c in tomllib.load(open(os.path.join(root, 'assets/content/anims.toml'), 'rb'))['clip']}
    return rows


def clip(root, rows, key):
    r = rows[key]
    return Clip(os.path.join(root, 'assets/content/anims', key + '.gmk'), r.get('strike'), r.get('rest'), r.get('loop', False))
