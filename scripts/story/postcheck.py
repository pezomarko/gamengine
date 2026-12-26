"""For each land, the BESTIARY kinds whose Post line names a place of the land, and whether the land's sheet(s) post them."""
import sys, re, collections
from paths import CONTENT, HERE
import bparse, audit_r3, importlib
src = open(HERE + 'cands.py').read()
KW = eval(re.search(r'KW=(\{.*?\n\})', src, re.S).group(1))
o = audit_r3.run()
SH = {'PM': ['SLICE-POMER.md'], 'QV': ['SLICE-QUEENS-VALE.md', 'SLICE-QUEENS-VALE-REST.md', 'SLICE-THE-YEAR.md'], 'QH': ['SLICE-QUARRY-HILLS.md'], 'SM': ['SLICE-SALTMARSH.md'],
      'MI': ['SLICE-MIRINE.md'], 'PB': ['SLICE-PERUNS-BROW.md'], 'US': ['SLICE-UNSWORN-SHORE.md'], 'PO': ['SLICE-PONOR.md'], 'FC': ['SLICE-FIVE-CHURCHES.md']}
B = bparse.bestiary()
# rows by source kind: a posted row counts for its BESTIARY kind if key == kind, or the row's key starts with the kind, or a land module says src=kind
srcof = {}
for c in ['qh','sm','mi','pb','us','po','fc','pm','gv','yr','qr']:
    m = importlib.import_module('land_' + c)
    for k, spec in m.CR.items(): srcof[k] = spec.get('src', k)
people = o['words']['person']
miss = 0
for land, kws in KW.items():
    posted = set()
    for k, shs in o['persheet'].items():
        if any(s in SH[land] for s in shs): posted.add(k); posted.add(srcof.get(k, k))
    txt = ' '.join(open(CONTENT + s, encoding='utf-8').read() for s in SH[land])
    for k, b in B.items():
        hit = [w for w in kws if w.lower() in b['post'].lower()]
        if not hit: continue
        if k in posted: continue
        inprose = ('`%s`' % k) in txt
        miss += 1
        print('%s %-16s not posted | kw %s | named in prose: %s | POST: %s' % (land, k, hit[:2], inprose, b['post'][:170]))
print('kinds with a post in a land and no post on its sheet:', miss)
