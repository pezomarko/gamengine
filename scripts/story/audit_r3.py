"""Audit of the published sheets as documents: every TOML block is read back out of the .md
files and the union is checked as one set of tables, against the tree's own tables."""
import re, tomllib, collections, sys
from paths import CONTENT as D, ROOT as R
SHEETS = ['SLICE-QUEENS-VALE.md', 'SLICE-QUARRY-HILLS.md', 'SLICE-SALTMARSH.md', 'SLICE-MIRINE.md', 'SLICE-PERUNS-BROW.md',
          'SLICE-UNSWORN-SHORE.md', 'SLICE-PONOR.md', 'SLICE-FIVE-CHURCHES.md', 'SLICE-POMER.md', 'SLICE-GVOZD.md',
          'SLICE-THE-YEAR.md', 'SLICE-QUEENS-VALE-REST.md']
EN = tomllib.load(open(R + 'assets/words/en.toml', 'rb'))
BAB = {a['key']: a for a in tomllib.load(open(R + 'assets/content/abilities.toml', 'rb'))['ability']}
BCR = {c['key']: c for c in tomllib.load(open(R + 'assets/content/creatures.toml', 'rb'))['creature']}
items = tomllib.load(open(R + 'assets/content/items.toml', 'rb'))
BMAT = set()
for k, v in items.items():
    if isinstance(v, list):
        for e in v:
            if isinstance(e, dict) and 'id' in e: BMAT.add(e['id'])

def run(verbose=True):
    P = []                                   # problems
    cr = {}; ab = {}; qu = {}; mat = {}
    words = collections.defaultdict(dict)    # family -> key -> (sheet, dict)
    posts = []                               # (sheet, place, enc, [(key, n)])
    prose = {}
    nblocks = 0
    def put(tab, key, row, sheet, what):
        if key in tab: P.append('%s key twice: %s (%s and %s)' % (what, key, tab[key][0], sheet))
        else: tab[key] = (sheet, row)
    for sh in SHEETS:
        txt = open(D + sh, encoding='utf-8').read()
        parts = re.split(r'```toml\n(.*?)```', txt, flags=re.S)
        prose[sh] = ''.join(parts[0::2])
        for blk in parts[1::2]:
            nblocks += 1
            try: t = tomllib.loads(blk)
            except Exception as e:
                P.append('%s: a block does not parse: %s' % (sh, e)); continue
            for c in t.get('creature', []) if isinstance(t.get('creature'), list) else []:
                put(cr, c['key'], c, sh, 'creature')
            for a in t.get('ability', []) if isinstance(t.get('ability'), list) else []:
                put(ab, a['key'], a, sh, 'ability')
            for q in t.get('quest', []) if isinstance(t.get('quest'), list) else []:
                put(qu, q['key'], q, sh, 'quest')
            for m in t.get('material', []) if isinstance(t.get('material'), list) else []:
                put(mat, m['id'], m, sh, 'material')
            for fam in ('place', 'creature', 'person', 'ability', 'quest', 'material'):
                v = t.get(fam)
                if isinstance(v, dict):
                    for k, d in v.items():
                        if k in words[fam] and not (fam == 'person' and k in EN.get('person', {})):
                            P.append('words %s.%s twice (%s and %s)' % (fam, k, words[fam][k][0], sh))
                        words[fam][k] = (sh, d)
        # posts: the table of 4.1
        m = re.search(r'### 4\.1 .*?\n\|(.*?)\n\n', txt, re.S)
        if m:
            for line in ('|' + m.group(1)).split('\n'):
                cells = [c.strip() for c in line.strip().strip('|').split('|')]
                if len(cells) < 3 or not cells[1].startswith('`'): continue
                ks = re.findall(r'`([a-z_0-9]+)` × (\d+)', cells[2])
                if not ks: P.append('%s: a post with nobody: %s' % (sh, line[:60]))
                posts.append((sh, cells[0], cells[1].strip('`'), [(k, int(n)) for k, n in ks]))
    AB = dict(BAB); AB.update({k: v[1] for k, v in ab.items()})
    # ---- creatures
    npc = {k for k, (s, c) in cr.items() if c.get('npc')}
    for k, (s, c) in cr.items():
        if k in BCR: P.append('%s: creature %s is built already' % (s, k))
        for slot, want in (('primary', ('primary',)), ('secondary', ('primary', 'secondary'))):
            a = c.get(slot)
            if a not in AB: P.append('%s: %s.%s = %s, which is no ability' % (s, k, slot, a)); continue
            if AB[a].get('slot') not in want: P.append('%s: %s.%s = %s is a %s' % (s, k, slot, a, AB[a].get('slot')))
        for a in c.get('actives', []):
            if a not in AB: P.append('%s: %s has active %s, which is no ability' % (s, k, a)); continue
            if AB[a].get('slot') not in ('active', 'secondary'): P.append('%s: %s active %s is a %s' % (s, k, a, AB[a].get('slot')))
        if c.get('guard') and (c['guard'] not in AB or AB[c['guard']].get('slot') != 'guard'): P.append('%s: %s guard %s' % (s, k, c['guard']))
        if len(c.get('actives', [])) > 4: P.append('%s: %s has more than four actives' % (s, k))
        if len(c.get('aspects', [])) > 2: P.append('%s: %s has more than two aspects' % (s, k))
        if not (1 <= c.get('health', 0) <= 6000): P.append('%s: %s health %s' % (s, k, c.get('health')))
        for a in [c.get('primary'), c.get('secondary'), c.get('guard')] + c.get('actives', []):
            if a in AB and AB[a].get('aspect') and AB[a]['aspect'] not in c.get('aspects', []):
                P.append('%s: %s holds %s (%s) without that element' % (s, k, a, AB[a]['aspect']))
        if c.get('model') and c['model'] not in ('armourer', 'cutthroat', 'dummy', 'ironclad', 'keeper', 'outfitter', 'quartermaster', 'shieldbearer', 'smith', 'venomer', 'warden', 'weaponsmith', 'yard_master'):
            P.append('%s: %s model %s is not built' % (s, k, c['model']))
        lo = c.get('loot')
        if lo:
            for m_ in lo.get('standard', []) + lo.get('top', []):
                if m_ not in BMAT: P.append('%s: %s drops %s, which items.toml has not' % (s, k, m_))
            if not (1 <= lo.get('components', 0) <= 4): P.append('%s: %s loot components %s' % (s, k, lo.get('components')))
        # words
        if c.get('npc'):
            role = c.get('role', k)
            if role not in words['person'] and role not in EN.get('person', {}): P.append('%s: person %s has no words' % (s, k))
        else:
            if k not in words['creature']: P.append('%s: creature %s has no words' % (s, k))
    for k, (s, d) in words['creature'].items():
        if k not in cr: P.append('%s: words for creature %s, which has no row' % (s, k))
        if k in EN.get('creature', {}): P.append('%s: creature words %s are in en.toml already' % (s, k))
    for k, (s, d) in words['person'].items():
        if k not in cr and k not in EN.get('person', {}): P.append('%s: words for person %s, which has no row' % (s, k))
    for k, (s, a) in ab.items():
        if k in BAB: P.append('%s: ability %s is built already' % (s, k))
        if k not in words['ability']: P.append('%s: ability %s has no words' % (s, k))
    names = collections.defaultdict(list)
    for k, (s, d) in words['ability'].items(): names[d.get('name')].append(k)
    for k, a in BAB.items():
        n_ = EN.get('ability', {}).get(k, {}).get('name')
        if n_: names[n_].append('built:' + k)
    for n_, ks in names.items():
        if len(ks) > 1 and not all(x.startswith('built:') for x in ks): P.append('ability name %s is on %s' % (n_, ks))
    cnames = collections.defaultdict(list)
    for k, (s, d) in words['creature'].items(): cnames[d.get('name')].append(k)
    for n_, ks in cnames.items():
        if len(ks) > 1: P.append('creature name %s is on %s' % (n_, ks))
    # ---- quests
    places = set(words['place']) | set(EN.get('place', {}))
    people = npc | set(EN.get('person', {}))
    for k, (s, q) in qu.items():
        if q.get('giver') and q['giver'] not in people: P.append('%s: quest %s giver %s is no person' % (s, k, q['giver']))
        if q.get('place') not in places: P.append('%s: quest %s place %s is no place' % (s, k, q.get('place')))
        for inner in q.get('needs', []):
            for x in inner:
                if x not in qu: P.append('%s: quest %s needs %s, which is no quest' % (s, k, x))
        for x in q.get('opens', []):
            if x not in qu: P.append('%s: quest %s opens %s, which is no quest' % (s, k, x))
        if k not in words['quest']: P.append('%s: quest %s has no words' % (s, k))
        if not (0 <= q.get('reward', {}).get('coin', 0) <= 2): P.append('%s: quest %s pays %s' % (s, k, q.get('reward')))
    asym = []
    for k, (s, q) in qu.items():
        for inner in q.get('needs', []):
            for x in inner:
                if x in qu and k not in qu[x][1].get('opens', []): asym.append('%s needs %s, which does not open it' % (k, x))
        for x in q.get('opens', []):
            if x in qu and not any(k in inner for inner in qu[x][1].get('needs', [])): asym.append('%s opens %s, which does not need it' % (k, x))
    # ---- posts
    allcr = set(cr) | set(BCR)
    bodies = 0; perkind = collections.Counter(); persheet = collections.defaultdict(set)
    for sh, place, enc, ks in posts:
        for k, n in ks:
            bodies += n; perkind[k] += n; persheet[k].add(sh)
            if k not in allcr: P.append('%s: post %s has %s, which has no row' % (sh, enc, k))
            elif k in npc: P.append('%s: post %s has %s, which is a person' % (sh, enc, k))
    unposted = [k for k, (s, c) in cr.items() if not c.get('npc') and k not in perkind]
    # ---- people stand somewhere: the tables of section 7
    # ---- tokens in prose
    known = set(cr) | set(BCR) | set(AB) | places | people | set(qu) | set(mat) | BMAT | {e for _, _, e, _ in posts} | {e.split('#')[0] for _, _, e, _ in posts}
    known |= set(words['person'])
    unknown = collections.defaultdict(collections.Counter)
    for sh, t in prose.items():
        for tok in re.findall(r'`([^`\n]+)`', t):
            if tok in known: continue
            if '.' in tok or '/' in tok or ' ' in tok or '=' in tok or tok.startswith('#'): continue
            unknown[sh][tok] += 1
    out = dict(blocks=nblocks, creatures=len(cr), people=len(npc), abilities=len(ab), quests=len(qu), materials=len(mat),
               places=len(words['place']), posts=len(posts), bodies=bodies, strings=sum(len(d) for fam in words.values() for (_, d) in fam.values()),
               problems=P, asym=asym, unposted=unposted, unknown=unknown, perkind=perkind, persheet=persheet, cr=cr, qu=qu, words=words)
    return out

if __name__ == '__main__':
    o = run()
    print({k: o[k] for k in ('blocks', 'creatures', 'people', 'abilities', 'quests', 'materials', 'places', 'posts', 'bodies', 'strings')})
    print('problems', len(o['problems']))
    for p in o['problems'][:60]: print('  ', p)
    print('graph: not mirrored', len(o['asym']))
    for p in o['asym'][:40]: print('  ', p)
    print('rows posted nowhere', o['unposted'])
    for sh, c in o['unknown'].items():
        print(sh, len(c), ' '.join('%s%s' % (k, ('x%d' % n) if n > 1 else '') for k, n in sorted(c.items())))
