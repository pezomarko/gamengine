import sys, collections, re
from paths import CONTENT
from qparse import load
from graph_data import *
from graph_sim import walk, N, T, Q, qs, land
inb=collections.defaultdict(list)
for q in qs:
    for n in q['next']: inb[n].append(q['id'])
def hardset(qid): return {x for g in N.get(qid,[]) for x in g}
def needs_cell(qid):
    parts=[]
    for g in N.get(qid,[]): parts.append(' or '.join(g))
    tok=T.get(qid,'')
    if qid in LAND_OVERRIDE and LAND_OVERRIDE[qid]!='PM':
        l=LAND_OVERRIDE[qid]; w={'GV':'at Gvozd'}.get(l, LANDNAME[l].replace('The ','the ')+' open')
        tok=(w+('; '+tok if tok else ''))
    if qid in BODY: tok=('a '+BODY[qid]+('; '+tok if tok else ''))
    s=', '.join(parts)
    if tok: s=(s+'; ' if s else '')+tok
    return s or 'nothing'
def led_cell(qid):
    l=[x for x in inb[qid] if x not in hardset(qid)]
    return ', '.join(l) or '-'
def opens_cell(qid):
    return ', '.join(Q[qid]['next']) or 'none'
def table(rows):
    out=['| Quest | Needs | Led from | Opens |','|---|---|---|---|']
    for qid in rows:
        out.append('| %s %s | %s | %s | %s |'%(qid,Q[qid]['title'],needs_cell(qid),led_cell(qid),opens_cell(qid)))
    return '\n'.join(out)
# the spine
def spine(targets):
    req=set()
    def add(t):
        if t in req: return
        req.add(t)
        for g in N.get(t,[]):
            opts=[x for x in g if x not in BODY]
            have=[x for x in opts if x in req]
            if have: continue
            # prefer an option that is needed anyway
            pick=None
            for x in opts:
                if x in MUST: pick=x; break
            add(pick or opts[0])
    for t in targets: add(t)
    return req
MUST=set(STONES+HANDS)
sp=spine(STONES+HANDS+['FC-R3'])
sp2=spine(STONES+HANDS+['FC-R3','GV-C2','GV-R6','GV-R7'])
walks={b:walk(b) for b in ['Soldier','Veteran','Brute','Huntress','Sorceress','Elder','Whelp','Thief']}
assert all(len(l)==0 for d,l in walks.values())
nwalk=len(next(iter(walks.values()))[0])
leaves=[q['id'] for q in qs if not q['next']]
starts=[q['id'] for q in qs if not N.get(q['id']) and not inb[q['id']] and q['id'] not in BODY]
secs=[]
for q in qs:
    k=(q['sec'],q['sub'])
    if k not in secs: secs.append(k)
def first_sentence(t):
    ss=re.split(r'(?<=\.) ',t)
    return ss[0] if len(ss[0])>12 or len(ss)==1 else ss[0]+' '+ss[1]
O=[]
O.append('''# The graph (story content 6, v0)

Every quest of QUESTS.md with what it needs and what it opens, as tables: %d quests, land by
land. Then the loops, the knots and the dead ends that drawing it out found, and what was
done about each. The fixes are made in QUESTS.md; this file only says what they were.

Status (2026-12-25): v0, the content lead's, second round. Nothing is built. The tables are
made from QUESTS.md by reading each entry's Steps and Next, and are checked by walking them:
section 21 says how, and what came out.

## 1. How to read a table

- **Needs** is hard. The quest cannot be begun, or cannot be finished, until every part is
  met. Parts are joined by commas. Where either of two will do, it says *or*. After the
  semicolon come the needs that are not quests: a skill, a party of twelve, a night, a day
  of the year. *nothing* means it can be begun by anyone who can reach its giver.
- **Led from** is soft. These quests point at this one in their Next line: they tell the
  character it is there. None of them has to be done first.
- **Opens** is the quest's own Next line: what it leads on to. *none* is an end. Section 17
  lists every end and what it leaves in the world.
- A land's own gate is given once, above its tables, and not repeated in each row.
- A row that starts a chain has *nothing* under Needs and a dash under Led from. Section 18
  counts them.

## 2. The gates

What opens a land (`../LAND.md` 1), in this graph's terms.

| Land | Opens when | Which is |
|---|---|---|
| Pomer | the character arrives | the Yard and the oath are the start |
| Queen's Vale, Quarry Hills | sworn | the oath on the first stone |
| The Saltmarsh, Mirine | one stone | any one of the five below |
| Perun's Brow, the Unsworn Shore, the Ponor | two stones | any two |
| The Five Churches | five stones and the Five Hands | all five stones below, and all five Hands |
| Gvozd | the calendar | the King's Road opens on a date, for everyone sworn |

**Stones.** A stone counts for a character when that character has walked its line to the
end. Tuga's, the sixth, is inside the Five Churches and opens nothing: it ends act III.

| Stone | Land | Wakes at | The line |
|---|---|---|---|
| Buga's | Queen's Vale | QV-S5 | QV-S1 to S5, braided with the Seal's hunt: S4 needs QV-H3, S5 needs QV-H4 |
| Klukas's | Quarry Hills | QH-S6 | QH-S1 to S6 |
| Lobel's | The Saltmarsh | SM-S4 | SM-S1 to S4; S4 waits for the lowest tide or for SM-H2 |
| Kosenc's | Perun's Brow | PB-S3 | PB-S1 to S3 |
| Muhlo's | The Ponor | PO-S5 | PO-S1 to S5; S5 is for twelve |
| Tuga's | The Five Churches | FC-R3 | the whole of act III |

**The order of stones is free.** Buga's and Klukas's are both open to the sworn, so either
can be a character's first. Whichever stone is walked, its last step opens whatever lands
the new count opens. The Next line of each names the usual ones only.

**Hands.** The Seal QV-H4, the Ford SM-H4, the Pen MI-H5, the Purse US-H5, the Witness
PO-H4. Their order is the chamberlain's (section 14, the first loop).

**Skills.** Two are learned in Pomer and needed far from it.

| Skill | Learned at | Needed by |
|---|---|---|
| The Latin letters | PM-C7 | PM-L4, MI-F2, QV-T1; MI-H1 unless Vladislav walks beside you; PM-L7 reads better with them |
| The people's letters | PM-L1 | PM-L2, PM-L6; a reader for FC-D3 and for the word's way in FC-N1; an Elder has them from the start |

**For twelve.** PM-A4, PO-S5, FC-R1, FC-R2, FC-R3, GV-C1. PB-K5 is for twelve or for every
party that is there. FC-N1 is for many. MI-T2 wants twelve carriers.

**The calendar.** These wait for a time and not for a deed.

| When | Steps |
|---|---|
| By night | QV-H4, MI-H2, the field of FC-N1 and FC-N3, the School of FC-R1 to R5 |
| The tide | SM-T2 at its turn; SM-S4 at the year's lowest, or any low water once SM-H2 is done |
| Once a week | FC-W1 (the relief), FC-N4 |
| A feast of the year | YR-1 to YR-6, each on its own; PM-L6 on any; PB-S4 on the Thunderer's day; MI-T2 and MI-T6 on the night the dead are fed |
| Once on a server | GV-R1 to R6, and the body steps that fall in them: PM-B18, PM-B24, PM-B30, PM-B32, with PM-B28 before and PM-B22 after. On the day of the muster the Watch and the King's Road are open to everyone sworn |

Nothing on the way to Tuga's stone waits for a feast. Section 15 says what had to change
for that to be true.
'''%len(qs))
num=2
cursec=None
for (sec,sub) in secs:
    rows=[q['id'] for q in qs if (q['sec'],q['sub'])==(sec,sub)]
    if sec!=cursec:
        num+=1; cursec=sec
        name=re.sub(r'^\d+\. ','',sec)
        code=rows[0].split('-')[0]
        O.append('## %d. %s\n\nOpens when: %s.\n'%(num,name,GATE[code]))
        if code=='PM':
            O.append('Pomer has no gate of its own. Several of its quests are walked in other lands, and their\nrows say which.\n')
        if code=='YR':
            O.append('A ring, not a line: section 14. It can be entered at any feast, so no step needs the one\nbefore it. What a feast kept leaves behind makes the next lighter, and that is all.\n')
    if sub:
        O.append('**%s**\n'%sub)
    O.append(table(rows)+'\n')
num+=1
O.append('''## %d. The three loops

Followed by their Next lines alone, three sets of quests go round. Each is meant, and none
of them is a knot once it is read rightly. No hard need goes round anywhere in the graph.

**The chamberlain's five visits.** PM-C5 is one entry and five visits. Each visit brings a
Hand's proof and buys the next name.

| Visit | Brings | From | Buys | Which opens |
|---|---|---|---|---|
| first | the seal | QV-H4 | the Ford's name | SM-H1 |
| second | the sceptre | SM-H4 | the Pen's name | MI-H1 |
| third | the charter | MI-H5 | the Purse's name | US-H1 |
| fourth | the banner | US-H5 | the Witness's name | PO-H1 |
| fifth | the crown's cross | PO-H4 | no name: a word to the Tugomirici | FC-W1 |

The Seal's own name comes earlier, from PM-C4. The Ford's hunt and the Pen's can be begun
from their own lands before he names them (SM-S1 leads to SM-H1; MI-H1 needs only the
letters). The Purse's and the Witness's cannot: US-H1 and PO-H1 wait for the name. So the
Hands fall in the chamberlain's order, with the second and third free to change places. A
proof brought out of its turn buys the next name he has not yet given.

**Galdot's two halves.** FC-N2 is asked at the first meeting (FC-W2) and finished when a
name is read. Asked, it leads on to FC-R1 and FC-R5, because he tells then what he knows.
Read, it ends. The name comes from PM-B10 or from FC-R5, so FC-R5 points back at it.

| Half | Needs | Opens |
|---|---|---|
| FC-N2 asked | FC-W2 | FC-R1, FC-R5 |
| FC-N2 read | a name: PM-B10 or FC-R5; for an Elder PM-B12 first; for a Sorceress PM-B26 first | none |

**The year.** YR-1 to YR-6 and round again. It is a ring by design: the last feast leaves
the mask that the first one needs a leader for.
'''%num)
num+=1
KNOTS=[
 ("The naming loop","PM-C5 pointed at four hunts and each hunt pointed back at it. Its text said both that he names the next and that the hunts go in any order. US-H1 and PO-H1 cannot begin unnamed, yet SM-S4 pointed at US-H1.","PM-C5 is five visits, each proof buying one name in his order (section 14). PM-C4 now points at QV-H1, the fifth visit at FC-W1, and SM-S4 at US-T1."),
 ("Galdot's rest","FC-N2 pointed at FC-R1 and FC-R5 pointed back at FC-N2. A name read early would have shut out the Elder's PM-B12, the Sorceress's PM-B26, and the giver of FC-R5, who is Galdot.","FC-N2 has two halves. He is not read to before PM-B12 or PM-B26. Tugomir asks for the book if Galdot rests. The prayer book can be handed on. FC-R2 points at FC-R5."),
 ("The archers behind a summer feast","PB-J1 hung on PB-S4, which is kept on the Thunderer's day alone. In a server's first year that day falls after Gvozd, where the archers are wanted.","PB-J1 hangs on PB-S3, with PB-J2 and PB-T6. PB-S4 is an end."),
 ("The storm and the thunder dragon","The acorn of PB-S2 needed a great storm. Grmalj beaten gives the summit clear weather for a season. One party's win would have shut Kosenc's stone to everyone else.","The kams drum up a storm of their own: PB-S2, the Old Oak and Grmalj in BOSSES.md, the kam in BESTIARY.md."),
 ("The gate of the Ring","PB-K1 names a gate that only a beast can break. Nothing opened it, and PB-K3 raided past it.","PB-K5, new this round, opens it. PB-K3 now begins with the gate open."),
 ("The Footing, for Brutes only","PM-F1 had one way in, the Brute's PM-B5. Behind it stand the whole Mudflood line of Pomer and the monk's count, since QV-F4 needs PM-F3.","PM-F1 opens to anyone the Stonefolk count a guest: PM-B5 or QH-S3. QH-S3 points at it."),
 ("The Widows' Book as a lock","FC-N1 began With the Widows' Book (PM-K2). Read strictly, a quest in Pomer that can be missed would have shut the School.","The book is the word's way. The sword's way stands without it, and FC-N1 says so."),
 ("The second acorn","PB-J2 asked for an acorn after PB-S3 had put it in the ground.","PB-J2 says the Oak gives another each time the kams are put down."),
 ("The second stone by another road","Klukas's stone can be a character's first or second, but QH-S6 led nowhere beyond the hills.","A rule, in QUESTS.md's reading notes and in section 2 here: a stone's last step opens what the count opens."),
 ("A fourth step with the Stonefolk","PM-B5, QH-S3, QH-S6 and QH-J2 gave four steps of standing where the scale has three.","QH-J2 gives one who is kin already Tvrdan's thanks."),
 ("Calendar words in the year's table","It said QV-T3 and PM-B8 end on the Green Rider's day, and that PB-S3 can be begun only at midsummer or by a guest-word. Read strictly, the Shepherd's leave and Kosenc's stone waited for a date.","Reworded. Neither waits. PB-S3 wants the law-speaker's word (PB-S1), a guest-word (QV-T4), or that one night."),
 ("Two quests with one name","PM-B27, new this round, had the title and the cure of MI-T4.","Retitled, and paired with it: at the Baths the name is found, at Slapovi it has to be given."),
 ("The Brute's second step","PM-B5 pointed at the Footing and not at PM-B6.","It points at both."),
 ("The pearl","US-T8 asks for a pearl of the reef and did not say where one is had.","It names US-F2."),
 ("The hole and the map","QV-F3 hung on QV-F2, the bone-digger's map. The abbot's ruling follows from the boy's hole and not from the map, and a first slice of the Vale leaves the digger out (SLICE-QUEENS-VALE.md).","QV-F3 needs QV-F1 alone, and QV-F1 points at both."),
 ("The muster in a closed land","GV-R2 is for everyone sworn, and is held at the Watch, which stands in a land that opens only to five stones and five Hands.","GV-R2 says that on that day the Watch and the road are open to everyone sworn."),
]
O.append('## %d. Knots found, and what was done\n\nA knot is a place where the graph, read strictly, could not be walked, or said two things.\nSixteen were found. Two of them were in quests added this round.\n\n| Knot | What was wrong | What was done |\n|---|---|---|'%num)
for a,b,c in KNOTS: O.append('| %s | %s | %s |'%(a,b,c))
O.append('')
num+=1
DEAD=[
 ("QH-J2","No step led to the Outcasts, whom it follows.","QH-S6 and QH-J3 lead to it."),
 ("PB-J2, PB-T6","Both want the Court's leave, and nothing led from the step that gives it.","PB-S3 leads to both."),
 ("FC-N3","It wants the field by night, and nothing led from the step that opens it.","FC-D5 leads to it."),
 ("FC-R5","Beyond the lesson-room, and unled.","FC-R2 leads to it, and so does the asking in FC-N2."),
 ("FC-W1","Act III had no step leading into it.","The fifth visit of PM-C5."),
 ("PM-C6","Its proof is read at the muster, and it pointed nowhere.","It points at GV-R2."),
 ("PM-L6","It needs the people's letters, and PM-L1 did not point at it.","PM-L1 points at it."),
 ("PM-B4, PB-T2, US-T5, US-T6","Ended in none in the first round.","They lead on: to PM-B19, US-T9 and US-T7."),
 ("Seven fights with no quest","Kamenjar, Vihor, Grmalj, the Kraken, the Behemoth, Tvrdan's bout, the vampire of Vala.","QH-T8, US-T7, PB-T7, US-T8, PB-K5, QH-J3, US-T9."),
]
O.append('## %d. Dead ends found, and what was done\n\nA dead end is a quest with no way in, or one that pointed nowhere while something else read\nits proof.\n\n| Where | What was wrong | What was done |\n|---|---|---|'%num)
for a,b,c in DEAD: O.append('| %s | %s | %s |'%(a,b,c))
O.append('')
num+=1
O.append('## %d. Ends\n\nThe %d quests whose Next is none, with what each leaves behind. These are ends and not dead\nends: a trouble settled, a choice kept, a right won. Nothing else waits on them.\n\n| Quest | What it leaves |\n|---|---|'%(num,len(leaves)))
for l in leaves:
    O.append('| %s %s | %s |'%(l,Q[l]['title'],first_sentence(Q[l]['proves'])))
O.append('')
num+=1
bys=collections.OrderedDict()
for x in starts: bys.setdefault(x.split('-')[0],[]).append(x)
O.append('## %d. Starts\n\nThe %d quests that need nothing and are led to by nothing: a giver stands in an open place\nand asks. The eight bodies\' first steps are eight more.\n\n| Land | Starts |\n|---|---|'%(num,len(starts)))
for k,v in bys.items(): O.append('| %s | %s |'%(LANDNAME[k],', '.join(v)))
O.append('')
num+=1
O.append('''## %d. Long reaches

Steps that need, or read, something from far back. None is a knot. Each is a place where a
player can arrive without the thing, so the game should say what is missing.

| Step | Reaches back to | For what |
|---|---|---|
| FC-N1 | PM-K2 | the Widows' Book: the word's way with the Dead Host |
| FC-D3 | PM-L1, or MI-T5 | somebody who reads the people's letters |
| FC-N2 | PM-B10, or FC-R5 | Galdot's name |
| US-H4 | MI-H5, or PM-L4 and so PM-C7 | a writing that voids the Purse's deed |
| US-T8 | US-F2; Mirine | a pearl of the reef; the Greek's sea fire |
| US-T7, PO-T4 | the Saltmarsh | Solila's salt: the pan-master's, SM-T6's block, or SM-S4's measure |
| PO-T4 | Pomer | Vida's red thread |
| PB-S3 | PB-S1, or QV-T4 | a word that lets one into the Grove |
| QH-S1 | QV-T6 | the kobolds' knock; three days at the market will also do |
| PM-E6 | PM-L3, and the Firebird | the lamp lit |
| QV-F4 | PM-F3 and six lands' last Mudflood steps | the monk's seven stones |
| GV-R2 | PM-B2, PM-B17, PM-C6, QH-J1, QH-T7, PB-J1, US-T4 | who stands in the line, and where |
| FC-R3 | PM-B3, PM-B20, PM-A4, PB-T7 | what the Traitor King says, who speaks first, the one bell-note, the dragon's due |
| GV-R5, GV-R6, GV-R7 | PM-B18, PM-B24, PM-B30, PM-B32, PM-B22 | what the eight bodies did on the mountain |
'''%num)
num+=1
bysp=collections.Counter(x.split('-')[0] for x in sp)
O.append('''## %d. The spine

The fewest quests that take a character from the oath to Tuga's stone: five stones, five
Hands, and act III. Where either of two will do, the one already on the way is taken.

| Land | Quests on the spine |
|---|---|'''%num)
for k in ['PM','QV','QH','SM','MI','PB','US','PO','FC']:
    ids=sorted([x for x in sp if x.split('-')[0]==k], key=lambda x:[q['id'] for q in qs].index(x))
    O.append('| %s | %d: %s |'%(LANDNAME[k],len(ids),', '.join(ids)))
O.append('| **To Tuga\'s stone** | **%d of %d** |'%(len(sp),len(qs)))
O.append('| Through Gvozd, to the King\'s Grave | %d: with FC-R4, GV-C1, GV-C2, GV-R2 to R7 |'%len(sp2))
O.append('''
The rest, %d quests, is what a land has besides: its troubles, the elder peoples' judgements,
the Mudflood's line, the eight bodies, the year. None of it is on the way. A good deal of it is read
later all the same (section 19).
'''%(len(qs)-len(sp2)))
num+=1
O.append('''## %d. The walk

The tables were checked by walking them. A walker starts sworn, with nothing done. It takes
any quest whose land is open and whose hard needs are met, marks it done, counts its stones
and Hands, and goes round again until nothing more can be taken. Needs that are not quests
(a night, a feast, a party of twelve) are taken as met.

| Walker | Open to it | Walked | Left over |
|---|---|---|---|'''%num)
for b,(d,l) in walks.items():
    O.append('| %s | %d | %d | %d |'%(b,len(d),len(d),len(l)))
O.append('''
Each body can finish every quest that is open to it: its own four steps and the %d that are
anybody's. No quest is left that cannot be begun. No hard need goes round in a circle. The
Next lines go round in three places, which are the three loops of section 14.

What the walk does not show: whether a party of twelve can be found, how long a feast is
waited for, and whether a choice made early is regretted late. Those are for play.
'''%(len(qs)-32))
open(CONTENT+'GRAPH.md','w',encoding='utf-8').write('\n'.join(O))
print('sections',num,'spine',len(sp),len(sp2),'leaves',len(leaves),'starts',len(starts),'walk',nwalk)
print(sorted(sp2-sp))
