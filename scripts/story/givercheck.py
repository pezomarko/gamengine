import sys, re, tomllib
import sheetlib, audit_r3
o = audit_r3.run(); Q = sheetlib.Q; qk = sheetlib.qk
EN = audit_r3.EN
pw = dict(EN.get('person', {})); pw.update({k: d for k, (s, d) in o['words']['person'].items()})
plw = dict(EN.get('place', {})); plw.update({k: d for k, (s, d) in o['words']['place'].items()})
STOP = {'the', 'of', 'a', 'an', 'and', 'in', 'at', 'on', 'to', "s"}
def toks(t): return {w for w in re.findall(r"[a-z]+", t.lower()) if w not in STOP and len(w) > 2}
ng = npl = 0
for qid in Q:
    k = qk(qid); s, q = o['qu'][k]
    gt = Q[qid]['giver']
    g = q.get('giver')
    if g:
        d = pw.get(g, {})
        names = toks(d.get('name', '')) | toks(d.get('a', ''))
        if not (names & toks(gt)):
            ng += 1; print('GIVER?', qid, '| sheet:', g, '(%s / %s)' % (d.get('name'), d.get('a')), '| QUESTS:', gt)
    p = q.get('place'); d = plw.get(p, {})
    names = toks(d.get('name', '')) | toks(d.get('the', ''))
    if not (names & toks(gt)):
        npl += 1; print('PLACE?', qid, '| sheet:', p, '(%s)' % d.get('name'), '| QUESTS:', gt)
print('givers to look at', ng, 'places to look at', npl)
