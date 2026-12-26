"""The Saltmarsh: data for SLICE-SALTMARSH.md."""
from ablib import _arc, _st

LAND = dict(title='The Saltmarsh', n=9, the='the Saltmarsh', people_secs=['8. The Saltmarsh'], boss_secs=['4. The Saltmarsh'],
            map='a map of the lagoon, of which nothing is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. One creature row and two people have no
entry of their own in BESTIARY.md or PEOPLE.md; sections 4.2 and 7 say which and why.
'''

WALK = '''
What a character does in the land, start to end. Every step is a quest of section 8. The
land opens on one stone woken.

1. **Solila.** The pan-master says the lagoon rises a hand a month. Walk the Stake Road to
   the sea-gate and count the fish-folk who hold it open (SM-S1). On the way the smoke
   pots have gone out, and the midges stand in pillars (SM-T4).
2. **The lizard-folk.** A lizard-woman put out by her own wants a judge. Walk her to the
   law-bench in Pomer. He rules, and the far bridges open by treaty (SM-S2). A smuggler
   has a sack for them that is not nails (SM-T3).
3. **The Mound.** Somebody unseen cuts the rope of the dog-heads' bell. Then Hogar, with
   Solila's people in cages round him (SM-S3). Under his heap is a roof (SM-F2).
4. **The Hand.** Bread on the last stake, and who takes it (SM-H1). Shut the sea-gate and
   hold it through one tide (SM-H2). Down a ladder into a house whose windows are its
   doors (SM-F1). A water-man keeps the Ford's soul under a pot, and dices for it, or
   trades it, or fights (SM-H3). The trade wants a drowned captain's bell rung (SM-T2).
   Then the Ford: high water, low water, the pot broken on the dais, and dry (SM-H4).
5. **The stone.** The islet shows at the lowest tide. Four haul Lobel's stone upright
   while the rest keep seven heads off the rope (SM-S4). That is a stone.
6. **Beside it.** What sits on Solila's sleepers, and a girl of fourteen who knows nothing
   of it (SM-T1). What bellows in the lagoon (SM-T5), and after it the Bukavac, for many,
   from rafts. One bull's meadow (SM-T6). A core of the oldest pan for the monk (SM-F3).
7. **Two bodies' steps.** A Soldier stands as the tenth in a line of the levy (PM-B17).
   An Elder finds who cut a leaf from the old book (PM-B11).
'''

PLACE_INTRO = '''
Sixteen places. Nothing of this land is in the words table: `place.river_mouth` is the
nearest thing built, a harbour south of the City, and LAND.md has the Saltmarsh to the west.
The Yard and its Sparring Ring, where Hranimir stands, have rows already.
'''

PLACES = [
 ('saltmarsh', 'Saltmarsh', 'the Saltmarsh', 'A lagoon behind a bar of sand: reeds, white salt pans and a road on stakes.'),
 ('solila', 'Solila', 'Solila', "The salt-workers' village. The last house stands at the water."),
 ('salt_pans', 'Salt Pans', 'the salt pans', 'White pans along the lagoon. The water is a hand higher every month.'),
 ('oldest_pan', 'Oldest Pan', 'the oldest pan', 'A pan that was never dug out. Each year has left a crust.'),
 ('stilt_hut', 'Hut on Stilts', 'the hut on stilts', "The herb-woman's hut at Solila's edge."),
 ('stake_road', 'Stake Road', 'the Stake Road', 'A causeway of stakes across the lagoon, with smoke pots against the midges.'),
 ('third_bridge', 'Third Bridge', 'the third bridge', 'The last bridge the people hold. The lizard-folk say the pans beyond are theirs.'),
 ('reed_channels', 'Reed Channels', 'the reed channels', 'Channels through the reeds on both sides of the road. The lizard-folk hold them.'),
 ('sea_gate', 'Sea-gate', 'the sea-gate', 'The old gate at the bar. It should stand shut on the flood. It is held open.'),
 ('ship_graves', 'Ship Graves', 'the Ship Graves', 'Ribs of old ships in the mud. A captain keeps his watch on the largest.'),
 ('dog_kings_mound', "Dog-king's Mound", "the Dog-king's Mound", 'An islet heaped with all the dog-heads have dug up. Cages stand round it.'),
 ('dukes_islet', "Dukes' Islet", "the Dukes' Islet", 'Where the first dukes lie. It shows at the lowest tide, with a stone on it.'),
 ('sunken_court', 'Sunken Court', 'the Sunken Court', 'A house the mud covered. Its upper windows are its doors. One is lit green.'),
 ('pot_hall', 'Pot Hall', 'the Pot Hall', 'A flooded store-room of upturned pots. Something knocks under each.'),
 ('open_lagoon', 'Open Lagoon', 'the open lagoon', 'Deep water beyond the stakes. Nobody goes out on it after dark.'),
 ('wet_meadow', 'Wet Meadow', 'the wet meadow', 'A meadow on the road from the Vale. It belongs to one bull.'),
]

POSTS = [
 ('the Stake Road, at each cold pot', 'midges', 'midge_cloud 5', 'dusk and dawn', 'SM-T4'),
 ('off the Stake Road, over the deep mud', 'lights', 'wisp 3', 'night', 'they lead off the road'),
 ('the Stake Road, under water', 'high_water', 'drowned 4', 'high water', 'the road is shut by them twice a day'),
 ('the toll bridge on the Stake Road', 'toll', 'gilded 1, cutthroat 2', 'any', "the Ford's toll"),
 ('the Stake Road, the line', 'line', 'levy_man 9', 'low water', 'PM-B17: on your side'),
 ('the far end of the Stake Road', 'raid', 'psoglav 4, slaver 2', 'low water', 'PM-B17'),
 ('the same, the second coming', 'raid#2', 'psoglav 4, pack_lord 1, slaver 1', 'low water', 'PM-B17'),
 ('the reeds by the third bridge', 'reeds', 'lizard_spear 3, lizard_skulker 1, dragonfly 3', 'until the judge rules', 'SM-S2, SM-T3'),
 ('the far bridges', 'far_bridges', 'lizard_spear 4, lizard_skulker 2', 'until the judge rules', 'SM-S2'),
 ('a reed channel, with a line of captives', 'handover', 'slaver 2, psoglav 2', 'night', 'where people are handed over'),
 ('the sea-gate at the bar', 'gate', 'fish_folk 5', 'any', 'SM-S1, SM-H2'),
 ('the same, the next shift', 'gate#2', 'fish_folk 5', 'any', 'SM-H2: they come to the conch'),
 ('the last stake of the road', 'last_stake', 'fish_folk 2', 'dusk', 'SM-H1: watched, not fought'),
 ('the mouth of the lagoon', 'mouth', 'shark 2', 'any', 'why nobody swims the bar'),
 ('the causeway to the Mound', 'causeway', 'psoglav 4', 'any', 'SM-S3'),
 ('the gate of the Mound', 'mound_gate', 'pack_lord 1, psoglav 3', 'any', 'SM-S3'),
 ('the Mound', 'hogar', 'dog_king 1, psoglav 4, psoglav_digger 2', 'any', 'SM-S3'),
 ('the same, at the first stroke of the bell', 'hogar#2', 'psoglav 3', 'unless the rope is cut', 'SM-S3'),
 ('the same, at the second', 'hogar#3', 'psoglav 3', 'unless the rope is cut', 'SM-S3'),
 ('the buried roof under the Mound', 'niche', 'clay_watchman 1', 'after Hogar', 'SM-F2: it keeps one door'),
 ('the largest wreck', 'wreck', 'drowned_captain 1, drowned 4', 'every tide, until the bell is rung', 'SM-T2'),
 ('a broken hull beside it', 'hull', 'marsh_wyvern 1', 'any', 'SM-T2: between the captain and his bell'),
 ('the Sunken Court, the stair', 'court', 'fish_folk 5, drowned 3', 'any', 'SM-F1, SM-H3'),
 ('the Sunken Court, a door', 'court_door', 'clay_watchman 1', 'any', 'SM-F1'),
 ('the Pot Hall', 'pots', 'vodenjak 1', 'if it comes to a fight', 'SM-H3'),
 ('the same, from under the pots', 'pots#2', 'drowned 4', 'if it comes to a fight', 'SM-H3: what he taps'),
 ('the great hall of the Sunken Court', 'ford', 'hand_ford 1', 'any', 'SM-H4'),
 ("the Dukes' Islet", 'hydra', 'marsh_hydra 6, hydra_old_head 1', 'the lowest tide', 'SM-S4'),
 ('a sleeping house of Solila', 'sleeper', 'mora 1', 'midnight to cock-crow', 'SM-T1: struck off, not killed'),
 ('the open lagoon, off the stakes', 'boom', 'bukavac 1, bukavac_hind 1', 'night', 'the Bukavac'),
 ('the wet meadow', 'meadow', 'aurochs 1', 'any', 'SM-T6: led round, not killed'),
]

POST_NOTE = '''
`psoglav_digger` is SLICE-QUARRY-HILLS.md's row and `cutthroat` is built. The nine of the
levy are on the people's side, which no post can say yet (section 10).
'''

CR = {
 'midge_cloud': dict(fights=['air_blow', 'gust', 'midges'], sight=300, leash=200, still=True,
                     comments=['takes = { slash = 0, pierce = 0, blunt = 0 }    # a blade goes through it (SLICE-QUARRY-HILLS.md 10)',
                               'scatters_on = ["burn", "launched"]   # fire, smoke or a gust (section 10)',
                               'the table wants two blows and a cloud has none: `air_blow` and `gust` stand in, and `midges` is all it does']),
 'wisp': dict(fights=['firebolt', 'air_blow', 'blink']),
 'drowned': {},
 'gilded': dict(scale=1.3, comments=["BESTIARY.md: the Warden's body will do, gilded"]),
 'levy_man': dict(free=dict(name='Levy Man', rank='II', frame='striker', elems=[], fkeys=['spear', 'shield_bash', 'shield_wall'], health=140,
                            new='Re-dress', line="One of the zupan's levy. He has a shield, a spear and no idea of a line.",
                            tip='Your shield covers the man on your left. Step out and the line opens there.'),
                  a='a man of the levy', model='shieldbearer',
                  comments=['side = "people"                      # he stands with you, and enemies go for him (section 10)']),
 'psoglav': {},
 'slaver': dict(comments=['captives = 4                         # roped behind him; they walk home when he is down (section 10)']),
 'pack_lord': dict(comments=['yields = { pack = true }              # when he falls the pack carries off its dead and goes']),
 'lizard_spear': dict(comments=['the burrow is a dive: it goes under the water and comes up behind']),
 'lizard_skulker': {},
 'dragonfly': dict(fights=['bite', 'claw', 'dash']),
 'fish_folk': {},
 'shark': dict(fights=['bite', 'water_blow', 'charge'], nomodel='a swimmer, a new rig (section 11)', model=None, body=['a swimmer']),
 'dog_king': dict(name='Hogar', a='Hogar', boss='Hogar', fights=['warhammer', 'stone_throw', 'howl', 'trample', 'bellow'],
                  comments=['`stone_throw` is Fetch: the pack should run to where the bone lands (section 10)']),
 'clay_watchman': dict(fights=['ground_blow', 'slam', 'stomp', 'fortify'], still=True, leash=200,
                       comments=['it guards one door and does not follow past it: the short leash']),
 'drowned_captain': dict(name='Muncimir', a='the drowned captain', fights=['sword', 'overhead', 'war_standard'],
                         comments=['BESTIARY.md gives him `sword_3`, which is the third stroke of `sword` and comes with it',
                                   'also in BESTIARY.md: `raise_dead`, which waits for its verb (SLICE-QUEENS-VALE.md 6)',
                                   'ends_on = "the bell"                 # rung, his watch is over (section 10)']),
 'marsh_wyvern': dict(might=2.0),
 'vodenjak': dict(name='The Pot-keeper', a='the Pot-keeper', boss='The Pot-keeper', fights=['water_blow', 'chill_wave', 'grasp', 'frost_nova'],
                  comments=['also in BESTIARY.md: `raise_dead`, which waits for its verb (SLICE-QUEENS-VALE.md 6)',
                            'weakened_by = "a pot turned"         # each one frees a soul (section 10)']),
 'hand_ford': dict(name='The Ford', a='the Ford', boss='The Ford', fights=['mace', 'water_blow', 'overhead', 'grasp', 'chill_wave', 'frost_nova'],
                   comments=['water = { high = "slow all but him, and he mends", low = "he backs to the stair-well", dry = "he can be ended" }    # section 10',
                             'ends_on = "the pot broken on the dais"']),
 'marsh_hydra': dict(name='Hydra Head', a='a head of the hydra', boss=True, loot=False, health=500, rank='VI', might=2.2, model=None, still=True,
                     nomodel='a neck and a head, a new rig (section 11)', body=['a neck and a head'],
                     fights=['bite', 'water_blow', 'spit', 'murk'],
                     rises='{ after_s = 10, unless = ["burn"], double = true }    # it grows back double unless the stump is Burning'),
 'hydra_old_head': dict(src='marsh_hydra', name='The Old Head', a='the old head', boss='The Marsh Hydra', health=3000, rank='VI', might=2.2, model=None, still=True,
                        nomodel='a neck and a head, a new rig (section 11)', body=['a neck and a head'],
                        fights=['bite', 'water_blow', 'spit', 'murk', 'tail_sweep'],
                        line='The seventh head, and the oldest. It does not die at all.',
                        tip='Keep it off the ropes. The fight ends when the stone stands.',
                        comments=['never_below = 0.1                    # it does not die: the stone raised ends the fight (section 10)',
                                  'gem/pearl is on this sheet (section 9)']),
 'mora': dict(model=None, nomodel='a shapeless body, a new rig (section 11)', fights=['shadow_dart', 'air_blow', 'night_weight', 'slip', 'vanish'],
              comments=['yields = { at_hour = "cock-crow" }    # she is not killed (section 10)']),
 'bukavac': dict(name='The Bukavac', a='the Bukavac', boss='The Bukavac', health=6000, model=None, body=['six legs'],
                 nomodel='six legs and horns, a new rig (section 11)',
                 fights=['bite', 'water_blow', 'swoop', 'trample', 'grasp', 'roar'],
                 comments=['shuns = "fire"                       # it will not come near a lit pot (section 10)',
                           'perch = { takes = 0, where = "deep water" }    # under water it cannot be hurt']),
 'bukavac_hind': dict(src='bukavac', name="Bukavac's Hind Legs", a="the Bukavac's hind legs", boss=True, loot=False, health=6000, model=None, body=['six legs'],
                      nomodel='the hind four of six legs, a new rig (section 11)', fights=['claw', 'water_blow', 'tail_sweep', 'chill_wave'],
                      line='The hind legs of the thing in the lagoon. They are on the bottom only in the shallows.',
                      tip='Herd it into the shallows with fire. There it cannot dive.',
                      comments=['shuns = "fire"']),
 'aurochs': dict(fights=['ground_blow', 'slam', 'charge', 'trample'],
                 comments=['it wants its meadow and nothing else: it turns back at the trees (the short leash)'], leash=500),
}

ROW_NOTE = '''
`levy_man` has no entry in BESTIARY.md: he is one of the people, nine times, and stands on
your side. The Marsh Hydra is seven rows' worth of two: six of `marsh_hydra`, a head of 500,
and `hydra_old_head`, which does not die and carries the table. The Bukavac is two bodies of
6,000: BOSSES.md does not divide it, and fore and hind is the simplest division of six legs.
`drowned_captain` is Muncimir to fight and `muncimir` of section 7 is the same man at the
turn of the tide. `vodenjak` is the Pot-keeper if it comes to a fight, and `pot_keeper` is
he who dices.
'''

ABILITIES = {
 'midges': dict(name='Midges', loads=True,
  line='It bites all over at once. You weaken and bleed while you stand in it.',
  leaves='nothing',
  toml='''# The cloud itself: whoever stands in it is Weakened and slowly hurt.
[[ability]]
key = "midges"
name = "Midges"
slot = "active"
creature = true
cooldown_ms = 5000
move_scale = 1.0
interrupt = "never"
[[ability.step]]
at_ms = 0
[ability.step.area_effect]
shape = { cylinder = { radius = 90, height = 128 } }
origin = "self_feet"
duration_ms = 5000
interval_ms = 1000
effects = [
  ''' + _st('weaken', 1500, 0.3, 'area') + ''',
  ''' + _st('bleed', 1500, 1, 'area') + ''',
]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true'''),
 'spit': dict(name='Spit', loads=True,
  line='A head swells at the throat and a ring is marked. Get out of the ring.',
  leaves='nothing',
  toml='''# A head swells at the throat, a ring is marked, and venom lands in it.
[[ability]]
key = "spit"
name = "Spit"
slot = "active"
aspect = "grass"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 110, height = 96 } }
origin = { aim = 600 }
delay_ms = 1200
damage = { amount = 10, type = "grass", knockback = 0, stagger = 20 }
effects = [ ''' + _st('bleed', 6000, 1, 'area') + ''' ]
falloff = "none"
max_targets = 6
requires_los = false
exclude_actor = true'''),
}

PEOPLE = [
 ('ljudogoj', 'Ljudogoj', 'Ljudogoj', 'Head of the Polecici, zupan of the Saltmarsh. His brother is the Ford.', 'solila'),
 ('gostislav', 'Gostislav', 'Gostislav', 'The pan-master. He wants the sea-gate shut before the spring tides.', 'salt_pans'),
 ('rusa', 'Rusa', 'Rusa', "The herb-woman, in a hut on stilts at Solila's edge.", 'stilt_hut'),
 ('neda', 'Neda', 'Neda', 'A girl of fourteen who sleeps badly. She is tired every morning.', 'solila', dict(scale=0.9)),
 ('slavac', 'Slavac', 'Slavac', 'A smuggler in a flat boat in the reeds. He knows every channel.', 'reed_channels'),
 ('suska', 'Suska', 'Suska', "A lizard-woman in exile. She said her people's claim could be argued.", 'third_bridge', dict(nomodel="a lizard's head and tail on a built body")),
 ('pot_keeper', 'The Pot-keeper', 'the Pot-keeper', 'A water-man in a green coat with a wet left sleeve. He keeps pots.', 'pot_hall'),
 ('muncimir', 'Muncimir', 'Muncimir', 'A drowned captain at the rail of his wreck. He talks at the turn of the tide.', 'ship_graves'),
 ('hranimir', 'Hranimir', 'Hranimir', 'The satnik, captain of the Yard. He taught the king.', 'yard_ring'),
 ('old_salter', 'Old Salt-worker', 'an old salt-worker', 'One of three old men of Solila. Each knows a part of what bellows.', 'solila',
  dict(free=True, hello='It bellows, and the boats stay in. My father saw it once. I never have.', **{'from': 'QUESTS.md, SM-T5'})),
 ('salt_carter', 'Salt Carter', 'a salt carter', 'A carter with salt for the Vale, stopped at the edge of a meadow.', 'wet_meadow',
  dict(free=True, hello='I have crossed here twenty years. He has never once let me forget whose it is.', **{'from': 'QUESTS.md, SM-T6'})),
]

PEOPLE_NOTE = '''
Hranimir is PEOPLE.md 1's and stands in Pomer: he is the Sparring Master, whose row to fight
is built (`yard_master`), and this is the same man to speak to. The old salt-worker and the
salt carter give SM-T5 and SM-T6 and have no entry in PEOPLE.md; their `hello` is new here.
'''

QUESTS = {
 'PM-B17': ('hranimir', 'yard_ring'),
 'PM-B11': ('rusa', 'solila'),
 'SM-S1': ('gostislav', 'salt_pans'),
 'SM-S2': ('suska', 'third_bridge'),
 'SM-S3': ('gostislav', 'salt_pans'),
 'SM-S4': ('ljudogoj', 'solila'),
 'SM-H1': ('ljudogoj', 'solila'),
 'SM-H2': ('gostislav', 'sea_gate'),
 'SM-H3': ('pot_keeper', 'pot_hall'),
 'SM-H4': ('ljudogoj', 'solila'),
 'SM-T1': ('rusa', 'stilt_hut'),
 'SM-T2': ('muncimir', 'ship_graves'),
 'SM-T3': ('slavac', 'reed_channels'),
 'SM-T4': ('gostislav', 'stake_road'),
 'SM-T5': ('old_salter', 'solila'),
 'SM-T6': ('salt_carter', 'wet_meadow'),
 'SM-F1': ('gostislav', 'salt_pans'),
 'SM-F2': ('ljudogoj', 'dog_kings_mound'),
 'SM-F3': ('gostislav', 'oldest_pan'),
}

QUEST_NOTE = '''
PM-B17 is a Soldier's third step and PM-B11 an Elder's first; both are done here
(GRAPH.md 3). SM-S2 ends at the law-bench in Pomer, before the judge of
SLICE-QUEENS-VALE.md 7. SM-F3 ends in the Vale with brother Krsevan.
'''

BOSSES = [
 dict(name='Hogar', rows=['dog_king', 'psoglav', 'psoglav_digger'],
  intro='''Rank V, for one or a few: `dog_king` on his heap with six of the pack, and two more posts of the
same name for the bell.''',
  blows=[
   ('Fetch', '`stone_throw`: a bone, at one of you', '`call`, pointed at a spot: the pack runs to where the bone lands (SLICE-QUEENS-VALE.md 10)'),
   ('The Crown', '`trample`: a run down a lane that knocks down all in it', 'captives (section 10): the cages are in the lane if you stood before them'),
   ('The Bell', '`howl`, and the posts `hogar#2` and `hogar#3`', '`call`, to bring them; a hand unseen (section 10), to cut the rope before the fight'),
  ]),
 dict(name='The Pot-keeper', rows=['vodenjak', 'drowned'],
  intro='''Rank V, for one or a few, and only if it comes to a fight. The bargain and the dice are SM-H3 and
need people who talk and a stake (section 10).''',
  blows=[
   ('Drag', '`grasp` (SLICE-QUEENS-VALE.md 6)', 'a hold that only a stagger of the holder ends'),
   ('Cold', '`frost_nova`, and `chill_wave`', 'water that rises and falls (section 10): out of the water is the answer, and the hall has to have a dry place'),
   ('The Drowned', 'the post `pots#2`: four `drowned`, there from the start', '`raise` (SLICE-QUEENS-VALE.md 10)'),
  ],
  note='''Every pot turned weakens him: that is the Vale's lamps over again, a thing in the room that a hand
changes and the boss feels. The wrong pot warns the Ford, which is a deed on the books.'''),
 dict(name='The Ford', rows=['hand_ford'],
  intro='''Rank VI, for several, one of the Five Hands. The fight is the water: high, low and dry.''',
  blows=[
   ('The Sceptre', '`overhead`, which can be parried, and `mace` between', 'a parry that turns the blow on the striker, if the guard does not already'),
   ('Under', '`grasp`', 'a hold on the bottom that only his stagger ends'),
   ('Break the pot', 'nothing', 'a thing carried and a reading at the dais (SLICE-QUEENS-VALE.md 10); water that rises and falls (section 10), with three plugs to pull'),
  ],
  note='''Until the water exists he is a big body with a mace. The sea-gate shut beforehand (SM-H2) is a
deed on the books that keeps the tide from coming back.'''),
 dict(name='The Marsh Hydra', rows=['marsh_hydra', 'hydra_old_head'],
  intro='''Rank VI, for several: six heads of 500 and the old head, one encounter. Nothing here is killed for
good. The fight ends when four of you have hauled the stone upright.''',
  blows=[
   ('Bite', '`bite` (SLICE-QUEENS-VALE.md 6)', 'nothing'),
   ('Spit', '`spit` (section 6)', 'nothing'),
   ('Mist', '`murk` (SLICE-QUEENS-VALE.md 6)', 'not seeing out of it, which is the client\'s'),
  ],
  note='''A head grows back double unless its stump is Burning: `rises`, with `unless` and `double`. The haul
is a haul by several hands, and the tide is water that rises and falls (section 10). The table is
paid when the stone stands: a table paid without a death (section 10).'''),
 dict(name='The Bukavac', rows=['bukavac', 'bukavac_hind'],
  intro='''Rank VII, for many, an apex: two bodies of 6,000, fought from rafts tied to the stakes of the old
road, at night.''',
  blows=[
   ('The Boom', '`roar` (SLICE-QUARRY-HILLS.md 6), then `swoop` onto where it was aimed', 'the leap to where the most people stand: a mind that counts heads; rafts (section 10)'),
   ('Horns', '`trample`', 'the raft as the lane'),
   ('Strangle', '`grasp`', 'a hold under water that only a stagger ends'),
  ],
  note='''It will not come near fire, and lit reed-pots herd it into the shallows: one that keeps off fire
(section 10). Under deep water it cannot be hurt: a perch (SLICE-QUARRY-HILLS.md 10).'''),
]

MATERIAL = '''
[[material]]
id = "gem/pearl"
icon = "mat_pearl"
price = 300
edge = 30
ward = "water"
'''
MATERIAL_WORDS = [('gem/pearl', 'Pearl', 'Worn, a chill leaves you sooner. On a weapon, your chill lasts longer.')]
MATERIAL_NOTE = '''
One is new: Pearl, the Tide's gem (BOSSES.md, INDEX.md 3). The Ford's and the Hydra's top
lists name it here, and the Sea Giant's and the Kraken's will on the Shore. The numbers are
opal's and the element is water's, as garnet's is fire's. Until the row is in `items.toml`
the two lists name opal.
'''

RULE_TOKENS = ['water', 'side', 'captives', 'shuns', 'scatters_on', 'ends_on', 'weakened_by', 'perch', 'takes', 'double', 'unless', 'hogar', 'pots', 'yields']

RULES_NEW = [
 ('Water that rises and falls', "the Ford's hall; the Dukes' Islet; the Stake Road at high water; the Pot Hall", 'a state of a place with a clock or a hand: `water = { high_s, low_s }`, Slowed in it for all but a row that says otherwise, and things a hand pulls to drain it', 'the Ford is a big body in a dry room'),
 ('A haul by several hands', "Lobel's stone (SM-S4); the sea-gate's wheel (SM-H2)", 'a held `E` at a spot that needs a count of hands at once, and a hit on any of them sets it back', 'the stone stands when the heads are dead, and they do not die'),
 ('A table paid without a death', 'the Marsh Hydra; and already Kamenjar and the Golem (SLICE-QUARRY-HILLS.md 5)', 'loot paid when an encounter ends, however it ends: a yield, a word, a stone raised', 'the best fights of the book pay nothing'),
 ('Men who stand with you', 'the nine of the levy (PM-B17)', "a post on the people's side: `side = \"people\"`; enemies see them, and a quest counts who is left", 'the tenth stands alone'),
 ('Captives', "Hogar's cages; a slaver's rope", 'bodies that cannot fight, that a lane can hurt, and that walk home when their keepers are down', 'nothing is at stake at the Mound'),
 ('A hand unseen', "the rope of Hogar's bell (SM-S3)", 'a thing on the map that only one who is unseen can use', 'the bell always rings'),
 ('One that scatters', '`midge_cloud`', 'a creature field: `scatters_on = [statuses]`, and it is gone for a while', 'a cloud that a blade kills'),
 ('One that keeps off fire', 'the Bukavac; the reed-pots of SM-T5', 'a mind that will not enter a lit volume: `shuns = "fire"`', 'it is fought where it stands, in deep water'),
 ('Rafts', 'the Bukavac', 'ground with health, which a leap sinks', 'a boss on a beach'),
 ('A stake', 'the dice in the Pot Hall (SM-H3)', 'a bargain with something put up on both sides, and a cheat that a watcher can catch', 'the pot is fought for, always'),
 ('Breath', 'the door of the Sunken Court (SM-F1)', 'a count that runs while the head is under water', 'the Court is a dry cellar'),
 ('A thing that ends a watch', "the captain's bell (SM-T2)", 'a thing on the map whose use ends an encounter for good: `ends_on`', 'the captain is killed every tide'),
]

RULES_OLD = [
 ('A reading', 'Suska reads her forty dead to the judge (SM-S2); the pot broken on the dais'),
 ('`rises`', "`drowned`; the hydra's heads, double unless Burning"),
 ('A choice kept', 'what the brother is told (SM-H4); the dice, the trade or the fight (SM-H3); who is told (SM-T1); where the sack goes (SM-T3)'),
 ('A thing carried', 'the pot (SM-H3); the sack (SM-T3); fire for the smoke pots (SM-T4); the core (SM-F3)'),
 ('Night, or a step', 'the tides, which are a second clock; the mora; the captain at the turn of the tide; the far bridges after the judge rules'),
 ('`call`', "the conch at the sea-gate; Hogar's bone and his bell; the pack-lord's howl"),
 ('A way that opens on a clear', 'the roof under the heap, after Hogar'),
 ('Lamps', "the Pot-keeper's pots; the smoke pots of the Stake Road; the reed-pots that herd the Bukavac"),
 ('`raise`', "the Pot-keeper's Drowned; the captain's crew"),
 ('Enemies that yield', 'the pack, when its lord falls; the mora at cock-crow; the hydra, when the stone stands'),
 ('One who does not strike first', 'the aurochs; the clay watchman; the lizard-folk, once the road is open by treaty'),
 ('One that follows a light', 'the raid of PM-B17, which goes for whoever bleeds'),
 ('A count to hold through', 'the line (PM-B17); the gate through one tide (SM-H2); the sleeper until cock-crow (SM-T1)'),
 ('A cart that is walked', 'the salt carts (PM-B17, SM-T6); Suska, walked to Pomer (SM-S2)'),
 ('A perch', 'the Bukavac under deep water'),
 ('Blows that do not count', '`midge_cloud`; the old head, which does not die'),
 ('A spot a boss walks to', "the Ford's stair-well at low water"),
 ('Ground that does something', 'the deep mud off the road; the shallows'),
]

RULE_NOTE = '''
Water that rises and falls is this land: the Ford, the stone and the road all turn on it,
and the Shore and the Ponor will want it again. A haul by several hands is a reading with a
count, and gives the land its stone.
'''

LOOKS = [
 ('Props', 'smoke pots and reed-pots, a conch, a bell on a spear, reed cages, upturned pots, dice, a sceptre, three bronze plugs, a windlass and ropes, a ship\'s bell, rafts', 'none'),
 ('The map', 'a village on the water, pans, a road on stakes with three bridges, a gate at the bar, wrecks, an islet with a heap, an islet that shows at low tide, a house under mud with a ladder down', 'nothing'),
]

CHANGES = []

OPEN = '''
The tide is a clock the content uses and no chapter defines: how long a tide is, and whether
it is the world's or each character's, is the director's to say.
'''
