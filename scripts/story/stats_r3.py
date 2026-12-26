import sys, io, contextlib, collections, json, re
import sheetlib
def collect():
    reg=sheetlib.Reg(); st={}
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf):
        for c in sheetlib.ORDER[1:]:
            st[c]=sheetlib.build(c, reg, write=False, force=True)
    out=buf.getvalue()
    errs={m.group(1):int(m.group(2)) for m in re.finditer(r'^(\w+) errors (\d+)', out, re.M)}
    return reg, st, errs
if __name__=='__main__':
    reg, st, errs = collect()
    print(errs)
    by=lambda d: collections.Counter(d.values())
    print('rules', by(reg.rules), len(reg.rules))
    print('abilities', by(reg.abland), len(reg.abland))
    print('creature rows', by(reg.cr), len(reg.cr))
    print('people', by(reg.people), len(reg.people))
    print('places', by(reg.places), len(reg.places))
    print('quests', by(reg.quests), len(reg.quests))
    print('mats', reg.mats)
    for c,s in st.items(): print(c, s)
    QS=sheetlib.QS
    print('not on a sheet', len([q for q in QS if q['id'] not in reg.quests]))
    noload=[k for k,a in reg.ab.items() if a.get('noload')]
    print('noload', noload)
