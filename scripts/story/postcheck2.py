"""Clause by clause: each place a BESTIARY Post line names, and whether a sheet of that land posts the kind."""
import sys, re, collections, importlib
from paths import CONTENT, HERE
import bparse, audit_r3
src = open(HERE + 'cands.py').read()
KW = eval(re.search(r'KW=(\{.*?\n\})', src, re.S).group(1))
KW['GV'] = ['Gvozd', 'the mountain road', 'the battle']
o = audit_r3.run()
SH = {'PM': ['SLICE-POMER.md'], 'QV': ['SLICE-QUEENS-VALE.md', 'SLICE-QUEENS-VALE-REST.md', 'SLICE-THE-YEAR.md'], 'QH': ['SLICE-QUARRY-HILLS.md'], 'SM': ['SLICE-SALTMARSH.md'],
      'MI': ['SLICE-MIRINE.md'], 'PB': ['SLICE-PERUNS-BROW.md'], 'US': ['SLICE-UNSWORN-SHORE.md'], 'PO': ['SLICE-PONOR.md'], 'FC': ['SLICE-FIVE-CHURCHES.md'], 'GV': ['SLICE-GVOZD.md']}
B = bparse.bestiary()
srcof = {}
for c in ['qh','sm','mi','pb','us','po','fc','pm','gv','yr','qr']:
    m = importlib.import_module('land_' + c)
    for k, spec in m.CR.items(): srcof[k] = spec.get('src', k)
posted = collections.defaultdict(set)   # land -> kinds
for k, shs in o['persheet'].items():
    for land, ss in SH.items():
        if any(s in ss for s in shs): posted[land].add(k); posted[land].add(srcof.get(k, k))
texts = {land: ' '.join(open(CONTENT + s, encoding='utf-8').read() for s in ss) for land, ss in SH.items()}
def lands_of(clause):
    out = set()
    for land, kws in KW.items():
        for w in kws:
            if re.search(r'(?<![A-Za-z])' + re.escape(w) + r'(?![A-Za-z])', clause): out.add(land)
    return out
n = tot = 0
for k, b in B.items():
    for clause in re.split(r'[;:.]\s+', b['post']):
        for land in lands_of(clause):
            tot += 1
            if k in posted[land]: continue
            n += 1
            print('%s %-16s | prose `%s`: %s | CLAUSE: %s' % (land, k, k, ('`%s`' % k) in texts[land], clause[:150]))
print('clauses checked', tot, 'to look at', n)
