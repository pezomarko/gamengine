"""Reads the game's tables (read-only) and reproduces the kit rules of gm-content worn.rs
(worn_of) and gm-core build.rs (bare_hands, kit_slots_with) for the eight bodies' starter
weapons, so that "who has it" is computed, not typed."""
import os, tomllib, math
REPO = '.'  # run from the repository's root
def load(rel):
    return tomllib.load(open(os.path.join(REPO, rel), 'rb'))
AB = load('assets/content/abilities.toml')['ability']
KEY = {a['key']: i for i, a in enumerate(AB)}
ANIMS = load('assets/content/anims.toml')
BODIES = load('assets/content/bodies.toml')['body']
BUILDS = load('assets/content/builds.toml')['build']
CREATURES = load('assets/content/creatures.toml')['creature']
ITEMS = load('assets/content/items.toml')['template']
TEMPL = {t['id']: t for t in ITEMS}
WORDS = load('assets/words/en.toml')
NAME = {k: v.get('name', k) for k, v in WORDS['ability'].items()}
HOLDS = ANIMS['holds']
PROP_HOLD = {p: h for h, ps in HOLDS.items() for p in ps}
POSTED = {'dungeon': ['cutthroat', 'shieldbearer', 'venomer', 'warden'],
          'town': ['dummy', 'smith', 'yard_master']}  # from the .map sources' gm_creature posts

def hold_of(prop):
    if prop is None or prop == '':
        return 'empty'
    return PROP_HOLD.get(prop, 'other')

def first_verb(a):
    s = a.get('step', [])
    if not s: return None
    return [k for k in s[0] if k != 'at_ms'][0]

def shoots(a):
    if 'firearm' in a: return True
    return any('projectile' in s for s in a.get('step', []))

def holds_in(mode, a):
    if mode == 'fps':
        return shoots(a) or a.get('gun_melee', False)
    return 'firearm' not in a

def pick(holders, own, aspects):
    if own in holders: return own
    for i in holders:
        if AB[i].get('aspect') and AB[i]['aspect'] in aspects: return i
    for i in holders:
        if not AB[i].get('aspect'): return i
    return None

def bare_hands(group, aspects, mode):
    gun = mode == 'fps'
    if group == 'by_mode':
        group = 'ranged' if gun else 'melee'
    if group == 'melee': hands = KEY['fists']
    elif group == 'ranged': hands = KEY['knife_hands']
    else:
        hands = next((KEY[f'{e}_blow'] for e in aspects if f'{e}_blow' in KEY), KEY['force_blow'])
    return hands, KEY['kick'], (None if gun else KEY['parry'])

def kit(body, mode, right=None, left=None, aspects=None):
    """The kit cells of a body wearing `right`/`left` templates in `mode` (action|rpg|fps)."""
    if aspects is None:
        aspects = [body['element']] if body.get('element') else []
    prim, sec, guard = bare_hands(body['group'], aspects, mode)
    out = {'bare_hands': prim}
    worn = {}
    rt = TEMPL.get(right) if right else None
    if rt and rt.get('model'):
        model = rt['model']
        def holders(slot, field):
            hs = []
            for i, a in enumerate(AB):
                if a.get('retired') or a.get('creature') or a['slot'] != slot: continue
                if field == 'prop' and a.get('prop') != model: continue
                if field != 'prop' and model not in a.get(field, []): continue
                if not holds_in(mode, a): continue
                hs.append(i)
            return hs
        prims = holders('primary', 'prop')
        worn['primary'] = pick(prims, prim, aspects)
        worn['techniques'] = prims
        worn['secondary'] = pick(holders('secondary', 'secondary_of'), sec, aspects)
        if worn['primary'] is not None:
            worn['spell'] = pick(holders('active', 'spell_of'), None, aspects)
        sig = [i for i, a in enumerate(AB) if model in a.get('essence_of', [])]
        worn['signature'] = sig[0] if sig else None
    lt = TEMPL.get(left) if left else None
    if lt:
        if mode != 'fps' and lt.get('guard'):
            worn['guard'] = KEY[lt['guard']]
        if lt.get('secondary'):
            i = KEY[lt['secondary']]
            a = AB[i]
            if holds_in(mode, a) and (not a.get('aspect') or a['aspect'] in aspects):
                worn['secondary'] = i
    out['attack'] = worn.get('primary') if worn.get('primary') is not None else prim
    out['techniques'] = [i for i in worn.get('techniques', []) if i != out['attack']]
    out['second'] = worn.get('secondary') if worn.get('secondary') is not None else sec
    out['guard'] = worn.get('guard', guard) if mode != 'fps' else None
    out['body_skill'] = KEY[body['skill']]
    out['weapon_skill'] = worn.get('spell')
    out['signature'] = worn.get('signature')
    # chain stages of the attack
    chain, cur = [], AB[out['attack']]
    while 'chain' in cur:
        nxt = KEY[cur['chain']['next']]; chain.append(nxt); cur = AB[nxt]
    out['chain'] = chain
    if mode == 'fps':
        out['knife'] = KEY['knife']
    return out

FPS_HANDS = {'brute': ('musket', None), 'veteran': ('crossbow', None), 'soldier': ('musket', 'shield'),
             'huntress': ('bow', None), 'sorceress': ('staff', None), 'elder': ('wand', 'focus'),
             'whelp': ('musket', None), 'thief': ('musket', None)}  # BODIES.md 6.9

if __name__ == '__main__':
    for b in BODIES:
        st = b['start']
        k = kit(b, 'action', st.get('weapon'), st.get('off'))
        f = kit(b, 'fps', *FPS_HANDS[b['key']])
        fmt = lambda v: (AB[v]['key'] if isinstance(v, int) else ('-' if v is None else ','.join(AB[x]['key'] for x in v)))
        print(f"{b['key']:9s} {st} el={b.get('element')} | " + ' '.join(f'{c}={fmt(k.get(c))}' for c in ['attack','chain','techniques','second','guard','body_skill','weapon_skill','signature','bare_hands']))
        print(f"{'':9s} FPS {FPS_HANDS[b['key']]} | " + ' '.join(f'{c}={fmt(f.get(c))}' for c in ['attack','techniques','second','body_skill','weapon_skill','signature','knife']))
