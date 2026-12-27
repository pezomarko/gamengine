"""The new abilities of BESTIARY.md as rows, beyond the ten SLICE-QUEENS-VALE.md wrote.
Each: key -> dict(toml, name, line, loads, leaves). A sheet prints a row the first time one
of its creatures uses it."""

def _arc(reach, arc, windup, amount, typ, kb, stag, targets=1, parry='true', rec=100, hs=30, hh=40, active=80, falloff='1.0'):
    return ('melee_arc = { reach = %d, arc = %d, half_height = %d, windup_ms = %d, active_ms = %d, recovery_ms = %d, '
            'damage = { amount = %d, type = "%s", knockback = %d, stagger = %d }, max_targets = %d, cleave_falloff = %s, '
            'parryable = %s, hit_stop_ms = %d }') % (reach, arc, hh, windup, active, rec, amount, typ, kb, stag, targets, falloff, parry, hs)

def _st(status, ms, mag, target, stacks=True):
    if stacks:
        return '{ status = "%s", duration_ms = %d, magnitude = %s, max_stacks = 1, stacking = "refresh", target = "%s" }' % (status, ms, mag, target)
    return '{ status = "%s", duration_ms = %d, magnitude = %s, target = "%s" }' % (status, ms, mag, target)

AB = {}

AB['swoop'] = dict(name='Swoop', loads=True,
 line='It leaves the ground and cannot be struck. It lands where the ground is marked.',
 leaves='the mark where it lands, which is the client\'s',
 toml='''# Up, and down on somebody: a leap that cannot be struck, then a rake all round where it
# lands. A mind reads the leap and uses it to close.
[[ability]]
key = "swoop"
name = "Swoop"
slot = "active"
creature = true
cooldown_ms = 9000
interrupt = "never"
[[ability.step]]
move_self = { leap = { forward = 520, up = 420 }, iframes_ms = 500 }
[[ability.step]]
at_ms = 700
''' + _arc(90, 360, 0, 8, 'slash', 260, 40, targets=4, parry='false', rec=300, hs=40, hh=48, falloff='0.8'))

AB['stone_gaze'] = dict(name='Stone Gaze', loads=True,
 line='A held look down a marked line. Face it and you are stone. Look away.',
 leaves='facing: today it holds whoever stands in the line, looking or not',
 toml='''# A long, narrow cone after a held look. Whoever is in it is Rooted long and Exposed.
[[ability]]
key = "stone_gaze"
name = "Stone Gaze"
slot = "active"
creature = true
cooldown_ms = 18000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 12 } }
origin = "self_feet"
effects = [
  ''' + _st('root', 5000, 0, 'area') + ''',
  ''' + _st('expose', 5000, 0.3, 'area') + ''',
]
falloff = "none"
max_targets = 6
requires_los = true
exclude_actor = true''')

AB['ill_look'] = dict(name='Ill Look', loads=True,
 line='A held look at one of you: weak and silent while it lasts. Break its sight.',
 leaves='sight: today it runs its time whether the look holds or not',
 toml='''# A held look at one target: Weakened and Silenced.
[[ability]]
key = "ill_look"
name = "Ill Look"
slot = "active"
creature = true
cooldown_ms = 16000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1000
[ability.step.area_effect]
shape = { cylinder = { radius = 48, height = 96 } }
origin = { aim = 700 }
effects = [
  ''' + _st('weaken', 6000, 0.3, 'area') + ''',
  ''' + _st('silence', 6000, 1, 'area', stacks=False) + ''',
]
falloff = "none"
max_targets = 1
requires_los = true
exclude_actor = true''')

AB['siren_song'] = dict(name='Siren Song', loads=True,
 line='Who hears it walks to the singer. Silence her, or stagger her.',
 leaves='the walk to the singer: today hearers are only Slowed. It wants a verb, `lure`',
 toml='''# A song that lasts. Today every hearer is Slowed while it runs; the walk to the singer
# is a verb to be made (section 10).
[[ability]]
key = "siren_song"
name = "Siren Song"
slot = "active"
creature = true
cooldown_ms = 24000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 800
[ability.step.area_effect]
shape = { cylinder = { radius = 500, height = 192 } }
origin = "self_feet"
duration_ms = 6000
interval_ms = 1000
effects = [ ''' + _st('slow', 1500, 0.6, 'area') + ''' ]
falloff = "none"
max_targets = 12
requires_los = false
exclude_actor = true
# lure = { speed = 120 }            # a new verb: hearers walk to the singer''')

AB['screech'] = dict(name='Screech', loads=True,
 line='A cry in a cone. It staggers you and breaks what you were doing.',
 leaves='nothing',
 toml='''# A cone that Staggers and interrupts.
[[ability]]
key = "screech"
name = "Screech"
slot = "active"
creature = true
cooldown_ms = 10000
move_scale = 0.3
interrupt = "on_stagger"
[[ability.step]]
at_ms = 400
[ability.step.area_effect]
shape = { cone = { length = 260, half_angle = 40 } }
origin = "self_feet"
damage = { amount = 1, type = "blunt", knockback = 0, stagger = 120 }
effects = [ ''' + _st('stagger', 800, 1, 'area', stacks=False) + ''' ]
falloff = "none"
max_targets = 6
requires_los = true
exclude_actor = true''')

AB['snare'] = dict(name='Snare', loads=True,
 line='A thrown net. You are held until a friend cuts it or it burns.',
 leaves='the cutting and the burning: today it holds for six seconds, and a cleanse ends it',
 toml='''# A thrown net: whoever it lands on is Rooted.
[[ability]]
key = "snare"
name = "Snare"
slot = "active"
creature = true
cooldown_ms = 14000
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.projectile]
speed = 700
gravity = 300
radius = 14
lifetime_ms = 1500
damage = { amount = 1, type = "blunt", knockback = 0, stagger = 0 }
spawn = { weapon = [16, 4, -2] }
spread = 0
on_hit = [ { status = ''' + _st('root', 6000, 0, 'hit') + ''' } ]''')

_BREATH = {
 'fire': ('Fire Breath', 'The chest glows and a cone is marked. Leave the cone, or burn.', _st('burn', 6000, 1, 'area')),
 'water': ('Rime Breath', 'A cone of cold, marked first. Whoever stays in it is chilled to the bone.', _st('chill', 4000, 0.4, 'area')),
 'electric': ('Storm Breath', 'A cone of lightning, marked first. It shocks whoever is still in it.', _st('shock', 3000, 1, 'area')),
 'ground': ('Grit Breath', 'A cone of grit, marked first. It leaves you slow and half blind.', _st('slow', 4000, 0.5, 'area')),
 'air': ('Gale Breath', 'A cone of wind, marked first. It throws whoever is in it off their feet.', _st('launched', 800, 1, 'area', stacks=False)),
 'grass': ('Briar Breath', 'A cone of briars, marked first. It roots whoever is still in it.', _st('root', 2500, 0, 'area')),
}
for _e, (_n, _l, _eff) in _BREATH.items():
    AB['breath_' + _e] = dict(name=_n, loads=True, line=_l,
     leaves='the cone drawn on the ground first, which is the client\'s',
     toml='''# `dragon_breath` for a dragon of %s. A row has one element, so the six dragons have six rows.
[[ability]]
key = "breath_%s"
name = "%s"
slot = "active"
aspect = "%s"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 14, type = "%s", knockback = 200, stagger = 40 }
effects = [ %s ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true''' % (_e, _e, _n, _e, _e, _eff))

AB['tail_sweep'] = dict(name='Tail Sweep', loads=True,
 line='The tail coils, then sweeps. Whoever stands behind is knocked down.',
 leaves='behind: today it sweeps all round',
 toml='''# A wide sweep that knocks down.
[[ability]]
key = "tail_sweep"
name = "Tail Sweep"
slot = "active"
creature = true
cooldown_ms = 9000
move_scale = 0.2
interrupt = "never"
[[ability.step]]
at_ms = 0
''' + _arc(130, 360, 500, 9, 'blunt', 320, 60, targets=6, parry='false', rec=400, hs=40, active=100) + '''
[[ability.step]]
at_ms = 500
apply_status = { status = "knockdown", duration_ms = 1200, magnitude = 1, target = "hit" }''')

AB['burrow'] = dict(name='Burrow', loads=True,
 line='It goes under and comes up where the ground is marked. Move off the mark.',
 leaves='the time under: today it is gone and back in one step',
 toml='''# Under, and up beneath somebody: a step that cannot be struck, then a blow all round that
# throws up whoever stood there.
[[ability]]
key = "burrow"
name = "Burrow"
slot = "active"
creature = true
cooldown_ms = 12000
interrupt = "never"
[[ability.step]]
move_self = { blink = { distance = 420 }, iframes_ms = 900 }
[[ability.step]]
at_ms = 900
''' + _arc(80, 360, 0, 8, 'pierce', 200, 40, targets=4, parry='false', rec=500, hs=40, hh=48, falloff='0.8') + '''
[[ability.step]]
at_ms = 900
apply_status = { status = "launched", duration_ms = 600, magnitude = 1, target = "hit" }''')

AB['hail'] = dict(name='Hailstorm', loads=True,
 line='Marked circles fall over a wide ground for a while. Stand between them.',
 leaves='the many circles: today it is one wide ground',
 toml='''# Hail over a wide ground for eight seconds. It is the storm's, so the row is air's: the cold
# is in what it leaves.
[[ability]]
key = "hail"
name = "Hailstorm"
slot = "active"
aspect = "air"
creature = true
cooldown_ms = 30000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1000
[ability.step.area_effect]
shape = { cylinder = { radius = 220, height = 256 } }
origin = { aim = 800 }
delay_ms = 1200
duration_ms = 8000
interval_ms = 1000
damage = { amount = 4, type = "air", knockback = 0, stagger = 5 }
effects = [ ''' + _st('chill', 2000, 0.3, 'area') + ''' ]
falloff = "none"
max_targets = 12
requires_los = false
exclude_actor = true''')

AB['thunderbolt'] = dict(name='Thunderbolt', loads=True,
 line='A marked spot, a count, a heavy strike. It jumps to who stands close.',
 leaves='the jump to who stands close: today a wider strike that is weaker at its edge',
 toml='''# A marked spot, a count of a second and a half, a heavy strike that Shocks.
[[ability]]
key = "thunderbolt"
name = "Thunderbolt"
slot = "active"
aspect = "electric"
creature = true
cooldown_ms = 14000
move_scale = 0.3
interrupt = "on_stagger"
[[ability.step]]
at_ms = 400
[ability.step.area_effect]
shape = { cylinder = { radius = 110, height = 256 } }
origin = { aim = 900 }
delay_ms = 1500
damage = { amount = 16, type = "electric", knockback = 120, stagger = 50 }
effects = [ ''' + _st('shock', 3000, 1, 'area') + ''' ]
falloff = "linear"
max_targets = 6
requires_los = false
exclude_actor = true''')

AB['fairy_ring'] = dict(name='Fairy Ring', loads=True,
 line='A ring on the grass. Step in and you dance until struck or pulled out.',
 leaves='the blow that frees: today it holds for its time',
 toml='''# A ring that holds: Rooted and Silenced while it lasts, renewed twice a second.
[[ability]]
key = "fairy_ring"
name = "Fairy Ring"
slot = "active"
creature = true
cooldown_ms = 25000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 800
[ability.step.area_effect]
shape = { cylinder = { radius = 120, height = 96 } }
origin = { aim = 600 }
delay_ms = 800
duration_ms = 6000
interval_ms = 500
effects = [
  ''' + _st('root', 800, 0, 'area') + ''',
  ''' + _st('silence', 800, 1, 'area', stacks=False) + ''',
]
falloff = "none"
max_targets = 6
requires_los = false
exclude_actor = true''')

AB['hot_chain'] = dict(name='Hot Chain', loads=True,
 line='A thrown chain. It drags one of you to the thrower and leaves you burning.',
 leaves='the pull: today the one it lands on is Rooted where they stand. It wants a verb, `pull`',
 toml='''# A thrown chain: Rooted and Burning. The pull is a verb to be made (section 10).
[[ability]]
key = "hot_chain"
name = "Hot Chain"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 12000
move_scale = 0.3
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.projectile]
speed = 1000
gravity = 0
radius = 10
lifetime_ms = 700
damage = { amount = 4, type = "fire", knockback = 0, stagger = 20 }
spawn = { weapon = [16, 4, -2] }
spread = 0
on_hit = [
  { status = ''' + _st('root', 1500, 0, 'hit') + ''' },
  { status = ''' + _st('burn', 5000, 1, 'hit') + ''' },
]
# pull = { to = "actor" }           # a new verb: the one it lands on is dragged to the thrower''')

AB['night_weight'] = dict(name='Night Weight', loads=True,
 line='It sits on one of you and drains them. Strike the sitter.',
 leaves='nothing: the hold is made of what there is',
 toml='''# Sits on one target: Knocked Down, squeezed twice and left Weakened, and the sitter mends
# while it sits. A stagger ends it.
[[ability]]
key = "night_weight"
name = "Night Weight"
slot = "active"
creature = true
cooldown_ms = 20000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
''' + _arc(60, 50, 500, 2, 'blunt', 0, 0) + '''
[[ability.step]]
at_ms = 500
apply_status = { status = "knockdown", duration_ms = 1500, magnitude = 1, target = "hit" }
[[ability.step]]
at_ms = 500
apply_status = ''' + _st('regen', 4000, 5, 'actor') + '''
[[ability.step]]
at_ms = 1800
''' + _arc(60, 50, 100, 3, 'blunt', 0, 0, parry='false', hs=0, active=60) + '''
[[ability.step]]
at_ms = 1900
apply_status = { status = "knockdown", duration_ms = 1500, magnitude = 1, target = "hit" }
[[ability.step]]
at_ms = 3200
''' + _arc(60, 50, 100, 3, 'blunt', 0, 0, parry='false', hs=0, active=60, rec=300) + '''
[[ability.step]]
at_ms = 3300
apply_status = ''' + _st('weaken', 6000, 0.3, 'hit'))

AB['fever'] = dict(name='Fever', loads=True,
 line='A sickness that passes to who stands close. Purify it, and stand apart.',
 leaves='the passing on: today it stays with whom it lands on. It wants a field, `spreads`',
 toml='''# A sickness: Weakened and slowly hurt for a long while, until it is purified.
[[ability]]
key = "fever"
name = "Fever"
slot = "active"
creature = true
cooldown_ms = 18000
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 700
[ability.step.area_effect]
shape = { cylinder = { radius = 90, height = 96 } }
origin = { aim = 500 }
effects = [
  ''' + _st('weaken', 20000, 0.3, 'area') + ''',
  ''' + _st('bleed', 20000, 1, 'area') + ''',
]
falloff = "none"
max_targets = 3
requires_los = true
exclude_actor = true
# spreads = { radius = 96, every_ms = 4000 }     # a new field: it passes to who stands close''')

AB['sea_fire'] = dict(name='Sea Fire', loads=True,
 line='Fire that burns on water. The pool spreads over wet ground.',
 leaves='the spreading over wet ground: today one pool where the pot lands',
 toml='''# A thrown pot. Where it lands a pool burns for eight seconds.
[[ability]]
key = "sea_fire"
name = "Sea Fire"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 16000
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 600
[ability.step.projectile]
speed = 600
gravity = 400
radius = 10
lifetime_ms = 2500
damage = { amount = 2, type = "fire", knockback = 0, stagger = 0 }
spawn = { weapon = [16, 4, -2] }
spread = 0
[[ability.step.projectile.on_hit]]
[ability.step.projectile.on_hit.area]
shape = { sphere = { radius = 130 } }
origin = "impact"
duration_ms = 8000
interval_ms = 1000
damage = { amount = 3, type = "fire", knockback = 0, stagger = 0 }
effects = [ ''' + _st('burn', 4000, 1, 'area') + ''' ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false''')

AB['trample'] = dict(name='Trample', loads=True,
 line='A run down a marked lane. It knocks down all in it. Leave the lane.',
 leaves='the lane drawn first, which is the client\'s',
 toml='''# A run that does not stop on the first body: three blows along it, each a knockdown.
[[ability]]
key = "trample"
name = "Trample"
slot = "active"
creature = true
cooldown_ms = 12000
interrupt = "never"
[[ability.step]]
move_self = { charge = { speed = 800, duration_ms = 900, stop_on_hit = false } }
''' + '\n'.join('''[[ability.step]]
at_ms = %d
%s
[[ability.step]]
at_ms = %d
apply_status = { status = "knockdown", duration_ms = 1200, magnitude = 1, target = "hit" }''' % (t, _arc(70, 140, 0, 6, 'blunt', 300, 50, targets=6, parry='false', rec=0, hs=20, hh=48), t) for t in (250, 550, 850)))

# Which row stands for `dragon_breath` on a body: by the body's first element.
def breath_for(elems):
    for e in elems:
        if 'breath_' + e in AB: return 'breath_' + e
    return None


# ---- helpers for the land modules' own rows (round three, from the Shore on) ----
def head(key, name, comment, cd, aspect=None, move=0.0, interrupt='on_stagger'):
    c = '\n'.join('# ' + x for x in comment.split('\n'))
    return '%s\n[[ability]]\nkey = "%s"\nname = "%s"\nslot = "active"\n%screature = true\ncooldown_ms = %d\nmove_scale = %s\ninterrupt = "%s"' % (
        c, key, name, ('aspect = "%s"\n' % aspect) if aspect else '', cd, move, interrupt)

def s_arc(at, arc):
    return '[[ability.step]]\nat_ms = %d\n%s' % (at, arc)

def s_status(at, st):
    return '[[ability.step]]\nat_ms = %d\napply_status = %s' % (at, st)

def dmg(amount, typ, kb=0, stag=30):
    return '{ amount = %d, type = "%s", knockback = %d, stagger = %d }' % (amount, typ, kb, stag)

def s_area(at, shape, origin, damage=None, effects=None, delay=None, dur=None, interval=1000, targets=8, los='false', excl='true', falloff='none'):
    L = ['[[ability.step]]', 'at_ms = %d' % at, '[ability.step.area_effect]', 'shape = { %s }' % shape, 'origin = %s' % origin]
    if delay: L.append('delay_ms = %d' % delay)
    if dur: L += ['duration_ms = %d' % dur, 'interval_ms = %d' % interval]
    if damage: L.append('damage = ' + damage)
    if effects: L.append('effects = [ %s ]' % ', '.join(effects))
    L += ['falloff = "%s"' % falloff, 'max_targets = %d' % targets, 'requires_los = %s' % los, 'exclude_actor = %s' % excl]
    return '\n'.join(L)

def cyl(r, h=192): return 'cylinder = { radius = %d, height = %d }' % (r, h)
def cone(length, half=40): return 'cone = { length = %d, half_angle = %d }' % (length, half)
def aim(n): return '{ aim = %d }' % n
FEET = '"self_feet"'

def ring(key, name, comment, aspect, typ, amount, radius, delay, cd, eff, at=500, aimed=800, dur=None, interrupt='on_stagger'):
    return '\n'.join([head(key, name, comment, cd, aspect=aspect, interrupt=interrupt),
                      s_area(at, cyl(radius), aim(aimed), damage=dmg(amount, typ), effects=[eff] if eff else None, delay=delay, dur=dur)])

def rows(*parts): return '\n'.join(parts)
