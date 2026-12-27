"""The Unsworn Shore: data for SLICE-UNSWORN-SHORE.md."""
from ablib import _arc, _st, head, s_arc, s_status, s_area, dmg, cyl, cone, aim, FEET, ring, rows

LAND = dict(title='The Unsworn Shore', n=12, the='the Unsworn Shore', people_secs=['11. The Unsworn Shore'], boss_secs=['7. The Unsworn Shore'],
            map='a map of the shore, of which nothing is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. The land has no stone: nobody swore
here. It is the one land where a sworn character is the stranger.
'''

WALK = '''
What a character does in the land, start to end. Every step is a quest of section 8. The
land opens on two stones woken. It has one line, the Purse's, and a town that keeps one law.

1. **Guest-right.** In Jaga's house nobody draws and nobody steals. A Thief is left a purse,
   then a ring, then a key, three nights running, and leaves each (PM-B16). Everything else
   in Vala follows from that house.
2. **The Purse.** The head of the Kacici paid a kinsman's passage south, to get a disgrace
   out of the country (US-H1). The ship's master set him down at Vala, where he sold a
   banner and then himself (US-H2). A naga keeps the treasury door for three binders' unpaid
   wages: get her the Binder's written word and she leaves (US-H3). Then the hearing: argue
   before the Binder that a man cannot sell what is the kingdom's, or fight the lord of the
   ifrits on his brass (US-H4). Freed, the Purse runs up the cliff stair (US-H5).
3. **The prince.** Put out the wreckers' false lights and the prince of Vala owes one favour
   (US-T1). It frees forty people in a hold, or brings three ships to the king, and it is the
   only one (US-T2, US-T4). His fourth ship is brought home past the Kraken (US-T8). His
   father knocks at night in the upper town (US-T9).
4. **The sea.** A song the siren has not heard (US-T3). A wind in three knots (US-T5). Three
   donkeys that each go to one place (US-T6). The kingdom's tenth of salt, carried up the
   Stack while the dragon is away (US-T7).
5. **The Causeway.** Three stones set back are the Reef-keeper's toll (US-F1). Under each
   great stone is a hollow, and the stones can be counted by touch: five that are joined,
   then twenty-four, and the last seven are smaller (US-F2). A back has a head. This one has
   none (US-F3).
6. **Three bodies' steps.** A Brute takes the low end of a stone that wants four hands
   (PM-B21). A Thief keeps guest-right (PM-B16), and lifts the Purse's tally sticks from the
   counting hall (PM-B31).
'''

PLACE_INTRO = '''
Eighteen places of the shore and one hall in Pomer. Nothing of this land is in the words
table.
'''

PLACES = [
 ('unsworn_shore', 'Unsworn Shore', 'the Unsworn Shore', 'Cliffs, coves and sea caves. Nobody swore here, and nothing shields the sworn.'),
 ('vala', 'Vala', 'Vala', 'The corsair town, in a cleft no chart shows. It keeps one law, and keeps it.'),
 ('jagas_house', "Jaga's House", "Jaga's house", 'The house where guest-right is kept. Nobody draws here and nobody steals.'),
 ('vala_quay', 'Quay of Vala', 'the quay of Vala', 'Ships that owe nobody an oath. One has forty people in its hold.'),
 ('cleft_hall', 'Hall in the Cleft', 'the hall in the cleft', "The hall of the prince of Vala. His father lies under its threshold stone."),
 ('upper_town', 'Upper Town', 'the upper town', 'The old houses of Vala. After midnight somebody knocks. Do not open.'),
 ('wreckers_lights', "Wreckers' Lights", "the Wreckers' Lights", "A cliff path with false lights. The light you walk toward is the wrecker's."),
 ('siren_rocks', 'Siren Rocks', 'the Siren Rocks', 'Rocks off the shore. Whoever hears the song walks into the sea. One siren talks.'),
 ('wreck_hut', 'Hut of Wreck-timber', 'the hut of wreck-timber', "The sea-witch's hut on the rocks. She sells wind in a knotted rope."),
 ('white_house', 'White House', 'the white house', "The Binder's house above the Brass Caves. He keeps spirits in brass."),
 ('brass_caves', 'Brass Caves', 'the Brass Caves', "A binder's treasury in the cliff. Genies keep the outer doors."),
 ('treasury_door', 'Treasury Door', 'the treasury door', 'A naga keeps it. Three binders running have not paid her.'),
 ('counting_hall', 'Counting Hall', 'the counting hall', 'Brass plates underfoot. The lord of the ifrits holds every deed here.'),
 ('cliff_stair', 'Cliff Stair', 'the cliff stair', 'The stair from the caves to the cliff top. At the top there is nowhere left.'),
 ('giants_causeway', "Giant's Causeway", "the Giant's Causeway", "A reef of great stones running out to sea. The corsairs' breakwater."),
 ('causeways_end', "Causeway's End", "the Causeway's end", 'The last stone, and deep water after it. A back has a head. This one has none.'),
 ('the_channel', 'The Channel', 'the channel', 'The water between the Causeway and the Stack. A serpent as long as the reef.'),
 ('the_stack', 'The Stack', 'the Stack', 'A rock in the sea with a watch-fire on it. A tenth of every cargo is left here.'),
 ('kacic_hall', 'Kacici Hall', 'the hall of the Kacici', 'The hall by the harbour stair in Pomer. The sea watch sits here, with no ships.'),
]

POSTS = [
 ("Vala, for whoever breaks its peace", 'peace', 'corsair 6', 'guest-right broken', 'in Vala they fight nobody else'),
 ('the upper town, the door of the hall', 'old_prince', 'vampire 1', 'the night after his grave is staked', 'US-T9'),
 ("the road under Vala's cliff", 'donkeys', 'orko 3', 'dusk', 'US-T6: ridden, not fought'),
 ('the cliff path, the first light', 'lights', 'wrecker 1, corsair 2', 'night', 'US-T1'),
 ('the same, the second light', 'lights#2', 'wrecker 1, corsair 2', 'night', 'US-T1'),
 ('the same, the third light', 'lights#3', 'wrecker 2, corsair 2', 'night', 'US-T1'),
 ('the Siren Rocks, out of reach', 'song', 'siren 3', 'any', 'US-T3: one of them talks, and is a person'),
 ('the hut of wreck-timber', 'cheated', 'sea_witch 1', 'if she is cheated', 'US-T5: until then she is Vrana'),
 ('the channel at the Siren Rocks', 'rocks_channel', 'shark 2', 'any', 'no quest'),
 ('the outer doors of the Brass Caves', 'outer_doors', 'genie 2', 'any', 'US-H3: each has a vessel in the room'),
 ('the inner halls', 'inner_halls', 'ifrit 2', 'any', 'US-H3'),
 ('the same, further in', 'inner_halls#2', 'ifrit 2', 'any', 'US-H4'),
 ('the treasury door', 'naga', 'naga 1', 'unless she has her wages in writing', 'US-H3'),
 ('the counting hall', 'rangaros', 'rangaros 1, ifrit 2', 'unless the hearing is won', 'US-H4'),
 ('the counting hall, at its counting', 'counting', 'cutthroat 3, lookout 2, paymaster 1', 'by day', 'PM-B31: passed unseen'),
 ('the caves, then the cliff stair', 'purse', 'hand_purse 1', 'once the deed is void, or its holder beaten', 'US-H5'),
 ("the Giant's Causeway, waist-deep", 'reef_keeper', 'sea_giant 1', 'unless his toll is paid', 'US-F1: then he is the Reef-keeper'),
 ('the hollow stones of the Causeway', 'hollows', 'bone_louse 5', 'any', 'US-F2'),
 ('the Causeway, under whoever stands still', 'tunnels', 'bone_borer 1', 'any', 'US-F1'),
 ('the Causeway, in the wind', 'reef_wind', 'wind_elemental 2', 'any', 'no quest'),
 ('the low gaps of the Causeway', 'gaps', 'shark 1', 'when a wave washes over', "the Sea Giant's Wave"),
 ('the channel', 'serpent', 'sea_serpent 1, sea_serpent_coil 1', 'any', 'PM-B21, US-F1: it comes to look'),
 ("the deep water off the Causeway's end", 'kraken', 'kraken 4, kraken_hold 4', 'when the fourth ship sails', 'US-T8'),
 ('the sea caves under the Stack', 'sea_caves', 'drake_air 3', 'any', 'no quest'),
 ('the top of the Stack', 'vihor', 'vihor 1, vihor_claw 2, vihor_tail 1', 'when the watch-fire is out', 'Vihor: US-T7 is done while he is away'),
]

POST_NOTE = '''
`vampire`, `bone_louse`, `lookout` and the built `cutthroat` are SLICE-QUEENS-VALE.md's;
`bone_borer` and `paymaster` are SLICE-QUARRY-HILLS.md's; `shark` is SLICE-SALTMARSH.md's;
`orko` is SLICE-MIRINE.md's; `wind_elemental` is SLICE-PERUNS-BROW.md's. In Vala
nothing is posted against a guest. The slavers on the quay are not fought there: to draw
steel in Vala ends guest-right for good (section 10).
'''

CR = {
 'corsair': dict(comments=['yields = { at = 0.3 }                # SLICE-QUEENS-VALE.md 10']),
 'wrecker': dict(comments=['lamp = true                          # put out his lantern and he is blind (SLICE-QUEENS-VALE.md 10)']),
 'siren': dict(model=None, nomodel="a woman's upper body on a seal's, a new rig (section 11)", body=["a woman's upper body on a seal's"], fights=['ice_shard', 'water_blow', 'siren_song', 'screech'],
               comments=['perch = { takes = 0 }                # out of reach on her rock (SLICE-QUARRY-HILLS.md 10)',
                         'a shout ends her song on those who hear it (section 10)']),
 'sea_witch': dict(a='the sea-witch', fights=['water_blow', 'chill_wave', 'thunderbolt', 'murk', 'static', 'three_knots'],
                   comments=['she is Vrana, a person of section 7, until somebody cheats her',
                             'the three knots are `three_knots`: a stagger before the third stops the storm']),
 'genie': dict(model=None, nomodel='shapeless below the waist, a new rig (section 11)', body=['shapeless below the waist'],
               comments=['vessel = { health = 200 }            # it is bound to a vessel in the room: reach that (SLICE-PERUNS-BROW.md 10)']),
 'ifrit': dict(comments=['coat = { takes = 0.3, out_on = "water", for_s = 6 }    # water puts out the flame it wears (section 10)']),
 'naga': dict(name='Naga', a='the Naga', boss='The Naga', model=None, nomodel="a serpent with a woman's upper body, a new rig (section 11)",
              body=["a serpent with a woman's upper body"], fights=['sword', 'dagger', 'twin_blades', 'tail_sweep', 'hood'],
              comments=['turn = "slow"                        # make her turn, and strike the side she turned from (section 10)',
                        'stands_down = "three binders\' wages, in writing"    # US-H3: she counts it twice, and leaves (SLICE-MIRINE.md 10)']),
 'rangaros': dict(src='ifrit', name='Rangaros', a='Rangaros', rank='VI', boss='Rangaros', health=3600, might=2.2,
                  fights=['fire_blow', 'flame_burst', 'fireball', 'charge', 'brand', 'furnace'],
                  line='The lord of the ifrits. He keeps the letter of every bargain, and expects it kept.',
                  tip='He names a rule on a brass plate and keeps it. Read the plate. Keep the rule.',
                  comments=['rules = ["not from behind", "not standing still", "not twice running"]    # one to each third of the fight (section 10)',
                            'coat = { takes = 0.3, out_on = "water", for_s = 6 }    # as every ifrit',
                            'stands_down = "the hearing"          # US-H4: he tears the deed himself (SLICE-MIRINE.md 10)',
                            'BESTIARY.md has him under `ifrit`, as the lord of his kind and of rank VI: the health is that rank\'s']),
 'hand_purse': dict(name='The Purse', a='the Purse', boss='The Purse', fights=['dagger', 'backstab', 'slip', 'murk', 'hot_coin', 'golden_hand'],
                    comments=['takes = { all = 0, while = "rangaros" }    # owned, nothing can hurt him (SLICE-QUARRY-HILLS.md 10)',
                              'runs = { along = "cliff_stair", stands_at = "the top" }    # a chase: he does not stand until there is nowhere left (section 10)',
                              'the Gold Dust is `murk`, and the Knife is `slip` and then `backstab` on the last in line']),
 'sea_giant': dict(name='Sea Giant', a='the Sea Giant', boss='The Sea Giant', fights=['water_blow', 'slam', 'anchor', 'stomp', 'chill_wave'],
                   comments=['perch = { takes = 0.3 }              # waist-deep he is hard to hurt; on the reef he is slow, and flesh (SLICE-QUARRY-HILLS.md 10)',
                             'goes_to = "a stone that was moved"   # he climbs up to put it right (SLICE-QUARRY-HILLS.md 10)',
                             'stands_down = "his toll"             # US-F1: three stones set, and he is the Reef-keeper']),
 'sea_serpent': dict(name='Sea Serpent', a='a sea serpent', health=900, model=None, nomodel='a neck out of the water, a new rig (section 11)', body=['a serpent in two bodies'],
                     fights=['bite', 'water_blow', 'grasp'],
                     comments=['weak_spot = { after = "bite", for_ms = 3000 }    # the neck lies across the reef: cut then (SLICE-QUARRY-HILLS.md 10)']),
 'sea_serpent_coil': dict(src='sea_serpent', name="Serpent's Coil", a="a sea serpent's coil", health=900, model=None, nomodel='a coil in the channel, a new rig (section 11)',
                          body=['a serpent in two bodies'], fights=['water_blow', 'slam', 'tail_sweep'],
                          line='The coil of a sea serpent, in the low water beside the reef.',
                          tip='It sweeps the low stones. Stand on the high ones.'),
 'kraken': dict(name="Kraken's Arm", a='an arm of the Kraken', boss=True, loot=False, health=3000, might=2.5, model=None, still=True,
                nomodel='an arm out of deep water, a new rig (section 11)', body=['arms out of deep water'],
                fights=['water_blow', 'slam', 'grasp', 'murk'],
                comments=['one of the four that reach: the Seize is `grasp` and the Ink is `murk`',
                          "the table is the fight's, paid once when the eighth arm is cut (section 10):",
                          'loot = { components = 4, standard = ["core/iron", "frame/oak", "catalyst/rime", "gem/garnet"],',
                          '         top = ["core/steel", "frame/whalebone", "catalyst/rime", "gem/pearl"], coin = 5 }']),
 'kraken_hold': dict(src='kraken', name='Holding Arm', a='an arm that holds the ship', boss=True, loot=False, health=3000, might=2.5, model=None, still=True,
                     nomodel='an arm round a keel, a new rig (section 11)', body=['arms out of deep water'],
                     fights=['water_blow', 'slam'],
                     line="An arm of the Kraken round the ship's keel. It does nothing but pull.",
                     tip='Cut the four that hold first. Each one cut is one less pulling.',
                     comments=['holds = "the ship"                   # each one alive sinks the deck a stage (SLICE-SALTMARSH.md 10)']),
 'drake_air': dict(src='drake', name='Wind Drake', a='a wind drake', aspects=['air'], fights=['bite', 'claw', 'gust', 'tail_sweep'],
                   comments=["BESTIARY.md: the land's element. Here it is the wind's, as Vihor is, and its cone is `gust`"]),
 'vihor': dict(name='Vihor', a='Vihor', boss='Vihor', health=6000, model=None, body=['a dragon whole'], still=True,
               nomodel='a dragon, the rig of SLICE-MIRINE.md 11',
               fights=['bite', 'air_blow', 'gust', 'breath_air', 'swoop', 'downdraft'],
               loot=dict(components=4, standard=['core/steel', 'frame/ironwood', 'catalyst/zephyr', 'gem/garnet'],
                         top=['core/dragonbone', 'frame/whalebone', 'catalyst/zephyr', 'gem/opal'], coin=5),
               comments=['yields = { at = 0.25 }               # a dragon is beaten, not killed',
                         'the Lift is `swoop`, and what it takes up with it is a rule (section 10)',
                         "BOSSES.md gives a great dragon's top list only: the standard list here is a step below it"]),
 'vihor_claw': dict(src='vihor', name="Vihor's Claw", a='a claw of Vihor', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                    nomodel="a dragon's foreleg", fights=['claw', 'air_blow', 'gust'],
                    line='A foreleg of the wind dragon, on the bare top of the Stack.',
                    tip='When the foot lifts, step back. Mind the edge behind you.'),
 'vihor_tail': dict(src='vihor', name="Vihor's Tail", a='the tail of Vihor', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                    nomodel="a dragon's tail", fights=['air_blow', 'gust', 'tail_sweep'],
                    line='The tail of the wind dragon. It sweeps toward the edge.',
                    tip='When the tail coils, do not stand between it and the edge.'),
}

ROW_NOTE = '''
Rangaros is a row of his own under BESTIARY.md's `ifrit`, which names him the lord of his
kind. The Kraken is eight bodies in two rows: four of `kraken`, the arms that reach, and four
of `kraken_hold`, the arms that hold the ship. No arm carries the table, since any of the
eight may be the last. The sea serpent is two bodies of 900 in two rows. Vihor is every great
dragon's four bodies in three rows. `drake_air` is the Shore's drake. The old prince of
Vala is a `vampire`, and has no row of his own.
'''

ABILITIES = {
 'twin_blades': dict(name='Twin Blades', loads=True,
  line='Both arms cross, and she strikes twice. Guard twice.',
  leaves='the answer to your blow: today the two cuts come on their own time',
  toml=rows(head('twin_blades', 'Twin Blades', 'Both arms cross, and two cuts come one after the other.', 6000, move=0.3),
            s_arc(0, _arc(110, 100, 500, 12, 'slash', 60, 30, targets=2)),
            s_arc(750, _arc(110, 100, 200, 12, 'slash', 60, 30, targets=2)))),
 'hood': dict(name='Hood', loads=True,
  line='The hood spreads. Whoever faces it is weakened. Look away.',
  leaves='facing: today it weakens whoever stands before her, looking or not',
  toml=rows(head('hood', 'Hood', 'The hood spreads: whoever stands before her is Weakened.', 16000),
            s_area(900, cone(300, 45), FEET, effects=[_st('weaken', 6000, 0.3, 'area')]))),
 'brand': dict(name='Brand', loads=True,
  line='He points, and one of you is marked. The next fire goes to the mark. Stand apart.',
  leaves='the fire that follows the mark: today the marked one is only Exposed',
  toml=ring('brand', 'Brand', 'He points: a small ring on one of you, who is Exposed for a while.', 'fire', 'fire', 2, 60, 600, 12000,
            _st('expose', 10000, 0.3, 'area'))),
 'furnace': dict(name='Furnace', loads=True,
  line='The brass plates redden from one end of the hall. Walk ahead of the heat.',
  leaves='the plates: today four patches, one after another, each where his eye is',
  toml=rows(head('furnace', 'Furnace', 'The plates redden: four patches of heat, one after another.', 24000, aspect='fire', interrupt='never'),
            *[s_area(at, cyl(140), aim(900), damage=dmg(16, 'fire'), effects=[_st('burn', 4000, 1, 'area')], delay=700)
              for at in (800, 1900, 3000, 4100)])),
 'hot_coin': dict(name='Hot Coin', loads=True,
  line='Gold on the stair, hot from the hall. Do not step on it.',
  leaves='nothing',
  toml=ring('hot_coin', 'Hot Coin', 'Gold thrown on the stair: a patch that burns whoever steps on it.', 'fire', 'fire', 5, 90, 300, 9000,
            _st('burn', 3000, 1, 'area'), aimed=300, dur=8000)),
 'golden_hand': dict(name='Golden Hand', loads=True,
  line='He frees the golden hand for one great blow. Parry it, and it cuts him.',
  leaves='the parry that turns it on him (section 10)',
  toml=rows(head('golden_hand', 'Golden Hand', 'The golden hand, freed for one great blow. It can be parried.', 20000, interrupt='never'),
            s_arc(0, _arc(130, 70, 1100, 40, 'blunt', 300, 90, targets=1, parry='true', rec=900, hs=80)))),
 'anchor': dict(name='Anchor', loads=True,
  line='The anchor goes up, and a ring is marked where it lands. Then the chain sweeps back.',
  leaves='the line the chain comes back along: today a sweep before him',
  toml=rows(head('anchor', 'Anchor', 'The anchor comes down on a ring; then the chain sweeps back.', 14000, interrupt='never'),
            s_area(1000, cyl(130), aim(700), damage=dmg(26, 'blunt', 200, 80), effects=[_st('knockdown', 1200, 0, 'area')], delay=900),
            s_arc(2600, _arc(160, 140, 500, 14, 'blunt', 250, 50, targets=6, parry='false', rec=500)))),
 'downdraft': dict(name='Downdraft', loads=True,
  line='The gulls scatter, and the wind comes straight down. Lie in the lee of the cairn.',
  leaves='nothing: the lee of the cairn is out of his sight',
  toml=rows(head('downdraft', 'Downdraft', 'The wind comes straight down on the whole top. What he cannot see, it does not reach.', 22000, aspect='air', interrupt='never'),
            s_area(1800, cyl(480, 256), FEET, damage=dmg(10, 'air', 800, 70), effects=[_st('knockdown', 1500, 0, 'area')], targets=12, los='true'))),
 'three_knots': dict(name='Three Knots', loads=True,
  line='She unties three knots: a breeze, a wind, a storm. Stagger her before the third.',
  leaves='nothing',
  toml=rows(head('three_knots', 'Three Knots', 'Three knots untied in turn: a breeze, a wind, a storm. A stagger stops it.', 26000, aspect='electric'),
            s_area(1000, cyl(300), FEET, damage=dmg(2, 'blunt', 200, 10)),
            s_area(3000, cyl(360), FEET, damage=dmg(6, 'blunt', 450, 40)),
            s_area(5500, cyl(420), FEET, damage=dmg(28, 'electric', 0, 80), effects=[_st('shock', 4000, 1, 'area')]))),
}

AB_NOTE = '''
`breath_air` is Vihor's row of `dragon_breath`: it pushes toward the edge. `siren_song` waits
for a verb, `lure`, as SLICE-QUARRY-HILLS.md's rows wait for theirs.
'''

PEOPLE = [
 ('vojmir', 'Vojmir', 'Vojmir', 'Head of the Kacici. He has the title of the sea watch, and no ships.', 'kacic_hall'),
 ('ljutovid', 'Ljutovid', 'Ljutovid', 'The corsair prince of Vala. He owes nobody an oath, and reminds the sworn of it.', 'cleft_hall'),
 ('miloslav', 'Miloslav', 'Miloslav', 'A Kacic of Vala, on the quay. Cousin to the head of the Kacici in Pomer.', 'vala_quay'),
 ('jusuf', 'Jusuf', 'Jusuf', 'The Binder: a learned man of the Saracen sea, who keeps spirits in brass.', 'white_house'),
 ('jaga', 'Jaga', 'Jaga', 'The tavern-wife of Vala. She keeps guest-right, and knows every ship by its oars.', 'jagas_house'),
 ('desa', 'Desa', 'Desa', 'A diver at the Causeway. She dives for pearls, and for bone.', 'giants_causeway'),
 ('third_siren', 'The Siren of the Third Rock', 'the Siren of the Third Rock', 'The siren of the third rock. She is the one who talks.', 'siren_rocks',
  dict(nomodel="a woman's upper body on a seal's", name='Siren of the Rock')),
 ('vrana', 'Vrana', 'Vrana', 'The sea-witch, in a hut of wreck-timber. She sells wind in a knotted rope.', 'wreck_hut'),
 ('reef_keeper', 'The Reef-keeper', 'the Reef-keeper', 'A div of the sea, five metres of him, setting stones. He says the reef is kin.', 'giants_causeway',
  dict(nomodel='short kin of the Giants: the big body of section 11', scale=2.8)),
]

PEOPLE_NOTE = '''
Vojmir is PEOPLE.md 2's and stands in Pomer. `sea_giant` is the Reef-keeper if it comes to a
fight, and `sea_witch` is Vrana if she is cheated: each is a person first. The naga and
Rangaros are spoken to as enemies are (SLICE-MIRINE.md 10), and have no person's row.
'''

QUESTS = {
 'PM-B21': ('reef_keeper', 'giants_causeway'),
 'PM-B16': ('jaga', 'jagas_house'),
 'PM-B31': ('miloslav', 'vala_quay'),
 'US-H1': ('vojmir', 'kacic_hall'),
 'US-H2': ('jaga', 'jagas_house'),
 'US-H3': ('jusuf', 'white_house'),
 'US-H4': ('jusuf', 'white_house'),
 'US-H5': ('vojmir', 'kacic_hall'),
 'US-T1': ('ljutovid', 'cleft_hall'),
 'US-T2': ('jaga', 'jagas_house'),
 'US-T3': ('third_siren', 'siren_rocks'),
 'US-T4': ('miloslav', 'vala_quay'),
 'US-T5': ('vrana', 'wreck_hut'),
 'US-T6': ('jaga', 'jagas_house'),
 'US-T7': ('miloslav', 'vala_quay'),
 'US-T8': ('ljutovid', 'cleft_hall'),
 'US-T9': ('jaga', 'jagas_house'),
 'US-F1': ('reef_keeper', 'giants_causeway'),
 'US-F2': ('desa', 'giants_causeway'),
 'US-F3': ('reef_keeper', 'causeways_end'),
}

QUEST_NOTE = '''
PM-B21 is a Brute's third step, PM-B16 a Thief's second and PM-B31 a Thief's third; all
three are done here (GRAPH.md 3). US-H1 and US-H5 are given in Pomer.
'''

BOSSES = [
 dict(name='The Naga', rows=['naga'],
  intro='''Rank VI, for several: one body at the treasury door. She is not fought by one who brings her the
Binder's written word (US-H3).''',
  blows=[
   ('Twin Blades', '`twin_blades` (section 6)', 'the answer: she should strike twice for each blow of yours'),
   ('Coil', '`tail_sweep` (SLICE-QUARRY-HILLS.md 6)', 'the hold on whoever does not jump it, and the jump'),
   ('Hood', '`hood` (section 6)', 'facing'),
  ],
  note='''The coil is slow: a slow turn (section 10).'''),
 dict(name='Rangaros', rows=['rangaros', 'ifrit'],
  intro='''Rank VI, for several, a hearing or a fight: `rangaros` and two `ifrit`, on brass plates.''',
  blows=[
   ('Brand', '`brand` (section 6)', 'the next fire going to the mark'),
   ('Furnace', '`furnace` (section 6)', 'the plates of the hall, reddening from one end'),
  ],
  note='''His three rules are not blows: nobody strikes him from behind, nobody stands still, nobody
strikes twice. Each is named on a plate at the start of a third and kept: a rule named and kept
(section 10). The hearing is a word to an enemy (SLICE-MIRINE.md 10) with two things carried,
the law and the proof, before a judge who is a person.'''),
 dict(name='The Purse', rows=['hand_purse'],
  intro='''Rank VI, for several, one of the Five Hands: a chase from the caves up the cliff stair, and a stand
at the top.''',
  blows=[
   ('Gold Dust', '`murk` (SLICE-QUEENS-VALE.md 6)', 'the blinding, which is the client\'s'),
   ('Knife', '`slip`, then `backstab`', 'a mind that comes for the last in line'),
   ('Coin', '`hot_coin` (section 6)', 'nothing'),
   ('His own hand', '`golden_hand` (section 6)', 'a blow turned back (section 10): parried, it cuts him'),
  ],
  note='''While Rangaros holds his deed nothing hurts him. The chase is one that runs (section 10).'''),
 dict(name='The Sea Giant', rows=['sea_giant', 'shark'],
  intro='''Rank VI, for several, a fight or a toll: one body, waist-deep, falling back from stone to stone.''',
  blows=[
   ('Anchor', '`anchor` (section 6)', 'the marked line of the chain'),
   ('Wave', 'nothing: the post `gaps`', 'water that rises and falls (SLICE-SALTMARSH.md 10): the low gaps wash over'),
  ],
  note='''Move a stone he has set and he climbs up to put it right: a spot a boss walks to
(SLICE-QUARRY-HILLS.md 10). On the reef he is slow and can be hurt.'''),
 dict(name='The Kraken', rows=['kraken', 'kraken_hold'],
  intro='''Rank VII, for many, an apex: eight arms of 3,000, four that reach and four that hold the ship.''',
  blows=[
   ('Seize', '`grasp` (SLICE-QUEENS-VALE.md 6): held where they stand', 'a body carried off (section 10): up, and then down'),
   ('Slam', '`slam`, which is built', 'the lane along the deck'),
   ('Ink', '`murk` (SLICE-QUEENS-VALE.md 6)', 'the black water, which is the client\'s'),
  ],
  note='''The ship is a raft (SLICE-SALTMARSH.md 10) that sinks a stage for each arm still holding. The
siphon is `sea_fire` (SLICE-MIRINE.md 6) in a party's hands: an engine worked by hand
(section 10). It burns on the water, and it burns the ship.'''),
 dict(name='Vihor', rows=['vihor', 'vihor_claw', 'vihor_tail'],
  intro='''Rank VII, for many, a great dragon: head, two claws and tail, on a top with no walls.''',
  blows=[
   ('Lift', '`swoop` (SLICE-QUARRY-HILLS.md 6)', 'a body carried off, and a hold (section 10): the iron rings'),
   ('Downdraft', '`downdraft` (section 6)', 'a cairn on the map'),
  ],
  note='''The rest is every great dragon's: `breath_air`, `claw`, `tail_sweep` and `gust`. His breath
pushes toward the edge, and the edge is the map's.'''),
]

MATERIAL_NOTE = '''
None is new. `gem/pearl` (SLICE-SALTMARSH.md 9) is in the Sea Giant's top list and the
Kraken's, and Desa gives one (US-F2). The Sea Giant's top core is `core/giantbone`
(SLICE-QUEENS-VALE.md 9), from the reef he fell on.
'''

RULE_TOKENS = ['coat', 'rules', 'runs', 'turn', 'vessel', 'lamp', 'perch', 'weak_spot', 'stands_down', 'goes_to', 'takes', 'holds', 'lure', 'yields',
               'gaps', 'peace', 'counting']

RULES_NEW = [
 ('Guest-right', "Jaga's house and all Vala: PM-B16, US-T2, US-T9", 'a place where a drawn weapon or a taken thing is a deed that is never undone, and turns its posts on that character', 'Vala is a town like any other'),
 ('A rule named and kept', 'Rangaros, a rule to each third of his fight', 'a list on a row: `rules`, each a condition and what answers it, with a line shown when it changes', 'he is an ifrit with more health'),
 ('A coat an element puts out', '`ifrit`; Rangaros', 'a creature field: `coat = { takes, out_on, for_s }`', 'water is one more element'),
 ('A blow turned back', "the Purse's golden hand, parried; Rangaros's third rule", 'a flag on a blow: parried, its damage goes to the striker', 'a parry only saves you'),
 ('One that runs', 'the Purse, from the caves to the top of the stair', 'a body that keeps to a path away from whoever follows, and fights where it ends: `runs`', 'he stands in the counting hall'),
 ('A body carried off', "Vihor's Lift; the Kraken's Seize", 'a verb: the one held moves with the holder, and is let go at a height', 'a hold on the ground'),
 ('A hold', "the iron rings of the Stack (Vihor, US-T7); and already the rock of the Oak's Wind (SLICE-PERUNS-BROW.md 5)", 'a thing on the map that a held `E` grips: no push or lift moves who grips it, and they cannot strike', 'everybody goes over the edge, or nobody does'),
 ("A table that is the fight's", 'the Kraken', 'loot on a post, paid once when its last body is down', 'one arm is the Kraken and seven are not'),
 ('An engine worked by hand', 'the siphon of sea fire (US-T8)', 'a thing on the map that casts an ability row for whoever works it', 'no sea fire, and the fight is eight arms and patience'),
 ('A lure', '`siren_song`', 'a verb: who hears it walks to the singer; a shout near them ends it', 'the song only slows'),
 ('A slow turn', 'the Naga; the Sea Giant on the reef', 'a creature field: `turn = "slow"`', 'the side she turned from is nowhere'),
]

RULES_OLD = [
 ('A choice kept', "the prince's one favour (US-T2, US-T4); the tally sticks (PM-B31); the hearing or the fight (US-H4); the old prince staked or left (US-T9)"),
 ('A thing carried', 'the written word (US-H3); the law and the proof (US-H4); the banner; a song (US-T3); a true thing (US-T5); the tenth sack (US-T7); the lime crust (US-F3)'),
 ('Night, or a step', 'the lights; the old prince; the Purse once freed; Vihor when the watch-fire is out'),
 ('Lamps', "the wreckers' lanterns (US-T1)"),
 ('A trap', 'the netted path to each light (US-T1)'),
 ('`rises`', 'the old prince, until his grave is staked with hawthorn (US-T9)'),
 ('Enemies that yield', 'the corsairs; Vihor at a quarter'),
 ('A word to an enemy', "the naga's wages (US-H3); the hearing (US-H4); the siren, who listens to the end (US-T3)"),
 ('A hand unseen', "the drain and the counting hall (PM-B31)"),
 ('A hand that may not strike', 'the two who carry the stone (PM-B21); the sack on the Stack (US-T7); a guest in Vala'),
 ('A haul by several hands', "the Reef-keeper's stone (PM-B21); the three stones of the toll (US-F1)"),
 ('A spot a boss walks to', 'the Sea Giant, to a stone that was moved'),
 ('A perch', 'the sirens on their rocks; the Sea Giant waist-deep'),
 ('Blows that do not count', 'the Purse while he is owned; the sea serpent but for its neck'),
 ('Water that rises and falls', "the Wave over the low gaps; slack water (US-F2)"),
 ('Rafts', 'the fourth ship, which sinks by stages; the tithe-boat'),
 ('Breath', 'the dives under the Causeway (US-F2, US-F3)'),
 ('A ride', 'the three donkeys (US-T6)'),
 ('Chains that are cut', "a genie's vessel"),
 ('A table paid without a death', 'Vihor'),
 ('A count to hold through', 'three nights at Jaga\'s (PM-B16); the wait on the ledge (US-T7)'),
]

RULE_NOTE = '''
Guest-right is this land's rule. Without it nothing in Vala costs anything: the purse on the
table, the forty in the hold and the stake that is not steel all rest on it.
'''

LOOKS = [
 ('Props', 'a purse, a ring and a key; tally sticks; lanterns and nets; a knotted rope; brass vessels and plates; a silk banner; an anchor; a siphon; iron rings; a sack of salt', 'none'),
 ('The map', 'a town in a cleft with two levels, a cliff path, rocks in the sea, caves with a hall of plates, a stair, a reef of thirty-six great stones, a stack with a ledge', 'nothing'),
]

CHANGES = []

OPEN = '''
US-F2 counts thirty-six stones: five joined, twenty-four, and seven smaller. The map of the
Causeway has to have that many.
'''
