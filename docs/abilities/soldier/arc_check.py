"""Whether a wedge drawn at a melee row's own reach and arc is what the zone catches (A6, 2026-12-24).
The zone's test (mover.rs melee_hit_point, VOCABULARY.md 5.1), from the attacker's eye, against a
body's capsule: its centre within reach + radius horizontally, within arc/2 + asin(radius / distance)
of the facing, and within half_height + the capsule's half extent vertically. Over a grid of body
places on his floor, each body is either caught by the zone or not, and its capsule's footprint
either touches the drawn wedge or not; the two should agree, and where they do not the gap is
measured. Also: how far up and down a body may stand and still be caught.

    python3 -I arc_check.py ABILITIES_TOML > arc_check.txt
"""
import math
import sys
import tomllib

FRAMES = {'striker': (14.0, 56.0), 'colossus': (18.0, 60.0), 'caster': (13.0, 56.0)}
EYE = 46.0          # his eye over his feet (Hull::Player eye 22 over an origin 24 over the feet)
KIT = ['sword', 'sword_2', 'sword_3', 'thrust', 'shield_bash', 'overhead', 'break_armor', 'fists', 'fists_2',
       'kick', 'knife', 'drill']


def caught(arc, cx, cy, r):
    d = math.hypot(cx, cy)
    if d - r > arc['reach']:
        return False
    if d > 1e-3:
        ang = math.degrees(math.acos(max(-1, min(1, cx / d))))
        allow = math.degrees(math.asin(min(1.0, r / max(d, r))))
        if ang - allow > arc['arc'] * 0.5:
            return False
    return True


def gap(arc, cx, cy):
    """The distance from (cx, cy) to the sector (0 inside it)."""
    R, h = arc['reach'], math.radians(arc['arc'] * 0.5)
    d = math.hypot(cx, cy)
    ang = math.atan2(cy, cx)
    if abs(ang) <= h and d <= R:
        return 0.0
    best = 1e9
    for s in (h, -h):
        ux, uy = math.cos(s), math.sin(s)
        t = max(0.0, min(R, cx * ux + cy * uy))
        best = min(best, math.hypot(cx - t * ux, cy - t * uy))
    if abs(ang) <= h:
        best = min(best, abs(d - R))
    return best


def touches(arc, cx, cy, r):
    """Whether a disc of radius r at (cx, cy) overlaps the sector (apex 0, radius R, +-A/2)."""
    R, h = arc['reach'], math.radians(arc['arc'] * 0.5)
    d = math.hypot(cx, cy)
    if d <= r:
        return True
    ang = math.atan2(cy, cx)
    if abs(ang) <= h:
        return d - r <= R
    # nearest point on the two edges (segments from 0 to R at +-h)
    best = 1e9
    for s in (h, -h):
        ux, uy = math.cos(s), math.sin(s)
        t = max(0.0, min(R, cx * ux + cy * uy))
        best = min(best, math.hypot(cx - t * ux, cy - t * uy))
    # and the arc
    if abs(ang) <= h:
        best = min(best, abs(d - R))
    return best <= r


def main():
    rows = {r['key']: r for r in tomllib.load(open(sys.argv[1], 'rb'))['ability']}
    print('Over a 1 u grid of body centres on his floor, 32 u or more from his (two hulls of 32 u stand no nearer), the')
    print('zone\'s catch against "its capsule\'s footprint touches the drawn wedge" (both from his eye\'s place over his feet):')
    print('the cases where they disagree, and where they lie.\n')
    for key in KIT:
        arc = rows[key]['step'][0]['melee_arc']
        line = [f'{key:12s} reach {arc["reach"]:3d} arc {arc["arc"]:3d}:']
        for fname, (r, tall) in FRAMES.items():
            n = bad = 0
            worst = 0.0
            zone_more = touch_more = 0
            far = []
            lim = arc['reach'] + r + 4
            y = -lim
            while y <= lim:
                x = -lim
                while x <= lim:
                    if math.hypot(x, y) < 32.0:
                        x += 1.0
                        continue
                    a, b = caught(arc, x, y, r), touches(arc, x, y, r)
                    n += 1
                    if a != b:
                        bad += 1
                        if a:
                            zone_more += 1
                        else:
                            touch_more += 1
                        far.append((round(math.hypot(x, y)), round(math.degrees(math.atan2(y, x)))))
                        worst = max(worst, gap(arc, x, y) - r)
                    x += 1.0
                y += 1.0
            ds = sorted(set(d for d, a in far))
            angs = sorted(set(abs(a) for d, a in far))
            where = f'at {ds[0]} to {ds[-1]} u out, {angs[0]} to {angs[-1]} deg off the facing' if far else ''
            line.append(f'{fname} r {r:.0f}: {bad} of {n} disagree ({zone_more} caught but not touching, {touch_more} touching but not caught; {where}; the footprint at most {worst:.1f} u short of the wedge)')
        # vertical: the eye at 46; the body's centre dz within half_height + (tall/2)
        hh = arc['half_height']
        r, tall = FRAMES['striker']
        reach_up = EYE + hh + tall / 2 - tall / 2     # feet of a body whose centre is at the top of the slab
        line.append(f'a striker caught standing {EYE - hh - tall / 2 - tall / 2:+.0f} to {EYE + hh:+.0f} u from his floor (feet)')
        print('  ' + '; '.join(line))
    print('\nA body\'s ring at its feet (fx.rs side_ring, 16 to 19.6 u across its centre) is 2 to 5.6 u wider than a striker\'s')
    print('capsule: a ring that overlaps the drawn wedge by 2 u or more is caught; one that only grazes it may not be.')


if __name__ == '__main__':
    main()
