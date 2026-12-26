"""Mirine: data for SLICE-MIRINE.md."""
from ablib import _arc, _st

LAND = dict(title='Mirine', n=10, the='Mirine', people_secs=['9. Mirine'], boss_secs=['5. Mirine'],
            map='a map of the dead city; the Arena is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. Seven creature rows are second and third
bodies of the Titan and of Zeravac, which BESTIARY.md has as one entry each.
'''

WALK = '''
What a character does in the land, start to end. Every step is a quest of section 8. The
land opens on one stone woken, and it has no stone of its own: its line is a Hand's.

1. **The stones.** An apprentice copying inscriptions has found a boundary stone gone
   from its socket. Three small made things carry its chips east. Stop them, find the rest
   in the lime-burner's pile, set it back (MI-H1). Whoever has the Latin letters reads the
   decree on it: no armed man crosses this line.
2. **The gate.** By night the dead garrison challenges at the north gate. Work out the
   night, read the word a sentry scratched inside the arch, say it to the first rank (MI-H2).
3. **The Cistern.** A sparring master who was sold there as a boy sends you to shut the
   Market of Men. The Cistern floods by stages. Open the cages first. Bring out the ledger
   (MI-H3). It names a judge.
4. **The Prefect.** The last governor is at his table, waiting for relief. Bring him the
   emperor's writ, or take his seal and hold his line one night, or fight him (MI-H4).
5. **The Hand.** The Pen sentences in Latin, and each sentence comes true on the ground.
   Know the decree and the watchword, and his guard does not come. Take the charter. His
   brother, the bailiff, asks to hear it read (MI-H5).
6. **The dead city.** A marble arm carried back to its statue (MI-T1). Bread guarded on the
   tombs until the cocks crow (MI-T6). A name for the one who screams in the Baths (MI-T4).
   A gravestone the envoy wants (MI-T3). An apprentice who counts his class as eleven and
   himself (MI-T5).
7. **The giant.** Three places where the empire built on older stone (MI-F1). Twelve jars
   of oil up a scaffold, through harpies, before the bronze giant takes its first step of
   the night (MI-T2). What the empire wrote on its base (MI-F2). The chaplain's count
   against the monk's (MI-F3). Oiled, the Titan stands still. If not, it is for many.
8. **The Arena.** The sand is warm, and a man has kept one brazier lit for thirty years.
   What sleeps under it wakes by the count of bouts fought above. A bird of fire feeds on
   the embers at dusk, and one feather can be taken.
9. **A body's step.** A Veteran names the man behind a gilded mask on the High Street
   (PM-B4).
'''

PLACE_INTRO = '''
Fourteen places. The Arena is built, as `place.arena`, with its gate and its road, and its
row says only what is done there: what lies under it is this sheet's. The Storehouse, the
Sparring Ring and the Threshold of the Dungeon are built too, and three of this land's
quests are given at them.
'''

PLACES = [
 ('mirine', 'Mirine', 'Mirine', 'A dead city of the old empire. Its garrison still keeps the watches.'),
 ('boundary_stones', 'Boundary Stones', 'the boundary stones', 'Four stones ring the dead city, each cut with a decree. One socket is empty.'),
 ('mirine_gate', 'Mirine Gate', 'the north gate of Mirine', 'The dead garrison challenges here by night. A sentry scratched words in it.'),
 ('high_street', 'High Street', 'the High Street', 'The paved street of the dead city, from the north gate to where the harbour was.'),
 ('forum', 'Forum', 'the forum', 'The square of the dead city. Each statue is a citizen with a piece missing.'),
 ('baths', 'Baths', 'the Baths', 'Wet halls and a drain. Something screams here at dusk. Do not follow it.'),
 ('lime_kiln', 'Lime Kiln', 'the kiln behind the Baths', "A lime-burner's kiln. He burns marble for the villages' mortar."),
 ('cistern', 'Cistern', 'the Cistern', 'The old cistern under the city. People are sold on its dry bed by lamplight.'),
 ('prefects_house', "Prefect's House", "the Prefect's House", 'The last governor is still at his table. Bronze lions keep the door.'),
 ('street_of_tombs', 'Street of Tombs', 'the Street of Tombs', 'Tombs along the road out of the city. Some lids are pushed off.'),
 ('aqueduct', 'Aqueduct', 'the aqueduct', 'Arches over the dead city. Harpies roost in them and eat what the dead are left.'),
 ('bronze_giant', 'Bronze Giant', 'the bronze giant', 'A made thing at the end of the High Street. Some mornings it stands elsewhere.'),
 ('harbour_mole', 'Harbour Mole', 'the harbour mole', "Where the harbour was. The empire's stone sits on blocks no crane could lift."),
 ('greeks_camp', "Greeks' Camp", "the Greeks' Camp", "The envoy's camp outside the stones: a silk tent, a chapel tent, a market row."),
]

POSTS = [
 ('an arch over the High Street', 'arch', 'lookout 1, cutthroat 3', 'any', 'the Faithless, pulling the stones'),
 ('east of the empty socket', 'chips', 'homunculus 3', 'any', 'MI-H1: stopped on the way'),
 ('the north gate of Mirine', 'night_watch', 'legion_dead 4', 'night', 'MI-H2: they challenge, and stand down for the word'),
 ('the High Street, a rank on its round', 'street', 'legion_dead 4', 'night', 'the watches of a garrison'),
 ("the High Street, before the Prefect's House", 'mask', 'gilded 1, cutthroat 2', 'any', 'PM-B4'),
 ('the High Street, copying', 'class', 'apprentice 2, homunculus 1', 'any', "those in the School's pay"),
 ('the forum', 'forum', 'walking_statue 3', 'night', 'MI-T1'),
 ('the scaffold on the High Street', 'scaffold', 'harpy 4', 'the night the dead are fed', 'MI-T2'),
 ("the aqueduct's arches", 'arches', 'harpy 4', 'any', 'they eat what is left for the dead'),
 ('the Baths, the halls', 'baths', 'legion_dead 4', 'night', 'the watches of a garrison'),
 ('the Baths, the drain', 'cry', 'screamer 1', 'dusk', 'MI-T4: not followed'),
 ('the Baths, the warm room', 'warm', 'basilisk 1, horned_viper 3', 'any', 'warm ground, this winter'),
 ('the Baths, the diggings', 'diggings', 'automaton 1, homunculus 2', 'any', 'one that ran down and walked off'),
 ("the gate of the Greeks' Camp", 'greek_gate', 'automaton 2', 'any', 'sentries: they leave the peaceful alone'),
 ('the Street of Tombs', 'tombs', 'skeleton 4', 'night', 'MI-T4, MI-T6'),
 ("the same, under the envoy's stone", 'gravestone', 'restless 1', 'when the stone is moved', 'MI-T3'),
 ('the same, over the offerings', 'offerings', 'harpy 4', 'the night the dead are fed', 'MI-T6'),
 ('the same, the second coming', 'offerings#2', 'harpy 4', 'the night the dead are fed', 'MI-T6'),
 ('the night road to the Cistern', 'night_road', 'slaver 2, cutthroat 2', 'night', 'MI-H3'),
 ('the Cistern, the stair', 'pay_chest', 'paymaster 1, cutthroat 4', 'any', 'MI-H3'),
 ('the Cistern, the dry bed', 'market', 'market_master 1, cutthroat 2', 'any', 'MI-H3'),
 ('the same, down the stair', 'market#2', 'legion_dead 2', 'at each quarter of his strength', 'MI-H3: the buyers'),
 ("the door of the Prefect's House", 'lions', 'bronze_lion 2', 'any', 'MI-H4, MI-H5'),
 ('the audience cellar', 'pen', 'hand_pen 1, legion_dead 4', 'any', 'MI-H5'),
 ('the passage outside it', 'pen#2', 'legion_dead 4', 'unless the watchword is said', 'MI-H5: the guard he calls'),
 ("the cellars of the Prefect's House", 'prefect', 'prefect 1, legion_dead 8', 'if it comes to a fight', 'MI-H4'),
 ('the boundary stones, by night', 'line', 'legion_dead 4, skeleton 4', 'the watch', 'MI-H4: the watch'),
 ('the same, the second coming', 'line#2', 'walking_statue 2, legion_dead 4', 'the watch', 'MI-H4'),
 ('the same, before dawn', 'line#3', 'legion_dead 8', 'the watch', 'MI-H4'),
 ('the end of the High Street', 'titan', 'titan_foot 2, titan 1', 'night, unless it was oiled', 'the Titan'),
 ('inside its chest', 'titan#2', 'titan_hoops 1', 'when both feet are down', 'the Titan'),
 ("the Arena's sand", 'sand', 'ember_elemental 3, horned_viper 2', 'night', 'the sand is warm'),
 ('the same, round the brazier', 'brazier', 'ember_elemental 4', 'when the Arena cracks', 'Zeravac: the first stage'),
 ('under the Arena', 'zeravac', 'zeravac 1, zeravac_claw 2, zeravac_tail 1', 'the waking', 'Zeravac'),
 ('the highest arch of the Arena', 'feather', 'firebird 1', 'dusk', 'the Firebird: a feather, not a kill'),
 ('by the Arena Gate', 'donkey', 'orko 1', 'night', 'a ride to one place'),
]

POST_NOTE = '''
BESTIARY.md has a newer pair of bronze lions before the envoy's tent, which only roar: they
are a look, not a post. `lookout`, `restless`, `basilisk`, `slaver` and `gilded` are rows of
earlier sheets, and `cutthroat` is built.
'''

CR = {
 'homunculus': dict(aspects=['fire', 'water'], fights=['firebolt', 'ice_shard', 'slip'],
                    comments=['BESTIARY.md: fire or water, by its flask. One row holds both flasks',
                              'carries = { to = "its master", gives = "fury" }    # stop it on the way (section 10)']),
 'legion_dead': dict(comments=['rank = 4                             # they keep a line and cover each other from the front (section 10)',
                               'stands_down = "the watchword"         # MI-H2 (section 10)']),
 'apprentice': dict(aspects=['electric', 'air'], fights=['wand', 'spark', 'blink'],
                    comments=['BESTIARY.md: one element each. This row is the spark\'s; fire\'s and water\'s differ in one line']),
 'walking_statue': dict(comments=['takes = { slash = 0 }                # statues turn blades (SLICE-QUARRY-HILLS.md 10)',
                                  'weak_side = true                     # each lacks a piece, and that side is flesh (section 10)']),
 'harpy': dict(comments=['under a roof it cannot swoop (section 10)']),
 'screamer': dict(comments=['weakened_by = "a light"              # section 10']),
 'horned_viper': dict(fights=['bite', 'grass_blow']),
 'automaton': dict(body=['re-dress'], comments=['round = ["thrust", "thrust", "charge", "brace"]    # a fixed round of blows (section 10)',
                                               'it leaves the peaceful alone (SLICE-QUEENS-VALE.md 10)']),
 'skeleton': {},
 'market_master': dict(name='The Market-master', a='the Market-master', boss='The Market-master', aspects=['water', 'fire'],
                       fights=['mace', 'snare', 'charge', 'sea_fire', 'bellow'],
                       comments=['BESTIARY.md gives him water. The lamp he throws is `sea_fire`, which is fire\'s: the row has both',
                                 'water = { stages = 3, at = [0.75, 0.5, 0.25] }    # the sluices (SLICE-SALTMARSH.md 10)']),
 'bronze_lion': dict(fights=['bite', 'claw', 'leap', 'tiger_roar']),
 'hand_pen': dict(name='The Pen', a='the Pen', boss='The Pen', fights=['spark', 'static', 'forfeit', 'exile', 'seal_of_silence', 'horn_call'],
                  comments=['warns = "the Latin letters"          # a reader sees each mark a breath early (section 10)',
                            'the Hand is `seal_of_silence` until a sentence can fall on who strikes (section 10)']),
 'prefect': dict(name='The Prefect', a='the Prefect', boss='The Prefect', fights=['sword', 'shield_bash', 'javelins', 'the_tenth', 'war_standard'],
                 comments=['stands_down = ["the writ", "the watch"]    # he can be released by a word (section 10)',
                           'the table pays from the fight only; the watch gives his seal ring']),
 'titan_foot': dict(src='titan', name="Titan's Foot", a='a foot of the Titan', boss=True, loot=False, health=6000, model=None, body=['a made giant in four bodies'],
                    nomodel='a bronze foot the height of a house, a new rig (section 11)',
                    fights=['ground_blow', 'slam', 'trample', 'earthshaker', 'quake'],
                    line='One foot of the bronze giant. The pin of its ankle is as thick as a man.',
                    tip='Break the pins of both ankles and it kneels. Then its arm is a ramp.'),
 'titan': dict(name='Titan', a='the Titan', boss='The Titan', health=6000, model=None, body=['a made giant in four bodies'], still=True,
               nomodel='a bronze head and a hand above the roofs, a new rig (section 11)',
               fights=['electric_blow', 'ground_blow', 'thunderbolt', 'tail_sweep'],
               comments=['the head and the hand: `thunderbolt` is the Eyes and `tail_sweep` the Sweep']),
 'titan_hoops': dict(src='titan', name='The Three Hoops', a='the three hoops', boss=True, loot=False, health=3000, model=None, body=['a made giant in four bodies'], still=True,
                     nomodel='three bronze hoops and a tooth, inside the chest (section 11)',
                     fights=['electric_blow', 'static', 'thunderclap'],
                     line='Three bronze hoops in the chest of the giant, and a tooth hung in them.',
                     tip='Break the hoops. Those outside keep the hand off the door.'),
 'ember_elemental': {},
 'zeravac': dict(name='Zeravac', a='Zeravac', boss='Zeravac', aspects=['fire', 'air'], health=6000, model=None, body=['a dragon whole'], still=True,
                 nomodel='a dragon, a new rig (section 11)',
                 fights=['bite', 'fire_blow', 'gust', 'breath_fire', 'vent', 'ember_rain'],
                 loot=dict(components=4, standard=['core/steel', 'frame/ironwood', 'catalyst/ember', 'gem/garnet'],
                           top=['core/dragonbone', 'frame/whalebone', 'catalyst/ember', 'gem/opal'], coin=5),
                 comments=['yields = { at = 0.25, or = "the brazier lit" }    # a dragon is beaten, not killed',
                           'BESTIARY.md gives him fire. The wings\' Gust is air\'s: this body has both',
                           "BOSSES.md gives a great dragon's top list only: the standard list here is a step below it"]),
 'zeravac_claw': dict(src='zeravac', name="Zeravac's Claw", a="a claw of Zeravac", boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                      nomodel="a dragon's foreleg (section 11)", fights=['claw', 'fire_blow', 'flame_burst'],
                      line='A foreleg of the fire dragon. It rakes whoever stands at the shoulder.',
                      tip='When the foot lifts, step back.'),
 'zeravac_tail': dict(src='zeravac', name="Zeravac's Tail", a="the tail of Zeravac", boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                      nomodel="a dragon's tail (section 11)", fights=['fire_blow', 'flame_burst', 'tail_sweep'],
                      line='The tail of the fire dragon. It guards his back.',
                      tip='When the tail coils, do not stand behind him.'),
 'firebird': dict(name='Firebird', a='the firebird', boss=True, loot=False, fights=['claw', 'fire_blow', 'gust', 'breath_fire', 'swoop'], still=True,
                  rises='{ after_s = 20 }               # struck, it burns and comes back, and gives no feather',
                  comments=['feather = "a hand on the tail, unseen"    # the taking (SLICE-SALTMARSH.md 10)',
                            'the Glare is `breath_fire` and the Wing is `gust`']),
 'orko': dict(health=100, fights=['fists', 'kick'], sight=0, leash=0,
              comments=['ride = { to = "one place" }          # mounted, it grows, and carries its rider there (section 10)',
                        'BESTIARY.md: it does not fight. The two blows are the table\'s, and with no sight it never uses them']),
}

ROW_NOTE = '''
The Titan is four bodies in three rows: two of `titan_foot`, the head and hand as `titan`,
which carries the table, and `titan_hoops`, the room inside its chest. Zeravac is every great
dragon's four bodies in three rows: `zeravac`, the head and wings, two of `zeravac_claw` and
`zeravac_tail`. `market_master`, `hand_pen`, `prefect` and `firebird` are named rows of their
own kind, since each is one of a kind.
'''

def _ring(key, name, comment, aspect, typ, amount, radius, delay, cd, eff, at=500, aim=800, dur=None):
    return '''# %s
[[ability]]
key = "%s"
name = "%s"
slot = "active"
%screature = true
cooldown_ms = %d
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = %d
[ability.step.area_effect]
shape = { cylinder = { radius = %d, height = 192 } }
origin = { aim = %d }
delay_ms = %d
%sdamage = { amount = %d, type = "%s", knockback = 0, stagger = 30 }
effects = [ %s ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true''' % (comment, key, name, ('aspect = "%s"\n' % aspect) if aspect else '', cd, at, radius, aim, delay,
                           ('duration_ms = %d\ninterval_ms = 1000\n' % dur) if dur else '', amount, typ, eff)

ABILITIES = {
 'forfeit': dict(name='Forfeit', loads=True,
  line='A square under one of you. Leave it, or lose every helpful effect you have.',
  leaves='the square: today it is round',
  toml=_ring('forfeit', 'Forfeit', 'A sentence read, a mark under one of you, and what stands in it loses every helpful effect.', 'electric', 'electric', 6, 100, 1500, 12000,
             '{ status = "dispel", duration_ms = 0, target = "area" }')),
 'exile': dict(name='Exile', loads=True,
  line='A line across the room, and he points. Cross to the side he does not point at.',
  leaves='the passage: today whoever stays is thrown back and down, and not out of the room',
  toml='''# A sentence read, a line across the room, and the half he points at is thrown back.
[[ability]]
key = "exile"
name = "Exile"
slot = "active"
aspect = "electric"
creature = true
cooldown_ms = 20000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 2000
[ability.step.area_effect]
shape = { cone = { length = 500, half_angle = 85 } }
origin = "self_feet"
damage = { amount = 8, type = "electric", knockback = 700, stagger = 60 }
effects = [ { status = "knockdown", duration_ms = 1500, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = false
exclude_actor = true'''),
 'javelins': dict(name='Javelins', loads=True,
  line='A rank raises its arms and lanes are marked. Leave the lanes.',
  leaves='the rank: today the three come from the one who commands',
  toml='''# Three javelins down three lanes, each through whoever stands in it.
[[ability]]
key = "javelins"
name = "Javelins"
slot = "active"
creature = true
cooldown_ms = 10000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1200
[ability.step.projectile]
speed = 1000
gravity = 0
radius = 8
lifetime_ms = 1200
damage = { amount = 12, type = "pierce", knockback = 100, stagger = 40 }
pierce = true
spawn = { weapon = [16, 4, -2] }
spread = 24
count = 3'''),
 'the_tenth': dict(name='The Tenth', loads=True,
  line='He points at one of you. Stand together: the blow is shared by all who stand close.',
  leaves='the sharing: today the blow is as heavy on each. It wants `falloff = "shared"`',
  toml=_ring('the_tenth', 'The Tenth', 'He points, a count, and a blow that kills one who stands alone. Shared, it is survived (section 10).', 'ground', 'ground', 40, 90, 2200, 25000,
             '{ status = "stagger", duration_ms = 800, magnitude = 1, target = "area" }', at=800)),
 'vent': dict(name='Vent', loads=True,
  line='A crack in the sand glows. Get off it before it opens.',
  leaves='the crack: today it is a round patch',
  toml=_ring('vent', 'Vent', 'A crack glows, opens, and burns for a while.', 'fire', 'fire', 6, 100, 1500, 8000,
             _st('burn', 3000, 1, 'area'), dur=5000)),
 'ember_rain': dict(name='Ember Rain', loads=True,
  line='Rings are marked on the sand, and embers fall in them. Get out of the rings.',
  leaves='the several rings: today one ring to a cast',
  toml=_ring('ember_rain', 'Ember Rain', 'Rings on the sand, a count, and embers fall in them.', 'fire', 'fire', 14, 130, 1600, 9000,
             _st('burn', 5000, 1, 'area'))),
}

AB_NOTE = '''
`breath_fire` is Zeravac's row of `dragon_breath`, and the Firebird's Glare.
'''

PEOPLE = [
 ('vladislav', 'Vladislav', 'Vladislav', 'An apprentice, copying inscriptions onto wax. One of a class of twelve.', 'high_street'),
 ('teodozije', 'Teodozije', 'Teodozije', "The emperor's envoy, in a silk tent. He says the dead city is his master's.", 'greeks_camp'),
 ('varjak', 'Varjak', 'Varjak', "The envoy's guard: a big northerner of the emperor's axe-guard.", 'greeks_camp', dict(scale=1.15)),
 ('nikifor', 'Nikifor', 'Nikifor', "The envoy's chaplain. He keeps the Greeks' count of the world's years.", 'greeks_camp'),
 ('kalinik', 'Kalinik', 'Kalinik', 'A Greek merchant: oil, silk, glass, and mirrors of polished bronze.', 'greeks_camp'),
 ('dmitar', 'Dmitar', 'Dmitar', "A lime-burner. He burns marble for the villages' mortar.", 'lime_kiln'),
 ('dragamuz', 'Dragamuz', 'Dragamuz', 'The sand-keeper of the Arena. He has kept one brazier lit for thirty years.', 'arena'),
 ('gojslav', 'Gojslav', 'Gojslav', 'A sparring master, the youngest of the three, from Solila.', 'yard_ring'),
 ('godeslav', 'Godeslav', 'Godeslav', 'The Ironclad of the lent squad, in the heaviest harness the Yard has.', 'threshold'),
]

PEOPLE_NOTE = '''
Gojslav and Godeslav stand in Pomer (PEOPLE.md 1 and 5) and each gives one quest that is done
here. MI-H5 is given by Dobrogost the bailiff, who is the Storekeeper and is built: his key
is `storage`, and his `hello` in the table is empty, which a quest-giver's cannot be.
'''

QUESTS = {
 'PM-B4': ('godeslav', 'threshold'),
 'MI-H1': ('vladislav', 'high_street'),
 'MI-H2': ('vladislav', 'mirine_gate', True),
 'MI-H3': ('gojslav', 'yard_ring'),
 'MI-H4': ('vladislav', 'prefects_house'),
 'MI-H5': ('storage', 'storehouse'),
 'MI-T1': ('dmitar', 'lime_kiln', True),
 'MI-T2': ('kalinik', 'greeks_camp'),
 'MI-T3': ('teodozije', 'greeks_camp'),
 'MI-T4': ('nikifor', 'greeks_camp'),
 'MI-T5': ('vladislav', 'high_street'),
 'MI-T6': ('varjak', 'street_of_tombs'),
 'MI-F1': ('vladislav', 'high_street'),
 'MI-F2': ('nikifor', 'bronze_giant'),
 'MI-F3': ('nikifor', 'greeks_camp'),
}

QUEST_NOTE = '''
PM-B4 is a Veteran's second step and is done here (GRAPH.md 3). MI-H3 and MI-H5 are given in
Pomer. MI-T2 and MI-T6 are on the night the dead are fed, which is the year's (QUESTS.md 11).
'''

BOSSES = [
 dict(name='The Market-master', rows=['market_master', 'cutthroat', 'legion_dead'],
  intro='''Rank V, for one or a few: `market_master` and two hirelings on the dry bed, with the chained along
the pillars.''',
  blows=[
   ('Net', '`snare`', 'the cutting: today the net holds for its time'),
   ('Lamp', '`sea_fire`: a pool that burns where the lamp lands', 'the spreading over wet ground'),
   ('The Sluices', 'nothing', 'water that rises and falls, by stages (SLICE-SALTMARSH.md 10); captives (the same), who here shut a sluice each'),
   ('Buyers', 'the post `market#2`: two `legion_dead`', '`call`, to bring them at each quarter (SLICE-QUEENS-VALE.md 10)'),
  ]),
 dict(name='The Pen', rows=['hand_pen', 'legion_dead'],
  intro='''Rank VI, for several, one of the Five Hands: `hand_pen` behind a rank of four `legion_dead`.''',
  blows=[
   ('Forfeit', '`forfeit` (section 6)', 'nothing'),
   ('Exile', '`exile` (section 6): the half he points at is thrown back and down', 'the passage and its lictors: a blow that puts a body out of the room'),
   ('The Hand', '`seal_of_silence`: a ring round one of you', 'a sentence on who strikes (section 10); and its parry, which turns the sentence on him'),
   ('Appeal', '`horn_call`, and the post `pen#2`', '`call`; a word to an enemy (section 10): with the decree and the watchword the guard does not come'),
  ],
  note='''The golden hand writes each word in the air before its mark appears. That is a warning for a reader
(section 10), and it is why MI-H1 and MI-H2 come first.'''),
 dict(name='The Prefect', rows=['prefect', 'legion_dead'],
  intro='''Rank VI, for several, and only if it comes to a fight. The writ and the watch are MI-H4.''',
  blows=[
   ('Javelins', '`javelins` (section 6), from the Prefect himself', 'a rank (section 10), to throw them'),
   ('Advance', 'nothing: the eight stand where they are posted', 'a rank that walks the room as a wall, with a gap at its end'),
   ('The Tenth', '`the_tenth` (section 6)', 'a blow that is shared (section 10)'),
  ],
  note='''The watch is the posts `line`, `line#2` and `line#3` at the boundary stones, held from dusk to dawn
with his seal in hand: a count to hold through (SLICE-QUARRY-HILLS.md 10).'''),
 dict(name='The Titan', rows=['titan_foot', 'titan', 'titan_hoops'],
  intro='''Rank VII, for many, an apex: two feet, the head and hand, and the hoops inside the chest. It does
not walk at all if MI-T2 was done this season.''',
  blows=[
   ('Stride', '`trample` on each foot', 'a lane the length of the street'),
   ('Stamp', '`earthshaker`, and `slam` and `quake`', 'nothing'),
   ('The Eyes', '`thunderbolt` on `titan`', 'the line of light that crawls; the jump to who stands close'),
   ('Sweep', '`tail_sweep` on `titan`', 'the rooftops: the arc is at their height, and jumping down is the answer'),
  ],
  note='''Both feet down, and it kneels: its arm is a ramp to the chest door, and `titan#2` is the room
inside. That is a boss one climbs (section 10). Until it exists the hoops stand in the street.'''),
 dict(name='Zeravac', rows=['zeravac', 'zeravac_claw', 'zeravac_tail', 'ember_elemental'],
  intro='''Rank VII, for many, a great dragon: head, two claws and tail, each a body of 6,000. He wakes by the
count of bouts fought in the Arena, and sleeps again if the brazier is relit at the first stage.''',
  blows=[
   ('Vent', '`vent` (section 6)', 'nothing'),
   ('Ember Rain', '`ember_rain` (section 6)', 'the several rings'),
  ],
  note='''The rest is every great dragon's: `breath_fire`, `claw`, `tail_sweep` and `gust`. The first stage
is the post `brazier`, held against four embers. The sand that burns whoever stands still, and
the patch that water or frost cools, are ground that can be cooled (section 10).'''),
 dict(name='The Firebird', rows=['firebird'],
  intro='''Rank VI, for one or a few: a feather, not a kill.''',
  blows=[
   ('Glare', '`breath_fire`: a marked cone that leaves you Burning', 'a pillar to be behind; and its going until tomorrow, for whoever is seen'),
   ('Wing', '`gust`', 'nothing'),
  ],
  note='''The taking is a hand unseen (SLICE-SALTMARSH.md 10), on a body. Whoever strikes it fights a thing
that `rises`, and gets no feather.'''),
]

MATERIAL_NOTE = '''
None is new. The Titan's top core is `core/giantbone` (SLICE-QUEENS-VALE.md 9), splinters of
the tooth; until its row is in, the list names dragonbone.
'''

RULE_TOKENS = ['rank', 'stands_down', 'warns', 'carries', 'weak_side', 'round', 'ride', 'chest', 'weakened_by', 'feather', 'water',
               'pen', 'line', 'market', 'brazier', 'titan']

RULES_NEW = [
 ('A word to an enemy', 'the watchword at the gate (MI-H2); a name said to a gilded mask (PM-B4); the decree and the watchword against the Appeal; a name said over a grave (MI-T4); the Prefect, released by a word', 'a line a character with the deed may say to an encounter before it fights: `stands_down`', 'the dead garrison is a fight, every night'),
 ('A warning for a reader', 'the Pen', 'a tell shown a breath early to whoever has a deed: `warns`', 'the letters are worth nothing in the fight they were learned for'),
 ('A sentence on who strikes', "the Pen's Hand", 'a status: who strikes while under it takes the blow himself', 'the Hand is a silence'),
 ('A rank', "`legion_dead`; the Prefect's Advance", 'a creature field: `rank = 4`, bodies that keep a line, cover each other from the front, and are taken from the end', 'four spearmen'),
 ('A blow that is shared', "the Prefect's Tenth", 'a falloff: `"shared"`, the amount divided among all it lands on', 'standing together is wrong, as it is everywhere else'),
 ('A boss one climbs', 'the Titan', 'a body that is ground once it kneels, and a room inside it that an encounter opens', 'the hoops stand in the street'),
 ('A count the server keeps', "Zeravac's waking, by the Arena's bouts", 'a number many characters add to, and an encounter that opens at a mark', 'he wakes on a clock, or never'),
 ('Ground that can be cooled', "the Arena's sand over Zeravac", 'a volume whose status a packet of water turns off for a while', 'the menders have nowhere to stand'),
 ('A carrier', '`homunculus`', 'a body that walks to another and gives it a status on arrival: `carries`', 'three weak casters'),
 ('A weak side', '`walking_statue`', 'a creature field: damage counts only from the side of the piece it lacks', 'a heap of health'),
 ('A fixed round of blows', '`automaton`', 'a creature field: `round = [...]`, its blows in one order, always', 'it fights like a man'),
 ('A light that weakens', '`screamer`', 'a carried light, and a status on what it shines on', 'the cry is followed, and nothing comes of not following it'),
 ('Under a roof', 'the covered stair (MI-T2); a tomb\'s doorway (MI-T6)', 'a volume where `swoop` cannot land', 'the harpies come down the stair'),
 ('A ride', '`orko`', 'a body one mounts, which carries its rider to one fixed place and drops whoever strikes it', 'a donkey on a road'),
]

RULES_OLD = [
 ('A reading', 'the decree on the stones (MI-H1); the word in the arch (MI-H2); the lead curse (MI-T4); the base of the giant (MI-F2); the charter, read to the bailiff (MI-H5)'),
 ('`rises`', '`skeleton`; the firebird'),
 ('A choice kept', 'writ, watch or fight (MI-H4); all of the charter or only the names (MI-H5); the stone, sold, refused or copied (MI-T3); the apprentice (MI-T5)'),
 ('A thing carried', 'the arm (MI-T1); twelve jars (MI-T2); the ledger (MI-H3); the writ and the seal (MI-H4); the letter and the dripstone (MI-F3)'),
 ('Night, or a step', 'the garrison by night; the feast when the dead are fed; the screamer at dusk; the Titan, which stands still if it was oiled'),
 ('`call`', "the Pen's Appeal; the Market-master's Buyers; the lookout on the arch"),
 ('Lamps', "the sand-keeper's brazier"),
 ('Enemies that yield', 'Zeravac, at a quarter or when the brazier is lit; the hirelings, when the pay-chest is overturned'),
 ('One who does not strike first', "the automatons at the camp's gate; the Prefect; the garrison, until an armed man crosses the line"),
 ('Water that rises and falls', "the Cistern's three sluices"),
 ('Captives', 'the chained along the pillars, who shut the sluices'),
 ('A hand unseen', "the firebird's feather"),
 ('A table paid without a death', 'Zeravac; the Titan, which stops and is not broken'),
 ('A count to hold through', "the Prefect's watch; the offerings until the cocks crow (MI-T6); the brazier"),
 ('Blows that do not count', 'the statues, which turn blades'),
 ('Ground that does something', 'the warm sand'),
 ('A cart that is walked', 'the statue that walks beside its arm (MI-T1); twelve carriers on the scaffold (MI-T2)'),
 ('A spot a boss walks to', 'the Titan, which walks to where the harbour was'),
]

RULE_NOTE = '''
A word to an enemy is the land's rule: the dead city is held by a decree, and almost every
fight in it has a sentence that ends it. A reading, which the Vale needed first, is its
other half.
'''

LOOKS = [
 ('Props', 'boundary stones, a lead curse, a marble arm, twelve jars and a scaffold, cages and three sluice wheels, a ledger, a writ, a seal ring, a charter, a brazier, a feather', 'none'),
 ('The map', 'a street from a gate to a dead harbour, a forum, baths, a cistern on three levels, a house with cellars, a street of tombs, an aqueduct, a camp outside the stones', 'the Arena, which is built'),
]

CHANGES = [
 ('QUESTS.md', "QV-T5's steps: the old queen's epitaph reads mother of orphans, keeper of widows", "the director's correction from the research: the other wording was a guess"),
]

OPEN = '''
BESTIARY.md's `apprentice` and `homunculus` are kinds that differ by element from one to the
next. Each is one row here. A builder who wants the others copies the row and changes one
line.
'''
