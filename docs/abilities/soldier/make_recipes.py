"""Writes recipes.toml (SOLDIER-KIT.md 1 and 2) from one table, so that the page's tables and the data agree
(A6, 2026-12-24). Each layer: what, prim, at, n, size, ink, alpha, tris (one of it at its largest), area (u^2 of
one at its largest) and face (floor or face) for the screen covered at 10 m (fx_budget.py).

    python3 -I make_recipes.py > make_recipes.txt     (writes recipes.toml beside it; prints each beat's triangles)
"""
import math
import tomllib


def seg(deg, step=7.5):
    return math.ceil(deg / step - 1e-9)


def wedge(reach, arc, kind, heavy=False, foe=False, ally=False, standing_front=False):
    n = seg(arc)
    fill = 2 * n
    rim = 2 * n + 4
    arc_len = reach * math.radians(arc)
    teeth = int(arc_len // 16) + 2 * int(reach // 16)
    area = 0.5 * reach * reach * math.radians(arc)
    h = 12 if heavy else 8
    L = []
    if not ally:
        L += [dict(what='faint fill', prim='sector', at='FEET', n=1, size=f'the wedge {reach} u x {arc} deg, 0.7 u over the floor', ink=f'{kind}.C', alpha='0.06 at the apex -> 0.12 at the rim', tris=fill, area=area, face='floor'),
              dict(what='filled part', prim='sector', at='FEET', n=1, size='out to u x the reach', ink=f'{kind}.C', alpha='0.12 -> 0.26', tris=fill, area=area, face='floor')]
    if standing_front and not ally:
        L.append(dict(what='the front, standing (cannot be parried: 2.6)', prim='band', at='FEET', n=1, size=f'a band at u x {reach} over the arc, z 0 -> 10', ink=f'{kind}.E -> {kind}.C', alpha='0.85 -> 0.90', tris=2 * n, area=arc_len * 10, face='face'))
    else:
        L.append(dict(what='the front', prim='sector', at='FEET', n=1, size='a ring 4 u wide at u x the reach', ink=f'{kind}.C', alpha='0.75', tris=fill, area=arc_len * 4, face='floor'))
    if foe:
        L.append(dict(what="a foe's rim: the foot band", prim='band', at='FEET', n=1, size=f'z 0 -> {h // 2} on the far edge and both sides', ink=f'{kind}.E -> {kind}.M', alpha='0.85', tris=rim, area=(arc_len + 2 * reach) * h / 2, face='face'))
        L.append(dict(what="a foe's rim: teeth", prim='teeth', at='FEET', n=teeth, size='16 u wide, 8 tall, on the band, one every 16 u', ink=f'{kind}.M -> {kind}.C', alpha='0.85 -> 0.90', tris=1, area=64, face='face'))
    elif ally:
        L.append(dict(what="an ally's rim: dashes", prim='band', at='FEET', n=1, size='the own band, 40 u on, 24 off', ink=f'{kind}.E -> {kind}.C', alpha='0.85 -> 0.90', tris=math.ceil(rim * 0.625) + 2, area=(arc_len + 2 * reach) * h * 0.625, face='face'))
    else:
        L.append(dict(what='the rim', prim='band', at='FEET', n=1, size=f'one band z 0 -> {h} on the far edge and both sides', ink=f'{kind}.E (foot) -> {kind}.C (top)', alpha='0.85 -> 0.90', tris=rim, area=(arc_len + 2 * reach) * h, face='face'))
    return L


def crescent(R, a0, a1, h0, h1, tall, kind, heavy=False, whole=False):
    span = abs(a1 - a0)
    n = seg(span)
    L = [dict(what='the floor lit', prim='sector', at='FEET', n=1, size='the wedge', ink=f'{kind}.C', alpha=('0.55' if heavy else '0.45') + ' -> 0 out over ' + ('0.25' if heavy else '0.20') + ' s', tris=2 * n, area=0.5 * R * R * math.radians(span), face='floor')]
    if whole:
        L.append(dict(what='the falling front', prim='band', at='EYE (on the floor)', n=1, size=f'r {R}, the whole arc {a0} -> {a1} at once; its centre {h0} -> {h1} u in over 0.10 s; {tall} tall', ink=f'{kind}.C (lower edge) / {kind}.M (band)', alpha='0.95 / 0.85', tris=2 * n, area=R * math.radians(span) * tall, face='face'))
    else:
        L.append(dict(what='the reach crescent', prim='band', at='EYE (on the floor)', n=1, size=f'r {R}; swept {a0} -> {a1} deg over 0.10 s; its centre {h0} -> {h1} u along the sweep; {tall} tall, pointed over its first and last 10 deg', ink=f'{kind}.C (leading {20 if heavy else 15} deg) / {kind}.M behind', alpha='0.95 / 0.85 -> 0', tris=2 * n, area=R * math.radians(span) * tall * 0.8, face='face'))
    L.append(dict(what='its dark foot', prim='band', at='EYE (on the floor)', n=1, size='a strip 2 u under it', ink=f'{kind}.E', alpha='0.5', tris=2 * n, area=R * math.radians(span) * 2, face='face'))
    if not whole:
        L.append(dict(what='its floor ribbon', prim='sector', at="EYE (at the crescent's height)", n=1, size=f'0.7 x {R} to {R}, swept with it', ink=f'{kind}.M', alpha='0.30 -> 0', tris=2 * n, area=0.5 * (R * R - (0.7 * R) ** 2) * math.radians(span), face='floor'))
    return L


def ribbon(kind, heavy=False):
    k = 5 if heavy else 3
    return [dict(what='the ribbon', prim='strip', at=f'BASE, TIP and TIP@-1..-{k}', n=1, size=f'the blade over the last {0.125 if heavy else 0.06} s of its clip ({k + 1} samples, {k} quads)', ink=f'{kind}.C (tip edge) -> {kind}.M (base edge)', alpha='0.9 newest -> 0 oldest', tris=2 * k, area=25 * 60, face='face'),
            dict(what='its dark copy', prim='strip', at='the same', n=1, size=f'{2 if heavy else 1.5} u wider', ink=f'{kind}.E', alpha='0.45', tris=2 * k, area=28 * 60, face='face')]


HIT = {
    'slash': [dict(what='the cut line', prim='streak', at='HIT', n=1, size="30 long through HIT along the crescent's way, half-width 1.6", ink='slash.C (middle) -> slash.M (ends)', alpha='1 -> 0 in over 0.20 s', tris=2, area=96, face='face'),
              dict(what='its dark copy', prim='streak', at='HIT', n=1, size='half-width 3.2', ink='slash.E', alpha='0.55 -> 0', tris=2, area=192, face='face'),
              dict(what='sparks', prim='streak', at='along the cut line', n=5, size='3 -> 5 long, half-width 0.7; flung 140 u/s, falling 240 u/s^2', ink='parry.C -> parry.M', alpha='1 -> 0 over 0.25 s', tris=2, area=7, face='face'),
              dict(what='flash', prim='glint', at='HIT', n=1, size='r 10', ink='slash.C', alpha='0.85 -> 0 out over 0.08 s', tris=4, area=200, face='face')],
    'slash_heavy': [dict(what='the cut line', prim='streak', at='HIT', n=1, size='40 long, half-width 2.2', ink='slash.C -> slash.M', alpha='1 -> 0', tris=2, area=176, face='face'),
                    dict(what='its dark copy', prim='streak', at='HIT', n=1, size='half-width 4.4', ink='slash.E', alpha='0.55 -> 0', tris=2, area=352, face='face'),
                    dict(what='sparks', prim='streak', at='along the cut line', n=8, size='3 -> 5 long', ink='parry.C -> parry.M', alpha='1 -> 0 over 0.25 s', tris=2, area=8, face='face'),
                    dict(what='flash', prim='glint', at='HIT', n=1, size='r 16', ink='slash.C', alpha='0.85 -> 0', tris=4, area=512, face='face'),
                    dict(what='dome', prim='glint', at='HIT', n=1, size='r 12', ink='blunt.C', alpha='0.6 -> 0 over 0.10 s', tris=4, area=288, face='face'),
                    dict(what='ring on the floor', prim='sector', at='FLOOR@ under the struck body', n=1, size='a ring 4 u wide, r 10 -> 30 out over 0.25 s, step 15', ink='blunt.M', alpha='0.5 -> 0', tris=48, area=754, face='floor')],
    'pierce': [dict(what='the star', prim='streak', at='HIT', n=4, size='4 -> 16 long out over 0.12 s, half-width 1.2, an X facing the eye', ink='pierce.C -> pierce.M', alpha='1 -> 0', tris=2, area=38, face='face'),
               dict(what='through', prim='streak', at='HIT', n=1, size="12 on along the blow's way, half-width 1.0", ink='pierce.C', alpha='0.9 -> 0 over 0.10 s', tris=2, area=24, face='face'),
               dict(what='flash', prim='glint', at='HIT', n=1, size='r 8', ink='pierce.C', alpha='0.85 -> 0 over 0.06 s', tris=4, area=128, face='face')],
    'blunt': [dict(what='ring', prim='streak', at='HIT', n=12, size='a ring facing the eye, r 4 -> 18 out over 0.15 s', ink='blunt.C', alpha='0.85 -> 0 lin', tris=2, area=19, face='face'),
              dict(what='dust', prim='streak', at='HIT', n=6, size='radial, 4 -> 14 out, length 5', ink='blunt.M', alpha='0.6 -> 0 over 0.40 s', tris=2, area=10, face='face'),
              dict(what='dome', prim='glint', at='HIT', n=1, size='r 10', ink='blunt.C', alpha='0.8 -> 0 over 0.08 s', tris=4, area=200, face='face')],
}

beats = []


def B(ability, beat, span, layers):
    beats.append(dict(ability=ability, beat=beat, span=span, layers=layers))


B('hit', 'slash', '0.25 s from the word shown', HIT['slash'])
B('hit', 'slash, heavy', '0.25 s', HIT['slash_heavy'])
B('hit', 'pierce', '0.15 s', HIT['pierce'])
B('hit', 'blunt', '0.40 s', HIT['blunt'])
for ab, R, A, kind, heavy, cres in [
        ('sword', 72, 90, 'slash', False, (-45, 45, 14, 52, 10)),
        ('sword_2', 76, 110, 'slash', False, (55, -55, 18, 34, 10)),
        ('sword_3', 80, 70, 'slash', True, (-35, 35, 64, 6, 12)),
        ('break_armor', 80, 60, 'slash', False, (-30, 30, 46, 12, 10)),
        ('knife', 56, 70, 'slash', False, (-35, 35, 40, 46, 6))]:
    B(ab, 'wind-up: the wedge (own)', 'WINDUP', wedge(R, A, kind, heavy))
    B(ab, "wind-up: the wedge (a foe's, near)", 'WINDUP', wedge(R, A, kind, heavy, foe=True))
    B(ab, "wind-up: the wedge (an ally's)", 'WINDUP', wedge(R, A, kind, heavy, ally=True))
    L = crescent(R, *cres, kind, heavy) + ribbon(kind, heavy)
    if ab == 'break_armor':
        L.append(dict(what='its crack', prim='streak', at="along the crescent's middle", n=4, size='dashes of 12 u of crescent, 4 u gaps, half-width 1.0', ink='air.E', alpha='0.75 -> 0', tris=2, area=24, face='face'))
    if ab == 'sword_3':
        L.append(dict(what='the bite in the floor: puffs', prim='glint', at='FLOOR@ (80 u, +35 deg)', n=3, size='r 4 -> 10 rising 8 u', ink='blunt.M', alpha='0.6 -> 0 over 0.35 s', tris=4, area=200, face='face'))
        L.append(dict(what='the bite in the floor: ring', prim='streak', at='FLOOR@, lying on the floor', n=12, size='a ring of 12 strokes, r 4 -> 16, 3 long', ink='blunt.C', alpha='0.5 -> 0', tris=2, area=12, face='floor'))
    B(ab, 'strike', '0.36 s (heavy 0.45)', L)
B('overhead', 'wind-up: the wedge (own)', 'WINDUP', wedge(80, 60, 'slash', True))
B('overhead', "wind-up: the wedge (a foe's, near)", 'WINDUP', wedge(80, 60, 'slash', True, foe=True))
B('overhead', "wind-up: the wedge (an ally's)", 'WINDUP', wedge(80, 60, 'slash', True, ally=True))
B('overhead', 'strike', '0.55 s', crescent(80, -30, 30, 72, 4, 12, 'slash', True, whole=True) + ribbon('slash', True) + [
    dict(what='the front lands: the dust line', prim='sector', at='FLOOR@ along the far edge', n=1, size='r 74 to 86 over +-30 deg', ink='blunt.M', alpha='0.6 -> 0 out over 0.35 s', tris=16, area=1005, face='floor'),
    dict(what='the front lands: puffs', prim='glint', at='along the far edge', n=6, size='r 6 -> 14 rising 10 u', ink='blunt.M', alpha='0.5 -> 0 over 0.40 s', tris=4, area=392, face='face')])
B('thrust', 'wind-up: the wedge (own)', 'WINDUP', wedge(84, 30, 'pierce'))
B('thrust', "wind-up: the wedge (a foe's, near)", 'WINDUP', wedge(84, 30, 'pierce', foe=True))
B('thrust', "wind-up: the wedge (an ally's)", 'WINDUP', wedge(84, 30, 'pierce', ally=True))
B('thrust', 'strike', '0.30 s', [
    dict(what='the floor lit', prim='sector', at='FEET', n=1, size='the wedge', ink='pierce.C', alpha='0.45 -> 0 out over 0.20 s', tris=8, area=1847, face='floor'),
    dict(what='the thrust line', prim='streak', at='TIP at the strike, along his facing', n=1, size='out to the reach over 0.08 s, half-width 2.5', ink='pierce.C (head) / pierce.M (body)', alpha='1.0 / 0.85 -> 0', tris=2, area=240, face='face'),
    dict(what='its dark copy', prim='streak', at='the same', n=1, size='half-width 4', ink='pierce.E', alpha='0.45', tris=2, area=384, face='face'),
    dict(what='the point', prim='glint', at="the line's head", n=1, size='r 4', ink='pierce.C', alpha='1.0', tris=4, area=32, face='face')] + ribbon('pierce'))
B('shield_bash', 'wind-up: the wedge (own), its front standing', 'WINDUP', wedge(60, 60, 'blunt', standing_front=True))
B('shield_bash', "wind-up: the wedge (a foe's, near), its front standing", 'WINDUP', wedge(60, 60, 'blunt', foe=True, standing_front=True))
B('shield_bash', "wind-up: the wedge (an ally's)", 'WINDUP', wedge(60, 60, 'blunt', ally=True))
B('shield_bash', 'strike', '0.40 s', [
    dict(what='the floor lit', prim='sector', at='FEET', n=1, size='the wedge', ink='blunt.C', alpha='0.45 -> 0', tris=16, area=1885, face='floor'),
    dict(what='the wave', prim='band', at='EYE (on the floor)', n=1, size='an arc standing at r 18 -> 60 out over 0.08 s, +-30 deg, centred 40 u up, 20 tall', ink='blunt.C (front edge) / blunt.M', alpha='0.9 / 0.6, x (1 - r/60)', tris=16, area=1257, face='face'),
    dict(what='its dust', prim='streak', at="the wave's foot", n=6, size='flung forward 160 u/s, length 6', ink='blunt.M', alpha='0.5 -> 0 over 0.30 s', tris=2, area=12, face='face'),
    dict(what="the boss's flash", prim='glint', at='BOSS', n=1, size='r 8', ink='blunt.C', alpha='0.8 -> 0 over 0.06 s', tris=4, area=128, face='face')])
B('shield_wall', 'held: the guard band (own)', 'while GUARD', [
    dict(what='the guard band', prim='band', at='FEET, his yaw +-75 deg', n=1, size='r 24, z 0 -> 7', ink='parry.E (foot) -> parry.M (top)', alpha='0.75 -> 0.60', tris=40, area=440, face='face'),
    dict(what='its ends', prim='straight_band', at='+-75 deg', n=2, size='3 u wide, z 0 -> 12', ink='parry.C', alpha='0.85', tris=2, area=36, face='face')])
B('shield_wall', 'a blow blocked', '0.22 s', [
    dict(what="the guard's flash", prim='band', at="the band, 30 deg about the blow's bearing", n=1, size='1.5 x its height', ink='parry.C', alpha='0.95 -> 0 over 0.15 s', tris=12, area=132, face='face'),
    dict(what="the boss's glint", prim='glint', at='BOSS', n=1, size='r 12', ink='parry.C', alpha='1 -> 0 over 0.08 s', tris=4, area=288, face='face'),
    dict(what='sparks', prim='streak', at="BOSS, along the shield's face", n=4, size='+-50 deg off the blow, 180 u/s, falling, length 4', ink='parry.C -> parry.M', alpha='1 -> 0 over 0.22 s', tris=2, area=6, face='face')])
B('shield_wall', 'broken', '0.35 s', [
    dict(what='the band shatters', prim='streak', at="each of the band's 20 segments", n=20, size='flung outward 60 u/s, tumbling', ink='parry.M', alpha='0.8 -> 0 over 0.35 s', tris=2, area=21, face='face')])
B('illusion_slash', 'cast', 'the CAST', [
    dict(what="the blade's glow", prim='glint', at='MID, TIP', n=2, size='r 3 -> 7, 2 -> 5 in', ink='slash.C', alpha='0.6 -> 0.9', tris=4, area=98, face='face'),
    dict(what='the edge lit', prim='streak', at='BASE to TIP', n=1, size='half-width 1.2', ink='slash.C', alpha='0.3 -> 0.7', tris=2, area=60, face='face')])
B('illusion_slash', 'the lane (own)', 'from S through the flight', [
    dict(what='faint fill', prim='line', at='under SPAWN along his facing', n=1, size='450 long, 24 wide', ink='slash.C', alpha='0.10', tris=2, area=10800, face='floor'),
    dict(what='filled part', prim='line', at='the same', n=1, size='out to u x 450', ink='slash.C', alpha='0.22', tris=2, area=10800, face='floor'),
    dict(what='the front', prim='line', at='across it at u x 450', n=1, size='4 u wide', ink='slash.C', alpha='0.75', tris=2, area=96, face='floor'),
    dict(what='its rims', prim='straight_band', at='its two sides and its far end', n=3, size='6 u tall', ink='slash.E -> slash.C', alpha='0.85', tris=4, area=2700, face='face')])
B('illusion_slash', 'release', '0.10 s', [dict(what='flash', prim='glint', at='SPAWN', n=1, size='r 14', ink='slash.C', alpha='0.9 -> 0 out 0.08 s', tris=4, area=392, face='face')])
B('illusion_slash', 'flight', 'the bolt', [
    dict(what='the wave', prim='band', at='the bolt', n=1, size='a crescent of 6 segments, chord 26, tilted 30 deg, bowed 8, 5 thick', ink='slash.C (front) / slash.M / slash.E (trailing edge)', alpha='0.95 / 0.85 / 0.6', tris=24, area=130, face='face'),
    dict(what='ghosts', prim='band', at='20, 40, 60, 80 u behind', n=4, size='the same band', ink='slash.M', alpha='0.50, 0.35, 0.20, 0.10', tris=12, area=130, face='face'),
    dict(what='its light on the lane', prim='line', at='the lane under it', n=1, size='24 wide, 30 long', ink='slash.C', alpha='0.30', tris=2, area=720, face='floor')])
B('illusion_slash', 'end', '0.12 s; the mark 2 s', [
    dict(what='frays', prim='streak', at='where it ended', n=5, size='flung on at 400 u/s', ink='slash.C', alpha='1 -> 0', tris=2, area=8, face='face'),
    dict(what='a cut mark (the world)', prim='disc', at='IMPACT', n=1, size='20 by 4', ink='slash.E', alpha='0.45, 2 s', tris=20, area=80, face='face')])
for ab, R, front, ftris in [('fists', 48, 'a wave band r 16 -> 48 over 0.08 s, +-20 deg, centred 44 u, 8 tall', 12),
                            ('fists_2', 48, 'a blunt crescent at r 48 swept -30 -> +30 over 0.08 s, centred 30 u, 8 tall', 16),
                            ('kick', 64, 'a wave band r 20 -> 64 over 0.08 s, +-25 deg, centred 22 u, 10 tall', 16)]:
    B(ab, 'wind-up: the wedge (own)', 'WINDUP', wedge(R, 60, 'blunt'))
    B(ab, "wind-up: the wedge (a foe's, near)", 'WINDUP', wedge(R, 60, 'blunt', foe=True))
    B(ab, "wind-up: the wedge (an ally's)", 'WINDUP', wedge(R, 60, 'blunt', ally=True))
    L = [dict(what='the floor lit', prim='sector', at='FEET', n=1, size='the wedge', ink='blunt.C', alpha='0.45 -> 0', tris=16, area=0.5 * R * R * math.radians(60), face='floor'),
         dict(what='the front', prim='band', at='EYE (on the floor)', n=1, size=front, ink='blunt.C / blunt.M', alpha='0.9 / 0.6', tris=ftris, area=R * math.radians(50) * 9, face='face')]
    if ab != 'kick':
        L.append(dict(what="the fist's streak", prim='streak', at='FIST_R now and 0.02, 0.04 s of clip before', n=2, size='half-width 2', ink='blunt.C', alpha='0.7 -> 0', tris=2, area=16, face='face'))
    else:
        L.append(dict(what='dust under the shoved feet', prim='streak', at="the struck body's feet, behind it", n=2, size='its slide', ink='blunt.M', alpha='0.4 -> 0 over 0.30 s', tris=2, area=40, face='floor'))
    B(ab, 'strike', '0.30 s', L)
B('musket', 'the shot', '0.05 s; the smoke 0.8 s', [
    dict(what='flash', prim='glint', at='MUZZLE', n=1, size='r 10', ink='powder.C', alpha='1.0 -> 0 out', tris=4, area=200, face='face'),
    dict(what='rays', prim='streak', at="from MUZZLE, 25 deg off the shot's line, every 60 deg", n=6, size='6 -> 14 long, half-width 1.2', ink='powder.C -> powder.M', alpha='1 -> 0', tris=2, area=34, face='face'),
    dict(what='the flame', prim='streak', at="along the shot's line", n=1, size='18 long, half-width 3', ink='powder.M -> powder.E', alpha='0.9 -> 0', tris=2, area=108, face='face'),
    dict(what='smoke', prim='glint', at='from MUZZLE, drifting 10 forward and 20 up', n=3, size='r 4 -> 12', ink='smoke.C', alpha='0.45 -> 0 over 0.8 s', tris=4, area=288, face='face')])
B('musket', 'on the world: grit', '0.20 s', [dict(what='grit', prim='streak', at="the bullet's mark", n=3, size='length 3, 120 u/s', ink='blunt.M', alpha='0.6 -> 0', tris=2, area=6, face='face')])
B('carbine', 'a shot', '0.05 s; a wisp 0.4 s', [
    dict(what='flash', prim='glint', at='MUZZLE', n=1, size='r 6', ink='powder.C', alpha='1 -> 0', tris=4, area=72, face='face'),
    dict(what='rays', prim='streak', at='MUZZLE', n=4, size='4 -> 9 long', ink='powder.C -> powder.M', alpha='1 -> 0', tris=2, area=18, face='face'),
    dict(what='a wisp (at most four a gun)', prim='glint', at='MUZZLE, rising 10', n=1, size='r 3 -> 7', ink='smoke.C', alpha='0.35 -> 0 over 0.40 s', tris=4, area=98, face='face')])
B('mark', 'Exposed', 'its 12 s', [
    dict(what='the cracked ring, dark line', prim='streak', at='CHEST + 4, facing the eye', n=5, size='r 11, five of eight 45-deg arcs (three broken off), half-width 1.4', ink='air.E', alpha='0.90', tris=2, area=24, face='face'),
    dict(what='the cracked ring, light line', prim='streak', at='the same', n=5, size='half-width 0.8', ink='air.C', alpha='0.85', tris=2, area=14, face='face'),
    dict(what='shards falling', prim='glint', at='from its gaps', n=2, size='r 1.5, falling 16 u on a 0.8 s loop', ink='air.C', alpha='0.8 -> 0', tris=4, area=4.5, face='face')])
B('mark', 'Exposed: its birth', '0.30 s', [dict(what='the ring bursts', prim='glint', at='its gaps', n=6, size='shards flung', ink='air.C', alpha='1 -> 0 over 0.30 s', tris=4, area=4.5, face='face')])
B('mark', 'Weakened', 'its 12 s', [
    dict(what='tendrils, dark copy', prim='streak', at='each wrist (FIST_R, FIST_L), two each', n=4, size='6 long, half-width 1.4, drooping, swaying 1 Hz', ink='grass.E', alpha='0.80', tris=2, area=16.8, face='face'),
    dict(what='tendrils', prim='streak', at='over the dark copies', n=4, size='6 long, half-width 0.8', ink='grass.M -> grass.C at the tip', alpha='0.85', tris=2, area=9.6, face='face'),
    dict(what='thorns', prim='glint', at='on each tendril', n=4, size='r 0.8', ink='grass.C', alpha='0.9', tris=4, area=1.3, face='face')])
B('mark', 'Knocked Down: the landing', '0.40 s', [
    dict(what='the dust ring', prim='sector', at='FLOOR@ under the hips', n=1, size='4 wide, r 8 -> 26 out over 0.30 s, step 15', ink='blunt.M', alpha='0.55 -> 0', tris=48, area=653, face='floor'),
    dict(what='puffs', prim='glint', at='about it', n=4, size='r 4 -> 10 rising 8 u', ink='blunt.M', alpha='0.5 -> 0 over 0.40 s', tris=4, area=200, face='face')])
B('mark', 'Staggered: the sparks', 'its 400 ms (800 ms reeling after a parry)', [
    dict(what='sparks over the head', prim='glint', at='OVER + 4, circling at r 7, a turn every 0.6 s', n=3, size='r 1.6', ink='parry.C', alpha='0.9', tris=4, area=5, face='face')])
B('mark', 'Slowed', 'its 1.5 s', [
    dict(what='clods, dark', prim='glint', at='on the floor at r 12 about the feet, every 120 deg', n=3, size='r 3', ink='ground.E', alpha='0.85', tris=4, area=18, face='floor'),
    dict(what='clods, light', prim='glint', at='over each dark one', n=3, size='r 1.6', ink='ground.C', alpha='0.90', tris=4, area=5, face='floor'),
    dict(what='a heavy trail', prim='streak', at='behind the feet while it moves', n=2, size='length speed x 0.06 s', ink='ground.M', alpha='0.6 -> 0', tris=2, area=20, face='floor')])
B('far', 'a mark beyond 1,200 u', 'instead of the mark', [dict(what='glint', prim='glint', at='CHEST', n=1, size='r 8', ink='air.M / grass.M / ground.M', alpha='0.8', tris=4, area=128, face='face')])


def q(s):
    return '"' + str(s).replace('"', "'") + '"'


def main():
    out = ["# The Soldier kit's effect recipes (SOLDIER-KIT.md 1 and 2), beat by beat, as the primitives of fx.rs and",
           "# her kit's conventions (SORCERESS-KIT.md 0.5): a coder writes the interpreter; every look is decided here.",
           "# A6, team Abilities, designer seat, 2026-12-24. Written by make_recipes.py from one table.",
           '#',
           '# Each [[beat]] is what one beat draws from its tick for its span; its layers are drawn in order (later over',
           '# earlier). Per layer: what, prim (glint streak sector band straight_band teeth wall disc line strip), at (an',
           '# anchor of SOLDIER-KIT.md 0.4), n, size (units), ink (ink.tone: converted to linear for the vertex), alpha,',
           '# tris (triangles of one at its largest; 7.5-deg segments unless "step 15"), area (u^2 of one at its largest)',
           '# and face (floor: lies on the floor; face: stands or faces the eye): fx_budget.py sums n x tris and the',
           '# screen covered at 10 m from them.', '']
    for b in beats:
        out += ['[[beat]]', f'ability = {q(b["ability"])}', f'beat = {q(b["beat"])}', f'span = {q(b["span"])}', 'layers = [']
        for l in b['layers']:
            out.append('  { ' + ', '.join(f'{k} = {q(v) if isinstance(v, str) else (round(v, 1) if isinstance(v, float) else v)}' for k, v in l.items()) + ' },')
        out += [']', '']
    open('recipes.toml', 'w').write('\n'.join(out))
    tomllib.load(open('recipes.toml', 'rb'))
    print(f'{len(beats)} beats; each beat\'s triangles at its largest (n x tris over its layers):')
    for b in beats:
        print(f'  {b["ability"]:16s} {b["beat"]:58s} {sum(l["n"] * l["tris"] for l in b["layers"]):5d}')


if __name__ == '__main__':
    main()
