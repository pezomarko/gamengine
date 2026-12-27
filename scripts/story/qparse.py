import re, collections, json, sys
from paths import CONTENT as D
IDRE=r'(?:PM|QV|QH|SM|MI|PB|US|PO|FC|GV|YR)-[A-Z]?\d+'
def load():
    Q=open(D+'QUESTS.md',encoding='utf-8').read()
    out=[]; sec=None; sub=None
    lines=Q.split('\n'); i=0
    cur=None
    for ln in lines:
        if ln.startswith('## '):
            sec=ln[3:].strip(); sub=None; cur=None; continue
        m=re.match(r'### ('+IDRE+r') · (.+)$',ln)
        if m:
            cur={'id':m.group(1),'title':m.group(2),'sec':sec,'sub':sub,'body':[]}; out.append(cur); continue
        if ln.startswith('### '):
            sub=ln[4:].strip(); cur=None; continue
        if cur is not None: cur['body'].append(ln)
    for q in out:
        b='\n'.join(q['body'])
        km=re.match(r'\*([a-z, ]+)\* · (.+) · objective "([^"]*)"',q['body'][0])
        q['kind']=km.group(1); q['giver']=km.group(2); q['obj']=km.group(3)
        def f(name,nxt):
            m=re.search(r'\*\*'+name+r'\.\*\* (.*?)(?= \*\*'+nxt+r'\.\*\*|\n|$)',b,flags=re.S)
            return m.group(1).strip() if m else ''
        q['steps']=f('Steps','ZZZ'); q['teaches']=f('Teaches','Proves'); q['proves']=f('Proves','Reward'); q['reward']=f('Reward','Next')
        nm=re.search(r'\*\*Next\.\*\* ([^\n]*)',b); q['nexttxt']=nm.group(1).strip() if nm else ''
        q['next']=re.findall(IDRE,q['nexttxt'])
        q['refs_steps']=re.findall(IDRE,q['steps']); q['refs_proves']=re.findall(IDRE,q['proves']+' '+q['teaches']+' '+q['reward'])
        del q['body']
    return out
if __name__=='__main__':
    qs=load()
    inb=collections.defaultdict(list)
    for q in qs:
        for n in q['next']: inb[n].append(q['id'])
    for q in qs:
        # sentences in steps with gating words
        sents=re.split(r'(?<=[.:]) ',q['steps'])
        gate=[s for s in sents if re.search(r'^(After|With|Needs|Before|When|Open|For twelve|For one|In the|On the|At the|At Gvozd|The night|The game|In |On )',s) or re.search(IDRE,s)]
        print(q['id'],'|',q['giver'][:38],'| IN:',','.join(inb[q['id']]) or '-','| NEXT:',','.join(q['next']) or 'None','| REFS:',','.join(q['refs_steps']+['/']+q['refs_proves']),'|',' '.join(gate)[:230])
