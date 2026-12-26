"""Checks for the build sheet: a port of the loader's rules for ability and creature rows
(crates/gm-content/src/lib.rs, crates/gm-core/src/build.rs, VOCABULARY.md 11), and the
word lint by key (wordlint.py)."""
import tomllib, sys
import wordlint as W
from paths import ROOT
EXIST_AB={a['key']:a for a in tomllib.load(open(ROOT+'assets/content/abilities.toml','rb'))['ability']}
EXIST_CR={c['key']:c for c in tomllib.load(open(ROOT+'assets/content/creatures.toml','rb'))['creature']}
ITEMS=tomllib.load(open(ROOT+'assets/content/items.toml','rb'))
MATS={m['id'] for m in ITEMS['material']}
EN=tomllib.load(open(ROOT+'assets/words/en.toml','rb'))
STATUS="slow haste root bleed burn chill shock silence stagger fortify weaken expose regen stealth knockdown launched taunt fury cleanse dispel".split()
ELEM="fire water grass electric ground air".split()
PHYS=["slash","pierce","blunt"]
AB_F=set("key name slot aspect icon prop sound secondary_of spell_of essence_of squad creature gun_melee cooldown_ms cooldown_group stamina focus stamina_share focus_share retired move_scale interrupt chain firearm heavy ammo range step".split())
STEP_F=set("at_ms melee_arc projectile area_effect apply_status move_self guard".split())
MELEE_F=set("reach arc half_height windup_ms active_ms recovery_ms damage max_targets cleave_falloff parryable hit_stop_ms assist".split())
DMG_F=set("amount type bypass knockback stagger".split())
AREA_F=set("shape origin delay_ms duration_ms interval_ms damage effects falloff max_targets requires_los exclude_actor".split())
ST_F=set("status duration_ms magnitude max_stacks stacking target dispellable".split())
CR_F=set("key name model holds off scale rigid sheathes icon frame aspects attributes health stagger_threshold primary secondary guard actives sight leash boss respawn_s loot still npc role wears might".split())
MODELS=set("armourer cutthroat dummy ironclad keeper outfitter quartermaster shieldbearer smith venomer warden weaponsmith yard_master".split())

def chk_damage(d, aspect, err):
    for k in d:
        if k not in DMG_F: err('damage field '+k)
    t=d['type']
    if t not in PHYS+ELEM: err('damage type '+t)
    if t in ELEM and aspect!=t: err('%s packet needs aspect %s'%(t,t))
def chk_status(s, err, in_area):
    for k in s:
        if k not in ST_F: err('status field '+k)
    if s['status'] not in STATUS: err('unknown status '+s['status'])
    if s['target'] not in ('actor','hit','area','allies'): err('status target '+s['target'])
    if s['target'] in ('area','allies') and not in_area: err('area target outside an area')
    if s['status'] not in ('cleanse','dispel') and s['duration_ms']<1: err('duration')
    if s.get('max_stacks',1)<1: err('max_stacks')
    if s.get('stacking','refresh') not in ('refresh','extend','independent'): err('stacking')
def chk_ability(a, known, errs):
    def err(m): errs.append('ability %s: %s'%(a.get('key'),m))
    for k in a:
        if k not in AB_F: err('unknown field '+k)
    if a['slot'] not in ('primary','secondary','guard','active','extra'): err('slot')
    if a.get('interrupt','never') not in ('never','on_damage','on_stagger'): err('interrupt')
    if not 0<=a.get('move_scale',1.0)<=1: err('move_scale')
    asp=a.get('aspect')
    if asp is not None and asp not in ELEM: err('aspect')
    if 'chain' in a:
        nx=a['chain']['next']
        if nx not in known: err('chain names %s, which is not there'%nx)
        elif known[nx]['slot']!='extra': err("a chain's next stage is an extra")
        if a['chain']['window_ms']>2000: err('chain window')
    if not a.get('step'): err('no steps')
    for st in a.get('step',[]):
        for k in st:
            if k not in STEP_F: err('unknown step field '+k)
        if not 0<=st.get('at_ms',0)<=10000: err('step at')
        verbs=[k for k in st if k!='at_ms']
        if len(verbs)!=1: err('a step is one verb, has %s'%verbs)
        if 'melee_arc' in st:
            m=st['melee_arc']
            for k in m:
                if k not in MELEE_F: err('melee field '+k)
            if not 0<=m['reach']<=160: err('reach')
            if not 0<=m['arc']<=360: err('arc')
            chk_damage(m['damage'],asp,err)
        if 'area_effect' in st:
            ar=st['area_effect']
            for k in ar:
                if k not in AREA_F: err('area field '+k)
            sh=ar['shape']
            r=None
            if 'cylinder' in sh: r=sh['cylinder']['radius']
            if 'sphere' in sh: r=sh['sphere']['radius']
            if 'cone' in sh: r=sh['cone']['length']
            if r is None or not 0<=r<=512: err('area radius')
            o=ar['origin']
            if isinstance(o,str):
                if o not in ('self_feet','self_eyes','impact'): err('origin '+o)
            elif 'aim' in o:
                if not 1<=o['aim']<=1024: err('aim range')
            if ar.get('falloff','none') not in ('none','linear','inverse_square'): err('falloff')
            if 'damage' in ar: chk_damage(ar['damage'],asp,err)
            for s in ar.get('effects',[]): chk_status(s,err,True)
        if 'apply_status' in st: chk_status(st['apply_status'],err,False)
    first=a['step'][0] if a.get('step') else {}
    if 'apply_status' in first and first['apply_status']['target']!='actor': err('a mind cannot read its first verb')
    if (a['slot']=='guard') != (len(a.get('step',[]))==1 and 'guard' in first): err('guard rule')
def chk_creature(c, abilities, errs, mats=MATS):
    def err(m): errs.append('creature %s: %s'%(c.get('key'),m))
    for k in c:
        if k not in CR_F: err('unknown field '+k)
    if c['frame'] not in ('colossus','striker','caster','infiltrator'): err('frame')
    if len(c['aspects'])>2 or any(x not in ELEM for x in c['aspects']): err('aspects')
    if set(c['attributes'])!=set('str agi con int spr'.split()): err('attributes')
    if not 1<=c['health']<=6000: err('health')
    if len(c.get('actives',[]))>4: err('too many actives')
    if 'model' in c and c['model'] not in MODELS: err('model %s is not there'%c['model'])
    slots=[(c['primary'],'primary'),(c['secondary'],'secondary')]+([(c['guard'],'guard')] if c.get('guard') else [])+[(k,'active') for k in c.get('actives',[])]
    seen=[]
    for key,expected in slots:
        d=abilities.get(key)
        if d is None: err('unknown ability '+key); continue
        if d['slot']=='extra': err(key+' is an extra')
        ok = d['slot']==expected or (expected=='secondary' and d['slot']=='primary') or (expected=='active' and d['slot']=='secondary')
        if not ok: err('%s is a %s, wanted in %s'%(key,d['slot'],expected))
        if key in seen: err('duplicate '+key)
        seen.append(key)
        if d.get('aspect') and d['aspect'] not in c['aspects']: err('%s needs %s'%(key,d['aspect']))
    if 'loot' in c:
        l=c['loot']
        if not c.get('boss'): err('loot on one that is no boss')
        for m in l['standard']+l['top']:
            if m not in mats: err('drops %s, which items.toml does not define'%m)
        if len(l['standard'])!=l['components'] or len(l['top'])!=l['components']: err('loot lists and the count differ')
def flat(d,pre=''):
    for k,v in d.items():
        key=k if not pre else pre+'.'+k
        if isinstance(v,dict): yield from flat(v,key)
        else: yield key,v
EN_FLAT=dict(flat(EN))
def lint_words(entries, extra_limits=None):
    """entries: list of (key, text). Returns list of (key, problems)."""
    out=[]
    for k,t in entries:
        p=W.entry(k,t)
        if extra_limits:
            lim=[(pp,v) for pp,v in extra_limits.items() if W.glob(pp,k)]
            if lim:
                pp,v=max(lim,key=lambda x:len(x[0]))
                if len(t)>v: p.append('%d characters, %d at most'%(len(t),v))
        if '!' in t: p.append('exclamation mark')
        if k in EN_FLAT: p.append('the key is in en.toml already')
        if p: out.append((k,p,t))
    return out
