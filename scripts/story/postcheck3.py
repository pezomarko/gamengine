"""The other way round: a kind posted on a land's sheet whose BESTIARY Post line names other lands only."""
import sys, re, collections, importlib
from paths import HERE
import bparse, audit_r3
src = open(HERE + 'cands.py').read()
KW = eval(re.search(r'KW=(\{.*?\n\})', src, re.S).group(1))
KW['GV'] = ['Gvozd']; KW['QH'].append('Ridge road')
o = audit_r3.run()
SHL = {'SLICE-POMER.md': 'PM', 'SLICE-QUEENS-VALE.md': 'QV', 'SLICE-QUEENS-VALE-REST.md': 'QV', 'SLICE-THE-YEAR.md': 'YR', 'SLICE-QUARRY-HILLS.md': 'QH', 'SLICE-SALTMARSH.md': 'SM',
       'SLICE-MIRINE.md': 'MI', 'SLICE-PERUNS-BROW.md': 'PB', 'SLICE-UNSWORN-SHORE.md': 'US', 'SLICE-PONOR.md': 'PO', 'SLICE-FIVE-CHURCHES.md': 'FC', 'SLICE-GVOZD.md': 'GV'}
B = bparse.bestiary()
srcof = {}
for c in ['qh','sm','mi','pb','us','po','fc','pm','gv','yr','qr']:
    m = importlib.import_module('land_' + c)
    for k, spec in m.CR.items(): srcof[k] = spec.get('src', k)
def lands_of(text):
    out = set()
    for land, kws in KW.items():
        for w in kws:
            if re.search(r'(?<![A-Za-z])' + re.escape(w) + r'(?![A-Za-z])', text): out.add(land)
    return out
n = 0
for k, shs in sorted(o['persheet'].items()):
    bk = srcof.get(k, k)
    if bk not in B: continue
    named = lands_of(B[bk]['post'])
    if not named: continue
    for s in shs:
        land = SHL[s]
        if land in named or land == 'YR': continue
        n += 1
        print('%-18s on %-28s | BESTIARY names %s | %s' % (k, s, ','.join(sorted(named)), B[bk]['post'][:140]))
print('to look at', n)
