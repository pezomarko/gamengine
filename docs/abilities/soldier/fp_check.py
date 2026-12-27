"""Where First Person draws his musket's muzzle and his knife, and what the falling front and the
wedges cover of the view (A6, 2026-12-24). The view model is posed as gm-client `Avatars::view_model`
poses it (avatars.rs on skills/standard: 26 out, 11 right, 10 under the eye; the swing, the kick, the
reload's working), with the musket's `fit_view` (items.toml: turned -88 about glTF's Y, `pose::
view_fit`); the muzzle and the dagger's tip are taken from the props' built meshes. Projected through
a 1920x1080 frame with 75 deg of vertical field (the eye's camera, yaw 0, pitch as given). Read-only.

    python3 -I fp_check.py EXTRACT > fp_check.txt
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fkbase import gmm, m_mul, m_pt, m_rt, fmt  # noqa: E402

W, H, VFOV = 1920, 1080, 75.0
F = (H / 2) / math.tan(math.radians(VFOV / 2))


def rot(axis, deg):
    h = math.radians(deg) / 2
    q = [0.0, 0.0, 0.0, math.cos(h)]
    q['xyz'.index(axis)] = math.sin(h)
    return m_rt(tuple(q), (0.0, 0.0, 0.0))


def view_fit(turn_y):
    # pose::view_fit with a turn about glTF's Y alone: to_model * R_y(gltf) * to_model^T, which in model axes
    # (x <- z, y <- x, z <- y) is a turn about model Z by the same angle.
    return rot('z', turn_y)


def basis(yaw, pitch):
    sy, cy = math.sin(math.radians(yaw)), math.cos(math.radians(yaw))
    sp, cp = math.sin(math.radians(pitch)), math.cos(math.radians(pitch))
    fwd = (cp * cy, cp * sy, -sp)
    right = (sy, -cy, 0.0)
    up = (right[1] * fwd[2] - right[2] * fwd[1], right[2] * fwd[0] - right[0] * fwd[2], right[0] * fwd[1] - right[1] * fwd[0])
    return fwd, right, up


def view_model(eye, yaw, pitch, kick=0.0, swing=0.0, working=0.0, busy=0.0, fit=None, lift=(0, 0, 0), tilt=0.0):
    fwd, right, up = basis(yaw, pitch)
    at = tuple(eye[i] + fwd[i] * (26 - kick * 4 + max(swing, 0) * 4 - working * 3 + lift[0])
               + right[i] * (11 - swing * 14 - working * 3 + lift[1])
               + up[i] * (-10 + abs(swing) * 2 - working * 4.5 + busy * 0.6 + lift[2]) for i in range(3))
    b = [[fwd[0], -right[0], up[0], at[0]], [fwd[1], -right[1], up[1], at[1]], [fwd[2], -right[2], up[2], at[2]], [0, 0, 0, 1]]
    tip = rot('y', -(4 + kick * 14) + working * 24 + tilt)
    inward = m_mul(rot('z', 8 + swing * 62 + working * 18), rot('x', swing * -35 - working * 40 + busy * 3))
    m = m_mul(m_mul(b, inward), tip)
    return m_mul(m, fit) if fit else m


def project(eye, yaw, pitch, p):
    fwd, right, up = basis(yaw, pitch)
    v = tuple(p[i] - eye[i] for i in range(3))
    z = sum(v[i] * fwd[i] for i in range(3))
    x = sum(v[i] * right[i] for i in range(3))
    y = sum(v[i] * up[i] for i in range(3))
    if z <= 0.1:
        return None
    return (W / 2 + F * x / z, H / 2 - F * y / z, z)


def main():
    root = sys.argv[1]
    mus = gmm(os.path.join(root, 'assets/built/content/props/musket.gmm'))
    pts = [v[0] for v in mus['verts']]
    top = max(p[1] for p in pts)
    bore = [p for p in pts if p[1] > top - 0.8]
    muzzle = tuple(sum(p[i] for p in bore) / len(bore) for i in range(3))
    dag = gmm(os.path.join(root, 'assets/built/content/props/dagger.gmm'))
    dtip = max((v[0] for v in dag['verts']), key=lambda p: p[0])
    print(f'the musket\'s muzzle in its built mesh {fmt(muzzle)} (its {len(bore)} vertices at y > {top - 0.8:.1f}); the dagger\'s tip {fmt(dtip)}')
    eye = (0.0, 0.0, 46.0)
    fit = view_fit(-88.0)
    print(f'the frame 1920x1080, 75 deg vertical: f = {F:.1f} px; the crosshair at (960, 540)\n')
    cases = [
        ('the musket at rest', dict()),
        ('the musket: the shot\'s kick (kick 1)', dict(kick=1.0)),
        ('the musket: the reload worked (working 1, busy 0)', dict(working=1.0)),
        ('the musket: a blow\'s wind-up today (swing -1)', dict(swing=-1.0)),
        ('the musket: a blow\'s swing today (swing 1)', dict(swing=1.0)),
        ('Mighty Strike proposed: the wind-up (lifted 5, tipped up 18)', dict(lift=(0, 0, 5), tilt=-18)),
        ('Mighty Strike proposed: the strike (down 6, tipped down 12)', dict(lift=(0, 0, -6), tilt=12)),
        ('the Kick proposed: dipped 4 (her kit 4.1)', dict(lift=(0, 0, -4))),
    ]
    for name, kw in cases:
        m = view_model(eye, 0.0, 0.0, fit=fit, **kw)
        mz = m_pt(m, muzzle)
        grip = m_pt(m, (0.0, 0.0, 0.0))
        s, g = project(eye, 0, 0, mz), project(eye, 0, 0, grip)
        print(f'  {name:62s} muzzle at ({s[0]:6.0f}, {s[1]:5.0f}) px, {s[2]:5.1f} u deep; the grip at ({g[0]:6.0f}, {g[1]:5.0f}); '
              f'{math.hypot(s[0] - 960, s[1] - 540):4.0f} px from the crosshair')
    # the knife: no fit_view (drawn as built)
    for name, kw in [('the knife at rest', dict()), ('the knife: wind-up (swing -1)', dict(swing=-1.0)), ('the knife: the cut (swing 1)', dict(swing=1.0))]:
        m = view_model(eye, 0.0, 0.0, **kw)
        t, g = project(eye, 0, 0, m_pt(m, dtip)), project(eye, 0, 0, m_pt(m, (0, 0, 0)))
        print(f'  {name:62s} its tip at ({t[0]:6.0f}, {t[1]:5.0f}) px; the grip at ({g[0]:6.0f}, {g[1]:5.0f})')
    # the bolt's spawn point in the view (the zone's: eye + 20 fwd, 4 right, 2 down)
    sp = project(eye, 0, 0, (20.0, -4.0, 44.0))
    print(f'\nthe zone\'s shot leaves (20, -4, 44): drawn at ({sp[0]:.0f}, {sp[1]:.0f}) px')
    # Mighty Strike's falling front at the reach (80 u from the eye's place), +-30 deg, from 72 to 4 u high
    print('\nMighty Strike\'s falling front in First Person, the eye level (pitch 0) and 10 deg down:')
    for pitch in (0.0, 10.0):
        for h in (72, 46, 20, 4):
            xs = []
            for a in (-30, 0, 30):
                p = (80 * math.cos(math.radians(a)), 80 * math.sin(math.radians(a)), float(h))
                s = project(eye, 0, pitch, p)
                xs.append(s)
            print(f'  pitch {pitch:4.1f}: the front at {h:3d} u high spans x {xs[2][0]:5.0f} to {xs[0][0]:5.0f} px, its middle at y {xs[1][1]:5.0f} px')
    print('\nThe wedges on the floor from the eye (pitch 0 and 10 down): where their far edge and their apex fall')
    for name, reach in (('Mighty Strike', 80), ('the Kick', 64), ('the knife', 56)):
        for pitch in (0.0, 10.0):
            far = project(eye, 0, pitch, (float(reach), 0.0, 0.0))
            near = project(eye, 0, pitch, (16.0, 0.0, 0.0))
            print(f'  {name:14s} pitch {pitch:4.1f}: the far edge at y {far[1]:5.0f} px, 16 u ahead at y {near[1] if near else float("nan"):5.0f} px')


if __name__ == '__main__':
    main()
