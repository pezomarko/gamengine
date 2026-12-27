"""Writes recipes.toml (ELDER-KIT.md 1 and 2) and recipes_tables.md (the page's tables) from one table, so
that the page and the data agree (A8, 2026-12-25). Each layer: what, prim, at, n, size, ink, alpha, over (how
it grows, moves, fades), tris (one of it at its largest), area (u^2 of one at its largest) and face (floor:
lies on the floor; face: stands or faces the eye). fx_budget.py sums n x tris and the screen from them.

    python3 -I make_recipes.py > make_recipes.txt

Primitives (fx.rs, SORCERESS-KIT.md 0.5): glint 4 triangles (area 2 r^2, a diamond), streak 2, sector and band
2 a segment (7.5 deg; 15 deg for rings of 64 u or more: 24 segments a circle), wall 48, disc 20; the leaf
(ELDER-KIT.md 0.5) 2, a pair 4; a thorn 1 (its light edge 1 more).
"""
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
B = []   # the beats


def beat(ability, name, span, layers):
    B.append(dict(ability=ability, beat=name, span=span, layers=layers))


def L(what, prim, at, n, size, ink, alpha, over, tris, area, face='face'):
    return dict(what=what, prim=prim, at=at, n=n, size=size, ink=ink, alpha=alpha, over=over, tris=tris,
                area=round(area, 1), face=face)


def glint(r):
    return 2 * r * r


def ring_area(r1, r2):
    return math.pi * (r2 * r2 - r1 * r1)


def circle_parts(r, ink_fill, a_fill, filled, ink_front, front_where, rim_ink, rim_alpha, fill_alpha2, stripes=1):
    """A field's five parts (SORCERESS-KIT.md 2): faint fill, filled part, front, rim, the side's pattern."""
    circ = 2 * math.pi * r
    teeth = int(circ // 16)
    dashes = int(circ // 64)
    return [
        L('faint fill', 'sector', 'AIM', 1, f'a disc r {r}, 0.6 u over the floor, step 15', ink_fill, a_fill,
          'whole from the first tick', 48, math.pi * r * r, 'floor'),
        L('filled part', 'sector', 'AIM', 1, filled, ink_fill, fill_alpha2, 'with u', 48, math.pi * r * r, 'floor'),
        L('the front', 'sector', 'AIM', 1, f'a ring 4 u wide {front_where}', ink_front, '0.85',
          'reaches its end on the release', 48, circ * 4, 'floor'),
        L('rim, own', 'band', 'AIM', 1, f'a band on r {r}, z 0 -> 8, step 15' + (', in two stripes: z 0 -> 4 and z 4 -> 8' if stripes == 2 else ''),
          rim_ink, rim_alpha, 'whole from the first tick', 48 * stripes, circ * 8, 'face'),
        L('rim, a foe\'s', 'band + teeth', 'AIM', 1, f'the lower stripe z 0 -> 4 and {teeth} teeth 16 wide, 8 tall', rim_ink,
          rim_alpha, 'in place of the own rim', 48 + teeth, circ * 4 + teeth * 64, 'face'),
        L('rim, an ally\'s', 'band', 'AIM', 1, f'the own rim in {dashes} dashes, 40 u on, 24 off', rim_ink, rim_alpha,
          'in place of the own rim', 2 * dashes * 3, circ * 8 * 40 / 64, 'face'),
    ]


# ---------------------------------------------------------------- the Wand (blunt)
beat('wand', 'cast', 'CAST: 8 ticks at 64 Hz, 3 at 20 Hz', [
    L('halo', 'glint', 'TIP', 1, 'r 4 -> 8 in', 'blunt.M', '0.30 -> 0.50', 'grows with u', 4, glint(8)),
    L('core', 'glint', 'TIP', 1, 'r 1.5 -> 3 in', 'blunt.C', '1.0', 'grows with u', 4, glint(3)),
])
beat('wand', 'release', '0.10 s from the release tick', [
    L('flash', 'glint', 'TIP', 1, 'r 10', 'blunt.C', '0.9 -> 0 out over 0.08 s', '', 4, glint(10)),
    L('ring', 'streak', 'round TIP, facing the eye', 8, 'r 3 -> 10 out over 0.10 s, length 3, half-width 0.8', 'blunt.C',
      '0.8 -> 0', 'spreading', 2, 4.8),
])
beat('wand', 'travel', 'the bolt\'s flight (2,000 u/s)', [
    L('halo', 'glint', 'the bolt', 1, 'r 15 (radius x 5)', 'blunt.M', '0.30', '', 4, glint(15)),
    L('head', 'glint', 'the bolt', 1, 'r 7.2 (x 2.4)', 'blunt.C', '1.0', '', 4, glint(7.2)),
    L('streak', 'streak', 'back along its way, never behind TIP', 1, 'length min(64, flown), half-width 3', 'blunt.M at 0 -> blunt.C at 0.85',
      '', 'today\'s bolt() with blunt\'s inks', 2, 64 * 6),
])
beat('wand', 'impact, a body', '0.20 s from the drawn end', [
    L('ring', 'streak', 'a ring facing the eye about HIT', 12, 'r 4 -> 18 out over 0.15 s', 'blunt.C', '0.85 -> 0 lin', '', 2, 19),
    L('dome', 'glint', 'HIT', 1, 'r 10', 'blunt.C', '0.8 -> 0 over 0.08 s', '', 4, glint(10)),
])
beat('wand', 'impact, the world', '0.40 s', [
    L('ring', 'streak', 'a ring facing the eye about IMPACT', 8, 'r 3 -> 12 out over 0.12 s', 'blunt.C', '0.7 -> 0', '', 2, 13),
    L('dust', 'streak', 'IMPACT, radial', 4, '3 -> 10 out, length 4', 'blunt.M', '0.6 -> 0 over 0.40 s', '', 2, 8),
    L('flash', 'glint', 'IMPACT', 1, 'r 8', 'blunt.C', '0.7 -> 0 over 0.08 s', '', 4, glint(8)),
])

# ---------------------------------------------------------------- Mend (grass, the light half)
beat('mend', 'cast', 'CAST: 10 ticks at 64 Hz, 3 at 20 Hz', [
    L('halo', 'glint', 'TIP', 1, 'r 4 -> 9 in', 'grass.M', '0.35 -> 0.55', 'grows with u', 4, glint(9)),
    L('core', 'glint', 'TIP', 1, 'r 1.5 -> 3 in', 'grass.C', '1.0', 'grows with u', 4, glint(3)),
    L('a leaf pair unfurling', 'leaf pair', 'TIP, the stem along the wand', 1, 'l 2 -> 5 out', 'grass.M -> grass.C', '0.9',
      'opens with u, sway 5 deg', 4, 2 * 0.225 * 25),
    L('the book\'s glow', 'glint', 'BOOK', 1, 'r 4 -> 7 in', 'grass.C', '0.30 -> 0.45', 'grows with u', 4, glint(7)),
])
beat('mend', 'release', '0.12 s', [
    L('flash', 'glint', 'TIP', 1, 'r 8', 'grass.C', '0.85 -> 0 out over 0.10 s', '', 4, glint(8)),
    L('leaves', 'leaf', 'TIP, flung forward at -25, 0, +25 deg', 3, 'l 4, 60 u/s', 'grass.M -> grass.C', '0.9 -> 0', '', 2, 3.6),
])
beat('mend', 'travel', 'the dart\'s flight (1,600 u/s)', [
    L('halo', 'glint', 'the dart', 1, 'r 18 (radius 6 x 3)', 'grass.M', '0.35', '', 4, glint(18)),
    L('head', 'glint', 'the dart', 1, 'r 8', 'grass.C', '1.0', '', 4, glint(8)),
    L('streak', 'streak', 'back along its way, never behind TIP', 1, 'length min(80, flown), half-width 4', 'grass.M at 0 -> grass.C at 0.8',
      '', '', 2, 80 * 8),
    L('leaves', 'leaf', 'orbiting the head at r 7, a turn in 0.25 s, opposite', 2, 'l 5', 'grass.M -> grass.C', '0.9', '', 2, 5.6),
    L('motes', 'glint', 'its places 0.04, 0.08, 0.12 s ago, risen 10 u/s since', 3, 'r 1.5', 'grass.C', '0.8 -> 0 with age', '', 4, glint(1.5)),
])
beat('mend', 'impact, a body: the bloom', '0.50 s from the drawn end (2.1)', [
    L('flash', 'glint', 'HIT', 1, 'r 12', 'grass.C', '0.8 -> 0 out over 0.10 s', '', 4, glint(12)),
    L('leaves opening', 'leaf', 'stems at HIT, facing the eye, every 72 deg', 5, 'tips r 3 -> 12 out over 0.25 s, l 3 -> 9',
      'grass.M -> grass.C', '1 -> 0 over the last 0.15 s', '', 2, 0.225 * 81),
    L('the rising ring', 'wall', 'BODY: its feet', 1, 'r its radius + 2 (15 for her, 16 for a striker), 4 tall; its foot z 0 -> 40 out over 0.40 s',
      'grass.C', '0.55 at its foot -> 0 at its top; out over the last 0.10 s', 'rises', 48, 2 * math.pi * 16 * 4),
    L('motes', 'glint', 'round BODY at r 10, every 60 deg', 6, 'r 1.6; z 0 -> 36 out over 0.50 s', 'grass.C', '0.9 -> 0', 'rise', 4, glint(1.6)),
])
beat('mend', 'impact, the world (a miss)', '0.40 s', [
    L('leaves', 'leaf', 'IMPACT, flung 40 u/s, falling 120 u/s^2', 4, 'l 4', 'grass.M', '0.9 -> 0', 'tumbling', 2, 3.6),
    L('puff', 'glint', 'IMPACT', 1, 'r 8', 'grass.C', '0.6 -> 0 over 0.15 s', '', 4, glint(8)),
])

# ---------------------------------------------------------------- Regen and the cleanse on a body (2.1, 2.2)
beat('status/regen', 'mark, while it holds', 'from the bit appearing to its going', [
    L('motes', 'glint', 'BODY at r 9, bearings k x 120 + 15 x sway', 3, 'r 2.4; z 2 -> 34 lin on a 1.2 s loop each, a third apart',
      'grass.C', '0 -> 0.85 over the loop\'s first 0.2 s, -> 0 over its last 0.3 s', 'rise without end', 4, glint(2.4)),
    L('far (beyond 1,200 u): in place of the motes', 'glint', 'CHEST', 1, 'r 6', 'grass.M', '0.5 + 0.1 x sway', '', 4, glint(6)),
])
beat('status/regen', 'pulse: the zone\'s word Healed', '0.30 s from the word shown', [
    L('the pulse ring', 'wall', 'BODY: its feet', 1, 'r its radius + 3, 3 tall; its foot z 0 -> 20 out over 0.30 s', 'grass.C',
      '0.5 -> 0', 'rises to the hips', 48, 2 * math.pi * 17 * 3),
    L('a leaf pair', 'leaf pair', 'CHEST, 6 u toward the eye', 1, 'l 2 -> 6 out over 0.20 s', 'grass.M -> grass.C', '0.9 -> 0', 'opens', 4,
      2 * 0.225 * 36),
    L('the motes brighten', '(the mark\'s)', 'BODY', 0, 'r x 1.3 over 0.15 s', 'grass.C', 'x 1.8, at most 1', '', 0, 0),
])
beat('status/cleanse', 'the wash on a body a cleanse reached', '0.30 s from the pulse\'s tick (2.2)', [
    L('the wash', 'wall', 'BODY: its feet', 1, 'r its radius + 2, 5 tall; its foot z 0 -> 56 in over 0.30 s', 'grass.C',
      '0.85 at its foot -> 0.20 at its top', 'sweeps up the body and off', 48, 2 * math.pi * 16 * 5),
    L('the crown', 'glint', 'BODY, z 54', 1, 'r 10, from 0.25 s', 'grass.C', '0.9 -> 0 out over 0.12 s', '', 4, glint(10)),
])
beat('status/cleanse', 'a status lifted (each)', '0.45 s, with the wash', [
    L('flakes', 'streak', 'CHEST, flung out 70 u/s and up 60 u/s, slowing (out)', 8, 'length 3, half-width 1',
      'the status\'s M (identity_kit.toml [status_ink])', '1 -> 0 over 0.45 s', 'thrown off', 2, 6),
    L('its mark', '(the status\'s own)', 'BODY', 0, 'ends at once, without its own end look or sound', '', '', '', 0, 0),
])

# ---------------------------------------------------------------- Purify (grass light, at her feet, r 160)
beat('purify', 'cast', 'CAST: 13 ticks at 64 Hz, 4 at 20 Hz', [
    L('the book\'s glow', 'glint', 'BOOK', 1, 'r 6 -> 12 in', 'grass.C', '0.45 -> 0.65', 'grows with u', 4, glint(12)),
    L('its core', 'glint', 'BOOK', 1, 'r 2 -> 4 in', 'grass.C', '1.0', '', 4, glint(4)),
    L('the tip', 'glint', 'TIP', 1, 'r 3', 'grass.C', '0.6', '', 4, glint(3)),
])
beat('purify', 'cast: the circle at her feet', 'CAST (her feet as drawn: it follows her)', [
    p | dict(at='FEET') for p in circle_parts(160, 'grass.C', '0.10', 'the disc out to u x 160', 'grass.C', 'at u x 160 (running out from her feet)',
                                              'grass.M at its foot -> grass.C at its top', '0.80 -> 0.90', '0.20')
])
beat('purify', 'release: the wash spreads', '0.35 s from the release tick', [
    L('ring wave', 'sector', 'FEET', 1, 'a ring 6 u wide, r 0 -> 160 out over 0.20 s, step 15', 'grass.C', '0.85 -> 0.30', '', 48,
      2 * math.pi * 160 * 6, 'floor'),
    L('the walls rising', 'wall', 'FEET', 1, 'r 160, its top z 0 -> 96 out over 0.30 s', 'grass.C', '0.45 at its foot -> 0 at its top; out over the last 0.05 s',
      'the cylinder the zone tests, shown once', 48, 2 * math.pi * 160 * 96),
    L('the fills', '(the circle\'s)', 'FEET', 0, '', '', 'out over 0.10 s', '', 0, 0),
])

# ---------------------------------------------------------------- Briar Patch (grass dark, at the aim, r 140)
beat('briar', 'cast', 'CAST: 20 ticks at 64 Hz, 6 at 20 Hz', [
    L('halo', 'glint', 'TIP', 1, 'r 4 -> 10 in', 'grass.E', '0.55 -> 0.75', 'grows with u (a dark glow)', 4, glint(10)),
    L('core', 'glint', 'TIP', 1, 'r 1.5 -> 3.5 in', 'grass.M', '1.0', '', 4, glint(3.5)),
    L('thorns', 'thorn', 'TIP, pointing out every 120 deg facing the eye', 3, 'length 3 -> 7 in, half-width 0.9 at the base',
      'grass.E at the base -> grass.M at the tip', '1.0', 'grow with u', 1, 3),
])
beat('briar', 'cast: the circle at the aim', 'CAST', circle_parts(140, 'grass.E', '0.22', 'the disc out to u x 140', 'grass.M',
                                                                  'at u x 140 (running out from the centre)',
                                                                  'z 0 -> 4 grass.E -> grass.M; z 4 -> 8 grass.M -> grass.C', '0.85 -> 0.90', '0.36', stripes=2))
beat('briar', 'strike: the thorns burst', '0.30 s from the release tick (another\'s: the area\'s tick)', [
    L('thorns', 'thorn + its light edge', '16 clusters of 3 inside the circle: r = 140 sqrt((k + 0.5) / 16), bearing 137.5 k deg', 48,
      'height 0 -> 6..10 (by cluster) out over 0.12 s, half-width 1.4 at the base, leaning out 15 +- 10 deg',
      'grass.E at the base -> grass.M at the tip; the edge grass.C', '1.0; the edge 0.5 -> 0.7', 'burst up', 2, 8),
    L('the walls come down', 'wall', 'AIM', 1, 'r 140, height 96 -> 0 in over 0.25 s', 'grass.E', '0.55 at its foot -> 0 at its top',
      'the cylinder the zone tests, shown once, falling', 48, 2 * math.pi * 140 * 96),
    L('ring wave', 'sector', 'AIM', 1, 'a ring 6 u wide, r 0 -> 140 out over 0.15 s', 'grass.M', '0.8 -> 0', '', 48, 2 * math.pi * 140 * 6, 'floor'),
])
beat('briar', 'the field, 10 s', 'from the strike to the removal', [
    L('fill', 'sector', 'AIM', 1, 'a disc r 140, step 15', 'grass.E', '0.18', 'darkens the floor', 48, math.pi * 140 * 140, 'floor'),
    L('rim', 'band', 'AIM', 1, 'r 140, two stripes z 0 -> 4 and 4 -> 8 (the side\'s pattern on it, as the cast\'s)',
      'z 0 -> 4 grass.E -> grass.M; z 4 -> 8 grass.M -> grass.C', '0.80 -> 0.90', 'its dark lower stripe says harm', 96,
      2 * math.pi * 140 * 8),
    L('thorns', 'thorn + its light edge', 'the strike\'s 48', 48, 'height 6..10, sway +-3 deg', 'as the strike\'s', '1.0', 'still; jab at a pulse',
      2, 8),
])
beat('briar', 'pulse (each of 11)', '0.30 s from the pulse\'s tick', [
    L('the thorns jab', '(the field\'s)', 'AIM', 0, 'height x 1.6 over 0.06 s, back out over 0.20 s', '', '', '', 0, 0),
    L('the fill darkens', '(the field\'s)', 'AIM', 0, '', 'grass.E', '0.18 -> 0.34 -> 0.18 flare over 0.25 s', '', 0, 0),
])
beat('briar', 'a body hurt at a pulse', '0.25 s from the word shown', [
    L('pricks', 'streak', 'under HIT, at its feet, pointing up into its shins', 3, 'length 4 -> 10 out over 0.10 s, half-width 0.8',
      'grass.E -> grass.M', '1 -> 0', '', 2, 16),
    L('a dark glint', 'glint', 'HIT', 1, 'r 6', 'grass.E', '0.7 -> 0 over 0.15 s', '', 4, glint(6)),
])
beat('briar', 'the end coming, and the end', 'the last 2 s (from the 9th pulse), then 0.40 s from the removal', [
    L('the rim sinks', '(the field\'s)', 'AIM', 0, 'height 8 -> 3 lin over the last 2 s; -> 0 over 0.25 s at the removal', '', '', '', 0, 0),
    L('the fill fades', '(the field\'s)', 'AIM', 0, '', '', 'x (1 -> 0.5) lin over the last 2 s; -> 0 over 0.40 s', '', 0, 0),
    L('the thorns wither', '(the field\'s)', 'AIM', 0, 'sway at 0.5 Hz over the last 2 s; height -> 0 in over 0.40 s', 'the tips M -> E',
      '1 -> 0 over the last 0.15 s', 'into the ground', 0, 0),
])

# ---------------------------------------------------------------- Healing Spring (grass light, at the aim, r 160)
beat('sanctuary', 'cast', 'CAST: 20 ticks at 64 Hz, 6 at 20 Hz', [
    L('halo', 'glint', 'TIP', 1, 'r 4 -> 10 in', 'grass.M', '0.40 -> 0.60', 'grows with u', 4, glint(10)),
    L('core', 'glint', 'TIP', 1, 'r 1.5 -> 3.5 in', 'grass.C', '1.0', '', 4, glint(3.5)),
    L('motes', 'glint', 'rising from TIP, 0 -> 10 u on 0.30 s loops, a third apart', 3, 'r 1.2', 'grass.C', '0.9 -> 0', 'rise', 4, glint(1.2)),
    L('the book\'s glow', 'glint', 'BOOK', 1, 'r 4 -> 8 in', 'grass.C', '0.35', '', 4, glint(8)),
])
beat('sanctuary', 'cast: the circle at the aim', 'CAST', circle_parts(160, 'grass.C', '0.10',
                                                                      'the ring outside the front, (1 - u) x 160 to 160', 'grass.C',
                                                                      'at (1 - u) x 160 (closing on the centre)',
                                                                      'grass.M at its foot -> grass.C at its top', '0.80 -> 0.90', '0.22'))
beat('sanctuary', 'strike: the spring wells up', '0.80 s from the release tick (another\'s: the area\'s tick)', [
    L('the well', 'glint', 'AIM, flung up 120 u/s and out 40 u/s every 30 deg, falling 120 u/s^2', 12, 'r 2', 'grass.C', '1 -> 0 over 0.8 s',
      'a fountain', 4, glint(2)),
    L('ring wave', 'sector', 'AIM', 1, 'a ring 6 u wide, r 0 -> 160 out over 0.30 s', 'grass.C', '0.85 -> 0.30', '', 48, 2 * math.pi * 160 * 6, 'floor'),
    L('the walls rising', 'wall', 'AIM', 1, 'r 160, its top z 0 -> 96 out over 0.30 s, then out over 0.20 s', 'grass.C',
      '0.45 at its foot -> 0 at its top', 'the cylinder, shown once, rising', 48, 2 * math.pi * 160 * 96),
])
beat('sanctuary', 'the field, 10 s', 'from the strike to the removal', [
    L('fill', 'sector', 'AIM', 1, 'a disc r 160, step 15', 'grass.C', '0.12', 'lightens the floor', 48, math.pi * 160 * 160, 'floor'),
    L('rim', 'band', 'AIM', 1, 'r 160, z 0 -> 8 (the side\'s pattern on it)', 'grass.M -> grass.C', '0.80', '', 48, 2 * math.pi * 160 * 8),
    L('motes', 'glint', '12 places: r = 160 sqrt((k + 0.5) / 12), bearing 137.5 k deg', 12,
      'r 1.6; z 0 -> 30 lin on 1.6 s loops, k x 0.13 s apart', 'grass.C', '0 -> 0.8 -> 0', 'rise without end', 4, glint(1.6)),
    L('the centre', 'glint', 'AIM, 2 u up', 1, 'r 12', 'grass.C', '0.35', '', 4, glint(12)),
])
beat('sanctuary', 'pulse (each of 11)', '0.60 s from the pulse\'s tick', [
    L('a ripple', 'sector', 'AIM', 1, 'a ring 4 u wide, r 8 -> 160 out over 0.60 s', 'grass.C', '0.70 -> 0.15', 'spreads to the rim', 48,
      2 * math.pi * 160 * 4, 'floor'),
    L('the centre flares', '(the field\'s)', 'AIM', 0, '', 'grass.C', '0.35 -> 0.8 -> 0.35 flare over 0.30 s', '', 0, 0),
])
beat('sanctuary', 'the end coming, and the end', 'the last 2 s, then 0.40 s from the removal', [
    L('the rim sinks, the fill fades', '(the field\'s)', 'AIM', 0, 'as Briar Patch\'s', '', '', '', 0, 0),
    L('the motes slow', '(the field\'s)', 'AIM', 0, 'their rise x 0.5 over the last 2 s; at the removal none begins', '', '', '', 0, 0),
    L('the last ripple, inward', 'sector', 'AIM', 1, 'a ring 4 u wide, r 160 -> 0 in over 0.40 s', 'grass.C', '0.6 -> 0', 'gathers in', 48,
      2 * math.pi * 160 * 4, 'floor'),
])

# ---------------------------------------------------------------- Thorn Flick (grass), the bare hands
beat('grass_blow', 'cast', 'CAST: 7 ticks at 64 Hz, 2 at 20 Hz', [
    L('glow', 'glint', 'PALM_R', 1, 'r 2 -> 4 in', 'grass.M', '0.5', 'grows with u', 4, glint(4)),
    L('core', 'glint', 'PALM_R', 1, 'r 1 -> 2 in', 'grass.C', '1.0', '', 4, glint(2)),
    L('a thorn', 'thorn', 'PALM_R, pointing along her facing', 1, 'length 2 -> 5 in', 'grass.E -> grass.M', '1.0', '', 1, 2),
])
beat('grass_blow', 'release', '0.08 s', [
    L('flash', 'glint', 'PALM_R', 1, 'r 6', 'grass.C', '0.8 -> 0 out over 0.06 s', '', 4, glint(6)),
])
beat('grass_blow', 'travel', 'the bolt\'s flight (1,800 u/s)', [
    L('the thorn', 'thorn + its light edge', 'the bolt, pointing along its flight', 1, 'length 7, half-width 1.6 at its base',
      'grass.E at the base -> grass.M at the point; the edge grass.C', '1.0', '', 2, 11),
    L('glow', 'glint', 'the bolt', 1, 'r 4', 'grass.C', '0.7', '', 4, glint(4)),
    L('streak', 'streak', 'back along its way', 1, 'length min(48, flown), half-width 1.5', 'grass.M at 0 -> grass.C at 0.8', '', '', 2, 144),
])
beat('grass_blow', 'impact, a body', '0.25 s', [
    L('shards', 'streak', 'HIT, flung out 80 u/s', 4, 'length 3 -> 8, half-width 0.8', 'grass.M -> grass.C', '1 -> 0', '', 2, 13),
    L('dark puff', 'glint', 'HIT', 1, 'r 6', 'grass.E', '0.6 -> 0 over 0.15 s', '', 4, glint(6)),
    L('flash', 'glint', 'HIT', 1, 'r 6', 'grass.C', '0.8 -> 0 over 0.06 s', '', 4, glint(6)),
])
beat('grass_blow', 'impact, the world', '0.30 s', [
    L('shards', 'streak', 'IMPACT', 3, 'length 3 -> 6', 'grass.M', '0.9 -> 0', '', 2, 10),
    L('puff', 'glint', 'IMPACT', 1, 'r 5', 'grass.E', '0.5 -> 0', '', 4, glint(5)),
])

# ---------------------------------------------------------------- Block with the focus (parry; page)
beat('brace', 'guard held', 'GUARD: rises over 0.06 s from its first frame, sinks over 0.10 s at its end', [
    L('the guard band', 'band', 'FEET, her drawn yaw +-60 deg', 1, 'r 24, z 0 -> 7 (16 segments)',
      'parry.E at its foot -> parry.M at its top', '0.75 -> 0.60', 'the side\'s pattern on it: own whole, an ally\'s dashed, a foe\'s teeth 8 wide 5 tall',
      32, 2 * math.pi * 24 / 3 * 7),
    L('its ends', 'straight band', 'at +-60 deg', 2, '3 u wide, z 0 -> 12', 'parry.C', '0.85', '', 2, 36),
])
beat('brace', 'a blow blocked', '0.40 s from the word shown (absorbed over 0)', [
    L('the guard\'s flash', 'band', 'the band over 30 deg about the blow\'s bearing', 1, '1.5 x its height', 'parry.C', '0.95 -> 0 over 0.15 s', '',
      8, 2 * math.pi * 24 / 12 * 10.5),
    L('at the book', 'glint', 'BOOK', 1, 'r 10', 'parry.C', '1 -> 0 over 0.08 s', '', 4, glint(10)),
    L('page flecks', 'streak', 'BOOK_TOP, +-50 deg off the blow\'s way, 70 u/s slowing, falling 40 u/s^2', 4,
      'length 2.5, half-width 0.8, turning (sway +-25 deg at 4 Hz)', 'page.C -> page.M', '1 -> 0 over 0.40 s', 'flutter down', 2, 4),
])
beat('brace', 'the guard broken', '0.35 s', [
    L('the band shatters', 'band', 'its 16 segments', 16, 'flung outward 60 u/s, tumbling', 'parry.M', '0.8 -> 0 over 0.35 s', '', 2, 21),
    L('page flecks', 'streak', 'BOOK_TOP, all round', 8, 'as a block\'s', 'page.C -> page.M', '1 -> 0 over 0.45 s', '', 2, 4),
])


def toml_str(s):
    return '"' + str(s).replace('\\', '\\\\').replace('"', '\\"') + '"'


def main():
    out = ['# The Elder kit\'s effect recipes (ELDER-KIT.md 1 and 2), beat by beat, as the primitives of fx.rs and the first',
           '# two kits\' conventions (SORCERESS-KIT.md 0.5, SOLDIER-KIT.md 0.2): a coder writes the interpreter; every look is',
           '# decided here. A8, team Abilities, designer seat, 2026-12-25. Written by make_recipes.py from one table.',
           '#',
           '# Each [[beat]] is what one beat draws from its tick for its span; its layers are drawn in order (later over',
           '# earlier). Per layer: what, prim, at (an anchor of ELDER-KIT.md 0.4), n, size (units), ink (ink.tone, linear for',
           '# the vertex: identity_kit.toml), alpha, over, tris (one of it at its largest), area (u^2 of one at its largest),',
           '# face (floor or face). fx_budget.py sums n x tris and the screen covered from them.', '']
    tables = []
    for b in B:
        out.append('[[beat]]')
        out.append(f'ability = {toml_str(b["ability"])}')
        out.append(f'beat = {toml_str(b["beat"])}')
        out.append(f'span = {toml_str(b["span"])}')
        out.append('layers = [')
        for l in b['layers']:
            fields = ', '.join(f'{k} = {toml_str(v) if isinstance(v, str) else v}' for k, v in l.items())
            out.append(f'  {{ {fields} }},')
        out.append(']')
        out.append('')
        tris = sum(l['n'] * l['tris'] for l in b['layers'] if not l['what'].startswith(('rim, a foe', 'rim, an ally', 'far (')))
        print(f'{b["ability"]:14s} {b["beat"]:48s} {tris:4d} triangles (own rim; a foe\'s rim adds its teeth)')
        t = [f'**{b["beat"]}** ({b["span"]}):', '', '| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |',
             '|---|---|---|---|---|---|---|---|---|']
        for l in b['layers']:
            t.append(f'| {l["what"]} | {l["prim"]} | {l["at"]} | {l["n"]} | {l["size"]} | {l["ink"]} | {l["alpha"]} | {l["over"]} | '
                     f'{l["n"] * l["tris"]} |')
        t.append(f'| | | | | | | | at its largest | **{tris}** |')
        tables.append((b['ability'], '\n'.join(t)))
    open(os.path.join(HERE, 'recipes.toml'), 'w').write('\n'.join(out))
    with open(os.path.join(HERE, 'recipes_tables.md'), 'w') as f:
        for ab, t in tables:
            f.write(f'<!-- {ab} -->\n{t}\n\n')
    print(f'{len(B)} beats')


main()
