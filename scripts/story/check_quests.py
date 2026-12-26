import re, collections, sys
from paths import CONTENT as D
Q=open(D+'QUESTS.md',encoding='utf-8').read()
ents=re.split(r'^### (?=[A-Z]{2}-[A-Z]?\d)',Q,flags=re.M)[1:]
ids=[]; bad=0; nxt={}; kinds=collections.Counter(); rewards=collections.Counter()
for e in ents:
    e=e.split('\n## ')[0]
    lines=e.split('\n'); head=lines[0]
    m=re.match(r'([A-Z]{2}-[A-Z]?\d+) · (.+)$',head)
    if not m: print('BAD HEAD',head); bad+=1; continue
    qid=m.group(1); ids.append(qid)
    l2=lines[1]
    km=re.match(r'\*([a-z, ]+)\* · (.+) · objective "([^"]*)"$',l2)
    if not km: print('BAD LINE2',qid,l2[:90]); bad+=1
    else:
        for k in km.group(1).split(', '): kinds[k]+=1
        if len(km.group(3))>64: print('OBJ>64',qid,len(km.group(3))); bad+=1
    body='\n'.join(lines[2:])
    for f in ('**Steps.**','**Teaches.**','**Proves.**','**Reward.**','**Next.**','**Said.**'):
        if body.count(f)!=1: print('FIELD',f,body.count(f),qid); bad+=1
    said=[l for l in lines if l.startswith('- **Said.**')]
    if said:
        ss=re.findall(r'"([^"]*)"',said[0])
        if len(ss)!=2: print('SAID count',len(ss),qid); bad+=1
        for x in ss:
            if len(x)>90: print('SAID>90',qid,len(x)); bad+=1
    nm=re.search(r'\*\*Next\.\*\* ([^\n]*)',body)
    nx=[] if not nm else re.findall(r'[A-Z]{2}-[A-Z]?\d+',nm.group(1))
    if nm and not nx and not nm.group(1).strip().startswith('None'): print('NEXT odd',qid,nm.group(1)); bad+=1
    nxt[qid]=nx
    rm=re.search(r'\*\*Reward\.\*\* (.*?) \*\*Next',body)
    r=rm.group(1) if rm else ''
    if r.startswith('None'): rewards['none']+=1
    elif 'tandard' in r or 'tanding' in r: rewards['standing']+=1
    elif 'table' in r: rewards['boss table']+=1
    elif 'silver' in r: rewards['silver']+=1
    else: rewards['a named thing or right']+=1
dup=[k for k,v in collections.Counter(ids).items() if v>1]
print('quests',len(ids),'dups',dup)
S=set(ids)
for q,nx in nxt.items():
    for n in nx:
        if n not in S: print('DANGLING next',q,'->',n); bad+=1
# refs anywhere in text
for r in set(re.findall(r'[A-Z]{2}-[A-Z]?\d+',Q)):
    if r not in S and not re.match(r'(GV|FC|PM|QV|QH|SM|MI|PB|US|PO|YR)-',r): pass
    elif r not in S: print('REF to missing id',r); bad+=1
byland=collections.Counter(i.split('-')[0] for i in ids)
print(dict(byland))
print('kinds',dict(kinds.most_common()))
print('rewards',dict(rewards))
print('problems',bad)
