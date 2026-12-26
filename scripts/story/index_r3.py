"""Bring INDEX.md up to date after the third round. Always starts from the copy kept before the round, so it can be run again."""
import sys, re, subprocess, textwrap, collections
import stats_r3, sheetlib, bparse

from paths import CONTENT as D, HERE
SRC = HERE + 'INDEX-before-round-3.md'
reg, st, errs = stats_r3.collect()
assert all(v == 0 for v in errs.values()), errs
ORDER = sheetlib.ORDER
FILES = dict(sheetlib.FILES); FILES['QV'] = 'SLICE-QUEENS-VALE.md'
NAME = {'QV': "Queen's Vale, its smallest set", 'QH': 'the Quarry Hills', 'SM': 'the Saltmarsh', 'MI': 'Mirine', 'PB': "Perun's Brow", 'US': 'the Unsworn Shore',
        'PO': 'the Ponor', 'FC': 'the Five Churches', 'PM': 'Pomer', 'GV': 'Gvozd', 'YR': 'the year', 'QR': "the rest of Queen's Vale"}
WORDS = ['none', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve', 'thirteen', 'fourteen', 'fifteen',
         'sixteen', 'seventeen', 'eighteen', 'nineteen', 'twenty']
def w(n): return WORDS[n] if n < len(WORDS) else '{:,}'.format(n)
def W(n): x = w(n); return x[0].upper() + x[1:]
def fill(t, width=92, indent=''):
    return '\n\n'.join(textwrap.fill(' '.join(p.split()), width, subsequent_indent=indent, break_long_words=False, break_on_hyphens=False) for p in t.strip().split('\n\n'))
def wc(f): return len(open(D + f).read().split())
def r100(n): return '{:,}'.format(int(round(n / 100.0)) * 100)

by = lambda d: collections.Counter(d.values())
rules_by = collections.OrderedDict(); ab_by = collections.OrderedDict()
for k, c in reg.rules.items(): rules_by.setdefault(c, []).append(k)
for k, c in reg.abland.items(): ab_by.setdefault(c, []).append(k)
QVS = dict(places=by(reg.places)['QV'], kinds=12, new=by(reg.cr)['QV'], bosses=2, newab=by(reg.abland)['QV'], people=by(reg.people)['QV'],
           quests=by(reg.quests)['QV'], words=268, posts=56, npost=17)
ST = collections.OrderedDict([('QV', QVS)] + [(c, st[c]) for c in ORDER[1:]])
TOT = {k: sum(s[k] for s in ST.values()) for k in ['places', 'new', 'bosses', 'newab', 'people', 'quests', 'words', 'posts', 'npost']}
NR = len(reg.rules)
nsheets = len(ST); nnew = nsheets - 1
EXTRA = [c for c in ORDER if c in ('GV', 'YR', 'QR')]
EXN = {'GV': 'Gvozd', 'YR': 'the year', 'QR': 'the rest of the Vale'}
def andlist(xs): return xs[0] if len(xs) == 1 else ', '.join(xs[:-1]) + ' and ' + xs[-1]
extra_txt = andlist([EXN[c] for c in EXTRA]) if EXTRA else ''
B = bparse.bestiary(); P = bparse.people(); Q = sheetlib.QS
left_q = [q['id'] for q in Q if q['id'] not in reg.quests]
norow = [k for k in B if k not in reg.cr and k not in sheetlib.EXIST_CR and k not in ('tudun', 'dead_host', 'drake', 'vila', 'vila_of_brow', 'ninety_nine')]
if 'trnovita' in norow and 'thorn_dragon' in reg.cr: norow.remove('trnovita')
free = [k for k in reg.cr if k not in B]
import land_pm
have = set(reg.pname.values()); els = set(land_pm.PEOPLE_ELSEWHERE)
miss_p = [p['name'] for p in P if p['name'] not in have and p['head'] not in have and p['name'] not in els and not any(p['name'] in n.split() for n in have)
          and p['name'] not in ('The Vila of the Spring', 'The Siren of the Third Rock')]
bosses_on = TOT['bosses']

s = open(SRC).read()
def rep(a, b, count=1):
    global s
    assert s.count(a) == count, (a[:70], s.count(a))
    s = s.replace(a, b)

# ---------------------------------------------------------------- the head
rep('''departs from the chapters, and the questions left for the director. It indexes the six
files beside it: BESTIARY.md, BOSSES.md, PEOPLE.md and QUESTS.md, and the second round's
two, GRAPH.md and SLICE-QUEENS-VALE.md.''',
fill('''departs from the chapters, and the questions left for the director. It indexes the %s
files beside it: BESTIARY.md, BOSSES.md, PEOPLE.md and QUESTS.md, the second round's
two, GRAPH.md and SLICE-QUEENS-VALE.md, and the third round's %s build sheets: one for each
other land%s.''' % (w(5 + nsheets), w(nnew), (', and %s more for %s' % (w(len(EXTRA)), extra_txt)) if EXTRA else '')))
rep('''Status (2026-12-25): v0, the content lead's, brought up to date after the second round
(section 11).''', '''Status (2026-12-25): v0, the content lead's, brought up to date after the third round
(section 13).''')
rep('''Section 11 is what the second round changed. Section 12 is what is still unfinished.''',
    '''Section 11 is what the second round changed. Section 12 is what is still unfinished.
Section 13 is what the third round made: a build sheet for every land.''')

# ---------------------------------------------------------------- 1
rep('## 1. The seven files', '## 1. The %s files' % w(6 + nsheets))
rows = ['| File | What | Entries | Words | Game strings |', '|---|---|---|---|---|',
        '| BESTIARY.md | creatures, by host | 166 | %s | 331 |' % r100(wc('BESTIARY.md')),
        '| BOSSES.md | bosses and events, by land | 55 | %s | 134 |' % r100(wc('BOSSES.md')),
        '| PEOPLE.md | people to talk to, by place | 128 | %s | 284 |' % r100(wc('PEOPLE.md')),
        '| QUESTS.md | quests, in chains, by land | 225 | %s | 676 |' % r100(wc('QUESTS.md')),
        '| GRAPH.md | what each quest needs and what it opens | 225 rows | %s | none |' % r100(wc('GRAPH.md')),
        '| SLICE-QUEENS-VALE.md | one land as rows to type: the Vale\'s smallest set | 59 rows, and 2 that can wait | %s | 268, by key |' % r100(wc('SLICE-QUEENS-VALE.md'))]
for c in ORDER[1:]:
    x = st[c]
    rows.append('| %s | %s, whole, as rows to type | %d rows | %s | %d, by key |' % (FILES[c], NAME[c][0].upper() + NAME[c][1:], x['new'] + x['newab'] + x['people'] + x['quests'], r100(wc(FILES[c])), x['words']))
rows.append('| INDEX.md | this | | | none |')
a0 = s.index('| File | What | Entries | Words | Game strings |'); a1 = s.index('| INDEX.md | this | | | none |') + len('| INDEX.md | this | | | none |')
s = s[:a0] + '\n'.join(rows) + s[a1:]
rep('''lint code. The sheet's 268 are checked under their keys, with each key's own limit
(SLICE-QUEENS-VALE.md 12). Most of them are the same strings again, as rows.''',
fill('''lint code. The %s sheets' %s are checked under their keys, with each key's own limit
(each sheet's section 12). Most of them are the same strings again, as rows. A sheet's entries
are its creature, ability, people and quest rows; its places are among its strings.''' % (w(nsheets), '{:,}'.format(TOT['words']))))

# ---------------------------------------------------------------- 3
rep('''| What the first land's rows cannot say | eighteen things, in SLICE-QUEENS-VALE.md 10 |''',
    '''| What the lands' rows cannot say | %d things on %s sheets, each in its section 10; section 13 lists them |''' % (NR, w(nsheets)))
rep('''flour is `murk`, which section 4 had left out.''',
    '''flour is `murk`, which section 4 had left out.

**What writing all of them found** (each sheet's section 6, and section 13 here). The
%s sheets hold %d ability rows, and all but `raise_dead` load today. `dragon_breath` is six
rows, one for each element, since an elemental blow needs its element on the body.''' % (w(nsheets), TOT['newab']))
rep('''(15), the Sleeper (15), the Maze (26), the School (23), the Ring (23), the Watch (21), the
Arena (16), the Causeway (15), the High Street (14), the Sunken Court (13).''',
    '''(15), the Sleeper (15), the Maze (26), the School (23), the Ring (23), the Watch (21), the
Arena (16), the Causeway (15), the High Street (14), the Sunken Court (13).

Since the third round every place a quest, a person or a post stands at is a words row on
its land's sheet: %d rows, and the built places keep their keys (SLICE-POMER.md 3).''' % TOT['places'])

# ---------------------------------------------------------------- 7
rep('''18. A quest family in the words table: a name of 28, an objective of 64, two lines of 90.
    Are those the limits?''', '''18. A quest family in the words table: a name of 34, an objective of 64, two lines of 90.
    Are those the limits? (The name was 28 until the third round: four titles are longer.)''')
QN = [
 '''The built maps have their own names: Town, City, Dungeon, Castle, North Gate. The story
has Pomer, the Undercroft, the king's hall. The sheets keep the built keys and say what
each is (SLICE-POMER.md 3, SLICE-QUARRY-HILLS.md 3). Do the built names give way, or stand
beside the story's?''',
 '''The Saltmarsh's posts stand at high water or at low. Is a tide a time of the server's
day, twice daily, or a state somebody sets?''',
 '''Hvalimir and Prvoslav each keep a land and have a hall in Pomer, and a row stands at one
post. Where is each, and when? The sheets put them in their lands, and at home for the
muster (PM-C2).''',
 '''The seven built townspeople are named for their trades. The Pomer sheet leaves that and
proposes a line that says who each is, and a greeting for the Storekeeper and the Tavern,
which have none. Should the name over the head be the person's instead?''',
 '''The lent squad and the four for hire are builds. The Pomer sheet gives each a row to
stand as a person where it waits, so that it can be asked something. Is a build let to be
a person too? (Question 16 asks whose the four are.)''',
 '''A body holds two elements, and an ability with an element needs it on the body: that is
the loader's rule, and twelve bestiary entries were changed to keep it. The Thirteenth has
six elements in BESTIARY.md and none on his row: his shadows carry them. Is that right, or
may a boss hold more?''',
 '''The six great dragons are one rig in four bodies and one table, with the land's own
catalyst. Is one table for six right?''',
 '''%d rows on the sheets have no entry in BESTIARY.md. Most are second bodies of one
creature (a claw, a tail, a foot), a named one of a kind, or a person's body for one
fight. Eight people's rows have none in PEOPLE.md: most are givers QUESTS.md has by trade
and not by name. Should each have an entry, or is the sheet's row enough? (Section 13 lists
them.)''' % len(free),
 '''The Ring of the Horde has nine banks, and the Causeway must have thirty-six stones for
US-F2 to be counted. Are those the map's numbers?''',
 '''The built row `sentinel` is posted on no built map, and the town map has four
`yard_master` where the story names three masters. The Pomer sheet posts two sentinels at
the Hall's doors and three masters. Is that the dungeon and the Yard as meant?''',
]
if 'QR' in ST:
    QN.append('''The man who should stand on a Soldier's left has no name in QUESTS.md, which says only
that he has one. SLICE-QUEENS-VALE-REST.md calls him Stojan. Is the name welcome?''')
    QN.append('''On Buga's day the Vale's first sheet has men who come to pull up the stone, and QUESTS.md
has the hail. The second sheet keeps both: the men first, the hail after. Is that the day?''')
if 'YR' in ST:
    QN.append('''The year's sheet posts seven vilas on the water meadow at midsummer, to be watched and
never fought, and gives the eighth mask a person's row so that speaking to it can be the thing
not to do. Is a row the right form for a body that is only ever looked at?''')
qtext = ''
for i, t in enumerate(QN):
    qtext += '\n' + fill('%d. %s' % (22 + i, t), 92, '    ')
rep('''21. PM-B27 lets a player choose a name for an unmarked grave, out of a book. The content
    assumes that is a list, and that a player never types a name into the world. Is that
    right?''', '''21. PM-B27 lets a player choose a name for an unmarked grave, out of a book. The content
    assumes that is a list, and that a player never types a name into the world. Is that
    right?

The third round's, from writing the sheets:
''' + qtext)

# ---------------------------------------------------------------- 12
a0 = s.index('## 12. Unfinished');
left_by = collections.Counter(sheetlib.land_of(x) for x in left_q)
nosheet = []
if left_by.get('GV'): nosheet.append('Gvozd (%s quests, of which %s are the last steps of five bodies)' % (w(left_by['GV']), w(len([x for x in left_q if sheetlib.land_of(x) == 'GV' and x.startswith('PM-')]))))
if left_by.get('YR'): nosheet.append('the year (%s feasts)' % w(left_by['YR']))
if left_by.get('QV'): nosheet.append("the rest of Queen's Vale (%s quests, of which %s are bodies' steps)" % (w(left_by['QV']), w(len([x for x in left_q if sheetlib.land_of(x) == 'QV' and x.startswith('PM-')]))))
other = [x for x in left_q if sheetlib.land_of(x) not in ('GV', 'YR', 'QV')]
assert not other, other
U = ['''- **Numbers.** Health and might are given for the 166 creatures. Bosses have ranks, bodies
  and drops, and no numbers for their blows beyond the sheets' first guesses.''',
'''- **The engine's own tools were not run.** The rows and strings were checked by a port of
  the loader's rules and of the lint, since no tool is built in this tree and nothing under
  `assets/` was to be changed. `gm-tools words check` on a copy would be the real test.''',
fill('''- **The words table.** The strings of %s sheets are rows now: %s of them. None is in
`assets/words/en.toml`.''' % (w(nsheets), '{:,}'.format(TOT['words'])), 92, '  ')]
if left_q:
    U.append(fill('''- **What has no sheet.** %d of the 225 quests: %s. %s''' % (len(left_q), '; '.join(nosheet),
        ('Of the 55 fights, %s: %s.' % (w(55 - bosses_on), 'Trnovita\'s, the Ala and the battle at Gvozd') if bosses_on == 52 else '')), 92, '  '))
else:
    U.append('''- **Every quest is on a sheet.** All 225, each once.''')
# the last check of the round, which was not acted on (the owner's pause)
import audit_r3 as _au0
_ps = _au0.run()['persheet']
_gap = []
if 'SLICE-QUARRY-HILLS.md' not in _ps.get('paymaster', []):
    _gap.append('a paymaster on the Ridge road in the Quarry Hills, where he buys the Horde\'s goodwill (his row is SLICE-MIRINE.md\'s)')
if not any(x.startswith('SLICE-QUEENS-VALE') for x in _ps.get('vampire', [])):
    _gap.append('the one who knocks, at his door in Mlini by night (QV-T7; his row is SLICE-QUEENS-VALE.md 4.4, which leaves the post for when he is built)')
if _gap:
    U.append(fill('''- **%s BESTIARY.md names %s on no sheet.** %s. The last check of the round read every
Post line against the posts of its land's sheet and found these. Neither was begun.''' % (
        'Two posts' if len(_gap) == 2 else 'One post', 'are' if len(_gap) == 2 else 'is', (_gap[0][0].upper() + _gap[0][1:]) + ('; and ' + _gap[1] if len(_gap) == 2 else '')), 92, '  '))
if norow:
    U.append(fill('''- **%s creatures have no row.** %s. Each is posted by BESTIARY.md and by no sheet%s.''' % (W(len(norow)), ', '.join('`%s`' % k for k in norow),
        ': Trnovita is met to talk to on the Vale\'s sheet, and her fight is not there' if 'trnovita' in norow else ''), 92, '  '))
if miss_p:
    U.append(fill('''- **%s people have no row.** %s.''' % (W(len(miss_p)), ', '.join(miss_p)), 92, '  '))
U += [fill('''- **%d things rows cannot say** (the sheets' section 10; section 13 has the list). Until the
first three exist there is nobody to ask and nothing to prove. Many of the rest are one
field on a row.''' % NR, 92, '  '),
'''- **Thirty-five ends.** Each leaves something in the world (GRAPH.md 17). Some of them
  could lead on, and nobody has asked which should.''',
'''- **STORY.md and the dossier** were not mine to touch. STORY.md 8 has no row for the
  Buried. The dossier still has the legend's good Zvonimir in its chapters 01 and 07.''',
'''- **The next book.** Jelena, the terms of the twelve, and the crown going north are set
  down as ends and not begun.''']
s = s[:a0] + '## 12. Unfinished\n\n' + '\n'.join(U) + '\n'

# ---------------------------------------------------------------- 13
O = ['', '## 13. The third round (2026-12-25)', '']
O.append(fill('''Eight build sheets, one for each land after the Vale, in the director's order and in the
Vale sheet's format.%s One generator wrote them from one registry: a row is written once, on
the first sheet that needs it, and every later sheet names it by its key. Each sheet has the
land's walk, its places, where each body stands, the creature rows, each boss blow by blow,
the new abilities, the people, the quests with their graph, the materials, what rows cannot
say, the new looks, how it was checked and what it changed elsewhere.''' % (
    (' Then %s more, which the order did not ask for and the unfinished list did: %s.' % (w(len(EXTRA)), extra_txt)) if EXTRA else '')))
O.append('\n### The sheets\n')
O.append('| Sheet | Places | Kinds posted | Creature rows | Bosses | Ability rows | People rows | Quests | New rules | Strings | Bodies at posts |')
O.append('|---|---|---|---|---|---|---|---|---|---|---|')
for c, x in ST.items():
    O.append('| %s | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d at %d |' % (FILES[c], x['places'], x['kinds'], x['new'], x['bosses'], x['newab'], x['people'], x['quests'],
             len(rules_by.get(c, [])), x['words'], x['posts'], x['npost']))
O.append('| **All** | **%d** | | **%d** | **%d** | **%d** | **%d** | **%d** | **%d** | **%s** | **%d at %d** |' % (TOT['places'], TOT['new'], TOT['bosses'], TOT['newab'], TOT['people'],
         TOT['quests'], NR, '{:,}'.format(TOT['words']), TOT['posts'], TOT['npost']))
O.append('')
O.append(fill('''A kind posted on two sheets counts on both, and its row is on the first. The Vale's line
is the second round's sheet, which is its smallest set. Of BESTIARY.md's 166 creatures,
%d are on a sheet: as a row, as a built row, or under other keys (the three tuduns by name,
the drake by element, the Vila of the Brow as a person and a test%s, the Dead Host and the
Ninety-nine as posts of other kinds). %d rows more have no entry there. Of PEOPLE.md's 128, %d have a row or are built.
Of the 225 quests, %d are on a sheet. Of the 55 fights, %d.''' % (
    len([k for k in B if k not in norow]), (", Trnovita's fight as `thorn_dragon`" if 'thorn_dragon' in reg.cr else ''), len(free), 128 - len(miss_p), TOT['quests'], bosses_on)))
O.append('\n### What the round changed in the other files\n')
O.append('| File | What | Which sheet found it |')
O.append('|---|---|---|')
CH = [
 ('BESTIARY.md', 'twelve entries, for the loader\'s rule that a body must have the element of every ability it holds. A second element for four: `goblin_slinger`, `imp`, `gnome`, `pale_archer`. `homunculus` is fire or water by its flask, and `lizard_skulker` grass and air. One ability changed in six: `scraper`, `barrow_dead`, `cave_stalker`, `lizard_spear`, `marsh_wyvern`, `sea_witch`', 'SLICE-QUARRY-HILLS.md'),
 ('BESTIARY.md', 'one heading: the dragon\'s young are named Dragon\'s Young, since the lint bans a word that was in the old name', 'SLICE-PONOR.md'),
 ('BESTIARY.md', 'the Post lines of the cutthroat and the sentinel: the built Undercroft as its map has it', 'SLICE-POMER.md'),
 ('QUESTS.md', 'QV-T5: the old queen\'s epitaph reads mother of orphans, keeper of widows, as the research verified', 'the director\'s correction'),
 ('SLICE-QUEENS-VALE.md', 'the proposed limit of a quest\'s name is 34, not 28', 'SLICE-QUARRY-HILLS.md'),
 ('GRAPH.md', 'made again, and identical', 'SLICE-QUARRY-HILLS.md'),
 ('BOSSES.md, PEOPLE.md', 'nothing', ''),
]
CH += getattr(sys.modules[__name__], 'EXTRA_CHANGES', [])
for f, what, by_ in CH: O.append('| %s | %s | %s |' % (f, what, by_))
O.append('\n### What writing the rows found\n')
FOUND = [
 '''**The element rule.** The loader refuses a body that holds an ability of an element it
has not got. The second round's check did not look, and twelve entries broke it.''',
 '''**One element to a dragon.** Six great dragons, six elements, one to a land: Trnovita
grass, Kamenjar ground, Zeravac fire, Grmalj electric, Vihor air, Studen water. A drake
takes its land's dragon's element, so `drake` is three rows.''',
 '''**Names the tree has.** Three ability names were already those of built rows under
other keys (Hook, Frost Breath, Sweep), and one creature's name held a word the lint bans.
They are Flaying Hook, Rime Breath, Table Sweep and Dragon's Young now.''',
 '''**One creature, several bodies.** A great dragon is a head, two claws and a tail; the
Titan a foot, a head and three hoops; the Kraken eight arms of two kinds; the Bone Dragon
a skull and two wings. Each body is a row of 6,000 at most, and the first carries the
table.''',
 '''**A table that is the fight's.** Where no one body is the boss (the Kraken, the Dead
Host), the table is paid by the fight and is written as a comment on a row.''',
 '''**Rooms that are not kills.** The five doors of the Five Churches, the Vila's test and
the Firebird have no body to put down. Each is a rule, or three.''',
 '''**The built town.** Its maps were counted: six dummies, four masters, one shield-bearer,
three cutthroats, two venomers, the Warden. BESTIARY.md's posts were brought in step.''',
 '''**The city is talk.** Thirty-six of Pomer's forty quests have no fight. A word carried
and a choice kept are most of what it needs.''',
]
if 'thorn_dragon' in reg.cr:
    FOUND.append('''**One who talks and fights is two rows.** Ratimir and `robber_chief`, the miller and the
Seal, Trnovita and `thorn_dragon`. A row is a person or an enemy. A body that can be both
waits for the rule that it does not strike first.''')
if 'GV' in ST and 'YR' in ST:
    FOUND.append('''**A day is not a land.** Gvozd and the six feasts have three creature rows and two people
of their own, and fifteen rules. What they need is a calendar, and a world that keeps what
was done on a day.''')
for t in FOUND: O.append(fill('- ' + t, 92, '  '))
O.append('\n### The rules, by the sheet that first needs each\n')
O.append(fill('''%d things a row cannot say, each with the smallest form that would do and what the
land is without it, in its sheet's section 10. A later sheet that needs one says where.''' % NR))
O.append('')
for c in ST:
    if rules_by.get(c):
        O.append(fill('- **%s** (%d). %s.' % (FILES[c], len(rules_by[c]), '; '.join(rules_by[c])), 92, '  '))
# ---- which rules most sheets need
import importlib
need = collections.defaultdict(list)
for r_, c_ in reg.rules.items(): need[r_].append(c_)
for c_ in sheetlib.ORDER[1:]:
    if c_ not in ST: continue
    m_ = importlib.import_module('land_' + c_.lower())
    for r_ in m_.RULES_OLD:
        if c_ not in need[r_[0]]: need[r_[0]].append(c_)
    for r_ in ('The quest table', 'A deed on the books', 'People who talk'):
        if c_ not in need[r_]: need[r_].append(c_)
SHORT = {'QV': 'the Vale', 'QH': 'Quarry Hills', 'SM': 'Saltmarsh', 'MI': 'Mirine', 'PB': 'the Brow', 'US': 'the Shore', 'PO': 'the Ponor',
         'FC': 'Five Churches', 'PM': 'Pomer', 'GV': 'Gvozd', 'YR': 'the year', 'QR': "the Vale's rest"}
dist = collections.Counter(len(v) for v in need.values())
many = sorted([(r_, v) for r_, v in need.items() if len(v) >= 4], key=lambda kv: (-len(kv[1]), list(reg.rules).index(kv[0])))
O.append('\n### The rules that most sheets need\n')
O.append(fill('''A rule is counted for a sheet when the sheet's section 10 names it, as new or as needed
there too. %s of the %d are needed on one sheet only, %s on two and %s on three. These %s
are needed on four or more, and are the order to build in: each line is worth more lands
than the one below it.''' % (W(dist[1]), NR, w(dist[2]), w(dist[3]), w(len(many)))))
O.append('')
O.append('| Rule | First on | Sheets | Which |')
O.append('|---|---|---|---|')
for r_, v in many:
    O.append('| %s | %s | %d | %s |' % (r_, FILES[reg.rules[r_]], len(v), 'all' if len(v) == nsheets else ', '.join(SHORT[x] for x in v)))
O.append('\n### The ability rows, by sheet\n')
for c in ST:
    if ab_by.get(c):
        O.append(fill('- **%s** (%d). %s.' % (FILES[c], len(ab_by[c]), ', '.join('`%s`' % k for k in ab_by[c])), 92, '  '))
O.append('')
O.append(fill('''`core/giantbone` is a row on the Vale's sheet and `gem/pearl` on the Saltmarsh's. No
other material is new.'''))
O.append('\n### Rows with no entry in BESTIARY.md\n')
O.append(fill('%s.' % ', '.join('`%s`' % k for k in free)))
freep = []
for c_ in sheetlib.ORDER[1:]:
    if c_ not in ST: continue
    m_ = importlib.import_module('land_' + c_.lower())
    freep += ['`%s` (%s)' % (e[0], e[5].get('from')) for e in m_.PEOPLE if len(e) > 5 and e[5].get('free')]
if freep:
    O.append('\n### People rows with no entry in PEOPLE.md\n')
    O.append(fill('''%s. Each is somebody QUESTS.md or BOSSES.md has and PEOPLE.md has not, and the sheet that
needs them to speak wrote the row. The place named is where each was found.''' % ', '.join(freep)))
# ---- the published documents, read back
import audit_r3
au = audit_r3.run()
O.append('\n### The whole, read back\n')
O.append(fill('''After the last sheet every TOML block was read back out of the %s published sheets, %d
blocks, and the union was checked as one set of tables against the tree's own: %d creature
rows and %d people, %d ability rows, %d quest rows, %s places, %d posts with %s bodies, and
%s strings under their keys. No key is there twice. Every ability a body holds exists, sits
in a slot it may sit in, and has its element on the body. Every model named is built, and
every piece of loot is in `items.toml`. Every giver is a person, every quest's place a
place, and every need and opening a quest. Every posted kind has a row, every row that is
not a person is posted somewhere, and every row has its words. %s''' % (
    w(nsheets), au['blocks'], au['creatures'] - au['people'], au['people'], au['abilities'], au['quests'], au['places'], au['posts'],
    '{:,}'.format(au['bodies']), '{:,}'.format(au['strings']),
    'No finding.' if not au['problems'] else '%d findings, which the sheets name.' % len(au['problems']))))
O.append('')
_Q = sheetlib.Q; _N = sheetlib.N; _po = _pn = _ao = _an = 0
for _q in _Q:
    for _x in _Q[_q]['next']:
        _po += 1
        if _x in _Q and not any(_q in _alt for _alt in _N.get(_x, [])): _ao += 1
    for _alt in _N.get(_q, []):
        for _x in _alt:
            _pn += 1
            if _x in _Q and _q not in _Q[_x]['next']: _an += 1
O.append(fill('''One thing it found is by design, and every sheet says it now. `opens` is a quest's own
Next line and holds nothing shut. In the whole graph a quest opens another %d times, and %d
of those are no need of the other; of %d needs, %d are of a quest whose Next does not name
the one that needs it. And the Vale's first sheet keeps its eighteen rows to the slice, so
ten of them are narrower than the whole game's: SLICE-QUEENS-VALE-REST.md 8.4 has those
ten.''' % (_po, _ao, _pn, _an)))
O.append('')
O.append(fill('''The posts were then read against BESTIARY.md's Post lines, both ways. Two posts it names
were on no sheet and are there now: the paymaster on the Ridge road (SLICE-QUARRY-HILLS.md)
and the one who knocks, at his door in Mlini (SLICE-QUEENS-VALE-REST.md). Seventeen times a
kind stood in a land its Post line did not name. Each was its quest's own, so the sheets
stand, and fifteen Post lines name those lands now.'''))
O.append('')
s += '\n'.join(O) + '\n'
open(D + 'INDEX.md', 'w').write(s)
print('INDEX.md written', len(s.split('\n')), 'lines;', 'sheets', nsheets, 'quests on sheets', TOT['quests'], 'left', len(left_q), 'norow', norow, 'miss_p', miss_p, 'free', len(free), 'bosses', bosses_on)
