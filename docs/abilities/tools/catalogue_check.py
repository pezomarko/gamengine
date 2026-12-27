"""Check the catalogue's TOML rows against a mirror of gm-content's loader (lib.rs 250-700,
deny_unknown_fields), VOCABULARY.md 11 / vocab.rs validate_verb, ContentPack::validate's rules,
and the words rules (WORDS.md 2.13, lint.toml). Then append the rows to the team's kit model
(gamedata.py) and report what changes in the starter kits and in the weapon x element cells.
Read-only: nothing is written. Usage: python3 -I check_rows.py CATALOGUE.md"""
import sys, re, tomllib, copy
sys.path.insert(0, 'docs/abilities/tools')
import gamedata as G

ERR = []
def err(key, msg):
    ERR.append(f'{key}: {msg}')

SCHEMA = {
    'ability': ({'key', 'name', 'slot'}, {'key', 'name', 'slot', 'aspect', 'icon', 'prop', 'sound', 'secondary_of', 'spell_of', 'essence_of', 'squad', 'creature', 'gun_melee', 'cooldown_ms', 'cooldown_group', 'stamina', 'focus', 'stamina_share', 'focus_share', 'retired', 'move_scale', 'interrupt', 'chain', 'firearm', 'heavy', 'ammo', 'range', 'step'}),
    'step': (set(), {'at_ms', 'melee_arc', 'projectile', 'area_effect', 'apply_status', 'move_self', 'guard'}),
    'damage': ({'amount', 'type'}, {'amount', 'type', 'bypass', 'knockback', 'stagger'}),
    'melee': ({'reach', 'arc', 'windup_ms', 'active_ms', 'recovery_ms', 'damage'}, {'reach', 'arc', 'half_height', 'windup_ms', 'active_ms', 'recovery_ms', 'damage', 'max_targets', 'cleave_falloff', 'parryable', 'hit_stop_ms', 'assist'}),
    'projectile': ({'speed', 'radius', 'lifetime_ms', 'damage', 'spawn'}, {'speed', 'gravity', 'radius', 'lifetime_ms', 'damage', 'pierce', 'bounce', 'drag', 'spawn', 'inherit_velocity', 'spread', 'count', 'on_hit', 'on_expire'}),
    'trigger': (set(), {'status', 'area'}),
    'area': ({'shape', 'origin'}, {'shape', 'origin', 'delay_ms', 'duration_ms', 'interval_ms', 'damage', 'effects', 'falloff', 'max_targets', 'requires_los', 'exclude_actor'}),
    'status': ({'status', 'duration_ms', 'target'}, {'status', 'duration_ms', 'magnitude', 'max_stacks', 'stacking', 'target', 'dispellable'}),
    'move': (set(), {'dash', 'leap', 'charge', 'blink', 'cancelable', 'keep_friction', 'iframes_ms', 'cancel'}),
}
STATUSES = {'slow', 'haste', 'root', 'bleed', 'burn', 'chill', 'shock', 'silence', 'stagger', 'fortify', 'weaken', 'expose', 'regen', 'stealth', 'knockdown', 'launched', 'taunt', 'fury', 'cleanse', 'dispel'}
ELEMENTS = {'fire', 'water', 'grass', 'electric', 'ground', 'air'}
KINDS = {'slash', 'pierce', 'blunt'} | ELEMENTS
TICK_MS = 1000 / 64

def fields(key, what, d):
    req, allowed = SCHEMA[what]
    if not isinstance(d, dict):
        err(key, f'{what} is not a table'); return False
    for k in d:
        if k not in allowed: err(key, f'unknown field {k!r} in {what}')
    for k in req:
        if k not in d: err(key, f'missing {k!r} in {what}')
    return True

def damage(key, d, types):
    if fields(key, 'damage', d):
        if d.get('type') not in KINDS: err(key, f'unknown damage type {d.get("type")!r}')
        for b in d.get('bypass', []):
            if b not in ('armor', 'armour', 'magic_shield', 'evasion'): err(key, f'unknown bypass {b}')
        if not (0 <= d.get('amount', 0) <= 65535): err(key, 'amount out of u16')
        if not (0 <= d.get('stagger', 0) <= 255): err(key, 'stagger out of u8')
        types.append(d.get('type'))

def origin(key, o, for_projectile):
    if isinstance(o, str):
        if o not in ('self_feet', 'self_eyes', 'impact'): err(key, f'unknown origin {o!r}')
        if for_projectile and o == 'impact': err(key, 'a projectile spawns at the actor')
        return o
    if isinstance(o, dict) and len(o) == 1:
        (k, v), = o.items()
        if k in ('weapon', 'point'):
            if not (isinstance(v, list) and len(v) == 3): err(key, f'{k} needs three numbers')
            return k
        if k == 'aim':
            if for_projectile: err(key, 'a projectile spawns at the actor, not at an aim')
            if not (1 <= v <= 1024): err(key, 'aim range out of 1..=1024')
            return k
    err(key, f'bad origin {o!r}')

def status(key, s, where):
    if not fields(key, 'status', s): return
    if s['status'] not in STATUSES: err(key, f'unknown status {s["status"]!r}')
    instant = s['status'] in ('cleanse', 'dispel')
    if s['duration_ms'] < 1 and not instant: err(key, f'{s["status"]}: duration must be >= 1 tick')
    if s.get('max_stacks', 1) < 1: err(key, 'max_stacks must be >= 1')
    if s.get('stacking', 'refresh') not in ('refresh', 'extend', 'independent'): err(key, 'unknown stacking')
    t = s['target']
    if t not in ('actor', 'hit', 'area', 'allies'): err(key, f'unknown target {t!r}')
    if t == 'area' and where != 'area': err(key, 'target "area" only inside an area (VOCABULARY.md 5.4)')
    if s['duration_ms'] > 10000 * 3: err(key, 'status longer than 30 s (no row does)')

def area(key, a, types):
    if not fields(key, 'area', a): return
    sh = a['shape']
    if not (isinstance(sh, dict) and len(sh) == 1): err(key, 'a shape is exactly one of sphere, cylinder, cone, box'); return
    (kind, v), = sh.items()
    radius = {'sphere': lambda v: v['radius'], 'cylinder': lambda v: v['radius'], 'cone': lambda v: v['length'], 'box': lambda v: max(v['half_extents'])}[kind](v)
    if not (0 <= radius <= 512): err(key, 'area radius out of 0..=512')
    origin(key, a['origin'], False)
    if a.get('duration_ms', 0) > 0 and a.get('interval_ms', 0) == 0: err(key, 'persistent area needs an interval')
    if a.get('delay_ms', 0) > 10000 or a.get('duration_ms', 0) > 10000: err(key, 'area delay or duration past 10 s')
    if 'damage' in a: damage(key, a['damage'], types)
    if not ('damage' in a and a['damage'].get('amount', 0) > 0) and not a.get('effects'): err(key, 'area effect does nothing')
    if a.get('falloff', 'none') not in ('none', 'linear', 'inverse_square'): err(key, 'unknown falloff')
    for s in a.get('effects', []): status(key, s, 'area')

def flight(p):
    secs = p['lifetime_ms'] / 1000
    d = p.get('drag', 0)
    return p['speed'] * (1 - pow(2.718281828, -d * secs)) / d if d > 0 else p['speed'] * secs

def check(a):
    key = a.get('key', '?')
    fields(key, 'ability', a)
    if a.get('slot') not in ('primary', 'secondary', 'guard', 'active', 'extra'): err(key, 'unknown slot')
    if a.get('aspect') is not None and a['aspect'] not in ELEMENTS: err(key, 'unknown element')
    if a.get('interrupt', 'never') not in ('never', 'on_damage', 'on_stagger'): err(key, 'unknown interrupt')
    if not (0 <= a.get('move_scale', 1) <= 1): err(key, 'move_scale outside 0..=1')
    if a.get('stamina_share', 0) > 1000 or a.get('focus_share', 0) > 1000: err(key, 'share past 1000')
    steps = a.get('step', [])
    if not steps: err(key, 'ability has no steps')
    types, flights, guard_steps = [], [], 0
    for s in steps:
        if not fields(key, 'step', s): continue
        verbs = [k for k in s if k != 'at_ms']
        if len(verbs) != 1: err(key, 'a step is exactly one verb'); continue
        if s.get('at_ms', 0) > 10000: err(key, 'step past the script limit')
        v = verbs[0]; d = s[v]
        if v == 'melee_arc' and fields(key, 'melee', d):
            if not (0 <= d['reach'] <= 160): err(key, 'melee reach out of range')
            if not (0 <= d['arc'] <= 360): err(key, 'melee arc out of range')
            if d['active_ms'] <= 0: err(key, 'melee arc needs an active window')
            if d.get('max_targets', 1) < 1: err(key, 'max_targets >= 1')
            if not (0 <= d.get('assist', 0) <= 90): err(key, 'assist outside 0..=90')
            damage(key, d['damage'], types)
        elif v == 'projectile' and fields(key, 'projectile', d):
            if not (1 <= d['speed'] <= 20000): err(key, 'projectile speed out of range')
            if not (0 < d['lifetime_ms'] <= 20000): err(key, 'projectile lifetime out of range')
            if d.get('count', 1) < 1: err(key, 'count >= 1')
            if d['radius'] < 0: err(key, 'radius negative')
            if not (0 <= d.get('pierce', 0) <= 255): err(key, 'pierce out of u8')
            origin(key, d['spawn'], True)
            damage(key, d['damage'], types)
            for t in d.get('on_hit', []) + d.get('on_expire', []):
                if not fields(key, 'trigger', t): continue
                if len(t) != 1: err(key, 'a trigger is exactly one of status, area'); continue
                if 'status' in t: status(key, t['status'], 'hit')
                else: area(key, t['area'], types)
            flights.append(flight(d))
        elif v == 'area_effect':
            area(key, d, types)
        elif v == 'apply_status':
            status(key, d, 'step')
        elif v == 'move_self':
            fields(key, 'move', d)
        elif v == 'guard':
            guard_steps += 1
    if (a.get('slot') == 'guard') != (len(steps) == 1 and guard_steps == 1): err(key, 'guard slot rule')
    for t in types:
        if t in ELEMENTS and a.get('aspect') is None: err(key, f'{t} packet in an ability without an aspect')
        if t in ELEMENTS and a.get('aspect') not in (None, t): err(key, f'{t} packet in a {a["aspect"]} ability')
    if 'range' in a:
        if not (0 <= a['range'] <= 4096): err(key, 'range outside 0..=4096')
        if flights and a['range'] > min(flights): err(key, f'range {a["range"]} past the bolt flight {min(flights):.0f}')

def words_check(rows_by_key, words):
    lint = tomllib.load(open('assets/words/lint.toml', 'rb'))
    banned = {w.lower() for lst in lint['banned'].values() for w in lst}
    existing_names = {v.get('name', '').lower(): k for k, v in G.WORDS['ability'].items()}
    status_names = {v.get('name', '').lower() for v in G.WORDS.get('status', {}).values()}
    seen = {}
    for key, w in words.items():
        name, line = w.get('name', ''), w.get('line', '')
        if key not in rows_by_key: err(key, 'words for a row the catalogue does not have')
        elif rows_by_key[key].get('name') != name: err(key, f'row name {rows_by_key[key].get("name")!r} differs from the words {name!r}')
        if len(name) > 16: err(key, f'name {name!r} longer than 16')
        if len(name.split()) > 3: err(key, 'name of more than three words')
        if any(not wd[0].isupper() for wd in name.split() if wd not in ('of', 'the', 'and')): err(key, f'name {name!r} not Title Case')
        if name.lower() in existing_names: err(key, f'name {name!r} is already {existing_names[name.lower()]!r}')
        if name.lower() in status_names: err(key, f'name {name!r} is a status name')
        if name.lower() in seen: err(key, f'name {name!r} twice (with {seen[name.lower()]})')
        seen[name.lower()] = key
        if key in name or '_' in name: err(key, 'name contains its key or an underscore')
        if len(line) > 90: err(key, f'line {len(line)} chars, past 90')
        if not line[:1].isupper(): err(key, 'line does not start upper case')
        allowed = set(chr(c) for c in range(32, 127)) | set('×·…→−')
        if set(line + name) - allowed: err(key, f'characters outside the charset: {set(line + name) - allowed}')
        for text in (name, line):
            for wd in re.findall(r"[A-Za-z][A-Za-z.]*", text):
                if wd.lower().strip('.') in banned: err(key, f'banned word {wd!r}')
            if re.search(r'\d', text): err(key, f'a number in {text!r} (the line states none)')
    for key in rows_by_key:
        if key not in words: err(key, 'no words row')

def blocks(path):
    text = open(path, encoding='utf-8').read()
    return re.findall(r'```toml\n(.*?)```', text, flags=re.S)

def main(path):
    rows, words = [], {}
    for b in blocks(path):
        t = tomllib.loads(b)
        ab = t.get('ability')
        if isinstance(ab, list): rows.extend(ab)
        elif isinstance(ab, dict): words.update(ab)
    existing = {a['key'] for a in G.AB}
    keys = [r.get('key') for r in rows]
    for k in keys:
        if k in existing: err(k, 'key already in abilities.toml')
        if keys.count(k) > 1: err(k, 'key twice in the catalogue')
    for r in rows: check(r)
    words_check({r['key']: r for r in rows}, words)
    print(f'{len(rows)} rows, {len(words)} words rows checked')
    print('\n'.join(ERR) if ERR else 'no problem found by the mirror')
    return rows

def kits_after(rows):
    """Starter kits and weapon x element cells before and after appending the rows."""
    FPS = G.FPS_HANDS
    nm = lambda i: '-' if i is None else (G.NAME.get(G.AB[i]['key']) or G.AB[i]['name'])
    def snapshot():
        out = {}
        for b in G.BODIES:
            st = b['start']
            for style, (r, l) in (('action', (st.get('weapon'), st.get('off'))), ('fps', FPS[b['key']])):
                k = G.kit(b, style, r, l)
                for cell in ('attack', 'second', 'weapon_skill', 'signature'):
                    v = k.get(cell)
                    if cell == 'signature' and k.get('attack') is None: v = None
                    out[(b['name'], style, cell)] = nm(v)
        soldier = next(b for b in G.BODIES if b['key'] == 'soldier')
        for w in ['sword', 'katana', 'axe', 'greataxe', 'claymore', 'greatsword', 'scythe', 'hammer', 'warhammer', 'mace', 'dagger', 'spear', 'bow', 'crossbow', 'staff', 'wand', 'musket']:
            for e in ['', 'fire', 'water', 'grass', 'electric', 'ground', 'air']:
                for style in ('action', 'fps'):
                    k = G.kit(soldier, style, w, None, aspects=[e] if e else [])
                    if style == 'fps' and k.get('attack') in (G.KEY.get('knife_hands'), G.KEY.get('fists'), None) and w != 'musket':
                        continue  # a weapon the style does not hold: refused by the hub
                    for cell in ('second', 'weapon_skill', 'signature'):
                        out[(w, e or 'none', style, cell)] = nm(k.get(cell))
        return out
    before = snapshot()
    for r in rows:
        G.AB.append(r); G.KEY[r['key']] = len(G.AB) - 1
        G.NAME[r['key']] = r['name']
    after = snapshot()
    changed = [(k, before[k], after[k]) for k in before if before[k] != after[k]]
    bodies = [c for c in changed if len(c[0]) == 3]
    cells = [c for c in changed if len(c[0]) == 4]
    print(f'\nstarter cells changed: {len(bodies)}')
    for (who, style, cell), b, a in sorted(bodies):
        print(f'  {who:9s} {style:6s} {cell:12s} {b} -> {a}')
    bad = [c for c in changed if c[1] not in ('Kick', '-')]
    print(f'\nweapon x element cells changed: {len(cells)}; of them, cells that were neither the Kick nor empty: {len(bad)}')
    for (k, b, a) in bad:
        print('  NOT A HOLE:', k, b, '->', a)
    by_row = {}
    for (k, b, a) in cells:
        by_row.setdefault(a, []).append(k)
    for a, ks in sorted(by_row.items()):
        print(f'  {a}: ' + '; '.join(f'{w}/{e}/{s}/{c}' for w, e, s, c in ks))
    never = [r['name'] for r in rows if not any(a == r['name'] for (_, _, a) in changed)]
    print('\nrows that fill no cell today (need P1/P2 or a later step):', never)

if __name__ == '__main__':
    rows = main(sys.argv[1])
    only = sys.argv[2].split(',') if len(sys.argv) > 2 else None
    kits_after([r for r in rows if only is None or r['key'] in only])
