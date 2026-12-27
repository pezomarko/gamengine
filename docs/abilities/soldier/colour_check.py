"""The Soldier kit's see-through layers over the grounds the client draws (A6, 2026-12-24): her kit's
colour_check2.py's method (the frame is an sRGB surface, so an ink is converted to linear light for its vertex
and blended in linear light: seen = enc(a lin(c) + (1 - a) lin(g))), its functions copied unchanged (Machado 2009
for the three deficiencies, severity 1; CIEDE2000), with his layers and his body's own colours behind them.
Scale (IDENTITY.md 6): 20 and over reads at a glance, 10 to 20 side by side, under 5 is one colour.

    python3 -I colour_check.py identity_kit.toml > colour_check.txt
"""
import sys, math, tomllib


def lin(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def enc(c):
    c = max(0.0, min(1.0, c))
    v = 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055
    return v * 255.0


MACHADO = {
    'protan': [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    'deutan': [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
    'tritan': [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
}


def simulate(rgb, kind):
    if kind == 'normal':
        return rgb
    l = [lin(c) for c in rgb]
    m = MACHADO[kind]
    return tuple(enc(sum(m[i][j] * l[j] for j in range(3))) for i in range(3))


def lab(rgb):
    r, g, b = (lin(c) for c in rgb)
    x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047
    y = (0.2126729 * r + 0.7151522 * g + 0.0721750 * b)
    z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883
    f = lambda t: t ** (1 / 3) if t > 216 / 24389 else (24389 / 27 * t + 16) / 116
    fx, fy, fz = f(x), f(y), f(z)
    return (116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz))


def de2000(c1, c2):
    L1, a1, b1 = lab(c1); L2, a2, b2 = lab(c2)
    C1 = math.hypot(a1, b1); C2 = math.hypot(a2, b2)
    Cb = (C1 + C2) / 2
    G = 0.5 * (1 - math.sqrt(Cb ** 7 / (Cb ** 7 + 25 ** 7)))
    a1p, a2p = (1 + G) * a1, (1 + G) * a2
    C1p, C2p = math.hypot(a1p, b1), math.hypot(a2p, b2)
    h1p = math.degrees(math.atan2(b1, a1p)) % 360
    h2p = math.degrees(math.atan2(b2, a2p)) % 360
    dLp = L2 - L1; dCp = C2p - C1p
    if C1p * C2p == 0: dhp = 0
    elif abs(h2p - h1p) <= 180: dhp = h2p - h1p
    elif h2p - h1p > 180: dhp = h2p - h1p - 360
    else: dhp = h2p - h1p + 360
    dHp = 2 * math.sqrt(C1p * C2p) * math.sin(math.radians(dhp) / 2)
    Lbp = (L1 + L2) / 2; Cbp = (C1p + C2p) / 2
    if C1p * C2p == 0: hbp = h1p + h2p
    elif abs(h1p - h2p) <= 180: hbp = (h1p + h2p) / 2
    elif h1p + h2p < 360: hbp = (h1p + h2p + 360) / 2
    else: hbp = (h1p + h2p - 360) / 2
    T = (1 - 0.17 * math.cos(math.radians(hbp - 30)) + 0.24 * math.cos(math.radians(2 * hbp))
         + 0.32 * math.cos(math.radians(3 * hbp + 6)) - 0.20 * math.cos(math.radians(4 * hbp - 63)))
    dth = 30 * math.exp(-(((hbp - 275) / 25) ** 2))
    Rc = 2 * math.sqrt(Cbp ** 7 / (Cbp ** 7 + 25 ** 7))
    Sl = 1 + 0.015 * (Lbp - 50) ** 2 / math.sqrt(20 + (Lbp - 50) ** 2)
    Sc = 1 + 0.045 * Cbp; Sh = 1 + 0.015 * Cbp * T
    Rt = -math.sin(math.radians(2 * dth)) * Rc
    return math.sqrt((dLp / Sl) ** 2 + (dCp / Sc) ** 2 + (dHp / Sh) ** 2 + Rt * (dCp / Sc) * (dHp / Sh))


def over(c, a, g):
    """An ink c (sRGB) at alpha a over a ground g (sRGB), blended in linear light."""
    return tuple(enc(a * lin(x) + (1 - a) * lin(y)) for x, y in zip(c, g))



p = tomllib.load(open(sys.argv[1], 'rb'))
inks = dict(p['identity'])
inks.update(p.get('mark', {}))
bg = {k: tuple(v) for k, v in p['measured'].items()}
FLOORS = ['yard_floor_lit', 'yard_floor_shade', 'yard_cobble_lit', 'yard_cobble_shade', 'ring_sand_lit',
          'dungeon_floor', 'arena_boards', 'arena_sand']
AIRS = ['town_sky', 'town_wall', 'roof_tiles', 'arena_sky', 'dungeon_wall']
UPRIGHT = FLOORS + AIRS
BODY = UPRIGHT + ['soldier_shirt', 'soldier_red']
KINDS = ['normal', 'protan', 'deutan', 'tritan']

LAYERS = [
    ('slash wedge: the faint fill', 'slash', 'core', 0.12, FLOORS),
    ('slash wedge: the filled part', 'slash', 'core', 0.26, FLOORS),
    ('slash wedge: the front', 'slash', 'core', 0.75, FLOORS),
    ('slash: the floor lit', 'slash', 'core', 0.45, FLOORS),
    ('pierce wedge: the faint fill', 'pierce', 'core', 0.12, FLOORS),
    ('pierce wedge: the filled part', 'pierce', 'core', 0.26, FLOORS),
    ('pierce wedge: the front', 'pierce', 'core', 0.75, FLOORS),
    ('blunt wedge: the faint fill', 'blunt', 'core', 0.12, FLOORS),
    ('blunt wedge: the filled part', 'blunt', 'core', 0.26, FLOORS),
    ('(the fills in the kinds\' M, as first drawn: blunt)', 'blunt', 'main', 0.26, FLOORS),
    ('blunt wedge: the front', 'blunt', 'core', 0.75, FLOORS),
    ('the crescent: its leading edge', 'slash', 'core', 0.95, UPRIGHT),
    ('the crescent: its body', 'slash', 'main', 0.85, UPRIGHT),
    ('the crescent: its dark foot', 'slash', 'edge', 0.50, UPRIGHT),
    ('the ribbon on the blade', 'slash', 'core', 0.90, BODY),
    ('the ribbon\'s dark copy', 'slash', 'edge', 0.45, BODY),
    ('the slash hit: the cut line', 'slash', 'core', 1.00, BODY),
    ('the slash hit: its dark copy', 'slash', 'edge', 0.55, BODY),
    ('sparks (a hit, a block)', 'parry', 'core', 1.00, BODY),
    ('the thrust line', 'pierce', 'main', 0.85, UPRIGHT),
    ('the pierce star', 'pierce', 'core', 1.00, BODY),
    ('the bash\'s wave: its front', 'blunt', 'core', 0.90, UPRIGHT),
    ('the bash\'s wave: its body', 'blunt', 'main', 0.60, UPRIGHT),
    ('the blunt ring at a hit', 'blunt', 'core', 0.85, BODY),
    ('dust (the floor struck, a fall)', 'blunt', 'main', 0.60, FLOORS),
    ('the guard band: its foot', 'parry', 'edge', 0.75, UPRIGHT),
    ('the guard band: its top', 'parry', 'main', 0.60, UPRIGHT),
    ('the guard band: its ends', 'parry', 'core', 0.85, UPRIGHT),
    ('a block\'s flash', 'parry', 'core', 0.95, BODY),
    ('Break Armor\'s crack', 'air', 'edge', 0.75, UPRIGHT),
    ('Exposed: the dark line', 'air', 'edge', 0.90, BODY),
    ('Exposed: the light line', 'air', 'core', 0.85, BODY),
    ('Weakened: a tendril', 'grass', 'main', 0.85, BODY),
    ('Slowed: a clod, dark', 'ground', 'edge', 0.85, FLOORS),
    ('Slowed: a clod, light', 'ground', 'core', 0.90, FLOORS),
    ('Slowed: the trail', 'ground', 'main', 0.60, FLOORS),
    ('Staggered: the sparks', 'parry', 'core', 0.90, AIRS + ['soldier_shirt']),
    ('the musket\'s flash', 'powder', 'core', 1.00, UPRIGHT),
    ('its rays', 'powder', 'main', 1.00, UPRIGHT),
    ('its smoke', 'smoke', 'core', 0.45, UPRIGHT),
    ('the lane: the filled part', 'slash', 'core', 0.22, FLOORS),
]
PAIRS = [
    ('a rim: its foot (E 0.85) / its top (C 0.90), the better: slash', 'slash', [('edge', 0.85), ('core', 0.90)], UPRIGHT),
    ('the same: pierce', 'pierce', [('edge', 0.85), ('core', 0.90)], UPRIGHT),
    ('the same: blunt', 'blunt', [('edge', 0.85), ('core', 0.90)], UPRIGHT),
    ('the crescent: its leading edge / its dark foot', 'slash', [('core', 0.95), ('edge', 0.50)], UPRIGHT),
    ('the cut line / its dark copy', 'slash', [('core', 1.00), ('edge', 0.55)], BODY),
    ('the guard band: its foot / its ends', 'parry', [('edge', 0.75), ('core', 0.85)], UPRIGHT),
    ('Exposed: its dark / light line', 'air', [('edge', 0.90), ('core', 0.85)], BODY),
    ('the standing front of a bash: E / C', 'blunt', [('edge', 0.85), ('core', 0.90)], FLOORS + AIRS),
    ('Weakened: a tendril, its dark copy E 0.80 / its body M 0.85', 'grass', [('edge', 0.80), ('main', 0.85)], BODY),
    ('Slowed: a clod, dark E 0.85 / light C 0.90', 'ground', [('edge', 0.85), ('core', 0.90)], FLOORS),
    ('the guard band: its foot E 0.75 / its top M 0.60', 'parry', [('edge', 0.75), ('main', 0.60)], UPRIGHT),
]


def scored(ink, tone, a, against, kind):
    c = tuple(inks[ink][tone])
    cells = [(de2000(simulate(over(c, a, bg[g]), kind), simulate(bg[g], kind)), g) for g in against]
    cells.sort()
    return cells


def main():
    worst = {}
    for kind in KINDS:
        for what, ink, tone, a, against in LAYERS:
            cells = scored(ink, tone, a, against, kind)
            worst.setdefault(what, []).append((cells[0][0], kind, cells[0][1], cells[-1][0], cells[-1][1]))
    print('Each layer\'s weakest case over the four visions, and its best ground (CIEDE2000; 20 at a glance, 10 to 20 side by side, under 5 one colour):\n')
    for what, cases in worst.items():
        d, kind, g, _, _ = min(cases)
        best = max(c[3] for c in cases if c[1] == 'normal')
        print(f'  {what:44s} weakest {d:5.1f} ({kind}, {g}); normal vision best {best:5.1f}')
    print('\nOn the reel\'s own ground (the yard\'s flagstones in sun), normal vision and the weakest of the three deficiencies:')
    for what, ink, tone, a, against in LAYERS:
        if 'yard_floor_lit' not in against:
            continue
        c = tuple(inks[ink][tone])
        n = de2000(simulate(over(c, a, bg['yard_floor_lit']), 'normal'), simulate(bg['yard_floor_lit'], 'normal'))
        w = min((de2000(simulate(over(c, a, bg['yard_floor_lit']), k), simulate(bg['yard_floor_lit'], k)), k) for k in KINDS[1:])
        print(f'  {what:44s} normal {n:5.1f}; {w[1]} {w[0]:5.1f}')
    print('\nPairs read by the better of their two tones on each ground, the weakest ground, each vision:')
    for what, ink, tones, against in PAIRS:
        row = []
        for kind in KINDS:
            best = []
            for g in against:
                d = max(de2000(simulate(over(tuple(inks[ink][t]), a, bg[g]), kind), simulate(bg[g], kind)) for t, a in tones)
                best.append((d, g))
            best.sort()
            row.append(f'{kind} {best[0][1]} {best[0][0]:.1f}')
        print(f'  {what:62s} ' + '; '.join(row))
    print('\nHis kit\'s inks against each other (main against main), the weakest vision:')
    names = ['slash', 'pierce', 'blunt', 'parry', 'air', 'grass', 'ground', 'powder']
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            ds = [(de2000(simulate(tuple(inks[a]['main']), k), simulate(tuple(inks[b]['main']), k)), k) for k in KINDS]
            d, k = min(ds)
            print(f'  {a:7s} {b:7s} {d:5.1f} ({k})')


if __name__ == '__main__':
    main()
