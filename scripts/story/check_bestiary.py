import re
from paths import CONTENT as D, ROOT
B=open(D+'BESTIARY.md',encoding='utf-8').read()
exist=set(re.findall(r'^key *= *"([a-z0-9_]+)"',open(ROOT+'assets/content/abilities.toml').read(),re.M))
new=set(re.findall(r'^\| `([a-z_]+)` \|',B,re.M))
print('existing',len(exist),'new',len(new), 'overlap',exist&new)
frames={'striker','colossus','infiltrator','caster'}
ents=re.split(r'^### ',B,flags=re.M)[1:]
bad=0; used={}
for e in ents:
    lines=e.split('\n'); name=lines[0].strip()
    hdr=next((l for l in lines[1:3] if l.startswith('`')),None)
    if not hdr: continue
    key=hdr.split('·')[0].strip().strip('`')
    parts=[p.strip() for p in hdr.split('·')]
    # frame check
    fr=[f for f in frames if re.search(r'\b'+f+r'\b',hdr)]
    if not fr and 'many bodies' not in hdr: print('NO FRAME:',key,'|',hdr); bad+=1
    fights=next((l for l in lines if l.startswith('- **Fights.**')),'')
    for k in re.findall(r'`([a-z0-9_]+)`',fights):
        used.setdefault(k,[]).append(key)
        if k not in exist and k not in new: print('UNKNOWN ABILITY',k,'in',key); bad+=1
    # New. line abilities
    newl=next((l for l in lines if l.startswith('- **New.**')),'')
    for k in re.findall(r'`([a-z0-9_]+)`',newl):
        if k not in new: print('New. names a non-new ability',k,'in',key); bad+=1
    for tag in ('Line','Tip'):
        l=next((x for x in lines if x.startswith(f'- **{tag}.**')),None)
        if l is None: print('MISSING',tag,key); bad+=1; continue
        for st in re.findall(r'"([^"]*)"',l):
            if re.search(r'\d',st): print('DIGIT in',tag,key,st); bad+=1
    # health numbers
    for m in re.findall(r'(\d[\d,]*)',hdr.split('·',1)[1] if '·' in hdr else ''):
        v=int(m.replace(',',''))
        if v>6000: print('HEALTH>6000',key,v); bad+=1
    for tag in ('Post','Lore','Look','New'):
        if not any(x.startswith(f'- **{tag}.**') for x in lines): print('MISSING',tag,key); bad+=1
print('problems',bad,'entries',len(ents))
unused=[k for k in sorted(new) if k not in used]
print('new abilities not named in any Fights line:',unused)
print({k:len(v) for k,v in used.items() if k in new})
