import re, collections
from paths import CONTENT as D
b=open(D+'BESTIARY.md',encoding='utf-8').read()
ents=re.split(r'^### ',b,flags=re.M)[1:]
hosts=collections.OrderedDict(); bodies=collections.Counter(); posts={}
LANDS={
 'Pomer':['Pomer','Undercroft','the Yard','Bell Tower','the Square','the Footing','Antechamber','harbour stair','the Gate','the Hall'],
 "Queen's Vale":['the Vale','Queen\'s Vale','Mlini','Black Mill','Robbers\' Wood','the Sleeper','the Jaw','Old Lead Mine','the Spring','Queen\'s Island','monastery','hawthorn hill','vineyard'],
 'Quarry Hills':['Quarry Hills','Klesari','Dwarf Door','Lying Columns','Ridge Camp','Powder Mill','Under-Quarry','the Ribs','Nameless Barrow','red cut','White Face','marrow gallery'],
 'The Saltmarsh':['Saltmarsh','Solila','Stake Road','Ship Graves','Dog-king','Dukes\' Islet','Sunken Court','lagoon','salt pans','Pot Hall'],
 'Mirine':['Mirine','the Arena','Greeks\' Camp','Street of Tombs','the Baths','the Cistern','High Street','Prefect\'s House','Market of Men','aqueduct'],
 "Perun's Brow":['the Brow','Drvar','the Grove','Griffin Cliffs','Thunder Stair','the Ring','the Tarn','the Eye','the Roots','High Pass'],
 'The Unsworn Shore':['Unsworn Shore','the Shore','Vala','Wreckers\' Lights','Siren Rocks','Brass Caves','Causeway','the Stack','white house'],
 'The Ponor':['Ponor','Slapovi','Hermit\'s Cave','Dragon Pools','Hanging Bridge','the Mouth','the Maze','Pit\'s Mouth','the Sump','Statue Garden','Chain Hall','the Pit'],
 'The Five Churches':['Five Churches','the Watch','Assembly Mound','the School','the Knuckles','the field','five churches','King\'s Road'],
}
landc=collections.Counter()
ranks=['I','II','III','IV','V','VI','VII']
n=0
for e in ents:
    lines=e.split('\n'); head=lines[1] if len(lines)>1 else ''
    if not head.startswith('`'): continue
    n+=1
    m=re.search(r'· ([^·]*?), rank (I{1,3}|IV|V|VI|VII)\b',head)
    if m: host,rank=m.group(1).strip(),m.group(2)
    else: host,rank='(no rank)',None
    host=re.sub(r'^\*[^*]*\* · ','',host)
    hosts.setdefault(host,collections.Counter())[rank]+=1
    fm=re.search(r'· (striker|caster|colossus|infiltrator)\b',head)
    bodies[fm.group(1) if fm else 'other']+=1
    post=' '.join(l for l in lines if l.startswith('- **Post.**'))
    for land,keys in LANDS.items():
        if any(k in post for k in keys): landc[land]+=1
print('creatures',n)
tot=collections.Counter()
for h,c in hosts.items():
    print('| %s | %s | %d |'%(h,' | '.join(str(c.get(r,'')) for r in ranks),sum(c.values())))
    for r in ranks: tot[r]+=c.get(r,0)
print('ALL',[tot[r] for r in ranks],sum(tot.values()))
print('bodies',dict(bodies))
print('posted',dict(landc))
# bosses
s=open(D+'BOSSES.md',encoding='utf-8').read()
be=re.split(r'^### ',s,flags=re.M)[1:]
br=collections.Counter(); bf=collections.Counter(); nb=0
for e in be:
    lines=e.split('\n'); head=lines[1] if len(lines)>1 else ''
    if not head.startswith('`'): continue
    nb+=1
    m=re.search(r'rank (I{1,3}|IV|V|VI|VII)\b',head); br[m.group(1) if m else 'none']+=1
    f=re.search(r'\*\*For\*\* ([^·]*)',head); bf[f.group(1).strip() if f else '?']+=1
print('bosses',nb,dict(br)); print(dict(bf))
# people by section
p=open(D+'PEOPLE.md',encoding='utf-8').read()
sec=None; pc=collections.OrderedDict()
for line in p.split('\n'):
    if line.startswith('## '): sec=line[3:]
    elif line.startswith('### ') and sec and 'How to read' not in sec: pc[sec]=pc.get(sec,0)+1
print('people',sum(pc.values()))
for k,v in pc.items(): print('  ',v,k)
