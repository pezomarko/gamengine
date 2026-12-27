import sys, collections
from qparse import load
from graph_data import *
qs=load(); Q={q['id']:q for q in qs}
N,T=parse_needs()
for k in N:
    assert k in Q, k
    for g in N[k]:
        for x in g: assert x in Q,(k,x)
def land(qid): return LAND_OVERRIDE.get(qid, qid.split('-')[0])
def gate_ok(l, done):
    st=sum(1 for x in STONES if x in done); hd=sum(1 for x in HANDS if x in done)
    if l in ('PM','QV','QH','GV','YR'): return True
    if l in ('SM','MI'): return st>=1
    if l in ('PB','US','PO'): return st>=2
    if l=='FC': return st==5 and hd==5
def walk(body):
    done=[]; ds=set()
    pool=[q['id'] for q in qs if BODY.get(q['id'],body)==body]
    progress=True
    while progress:
        progress=False
        for qid in pool:
            if qid in ds: continue
            if not gate_ok(land(qid),ds): continue
            groups=list(N.get(qid,[]))
            if qid=='FC-N2' and body=='Elder': groups=groups+[['PM-B12']]
            if qid=='FC-N2' and body=='Sorceress': groups=groups+[['PM-B26']]
            if all(any(x in ds for x in g) for g in groups):
                ds.add(qid); done.append(qid); progress=True
    return done,[x for x in pool if x not in ds]
if __name__=='__main__':
    for b in ['Soldier','Veteran','Brute','Huntress','Sorceress','Elder','Whelp','Thief']:
        d,left=walk(b); print(b,len(d),'left:',left)
    # cycles in hard needs
    import itertools
    color={}
    def dfs(u,stack):
        color[u]=1
        for g in N.get(u,[]):
            for v in g:
                if color.get(v)==1: print('CYCLE',stack+[u,v])
                elif v not in color: dfs(v,stack+[u])
        color[u]=2
    for q in qs:
        if q['id'] not in color: dfs(q['id'],[])
    # cycles in Next
    G={q['id']:q['next'] for q in qs}
    color={}; cyc=[]
    def dfs2(u,stack):
        color[u]=1
        for v in G[u]:
            if color.get(v)==1: cyc.append(stack[stack.index(v):]+[u,v] if v in stack else [u,v])
            elif v not in color: dfs2(v,stack+[u])
        color[u]=2
    sys.setrecursionlimit(10000)
    for q in qs:
        if q['id'] not in color: dfs2(q['id'],[])
    for c in cyc: print('NEXT-CYCLE',' > '.join(c))
