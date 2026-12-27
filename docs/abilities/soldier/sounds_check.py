"""sounds.toml against the rules of assets/content/sounds.toml as committed at 8b7e400e (gm-content
sounds.rs, gm-model sound.rs: SOUND.md 2.1), and against the design it comes from (sound_sets.toml):
every set's key, beat, field, place and number checked as the content check checks them; the patches
sorted into the synthesiser's twenty, hers and his (the ones the check refuses until P7a makes them).
A6, 2026-12-24. Read only: nothing of the game is run.

    python3 -I sounds_check.py sounds.toml patches.toml ../sorceress/patches.toml > sounds_check.txt
"""
import sys
import tomllib

BEATS = ['windup', 'strike', 'recovery', 'cast', 'release', 'travel', 'impact', 'impact_body', 'hit', 'caught',
         'mark', 'pulse', 'ends', 'cut', 'refused', 'open', 'parried', 'whiff']
FIELDS = ['patch', 'pitch', 'vary', 'gain', 'at', 'stop', 'most', 'layer']
LAYER_FIELDS = ['patch', 'pitch', 'gain']
PLACES = ['body', 'head', 'tip', 'palm_l', 'palm_r', 'spawn', 'feet', 'chest', 'over', 'aim', 'impact', 'hit',
          'contact', 'listener']
VERBS = ['melee_arc', 'projectile', 'area_effect', 'apply_status', 'move_self', 'guard']
# gm_core::vocab::Status's names, as the reel tool takes them (CLIENT.md 9.1, MATRIX.md 8)
STATUSES = ['slow', 'haste', 'root', 'bleed', 'burn', 'chill', 'shock', 'silence', 'stagger', 'fortify', 'weaken',
            'expose', 'regen', 'stealth', 'knockdown', 'launched', 'taunt', 'fury', 'cleanse', 'dispel']
TODAY = ['step_a', 'step_b', 'land', 'dash', 'swing', 'hit', 'stagger', 'parry', 'cast', 'launch', 'impact', 'burst',
         'hurt', 'death', 'click', 'blip', 'chime']
LOOPS = ['wind', 'murmur', 'drone']
PITCHES, MAX_VARY, MAX_MOST = (0.25, 4.0), 0.5, 32


def valid_key(k):
    return (0 < len(k) <= 48 and all(c.islower() or c.isdigit() or c in '_/' for c in k) and k.count('/') <= 1
            and not k.startswith('/') and not k.endswith('/'))


def main():
    sets = tomllib.load(open(sys.argv[1], 'rb'))['set']
    his = [p['name'] for p in tomllib.load(open(sys.argv[2], 'rb'))['patch']]
    hers = [p['name'] for p in tomllib.load(open(sys.argv[3], 'rb'))['patch']]
    problems, used = [], {}
    keys = set()

    def patch(owner, name):
        if name in LOOPS:
            problems.append(f'{owner}: patch {name} is a loop')
        elif name in TODAY:
            used.setdefault('the synthesiser\'s today', set()).add(name)
        elif name in his:
            used.setdefault('his (patches.toml): refused until P7a', set()).add(name)
        elif name in hers:
            used.setdefault('hers (../sorceress/patches.toml): refused until P7a', set()).add(name)
        else:
            problems.append(f'{owner}: patch {name} is nobody\'s')

    def num(owner, line, field, lo, hi, default, open_lo=False):
        v = line.get(field, default)
        if not isinstance(v, (int, float)) or (v <= lo if open_lo else v < lo) or v > hi:
            problems.append(f'{owner}: {field} {v} out of {lo}..{hi}')

    lines = 0
    for i, s in enumerate(sets):
        key = s.get('key')
        if key is None or not valid_key(key):
            problems.append(f'set {i + 1}: key {key!r} is not a key')
            continue
        if key in keys:
            problems.append(f'set {key}: two sets have this key')
        keys.add(key)
        if key.startswith('verb/') and key[5:] not in VERBS:
            problems.append(f'set {key}: no such verb')
        if key.startswith('status/') and key[7:] not in STATUSES:
            problems.append(f'set {key}: no such status')
        for beat, line in s.items():
            if beat == 'key':
                continue
            owner = f'set {key}, {beat}'
            lines += 1
            if beat not in BEATS:
                problems.append(f'{owner}: no such beat')
            if not isinstance(line, dict):
                problems.append(f'{owner}: a line is a table')
                continue
            for f in line:
                if f not in FIELDS:
                    problems.append(f'{owner}: no field {f}')
            if 'patch' not in line:
                problems.append(f'{owner}: no patch')
            else:
                patch(owner, line['patch'])
            p = line.get('pitch', 1.0)
            if p != 'charge':
                num(owner, line, 'pitch', *PITCHES, 1.0)
            num(owner, line, 'vary', 0.0, MAX_VARY, 0.0)
            num(owner, line, 'gain', 0.0, 1.0, 1.0, open_lo=True)
            if 'at' in line and line['at'] not in PLACES:
                problems.append(f'{owner}: at {line["at"]} is no place')
            for b in line.get('stop', []):
                if b not in BEATS:
                    problems.append(f'{owner}: stop names {b}, no beat')
            if 'most' in line and not (isinstance(line['most'], int) and 1 <= line['most'] <= MAX_MOST):
                problems.append(f'{owner}: most {line["most"]}')
            lay = line.get('layer')
            if lay is not None:
                if not isinstance(lay, dict):
                    problems.append(f'{owner}: a layer is a table')
                else:
                    for f in lay:
                        if f not in LAYER_FIELDS:
                            problems.append(f'{owner}: layer has no field {f}')
                    if 'patch' in lay:
                        patch(owner + ' (layer)', lay['patch'])
                    num(owner + ' (layer)', lay, 'pitch', *PITCHES, 1.0)
                    num(owner + ' (layer)', lay, 'gain', 0.0, 1.0, 1.0, open_lo=True)
    print(f'{len(sets)} sets, {lines} lines, against the rules of sounds.rs at 8b7e400e:')
    print('  ' + ('no problem' if not problems else '\n  '.join(problems)))
    print('\nThe patches the lines name:')
    for who, names in used.items():
        print(f'  {who}: {", ".join(sorted(names))}')
    print('\nThe verbs\' six sets are the table\'s already (8b7e400e); his sets are added beside them, each named by its row\'s `sound`.')


if __name__ == '__main__':
    main()
