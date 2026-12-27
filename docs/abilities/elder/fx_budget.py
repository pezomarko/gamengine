"""A8 (2026-12-25): the Elder kit's triangles and the screen it covers. From recipes.toml (make_recipes.py):
each beat's triangles at its largest (n x tris, the own rim); the fields' fill and band projected through her
Action and Classic cameras (../sorceress/telegraph_check2.py) as polygons on a 1920x1080 frame; today's field
(fx.rs `area`: three full sectors at 7.5 deg, 288 triangles) beside it; four fields down; a fight of sixteen
bodies with four Elders in it at their busiest.

    python3 -I fx_budget.py > fx_budget.txt
"""
import math
import os
import sys
sys.dont_write_bytecode = True   # leave no cache in the other seats' folders
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'sorceress'))
import telegraph_check2 as T  # noqa: E402

W, H = 1920, 1080
R = tomllib.load(open(os.path.join(HERE, 'recipes.toml'), 'rb'))['beat']


def tris(ability, beat):
    for b in R:
        if b['ability'] == ability and b['beat'] == beat:
            return sum(l['n'] * l['tris'] for l in b['layers']
                       if not l['what'].startswith(('rim, a foe', 'rim, an ally', 'far (')))
    raise KeyError((ability, beat))


def clip_poly(pts):
    """Sutherland-Hodgman against the frame."""
    def clip(poly, inside, cut):
        out = []
        for i in range(len(poly)):
            a, b = poly[i - 1], poly[i]
            ia, ib = inside(a), inside(b)
            if ib:
                if not ia:
                    out.append(cut(a, b))
                out.append(b)
            elif ia:
                out.append(cut(a, b))
        return out
    edges = [(lambda p: p[0] >= 0, lambda a, b: (0, a[1] + (b[1] - a[1]) * (0 - a[0]) / (b[0] - a[0]))),
             (lambda p: p[0] <= W, lambda a, b: (W, a[1] + (b[1] - a[1]) * (W - a[0]) / (b[0] - a[0]))),
             (lambda p: p[1] >= 0, lambda a, b: (a[0] + (b[0] - a[0]) * (0 - a[1]) / (b[1] - a[1]), 0)),
             (lambda p: p[1] <= H, lambda a, b: (a[0] + (b[0] - a[0]) * (H - a[1]) / (b[1] - a[1]), H))]
    for inside, cut in edges:
        if not pts:
            break
        pts = clip(pts, inside, cut)
    return pts


def area(pts):
    return abs(sum(pts[i - 1][0] * pts[i][1] - pts[i][0] * pts[i - 1][1] for i in range(len(pts)))) / 2


def disc_px(cam, c, r, n=96):
    pts = []
    for k in range(n):
        a = 2 * math.pi * k / n
        q = cam.px((c[0] + r * math.cos(a), c[1] + r * math.sin(a), 0.6))
        if q is None:
            return None
        pts.append(q)
    return area(clip_poly(pts))


def band_px(cam, c, r, h, n=96):
    tot = 0.0
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        p0 = (c[0] + r * math.cos(a0), c[1] + r * math.sin(a0), 0)
        p1 = (c[0] + r * math.cos(a1), c[1] + r * math.sin(a1), 0)
        quad = [cam.px(p0), cam.px(p1), cam.px((p1[0], p1[1], h)), cam.px((p0[0], p0[1], h))]
        if any(q is None for q in quad):
            continue
        tot += area(clip_poly(quad))
    return tot


def main():
    print('# 1. Each beat\'s triangles at its largest (own rim; recipes.toml)')
    for b in R:
        print(f'  {b["ability"]:14s} {b["beat"]:48s} {tris(b["ability"], b["beat"]):4d}')
    today = 288
    briar, spring = tris('briar', 'the field, 10 s'), tris('sanctuary', 'the field, 10 s')
    print(f'\n# 2. A field for its 10 s: Briar Patch {briar}, Healing Spring {spring}, today\'s field {today} (fx.rs area)')
    print(f'   four fields down, two of each: {2 * briar + 2 * spring} against today\'s {4 * today}; a foe\'s Briar rim adds '
          f'{int(2 * math.pi * 140 // 16)} teeth')
    print('\n# 3. The screen a field covers (px of 2,073,600), from her own cameras')
    for label, cam in (('Action, pitch 6 down', T.action_cam((0, 0, 0), 0, 6)), ('Classic, pitch 20', T.classic_cam((0, 0, 0), 0))):
        for name, r in (('Briar Patch', 140), ('Healing Spring', 160)):
            for d in (200, 300, 500):
                f = disc_px(cam, (d, 0), r)
                b = band_px(cam, (d, 0), r, 8)
                print(f'  {label:20s} {name:15s} {d} u ahead: fill {f or 0:9.0f} px ({(f or 0) / (W * H):5.1%}), band {b:7.0f} px ({b / (W * H):4.1%})')
    print('\n# 4. Four fields down before her (Action camera): at 200, 300, 400 and 500 u, two each side of her line')
    cam = T.action_cam((0, 0, 0), 0, 6)
    fills = bands = 0.0
    for d, y, r in ((200, -160, 140), (300, 170, 160), (400, -170, 140), (500, 180, 160)):
        fills += disc_px(cam, (d, y), r) or 0
        bands += band_px(cam, (d, y), r, 8)
    print(f'  fills {fills:.0f} px ({fills / (W * H):.1%} of the frame, one layer each, where today\'s four discs are the same),'
          f' bands {bands:.0f} px ({bands / (W * H):.1%})')
    print('\n# 5. A fight of sixteen bodies, four of them Elders, at their busiest frame (her kit\'s share)')
    scene = [
        ('Briar Patch fields', 2, briar), ('Healing Spring fields', 2, spring),
        ('Regen marks (12 bodies)', 12, tris('status/regen', 'mark, while it holds')),
        ('Regen pulses on one zone second (8 bodies)', 8, tris('status/regen', "pulse: the zone's word Healed")),
        ('Mend darts in flight', 2, tris('mend', "travel")), ('Mend blooms', 2, tris('mend', 'impact, a body: the bloom')),
        ('a Purify release', 1, tris('purify', 'release: the wash spreads')),
        ('its washes (4 bodies) and 4 lifts', 4, tris('status/cleanse', 'the wash on a body a cleanse reached')
         + tris('status/cleanse', 'a status lifted (each)')),
        ('a field cast with its circle', 1, tris('briar', 'cast') + tris('briar', 'cast: the circle at the aim')),
        ('Wand orbs in flight', 4, tris('wand', 'travel')), ('a Block held, one blocked', 1, tris('brace', 'guard held') + tris('brace', 'a blow blocked')),
    ]
    tot = 0
    for what, n, t in scene:
        tot += n * t
        print(f'  {what:45s} {n:2d} x {t:4d} = {n * t:5d}')
    print(f'  her kit at its busiest: {tot} triangles, {tot * 3} vertices, {tot * 3 * 28} bytes at 28 a vertex '
          f'(the Soldier\'s busiest fight: 6,428 triangles for sixteen bodies, his kit 1,872 of them)')


main()
