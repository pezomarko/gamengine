"""The Elder kit's layers over the grounds the client draws, in linear light, four visions (A8, 2026-12-25). The
method and functions are the Soldier's (../soldier/colour_check.py: an ink blended in linear light over a
measured ground, Machado 2009 for the three deficiencies at severity 1, CIEDE2000) and his measured grounds
(../soldier/identity_kit.toml [measured]); the inks are this kit's (identity_kit.toml). Scale (IDENTITY.md 6):
20 and over reads at a glance, 10 to 20 side by side, under 5 is one colour.

    python3 -I colour_check.py > colour_check.txt

The questions: does a helpful field (Grass's C, lightening) and a harmful one (Grass's E, darkening) each read
on every ground, and are the two told apart from each other on the same ground in every vision; do the rims
read; is a lifted status's ink told from the wash it is thrown off in; does Regen's mote read on a body.
"""
import os
import sys
sys.dont_write_bytecode = True   # leave no cache in the other seats' folders
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
SOL = os.path.join(HERE, '..', 'soldier')
sys.path.insert(0, SOL)
sys.argv = [sys.argv[0], os.path.join(SOL, 'identity_kit.toml')]
import colour_check as C  # noqa: E402  (reads the Soldier's grounds at import)

KIT = tomllib.load(open(os.path.join(HERE, 'identity_kit.toml'), 'rb'))
INK = {k: {t: tuple(v[t]) for t in ('core', 'main', 'edge')} for k, v in KIT['ink'].items()}
STATUS = {k: tuple(v) for k, v in KIT['status_ink'].items()}
G = C.bg
FLOORS = C.FLOORS
KINDS = C.KINDS


def de(a, b, kind):
    return C.de2000(C.simulate(a, kind), C.simulate(b, kind))


def against_ground(c, a, label):
    rows = []
    for g in FLOORS:
        seen = C.over(c, a, G[g])
        worst = min((de(seen, G[g], k), k) for k in KINDS)
        rows.append((worst[0], g, de(seen, G[g], 'normal'), worst[1]))
    rows.sort()
    lo = rows[0]
    print(f'  {label}: least {lo[0]:5.1f} ({lo[1]}, {lo[3]}); normal vision {min(r[2] for r in rows):5.1f} to {max(r[2] for r in rows):5.1f}')
    return lo[0]


def main():
    print('# 1. The fields\' fills against the bare floor (each ground, the worst of four visions)')
    help_c, harm_e = INK['grass']['core'], INK['grass']['edge']
    against_ground(help_c, 0.12, 'help: Grass C at 0.12 (Healing Spring\'s fill, 10 s)')
    against_ground(help_c, 0.10, 'help: Grass C at 0.10 (the faint fill of a cast)')
    against_ground(harm_e, 0.18, 'harm: Grass E at 0.18 (Briar Patch\'s fill, 10 s)')
    against_ground(harm_e, 0.22, 'harm: Grass E at 0.22 (the faint fill of its cast)')
    print('\n# 2. Help against harm on the same ground: the two fills side by side (the brief: "by more than colour")')
    worst_all = 99
    for g in FLOORS:
        a = C.over(help_c, 0.12, G[g])
        b = C.over(harm_e, 0.18, G[g])
        vals = {k: de(a, b, k) for k in KINDS}
        worst_all = min(worst_all, min(vals.values()))
        print(f'  {g:18s} ' + '  '.join(f'{k} {v:5.1f}' for k, v in vals.items()))
    print(f'  least of all: {worst_all:.1f}')
    print('\n# 2b. The same with the old way (both fields in one green at the same alpha: Grass M at 0.15)')
    for g in FLOORS[:3]:
        a = C.over(INK['grass']['main'], 0.15, G[g])
        print(f'  {g:18s} help = harm: 0.0 (one ink); against the floor normal {de(a, G[g], "normal"):5.1f}')
    print('\n# 3. The rims (a band 8 u tall) against the floor behind them: foot and top tones at their alpha')
    against_ground(INK['grass']['main'], 0.80, 'help rim foot: Grass M at 0.80')
    against_ground(INK['grass']['core'], 0.90, 'help rim top: Grass C at 0.90')
    against_ground(INK['grass']['edge'], 0.85, 'harm rim foot: Grass E at 0.85')
    against_ground(INK['grass']['main'], 0.90, 'harm rim top: Grass M at 0.90')
    print('\n# 4. A lifted status\'s flakes (its M at 1.0) against the wash they are thrown off in (Grass C at 0.85 over a body:')
    print('#    the Soldier\'s shirt and red stand for a body\'s colours)')
    for s, c in STATUS.items():
        worst = 99
        for body in ('soldier_shirt', 'soldier_red', 'yard_floor_lit'):
            wash = C.over(help_c, 0.85, G[body])
            worst = min(worst, min(de(c, wash, k) for k in KINDS))
        print(f'  {s:8s} {c}: least {worst:5.1f} against the wash (four visions)')
    print('\n# 5. Regen\'s motes (Grass C at 0.85) on a body and on the floor behind it')
    for body in ('soldier_shirt', 'soldier_red', 'yard_floor_lit', 'arena_sand', 'town_wall'):
        m = C.over(help_c, 0.85, G[body])
        print(f'  over {body:16s} least {min(de(m, G[body], k) for k in KINDS):5.1f}')
    print('\n# 6. Grass\'s light half against its dark half (the two fields\' bands at their tops), four visions')
    for k in KINDS:
        print(f'  {k}: help top {de(INK["grass"]["core"], INK["grass"]["main"], k):5.1f} from harm top (M); '
              f'help foot M vs harm foot E {de(INK["grass"]["main"], INK["grass"]["edge"], k):5.1f}')


main()
