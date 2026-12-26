"""Perun's Brow: data for SLICE-PERUNS-BROW.md."""
from ablib import _arc, _st

LAND = dict(title="Perun's Brow", n=11, the="Perun's Brow", people_secs=["10. Perun's Brow"], boss_secs=["6. Perun's Brow"],
            map='a map of the mountain, of which nothing is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. Five creature rows have no entry of their
own in BESTIARY.md, and seven are second bodies or named kinds of an entry that is there;
section 4.2 says which and why.
'''

WALK = '''
What a character does in the land, start to end. Every step is a quest of section 8. The
land opens on two stones woken. It has three lines: the stone's, which is the Court's; the
Ring's, which is the Horde's; and what lies under both.

1. **The boundary.** The zupan of the Brow sends you to walk the old line with the Court's
   law-speaker, a centaur. Drvar's cutters are forty trees over it. Carry the complaint to
   the foreman, and his answer back (PB-S1). Small lights have the cutters' axes (PB-T1).
2. **The acorn.** Three kams drum up a storm and turn it on the summit's oak. Nobody
   strikes the tree. Put down the kams, lower your weapon when your hair stands, and an
   acorn falls (PB-S2).
3. **Three promises.** The Vila of the Brow tests whoever asks the Court's leave. Do not
   look back in the Grove. Draw no iron while the acorn is planted above Drvar. Give her
   what you are given on the mountain: two silver, and it is real (PB-S3). Then the old
   priest says the oath's oldest form at Kosenc's stone, and you say it after him (PB-S4).
   That is a stone.
4. **With the Court's leave.** The captain of the Vila's archers has a brother who cuts
   (PB-J1). The dark lady in the Roots is fought among her lamps, or shown the acorn and
   walked up to see the sky (PB-J2). Three flights of the winged horse (PB-T6).
5. **The Ring.** A duke's ghost says how it is entered (PB-K1). The beast on the outer
   gate is killed, or loosed (PB-K5). The one-eyed giant on the second bank is fought, or
   given his hammer (PB-K2). Three governors, three standards (PB-K3). Then the sleeper in
   the Eye: silence all nine drums and leave him, or wake him and beat him again (PB-K4).
6. **Beside it.** A krsnik's body guarded till cock-crow, and a white dog helped at a
   crossroads (PB-T2). A wyvern at the griffin's nest (PB-T3). A storm-scholar who sells
   fair weather (PB-T4), and what the thunder dragon says he is owed (PB-T7). A toll-keeper
   three hundred years dead (PB-T5).
7. **Under it.** Two round hollows under one shelf of rock (PB-F1). The Oak's roots along a
   seam like the join in a skull (PB-F2). A bough for the monk (PB-F3).
8. **Two bodies' steps.** A Huntress follows a white hind from dawn to dusk and looses
   nothing (PM-B23). A Whelp carries the satnik's word to the zupan, and sets a long spear
   against a rider (PM-B29).
'''

PLACE_INTRO = '''
Fifteen places of the mountain and one hall in Pomer. Nothing of this land is in the words
table. The Ring is `horde_ring`, since the table's `yard_ring` is called the Ring already.
'''

PLACES = [
 ('peruns_brow', "Perun's Brow", "Perun's Brow", 'A mountain with one oak on its summit. The people say it is a brow.'),
 ('drvar', 'Drvar', 'Drvar', "The woodcutters' camp. It cuts oak for a fleet the king cannot build."),
 ('lower_brow', 'Lower Brow', 'the lower Brow', "Beech woods, huts and a crossroads. By night it is not the shepherds'."),
 ('the_grove', 'The Grove', 'the Grove', 'The wood where no branch may be cut. The lady of the Court keeps it.'),
 ('high_meadows', 'High Meadows', 'the high meadows', 'Meadows under the Stair, on the bounds the Court agreed with the first dukes.'),
 ('thunder_stair', 'Thunder Stair', 'the Thunder Stair', 'The path to the summit. Scholars keep cells on it. A priest pours milk below.'),
 ('kosencs_stone', "Kosenc's Stone", "Kosenc's stone", 'A stone of the Seven on the Stair. It has not spoken to men since the axes came.'),
 ('summit', 'Summit', 'the summit', 'One oak, struck a hundred times and alive. Nobody strikes the tree.'),
 ('griffin_cliffs', 'Griffin Cliffs', 'the Griffin Cliffs', 'Ledges where griffins nest and wyverns rob them. A keeper takes one egg a year.'),
 ('high_pass', 'High Pass', 'the High Pass', 'The road over the mountain. A toll-keeper stands on it who is long dead.'),
 ('the_tarn', 'The Tarn', 'the Tarn', 'Black water high on the Brow. The people say it is an eye.'),
 ('the_roots', 'The Roots', 'the Roots', "Under the Brow, where the Oak's roots come through the roof. Lamps are shot at."),
 ('far_shoulder', 'Far Shoulder', 'the far shoulder', "The Brow's far side, in sight of the Ring. A duke's ghost walks it."),
 ('horde_ring', 'Ring of the Horde', 'the Ring', "The Horde's fort of nine banks, a drum on each, in a hollow like an eye socket."),
 ('the_eye', 'The Eye', 'the Eye', 'The middle of the Ring, inside a rim of bone. The Khagan sleeps here.'),
 ('desimirs_hall', 'Gusici Hall', 'the hall of the Gusici', 'The hall of the Gusici in Pomer. The zupan of the Brow sits by its fire.'),
]

POSTS = [
 ('round Drvar, at the edge of the Grove', 'axes', 'sprite 5', 'any', 'PB-T1: not chased and not killed'),
 ('the beech woods', 'den', 'bear 1', 'any', 'woken by the cutters'),
 ('the wet beech woods', 'newts', 'fire_newt 2', 'after rain', 'no quest'),
 ('the charcoal clamps', 'clamps', 'ember_elemental 2', 'any', 'no quest'),
 ('the lower woods', 'by_night', 'vukodlak 1', 'night', 'by day he is a man with a trade'),
 ('the crossroads on the lower Brow', 'crossroads', 'black_dog 1, white_dog 1', 'midnight to cock-crow', 'PB-T2'),
 ('the rocks of the Brow', 'rocks', 'lynx 1', 'dusk', 'PM-B23: passed, not shot'),
 ('the Brow, where the Shepherd sent them', 'pack', 'shepherds_wolf 4', 'any', 'each hunts what it was given'),
 ('the stumps above Drvar', 'stumps', 'walking_oak 1', 'night', 'PB-S3: it walks down to the stacked trunks'),
 ('the same, on the second promise', 'second_promise', 'shepherds_wolf 4, cutter 3', 'the second promise', 'PB-S3: the leader may only guard'),
 ('the road under the Brow', 'brow_road', 'wolf_rider 3, orc 2', 'dusk', 'PM-B29: gone round; one rider is met on the seventh day'),
 ("the mounds on the Brow's shoulder", 'mounds', 'barrow_dead 1', 'any', 'one in each, on his own slab'),
 ("the Grove's edge", 'hind', 'white_hind 1, boar 1', 'dawn to dusk', 'PM-B23: followed, and nothing loosed'),
 ('the bounds of the Grove, in the trees', 'bounds', 'elf 4', 'any', 'they shoot the axe out of a hand first'),
 ('the outer glades', 'glades', 'satyr 2, thorn_elemental 1', 'any', 'the Grove keeps itself'),
 ('the heart of the Grove', 'heart', 'unicorn 1', 'any', 'not to be killed'),
 ('the high meadows', 'meadows', 'centaur 3', 'any', "PB-S1: they keep the Court's law"),
 ('the top meadow', 'flights', 'winged_horse 1', 'dawn', 'PB-T6: stood, not struck'),
 ('the lower turns of the Thunder Stair', 'stair', 'orc_archer 2, orc 2', 'any', 'PB-S2'),
 ('the open turns of the Stair', 'turns', 'wind_elemental 2, eagle 2', 'any', 'PB-S2'),
 ('a cell on the Stair', 'cell', 'wizard 1, homunculus 3', 'any', "the School's man, not Medivoj"),
 ('the summit paths', 'weather', 'storm_elemental 2', 'a storm', 'PB-S2'),
 ('the summit, the first kam', 'storm', 'kam 1, orc 4', 'a storm', 'PB-S2'),
 ('the same, the second', 'storm#2', 'kam 1, orc 4', 'a storm', 'PB-S2'),
 ('the same, the third', 'storm#3', 'kam 1, orc 4', 'a storm', 'PB-S2'),
 ('the summit, the tree', 'oak', 'old_oak 1, oak_root 2', 'a storm', 'PB-S2: not struck'),
 ('the Griffin Cliffs, the ledges', 'ledges', 'griffin 2', 'any', 'PB-T3: she watches'),
 ('the highest ledge', 'egg_thief', 'wyvern 1', 'any', 'PB-T3'),
 ('the lower ledges', 'drakes', 'drake_electric 2', 'any', 'they rob nests too'),
 ('the High Pass', 'pass', 'wyvern 1, wind_elemental 2', 'any', 'PB-T5'),
 ('the north side of the Brow', 'north_side', 'rime_elemental 3', 'winter', 'no quest'),
 ('the black tarn', 'grmalj', 'grmalj 1, grmalj_claw 2, grmalj_tail 1', 'unless PB-T7 was promised', 'Grmalj'),
 ('the Roots, the way down', 'way_down', 'pale_archer 4', 'night', 'PB-J2: they come up to shoot at lamps'),
 ('the Roots, among the lamps', 'ildina', 'dark_vila 1, pale_archer 4', 'unless she is shown the acorn', 'PB-J2'),
 ('the far shoulder, the watch-fires', 'watch_fires', 'orc 3, goblin 5', 'any', 'PB-K1'),
 ('the outer gate of the Ring', 'behemoth', 'behemoth 1, behemoth_foot 2, orc 4', 'any', 'PB-K5'),
 ('the second bank', 'cyclops', 'cyclops 1', 'unless he has his hammer', 'PB-K2'),
 ("Goras's three banks", 'goras', 'tudun_goras 1, war_drummer 3, orc 6', 'any', 'PB-K3'),
 ("Kilgar's three banks", 'kilgar', 'tudun_kilgar 1, war_drummer 3, wolf_rider 4', 'any', 'PB-K3'),
 ("Kraghak's three banks", 'kraghak', 'tudun_kraghak 1, war_drummer 3, troll 2', 'any', 'PB-K3'),
 ('the Eye', 'khagan', 'khagan 1', 'if he is woken', 'PB-K4'),
 ('the same, a tribute refused', 'khagan#2', 'wolf_rider 4', 'for a drum left sounding', 'PB-K4: wolves'),
 ('the same, another', 'khagan#3', 'orc_archer 6', 'for a drum left sounding', 'PB-K4: a volley'),
 ('the same, another', 'khagan#4', 'legion_dead 4', 'for a drum left sounding', "PB-K4: a rank of the dead empire's guard"),
]

POST_NOTE = '''
The Horde's rows are SLICE-QUARRY-HILLS.md's, and `legion_dead`, `homunculus` and
`ember_elemental` are SLICE-MIRINE.md's. The handlers of the Behemoth are `orc`. The Old Oak
is an encounter of its own, since it strikes the Horde and the people alike (section 10).
'''

CR = {
 'sprite': dict(fights=['thorn', 'air_blow', 'slip']),
 'bear': {},
 'vukodlak': dict(comments=['mends = { per_s = 30, unless = ["root"] }    # thorn stops his healing and holds him (SLICE-QUARRY-HILLS.md 10)',
                            'by day he is a man with a trade, and no post (SLICE-QUEENS-VALE.md 10)']),
 'black_dog': dict(free=dict(name='Black Dog', rank='IV', frame='infiltrator', elems=['air'], fkeys=['bite', 'claw', 'leap', 'vanish'], health=380, might=1.3,
                             new='Four legs', line='A black dog at a crossroads. By day it is somebody, and not from here.',
                             tip='It is the white one\'s fight. Help him, and never strike him.'),
                   a='the black dog', comments=['BESTIARY.md has the kudlak as a man (`vampire`, SLICE-QUEENS-VALE.md 4.4): this is his other shape']),
 'white_dog': dict(free=dict(name='White Dog', rank='IV', frame='striker', elems=[], fkeys=['bite', 'claw', 'leap'], health=380, might=1.3,
                             new='Four legs', line='A white dog at a crossroads. A man lies asleep in a hut, and this is he.',
                             tip='He is on your side. Whatever you do, do not strike him.'),
                   a='the white dog', comments=['side = "people"                      # SLICE-SALTMARSH.md 10', 'a blow from you on him fails PB-T2 (section 10)']),
 'shepherds_wolf': {},
 'walking_oak': dict(model=None, nomodel='a tree that walks, a new rig (section 11)', body=['a tree that walks'],
                     comments=['it roots itself to strike and cannot turn: `stomp` is the rooting']),
 'cutter': dict(free=dict(name='Cutter of Drvar', rank='II', frame='striker', elems=[], fkeys=['axe', 'kick'], health=120,
                          new='Re-dress', line='A woodcutter of Drvar with his axe up. He is frightened, and he is angry.',
                          tip='He is one of the people. He stops when he is down, and so should you.'),
                a='a cutter of Drvar', comments=['yields = { at = 0.5 }                # SLICE-QUEENS-VALE.md 10']),
 'white_hind': dict(free=dict(name='White Hind', rank='I', frame='infiltrator', elems=['grass'], fkeys=['fists', 'kick'], health=100,
                              new='Four legs', line='A white hind at the edge of the Grove. She looks back once, and goes.',
                              tip='Follow her from dawn to dusk. Loose nothing, at her or at what she passes.'),
                    a='the white hind', sight=0, leash=0,
                    comments=['leads = { from = "dawn", to = "dusk" }    # she is followed (section 10)',
                              'she does not fight: the two blows are the table\'s, and with no sight she never uses them']),
 'elf': {},
 'satyr': {},
 'thorn_elemental': {},
 'unicorn': dict(comments=['nothing in the forest forgives its death: the Court\'s leave is lost by it (a deed on the books)']),
 'centaur': {},
 'winged_horse': dict(comments=['it throws whoever grabs at it; stood three times, it lets one hand be put on it (section 10)']),
 'wind_elemental': {},
 'eagle': {},
 'wizard': {},
 'storm_elemental': {},
 'old_oak': dict(name='The Old Oak', a='the Old Oak', boss='The Old Oak', health=6000, might=2.5, model=None, still=True, body=['a tree that walks'],
                 nomodel='the tree itself: a thing of the map that strikes (section 11)',
                 fights=['electric_blow', 'grass_blow', 'thunderbolt', 'entangle', 'great_wind'],
                 comments=['takes = 0                            # nobody strikes the tree, and a blow on it does nothing',
                           'side = "none"                        # it strikes everybody on the summit alike (section 10)',
                           'the table is paid when the third kam is down (SLICE-SALTMARSH.md 10)',
                           'goes_to = { every_s = 90, paces = 10 }    # it walks, and the one dry hollow is elsewhere']),
 'oak_root': dict(free=dict(name='Root of the Oak', rank='III', frame='colossus', elems=['grass'], fkeys=['grass_blow', 'grasp'], health=300,
                            new='A new body', line='A root of the Old Oak, out of the ground and round somebody.',
                            tip='Cut it, and it lets go. It is not the tree.'),
                  a='a root of the Oak', model=None, nomodel='a root, a thing of the map that holds (section 11)', body=['a tree that walks'], still=True),
 'griffin': {},
 'wyvern': {},
 'drake_electric': dict(src='drake', name='Storm Drake', a='a storm drake', aspects=['electric'], fights=['bite', 'claw', 'static', 'tail_sweep'],
                        comments=['BESTIARY.md: the land\'s element. Here it is thunder\'s, and its cone is `static`']),
 'rime_elemental': {},
 'grmalj': dict(name='Grmalj', a='Grmalj', boss='Grmalj', aspects=['electric', 'air'], health=6000, model=None, body=['a dragon whole'], still=True,
                nomodel='a dragon, the rig of SLICE-MIRINE.md 11',
                fights=['bite', 'electric_blow', 'gust', 'breath_electric', 'thunderbolt', 'burrow'],
                loot=dict(components=4, standard=['core/steel', 'frame/ironwood', 'catalyst/thunderstone', 'gem/garnet'],
                          top=['core/dragonbone', 'frame/whalebone', 'catalyst/thunderstone', 'gem/opal'], coin=5),
                comments=['yields = { at = 0.25 }               # a dragon is beaten, not killed',
                          'the Dive is `burrow`; the wings\' Gust is air\'s, so this body has both elements',
                          "BOSSES.md gives a great dragon's top list only: the standard list here is a step below it"]),
 'grmalj_claw': dict(src='grmalj', name="Grmalj's Claw", a='a claw of Grmalj', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                     nomodel="a dragon's foreleg", fights=['claw', 'electric_blow', 'static'],
                     line='A foreleg of the thunder dragon, on the ice.',
                     tip='When the foot lifts, step back. Stay off the ice when the tarn hums.'),
 'grmalj_tail': dict(src='grmalj', name="Grmalj's Tail", a='the tail of Grmalj', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                     nomodel="a dragon's tail", fights=['electric_blow', 'static', 'tail_sweep'],
                     line='The tail of the thunder dragon. It guards his back.',
                     tip='When the tail coils, do not stand behind him.'),
 'pale_archer': dict(comments=['prefers = "who carries a lamp"       # SLICE-QUEENS-VALE.md 10']),
 'dark_vila': dict(name='Ildina', a='Ildina', boss='Ildina', fights=['water_blow', 'chill_wave', 'murk', 'fairy_ring', 'rockfall'],
                   comments=['stands_down = "the acorn, with the Court\'s leave"    # she is walked up to see the sky (SLICE-MIRINE.md 10)',
                             'the Dark is `murk`, and the lamps it puts out are SLICE-QUEENS-VALE.md 10\'s']),
 'behemoth': dict(name='Behemoth', a='the Behemoth', boss='The Behemoth', health=5000, model=None, body=['a great beast in three bodies'],
                  nomodel='a head and horns the size of a gate, a new rig (section 11)',
                  fights=['bite', 'ground_blow', 'trample', 'toss', 'roar'],
                  comments=['chains = 4                           # cut the two rear ones and it can be turned (section 10)',
                            'shuns = "fire"                       # turned with fire, it goes through the gate and away (SLICE-SALTMARSH.md 10)',
                            'the table is paid only if it was killed']),
 'behemoth_foot': dict(src='behemoth', name="Behemoth's Forefoot", a='a forefoot of the Behemoth', boss=True, loot=False, health=5000, model=None,
                       body=['a great beast in three bodies'], nomodel='a forefoot, a new rig (section 11)',
                       fights=['ground_blow', 'slam', 'earthshaker', 'quake'],
                       line='A forefoot of the beast that broke the old walls.',
                       tip='When it lifts, rings are marked. Get out of the rings.'),
 'cyclops': dict(name='Cyclops', a='the Cyclops', boss='The Cyclops', fights=['ground_blow', 'stone_throw', 'rockfall', 'slam', 'whirlwind', 'roar'],
                 comments=['weak_spot = { during = "rockfall" }    # the eye is open only while he lifts (SLICE-QUARRY-HILLS.md 10)',
                           'blinded, he follows the holder by sound, and breaks the gate-post himself (section 10)',
                           'stands_down = "his hammer"            # PB-K2: he takes it and walks out of the Ring']),
 'tudun_goras': dict(src='tudun', name='Goras', a='Goras the Loud', boss='The Tuduns', aspects=['fire'], fights=['greataxe', 'shield_bash', 'roar', 'whirlwind', 'fire_blow'],
                     loot=dict(components=4, standard=['core/iron', 'frame/ash', 'catalyst/ember', 'gem/quartz'], top=['core/steel', 'frame/ironwood', 'catalyst/ember', 'gem/garnet'], coin=3),
                     line='Goras the Loud, of the red standard. While a drum of his sounds, his men are quick.',
                     tip='Silence his drums. Strike from the sides: struck from behind, he turns.',
                     comments=['the War Cry is `roar` and the Cleave is `whirlwind`']),
 'tudun_kilgar': dict(src='tudun', name='Kilgar', a='Kilgar the Flayer', boss='The Tuduns', aspects=['water'], fights=['dagger', 'throwing_knife', 'flaying_hook', 'howl', 'water_blow'],
                      loot=dict(components=4, standard=['core/iron', 'frame/ash', 'catalyst/rime', 'gem/quartz'], top=['core/steel', 'frame/ironwood', 'catalyst/rime', 'gem/garnet'], coin=3),
                      line='Kilgar the Flayer, of the white standard. He rides a white war wolf.',
                      tip='Root the wolf and he is on foot. Whoever bleeds, his pack goes for.',
                      comments=['he is the `rider` of a white war wolf, which is a `wolf_rider` row: Root it and he is on foot (SLICE-QUARRY-HILLS.md 10)',
                                'Loose the Pack is `howl`: every war wolf goes for whoever is Bleeding',
                                'stood_off = "the Shepherd\'s leave"     # the old man\'s own wolves hold his pack off (a deed on the books)']),
 'tudun_kraghak': dict(src='tudun', name='Kraghak', a='Kraghak the Breaker', boss='The Tuduns', aspects=['ground'], fights=['warhammer', 'stone_throw', 'trample', 'earthshaker', 'quake'],
                       loot=dict(components=4, standard=['core/iron', 'frame/ash', 'catalyst/basalt', 'gem/quartz'], top=['core/steel', 'frame/ironwood', 'catalyst/basalt', 'gem/garnet'], coin=3),
                       line='Kraghak the Breaker, of the black standard. He has trolls on chains and a ram.',
                       tip='When he strikes the bank, cross to the half that stays. Burn his trolls.',
                       comments=["the Ram's Head is `trample`; the Break is a room that turns (SLICE-QUARRY-HILLS.md 10)"]),
 'khagan': dict(name='The Khagan', a='the Khagan', boss='The Khagan', fights=['spear', 'ground_blow', 'tribute', 'thunderbolt', 'quake', 'roar'],
                comments=['drums = 9                            # he wakes to as many as still sound: each gives him one tribute (section 10)',
                          'asleep, he cannot be hurt: no post until he is woken']),
}

ROW_NOTE = '''
Five rows have no entry in BESTIARY.md: the two dogs of PB-T2, the white hind of PM-B23, the
cutters of the second promise, who are people, and `oak_root`, which BOSSES.md says is a body.
Grmalj is every great dragon's four bodies in three rows. The Behemoth is three bodies of
5,000 in two rows. The three tuduns are three rows of one entry, each with his own element,
which is his standard's. `drake_electric` is the Brow's drake: BESTIARY.md's `drake` takes its
land's element, and the Ponor's and the Shore's are rows of their own sheets. The Vila of the
Brow is not fought and has no creature row: she is a person of section 7.
'''

ABILITIES = {
 'great_wind': dict(name='Great Wind', loads=True,
  line='The crown leans. Hold on to rock, or be thrown.',
  leaves='the rock: holding on is standing against something fixed, which is the map\'s',
  toml='''# The crown leans, and everything on the summit is thrown back from the tree.
[[ability]]
key = "great_wind"
name = "Great Wind"
slot = "active"
creature = true
cooldown_ms = 20000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cylinder = { radius = 480, height = 256 } }
origin = "self_feet"
damage = { amount = 2, type = "blunt", knockback = 700, stagger = 60 }
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true'''),
 'flaying_hook': dict(name='Flaying Hook', loads=True,
  line='He whirls a hook. The one it takes is dragged to him, and bleeds.',
  leaves='the pull: today the one it lands on is Rooted where they stand. It wants `pull`',
  toml='''# A thrown hook: Rooted and Bleeding. The pull is the verb `hot_chain` waits for too.
[[ability]]
key = "flaying_hook"
name = "Flaying Hook"
slot = "active"
creature = true
cooldown_ms = 12000
move_scale = 0.3
interrupt = "on_stagger"
[[ability.step]]
at_ms = 700
[ability.step.projectile]
speed = 1000
gravity = 0
radius = 10
lifetime_ms = 700
damage = { amount = 6, type = "pierce", knockback = 0, stagger = 20 }
spawn = { weapon = [16, 4, -2] }
spread = 0
on_hit = [
  { status = ''' + _st('root', 1500, 0, 'hit') + ''' },
  { status = ''' + _st('bleed', 8000, 1, 'hit') + ''' },
]
# pull = { to = "actor" }           # a new verb: the one it lands on is dragged to the thrower'''),
 'toss': dict(name='Toss', loads=True,
  line='A horn goes under one of you, and that one is thrown. Menders, be ready.',
  leaves='nothing',
  toml='''# A horn under one body: thrown up, and hurt by the landing.
[[ability]]
key = "toss"
name = "Toss"
slot = "active"
creature = true
cooldown_ms = 11000
move_scale = 0.2
interrupt = "never"
[[ability.step]]
at_ms = 0
''' + _arc(140, 40, 700, 20, 'pierce', 500, 80, targets=1, parry='false', rec=600, hs=60, hh=60, active=100) + '''
[[ability.step]]
at_ms = 700
apply_status = { status = "launched", duration_ms = 1200, magnitude = 1, target = "hit" }'''),
 'tribute': dict(name='Tribute', loads=True,
  line='A golden ring under you. Stand in it and be taxed, or step out and fight.',
  leaves='a ring under each of you; that he mends only when somebody stood in it; what comes for a refusal (section 10)',
  toml='''# A golden ring under one of you. Whoever stands in it is struck hard, and he mends.
[[ability]]
key = "tribute"
name = "Tribute"
slot = "active"
aspect = "ground"
creature = true
cooldown_ms = 20000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 800
[ability.step.area_effect]
shape = { cylinder = { radius = 100, height = 192 } }
origin = { aim = 900 }
delay_ms = 2500
damage = { amount = 30, type = "ground", knockback = 0, stagger = 60 }
falloff = "none"
max_targets = 4
requires_los = false
exclude_actor = true
[[ability.step]]
at_ms = 3300
apply_status = ''' + _st('regen', 6000, 20, 'actor')),
}

AB_NOTE = '''
`breath_electric` is Grmalj's row of `dragon_breath`. `hail` is the wizard's, and is air's
row: the cold is in what it leaves.
'''

PEOPLE = [
 ('desimir', 'Desimir', 'Desimir', 'Head of the Gusici, zupan of the Brow. He keeps the High Pass, and is old.', 'desimirs_hall'),
 ('bratomir', 'Bratomir', 'Bratomir', 'Foreman of Drvar. He cuts oak for a fleet the king cannot build.', 'drvar'),
 ('dragovit', 'Dragovit', 'Dragovit', "The krsnik, in a shepherd's hut. He was born in a caul, and goes out at night.", 'lower_brow'),
 ('svetoslav', 'Svetoslav', 'Svetoslav', 'The old priest of the oak, the last of his kind on the Brow. He pours milk.', 'thunder_stair'),
 ('kitovras', 'Kitovras', 'Kitovras', "A centaur, the Court's law-speaker. The name is what the people call him.", 'high_meadows', dict(nomodel='a centaur: four legs and a man\'s upper body')),
 ('vila_of_brow', 'The Vila of the Brow', 'the Vila of the Brow', 'The lady of the Green Court on this mountain. She tests whoever asks her leave.', 'the_grove'),
 ('alerija', 'Alerija', 'Alerija', "An elf, a tracker of the Court. She speaks to those who have the Court's leave.", 'drvar'),
 ('gelun', 'Gelun', 'Gelun', "Captain of the Vila's archers, in the Grove. He asks nothing.", 'the_grove'),
 ('vojnomir', 'Vojnomir', 'Vojnomir', "A duke's ghost on the far shoulder. He broke the Ring once, long ago.", 'far_shoulder'),
 ('grgur', 'Grgur', 'Grgur', 'The griffin-keeper, in a hut under the cliffs. He takes one egg a year.', 'griffin_cliffs'),
 ('lotar', 'Lotar', 'Lotar', 'A Frankish toll-keeper, long dead. He takes toll for an emperor nobody remembers.', 'high_pass'),
 ('medivoj', 'Medivoj', 'Medivoj', 'A storm-scholar in a cell on the Stair. He wants to ride the thunder dragon.', 'thunder_stair'),
]

PEOPLE_NOTE = '''
Desimir is PEOPLE.md 2's and stands in Pomer. Alerija stands in the trees above Drvar, and
her place is `drvar`. The Vila of the Brow has an entry in BESTIARY.md and no fight:
`vila_of_brow` is a person, as the Vila of the Spring is in the Vale.
'''

QUESTS = {
 'PM-B23': ('vila_of_brow', 'the_grove'),
 'PM-B29': ('hranimir', 'yard_ring'),
 'PB-S1': ('desimir', 'desimirs_hall'),
 'PB-S2': ('svetoslav', 'thunder_stair'),
 'PB-S3': ('vila_of_brow', 'the_grove'),
 'PB-S4': ('svetoslav', 'kosencs_stone'),
 'PB-J1': ('gelun', 'the_grove'),
 'PB-J2': ('alerija', 'drvar'),
 'PB-K1': ('vojnomir', 'far_shoulder'),
 'PB-K2': ('tral', 'klesari'),
 'PB-K3': ('desimir', 'desimirs_hall'),
 'PB-K4': ('vojnomir', 'the_eye'),
 'PB-K5': ('vojnomir', 'far_shoulder'),
 'PB-T1': ('bratomir', 'drvar'),
 'PB-T2': ('dragovit', 'lower_brow'),
 'PB-T3': ('grgur', 'griffin_cliffs'),
 'PB-T4': ('medivoj', 'thunder_stair'),
 'PB-T5': ('lotar', 'high_pass'),
 'PB-T6': ('vila_of_brow', 'high_meadows'),
 'PB-T7': ('medivoj', 'thunder_stair'),
 'PB-F1': ('grgur', 'griffin_cliffs'),
 'PB-F2': ('alerija', 'the_roots'),
 'PB-F3': ('svetoslav', 'summit'),
}

QUEST_NOTE = '''
PM-B23 is a Huntress's third step and PM-B29 a Whelp's third; both are done here
(GRAPH.md 3). PB-S1 and PB-K3 are given in Pomer, and PB-K2 in Klesari.
'''

BOSSES = [
 dict(name="The Vila's test", rows=[],
  intro='''Rank VII, for one, and not a kill: three promises, and no blow of hers. BOSSES.md prints no blow in
bold. Each promise is a rule.''',
  blows=[
   ('The first: do not look back', 'nothing', 'a walk that fails on turning (section 10)'),
   ('The second: draw no iron', 'the post `second_promise`, and `walking_oak` at `stumps`: your squad fights them', 'a hand that may not strike (section 10): you may guard, and nothing else'),
   ('The third: give back what is given', 'nothing', 'a choice kept (SLICE-QUEENS-VALE.md 10), on two silver that spend like any other'),
  ]),
 dict(name='Ildina', rows=['dark_vila', 'pale_archer'],
  intro='''Rank VI, for several, or no fight at all: `dark_vila` and four `pale_archer` among lamps.''',
  blows=[
   ('Dark', '`murk` (SLICE-QUEENS-VALE.md 6)', 'lamps (SLICE-QUEENS-VALE.md 10): each one she puts out must be relit, and without one her blows are only heard'),
   ('The Ring', '`fairy_ring`', 'the pulling out: today the ring holds for its time'),
   ('Root-fall', '`rockfall` (SLICE-QUARRY-HILLS.md 6)', 'the several rings'),
  ]),
 dict(name='The Old Oak', rows=['old_oak', 'oak_root', 'kam', 'orc'],
  intro='''Rank VII, for many, an apex, and not felled. The enemy is three kams, each in a ring of four orcs:
the posts `storm`, `storm#2` and `storm#3`. The tree is the post `oak`, and strikes both sides.''',
  blows=[
   ('Bolt', '`thunderbolt` (SLICE-QUARRY-HILLS.md 6)', 'a mind that goes first for whoever has a weapon raised: a hand that may not strike, read by an enemy'),
   ('Roots', '`entangle`, and two of `oak_root` standing', 'a blow that leaves a body (SLICE-QUARRY-HILLS.md 10): the root that seizes'),
   ('Wind', '`great_wind` (section 6)', 'rock to hold on to'),
   ('It walks', 'nothing', 'a spot a boss walks to (SLICE-QUARRY-HILLS.md 10): ten paces, and the dry hollow is elsewhere'),
  ],
  note='''Each kam down is a third of the storm gone: weather (section 10). The acorn falls, and the table is
paid, when the third is down.'''),
 dict(name='Grmalj', rows=['grmalj', 'grmalj_claw', 'grmalj_tail'],
  intro='''Rank VII, for many, a great dragon: head, two claws and tail, on the tarn's shore and its ice. He is
not fought by one who has promised him what he is owed (PB-T7).''',
  blows=[
   ('Chain Bolt', '`thunderbolt`', 'the jump from one of you to the next'),
   ('The Water', 'nothing', 'a room that turns (SLICE-QUARRY-HILLS.md 10): the tarn and its ice are a named ground, struck after a hum'),
   ('Dive', '`burrow`: gone, and up under somebody', 'the ripples, which are the client\'s'),
  ],
  note='''The rest is every great dragon's: `breath_electric`, `claw`, `tail_sweep` and `gust`.'''),
 dict(name='The Behemoth', rows=['behemoth', 'behemoth_foot', 'orc'],
  intro='''Rank VII, for twelve or for many: a head and two forefeet, each a body of 5,000, and four handlers.''',
  blows=[
   ('Gore', '`trample` on the head', 'nothing'),
   ('Stamp', '`earthshaker`, `slam` and `quake` on each forefoot', 'nothing'),
   ('Toss', '`toss` (section 6)', 'nothing'),
   ('Bawl', '`roar` (SLICE-QUARRY-HILLS.md 6)', 'the brace'),
  ],
  note='''Killing it is long. The other way is chains that are cut (section 10) and one that keeps off fire
(SLICE-SALTMARSH.md 10): it goes through the gate of the first bank, and nothing is paid.'''),
 dict(name='The Cyclops', rows=['cyclops'],
  intro='''Rank VI, for several: he is the gate of the second bank. He is not fought by one who brings him his
hammer (PB-K2).''',
  blows=[
   ('Boulder', '`rockfall`, and `stone_throw` between', 'a weak spot (SLICE-QUARRY-HILLS.md 10): the eye, open only while he lifts'),
  ],
  note='''Blinded, he flails: `whirlwind`. Then he follows the holder's noise, and breaks the gate-post
himself: one that follows a light (SLICE-QUEENS-VALE.md 10), with a sound for the light.'''),
 dict(name='The Tuduns', rows=['tudun_goras', 'tudun_kilgar', 'tudun_kraghak', 'war_drummer'],
  intro='''Rank VI each, for twelve, three fights: three rows, each with three drummers. BOSSES.md prints each
man's blows under his name.''',
  blows=[
   ('War Cry', '`roar` on `tudun_goras`', 'the brace'),
   ('Cleave', '`whirlwind` on `tudun_goras`', 'the turn: it should come only when he is struck from behind'),
   ('Hook', '`flaying_hook` on `tudun_kilgar` (section 6)', 'a pull (section 10)'),
   ('Loose the Pack', '`howl` on `tudun_kilgar`', '`call` (SLICE-QUEENS-VALE.md 10), and a pack that goes for whoever bleeds'),
   ('Break', 'nothing', 'a room that turns (SLICE-QUARRY-HILLS.md 10): half the bank slides into the ditch'),
   ("Ram's Head", '`trample` on `tudun_kraghak`', 'nothing'),
  ],
  note='''While a drum sounds on a bank its men are Quickened: `tail_wind`, which is built. A standard taken
is a deed on the books, and three are counted.'''),
 dict(name='The Khagan', rows=['khagan'],
  intro='''Rank VII, for twelve: one body of 6,000, in the Eye. Asleep he cannot be hurt and has no post.''',
  blows=[
   ('Tribute', '`tribute` (section 6): one ring, a heavy blow, and he mends', 'a ring under each of you; the posts `khagan#2` to `khagan#4`, which come for a refusal (`call`)'),
   ('The Standard', '`thunderbolt`', 'rings along the rim of bone, and the overhang to stand under'),
   ('The Old Land', 'nothing', 'a room that turns (SLICE-QUARRY-HILLS.md 10)'),
  ],
  note='''He wakes to as many drums as still sound, and each gives him one tribute: strength set before the
fight (section 10). With none of that built he is one big body, which is the fight of whoever
silenced eight.'''),
]

MATERIAL_NOTE = '''
None is new. The Khagan's top core is `core/giantbone` (SLICE-QUEENS-VALE.md 9), from the
Eye's rim.
'''

RULE_TOKENS = ['leads', 'chains', 'drums', 'rider', 'stood_off', 'stands_down', 'prefers', 'shuns', 'side', 'weak_spot', 'goes_to', 'takes', 'pull', 'mends',
               'storm', 'oak', 'stumps', 'second_promise', 'khagan']

RULES_NEW = [
 ('A walk that fails on turning', 'the first promise (PB-S3)', 'a path that begins again when the walker turns to face what is behind', 'a walk through a wood'),
 ('A hand that may not strike', 'the second promise (PB-S3); the hind (PM-B23); the winged horse (PB-T6); the white dog (PB-T2); the sprites (PB-T1); the Oak', 'a quest state that locks the character\'s blows, or fails on one; the guard is left', 'every promise of the land is kept by not noticing it'),
 ('A third side', 'the Old Oak, which strikes both; the griffin, who watches', 'a post that is nobody\'s, and strikes whoever is nearest: `side = "none"`', 'the tree is the Horde\'s, or it is scenery'),
 ('Weather', 'the storm the kams drum up (PB-S2); a clear week (PB-T4); after rain; the Thunderer\'s day', 'a state of a land with a clock and a hand on it, which posts and blows can read', 'the storm is always on, and the scholar sells nothing'),
 ('Strength set before the fight', 'the Khagan and his nine drums', 'a count of things left standing, read by a row when it wakes: `drums`', 'silencing the drums is for nothing'),
 ('One that is followed', 'the white hind (PM-B23); the centaur who walks the line (PB-S1); the ghost on the shoulder (PB-K1)', 'a body that keeps to a path and waits for whoever follows: `leads`', 'a marker on a map'),
 ('Chains that are cut', "the Behemoth's four", 'a thing with health that holds a body to a post', 'it is killed, always, which is long'),
 ('A pull', "Kilgar's Hook; and `hot_chain` in the Ponor", 'a verb: the one a blow lands on is dragged to the striker', 'the hook only holds'),
]

RULES_OLD = [
 ('A reading', "the oath's oldest form, said exactly (PB-S4)"),
 ('A choice kept', 'the two silver (PB-S3); the brother (PB-J1); Ildina, fought or walked up (PB-J2); the sleeper (PB-K4); the beast (PB-K5); milk, the priest or the School (PB-T4); what Lotar is told (PB-T5)'),
 ('A thing carried', 'the acorn; the complaint and the answer (PB-S1); the hammer (PB-K2); a standard (PB-K3); the denar (PB-T5); the bough (PB-F3); a word, carried word for word (PM-B29)'),
 ('Night, or a step', 'the vukodlak; the krsnik at midnight; the cyclops with his hammer; Grmalj after the promise; the Khagan asleep'),
 ('`call`', "Kilgar's pack; the Khagan's tributes"),
 ('Men who stand with you', "the white dog (PB-T2); the Shepherd's wolves at Kilgar's bank; your squad on the second promise"),
 ('Lamps', "Ildina's"),
 ('Enemies that yield', 'Grmalj at a quarter; the cutters'),
 ('One who does not strike first', 'the unicorn; the centaurs; the griffin; the bear until it is woken'),
 ('One that follows a light', 'the pale archers, who aim at the lamp; the blinded cyclops, who follows a sound'),
 ('A word to an enemy', 'the acorn shown to Ildina; the boundary\'s words said to the sprites (PB-T1)'),
 ('A count to hold through', 'the krsnik until cock-crow (PB-T2); the storm (PB-S2)'),
 ('A table paid without a death', 'the Old Oak; Grmalj'),
 ('A blow that leaves a body', "the Oak's roots"),
 ('A spot a boss walks to', 'the Oak, which walks'),
 ('A room that turns', "Grmalj's Water; Kraghak's Break; the Khagan's Old Land"),
 ('Two bodies that part', 'Kilgar on his wolf; the wolf riders'),
 ('`mends`', 'the vukodlak; Kraghak\'s trolls'),
 ('Blows that do not count', 'the Oak; the Khagan asleep; the cyclops but for his eye'),
 ('One that keeps off fire', 'the Behemoth, turned'),
 ('A hand unseen', "the Breaker's tent (PB-K2); the cutters' path (PM-B29)"),
 ('A count the server keeps', 'what the hind leads to (PM-B23): a fire, a saw-pit or a grey root, by what the server has done'),
 ('A ride', 'the winged horse: one rider, once a season, and never to a war'),
]

RULE_NOTE = '''
A hand that may not strike is this land's rule: the Court's whole line is things not done.
Weather is its second, and the summit is nothing without it.
'''

LOOKS = [
 ('Props', 'an acorn, axes in tree-tops, lamps, nine drums, three horse-tail standards, four chains and posts, a hammer, a denar, a caul-thread, a long spear, milk', 'none'),
 ('The map', 'a camp, a grove, a stair with cells and a stone, a summit with one tree, cliffs, a pass, a tarn, a cave of roots, a fort of nine banks round a hollow', 'nothing'),
]

CHANGES = []

OPEN = '''
The Ring is for twelve, and BOSSES.md has it as three fights and a sleeper. Whether its nine
banks are one place or nine is the map's to say; the posts here are one to a governor.
'''
