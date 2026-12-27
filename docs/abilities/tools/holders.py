import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gamedata import *

CELL = {'attack': 'Attack', 'chain': 'chain stage', 'techniques': 'technique', 'second': 'Second move',
        'guard': 'Guard', 'body_skill': 'Body skill', 'weapon_skill': 'Weapon skill', 'signature': 'Signature',
        'bare_hands': 'bare hands', 'knife': 'the knife (key 3)'}

def model_of(t):
    return TEMPL[t]['model'] if t and TEMPL.get(t) else None

def holders():
    H = {i: [] for i in range(len(AB))}
    # the eight bodies, starter hands, Action/Classic and First Person
    for b in BODIES:
        st = b['start']
        for mode, (r, l) in (('action', (st.get('weapon'), st.get('off'))), ('fps', FPS_HANDS[b['key']])):
            k = kit(b, mode, r, l)
            rh, lh = hold_of(model_of(r)), hold_of(model_of(l))
            for cell, v in k.items():
                vals = v if isinstance(v, list) else [v]
                for i in vals:
                    if i is None: continue
                    hold = hold_of(AB[i].get('prop')) if cell == 'bare_hands' else ('dagger' if cell == 'knife' else rh)
                    H[i].append(dict(kind='body', who=b['name'], key=b['key'], mode=mode, cell=CELL[cell],
                                     right=r, left=l, hold=hold, off=lh if cell in ('guard',) else lh))
    # presets (bots, the arena, the lent squad), in nothing
    for p in BUILDS:
        body = next((b for b in BODIES if b['key'] == p.get('body')), None)
        prim = KEY[p['primary']]
        hold = hold_of(p.get('holds') or AB[prim].get('prop'))
        off = hold_of(p.get('off'))
        cells = [('attack', prim)]
        cur = AB[prim]
        while 'chain' in cur: nxt = KEY[cur['chain']['next']]; cells.append(('chain', nxt)); cur = AB[nxt]
        cells.append(('second', KEY[p['secondary']]))
        if p.get('guard'): cells.append(('guard', KEY[p['guard']]))
        if body: cells.append(('body_skill', KEY[body['skill']]))
        for x in p.get('actives', []): cells.append(('active', KEY[x]))
        if p['mode'] == 'fps': cells.append(('knife', KEY['knife']))
        for cell, i in cells:
            H[i].append(dict(kind='preset', who=p['name'], key=p['name'], mode=p['mode'], cell=CELL.get(cell, 'active'),
                             hold='dagger' if cell == 'knife' else hold, off=off))
    # creatures
    for c in CREATURES:
        prim = KEY[c['primary']]
        hold = hold_of(c['holds'] if 'holds' in c else AB[prim].get('prop'))
        off = hold_of(c.get('off'))
        posted = next((m for m, cs in POSTED.items() if c['key'] in cs), None)
        cells = [('attack', prim)]
        cur = AB[prim]
        while 'chain' in cur: nxt = KEY[cur['chain']['next']]; cells.append(('chain', nxt)); cur = AB[nxt]
        cells.append(('second', KEY[c['secondary']]))
        if c.get('guard'): cells.append(('guard', KEY[c['guard']]))
        for x in c.get('actives', []): cells.append(('active', KEY[x]))
        for cell, i in cells:
            H[i].append(dict(kind='creature', who=c['name'], key=c['key'], cell=CELL.get(cell, 'active'),
                             hold=hold, off=off, posted=posted, still=c.get('still', False), npc=c.get('npc', False)))
    return H

def weapons(a):
    out = []
    if a.get('prop') and a['slot'] in ('primary', 'extra'): out.append(('prop', a['prop']))
    for f in ('secondary_of', 'spell_of', 'essence_of'):
        for m in a.get(f, []): out.append((f, m))
    return out

if __name__ == '__main__':
    H = holders()
    for i, a in enumerate(AB):
        hs = H[i]
        s = '; '.join(sorted({f"{h['kind']}:{h['who']}{'/FP' if h.get('mode')=='fps' else ''}:{h['cell']}:{h['hold']}/{h['off']}" for h in hs}))
        print(i, a['key'], '|', weapons(a), '|', s[:300])
