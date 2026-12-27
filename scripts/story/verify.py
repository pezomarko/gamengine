"""Last look at a written sheet: every toml block parses, tables are even, no stray characters."""
import sys, re, tomllib
from paths import CONTENT as D
for name in sys.argv[1:]:
    t=open(D+name,encoding='utf-8').read()
    blocks=re.findall(r'```toml\n(.*?)\n```', t, re.S)
    bad=0
    for b in blocks:
        try: tomllib.loads(b)
        except Exception as e: bad+=1; print('  TOML', e, b[:80].replace('\n',' / '))
    rows=0
    lines=t.split('\n'); incode=False; width=None
    for i,l in enumerate(lines):
        if l.startswith('```'): incode=not incode; continue
        if incode: continue
        if l.startswith('|'):
            n=l.count('|')
            if width is None: width=n
            elif n!=width: bad+=1; print('  table row width', i+1, l[:80])
            rows+=1
        else: width=None
        if len(l)>100 and not l.startswith('|'): bad+=1; print('  long prose line', i+1, len(l), l[:60])
        if '\t' in l or l!=l.rstrip(): bad+=1; print('  whitespace', i+1)
    non=[c for c in set(t) if ord(c)>126 and c not in '×·…→−']
    if non: bad+=1; print('  characters', non)
    heads=[l for l in lines if l.startswith('## ')]
    print(name, 'blocks', len(blocks), 'table rows', rows, 'sections', len(heads), 'lines', len(lines), 'problems', bad)
