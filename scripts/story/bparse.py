"""Parsers for the content files: BESTIARY.md, BOSSES.md, PEOPLE.md."""
import re
from paths import CONTENT as D
FRAMES=('striker','caster','colossus','infiltrator')
RANKS=['I','II','III','IV','V','VI','VII']
def _fields(lines):
    f={}
    for l in lines:
        m=re.match(r'- \*\*([A-Za-z ]+)\.\*\* ?(.*)',l)
        if m: f[m.group(1)]=m.group(2).strip()
    return f
def bestiary():
    s=open(D+'BESTIARY.md',encoding='utf-8').read()
    out={}
    for e in re.split(r'^### ',s,flags=re.M)[1:]:
        lines=e.split('\n'); name=lines[0].strip()
        if len(lines)<2 or not lines[1].startswith('`'): continue
        head=lines[1]; key=re.match(r'`([a-z_0-9]+)`',head).group(1)
        parts=[p.strip() for p in head.split('·')]
        rm=re.search(r'rank (VII|VI|IV|V|III|II|I)\b',head)
        hm=re.match(r'(.*?), rank',parts[2]) if len(parts)>2 else None
        frame=next((w for w in FRAMES if len(parts)>3 and re.search(r'\b'+w+r'\b',parts[3])),None)
        elems=[x.strip() for x in parts[4].split(',')] if len(parts)>4 else []
        htxt=parts[5] if len(parts)>5 else ''
        nm=re.search(r'(\d[\d,]*)',htxt); mm=re.search(r'might (\d\.\d)',head)
        f=_fields(lines[2:])
        out[key]=dict(key=key,name=name,local=parts[1].strip('*') if len(parts)>1 else '',host=(hm.group(1) if hm else parts[2] if len(parts)>2 else ''),
            rank=rm.group(1) if rm else None,frame=frame,frametxt=parts[3] if len(parts)>3 else '',elems=elems,htxt=htxt,
            health=int(nm.group(1).replace(',','')) if nm else None,might=float(mm.group(1)) if mm else None,
            exists='*exists*' in head,unique='one of a kind' in head or 'one of the Five Hands' in head,apex='an apex' in head or 'a great dragon' in head,head=head,
            post=f.get('Post',''),fights=f.get('Fights',''),fkeys=re.findall(r'`([a-z_0-9]+)`',f.get('Fights','')),
            answer=f.get('Answer',''),line=(re.findall(r'"([^"]*)"',f.get('Line','')) or [''])[0],tip=(re.findall(r'"([^"]*)"',f.get('Tip','')) or [''])[0],
            lore=f.get('Lore',''),look=f.get('Look',''),new=f.get('New',''))
    return out
def bosses():
    s=open(D+'BOSSES.md',encoding='utf-8').read()
    out=[]; sec=None
    for blk in re.split(r'^(?=## |### )',s,flags=re.M):
        if blk.startswith('## '):
            sec=blk.split('\n')[0][3:].strip(); continue
        if not blk.startswith('### '): continue
        lines=blk.split('\n'); name=lines[0][4:].strip()
        if len(lines)<2 or not lines[1].startswith('`'): continue
        head=lines[1]; first=head.split('·')[0]
        keys=re.findall(r'`([a-z_0-9]+)`',first)
        rm=re.search(r'rank (VII|VI|IV|V|III|II|I)\b',head)
        parts=[p.strip() for p in head.split('·')]
        fm=re.search(r'\*\*For\*\* ([^·]*)',head)
        f=_fields(lines[2:]); dr=f.get('Drops','')
        cm=re.search(r'(\d+) pieces',dr); st=re.search(r'Standard (.*?)\. Top',dr); tp=re.search(r'Top (.*?)\. Coin',dr); co=re.search(r'Coin (\d+)',dr)
        out.append(dict(name=name,sec=sec,keys=keys,rank=rm.group(1) if rm else None,where=parts[2] if len(parts)>2 else '',size=fm.group(1).strip() if fm else '',
            head=head,why=f.get('Where and why',''),fight=f.get('The fight',''),blows=re.findall(r'\*\*([^*]+)\*\*',f.get('The fight','')),roles=f.get('Roles',''),
            proves=f.get('Proves',''),drops=dr,components=int(cm.group(1)) if cm else None,
            standard=re.findall(r'`([a-z/_]+)`',st.group(1)) if st else [],top=re.findall(r'`([a-z/_]+)`',tp.group(1)) if tp else [],coin=int(co.group(1)) if co else None,
            again=f.get('Stands again',''),says=re.findall(r'"([^"]*)"',f.get('Says','')),new=f.get('New','')))
    return out
def people():
    s=open(D+'PEOPLE.md',encoding='utf-8').read()
    out=[]; sec=None
    for blk in re.split(r'^(?=## |### )',s,flags=re.M):
        if blk.startswith('## '):
            sec=blk.split('\n')[0][3:].strip(); continue
        if not blk.startswith('### '): continue
        lines=blk.split('\n'); h=lines[0][4:].strip()
        name,_,role=h.partition(' · ')
        f=_fields(lines[1:])
        out.append(dict(head=h,name=re.sub(r' \(.*?\)','',name).strip(),role=role.strip(),sec=sec,where=f.get('Where',''),gives=f.get('Gives',''),
            secret=f.get('Secret',''),says=re.findall(r'"([^"]*)"',f.get('Says',''))))
    return out
if __name__=='__main__':
    B=bestiary(); BO=bosses(); P=people()
    print(len(B),len(BO),len(P))
    for b in BO:
        print('%-22s %-18s %-4s %-14s | %s'%(b['name'][:22],b['sec'][:18],b['rank'],b['size'][:14],'; '.join('%s=%s/%s/%s/%s'%(k,B[k]['name'] if k in B else '??',B[k]['frame'] if k in B else '',B[k]['htxt'] if k in B else '', ','.join(B[k]['elems']) if k in B else '') for k in b['keys'])))
