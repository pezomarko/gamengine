"""The Ponor: data for SLICE-PONOR.md."""
from ablib import _arc, _st, head, s_arc, s_status, s_area, dmg, cyl, cone, aim, FEET, ring, rows

LAND = dict(title='The Ponor', n=13, the='the Ponor', people_secs=['12. The Ponor'], boss_secs=['8. The Ponor'],
            map='a map of the gorge and of what is under it, of which nothing is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. One quest here has Gvozd's letters:
GV-C1, the descent for the crown, is given by the king and done at the foot of the Pit.
'''

WALK = '''
What a character does in the land, start to end. Every step is a quest of section 8. The
land opens on two stones woken. It goes down: the gorge, the Maze under it, the Pit under the
Maze, and the Sump under everything.

1. **The bridge.** Harpies have two of the Hanging Bridge's ropes for a nest. Hold the
   bridge-house door while the keeper splices (PO-S1).
2. **The thread.** The well-woman in Pomer gives a clew of the Spinner's thread, and
   somebody must hold its end. The bull-head at the Maze's door will, for three things from
   under the sky (PO-S2).
3. **The garden.** The miller's daughter is the third statue from the fountain. The queen
   of the garden asks for a mirror. Give it to her, or fight her (PO-S3).
4. **The Maze.** The beast in the middle ring asks the way out: fight it close, or show it
   the thread (PO-S4). Twelve walk in on the thread, one speaks the oath at Muhlo's stone,
   and the lord comes at the first word. When the stone answers, he stops (PO-S5). That is
   a stone.
5. **The Pit.** The Hermit gives two words and a honey-cake (PO-H1). Past the three heads
   is the Chain Hall and a ledger (PO-H2). A prince offers each of you one thing: take
   nothing (PO-H3). At the Pit's Mouth the Witness carries his own face in a golden hand
   (PO-H4). And for the crown, twelve go down to the lord of the Pit, who makes three offers
   (GV-C1).
6. **The gorge.** One day a year with no wheel turning (PO-T1). The Dragon Pools crossed
   dry, with none of the young killed (PO-T2). A gift from a snake with a crown, and a
   secret (PO-T3). Salt for the blind folk of the Mouth (PO-T4). Three hives carried down
   at a walk (PO-T5).
7. **Under it.** A slope of red mud with men of mud on it, hundreds, each with one arm
   raised (PO-F1). The School's scrapers are taking a cast of a wall where something was
   chiselled off: break it, read or unread (PO-F2). A finger of dripstone for the monk
   (PO-F3).
8. **Two bodies' steps.** A Sorceress finds the clerk who was set to watch her, ice to the
   waist (PM-B25). An Elder names the one who cries under the lowest mill (PM-B27).
'''

PLACE_INTRO = '''
Nineteen places of the land and two in Pomer. Nothing of this land is in the words table.
The well and the king's hall are there already, or on an earlier sheet.
'''

PLACES = [
 ('the_ponor', 'The Ponor', 'the Ponor', 'A gorge of green water and mills. The whole river drops into a hole and is gone.'),
 ('slapovi', 'Slapovi', 'Slapovi', 'The mills at the falls. Three millers, and one day a year that is owed.'),
 ('highest_mill', 'Highest Mill', 'the highest mill', "Dragomir's mill. His daughter is a statue in the garden above the Maze."),
 ('lowest_mill', 'Lowest Mill', 'the lowest mill', 'Something cries under its wheel at dusk. It is small.'),
 ('hanging_bridge', 'Hanging Bridge', 'the Hanging Bridge', 'Forty planks over the gorge. Harpies have two of its ropes for a nest.'),
 ('hermits_cave', "Hermit's Cave", "the Hermit's Cave", 'A cave above the gorge, with bees. The Hermit has seen the Lame One.'),
 ('hermits_path', "Hermit's Path", "the Hermit's path", 'The path up to the cave. Under one flat stone a snake wears a gold crown.'),
 ('dragon_pools', 'Dragon Pools', 'the Dragon Pools', 'Pools down the gorge, each with white blind newts. Their mother counts them.'),
 ('deepest_cave', 'Deepest Cave', 'the deepest cave', 'The last of the pools, underground. The mother of the pools is black, and sees.'),
 ('statue_garden', 'Statue Garden', 'the Statue Garden', 'A garden above the Maze. Every statue in it was somebody.'),
 ('maze_door', "Maze's Outer Door", "the Maze's outer door", 'The way into the Maze. A bull-head keeps it, and would rather talk.'),
 ('the_maze', 'The Maze', 'the Maze', "The cellar of a buried house, with men's corridors cut through it."),
 ('round_hall', 'Round Hall', 'the round hall', "The middle of the Maze. Twelve doors, and Muhlo's stone at the centre."),
 ('the_mouth', 'The Mouth', 'the Mouth', 'The hole the river falls into. Blind folk live on its ledges.'),
 ('hall_of_ice', 'Hall of Ice', 'the hall of ice', 'Cold water under the fall. The river comes down to the frost dragon here.'),
 ('pit_stair', "Pit's Stair", "the Pit's stair", 'The stair down from the Maze. Three heads keep it, and one is always awake.'),
 ('chain_hall', 'Chain Hall', 'the Chain Hall', 'Walls hung with people who signed for small things. Every link is a name.'),
 ('pits_mouth', "Pit's Mouth", "the Pit's Mouth", 'The foot of the stair, where bargains are witnessed. Offer nothing here.'),
 ('the_sump', 'The Sump', 'the Sump', 'Where the mud of this country drained. Men of mud stand on its slope.'),
 ('lapcani_hall', 'Lapcani Hall', 'the hall of the Lapcani', 'A hall in Pomer with its shutters closed. Its kindred is living something down.'),
 ('bishops_church', "Bishop's Church", "the bishop's church", "The bishop's church in Pomer. The archdeacon stands at his elbow."),
]

POSTS = [
 ('the Hanging Bridge, the nest', 'nest', 'harpy 4', 'any', 'PO-S1: fought from the bridge-house door'),
 ('the far end of the bridge', 'far_end', 'hell_hound 2, imp 3', 'any', 'they wait for whoever owes the Pit'),
 ('the Dragon Pools, the upper pools', 'pools', 'dragon_spawn 5', 'any', 'PO-T2: not killed'),
 ('the same, the middle pools', 'pools#2', 'dragon_spawn 5', 'any', 'PO-T2'),
 ('the same, the lower pools', 'pools#3', 'dragon_spawn 5', 'any', 'PO-T2'),
 ('the upper ledges of the pools', 'ledges', 'drake_water 2', 'any', 'no quest'),
 ('the lowest pool, where the river slows', 'slow_water', 'hydra 3', 'any', 'no quest'),
 ('the deepest cave', 'oniksa', 'pool_mother 1', 'unless the party came dry', 'PO-T2'),
 ('the same, when she calls', 'brood', 'dragon_spawn 8', 'her Brood', 'each one killed now counts too'),
 ("the Hermit's path, under a flat stone", 'flat_stone', 'old_serpent 1', 'any', 'not the Serpent King, who is a person'),
 ('the spray of the Mouth', 'spray', 'rime_elemental 2', 'winter', 'no quest'),
 ('the Statue Garden, the warm ground', 'warm_ground', 'basilisk 1, horned_viper 3', 'any', 'PO-S3'),
 ('the same, among the statues', 'statues', 'medusa 2', 'any', 'PO-S3'),
 ('the inner court', 'ljutica', 'medusa_queen 1', 'unless she is given a mirror', 'PO-S3'),
 ('the same, at the half', 'daughters', 'medusa 2', 'when she is at half', 'her Daughters'),
 ('the approach to the Maze', 'approach', 'cave_folk 5, evil_eye 1', 'any', 'PO-S4'),
 ('the first turnings', 'turnings', 'cave_stalker 3', 'any', 'PO-S4: they drop on the last in line'),
 ('the dry wells', 'wells', 'cave_spider 2', 'any', 'a web closes the gallery'),
 ('the upper ring', 'upper_ring', 'pale_archer 3', 'any', 'PO-S4'),
 ('the inner gates, the first', 'gate', 'minotaur 1', 'any', 'PO-S4'),
 ('the same, the second', 'gate#2', 'minotaur 1', 'any', 'PO-S5'),
 ('the middle ring', 'manticore', 'manticore 1', 'unless it was shown the thread', 'PO-S4'),
 ('the round hall, and all the Maze', 'lord', 'lord_of_maze 1', 'from the first word of the oath', 'PO-S5'),
 ('the galleries under the Maze', 'galleries', 'horned_demon 3', 'any', 'PO-H2'),
 ('the ledges of the Mouth', 'blind_folk', 'cave_folk 5', 'any', 'PO-T4: traded with, not fought'),
 ('the same, lower', 'mouth_imps', 'imp 3', 'any', 'PO-F1'),
 ('the hall of ice', 'studen', 'studen 1, studen_claw 2, studen_tail 1, ice_dam 1', 'unless the cold day was kept', 'Studen: PO-T1'),
 ("the Pit's stair", 'hound', 'three_heads 3', 'unless it was given the cake', 'PO-H2'),
 ('the same, when a head howls', 'howl', 'imp 3', 'if the howl is not broken', 'PO-H2'),
 ('the furnace hall', 'furnace_hall', 'fire_fiend 2, horned_demon 2', 'any', 'PO-H2'),
 ('the Chain Hall', 'zeron', 'tormentor 1', 'any', 'PO-H2'),
 ('the same, a name read', 'ledger', 'chained 1', 'each time he reads a name', 'not to be killed'),
 ('the foot of the stair', 'manorot', 'prince_of_fiends 1', 'any', 'PO-H3'),
 ("the Pit's Mouth", 'witness', 'hand_witness 1, witness_face 1', 'after PO-H3', 'PO-H4'),
 ('the same, for twelve', 'lame_one', 'lame_one 1', 'for the crown', 'GV-C1'),
 ('the Sump, inside the braziers', 'cast', 'scraper 4', 'any', 'PO-F2'),
 ('the Sump, the slope', 'slope', 'mud_man 99', 'for any light', 'PO-F1, PO-F2: the Ninety-nine'),
]

POST_NOTE = '''
`harpy`, `horned_viper` and `basilisk` are rows of SLICE-MIRINE.md and SLICE-QUARRY-HILLS.md;
`cave_folk` is SLICE-QUARRY-HILLS.md's; `pale_archer` and `rime_elemental` are
SLICE-PERUNS-BROW.md's; `mud_man` is SLICE-QUEENS-VALE.md's. The slope of the Sump has
hundreds: ninety-nine is the name, and as many as stand up at once.
'''

CR = {
 'hell_hound': dict(comments=['prefers = "who runs"                 # it runs down whoever runs (SLICE-QUEENS-VALE.md 10)']),
 'imp': dict(fights=['firebolt', 'fire_blow', 'blink']),
 'dragon_spawn': dict(comments=['senses = "water"                    # blind: out of the water, they do not know you are there (section 10)',
                                'each one killed is entered against the party, and their mother names the number (SLICE-PERUNS-BROW.md 10)']),
 'drake_water': dict(src='drake', name='Frost Drake', a='a frost drake', aspects=['water'], fights=['bite', 'claw', 'chill_wave', 'tail_sweep'],
                     comments=["BESTIARY.md: the land's element. Here it is the frost's, as Studen is, and its cone is `chill_wave`"]),
 'hydra': dict(name='Pool Hydra', a='a head of the pool hydra', health=500, model=None, nomodel='a neck and a head, the rig of SLICE-SALTMARSH.md 11',
               body=['a neck and a head'], still=True, fights=['bite', 'water_blow', 'venom_bolt', 'tail_sweep'],
               comments=['rises = { after_s = 10, unless = ["burn"], double = true }    # as the Marsh Hydra\'s heads (SLICE-SALTMARSH.md 4)']),
 'pool_mother': dict(name='Oniksa', a='Oniksa', boss='Oniksa', model=None, nomodel='a serpent with four legs, a new rig (section 11)', body=['a serpent with four legs'],
                     fights=['bite', 'water_blow', 'tail_sweep', 'murk', 'grasp', 'chill_wave'],
                     comments=['strength = "her young killed on the way down"    # she names the number first (SLICE-PERUNS-BROW.md 10)',
                               'stands_down = "a party that came dry"    # PO-T2: she asks who taught them, and says where the river goes',
                               'the Lash is `tail_sweep`, the Silt is `murk`, and the Under is `grasp`']),
 'old_serpent': {},
 'medusa': {},
 'medusa_queen': dict(name='Ljutica', a='Ljutica', boss='Ljutica', model=None, nomodel="a serpent with a woman's upper body, the rig of SLICE-UNSWORN-SHORE.md 11",
                      body=["a serpent with a woman's upper body"], fights=['bow', 'ground_blow', 'stone_gaze', 'deadeye', 'slip'],
                      comments=['stands_down = "a mirror"             # PO-S3: she looks, and is stone, and the statue nearest her wakes (SLICE-MIRINE.md 10)',
                                'the Look is `stone_gaze`, the Arrow is `deadeye`, and Unseen is `slip`']),
 'cave_stalker': dict(comments=['drops = true                         # it hangs from the roof and falls on the last in line: a perch (SLICE-QUARRY-HILLS.md 10)']),
 'cave_spider': {},
 'evil_eye': dict(comments=['the eye sees where the pole points: stagger the bearer and the look swings away']),
 'minotaur': dict(comments=['he needs a straight run: at a corner `charge` has no lane']),
 'manticore': dict(name='Manticore', a='the Manticore', boss='The Manticore', fights=['bite', 'claw', 'spines', 'leap', 'three_rows'],
                   comments=['follows = "the thread"               # shown it, it follows the thread out, past Karn (SLICE-QUEENS-VALE.md 10)',
                             'the Pounce is `leap`']),
 'lord_of_maze': dict(name='Lord of the Maze', a='the Lord of the Maze', boss='The Lord of the Maze',
                      fights=['greataxe', 'ground_blow', 'trample', 'rockfall', 'roar', 'earthshaker'],
                      comments=['roams = "the_maze"                   # he has no post: his bellow tells where he is (section 10)',
                                'stops_on = "the stone speaks"        # he can be finished then, or left sitting by it (SLICE-SALTMARSH.md 10)',
                                'the table is paid only if he was finished']),
 'horned_demon': {},
 'fire_fiend': dict(comments=['mends = { per_s = 40, from = "fire" }    # it drinks from the fires round it: put those out first (SLICE-QUARRY-HILLS.md 10)']),
 'studen': dict(name='Studen', a='Studen', boss='Studen', aspects=['water', 'air'], health=6000, model=None, body=['a dragon whole'], still=True,
                nomodel='a dragon, the rig of SLICE-MIRINE.md 11',
                fights=['bite', 'water_blow', 'gust', 'breath_water', 'ice_fall', 'frost_nova'],
                loot=dict(components=4, standard=['core/steel', 'frame/ironwood', 'catalyst/rime', 'gem/garnet'],
                          top=['core/dragonbone', 'frame/whalebone', 'catalyst/rime', 'gem/opal'], coin=5),
                comments=['yields = { at = 0.25 }               # a dragon is beaten, not killed',
                          'chill = { stacks = 3, then = "root" }    # his cold comes in layers, and the third freezes (section 10)',
                          "the Still Water is `frost_nova`; the wings' Gust is air's, so this body has both elements",
                          "BOSSES.md gives a great dragon's top list only: the standard list here is a step below it"]),
 'studen_claw': dict(src='studen', name="Studen's Claw", a='a claw of Studen', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                     nomodel="a dragon's foreleg", fights=['claw', 'water_blow', 'chill_wave'],
                     line='A foreleg of the frost dragon, in the cold water under the fall.',
                     tip='When the foot lifts, step back. Stand in the mist.'),
 'studen_tail': dict(src='studen', name="Studen's Tail", a='the tail of Studen', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                     nomodel="a dragon's tail", fights=['water_blow', 'chill_wave', 'tail_sweep'],
                     line='The tail of the frost dragon. It guards his back.',
                     tip='When the tail coils, do not stand behind him.'),
 'ice_dam': dict(free=dict(name='Ice Dam', rank='V', frame='colossus', elems=['water'], fkeys=['water_blow', 'kick'], health=1500, might=1.0,
                           new='A new body', line='The waterfall, frozen where he breathed on it. No mist comes off it.',
                           tip='Break it. Without the fall there is no mist, and no thaw.'),
                 a='the ice dam', model=None, nomodel='a frozen fall, a thing of the map with health (section 11)', body=['a thing of the map with health'],
                 still=True, sight=0, leash=0,
                 comments=['rises = { on = "The Fall Stops" }      # it is there only when he has breathed on the fall',
                           "it does not fight: the two blows are the table's, and with no sight it never uses them"]),
 'three_heads': dict(name="Hound's Head", a='a head of the three-headed hound', boss=True, loot=False, health=600, model=None, still=True,
                     nomodel='three heads on four legs, a new rig (section 11)', body=['three heads on four legs'],
                     fights=['bite', 'flame_burst', 'howl'],
                     comments=['sleeps_when = { stagger = "all three", within_ms = 3000 }    # together, or not at all (section 10)',
                               "the table is the fight's, paid if it was killed (SLICE-UNSWORN-SHORE.md 10):",
                               'loot = { components = 3, standard = ["core/iron", "frame/ash", "catalyst/ember"],',
                               '         top = ["core/steel", "frame/ash", "catalyst/ember"], coin = 2 }']),
 'tormentor': dict(name='Zeron', a='Zeron', boss='Zeron', fights=['fire_blow', 'flame_burst', 'hot_chain', 'whirlwind', 'overhead'],
                   comments=['a pillar between him and the one he looks at takes the chain, and he is held (SLICE-PERUNS-BROW.md 10)',
                             'the Ledger is `call`: one of `chained`, loosed at you (SLICE-QUEENS-VALE.md 10)']),
 'chained': dict(free=dict(name='One of the Chained', rank='II', frame='striker', elems=[], fkeys=['fists', 'kick'], health=120,
                           new='Re-dress', line='One of this land, who signed for a small thing. He is loosed at you, and weeps.',
                           tip='Knock him down and he goes back to the wall. He is not to be killed.'),
                 a='one of the chained',
                 comments=['yields = { at = 0.5, to = "the wall" }    # knocked down, it goes back; it cannot be killed (SLICE-QUEENS-VALE.md 10)']),
 'prince_of_fiends': dict(name='Manorot', a='Manorot', boss='Manorot', fights=['fire_blow', 'ground_blow', 'trample', 'earthshaker', 'burning_seal', 'fireball'],
                          comments=['gifts = ["wounds closed", "a blow doubled"]    # one on the ground for each of you, and each is real (section 10)',
                                    'the Call turns whoever took one, for a count; the Tusks are `trample` and the Wings `earthshaker`']),
 'hand_witness': dict(name='The Witness', a='the Witness', boss='The Witness', fights=['staff', 'staff_sweep', 'ill_look', 'crown_cold', 'whirlwind'],
                      comments=['drops = "witness_face"               # staggered while the arm is up, he drops it: two bodies that part (SLICE-QUARRY-HILLS.md 10)',
                                'blind without it, he swings at sound: `whirlwind` (SLICE-QUEENS-VALE.md 10)']),
 'witness_face': dict(free=dict(name="The Witness's Face", rank='VI', frame='caster', elems=['ground'], fkeys=['ground_blow', 'kick', 'ill_look'], health=600, might=1.0,
                                new='A new body', line='His own face, in a golden hand. On the ground it still looks, one way only.',
                                tip='Pick it up and turn it to the wall. It looks at you the whole time.'),
                      a="the Witness's face", model=None, nomodel='a face in a golden hand, a thing carried (section 11)', body=['a thing of the map with health'],
                      still=True, boss=True, loot=False,
                      comments=['carried = true                       # it can be picked up and turned to the wall (SLICE-QUEENS-VALE.md 10)',
                                "it has no hands: the two blows are the table's, and it never uses them"]),
 'lame_one': dict(name='The Lame One', a='the Lame One', boss='The Lame One', fights=['staff', 'flame_burst', 'overhead', 'fireball', 'gust', 'whirlwind'],
                  comments=['says = true                          # he says each blow before he makes it, in words (SLICE-QUARRY-HILLS.md 10)',
                            'offers = ["gifts", "the fallen stood up", "the crown"]    # he can take nothing that was not offered (section 10)',
                            'refused three times, he fights in earnest: fire, wind and a stick, at a limp']),
 'scraper': dict(comments=['they work inside a ring of braziers, which dries whatever comes near']),
}

ROW_NOTE = '''
Four rows have no entry in BESTIARY.md: `ice_dam` and `witness_face`, which BOSSES.md says
are bodies, `chained`, who are people of this land and are not killed, and `drake_water`,
the Ponor's drake. Studen is every great dragon's four bodies in three rows. The Three-headed
Hound is three of `three_heads`, and no head carries its table. The Ninety-nine have no row:
they are `mud_man`, and an event (section 5). `hydra` is the gorge's, three heads of it.
`dragon_spawn` is named Dragon's Young: the table's lint refuses the other word in any
string, and BESTIARY.md's heading now says the same. `evil_eye` goes with the pack at the
approach: BESTIARY.md puts it with any large pack of cave-folk.
'''

ABILITIES = {
 'ice_fall': dict(name='Ice Fall', loads=True,
  line='The roof cracks, and rings are marked. Get out of the rings.',
  leaves='the several rings: today one ring to a cast',
  toml=ring('ice_fall', 'Ice Fall', 'The roof cracks, and ice comes down on a ring.', 'water', 'water', 22, 130, 1500, 9000, _st('chill', 4000, 1, 'area'))),
 'spines': dict(name='Spines', loads=True,
  line='The tail lifts, and rings are marked on the farthest of you. Move.',
  leaves='the farthest: today the ring is where it looks',
  toml=ring('spines', 'Spines', 'The tail lifts: spines come down on a ring, far off.', None, 'pierce', 14, 110, 900, 8000, _st('bleed', 6000, 1, 'area'), aimed=1000)),
 'three_rows': dict(name='Three Rows', loads=True,
  line='It bites and holds. Stagger it. The wound keeps bleeding.',
  leaves='nothing',
  toml=rows(head('three_rows', 'Three Rows', 'It bites and holds: Rooted and Bleeding until it is staggered.', 14000),
            s_arc(0, _arc(90, 60, 500, 12, 'pierce', 0, 20, targets=1)),
            s_status(500, _st('root', 3000, 0, 'hit')),
            s_status(520, _st('bleed', 12000, 1, 'hit')),
            s_arc(1500, _arc(90, 60, 100, 8, 'pierce', 0, 0, targets=1, parry='false')),
            s_arc(2500, _arc(90, 60, 100, 8, 'pierce', 0, 0, targets=1, parry='false')))),
 'burning_seal': dict(name='Burning Seal', loads=True,
  line='He presses a ring into the ground. The ring burns. Stay out of it.',
  leaves='nothing',
  toml=ring('burning_seal', 'Burning Seal', 'A ring pressed into the ground, which burns for a while.', 'fire', 'fire', 6, 150, 1200, 12000,
            _st('burn', 3000, 1, 'area'), aimed=600, dur=7000)),
 'crown_cold': dict(name='The Crown', loads=True,
  line='He reaches for where the crown was. A ring of cold opens round him.',
  leaves='nothing',
  toml=rows(head('crown_cold', 'The Crown', 'He reaches for where the crown was: a ring of cold round him.', 15000),
            s_area(900, cyl(220), FEET, damage=dmg(8, 'blunt', 0, 20), effects=[_st('chill', 5000, 1, 'area'), _st('slow', 3000, 0.4, 'area')]))),
}

AB_NOTE = '''
`breath_water` is Studen's row of `dragon_breath`. `ill_look` is the Witness's lifted face.
`hot_chain` waits for the pull that SLICE-PERUNS-BROW.md 10 names.
'''

PEOPLE = [
 ('prvoslav', 'Prvoslav', 'Prvoslav', 'Head of the Karinjani, zupan of the Ponor. He wants one quiet year.', 'slapovi'),
 ('mikula', 'Mikula', 'Mikula', 'The Hermit, in a cave above the gorge, with bees. He has seen the Lame One.', 'hermits_cave'),
 ('dragomir', 'Dragomir', 'Dragomir', 'The miller of the highest mill. His daughter is a statue in the garden.', 'highest_mill'),
 ('krasna', 'Krasna', 'Krasna', "The miller's daughter. She was a statue, third from the fountain, one hand raised.", 'statue_garden'),
 ('hvala', 'Hvala', 'Hvala', 'The keeper of the Hanging Bridge. She mends its ropes and takes no toll.', 'hanging_bridge'),
 ('karn', 'Karn', 'Karn', "A bull-head at the Maze's outer door. He talks before he fights, and would rather talk.", 'maze_door',
  dict(nomodel="a bull's head on a big body", scale=1.6)),
 ('serpent_king', 'The Serpent King', 'the Serpent King', "A snake with a small gold crown, on a flat stone on the Hermit's path.", 'hermits_path',
  dict(nomodel='a snake with a small gold crown')),
 ('vida', 'Vida', 'Vida', 'The well-woman. She gives red thread against the ill look.', 'well'),
 ('budislav', 'Budislav', 'Budislav', "Head of the Lapcani. His kindred carries the traitor's blood by marriage.", 'lapcani_hall'),
 ('gaudencije', 'Gaudencije', 'Gaudencije', 'The archdeacon. He watches anybody who can do what the Sorceress can.', 'bishops_church'),
 ('king', 'Marko Kovacevic', 'the king', "The king, a smith's son the people chose. He wants every stone speaking before spring.", 'kings_hall', dict(name='King Marko')),
]

PEOPLE_NOTE = '''
Prvoslav and Budislav are PEOPLE.md 2's, Vida and Gaudencije are PEOPLE.md 3's, and the king
is PEOPLE.md 1's: four of the five stand in Pomer. The king's row is here because GV-C1 is
his. Krasna has a row for the day she wakes (PO-S3): until then she is a statue of the map.
Karn is a `minotaur` if it comes to a fight, which he would rather it did not.
'''

QUESTS = {
 'PM-B25': ('gaudencije', 'bishops_church'),
 'PM-B27': ('dragomir', 'highest_mill'),
 'PO-S1': ('hvala', 'hanging_bridge'),
 'PO-S2': ('vida', 'well'),
 'PO-S3': ('dragomir', 'highest_mill'),
 'PO-S4': ('karn', 'maze_door'),
 'PO-S5': ('prvoslav', 'slapovi'),
 'PO-H1': ('mikula', 'hermits_cave'),
 'PO-H2': ('mikula', 'hermits_cave'),
 'PO-H3': ('mikula', 'hermits_cave'),
 'PO-H4': ('budislav', 'lapcani_hall'),
 'PO-T1': ('dragomir', 'highest_mill'),
 'PO-T2': ('mikula', 'dragon_pools'),
 'PO-T3': ('serpent_king', 'hermits_path'),
 'PO-T4': ('prvoslav', 'slapovi'),
 'PO-T5': ('mikula', 'hermits_cave'),
 'PO-F1': ('prvoslav', 'the_mouth'),
 'PO-F2': ('mikula', 'the_sump'),
 'PO-F3': ('mikula', 'the_sump'),
 'GV-C1': ('king', 'kings_hall'),
}

ALSO_QUESTS = ['GV-C1']

QUEST_NOTE = '''
PM-B25 is a Sorceress's third step and PM-B27 an Elder's second; both are done here
(GRAPH.md 3). PO-S2, PO-H4, PM-B25 and GV-C1 are given in Pomer. GV-C1 has Gvozd's letters
because the crown is for the king to wear there; its fight is at the foot of the Pit.
'''

BOSSES = [
 dict(name='Oniksa', rows=['pool_mother', 'dragon_spawn'],
  intro='''Rank VI, for several, a fight or none: one body in the deepest cave, as strong as the count of her
young that the party killed on the way down.''',
  blows=[
   ('Lash', '`tail_sweep` (SLICE-QUARRY-HILLS.md 6)', 'the wave, and the stones to stand on'),
   ('Silt', '`murk` (SLICE-QUEENS-VALE.md 6)', 'the black water, which is the client\'s'),
   ('Brood', 'the post `brood`', '`call` (SLICE-QUEENS-VALE.md 10), and the count going on'),
   ('Under', '`grasp` (SLICE-QUEENS-VALE.md 6)', 'nothing'),
  ],
  note='''The count is strength set before the fight (SLICE-PERUNS-BROW.md 10), kept against a party.'''),
 dict(name='Studen', rows=['studen', 'studen_claw', 'studen_tail', 'ice_dam'],
  intro='''Rank VII, for many, a great dragon: head, two claws and tail, in a hall of ice under the fall. He is
not fought in a year when the cold day was kept (PO-T1).''',
  blows=[
   ('Ice Fall', '`ice_fall` (section 6)', 'the several rings'),
   ('Still Water', '`frost_nova`, which is built', 'the pool as a named ground that sets'),
   ('The Fall Stops', 'the body `ice_dam`', 'ground that does something (SLICE-QUARRY-HILLS.md 10): the mist of the fall, which thaws'),
  ],
  note='''His cold comes in layers and the third freezes: a third layer (section 10). The rest is every
great dragon's: `breath_water`, `claw`, `tail_sweep` and `gust`.'''),
 dict(name='Ljutica', rows=['medusa_queen', 'medusa'],
  intro='''Rank VI, for several, a fight or a mirror: one body in the inner court, and two `medusa` at the half.''',
  blows=[
   ('The Look', '`stone_gaze` (SLICE-QUARRY-HILLS.md 6)', 'cover that crumbles (section 10): a statue shelters twice'),
   ('Arrow', '`deadeye`, which is built', 'nothing'),
   ('Unseen', '`slip`, which is built', 'her reflection in the pool and her shadow on the ground, which are the client\'s'),
   ('Daughters', 'the post `daughters`', '`call` (SLICE-QUEENS-VALE.md 10)'),
  ],
  note='''Krasna is one of the statues, and crumbles like the rest. The mirror is a word to an enemy
(SLICE-MIRINE.md 10) with a thing carried: she looks, and is stone, and Krasna wakes.'''),
 dict(name='The Manticore', rows=['manticore'],
  intro='''Rank VI, for several: one body in the middle ring. It asks every party the way out.''',
  blows=[
   ('Spines', '`spines` (section 6)', 'the farthest of you'),
   ('Pounce', '`leap`, which is built', 'the brace'),
   ('Three Rows', '`three_rows` (section 6)', 'nothing'),
  ],
  note='''Shown the thread, it follows it out: a thread laid (section 10). Then it is loose in the gorge
by the bridge, and that is a deed on the books.'''),
 dict(name='The Lord of the Maze', rows=['lord_of_maze'],
  intro='''Rank VII, for twelve, the Ponor's deep place: one body of 6,000 that walks the Maze. BOSSES.md gives
his blows inside the account of the middle.''',
  blows=[
   ('Charge', '`trample` (SLICE-QUARRY-HILLS.md 6)', 'the door that darkens first; the stone is never in the lane'),
   ('Bring Down', '`rockfall` (SLICE-QUARRY-HILLS.md 6)', 'the pillar'),
   ('Lights Out', '`roar` (SLICE-QUARRY-HILLS.md 6)', 'lamps (SLICE-QUEENS-VALE.md 10): the torches die, and are relit'),
   ('Twelve Doors', 'nothing', 'a spot a boss walks to (SLICE-QUARRY-HILLS.md 10): out by one door and in by another'),
  ],
  note='''The walk in is one that roams (section 10). The oath is a reading (SLICE-QUEENS-VALE.md 10) said
through a count (SLICE-QUARRY-HILLS.md 10) by one who may not be struck while speaking. When the
stone speaks he stops: a thing that ends a watch (SLICE-SALTMARSH.md 10).'''),
 dict(name='The Three-headed Hound', rows=['three_heads', 'imp'],
  intro='''Rank V, for a few: three heads of 600 on the stair. BOSSES.md prints no blow in bold.''',
  blows=[
   ('One head bites', '`bite` (SLICE-QUEENS-VALE.md 6)', 'nothing'),
   ('One breathes fire', '`flame_burst`, which is built', 'nothing'),
   ('One howls', '`howl` (SLICE-QUEENS-VALE.md 6), and the post `howl`', '`call` (SLICE-QUEENS-VALE.md 10)'),
  ],
  note='''Every head has all three until a row can be told which head it is. Staggered together, it
sleeps (section 10). The honey-cake does the same once, and is a thing carried.'''),
 dict(name='Zeron', rows=['tormentor', 'chained'],
  intro='''Rank V, for a few: one body in the Chain Hall, and the chained on its walls.''',
  blows=[
   ('Hot Chain', '`hot_chain` (section 6)', 'a pull (SLICE-PERUNS-BROW.md 10), and a pillar that takes the chain and holds him'),
   ('Whirl', '`whirlwind`, which is built', 'the safe ground inside the ring'),
   ('The Ledger', 'the post `ledger`', '`call` (SLICE-QUEENS-VALE.md 10)'),
  ],
  note='''The ledger is burned or left: a choice kept.'''),
 dict(name='Manorot', rows=['prince_of_fiends'],
  intro='''Rank VI, for several: one body at the foot of the stair. He begins with an offer to each of you.''',
  blows=[
   ('The Call', 'nothing', 'a gift that is a debt (section 10)'),
   ('Tusks', '`trample` (SLICE-QUARRY-HILLS.md 6)', 'nothing'),
   ('Wings', '`earthshaker`, which is built', 'the brace'),
   ('Seal', '`burning_seal` (section 6)', 'nothing'),
  ],
  note='''The squad takes a gift unless told not to: the order is COMPANIONS.md's, and has to be given
before he speaks.'''),
 dict(name='The Witness', rows=['hand_witness', 'witness_face'],
  intro='''Rank VI, for several, one of the Five Hands: a body, and the face it carries, which is a body too.''',
  blows=[
   ('Witness', '`ill_look` (section 6)', 'sight: who is out of the face\'s sight is free of it'),
   ('The Crown', '`crown_cold` (section 6)', 'nothing'),
  ],
  note='''Staggered while the arm is up, he drops the face: two bodies that part (SLICE-QUARRY-HILLS.md
10). The face still looks, one way only, and can be carried to the wall. Without it he swings at
sound (SLICE-QUEENS-VALE.md 10).'''),
 dict(name='The Ninety-nine', rows=['mud_man', 'scraper'],
  intro='''Rank VI, for several, an event and not a kill: the post `slope` and the post `cast`. BOSSES.md
prints no blow, and nothing is paid.''',
  blows=[
   ('The slope climbs to a light', '`mud_man` at `slope`', 'one that follows a light (SLICE-QUEENS-VALE.md 10), for a hundred bodies'),
   ('The braziers dry what comes near', 'nothing', 'ground that can be cooled (SLICE-MIRINE.md 10): put out with water or frost'),
   ('The cast is broken', 'nothing', 'a choice kept (SLICE-QUEENS-VALE.md 10): it may be looked at first'),
  ]),
 dict(name='The Lame One', rows=['lame_one'],
  intro='''Rank VII, for twelve, act IV: one body of 6,000 at the foot of the Pit's Mouth. He makes three
offers before any blow.''',
  blows=[
   ('The Stick', '`overhead`, which is built', 'a line said before a blow (SLICE-QUARRY-HILLS.md 10): he says who'),
   ('Fire', '`fireball`, which is built', 'the same: he says where'),
   ('The Fall', 'nothing', 'a room that turns (SLICE-QUARRY-HILLS.md 10): the ground goes, and the stair stays'),
  ],
  note='''The three offers are gifts that are debts (section 10). The third ends the fight: the crown goes
up with a debt on it, and that is a choice kept for everyone.'''),
]

MATERIAL_NOTE = '''
None is new. No table here names Giant Bone: the Maze is a house.
'''

RULE_TOKENS = ['senses', 'roams', 'stops_on', 'gifts', 'offers', 'says', 'chill', 'strength', 'sleeps_when', 'drops', 'carried', 'follows', 'prefers',
               'mends', 'rises', 'yields', 'stands_down', 'call',
               'brood', 'daughters', 'howl', 'ledger', 'slope', 'cast']

RULES_NEW = [
 ('A third layer', "Studen's cold", 'a count on a status: at the third stack of Chilled the body is Rooted, and a volume that takes stacks off', 'his cold is one more chill'),
 ('Cover that crumbles', 'the statues of the garden', 'a thing on the map that stops a look or a shot a set number of times', 'the Look is dodged or it is not'),
 ('One that roams', 'the Lord of the Maze', 'a body with a place and no post, heard before it is seen: `roams`', 'he waits in the round hall'),
 ('Staggered together', 'the three heads', 'a creature field: `sleeps_when`, counting bodies of a post Staggered within a breath', 'three small fights'),
 ('A gift that is a debt', "Manorot's gifts; the Lame One's three offers", 'a thing on the ground that gives a real status and marks who took it; a call that turns the marked for a count', 'the prince is a big body with fire'),
 ('A thread laid', "the Spinner's clew (PO-S2, PO-S4, PO-S5)", 'a trail a character lays by walking, which others can follow back, and one beast can follow out', 'the Maze is a map with a marker'),
 ('A sense', '`dragon_spawn`, which feel only the water; `cave_folk`, who hunt by sound (PO-T4)', 'a creature field: `senses = "water"`, or `"sound"`', 'the pools are crossed by killing, and the blind folk see'),
]

RULES_OLD = [
 ('A reading', "the oath at Muhlo's stone (PO-S5); a name said over a grave (PM-B27)"),
 ('A choice kept', 'the mirror or the fight (PO-S3); the thread shown (PO-S4); the lord finished or left (PO-S5); the ledger (PO-H2); what is said of the Witness (PO-H4); the cast (PO-F2); the clerk (PM-B25); a name out of the book (PM-B27)'),
 ('A thing carried', 'the clew; a mirror; the honey-cake; a block of salt; three hives; the face; the dripstone (PO-F3); the crown'),
 ('Night, or a step', 'Oniksa for a dry party; Ljutica with her mirror; Studen in a year the day was kept'),
 ('`call`', "Oniksa's Brood; Ljutica's Daughters; the howling head; the Ledger"),
 ('`rises`', "the hydra's heads; the ice dam"),
 ('Lamps', 'the torches of the round hall; the lamp carried on the slope; no light past the last ledge (PO-F1)'),
 ('Enemies that yield', 'the chained; Studen at a quarter'),
 ('One that follows a light', 'the Ninety-nine; the Witness without his face, who follows sound; the manticore on the thread'),
 ('`mends`', 'the mud-men while wet; the fire fiend beside a fire'),
 ('A count to hold through', 'the bridge while Hvala splices (PO-S1); the oath (PO-S5)'),
 ('A perch', 'the cave stalker on the roof'),
 ('A spot a boss walks to', 'the Twelve Doors'),
 ('Two bodies that part', 'the Witness and his face'),
 ('A room that turns', "the Lame One's Fall"),
 ('Ground that does something', 'the mist of the fall, which thaws; the braziers, which dry'),
 ('A line said before a blow', 'the Lame One, every blow'),
 ('A thing that ends a watch', 'the stone speaking (PO-S5)'),
 ('A word to an enemy', 'three things from under the sky, to Karn (PO-S2); the mirror; the way out, asked by the manticore'),
 ('A warning for a reader', 'the mute tongue (PO-T3): what beasts say, heard by one who has the gift'),
 ('A count the server keeps', 'the cold day, kept by three mills (PO-T1)'),
 ('Ground that can be cooled', 'the braziers of the Sump'),
 ('Under a roof', 'the bridge-house door, where the harpies have to land and walk (PO-S1)'),
 ('Strength set before the fight', "Oniksa's count"),
 ('A hand that may not strike', 'the hives, carried at a walk (PO-T5); the pools crossed dry (PO-T2)'),
 ('A pull', "Zeron's chain"),
 ("A table that is the fight's", 'the three heads'),
 ('A hand unseen', 'no noise on the ledges of the Mouth (PO-T4)'),
]

RULE_NOTE = '''
A gift that is a debt is this land's rule, and the Pit is nothing without it: every fight
below the Maze begins with something offered.
'''

LOOKS = [
 ('Props', 'a clew of red thread, a mirror of polished bronze, a honey-cake, three hives, a ledger, a chain, golden gifts, a face in a golden hand, a crown, braziers, a cast in wet clay, white stones, a block of salt', 'none'),
 ('The map', 'a gorge with mills and pools, a bridge of forty planks, a garden of statues, a maze with a round hall of twelve doors, a stair, a hall of chains, a hall of ice under a fall, a slope of red mud', 'nothing'),
]

CHANGES = [
 ('BESTIARY.md', "the heading of `dragon_spawn` is Dragon's Young", "the name is a string of the words table, and its lint bans the word that was there"),
 ('SLICE-UNSWORN-SHORE.md', "its drake is `drake_air`, Wind Drake, with `gust` for its cone; `drake_water` is this sheet's", 'a drake has its land\'s element, and the Stack\'s dragon is the wind dragon'),
]

OPEN = '''
GV-C1 is here. The other eight quests of Gvozd are on SLICE-GVOZD.md, and the six of the year
on SLICE-THE-YEAR.md.
'''
