"""Whether the Soldier kit's wedges read through each camera and for onlookers (A6, 2026-12-24): the wedge's
rim (a band 8 u tall, 12 for a heavy blow), a foe's teeth (16 u wide, 8 tall) and an ally's dashes (40 on,
24 off), the front (a ring 4 u wide flat on the floor; the Shield Bash's standing, 10 u tall), the reach
crescent (10 u tall; 12 heavy), the guard band (7 u tall at r 24, its ends 12 u). Her kit's cameras and
projection (../sorceress/telegraph_check2.py, A4: Action 110 u behind the eye, 24 right, 12 up; Classic 240 u
along a 20-deg pitch and 90 up; First Person the eye), copied unchanged. A feature reads at 4 px or more; a
band at 3 px; under 2 px it is a smudge.

    python3 -I telegraph_check.py > telegraph_check.txt
"""
import math

W, H, FOV = 1920, 1080, 75.0
F = (H / 2) / math.tan(math.radians(FOV / 2))
BAND, TOOTH_W, TOOTH_H, DASH, GAP = 8.0, 16.0, 8.0, 40.0, 24.0


def sub(a, b): return tuple(x - y for x, y in zip(a, b))
def add(a, b): return tuple(x + y for x, y in zip(a, b))
def mul(a, k): return tuple(x * k for x in a)
def dot(a, b): return sum(x * y for x, y in zip(a, b))
def cross(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
def norm(a):
    n = math.sqrt(dot(a, a)); return mul(a, 1 / n)


def view_dir(yaw, pitch):
    y, p = math.radians(yaw), math.radians(pitch)
    return (math.cos(p) * math.cos(y), math.cos(p) * math.sin(y), -math.sin(p))


class Cam:
    def __init__(self, pos, fwd):
        self.pos, self.fwd = pos, norm(fwd)
        self.right = norm(cross(self.fwd, (0, 0, 1)))
        self.up = cross(self.right, self.fwd)

    def px(self, p):
        d = sub(p, self.pos)
        z = dot(d, self.fwd)
        if z <= 1:
            return None
        return (W / 2 + F * dot(d, self.right) / z, H / 2 - F * dot(d, self.up) / z)

    def seg(self, a, b):
        pa, pb = self.px(a), self.px(b)
        if pa is None or pb is None:
            return None
        return math.hypot(pa[0] - pb[0], pa[1] - pb[1])

    def on_screen(self, p):
        q = self.px(p)
        return q is not None and 0 <= q[0] <= W and 0 <= q[1] <= H


def action_cam(feet, yaw, pitch):
    eye = add(feet, (0, 0, 46))
    f = view_dir(yaw, pitch)
    y = math.radians(yaw)
    right = (math.sin(y), -math.cos(y), 0)
    return Cam(add(add(add(eye, mul(f, -110)), mul(right, 24)), (0, 0, 12)), f)


def classic_cam(feet, yaw, pitch=20.0, dist=240.0):
    centre = add(feet, (0, 0, 24))
    f = view_dir(yaw, pitch)
    return Cam(add(add(centre, mul(f, -dist)), (0, 0, 90 * dist / 240)), f)


def fp_cam(feet, yaw, pitch):
    return Cam(add(feet, (0, 0, 46)), view_dir(yaw, pitch))




def px_of(cam, a, b):
    if not (cam.on_screen(a) or cam.on_screen(b)):
        return None
    return cam.seg(a, b)


def feature(cam, p, along, band):
    up = add(p, (0, 0, band))
    return dict(band=px_of(cam, p, up), tooth=px_of(cam, add(p, (0, 0, band / 2)), add(add(p, (0, 0, band / 2)), mul(along, 16))),
                dash=px_of(cam, p, add(p, mul(along, 40))), gap=px_of(cam, p, add(p, mul(along, 24))),
                front=px_of(cam, p, add(p, mul(norm((p[0], p[1], 0)), 4))), d=math.dist(cam.pos, p))


def fmt(v):
    return ' off' if v is None else f'{v:5.1f}'


def wedge(cam, label, reach, arc, band, standing_front=False):
    print(f'  {label}: reach {reach}, arc {arc}, rim {band} u')
    half = arc / 2
    for name, a in (('far edge, middle', 0.0), ('far edge, corner', half)):
        r = math.radians(a)
        p = (reach * math.cos(r), reach * math.sin(r), 0.0)
        along = (-math.sin(r), math.cos(r), 0.0)
        f = feature(cam, p, along, band)
        sf = px_of(cam, mul(p, 0.5), add(mul(p, 0.5), (0, 0, 10))) if standing_front else None
        print(f'    {name:17s} ({f["d"]:5.0f} u): rim {fmt(f["band"])} px, a tooth {fmt(f["tooth"])}, a dash {fmt(f["dash"])}, a gap {fmt(f["gap"])};'
              f' the flat front {fmt(f["front"])} px wide' + (f'; the standing front at half reach {fmt(sf)} px tall' if standing_front else ''))
    r = math.radians(half)
    p = (reach * 0.6 * math.cos(r), reach * 0.6 * math.sin(r), 0.0)
    f = feature(cam, p, (math.cos(r), math.sin(r), 0.0), band)
    print(f'    {"a side, 0.6 out":17s} ({f["d"]:5.0f} u): rim {fmt(f["band"])} px, a tooth {fmt(f["tooth"])}, a dash {fmt(f["dash"])}')


def crescent(cam, label, reach, h, tall):
    p = (reach, 0.0, float(h))
    t = px_of(cam, add(p, (0, 0, -tall / 2)), add(p, (0, 0, tall / 2)))
    print(f'  {label}: the crescent at r {reach}, {h} u high, {tall} tall: {fmt(t)} px tall')


def guard(cam, label):
    for name, a in (('front', 0.0), ('its end', 75.0)):
        r = math.radians(a)
        p = (24 * math.cos(r), 24 * math.sin(r), 0.0)
        b = px_of(cam, p, add(p, (0, 0, 7)))
        e = px_of(cam, p, add(p, (0, 0, 12)))
        print(f'  {label}, the guard band at its {name}: {fmt(b)} px tall (its end post {fmt(e)} px)')


def main():
    print('His own views (he stands at the origin facing +X, the wedge before him):')
    for style, cam in (('Action, level', action_cam((0, 0, 0), 0.0, 0.0)), ('Action, 10 deg down', action_cam((0, 0, 0), 0.0, 10.0)),
                       ('Classic, 20 deg (default)', classic_cam((0, 0, 0), 0.0, 20.0)), ('Classic, 40 deg', classic_cam((0, 0, 0), 0.0, 40.0)),
                       ('First Person, level', fp_cam((0, 0, 0), 0.0, 0.0)), ('First Person, 10 deg down', fp_cam((0, 0, 0), 0.0, 10.0))):
        print(f' {style}:')
        wedge(cam, 'the Sword', 72, 90, 8)
        wedge(cam, 'Mighty Strike (heavy)', 80, 60, 12)
        wedge(cam, 'the Shield Bash', 60, 60, 8, standing_front=True)
        crescent(cam, 'the Sword', 72, 33, 10)
        crescent(cam, 'Mighty Strike falling, halfway', 80, 38, 12)
        if not style.startswith('First'):
            guard(cam, 'his Shield Wall')
    print('\nOnlookers (an Action body looking at him, level), in front of him (his wedge pointing at them) and to his side:')
    for d in (320, 960, 1920):
        for where, pos in (('in front', (d, 0.0, 0.0)), ('to his side', (0.0, d, 0.0))):
            to = norm(sub((40.0, 0.0, 30.0), add(pos, (0, 0, 46))))
            yaw = math.degrees(math.atan2(to[1], to[0]))
            pitch = -math.degrees(math.asin(to[2]))
            cam = action_cam(pos, yaw, pitch)
            print(f' {d // 32} m, {where}:')
            wedge(cam, 'the Sword', 72, 90, 8)
            wedge(cam, 'Mighty Strike (heavy)', 80, 60, 12)
            wedge(cam, 'the Shield Bash', 60, 60, 8, standing_front=True)
            crescent(cam, 'the Sword', 72, 33, 10)
            guard(cam, 'his Shield Wall')
    print('\nA body standing in his wedge (a foe 50 u in front of him, its Action camera looking back at him):')
    cam = action_cam((50.0, 0.0, 0.0), 180.0, 5.0)
    wedge(cam, 'the Sword', 72, 90, 8)
    wedge(cam, 'the Shield Bash', 60, 60, 8, standing_front=True)


if __name__ == '__main__':
    main()
