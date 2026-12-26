import sys, re, tomllib, collections
from slice_data import *
from slice_check import *
from qparse import load
from paths import CONTENT as D
qs=load(); Q={q['id']:q for q in qs}
qtext=open(D+'QUESTS.md',encoding='utf-8').read()
def said(qid):
    m=re.search(r'^### '+re.escape(qid)+r' .*?^- \*\*Said\.\*\* "([^"]*)" · "([^"]*)"', qtext, re.S|re.M)
    return m.group(1), m.group(2)
errs=[]
# ---- abilities
new_ab=tomllib.loads(ABILITIES)['ability']; opt_ab=tomllib.loads(ABILITIES_OPTIONAL)['ability']
known=dict(EXIST_AB)
for a in new_ab+opt_ab:
    if a['key'] in EXIST_AB: errs.append('ability key exists: '+a['key'])
    known[a['key']]=a
for a in new_ab+opt_ab: chk_ability(a, known, errs)
exist_names={v['name'] for v in EN['ability'].values()}
names=[n for _,n,_ in ABILITY_WORDS+ABILITY_WORDS_OPTIONAL]
for n in names:
    if n in exist_names or names.count(n)>1: errs.append('ability name taken: '+n)
# every new ability row has words and the reverse
rowkeys={a['key'] for a in new_ab}|{'raise_dead'}
if rowkeys!={k for k,_,_ in ABILITY_WORDS}: errs.append('ability rows and words differ: %s'%(rowkeys^{k for k,_,_ in ABILITY_WORDS}))
# ---- creatures
new_cr=tomllib.loads(CREATURES)['creature']; opt_cr=tomllib.loads(CREATURES_OPTIONAL)['creature']
for c in new_cr+opt_cr:
    if c['key'] in EXIST_CR: errs.append('creature key exists: '+c['key'])
    chk_creature(c, known, errs)
if {c['key'] for c in new_cr}!={k for k,*_ in CREATURE_WORDS}: errs.append('creature rows and words differ')
exist_cnames={v['name'] for v in EN['creature'].values()}
cn=[x[1] for x in CREATURE_WORDS+CREATURE_WORDS_OPTIONAL]
for n in cn:
    if n in exist_cnames or cn.count(n)>1: errs.append('creature name taken: '+n)
# ---- people rows
STAND=['keeper','outfitter','quartermaster','armourer','weaponsmith','smith']
people_rows=[]
for i,(key,name,a,line,hello,prompt,where,scale) in enumerate(PEOPLE):
    row=['[[creature]]','key = "%s"'%key,'name = "%s"'%name]
    if key=='trnovita': row.append('scale = 3.0                    # no model: a dragon, new (section 11)')
    else:
        row.append('model = "%s"'%STAND[i%len(STAND)])
        if scale!=1.0: row.append('scale = %s'%scale)
    row+=['holds = ""','frame = "striker"','aspects = []','attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }','health = 100','primary = "fists"','secondary = "kick"','sight = 0','leash = 0','still = true','npc = true','role = "%s"'%key]
    people_rows.append('\n'.join(row))
PEOPLE_TOML='\n\n'.join(people_rows)
for c in tomllib.loads(PEOPLE_TOML)['creature']:
    if c['key'] in EXIST_CR: errs.append('creature key exists: '+c['key'])
    chk_creature(c, known, errs)
allkeys=[c['key'] for c in new_cr+opt_cr]+[p[0] for p in PEOPLE]
if len(set(allkeys))!=len(allkeys): errs.append('duplicate creature keys among the new rows')
# ---- material
mat=tomllib.loads(MATERIAL)['material'][0]
if mat['id'] in MATS: errs.append('material exists')
# with the material in, the Seal's top list may name it
# ---- words entries
entries=[]
for k,n,the,line in PLACES: entries+=[('place.%s.name'%k,n),('place.%s.the'%k,the),('place.%s.line'%k,line)]
for k,n,a,line,tip in CREATURE_WORDS+CREATURE_WORDS_OPTIONAL: entries+=[('creature.%s.name'%k,n),('creature.%s.a'%k,a),('creature.%s.line'%k,line),('creature.%s.tip'%k,tip)]
for k,n,line in ABILITY_WORDS+ABILITY_WORDS_OPTIONAL: entries+=[('ability.%s.name'%k,n),('ability.%s.line'%k,line)]
for k,n,a,line,hello,prompt,where,scale in PEOPLE: entries+=[('person.%s.name'%k,n),('person.%s.a'%k,a),('person.%s.line'%k,line),('person.%s.hello'%k,hello),('person.%s.prompt'%k,prompt)]
for k,n,line in MATERIAL_WORDS: entries+=[('material.%s.name'%k,n),('material.%s.line'%k,line)]
QLIM={'quest.*.name':34,'quest.*.do':64,'quest.*.said':90,'quest.*.said_done':90}
qwords=[]
for qid,giver,place,needs,night,coin in QUESTS:
    q=Q[qid]; k=qid.lower().replace('-','_'); g,dn=said(qid)
    do=SLICE_DO.get(qid,q['obj'])
    qwords.append((k,q['title'],do,g,dn))
    entries+=[('quest.%s.name'%k,q['title']),('quest.%s.do'%k,do),('quest.%s.said'%k,g),('quest.%s.said_done'%k,dn)]
bad=lint_words(entries, QLIM)
for k,p,t in bad: errs.append('words %s: %s: %s'%(k,'; '.join(p),t))
# place name limit is in lint.toml (20); person name: keep to 20 as well
for k,n,*_ in PEOPLE:
    if len(n)>20: errs.append('person name long: '+n)
# digits in lines that should have none
for k,t in entries:
    if (k.endswith('.line') or k.endswith('.tip')) and re.search(r'\d',t): errs.append('a number in '+k)
# ---- quests: needs inside the slice, people and places exist
ids=[x[0] for x in QUESTS]; pk={p[0] for p in PEOPLE}; plk={p[0] for p in PLACES}|set(EN['place'].keys())
for qid,giver,place,needs,night,coin in QUESTS:
    if giver not in pk: errs.append('%s: giver %s'%(qid,giver))
    if place not in plk: errs.append('%s: place %s'%(qid,place))
    for alt in needs:
        if not any(x in ids for x in alt): errs.append('%s: need %s is outside the slice'%(qid,alt))
# the slice's needs must agree with the graph's
from graph_data import parse_needs
N,T=parse_needs()
for qid,giver,place,needs,night,coin in QUESTS:
    g=[sorted(x) for x in N.get(qid,[])]
    mine=[sorted(x) for x in needs]
    if qid=='PM-C4': g=[[x for x in alt if x in ids] for alt in g]
    if sorted(g)!=sorted(mine): errs.append('%s: the graph says %s, the sheet %s'%(qid,g,mine))
# ---- posts
ck=set(EXIST_CR)|{c['key'] for c in new_cr+opt_cr}
posts=0; percre=collections.Counter()
for place,enc,what,when,why in POSTS:
    for part in what.split(', '):
        key,n=part.rsplit(' ',1)
        if key not in ck: errs.append('post: unknown creature '+key)
        posts+=int(n); percre[key]+=int(n)
print('errors',len(errs))
for e in errs: print('  ',e)
print('abilities',len(new_ab),'+',len(opt_ab),'creatures',len(new_cr),'+',len(opt_cr),'people',len(PEOPLE),'places',len(PLACES),'quests',len(QUESTS),'words entries',len(entries),'posts',posts,len(POSTS))
print(dict(percre))
if errs and '--force' not in sys.argv: sys.exit(1)

# ================= emit =================
def code(t): return '```toml\n'+t.strip('\n')+'\n```\n'
def words_block(rows, fam, fields):
    out=[]
    for r in rows:
        key=r[0]
        hdr='[%s.%s]'%(fam,key) if '/' not in key else '[%s."%s"]'%(fam,key)
        out.append(hdr)
        for f,v in zip(fields,r[1:]): out.append('%s = "%s"'%(f,v))
        out.append('')
    return code('\n'.join(out))
O=[]
O.append('''# The Queen's Vale slice (story content 7, v0)

The smallest set of INDEX.md 4 as a build sheet: every row a builder would add to make one
land playable, in the engine's own formats. Creature rows as `assets/content/creatures.toml`
has them, ability rows as `abilities.toml`, words as `assets/words/en.toml`, and the posts as
a map places them. BESTIARY.md, BOSSES.md, PEOPLE.md and QUESTS.md say what each thing is;
this file says what to type.

Status (2026-12-25): v0, the content lead's, second round. **Proposals only.** Nothing under
`assets/` or `crates/` was changed, and none of this is built. The rows were checked against
the loader's rules and the words lint as section 12 says, by a port of those rules and not by
the tools themselves.

## 1. What is on the sheet

| | Count | Loads today | Waits for |
|---|---|---|---|
| Places | %d words rows | all | a map of the Vale (section 3) |
| Creatures | %d existing, %d new rows | all %d | three new rigs, nine new looks (section 11) |
| Bosses | 2, as 3 rows | all 3 | the rules of section 10 |
| New abilities | 9, in %d rows | %d rows | `raise_dead` waits for a verb; `rise_again` is a field of the body, not a row |
| People | %d rows, %d words rows | all | somebody to talk to: the quest table |
| Quests | %d | none | the quest table, which is new (section 8) |
| Material | 1 | no | a row in `items.toml` (section 9) |
| Posts | %d bodies at %d posts | all | the map |

**Loads today** means the row breaks no rule of the loader as it stands: every field is one
the table has, every ability is in its slot, every element is on the body that uses it.
Where a row wants something the table cannot say yet, that thing is a comment in the row and
a line in section 10, so the row still loads without it.

Three things on this sheet are not in INDEX.md 4 as it was written. Drawing the graph and
writing the rows found them, and section 13 lists them: two more quests and three more
people in Pomer, a ninth new ability, and a second row for the Seal.

The vampire of QV-T7 and his `blood_drink` are in 4.4 and are not counted above.

Everything else the Vale holds is on SLICE-QUEENS-VALE-REST.md, written in the third round:
ten more quests, the dragon's fight, the hail, and the posts this sheet leaves empty. Its
section 8.4 has the rows of this sheet's quests as they are in the whole game.
'''%(len(PLACES),3,len(new_cr)-3,len(new_cr)-3,len(new_ab)+1,len(new_ab),len(PEOPLE),len(PEOPLE),len(QUESTS),posts,len(POSTS)))
O.append('''## 2. The walk

What a character does in the slice, start to end. Every step is a quest of section 8.

1. **Pomer.** The Warden is down, which is built. The shield-bearer sends you for the
   royal shield (PM-C3). The cupbearer tells what he saw, and the chamberlain gives one
   name: the miller of the Vale (PM-C4). The Writer teaches the people's letters (PM-L1).
   The notary teaches the Latin ones (PM-C7).
2. **The stone.** The abbot ploughs round a boundary mark (QV-S1). Its feast was a
   family's, and one child is left, who does not speak (QV-S2). Bread and wine for the
   feast, and a boar (QV-S3).
3. **The Hand.** A marked sack goes to the Black Mill and comes back under a seal no
   miller owns (QV-H1). Nine graves, each cut on a new moon (QV-H2). By night into the
   mill for the ninth brother: sentinels, the loft, and Sadron under the bed-stone, who is
   ended by his name read from the hopper (QV-H3). Then the miller, and under him the wolf
   in the Jaw (QV-H4). The child asks if he is gone for good.
4. **The cup.** The first cup of the feast goes up the hawthorn hill to the dragon, who
   is paid and not fought (QV-S4).
5. **The feast.** The child says the words. Hirelings come to pull the stone up, three
   times. The stone speaks (QV-S5). That is one stone, and the Saltmarsh and Mirine open.
6. **Beside it.** A robber chief who wants his debt read (QV-T1). Wolves that are not on
   the Shepherd's list (QV-T3). A boy's hole in the long hill, a man of mud, and lice the
   size of dogs (QV-F1, QV-F3). The one who knocks (QV-T7), if the vampire is built.
''')
O.append('## 3. Places\n\nSeven places of the Vale, the land itself, the Jaw as a room players will hear named, and one\nplace in Pomer that is not built: the king\'s hall, where four of the slice\'s people stand.\nThe Writer is at the Bell Tower and the judge in the Square, which have rows already.\n\nThe words table has a row `place.monastery_valley` (Monastery Valley: a high valley beyond\nthe West Pass). If that valley is where the Vale is to be, its row is the one to rename, and\n`queens_vale` below is its new text. That is the director\'s to say (INDEX.md 7).\n')
O.append(words_block(PLACES,'place',['name','the','line']))
O.append('''The Black Mill is three rooms on one map: the grinding room, the cellar under the bed-stone,
and the Jaw below, reached by the trap. The loft is above the grinding room. The Sleeper and
the hawthorn hill are one hill seen from two sides: the head is by the mill, the ribs are
under the thorns.
''')
# posts
O.append('## 4. Creatures\n\n### 4.1 Where they stand\n\nA post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that\nshare a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second\npost of the same name.\n\n| Place | Encounter | Stands there | When | For |\n|---|---|---|---|---|')
for place,enc,what,when,why in POSTS:
    O.append('| %s | `%s` | %s | %s | %s |'%(place,enc,', '.join('`%s` × %s'%tuple(p.rsplit(' ',1)) for p in what.split(', ')),when,why))
import textwrap as _tw
O.append('\n'+_tw.fill('By kind: '+', '.join('`%s` %d'%(k,v) for k,v in sorted(percre.items(), key=lambda kv:-kv[1]))+'. The three built kinds are `cutthroat`, `sentinel` and `venomer`: they need no new row, only posts.', 94, break_long_words=False, break_on_hyphens=False)+'\n\n**When** is not something a post can say yet. Section 10 has the smallest form of it.\n')
O.append('### 4.2 The rows\n\nNine new kinds and the bosses\' three. Health is by rank (BESTIARY.md): I 40 to 70, II 100 to\n160, IV 300 to 600. Attributes are free for a creature (COMPANIONS.md 8.1), and these follow\nthe built ones: quick and thin for the infiltrators, heavy for what holds ground.\n\nThe table wants two weapon blows on every body. Where BESTIARY.md names one, the row adds\nthe nearest second: the wolf rakes as well as bites, the boar bites as well as gores, a\nman with a bow has a boot or a knife.\n')
O.append(code(CREATURES))
O.append('### 4.3 Their words\n\nThe lines and tips are BESTIARY.md\'s, unchanged. The Miller\'s are new, since his row is.\n')
O.append(words_block(CREATURE_WORDS,'creature',['name','a','line','tip']))
O.append("### 4.4 The thirteenth, if the one who knocks is built\n\nQV-T7 is among the eighteen quests, and INDEX.md 4 says it can wait: it wants one more kind\nand one more ability. They are here and are counted nowhere above. He stands at one door of\nMlini by night, in an encounter of his own, `knock`. His grave is a spot on the map with no\ngrass on it, and staking it is a deed (section 10): until then he is whole again at it.\n")
O.append(code(CREATURES_OPTIONAL))
O.append(code(ABILITIES_OPTIONAL))
O.append(words_block(CREATURE_WORDS_OPTIONAL,'creature',['name','a','line','tip']))
O.append(words_block(ABILITY_WORDS_OPTIONAL,'ability',['name','line']))
O.append('''## 5. The two bosses

### 5.1 The Seal

BOSSES.md has the fight. Here is each blow of it as something to build.

| Blow | Shape | Built as | Waits for |
|---|---|---|---|
| Flour | the miller | `murk`, new: a cloud he throws and stands in | fire that bursts it (section 10) |
| The Stone | the miller | `hammer_sweep`, built: a wide swing of the mill-pick | the runner stone itself, which is the room's |
| Leap | the wolf | `leap`, built, then `bite` | teeth to stand behind: the room's |
| Howl | the wolf | `howl`, new | the lamps (section 10); alone, a mind never howls (section 6) |
| The Trough | the wolf | nothing yet | a rule: at a third he runs for it, and drinks unless held |
| Thorn | yours | `entangle` and every thorn blow, built | a rule: Rooted, he does not mend |

Two rows, `hand_seal_miller` and `hand_seal`, in two encounters, `mill` and `jaw`. The trap
between them opens when the first is cleared. Only the wolf drops, so the pieces fall once.
His table is BOSSES.md's: four pieces, coin 3. The top core is Giant Bone, a tooth of the
Sleeper, and until section 9's row is in the table the row says dragonbone.

### 5.2 Sadron

| Blow | Built as | Waits for |
|---|---|---|
| Raise | two `restless` posted with him from the start | `raise_dead`, which needs a verb (section 6) |
| Frost | `frost_nova`, built | nothing |
| Unsaying | `unsaying`, new: today it lands as Silenced | a status that takes one ability and leaves the rest |
| He sits down and stands again | nothing yet | `rises`, and the reading that ends it (section 10) |

One row, `kept`, in the encounter `sadron`. Until `rises` exists he is a fight that ends when
his health does, and the page in the hopper is only a thing to read. That is the part of
the slice most worth building early, because every Kept after him is beaten the same way.
''')
O.append('## 6. New abilities\n\nNine. Seven are rows that load today, and `claw` is three rows because it is a chain. One\nwaits for a verb. One is not an ability at all.\n\n| Key | Loads today | What today\'s row leaves out |\n|---|---|---|\n| `bite` | yes | nothing |\n| `claw`, `claw_2`, `claw_3` | yes | nothing |\n| `grasp` | yes | nothing: the hold is made of what there is |\n| `murk` | yes | not seeing out of the cloud, which is the client\'s |\n| `unsaying` | yes | it silences every spell, where the fight wants one ability taken |\n| `howl` | yes | the call: today the pack is only Quickened |\n| `horn_call` | yes | the call: today the pack under him is Quickened and in Fury |\n| `raise_dead` | no | the whole of it |\n| `rise_again` | not a row | it is a property of the body: `rises`, section 10 |\n\nNew rows go at the end of `abilities.toml`, since stored builds name abilities by their\nplace in it (`assets/content/README.md`). All are `creature = true`: no player build can\nslot them.\n\n**How a mind uses them.** A creature\'s mind reads an ability by its first verb (gm-ai,\n`KitPlan`). `bite`, `claw` and `grasp` are swings. `unsaying` and `murk` are aimed areas,\nand a mind sends an aimed area at the farthest body it sees, which is right for both.\n`howl` and `horn_call` are harmless bursts, and a mind fires one only with a packmate\ninside it. So a wolf howls in a pack, and the Seal alone in the Jaw never does. Either two\nwolves of his are posted in the Jaw with him, or the mind\'s rule is widened for a boss.\nThe first is cheaper, and BOSSES.md does not forbid it.\n')
O.append(code(ABILITIES))
O.append('The one that does not load. The verb is section 10\'s, and the numbers are a first guess.\n')
O.append(code(ABILITY_RAISE))
O.append('### 6.1 Their words\n\nNames fit the table\'s 16, and none is a name the table has. `raise_dead` has words here so\nthat they are ready; they go in with its row, not before, or the lint calls them orphans.\n')
O.append(words_block(ABILITY_WORDS,'ability',['name','line']))
O.append('## 7. People\n\nFifteen of INDEX.md 4 and the three the graph adds (section 13). Each is a creature row\nwith `npc = true`, as the smith is: it cannot be hurt, and `E` speaks to it. `role` is the\nperson\'s key in the words table. A role does nothing yet but for the smith\'s: what a\nperson says and asks is the quest table\'s to give (section 8).\n\nThe models are stand-ins from the townspeople that are built. Tiha and Mislav are children\nand are drawn smaller. Trnovita is a dragon and has no model to stand in.\n\n| Person | Row | Stands at | In PEOPLE.md |\n|---|---|---|---|')
PM={'abbot':'Dobrovit','cellarer':'Stjepan','duje':'Duje','reeve':'Ljudevit','dobrila':'Dobrila','tiha':'Tiha','mislav':'Mislav','miller':'Stanimir','ratimir':'Ratimir','wolf_shepherd':'The Wolf Shepherd','spring_vila':'The Vila of the Spring','trnovita':'Trnovita','cupbearer':'Milogost','chamberlain':'Tjesimir','writer':'Drziha','trpislav':'Trpislav','notary':'Ivan','judge':'Dobromisl'}
pnames={p[0]:p[1] for p in PLACES}; pnames.update({k:v['name'] for k,v in EN['place'].items()})
for k,n,a,line,hello,prompt,where,scale in PEOPLE:
    O.append('| %s | `%s` | %s | %s |'%(n,k,pnames[where],PM[k]))
O.append('\nDuje is found in the mill\'s cellar and stands at the monastery after QV-H3. Stanimir stands\nat the mill\'s bridge by day. Ratimir is one man with two rows: `ratimir` to hear, and\n`robber_chief` to fight if swords are drawn first. Section 10 says what makes them one.\n')
O.append(code(PEOPLE_TOML))
O.append('### 7.1 Their words\n\n`hello` is each one\'s first line in PEOPLE.md. Tiha has none: she does not speak until the\nfeast, and her prompt says what there is to do instead.\n')
O.append(words_block([(k,n,a,line,hello,prompt) for k,n,a,line,hello,prompt,where,scale in PEOPLE],'person',['name','a','line','hello','prompt']))
# quests
O.append('## 8. Quests\n\nThe engine has no quest table. It has the journey (`journey.toml`): stages in a fixed order,\neach passed by a trial. A quest is the same kind of thing with three differences: it has a\ngiver, it needs other quests and not a place in a line, and it ends in a deed written on\nthe character\'s books and not in a trial passed. So the row below is modelled on the\nstage\'s, and is a proposal: `quests.toml`, one `[[quest]]` a row.\n\n### 8.1 The slice\'s graph\n\nGRAPH.md has the whole of it. These are its rows for the %d quests here, with needs kept to\nthe slice.\n\n| Quest | Giver | Needs | Opens, inside the slice |\n|---|---|---|---|'%len(QUESTS))
for qid,giver,place,needs,night,coin in QUESTS:
    nd=', '.join(' or '.join(a) for a in needs) or 'nothing'
    if qid=='PM-C3': nd='the Warden put down'
    if qid=='QV-T1': nd='a reader of Latin: PM-C7, or a friend who has it'
    op=', '.join(x for x in Q[qid]['next'] if x in ids) or 'none here'
    O.append('| %s %s | `%s` | %s%s | %s |'%(qid,Q[qid]['title'],giver,nd,'; by night' if night else '',op))
O.append('''
PM-C4 can also be reached from PM-E1 in the whole game; the slice has only the shield's way.
QV-T1 wants a reader of Latin, which is why PM-C7 is here. QV-S5 ends the slice: its Next is
the Saltmarsh and Mirine.

**QV-S5 in the slice.** The whole quest is held against the hail (the Ala, BOSSES.md), which
is a fight for many and is left for later. Here the feast is held against the hirelings who
are paid to pull boundary stones up (BESTIARY.md, the cutthroat): three comings, the
encounters `feast`, `feast#2` and `feast#3`. Its objective is reworded for the slice and
goes back to QUESTS.md's when the Ala is built.

### 8.2 The rows
''')
qrows=[]
for qid,giver,place,needs,night,coin in QUESTS:
    q=Q[qid]; k=qid.lower().replace('-','_')
    kinds=', '.join('"%s"'%x.strip() for x in q['kind'].split(','))
    nd=', '.join('['+', '.join('"%s"'%x.lower().replace('-','_') for x in alt)+']' for alt in needs)
    op=', '.join('"%s"'%x.lower().replace('-','_') for x in q['next'] if x in ids)
    r=['[[quest]]','key = "%s"'%k,'giver = "%s"'%giver,'place = "%s"'%place,'kinds = [%s]'%kinds,'needs = [%s]'%nd,'opens = [%s]'%op]
    if qid=='PM-C3': r.append('after = "warden"                # the journey stage it follows')
    if qid=='QV-T1': r.append('wants = ["pm_c7"]               # a deed in the party: one\'s own, or a friend\'s')
    if night: r.append('night = true')
    r.append('reward = { coin = %d }'%coin)
    qrows.append('\n'.join(r))
QT='\n\n'.join(qrows)
tomllib.loads(QT)
O.append(_tw.fill('`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is the quest\'s own Next line (GRAPH.md 1), kept to the slice: where it leads on. It holds nothing shut. `kinds` are QUESTS.md\'s. `reward.coin` is silver and is the most the quest can pay: QV-T1 pays 2 only if the chief is handed over, and in the slice the reeve pays it out for the steward. What a quest proves and what it gives besides coin are deeds and rights, and are code (section 10).', 94, break_long_words=False, break_on_hyphens=False)+'\n')
O.append(code(QT))
O.append('### 8.3 Their words\n\nA new family, `quest`, with four fields. `name` is the title, `do` the objective, `said` what\nthe giver says giving it, `said_done` what is said when it is done. The strings are\nQUESTS.md\'s, unchanged but for QV-S5\'s objective. Limits to add to `lint.toml` with the\nfamily. The name\'s is 34 and not the 28 this sheet first gave: across the nine lands four\ntitles are longer than 28, and the longest is 33 (SLICE-QUARRY-HILLS.md 13).\n')
O.append(code('"quest.*.name" = 34\n"quest.*.do" = 64\n"quest.*.said" = 90\n"quest.*.said_done" = 90'))
O.append(words_block(qwords,'quest',['name','do','said','said_done']))
O.append('## 9. One material\n\nThe Seal\'s top core is Giant Bone: a tooth of the Sleeper. BOSSES.md argues for it as the\nheavy top core beside dragonbone, the light one. The numbers below are dragonbone\'s until\nthe director tunes them. With this row in `items.toml`, the Seal\'s `top` list takes\n`core/giantbone` in place of dragonbone.\n')
O.append(code(MATERIAL)+'\n'+words_block(MATERIAL_WORDS,'material',['name','line']))
O.append('''## 10. What rows cannot say

The slice needs these, and no table has a field for them. Each has the smallest form that
would do, and what the slice is without it. They are in the order I would build them.

| What | Where the slice needs it | Smallest form | Without it |
|---|---|---|---|
| The quest table | everything in section 8 | `quests.toml` as in 8.2, a journal, a giver who offers | a land with creatures and nobody to ask |
| A deed on the books | every quest's proof; the seal; one stone | a set of keys on the character, as passed trials are kept | nothing opens |
| People who talk | all eighteen | `E` on an npc shows `hello` and what it offers | they stand and say one line |
| A reading | the page in the hopper (QV-H3); the graves (QV-H2); the bond (QV-T1) | a held `E` at a spot, for whoever has the letters' deed; a hit breaks it | Sadron is only a long fight |
| `rises` | `restless`, `mud_man`, `kept`; the vampire | a creature field: `rises = { after_s, unless = [statuses] }`, and for the Kept `unless_read = <a reading>` | they die once, like anything |
| A choice kept | what the child is told (QV-H4); Ratimir (QV-T1) | a quest that ends on one of two keys | QV-H4 is only a fight |
| A thing carried | the shield (PM-C3); the sack (QV-H1); the cup (QV-S4) | a prop in the hands that a knockdown spills | the cup is a walk |
| Night, or a step | the Seal by night; the restless; the miller by day | posts that are there by the hour, or for whoever has a deed | the kind miller and the wolf both stand, a room apart |
| `call` | `howl`, `horn_call` | a verb: every idle creature in hearing whose encounter is the caller's, or the next numbered post of its name, takes the caller's target | a howl only quickens the pack |
| A way that opens on a clear | the trap from the grinding room to the Jaw | a door keyed to an encounter | two fights with a walk between |
| Lamps | the Jaw | lights a howl puts out and a hand relights; he mends in the dark | the Jaw is one more room |
| `raise` | Sadron's Raise | a verb: stands up as many of the caster's fallen side as lie in reach | the restless are there from the start |
| Enemies that yield | the robbers; Ratimir | a creature field: `yields = { at, or_when_down }`, after which it is no enemy | they fight to the end, which is not what they are |
| One who does not strike first | Ratimir, while weapons are put up | the Yard's rule (`rest_s`), kept for a deed and not for a time | he is two rows |
| Fire that bursts a cloud | Flour | an area that a fire packet inside it sets off | flour is only murk |
| One that follows a light | the mud-man led to the oven (QV-F1) | a target the mind prefers: whoever carries the lamp | it follows whoever hit it last |
| A louse that holds on | `bone_louse` | a rider on its bite: Slowed, once for each louse holding | five weak biters |
| One ability taken | `unsaying` | a status with a slot in it | it is Silence |

The first three are one piece of work and nothing else here is worth much before it.
`rises` and a reading together make Sadron, and with him every Kept and most of Nav.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A four-legged rig | `wolf`, `boar`, `hand_seal`; later every beast | the body's own mannequin |
| A many-legged rig | `bone_louse` | the mannequin, drawn small |
| A dragon | Trnovita, to talk to: she is not fought here | nothing: she needs it |
| Nine looks on built rigs | `lookout`, `robber`, `robber_bowman`, `robber_chief`, `restless`, `mud_man`, `kept`, `hand_seal_miller`, and a child | `cutthroat`, `yard_master`, `smith`, `venomer` |
| Eighteen faces | the people | the six townspeople that are built |
| A body with no shadow | `kept` | he has one |
| Props | a horn, a mill-pick, the cup, the royal shield, a marked sack, a lamp, a hawthorn stake | the mace and the hammer stand in for two |
| The map | the Vale: an island, a village, a vineyard, a wood, a mill of three rooms, one long hill | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

- **Words.** %d strings, each under its key, against `assets/words/lint.toml` as
  `crates/gm-words/src/lint.rs` reads it: banned terms, the eight shapes, the characters,
  the lower-case start with its allow-list, and the limit of the longest pattern that
  matches the key. The check is a port of that code. Run on the shipped table it finds
  nothing in 2,154 entries, as the repo's own test says it should. On this sheet: no
  finding. The quest strings were held to the four limits proposed in 8.3. No key here is
  in the table already, and no ability or creature name is one the table has.
- **Ability rows.** Parsed as TOML and held to the loader's rules: only fields the row
  type has, a known slot and interrupt, one verb to a step, reach to 160, a radius to 512,
  an aimed range to 1,024, known statuses and targets, no elemental packet without its
  element, a chain whose next stage is an extra, and a first verb a mind can read.
  `raise_dead` is left out of this, since its verb is the thing proposed.
- **Creature rows.** Only fields the row type has, one of the four bodies, two elements
  at most, health from 1 to 6,000, four skills at most, every ability known and in a slot
  it may sit in, none twice, every element an ability wants on the body, a model that is
  in `assets/content/models/creatures`, and loot only of materials `items.toml` has.
- **Quests.** Every giver and place is on this sheet or in the table. Every need is met
  inside the slice, and agrees with GRAPH.md's.
- **Not done.** `gm-tools words check` and the loader itself were not run: there is no
  built tool in this tree, and I was told to change nothing under `assets/`. Numbers are
  first guesses for a first fight, not tuning.

## 13. What this changes in INDEX.md 4

| INDEX.md 4 said | The sheet has | Why |
|---|---|---|
| Quests 16 | 18 | PM-C4 needs PM-C3 or PM-E1, and QV-T1 needs a reader of Latin: PM-C3 and PM-C7 are added. Both stand on built things: the Warden, the Shield-bearer, three stones in Pomer |
| People 15 | 18 | their givers, Trpislav and Ivan, and Dobromisl the judge, to whom QV-T1's bond is taken |
| QV-F1 then QV-F3 | the same | but QV-F3 hung on QV-F2 in QUESTS.md. It now needs QV-F1 alone (GRAPH.md 15) |
| New abilities 8 | 9 | `murk`, for the miller's flour. BOSSES.md gave him the blow and INDEX.md 4 had no row for it |
| Bosses 2 | 2, as 3 rows | the table has one shape to a row |
| S5's hail left out | hirelings at the stone | a feast that is held needs something to hold against |
| Rules: six | eighteen, in section 10 | the six are the first six there, less night, which was missed |

INDEX.md 4 is brought in step with this.
'''%len(entries))
open(D+'SLICE-QUEENS-VALE.md','w',encoding='utf-8').write('\n'.join(O))
print('written', sum(len(x.split('\n')) for x in O),'lines')
