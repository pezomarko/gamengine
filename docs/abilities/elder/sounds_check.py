"""sounds.toml against the rules of assets/content/sounds.toml (gm-content sounds.rs on skills/standard a35e4b3c:
the eighteen beats, the eight fields, the places, the ranges; status sets by gm_core's status names), the
Soldier's checker's rules (../soldier/sounds_check.py) reused; and against the game: each set's key is a row of
hers or a status, no key clashes with the sets already in the table (skills/standard's sounds.toml, given as a
file), every patch is one of the 37 the game has or one of her nine (patches.toml: refused by the real check
until they are made), and every `"charge"` pitch lands inside the mixer's 0.25..4 at 64 and 20 Hz. A8,
2026-12-25. Read only: nothing of the game is run.

    git -C the checkout show skills/standard:assets/content/sounds.toml > /tmp/.../shipped.toml
    python3 -I sounds_check.py sounds.toml patches.toml SHIPPED.toml > sounds_check.txt
"""
import math
import os
import sys
sys.dont_write_bytecode = True   # leave no cache in the other seats' folders
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'soldier'))
import sounds_check as S  # noqa: E402

FIRST_KITS = ['fire_charge', 'fire_release', 'fire_impact', 'fire_out', 'blunt_swing', 'blunt_hit', 'boon_land',
              'boon_end', 'silence_land', 'slash_swing', 'slash_hit', 'pierce_hit', 'shield_wood', 'shield_iron',
              'gunshot', 'ram', 'crack']
ROWS = {'wand': 120, 'mend': 150, 'brace': 0, 'purify': 200, 'briar': 300, 'sanctuary': 300, 'grass_blow': 100}
LENGTH = {'cast': 0.300}     # today's cast patch (SOUND.md 2); hers from patches.toml below


def ticks(ms, hz):
    return math.ceil(ms * hz / 1000 - 1e-9)


def main():
    sets = tomllib.load(open(sys.argv[1], 'rb'))['set']
    mine = tomllib.load(open(sys.argv[2], 'rb'))['patch']
    shipped = tomllib.load(open(sys.argv[3], 'rb'))['set']
    names = [p['name'] for p in mine]
    for p in mine:
        LENGTH[p['name']] = max(p_.get('start', 0) + p_['attack'] + p_.get('hold', 0) + p_['decay'] for p_ in p['parts']) / 1000
    problems, used, lines = [], {}, 0
    shipped_keys = {s['key'] for s in shipped}

    def patch(owner, name):
        if name in S.LOOPS:
            problems.append(f'{owner}: {name} is a loop')
        elif name in S.TODAY:
            used.setdefault("today's twenty", set()).add(name)
        elif name in FIRST_KITS:
            used.setdefault("the first two kits' seventeen (AP7a: in the game)", set()).add(name)
        elif name in names:
            used.setdefault('hers (patches.toml): refused until they are made', set()).add(name)
        else:
            problems.append(f'{owner}: {name} is nobody\'s patch')

    def num(owner, line, field, lo, hi, default, open_lo=False):
        v = line.get(field, default)
        if not isinstance(v, (int, float)) or (v <= lo if open_lo else v < lo) or v > hi:
            problems.append(f'{owner}: {field} {v} out of {lo}..{hi}')

    keys = set()
    charges = []
    for s in sets:
        key = s.get('key')
        if key is None or not S.valid_key(key):
            problems.append(f'a set\'s key {key!r} is not a key')
            continue
        if key in keys:
            problems.append(f'set {key}: twice')
        keys.add(key)
        if key in shipped_keys:
            problems.append(f'set {key}: the table already has it')
        if key.startswith('status/'):
            if key[7:] not in S.STATUSES:
                problems.append(f'set {key}: no such status')
        elif key not in ROWS:
            problems.append(f'set {key}: no row of hers')
        for beat, line in s.items():
            if beat == 'key':
                continue
            owner = f'set {key}, {beat}'
            lines += 1
            if beat not in S.BEATS:
                problems.append(f'{owner}: no such beat')
            for f in line:
                if f not in S.FIELDS:
                    problems.append(f'{owner}: no field {f}')
            patch(owner, line['patch'])
            if line.get('pitch', 1.0) == 'charge':
                for hz in (64, 20):
                    secs = ticks(ROWS[key], hz) / hz
                    step = LENGTH[line['patch']] / secs
                    charges.append(f'{key} {beat}: {line["patch"]} ({LENGTH[line["patch"]]:.3f} s) over {secs * 1000:.1f} ms at {hz} Hz = {step:.2f}')
                    if not 0.25 <= step <= 4.0:
                        problems.append(f'{owner}: the charge plays at {step:.2f} at {hz} Hz, past the clamp')
            else:
                num(owner, line, 'pitch', *S.PITCHES, 1.0)
            num(owner, line, 'vary', 0.0, S.MAX_VARY, 0.0)
            num(owner, line, 'gain', 0.0, 1.0, 1.0, open_lo=True)
            if 'at' in line and line['at'] not in S.PLACES:
                problems.append(f'{owner}: at {line["at"]} is no place')
            for b in line.get('stop', []):
                if b not in S.BEATS:
                    problems.append(f'{owner}: stop names {b}')
            if 'most' in line and not (isinstance(line['most'], int) and 1 <= line['most'] <= S.MAX_MOST):
                problems.append(f'{owner}: most {line["most"]}')
            lay = line.get('layer')
            if lay is not None:
                for f in lay:
                    if f not in S.LAYER_FIELDS:
                        problems.append(f'{owner}: layer field {f}')
                patch(owner + ' (layer)', lay['patch'])
                num(owner + ' (layer)', lay, 'pitch', *S.PITCHES, 1.0)
                num(owner + ' (layer)', lay, 'gain', 0.0, 1.0, 1.0, open_lo=True)
    print(f'{len(sets)} sets, {lines} lines, against the rules of sounds.rs (skills/standard a35e4b3c) and the '
          f'{len(shipped)} sets already in its table:')
    print('  ' + ('no problem' if not problems else '\n  '.join(problems)))
    print('\nThe patches the lines name:')
    for who, n in used.items():
        print(f'  {who}: {", ".join(sorted(n))}')
    print('\nEach charge\'s step (the patch\'s length over the cast\'s ticks; the mixer clamps to 0.25..4):')
    for c in charges:
        print('  ' + c)
    rows = [k for k in ROWS if k not in keys]
    print(f'\nRows of hers with no set of their own (heard by their verbs\' sets): {", ".join(rows) or "none"}')


main()
