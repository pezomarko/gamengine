"""A7 (2026-12-24): a `[[clip]]` row's frames exactly as scripts/art/clips.py bakes them (its own
functions, read from the worktree's file and run without its `main`), from the Blender samples a
bake left in a work folder (ual1.json, ual2.json): so a key can be tried and measured on his body
without writing anything. Read-only on the repository.

    import a7_rows; frames = a7_rows.Rows(ROOT, WORK).frames(row)   # [(rot[21], offset), ...] at 30/s

`offset` is in hips' heights (the body multiplies it by its own); rot are (x, y, z, w) in the
game's axes, each bone relative to its parent's posed frame, as a `.gmk` frame holds them.
"""
import json
import math
import os
import sys


def pipeline(root):
    """clips.py's functions, without running it."""
    path = os.path.join(root, 'scripts/art/clips.py')
    src = open(path).read()
    body, tail = src.rsplit('\nmain()', 1)
    assert tail.strip() == '', 'clips.py ends with main(): the split found something else'
    ns = {'__file__': path, '__name__': 'clips_functions'}
    exec(compile(body, path, 'exec'), ns)
    return ns


class Rows:
    def __init__(self, root, work):
        self.root = root
        self.p = pipeline(root)
        self.samples = {}
        for lib in ('ual1', 'ual2'):
            f = os.path.join(work, f'{lib}.json')
            if os.path.isfile(f):
                self.samples[lib] = json.load(open(f))

    def base(self, row):
        """The source's frames after `cut`, before any change (what clips.py feeds `changed`)."""
        source = row['source'] if isinstance(row['source'], list) else [row['source']]
        frames = []
        for k, s in enumerate(source):
            lib, name = s.split(':')
            got = self.samples[lib]
            pelvis = got['pelvis_rest'][1]
            part = self.p['locals_of'](got['clips'][name]['frames'], pelvis)
            frames += part[1:] if k else part
        fps = 30
        if 'cut' in row:
            spans = row['cut'] if isinstance(row['cut'][0], list) else [row['cut']]
            kept = []
            for k, (a, b) in enumerate(spans):
                first, last = int(round(a * fps)), int(round(b * fps))
                kept += frames[first + (1 if k else 0):last + 1]
            frames = kept
        return frames

    def frames(self, row):
        return self.p['changed'](self.base(row), row, 30)

    def turns(self, text):
        return self.p['turns'](text)


def euler_zyx(q):
    """q = Rz(a) Ry(b) Rx(c), the rows' left-to-right product: (a, b, c) degrees (A5's)."""
    x, y, z, w = q
    r00 = 1 - 2 * (y * y + z * z)
    r10 = 2 * (x * y + z * w)
    r20 = 2 * (x * z - y * w)
    r21 = 2 * (y * z + x * w)
    r22 = 1 - 2 * (x * x + y * y)
    b = math.degrees(math.asin(max(-1.0, min(1.0, -r20))))
    a = math.degrees(math.atan2(r10, r00))
    c = math.degrees(math.atan2(r21, r22))
    return a, b, c


def text_of(q, digits=1):
    """A rotation as a row writes it, `rz(a) ry(b) rx(c)`."""
    a, b, c = euler_zyx(q)
    parts = [f'r{n}({round(v, digits):g})' for n, v in (('z', a), ('y', b), ('x', c)) if abs(round(v, digits)) >= 10 ** -digits]
    return ' '.join(parts) or 'rx(0)'


def qangle(a, b):
    """The angle between two rotations, in degrees (atan2 of a^-1 b: well conditioned near 0;
    acos of the dot product has a floor of about 0.2 degrees in floats)."""
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    x = aw * bx - ax * bw - ay * bz + az * by
    y = aw * by + ax * bz - ay * bw - az * bx
    z = aw * bz - ax * by + ay * bx - az * bw
    w = aw * bw + ax * bx + ay * by + az * bz
    return math.degrees(2 * math.atan2(math.sqrt(x * x + y * y + z * z), abs(w)))


if __name__ == '__main__':
    import tomllib
    root, work = sys.argv[1], sys.argv[2]
    rows = {c['key']: c for c in tomllib.load(open(os.path.join(root, 'assets/content/anims.toml'), 'rb'))['clip']}
    r = Rows(root, work)
    for key in sys.argv[3:]:
        fr = r.frames(rows[key])
        print(key, len(fr), 'frames')
