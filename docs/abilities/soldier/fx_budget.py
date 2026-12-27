"""Triangles and the screen covered by the Soldier kit's effect recipes, and the busiest frame a fight of
sixteen bodies could give it (A6, 2026-12-24). Counted, not measured: the frame's cost on a GPU is the
effects bench's (AP2: `--crowd-fx`, the [look] line max_fx_draw_ms 1.5 on the reference iGPU), and on every
GPU that cost is fill first (AP2's finding), so each recipe also says how much of a 1920x1080 frame it covers.

    python3 -I fx_budget.py recipes.toml ../sorceress/fx_budget2.txt > fx_budget.txt

The screen covered: each layer's area (recipes.toml, u^2 of one at its largest) times n, times the pixels a
unit is at the distance, squared, times sin of the angle the eye sees a floor layer at (standing layers 1):
an onlooker 10 m away (his eye 46 u up: 2.2 px a unit, a floor seen at 8.2 deg) and the striker's own Action
camera (110 u behind his eye and 12 up: the effect about 150 u away, 4.7 px a unit, the floor at 21 deg).
Overlap is not taken off: an upper bound, the way fill is paid for (every blended triangle is drawn).
"""
import math
import re
import sys
import tomllib

FRAME = 1920 * 1080
F = 540 / math.tan(math.radians(37.5))
ONLOOK = (F / 320.0, math.sin(math.atan(46 / 320)))
OWN = (F / 150.0, math.sin(math.atan(58 / 150)))


def tris(b):
    return sum(l['n'] * l['tris'] for l in b['layers'])


def cover(b, view):
    px, sinf = view
    return sum(l['n'] * l.get('area', 0) * px * px * (sinf if l.get('face') == 'floor' else 1.0) for l in b['layers'])


def main():
    beats = tomllib.load(open(sys.argv[1], 'rb'))['beat']
    by = {(b['ability'], b['beat']): b for b in beats}
    print('Every beat at its largest: triangles; the screen it covers (px, and % of 1920x1080) for an onlooker 10 m away')
    print('and for the striker\'s own Action camera:\n')
    for b in beats:
        c1, c2 = cover(b, ONLOOK), cover(b, OWN)
        print(f'  {b["ability"]:16s} {b["beat"]:58s} {tris(b):5d}   {c1:8.0f} px {c1 / FRAME * 100:5.2f} %   {c2:9.0f} px {c2 / FRAME * 100:5.2f} %')
    T = lambda a, s: tris(by[(a, s)])
    C = lambda a, s, v=ONLOOK: cover(by[(a, s)], v)
    base = 16 * (192 + 24) + 96 + 192 + 3 * 72
    # A fight of sixteen bodies, four of them Soldiers, the busiest moment we could build: every Soldier mid-blow,
    # the others' blows as today's, his own body chaining. (The twelve others' blows are drawn as they are today:
    # a wedge 76 and a slash 148, A1 4.1, and nothing else of theirs is counted.)
    frame = [
        ('16 bodies as today: aspect rings, shadows, side rings', base, 0),
        ('the own body: the Downcut\'s heavy wedge and the Sword\'s strike fading', T('sword_3', 'wind-up: the wedge (own)') + T('sword', 'strike'),
         C('sword_3', 'wind-up: the wedge (own)', OWN) + C('sword', 'strike', OWN)),
        ('three foes near: a Sword, Mighty Strike, a Shield Bash wedge (teeth)', T('sword', "wind-up: the wedge (a foe's, near)") + T('overhead', "wind-up: the wedge (a foe's, near)") + T('shield_bash', "wind-up: the wedge (a foe's, near), its front standing"),
         C('sword', "wind-up: the wedge (a foe's, near)") + C('overhead', "wind-up: the wedge (a foe's, near)") + C('shield_bash', "wind-up: the wedge (a foe's, near), its front standing")),
        ('their strikes landing: a Mighty Strike, a Backcut, a Break Armor', T('overhead', 'strike') + T('sword_2', 'strike') + T('break_armor', 'strike'),
         C('overhead', 'strike') + C('sword_2', 'strike') + C('break_armor', 'strike')),
        ('hits: three slash, one heavy slash, one blunt, one pierce', 3 * T('hit', 'slash') + T('hit', 'slash, heavy') + T('hit', 'blunt') + T('hit', 'pierce'),
         3 * C('hit', 'slash') + C('hit', 'slash, heavy') + C('hit', 'blunt') + C('hit', 'pierce')),
        ('two Shield Walls held, one blocking, one breaking', 2 * T('shield_wall', 'held: the guard band (own)') + T('shield_wall', 'a blow blocked') + T('shield_wall', 'broken'),
         2 * C('shield_wall', 'held: the guard band (own)') + C('shield_wall', 'a blow blocked') + C('shield_wall', 'broken')),
        ('an Illusion Slash: its lane and the wave in flight', T('illusion_slash', 'the lane (own)') + T('illusion_slash', 'flight'),
         C('illusion_slash', 'the lane (own)') + C('illusion_slash', 'flight')),
        ('a musket shot, two Carbine shots (the FPS Soldiers)', T('musket', 'the shot') + 2 * T('carbine', 'a shot'), C('musket', 'the shot') + 2 * C('carbine', 'a shot')),
        ('marks: 2 Exposed, 2 Weakened, a knockdown landing, 2 Staggered, 3 Slowed', 2 * T('mark', 'Exposed') + 2 * T('mark', 'Weakened') + T('mark', 'Knocked Down: the landing') + 2 * T('mark', 'Staggered: the sparks') + 3 * T('mark', 'Slowed'),
         2 * C('mark', 'Exposed') + 2 * C('mark', 'Weakened') + C('mark', 'Knocked Down: the landing') + 2 * C('mark', 'Staggered: the sparks') + 3 * C('mark', 'Slowed')),
        ('three foes not near (rims, teeth, fronts: no fills) and two allies (dashes, fronts)',
         3 * (T('sword', "wind-up: the wedge (a foe's, near)") - 48) + T('sword', "wind-up: the wedge (an ally's)") + T('sword_2', "wind-up: the wedge (an ally's)"), 0),
        ('the twelve others\' blows as today: 2 wedges and 3 slashes', 2 * 76 + 3 * 148, 0),
    ]
    tot = sum(v for _, v, _ in frame)
    kit = tot - base - (2 * 76 + 3 * 148)
    print('\nA fight of sixteen bodies, four of them Soldiers, the busiest frame we could build:')
    for k, v, c in frame:
        print(f'  {k:84s} {v:5d}' + (f'   covers {c:8.0f} px' if c else ''))
    print(f'  {"total":84s} {tot:5d} triangles, {tot * 3:,} vertices, {tot * 3 * 28:,} bytes uploaded (28 a vertex)')
    print(f'  of which the Soldiers\' kit {kit} ({kit / tot * 100:.0f} %)')
    cov = sum(c for _, _, c in frame)
    print(f'  the screen its kit covers (the own layers from his camera, the rest from 10 m): {cov:,.0f} px, {cov / FRAME * 100:.1f} % of the frame '
          f'(an upper bound: overlap counted)')
    n = 6144
    while n < tot * 3:
        n *= 2
    print(f'  the effects buffer (6,144 vertices at start, doubled when outgrown): {n:,} vertices')
    # with her kit's busiest four Sorceresses in the same fight
    try:
        txt = open(sys.argv[2]).read()
        hers = int(re.search(r'of which the kit\'s effects (\d+)', txt).group(1))
    except (OSError, AttributeError, IndexError):
        hers = 1930
    both = tot + hers
    n2 = 6144
    while n2 < both * 3:
        n2 *= 2
    print(f'\nTwo kits in one fight: the same frame and four Sorceresses at her kit\'s busiest (her fx_budget2.txt: {hers} triangles '
          f'with the 15-degree step): {both} triangles, {both * 3:,} vertices, {both * 3 * 28:,} bytes; the buffer {n2:,} vertices')
    # the six-wedge cap
    eight = 8 * T('sword', "wind-up: the wedge (a foe's, near)")
    capped = 6 * T('sword', "wind-up: the wedge (a foe's, near)") + 2 * (T('sword', "wind-up: the wedge (a foe's, near)") - 48)
    print(f'\nEight foes\' Sword wedges near at once: {eight} triangles whole; with the cap of six whole (2.1) {capped}; their fill at '
          f'10 m {8 * C("sword", "wind-up: the wedge (a foe\'s, near)"):,.0f} px whole against '
          f'{6 * C("sword", "wind-up: the wedge (a foe\'s, near)") + 2 * (C("sword", "wind-up: the wedge (a foe\'s, near)") - 2 * by[("sword", "wind-up: the wedge (a foe\'s, near)")]["layers"][0]["area"] * ONLOOK[0] ** 2 * ONLOOK[1]):,.0f} capped')
    # The lane runs from 16 u to 466 u ahead of him: from his own Action camera (110 u behind his eye, 58 u over
    # the floor) its floor is integrated along its length (the table above puts all of it 150 u away).
    def lane_px(width, x0, x1, back=110.0, height=58.0, steps=900):
        tot = 0.0
        for k in range(steps):
            xa = x0 + (x1 - x0) * k / steps
            xb = x0 + (x1 - x0) * (k + 1) / steps
            da, db = xa + back, xb + back
            ya, yb = F * height / da, F * height / db
            tot += width * F / ((da + db) / 2) * (ya - yb)
        return tot
    one = lane_px(24.0, 16.0, 466.0)
    print(f'\nIllusion Slash\'s lane from his own camera, integrated along its 450 u: {one:,.0f} px a floor layer '
          f'({one / FRAME * 100:.2f} %), its two fills {2 * one:,.0f} px ({2 * one / FRAME * 100:.2f} %)')
    # beyond 1,200 u: no teeth, ribbons, sparks
    def far(b):
        return sum(l['n'] * l['tris'] for l in b['layers'] if l['prim'] not in ('teeth', 'strip') and 'spark' not in l['what'])
    print('\nBeyond 1,200 u (no teeth, ribbons or sparks): a foe\'s Sword wedge', far(by[('sword', "wind-up: the wedge (a foe's, near)")]),
          ', a Mighty Strike', far(by[('overhead', 'strike')]), ', a slash hit', far(by[('hit', 'slash')]))


if __name__ == '__main__':
    main()
