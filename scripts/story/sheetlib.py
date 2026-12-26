"""Build sheets for the lands after the Queen's Vale: one generator, one module of data a land.
python3 sheet.py QH   (writes SLICE-QUARRY-HILLS.md; exits 1 on any error unless --force)"""
import sys, re, tomllib, collections, importlib
import slice_data as QV
from slice_check import EXIST_AB, EXIST_CR, MATS, EN, EN_FLAT, ELEM, MODELS, chk_ability, chk_creature, lint_words, chk_damage, chk_status
import wordlint as W
from qparse import load as qload
from graph_data import parse_needs, LAND_OVERRIDE, LANDNAME
import bparse, ablib

D = bparse.D
B = bparse.bestiary(); BOS = {b['name']: b for b in bparse.bosses()}; PPL = bparse.people()
QS = qload(); Q = {q['id']: q for q in QS}; QTEXT = open(D + 'QUESTS.md', encoding='utf-8').read()
N, T = parse_needs()
ORDER = ['QV', 'QH', 'SM', 'MI', 'PB', 'US', 'PO', 'FC', 'PM']
import os as _os
for _c in ['GV', 'YR', 'QR']:
    if _os.path.exists(_os.path.join(_os.path.dirname(_os.path.abspath(__file__)), 'land_%s.py' % _c.lower())): ORDER.append(_c)
FILES = {'QV': 'SLICE-QUEENS-VALE.md', 'QH': 'SLICE-QUARRY-HILLS.md', 'SM': 'SLICE-SALTMARSH.md', 'MI': 'SLICE-MIRINE.md',
         'PB': 'SLICE-PERUNS-BROW.md', 'US': 'SLICE-UNSWORN-SHORE.md', 'PO': 'SLICE-PONOR.md', 'FC': 'SLICE-FIVE-CHURCHES.md', 'PM': 'SLICE-POMER.md',
         'GV': 'SLICE-GVOZD.md', 'YR': 'SLICE-THE-YEAR.md', 'QR': 'SLICE-QUEENS-VALE-REST.md'}
QLIM = {'quest.*.name': 34, 'quest.*.do': 64, 'quest.*.said': 90, 'quest.*.said_done': 90}
QV_RULES = ['The quest table', 'A deed on the books', 'People who talk', 'A reading', '`rises`', 'A choice kept', 'A thing carried',
            'Night, or a step', '`call`', 'A way that opens on a clear', 'Lamps', '`raise`', 'Enemies that yield',
            'One who does not strike first', 'Fire that bursts a cloud', 'One that follows a light', 'A louse that holds on', 'One ability taken']
ALWAYS = ['The quest table', 'A deed on the books', 'People who talk']

# ---------------------------------------------------------------- checks beyond slice_check
PROJ_F = set("speed gravity radius lifetime_ms damage pierce bounce drag spawn inherit_velocity spread count on_hit on_expire".split())
MOVE_F = set("dash leap charge blink cancelable keep_friction iframes_ms cancel".split())
MOVE_IN = {'dash': {'speed', 'duration_ms'}, 'leap': {'forward', 'up'}, 'charge': {'speed', 'duration_ms', 'stop_on_hit'}, 'blink': {'distance'}}
AREA_F = set("shape origin delay_ms duration_ms interval_ms damage effects falloff max_targets requires_los exclude_actor".split())

def chk_trigger_area(ar, asp, err):
    for k in ar:
        if k not in AREA_F: err('area field ' + k)
    sh = ar['shape']; r = None
    if 'cylinder' in sh: r = sh['cylinder']['radius']
    if 'sphere' in sh: r = sh['sphere']['radius']
    if 'cone' in sh: r = sh['cone']['length']
    if r is None or not 0 <= r <= 512: err('area radius')
    if 'damage' in ar: chk_damage(ar['damage'], asp, err)
    for s in ar.get('effects', []): chk_status(s, err, True)

def chk_ability2(a, known, errs):
    def err(m): errs.append('ability %s: %s' % (a.get('key'), m))
    asp = a.get('aspect')
    for st in a.get('step', []):
        if 'projectile' in st:
            p = st['projectile']
            for k in p:
                if k not in PROJ_F: err('projectile field ' + k)
            for k in ('speed', 'radius', 'lifetime_ms', 'damage', 'spawn'):
                if k not in p: err('projectile lacks ' + k)
            if 'damage' in p: chk_damage(p['damage'], asp, err)
            for trig in p.get('on_hit', []) + p.get('on_expire', []):
                if set(trig) - {'status', 'area'} or len(trig) != 1: err('a trigger is one status or one area')
                if 'status' in trig: chk_status(trig['status'], err, False)
                if 'area' in trig: chk_trigger_area(trig['area'], asp, err)
        if 'move_self' in st:
            m = st['move_self']
            for k in m:
                if k not in MOVE_F: err('move field ' + k)
            kinds = [k for k in m if k in MOVE_IN]
            if len(kinds) != 1: err('a move is one of dash, leap, charge, blink')
            for k in kinds:
                if set(m[k]) - MOVE_IN[k]: err('%s fields %s' % (k, set(m[k]) - MOVE_IN[k]))
    chk_ability(a, known, errs)
    if len(a.get('name', '')) > 16: err('name over 16')

# ---------------------------------------------------------------- the registry of earlier sheets
class Reg:
    def __init__(s):
        s.ab = {}; s.abland = {}; s.abname = {}
        s.cr = {}; s.crname = {}
        s.people = {}; s.pname = {}; s.pwhere = {}
        s.places = {}; s.plname = {}
        s.mats = {}; s.quests = {}; s.rules = {}
        for a in tomllib.loads(QV.ABILITIES)['ability'] + tomllib.loads(QV.ABILITIES_OPTIONAL)['ability']:
            s.ab[a['key']] = a; s.abland[a['key']] = 'QV'
        s.ab['raise_dead'] = dict(key='raise_dead', slot='active', noload=True); s.abland['raise_dead'] = 'QV'
        for k, n, _ in QV.ABILITY_WORDS + QV.ABILITY_WORDS_OPTIONAL: s.abname[n] = k
        for c in tomllib.loads(QV.CREATURES)['creature'] + tomllib.loads(QV.CREATURES_OPTIONAL)['creature']:
            s.cr[c['key']] = 'QV'; s.crname[c['name']] = c['key']
        for p in QV.PEOPLE: s.people[p[0]] = 'QV'; s.pname[p[0]] = p[1]; s.pwhere[p[0]] = p[6]
        for p in QV.PLACES: s.places[p[0]] = 'QV'; s.plname[p[0]] = p[1]
        s.mats['core/giantbone'] = 'QV'
        for q in QV.QUESTS: s.quests[q[0]] = 'QV'
        for r in QV_RULES: s.rules[r] = 'QV'
    def known_ab(s):
        k = dict(EXIST_AB); k.update(s.ab); return k

def said(qid):
    m = re.search(r'^### ' + re.escape(qid) + r' .*?^- \*\*Said\.\*\* "([^"]*)" · "([^"]*)"', QTEXT, re.S | re.M)
    if not m: raise SystemExit('no Said for ' + qid)
    return m.group(1), m.group(2)

# ---------------------------------------------------------------- creature rows
STAND = {'striker': 'yard_master', 'infiltrator': 'cutthroat', 'caster': 'venomer', 'colossus': 'ironclad'}
ATTR = {'striker': dict(str=12, agi=12, con=10, int=6, spr=6), 'infiltrator': dict(str=8, agi=16, con=7, int=8, spr=6),
        'caster': dict(str=6, agi=8, con=8, int=16, spr=12), 'colossus': dict(str=16, agi=6, con=16, int=4, spr=6)}
LEAD = {'striker': ('str', 'agi'), 'infiltrator': ('agi', 'int'), 'caster': ('int', 'spr'), 'colossus': ('str', 'con')}
SIGHT = {'striker': (500, 800), 'infiltrator': (700, 500), 'caster': (800, 600), 'colossus': (500, 700)}
MIGHT = {'I': 1.0, 'II': 1.0, 'III': 1.0, 'IV': 1.3, 'V': 2.0, 'VI': 2.2, 'VII': 2.5}
RANKN = {'I': 0, 'II': 1, 'III': 2, 'IV': 3, 'V': 4, 'VI': 5, 'VII': 6, None: 0}
UNARMED = ('fists', 'bite', 'claw', 'knife_hands', 'force_blow') + tuple(e + '_blow' for e in ELEM)
BODYWORDS = ['re-dress', 'four legs', 'wings', 'serpent', 'big body', 'small body', 'shapeless', 'many legs', 'rider']
SUBST = {'core/giantbone': 'core/dragonbone', 'gem/pearl': 'gem/opal'}

def body_of(b):
    low = b['new'].lower()
    return [w for w in BODYWORDS if w in low]

def auto_slots(fkeys, elems, known):
    prim, sec, act, guard, unknown = [], [], [], [], []
    for k in fkeys:
        if k == 'rise_again': continue
        if k == 'dragon_breath': k = ablib.breath_for(elems) or k
        d = known.get(k)
        if d is None: unknown.append(k); continue
        {'primary': prim, 'secondary': sec, 'active': act, 'guard': guard}.get(d['slot'], unknown).append(k)
    notes = []
    if prim: primary = prim[0]
    else:
        primary = (elems[0] + '_blow') if elems and elems[0] in ELEM else 'fists'
        notes.append('BESTIARY.md names no weapon blow: `%s` is the nearest' % primary)
    if len(prim) > 1: secondary = prim[1]
    elif sec: secondary = sec.pop(0)
    else:
        secondary = {'bite': 'claw', 'claw': 'bite', 'kick': 'fists'}.get(primary, 'kick')
        notes.append('`%s` added as the second blow the table wants' % secondary)
    if len(guard) > 1: notes.append('a row has one guard: `%s` is kept, `%s` is not' % (guard[0], '`, `'.join(guard[1:])))
    actives = sec + act
    dropped = prim[2:] + actives[4:]
    actives = actives[:4]
    return primary, secondary, (guard[0] if guard else None), actives, dropped, unknown, notes

def mkrow(key, spec, known, errs, proposed_mats):
    """One creature row as TOML text, and its words tuple."""
    src = spec.get('src', key)
    if 'free' in spec:
        b = dict(name=None, rank='I', frame='striker', elems=[], fkeys=[], health=None, might=None, new='Re-dress', unique=False, line='', tip='')
        b.update(spec['free'])
    elif src not in B: errs.append('creature %s: no BESTIARY entry %s' % (key, src)); return None, None, None
    else: b = B[src]
    frame = spec.get('frame', b['frame'])
    if frame is None: errs.append('creature %s: no body in BESTIARY.md; give frame' % key); frame = 'striker'
    aspects = spec.get('aspects', [e for e in b['elems'] if e in ELEM])
    p, s2, g, act, dropped, unknown, notes = auto_slots(spec.get('fights', b['fkeys']), aspects, known)
    for u in unknown: errs.append('creature %s: Fights names %s, which is no ability' % (key, u))
    primary = spec.get('primary', p); secondary = spec.get('secondary', s2); guard = spec.get('guard', g); actives = spec.get('actives', act)
    if 'primary' in spec or 'secondary' in spec or 'actives' in spec: dropped = [d for d in dropped if d not in actives + [primary, secondary]]
    rank = spec.get('rank', b['rank'])
    boss = spec.get('boss')
    name = spec.get('name', b['name'])
    health = spec.get('health', b['health'])
    if health is None: errs.append('creature %s: no health' % key); health = 100
    might = spec.get('might', b['might'] if b['might'] else MIGHT[rank])
    bodies = body_of(b) if 'body' not in spec else spec['body']
    if 'body' in spec and 'model' not in spec and not all(x in ('re-dress', 'big body', 'small body') for x in bodies): pass
    lines = ['[[creature]]', 'key = "%s"' % key, 'name = "%s"' % name]
    human = all(x in ('re-dress', 'big body', 'small body') for x in bodies)
    model = spec.get('model', (('warden' if (frame == 'colossus' and 'big body' in bodies) else STAND[frame]) if human else None))
    if model:
        lines.append('model = "%s"%s' % (model, '            # a stand-in until it has a look of its own' if 'model' not in spec else ''))
        if primary in UNARMED: lines.append('holds = ""')
    scale = spec.get('scale', 0.6 if 'small body' in bodies else (2.0 if 'big body' in bodies else None))
    if scale: lines.append('scale = %s' % scale)
    fl = 'frame = "%s"' % frame
    if not model: fl += '              # no model: %s' % (spec.get('nomodel') or (', '.join(x for x in bodies if x != 're-dress') or 'a new body') + ', a new rig (section 11)')
    lines.append(fl)
    lines.append('aspects = [%s]' % ', '.join('"%s"' % e for e in aspects))
    at = dict(ATTR[frame]); r = RANKN[rank]
    for k in LEAD[frame]: at[k] = min(20, at[k] + r)
    at.update(spec.get('attrs', {}))
    lines.append('attributes = { str = %d, agi = %d, con = %d, int = %d, spr = %d }' % (at['str'], at['agi'], at['con'], at['int'], at['spr']))
    lines.append('health = %d' % health)
    lines.append('might = %s' % might)
    if boss: lines.append('stagger_threshold = %d' % spec.get('stagger', 400 if rank != 'VII' else 600))
    lines.append('primary = "%s"' % primary); lines.append('secondary = "%s"' % secondary)
    if guard: lines.append('guard = "%s"' % guard)
    if actives: lines.append('actives = [%s]' % ', '.join('"%s"' % a for a in actives))
    si, le = spec.get('sight', (900 if boss else SIGHT[frame][0])), spec.get('leash', (1100 if boss else SIGHT[frame][1]))
    lines.append('sight = %d' % si); lines.append('leash = %d' % le)
    if spec.get('still'): lines.append('still = true')
    if boss: lines.append('boss = true')
    lines.append('respawn_s = %d' % spec.get('respawn', 3600 if boss else 600))
    if 'rise_again' in b['fkeys'] or spec.get('rises'):
        lines.append('# rises = %s' % spec.get('rises', '{ after_s = 8 }             # unless its answer is met: BESTIARY.md, and section 10'))
    for d in dropped: lines.append('# also in BESTIARY.md: "%s", which has no slot left on this row' % d)
    for c in spec.get('comments', []): lines.append('# ' + c)
    if boss and spec.get('loot', True):
        bo = BOS.get(boss) if isinstance(boss, str) else None
        loot = spec.get('loot') if isinstance(spec.get('loot'), dict) else None
        if loot is None and bo and bo['components']:
            loot = dict(components=bo['components'], standard=bo['standard'], top=bo['top'], coin=bo['coin'])
        if loot:
            def sub(lst):
                out = []; note = []
                for m in lst:
                    if m in MATS: out.append(m)
                    elif m in SUBST: out.append(SUBST[m]); note.append('%s once its row is in' % m)
                    else: errs.append('creature %s: drops %s, which nothing defines' % (key, m)); out.append(m)
                return out, note
            st, n1 = sub(loot['standard']); tp, n2 = sub(loot['top'])
            for m in loot['standard'] + loot['top']:
                if m not in MATS and m not in proposed_mats: errs.append('creature %s: %s is on no sheet yet' % (key, m))
            lines.append('[creature.loot]'); lines.append('components = %d' % loot['components'])
            lines.append('standard = [%s]%s' % (', '.join('"%s"' % m for m in st), ('   # ' + '; '.join(n1)) if n1 else ''))
            lines.append('top = [%s]%s' % (', '.join('"%s"' % m for m in tp), ('   # ' + '; '.join(n2)) if n2 else ''))
            lines.append('coin = %d' % loot['coin'])
    txt = '\n'.join(lines)
    if spec.get('head'): txt = '\n'.join('# ' + h for h in spec['head']) + '\n' + txt
    if 'a' in spec: a = spec['a']
    elif name.startswith('The '): a = 'the ' + name[4:]
    elif boss or b['unique']: a = name
    else: a = ('an ' if name[0] in 'AEIOU' else 'a ') + name.lower()
    words = (key, name, a, spec.get('line', b['line']), spec.get('tip', b['tip']))
    return txt, words, notes

def person_row(i, key, name, opt):
    stand = ['keeper', 'outfitter', 'quartermaster', 'armourer', 'weaponsmith', 'smith']
    row = ['[[creature]]', 'key = "%s"' % key, 'name = "%s"' % name]
    if opt.get('nomodel'):
        if opt.get('scale'): row.append('scale = %s' % opt['scale'])
        row.append('holds = ""'); row.append('frame = "striker"              # no model: %s (section 11)' % opt['nomodel'])
    else:
        row.append('model = "%s"' % stand[i % len(stand)])
        if opt.get('scale'): row.append('scale = %s' % opt['scale'])
        row.append('holds = ""'); row.append('frame = "striker"')
    row += ['aspects = []', 'attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }', 'health = 100', 'primary = "fists"', 'secondary = "kick"',
            'sight = 0', 'leash = 0', 'still = true', 'npc = true', 'role = "%s"' % key]
    return '\n'.join(row)

import textwrap
def para(t):
    return '\n\n'.join(textwrap.fill(' '.join(x.split()), 94, break_long_words=False, break_on_hyphens=False) for x in t.strip().split('\n\n'))
def code(t): return '```toml\n' + t.strip('\n') + '\n```\n'
def words_block(rows, fam, fields):
    out = []
    for r in rows:
        key = r[0]
        out.append('[%s.%s]' % (fam, key) if '/' not in key else '[%s."%s"]' % (fam, key))
        for f, v in zip(fields, r[1:]): out.append('%s = "%s"' % (f, v))
        out.append('')
    return code('\n'.join(out))
def qk(qid): return qid.lower().replace('-', '_')
def land_of(qid): return LAND_OVERRIDE.get(qid, qid.split('-')[0])

# ---------------------------------------------------------------- one land
def build(code_, reg, write=True, force=False):
    L = importlib.import_module('land_' + code_.lower())
    errs = []; warns = []
    known = reg.known_ab()
    for k, v in ablib.AB.items():
        if k not in known: known[k] = tomllib.loads(v['toml'])['ability'][0]
    extra_ab = getattr(L, 'ABILITIES', {})          # key -> dict(toml, name, line, loads, leaves)
    for k, v in extra_ab.items():
        if k in known: errs.append('ability key taken: ' + k)
        if v.get('loads', True): known[k] = tomllib.loads(v['toml'])['ability'][0]
        else: known[k] = dict(key=k, slot='active', noload=True)
    # ---- posts and which kinds are here
    posts = 0; percre = collections.Counter(); used = []
    for place, enc, what, when, why in L.POSTS:
        for part in what.split(', '):
            key, n = part.rsplit(' ', 1)
            posts += int(n); percre[key] += int(n)
            if key not in used: used.append(key)
    for k in getattr(L, 'UNPOSTED', []):
        if k not in used: used.append(k)
    built = [k for k in used if k in EXIST_CR]
    old = [k for k in used if k in reg.cr]
    new = [k for k in used if k not in EXIST_CR and k not in reg.cr]
    proposed_mats = set(reg.mats) | {m[0] for m in getattr(L, 'MATERIAL_WORDS', [])}
    rows = []; cwords = []; rownotes = []
    for k in new:
        spec = L.CR.get(k, {})
        txt, words, notes = mkrow(k, spec, known, errs, proposed_mats)
        if txt is None: continue
        try: c = tomllib.loads(txt)['creature'][0]
        except Exception as e: errs.append('creature %s: TOML %s' % (k, e)); continue
        chk_creature(c, {kk: vv for kk, vv in known.items() if not vv.get('noload')}, errs, MATS)
        rows.append((k, txt)); cwords.append(words)
        for n_ in notes: rownotes.append('`%s`: %s' % (k, n_))
        if words[1] in reg.crname or words[1] in {v['name'] for v in EN['creature'].values()}: errs.append('creature name taken: ' + words[1])
        if not words[3] or not words[4]: errs.append('creature %s: no line or tip' % k)
    names = [w[1] for w in cwords]
    for n_ in set(names):
        if names.count(n_) > 1: errs.append('creature name twice on the sheet: ' + n_)
    for k in L.CR:
        if k not in new: warns.append('CR has %s, which is not a new kind here' % k)
    # ---- abilities first used here
    usedab = []
    for k, txt in rows:
        c = tomllib.loads(txt)['creature'][0]
        for a in [c['primary'], c['secondary']] + c.get('actives', []) + ([c['guard']] if c.get('guard') else []):
            if a not in usedab: usedab.append(a)
    for k in getattr(L, 'ALSO_ABILITIES', []):
        if k not in usedab: usedab.append(k)
    newab = [k for k in usedab if k not in EXIST_AB and k not in reg.ab] + [k for k in extra_ab if k not in usedab]
    oldab = [k for k in usedab if k in reg.ab]
    abrows = []
    for k in newab:
        v = extra_ab.get(k) or ablib.AB.get(k)
        if v is None: errs.append('ability %s has no row anywhere' % k); continue
        abrows.append((k, v))
        if v.get('loads', True):
            a = tomllib.loads(v['toml'])['ability'][0]
            chk_ability2(a, known, errs)
            if a['key'] != k: errs.append('ability row key differs: ' + k)
            if a['name'] != v['name']: errs.append('ability name differs in row and words: ' + k)
        if v['name'] in reg.abname or v['name'] in {x['name'] for x in EN['ability'].values()}: errs.append('ability name taken: ' + v['name'])
    # ---- people
    pk_here = []; prow = []; pwords = []; ptable = []
    for i, ent in enumerate(L.PEOPLE):
        key, head, a, line, where = ent[:5]; opt = ent[5] if len(ent) > 5 else {}
        if key in reg.people: errs.append('person key taken: ' + key)
        if key in EXIST_CR or key in reg.cr or key in new: errs.append('person key is a creature key: ' + key)
        if opt.get('free'):
            p = dict(name=head, says=[opt['hello']], head=head, sec=opt['from'])
        else:
            m = [p for p in PPL if p['name'] == head or p['head'] == head]
            if len(m) != 1: errs.append('person %s: %d matches for %s' % (key, len(m), head)); continue
            p = m[0]
        name = opt.get('name', p['name'])
        if len(name) > 20: errs.append('person name over 20: ' + name)
        hello = opt.get('hello', p['says'][0] if p['says'] else '')
        prompt = opt.get('prompt', 'Talk to ' + a)
        pk_here.append(key); prow.append(person_row(i, key, name, opt)); pwords.append((key, name, a, line, hello, prompt))
        ptable.append((name, key, where, p['head'], p['sec']))
    for pr in prow:
        c = tomllib.loads(pr)['creature'][0]; chk_creature(c, known, errs, MATS)
    allp = {k: 'built' for k in EN['person']}; allp.update(reg.people); allp.update({k: code_ for k in pk_here})
    # every person of the land's section in PEOPLE.md is on some sheet
    for sec in L.LAND.get('people_secs', []):
        for p in PPL:
            if p['sec'] == sec and not any(t[3] == p['head'] for t in ptable) and p['head'] not in getattr(L, 'PEOPLE_ELSEWHERE', {}) and p['name'] not in getattr(L, 'PEOPLE_ELSEWHERE', {}):
                errs.append('person of this land not on the sheet: ' + p['head'])
    for nm_, k_ in getattr(L, 'PEOPLE_ELSEWHERE', {}).items():
        if k_ not in reg.people and k_ not in EN['person']: errs.append('PEOPLE_ELSEWHERE: %s is no row' % k_)
        if not any(p['name'] == nm_ for p in PPL): errs.append('PEOPLE_ELSEWHERE: %s is not in PEOPLE.md' % nm_)
        if any(t[0] == nm_ for t in ptable): errs.append('PEOPLE_ELSEWHERE: %s has a row here too' % nm_)
    bwords = []; btable = []
    for bp in getattr(L, 'BUILT_PEOPLE', []):
        if bp['key'] not in EN['person']: errs.append('BUILT_PEOPLE: %s is not built' % bp['key']); continue
        m = [p for p in PPL if p['name'] == bp['is']]
        if len(m) != 1: errs.append('BUILT_PEOPLE: %s in PEOPLE.md %d times' % (bp['is'], len(m))); continue
        cur = EN['person'][bp['key']]
        hello = cur.get('hello', '') or m[0]['says'][0]
        bwords.append((bp['key'], bp['line'], hello if not cur.get('hello', '') else None))
        btable.append((bp['is'], bp['key'], cur['name'], bp['at'], m[0]['sec']))
    # ---- places
    plk = dict(reg.places); here_pl = [p[0] for p in L.PLACES]
    for k, n_, the, line in L.PLACES:
        if k in plk or k in EN['place']: errs.append('place key taken: ' + k)
        plk[k] = code_
    plname = dict(reg.plname); plname.update({p[0]: p[1] for p in L.PLACES}); plname.update({k: v['name'] for k, v in EN['place'].items()})
    for name, key, where, head, sec in ptable:
        if where not in plname: errs.append('person %s stands at %s, which is no place' % (key, where))
    # ---- quests
    ids = [q['id'] for q in QS if land_of(q['id']) == L.LAND.get('quests_of', code_) and q['id'] not in reg.quests]
    ids += [x for x in getattr(L, 'ALSO_QUESTS', []) if x not in ids]
    ids = [x for x in ids if x not in getattr(L, 'NOT_QUESTS', [])]
    qrows = []; qwords = []; qtable = []
    for qid in ids:
        if qid not in L.QUESTS: errs.append('quest %s has no giver on the sheet' % qid); continue
        ent = L.QUESTS[qid]; giver, place = ent[0], ent[1]; night = len(ent) > 2 and ent[2]
        if giver is not None and giver not in allp: errs.append('%s: giver %s is no person row' % (qid, giver))
        if place not in plname: errs.append('%s: place %s' % (qid, place))
        q = Q[qid]; k = qk(qid); g, dn = said(qid)
        needs = N.get(qid, []); gate = T.get(qid, '')
        kinds = ', '.join('"%s"' % x.strip() for x in q['kind'].split(','))
        nd = ', '.join('[' + ', '.join('"%s"' % qk(x) for x in alt) + ']' for alt in needs)
        op = ', '.join('"%s"' % qk(x) for x in q['next'])
        coins = [int(x) for x in re.findall(r'(\d) silver', q['reward'])]
        r = ['[[quest]]', 'key = "%s"' % k, ('giver = "%s"' % giver) if giver is not None else 'giver = ""                # nobody gives it: it begins by itself (section 10)', 'place = "%s"' % place, 'kinds = [%s]' % kinds, 'needs = [%s]' % nd, 'opens = [%s]' % op]
        if gate: r.append('# also: %s' % gate)
        if night or 'by night' in gate: r.append('night = true')
        r.append('reward = { coin = %d }' % (max(coins) if coins else 0))
        qrows.append('\n'.join(r))
        qwords.append((k, q['title'], q['obj'], g, dn))
        def lab(x): return x if land_of(x) == L.LAND.get('quests_of', code_) else '%s (%s)' % (x, LANDNAME[land_of(x)])
        ndt = ', '.join(' or '.join(lab(x) for x in alt) for alt in needs)
        if gate: ndt = (ndt + '; ' if ndt else '') + gate
        qtable.append('| %s %s | %s | %s | %s |' % (qid, q['title'], ('`%s`' % giver) if giver is not None else 'nobody', ndt or 'nothing', ', '.join(lab(x) for x in q['next']) or 'none'))
        for alt in needs:
            for x in alt:
                if x not in Q: errs.append('%s needs %s, which is no quest' % (qid, x))
    for qid in L.QUESTS:
        if qid not in ids: warns.append('QUESTS has %s, which is not one of this sheet\'s' % qid)
    QT = '\n\n'.join(qrows)
    try: tomllib.loads(QT)
    except Exception as e: errs.append('quest rows: TOML %s' % e)
    # ---- bosses
    tokens_ok = set(known) | set(EXIST_CR) | set(reg.cr) | set(new) | set(L.RULE_TOKENS if hasattr(L, 'RULE_TOKENS') else []) | \
        {'rises', 'call', 'raise', 'yields', 'lure', 'pull', 'spreads', 'rise_again', 'dragon_breath'} | set(STATUSES)
    for bo in L.BOSSES:
        if bo['name'] not in BOS:
            # an entry whose header the parser cannot read (rooms, not a body): it must at least be a heading there
            if not (bo.get('rooms') and ('### ' + bo['name'] + '\n') in open(D + 'BOSSES.md').read()):
                errs.append('boss %s is not in BOSSES.md' % bo['name']); continue
            src = dict(blows=[])
        else: src = BOS[bo['name']]
        have = {x[0].lower() for x in bo['blows']}
        for bl in src['blows']:
            if bl.lower() not in have: errs.append('boss %s: the blow %s has no row' % (bo['name'], bl))
        for x in bo['blows']:
            for tkn in re.findall(r'`([a-z_0-9#]+)`', x[1] + ' ' + x[2]):
                if tkn not in tokens_ok and tkn.split('#')[0] not in {p[1].split('#')[0] for p in L.POSTS}: errs.append('boss %s: `%s` is nothing known' % (bo['name'], tkn))
        for rk in bo['rows']:
            if rk not in used: errs.append('boss %s: row %s is posted nowhere' % (bo['name'], rk))
    land_bosses = [b for b in BOS.values() if b['sec'] in L.LAND.get('boss_secs', [])]
    for b in land_bosses:
        if not any(bo['name'] == b['name'] for bo in L.BOSSES) and b['name'] not in L.LAND.get('bosses_elsewhere', []): errs.append('boss of this land not on the sheet: ' + b['name'])
    # ---- materials
    mats = getattr(L, 'MATERIAL', ''); mwords = getattr(L, 'MATERIAL_WORDS', [])
    if mats:
        for m in tomllib.loads(mats)['material']:
            if m['id'] in MATS or m['id'] in reg.mats: errs.append('material exists: ' + m['id'])
    # ---- rules
    for r_ in getattr(L, 'RULES_OLD', []):
        if r_[0] not in reg.rules: errs.append('rule not on an earlier sheet: ' + r_[0])
    for r_ in getattr(L, 'RULES_NEW', []):
        if r_[0] in reg.rules: errs.append('rule already on an earlier sheet: ' + r_[0])
    # ---- words
    entries = []
    for k, n_, the, line in L.PLACES: entries += [('place.%s.name' % k, n_), ('place.%s.the' % k, the), ('place.%s.line' % k, line)]
    for k, n_, a, line, tip in cwords: entries += [('creature.%s.name' % k, n_), ('creature.%s.a' % k, a), ('creature.%s.line' % k, line), ('creature.%s.tip' % k, tip)]
    for k, v in abrows: entries += [('ability.%s.name' % k, v['name']), ('ability.%s.line' % k, v['line'])]
    for k, n_, a, line, hello, prompt in pwords: entries += [('person.%s.name' % k, n_), ('person.%s.a' % k, a), ('person.%s.line' % k, line), ('person.%s.hello' % k, hello), ('person.%s.prompt' % k, prompt)]
    for k, n_, line in mwords: entries += [('material.%s.name' % k, n_), ('material.%s.line' % k, line)]
    for k, line, hello in bwords:
        entries += [('person.%s.line' % k, line)] + ([('person.%s.hello' % k, hello)] if hello else [])
    for k, n_, do, g, dn in qwords: entries += [('quest.%s.name' % k, n_), ('quest.%s.do' % k, do), ('quest.%s.said' % k, g), ('quest.%s.said_done' % k, dn)]
    changed_keys = set()
    for k, line, hello in bwords:
        changed_keys.add('person.%s.line' % k)
        if hello: changed_keys.add('person.%s.hello' % k)
    for k, p, t in lint_words(entries, QLIM):
        # a proposed change to a built row is linted as any string; that its key exists is the point
        if k in changed_keys: p = [x for x in p if x != 'the key is in en.toml already']
        if p: errs.append('words %s: %s: %s' % (k, '; '.join(p), t))
    for k, t in entries:
        if (k.startswith('creature.') or k.startswith('ability.')) and (k.endswith('.line') or k.endswith('.tip')) and re.search(r'\d', t): errs.append('a number in ' + k)
        if k.endswith('.name') and k.startswith('creature.') and len(t) > 20: errs.append('creature name over 20: ' + t)
    keys = [k for k, _ in entries]
    if len(set(keys)) != len(keys): errs.append('a words key twice')
    # ---- report
    print(code_, 'errors', len(errs))
    for e in errs: print('   ', e)
    for w_ in warns: print('    (warn)', w_)
    stats = dict(places=len(L.PLACES), built=len(built), old=len(old), new=len(new), bosses=len(L.BOSSES), newab=len(abrows),
                 people=len(pk_here), quests=len(ids), words=len(entries), posts=posts, npost=len(L.POSTS), kinds=len(used))
    print('   ', stats)
    if errs and not force: return None
    # ============================================================ emit
    O = []
    file_ = FILES[code_]; LD = L.LAND
    def ref(land, sec): return '%s %s' % (FILES[land], sec)
    O.append('''# %s sheet (story content %d, v0)

Every row a builder would add to make %s playable, in the engine's own formats, as
SLICE-QUEENS-VALE.md did for the Vale: creature rows as `assets/content/creatures.toml` has
them, ability rows as `abilities.toml`, words as `assets/words/en.toml`, and the posts as a
map places them. This sheet is the whole land, not its smallest set. A row that an earlier
sheet wrote is named and not repeated: its key is the same everywhere.

Status (2026-12-25): v0, the content lead's, third round. **Proposals only.** Nothing under
`assets/` or `crates/` was changed, and none of this is built. The rows were checked as
section 12 says, by a port of the loader's rules and of the words lint, not by the tools
themselves.
''' % (LD['title'], LD['n'], LD['the']))
    if LD.get('heading'): O[0] = O[0].replace('# %s sheet (' % LD['title'], '# %s (' % LD['heading'], 1)
    loads = sum(1 for k, v in abrows if v.get('loads', True))
    nmat = len(mwords)
    O.append('''## 1. What is on the sheet

| | Count | Waits for |
|---|---|---|
| Places | %d words rows | %s |
| Creatures | %d kinds at their posts: %d built, %d from earlier sheets, %d new rows | %s |
| Bosses | %d | the rules of section 10 |
| New abilities | %d rows, %d of which load today | %s |
| People | %d rows and their words | the quest table |
| Quests | %d | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | %s | %s |
| Posts | %d bodies at %d posts | the map |
%s''' % (len(L.PLACES), LD.get('map', 'the map'), len(used), len(built), len(old), len(new), LD.get('rigs', 'the looks of section 11'),
         len(L.BOSSES), len(abrows), loads, 'the verbs of section 10' if loads < len(abrows) or any('verb' in v['leaves'] or 'field' in v['leaves'] for k, v in abrows) else 'nothing',
         len(pk_here), len(ids), ('%d new' % nmat) if nmat else 'none new', 'a row in `items.toml` (section 9)' if nmat else 'nothing', posts, len(L.POSTS),
         ('\n' + L.SHEET_NOTE.strip() + '\n') if getattr(L, 'SHEET_NOTE', '') else ''))
    O[-1] = O[-1].replace('| People | 1 rows and their words |', '| People | 1 row and its words |').replace(', 1 new rows |', ', 1 new row |').replace('| New abilities | 0 rows, 0 of which load today |', '| New abilities | none |')
    if LD.get('scope'): O[0] = O[0].replace('This sheet is the whole land, not its smallest set.', LD['scope'])
    _parts = O[0].split('\n\n')
    if any(len(l_) > 100 for l_ in _parts[1].split('\n')): _parts[1] = para(_parts[1]); O[0] = '\n\n'.join(_parts)
    O.append('## 2. The walk\n\n' + L.WALK.strip() + '\n')
    O.append('## 3. Places\n\n' + L.PLACE_INTRO.strip() + '\n')
    O.append(words_block(L.PLACES, 'place', ['name', 'the', 'line']))
    if getattr(L, 'PLACE_NOTE', ''): O.append(L.PLACE_NOTE.strip() + '\n')
    # 4
    O.append('## 4. Creatures\n\n### 4.1 Where they stand\n\nA post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that\nshare a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second\npost of the same name.\n\n| Place | Encounter | Stands there | When | For |\n|---|---|---|---|---|')
    for place, enc, what, when, why in L.POSTS:
        O.append('| %s | `%s` | %s | %s | %s |' % (place, enc, ', '.join('`%s` × %s' % tuple(p.rsplit(' ', 1)) for p in what.split(', ')), when, why))
    O.append('\n' + para('By kind: ' + ', '.join('`%s` %d' % (k, v) for k, v in sorted(percre.items(), key=lambda kv: -kv[1])) + '.') + '\n')
    if getattr(L, 'POST_NOTE', ''): O.append(L.POST_NOTE.strip() + '\n')
    O.append('### 4.2 The rows\n')
    if built or old:
        O.append('These kinds have rows already and need only posts.\n\n| Kind | Its row |\n|---|---|')
        for k in built: O.append('| `%s` | built: `assets/content/creatures.toml` |' % k)
        for k in old: O.append('| `%s` | %s |' % (k, ref(reg.cr[k], '4')))
        O.append('')
    O.append(para((('%d new rows. ' % len(rows)) if len(rows) != 1 else '1 new row. ') + 'Health and might are BESTIARY.md\'s. Attributes are free for a creature (COMPANIONS.md 8.1) and\nfollow the body: quick and thin for an infiltrator, heavy for what holds ground. A model\nnamed here is a stand-in from the bodies that are built. The table wants two weapon blows\non every body, and four skills at most.') + '\n')
    if rownotes: O.append('Where a row departs from its Fights line in BESTIARY.md:\n\n' + '\n'.join('- ' + x + '.' for x in rownotes) + '\n')
    if getattr(L, 'ROW_NOTE', ''): O.append(L.ROW_NOTE.strip() + '\n')
    O.append(code('\n\n'.join(t for k, t in rows)))
    own_w = [k for k in new if 'free' in L.CR.get(k, {}) or 'line' in L.CR.get(k, {}) or 'tip' in L.CR.get(k, {})]
    O.append('### 4.3 Their words\n\n' + para('The lines and tips are BESTIARY.md\'s.' + ((' %s here, since the row has no entry there or is one body of several: %s.' % (
        'One is written' if len(own_w) == 1 else '%s are written' % (['', '', 'Two', 'Three', 'Four', 'Five', 'Six', 'Seven', 'Eight', 'Nine', 'Ten', 'Eleven', 'Twelve'][len(own_w)] if len(own_w) < 13 else str(len(own_w))), ', '.join('`%s`' % k for k in own_w))) if own_w else '')) + '\n')
    O.append(words_block(cwords, 'creature', ['name', 'a', 'line', 'tip']))
    # 5
    O.append('## 5. The bosses\n\nBOSSES.md has each fight. Here is each blow of it as something to build: what stands in for\nit today, and what it waits for. A blow with nothing built behind it is a rule of section 10.\n')
    if not L.BOSSES: O.append('None is on this sheet.\n')
    for i, bo in enumerate(L.BOSSES):
        O.append('### 5.%d %s\n\n%s\n' % (i + 1, bo['name'], para(bo['intro'])))
        O.append('| Blow | Built as | Waits for |\n|---|---|---|')
        for x in bo['blows']: O.append('| %s | %s | %s |' % (x[0], x[1], x[2]))
        O.append('')
        if bo.get('note'): O.append(para(bo['note']) + '\n')
    # 6
    O.append('## 6. New abilities\n')
    if abrows:
        O.append('%d new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name\nabilities by their place in it. All are `creature = true`: no player build can slot them.\n\n| Key | Loads today | What today\'s row leaves out |\n|---|---|---|' % len(abrows))
        for k, v in abrows: O.append('| `%s` | %s | %s |' % (k, 'yes' if v.get('loads', True) else 'no', v['leaves']))
        O.append('')
    else:
        O.append('None is new on this sheet.\n')
    if oldab:
        O.append(para('From earlier sheets, used here: ' + ', '.join('`%s` (%s)' % (k, ref(reg.abland[k], '6')) for k in oldab) + '.') + '\n')
    if getattr(L, 'AB_NOTE', ''): O.append(L.AB_NOTE.strip() + '\n')
    if abrows:
        O.append(code('\n\n'.join(v['toml'] for k, v in abrows)))
        O.append('### 6.1 Their words\n')
        O.append(words_block([(k, v['name'], v['line']) for k, v in abrows], 'ability', ['name', 'line']))
    # 7
    O.append('## 7. People\n\nEach is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks\nto it. `role` is the person\'s key in the words table. The models are stand-ins from the\ntownspeople that are built.\n\n| Person | Row | Stands at | In PEOPLE.md |\n|---|---|---|---|')
    for name, key, where, head, sec in ptable: O.append('| %s | `%s` | %s | %s |' % (name, key, plname.get(where, where), sec))
    oldp = sorted({L.QUESTS[q][0] for q in ids if q in L.QUESTS and L.QUESTS[q][0] in reg.people})
    builtp = sorted({L.QUESTS[q][0] for q in ids if q in L.QUESTS and L.QUESTS[q][0] in EN['person'] and L.QUESTS[q][0] not in reg.people and L.QUESTS[q][0] not in pk_here})
    if builtp:
        O.append('\n' + para('Built already, giving quests here: ' + ', '.join('`%s` (`person.%s` in the words table)' % (k, k) for k in builtp) + '.'))
    if oldp:
        O.append('\n' + para('From earlier sheets, giving quests here: ' + ', '.join('`%s` (%s)' % (k, ref(reg.people[k], '7')) for k in oldp) + '.'))
    O.append('')
    if getattr(L, 'PEOPLE_NOTE', ''): O.append(L.PEOPLE_NOTE.strip() + '\n')
    if prow:
        O.append(code('\n\n'.join(prow)))
        O.append('### 7.1 Their words\n\n' + para('`hello` is each one\'s first line in PEOPLE.md%s.' % ((', or in BOSSES.md for one who is not there' if all(e[5].get('from', '').startswith('BOSSES.md') for e in L.PEOPLE if len(e) > 5 and e[5].get('free')) else ', or in the file the table above names for one who is not there') if any((len(e) > 5 and e[5].get('free')) for e in L.PEOPLE) else '')) + '\n')
        O.append(words_block(pwords, 'person', ['name', 'a', 'line', 'hello', 'prompt']))
    pe = getattr(L, 'PEOPLE_ELSEWHERE', {})
    pe_old = [(nm_, k_) for nm_, k_ in pe.items() if k_ in reg.people]
    if pe_old:
        O.append('### 7.2 People of this land whose row is on an earlier sheet\n\n| Person | Row | Row is on | Stands at |\n|---|---|---|---|')
        for nm_, k_ in pe_old: O.append('| %s | `%s` | %s | %s |' % (nm_, k_, ref(reg.people[k_], '7'), plname.get(reg.pwhere.get(k_), reg.pwhere.get(k_))))
        O.append('')
    if btable:
        O.append('### 7.3 People of this land who are built\n\n' + para(getattr(L, 'BUILT_NOTE', '')) + '\n\n| Person | Built row | Its `name` today | Stands at | In PEOPLE.md |\n|---|---|---|---|---|')
        for nm_, k_, cn_, at_, sec_ in btable: O.append('| %s | `person.%s` | %s | %s | %s |' % (nm_, k_, cn_, plname.get(at_, at_), sec_))
        O.append('')
        bw = []
        for k, line, hello in bwords:
            bw.append('[person.%s]\nline = "%s"' % (k, line) + ('\nhello = "%s"' % hello if hello else ''))
        O.append(code('\n\n'.join(bw)))
    # 8
    O.append('## 8. Quests\n\nThe row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.\n\n### 8.1 The graph\n\nGRAPH.md has the whole of it. These are its rows for the %d quests of this sheet. A need or\nan opening in another land is named with its land.\n\n| Quest | Giver | Needs | Opens |\n|---|---|---|---|' % len(ids))
    O += qtable
    O.append('')
    if getattr(L, 'QUEST_NOTE', ''): O.append(L.QUEST_NOTE.strip() + '\n')
    O.append('### 8.2 The rows\n\n' + para('`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is the quest\'s own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that begins `# also:` is a gate no quest gives, in GRAPH.md\'s words. `reward.coin` is silver and is the most the quest can pay.') + '\n')
    O.append(code(QT))
    O.append('### 8.3 Their words\n\nThe `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md\'s, unchanged.\n')
    O.append(words_block(qwords, 'quest', ['name', 'do', 'said', 'said_done']))
    if hasattr(L, 'QUEST_AFTER'): O.append(L.QUEST_AFTER().strip() + '\n')
    # 9
    O.append('## 9. Materials\n')
    O.append(L.MATERIAL_NOTE.strip() + '\n')
    if mats: O.append(code(mats) + '\n' + words_block(mwords, 'material', ['name', 'line']))
    # 10
    O.append('## 10. What rows cannot say\n')
    rn = getattr(L, 'RULES_NEW', [])
    if rn:
        O.append('New on this sheet. Each has the smallest form that would do, and what the land is without it.\n\n| What | Where this land needs it | Smallest form | Without it |\n|---|---|---|---|')
        for r_ in rn: O.append('| %s | %s | %s | %s |' % r_)
        O.append('')
    ro = [(a, 'everything here') for a in ALWAYS] + [r_ for r_ in getattr(L, 'RULES_OLD', []) if r_[0] not in ALWAYS]
    O.append('From earlier sheets, needed here too.\n\n| What | First on | Where this land needs it |\n|---|---|---|')
    for r_ in ro: O.append('| %s | %s | %s |' % (r_[0], ref(reg.rules[r_[0]], '10'), r_[1]))
    O.append('')
    if getattr(L, 'RULE_NOTE', ''): O.append(L.RULE_NOTE.strip() + '\n')
    # 11
    O.append('## 11. New looks and things\n\n| What | For | Stands in until then |\n|---|---|---|')
    rig = collections.OrderedDict()
    for k in new:
        spec = L.CR.get(k, {})
        bds = spec.get('body') if 'body' in spec else body_of(dict(new=spec['free'].get('new', 'Re-dress')) if 'free' in spec else B[spec.get('src', k)])
        for w_ in (bds or ['a new body']): rig.setdefault(w_, []).append(k)
    RIGNAME = {'four legs': 'The four-legged rig', 'wings': 'A flyer that lands', 'serpent': 'A body with no legs', 'big body': 'A big body', 'small body': 'A small body',
               'shapeless': 'A shapeless body', 'many legs': 'The many-legged rig', 'rider': 'A rider that comes off', 'a new body': 'A body of its own',
               'a dragon in parts': 'A dragon in parts: a claw through a wall, a head through the ground'}
    for w_, ks in rig.items():
        if w_ == 're-dress': continue
        O.append('| %s | %s | %s |' % (RIGNAME.get(w_, w_[0].upper() + w_[1:]), ', '.join('`%s`' % k for k in ks), 'a built body, drawn to scale' if w_ in ('big body', 'small body') else ('nothing: it needs it' if w_.startswith('a dragon') else 'the body\'s own mannequin')))
    if rig.get('re-dress'): O.append('| %s | %s | the built bodies named in the rows |' % ('%d looks on built rigs' % len(rig['re-dress']) if len(rig['re-dress']) != 1 else '1 look on a built rig', ', '.join('`%s`' % k for k in rig['re-dress'])))
    if pk_here: O.append('| %s | the people | the six townspeople that are built |' % ('%d faces' % len(pk_here) if len(pk_here) != 1 else '1 face'))
    for r_ in getattr(L, 'LOOKS', []): O.append('| %s | %s | %s |' % r_)
    O.append('\nBESTIARY.md\'s Look line is the brief for each.\n')
    # 12
    O.append('''## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** %d strings, each under its key, against `assets/words/lint.toml` as it stands
  in the tree: banned terms, the shapes, the characters, the lower-case start with its
  allow-list, and each key's limit. No finding. No key here is in the table or on an
  earlier sheet, and no creature or ability name is taken.%s
- **Creature rows.** The loader's rules: only fields the row type has, one of the four
  bodies, two elements at most, health from 1 to 6,000, four skills at most, every ability
  known and in a slot it may sit in, every element an ability wants on the body, a model
  that exists, loot only of materials `items.toml` has.
- **Ability rows.** The loader's rules, now with the fields of a projectile, of a move and
  of what a projectile sets off.
- **Quests.** Every quest of the land is here. Every giver has a row, here or on an
  earlier sheet. Needs and openings are GRAPH.md's.
- **Bosses.** Every blow that BOSSES.md prints in bold has a line in section 5, and every
  key named there is a row or a rule.
- **People.** %s
- **Not done.** `gm-tools words check` and the loader itself were not run: there is no
  compiler on this machine. Numbers are first guesses, not tuning.
''' % (len(entries),
       ('\n  The %d strings of 7.3 are the one exception: each is a change to a row the table has.' % sum(1 + (1 if h else 0) for k, l, h in bwords)) if bwords else '',
       ('Every person PEOPLE.md lists for the land has a row: here, on an earlier sheet\n  (7.2), or in the tree (7.3).' if getattr(L, 'BUILT_PEOPLE', []) else 'Every person PEOPLE.md lists for the land has a row: here or on an earlier\n  sheet (7.2).') if getattr(L, 'PEOPLE_ELSEWHERE', {}) else 'Every person PEOPLE.md lists for the land is here.'))
    # 13
    O.append('## 13. What this sheet changed elsewhere\n')
    ch = getattr(L, 'CHANGES', [])
    if ch:
        O.append('| File | What | Why |\n|---|---|---|')
        for r_ in ch: O.append('| %s | %s | %s |' % r_)
        O.append('')
    else:
        O.append('Nothing. The four content files and the graph stand as they were.\n')
    if getattr(L, 'OPEN', ''): O.append(L.OPEN.strip() + '\n')
    text = '\n'.join(O)
    if write:
        open(D + file_, 'w', encoding='utf-8').write(text)
        print('    written', file_, len(text.split('\n')), 'lines')
    # ---- into the registry
    for k, v in abrows:
        reg.ab[k] = known[k]; reg.abland[k] = code_; reg.abname[v['name']] = k
    for k, txt in rows: reg.cr[k] = code_
    for w_ in cwords: reg.crname[w_[1]] = w_[0]
    for k in pk_here: reg.people[k] = code_
    for name, key, where, head, sec in ptable: reg.pname[key] = name; reg.pwhere[key] = where
    for p in L.PLACES: reg.places[p[0]] = code_; reg.plname[p[0]] = p[1]
    for m in mwords: reg.mats[m[0]] = code_
    for q_ in ids: reg.quests[q_] = code_
    for r_ in getattr(L, 'RULES_NEW', []): reg.rules[r_[0]] = code_
    return stats

STATUSES = "slow haste root bleed burn chill shock silence stagger fortify weaken expose regen stealth knockdown launched taunt fury cleanse dispel".split()

def run(target, force=False):
    reg = Reg()
    for c in ORDER[1:]:
        try: importlib.import_module('land_' + c.lower())
        except ModuleNotFoundError: break
        st = build(c, reg, write=(c == target or target == 'ALL'), force=force or c != target)
        if st is None: return 1
        if c == target: break
    return 0
