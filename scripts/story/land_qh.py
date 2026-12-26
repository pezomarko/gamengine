"""The Quarry Hills: data for SLICE-QUARRY-HILLS.md."""
from ablib import _arc, _st

LAND = dict(title='The Quarry Hills', n=8, the='the Quarry Hills', people_secs=['7. Quarry Hills'], boss_secs=['3. Quarry Hills'],
            map='a map of the hills, of which the Main Quarry and its road are built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it: every row here breaks no rule of the
loader as it stands, and what a row cannot say yet is a comment in it and a line in
section 10. Two rows have no entry of their own in BESTIARY.md and one person none in
PEOPLE.md; sections 4.2 and 7 say which and why.
'''

WALK = '''
What a character does in the land, start to end. Every step is a quest of section 8. The
land opens to the sworn, beside the Queen's Vale, and its stone is the second most will wake.

1. **Klesari.** The zupan wants his carts moving and sends you to the Door (QH-S1). The
   master cutter wants eleven men out from under a spoil heap, with a thing of stone
   standing on it (QH-T1). A carter wants one cart walked a mile under the ridge (QH-T2).
2. **The ridge.** An orc who left the Horde says how the camp lies. In at the feeding,
   the drum first, then Ogrim alone at his cauldron (QH-T3). That is the first div.
3. **The Door.** Knock two and one. The Mountain King names a price in three parts, and
   it was never coin (QH-S1). Whoever thinks it too high may say so in a bout to three
   falls (QH-J3).
4. **The price.** The people's half of the tally, out of a barrow that dog-heads are
   opening (QH-S2). A makers' mark on the first stone in Pomer (QH-S3). A dwarf asked to
   a feast (QH-S4). Then down under the Ribs, to change the word a stone servant carries
   (QH-S5), with the gnome's answer for where the word is written (QH-T6).
5. **The stone.** Tvrdan gives it back on an ox-cart. Walk it down the cart road to the
   Lying Columns, with the ridge's slingers stoning the ox (QH-S6). It speaks when the
   cart is unhitched. That is a stone, and for most it is the one that opens the Saltmarsh
   and Mirine, or the second.
6. **The mill.** A troll under the bridge (QH-T4), a fire newt on the woodpile (QH-T5),
   three shots beside the powder-master (QH-J1), and three outcasts in a hall of kegs,
   whose leader yields (QH-J2).
7. **Under it.** The diggers' gallery to the rib and back (QH-F1), a new man with a tooth
   in a sling (QH-F2), the dwarves' count of the red earth (QH-F3). A proving ground off
   the ribs, and a word said to a wall that breathes (QH-T8): the stone dragon is owed
   quiet, and whoever pays it never has to fight him.
8. **The tall family.** Surety at the moot for nine sons (QH-T7), and three falls with
   the fourth of them for whoever came up a Brute (PM-B6).
'''

PLACE_INTRO = '''
Nineteen places of the land, and one in Pomer where a dwarf of these hills stands. The
land's own row is built: `place.quarry_hills`. So are `place.main_quarry`, the largest pit,
`place.great_crane` over it, and `place.north_tunnel`, a tunnel into the mountains that a
rockfall closes. The White Face is the Main Quarry's working wall in all but name, and the
North Tunnel is where a door that men did not make would be. Whether the map's names give
way to the story's or stand beside them is the director's to say (INDEX.md 7). The rows
below take new keys either way, so nothing built is renamed by this sheet.
'''

PLACES = [
 ('klesari', 'Klesari', 'Klesari', "The cutters' village under the White Face. Stone is coin here."),
 ('white_face', 'White Face', 'the White Face', 'A cliff quarried sheer. There is a door in it that men did not make.'),
 ('spoil_heap', 'Spoil Heap', 'the spoil heap', 'A cut went wrong here and buried a gang. A thing of stone stands on it.'),
 ('cart_road', 'Cart Road', 'the cart road', 'A mile of road under the ridge, from Klesari to the turn. One ox to a cart.'),
 ('lying_columns', 'Lying Columns', 'the Lying Columns', 'Half-cut columns, lying where the empire left them. A stone stood among them.'),
 ('ridge_camp', 'Ridge Camp', 'the Ridge Camp', "The Horde's camp on the ridge. It counts the carts, and a drum keeps its hours."),
 ('dwarf_door', 'Dwarf Door', 'the Dwarf Door', 'The door in the White Face, and the market before it. It trades and stays shut.'),
 ('tvrdans_hall', "Tvrdan's Hall", 'the hall behind the Door', "The Mountain King's hall. A stone of the people stands in it as a pledge."),
 ('powder_mill', 'Powder Mill', 'the Powder Mill', 'Where the dwarves prove their pipes. No fire comes near its door.'),
 ('lime_pit', 'Lime Pit', 'the lime pit', "The cutters' kiln and pit, down the road from the mill. Lime needs no flame."),
 ('highland_farm', 'Highland Farm', 'the highland farm', 'A farm above the quarry. Its people are a head taller than any door.'),
 ('nameless_barrow', 'Nameless Barrow', 'the Nameless Barrow', "A chief's mound with no name on it since his stone went. Somebody is digging."),
 ('red_cut', 'Red Cut', 'the red cut', 'Where the quarry went through white stone into red earth. A gallery goes in.'),
 ('the_ribs', 'The Ribs', 'the Ribs', 'Ribs of a Giant in the red earth, each the height of the quarry face.'),
 ('marrow_gallery', 'Marrow Gallery', 'the marrow gallery', 'The hollow of the great rib. The diggers work its near end.'),
 ('breathing_wall', 'Breathing Wall', 'the wall that breathes', 'The bottom of the red cut. The wall is warm, and it moves when the hills do.'),
 ('under_quarry', 'Under-Quarry', 'the Under-Quarry', 'Galleries the dwarves cut and closed, below the line the people swore to keep.'),
 ('powder_hall', 'Powder Hall', 'the Powder Hall', 'An upper gallery of the Under-Quarry, stacked with kegs. Bring no fire.'),
 ('lowest_gallery', 'Lowest Gallery', 'the lowest gallery', 'Under the Ribs, which arch over it like a church roof. A stone servant keeps it.'),
 ('lowest_stair', 'Lowest Stair', 'the lowest stair', "The bottom of Pomer's Undercroft. A dwarf's gang takes what has fallen."),
]

PLACE_NOTE = '''
`lowest_stair` is in Pomer. It is here because Kremen stands on it and gives two of this
land's quests; SLICE-POMER.md uses the same key.
'''

# place text, encounter, "key n, key n", when, for
POSTS = [
 ('the spoil heap under the White Face', 'heap', 'stone_elemental 1', 'any', 'QH-T1: held for a long count, not killed'),
 ('above the Dwarf Door', 'door_watch', 'gargoyle 1', 'any', 'whoever breaks the peace of the market'),
 ('the galleries behind the Door', 'door_guard', 'dwarf_shot 4', 'any', 'the same: they shoot only peace-breakers'),
 ("Tvrdan's hall", 'bout', 'tvrdan 1', 'on the asking', 'QH-J3'),
 ('the Lying Columns, over the cart road', 'columns', 'goblin_slinger 5, orc 1, lookout 1', 'any', 'QH-T2, QH-S6'),
 ('the far end of the Lying Columns', 'columns_cat', 'lynx 1', 'dusk', 'no quest: it is why the wolves are blamed'),
 ('the ridge above Klesari', 'tally', 'goblin 5, orc 1', 'any', 'the count of carts'),
 ('the ridge path to the Brow', 'patrol', 'wolf_rider 3, goblin 3', 'dusk', 'they carry the count to the Ring'),
 ('the Ridge road', 'pay_road', 'paymaster 1, cutthroat 4', 'any', "no quest: he buys the Horde's goodwill"),
 ("the Ridge Camp's outer fires", 'fires', 'goblin 5, orc 1', 'any', 'QH-T3'),
 ('the same, the second fire', 'fires#2', 'goblin 5, orc 1', 'any', 'QH-T3'),
 ('the skyline above the camp', 'skyline', 'orc_archer 2', 'any', 'QH-T3'),
 ("the camp's gate", 'camp_gate', 'orc 2, orc_archer 2', 'any', 'QH-T3'),
 ('the ram-yard', 'ram_yard', 'troll 1', 'any', 'QH-T3: the way round it is the feeding'),
 ('the spirit-tent', 'tent', 'kam 1, orc 2', 'any', 'QH-T3'),
 ("the cauldron, Ogrim's fire", 'ogrim', 'ogre 1, war_drummer 1, goblin 5', 'any', 'QH-T3'),
 ('the bridge below the Powder Mill', 'bridge', 'troll 1', 'any', 'QH-T4'),
 ("the mill's woodpile", 'woodpile', 'fire_newt 1', 'any', 'QH-T5: it is carried, not struck'),
 ('the highland farm, the yard', 'falls', 'tall_son 1', 'on the asking', 'PM-B6'),
 ('the Nameless Barrow, the pit', 'barrow_pit', 'psoglav_digger 4', 'any', 'QH-S2'),
 ('the Nameless Barrow, the slab', 'barrow', 'barrow_dead 1', 'any', 'QH-S2: he lies still if only the tally is taken'),
 ('the red cut', 'cut', 'mud_man 2', 'any', 'QH-F1'),
 ("the diggers' gallery", 'gallery', 'bone_borer 1', 'any', 'QH-F1: it comes up under whoever stands still'),
 ('the same, by the rib', 'gallery#2', 'bone_louse 5', 'any', 'QH-F1'),
 ('the upper gallery, toward the head', 'head_gallery', 'rib_wasp 4', 'any', 'QH-F2'),
 ('the far end of the marrow gallery', 'marrow', 'marrow_worm 1', 'a season with no tremors', 'what Kamenjar proves'),
 ('the bottom of the red cut', 'kamenjar', 'kamenjar_claw 1', 'unless QH-T8 is done', 'Kamenjar'),
 ('the same, after the claw', 'kamenjar#2', 'kamenjar 1, stone_elemental 2', 'unless QH-T8 is done', 'Kamenjar'),
 ('the worked-out galleries', 'old_works', 'kobold 4', 'any', 'the way down to the breach'),
 ("the Under-Quarry's breach", 'breach', 'cave_folk 5', 'any', 'QH-S5, QH-F3'),
 ('the machine rooms', 'machines', 'gnome 3', 'any', 'QH-S5'),
 ('the wet galleries', 'wet', 'basilisk 1', 'any', 'QH-S5'),
 ('the upper galleries', 'upper', 'dwarf_outcast 3, dwarf_shot 2', 'any', 'QH-J2'),
 ('a sealed door', 'sealed', 'rune_cutter 1, dwarf_outcast 2', 'any', 'QH-J2'),
 ('the Powder Hall', 'outcasts', 'outcast_leader 1, outcast_shot 1, outcast_cutter 1', 'any', 'QH-J2'),
 ('the lowest gallery, under the Ribs', 'golem', 'golem 1', 'any', 'QH-S5'),
]

POST_NOTE = '''
BESTIARY.md posts a fire fiend at the Powder Mill once, if the Outcasts get their way. No
quest brings that about, so it has no post here. The goblins of the dusk patrol are the
riders, afoot: each stands up where its wolf is Rooted or falls (section 10).
'''

CR = {
 'paymaster': dict(comments=['chest = "overturn"                   # the hirelings leave when the pay is in the dust (section 10)']),
 'goblin': dict(comments=['yields = { when_down = "orc" }      # a five breaks when its driver falls (section 10)']),
 'goblin_slinger': dict(sight=900, leash=300, comments=['yields = { when_down = "orc" }']),
 'orc': {},
 'orc_archer': {},
 'wolf_rider': dict(frame='striker', health=160, fights=['bite', 'claw', 'leap', 'trample'], body=['four legs', 'rider'],
                    comments=['rider = "goblin"                    # the body on its back, thrown when the wolf is Rooted or falls (section 10)']),
 'war_drummer': {},
 'kam': {},
 'troll': dict(leash=1600, comments=['mends = { per_s = 20, unless = ["burn"] }    # section 10', 'the long leash is for QH-T4: it is drawn down the road to the lime pit']),
 'ogre': dict(name='Ogrim', a='Ogrim', boss='Ogrim', actives=['slam', 'stomp', 'great_blow', 'roar'], secondary='stone_throw',
              comments=['goes_to = { at = 0.5, spot = "cauldron", does = "regen" }    # Supper (section 10)',
                        'BESTIARY.md gives the kind `bellow`, which taunts: `roar` is the blow of the fight']),
 'barrow_dead': dict(a='one of the barrow-dead', still=True, comments=['wakes_on = "a taking"               # he lies still unless more than the tally is lifted (section 10)',
                                           'perch = { takes = 0 }                # on his slab nothing bites him (section 10)']),
 'fire_newt': dict(comments=['sleeps_when = ["chill"]             # and can be carried asleep (section 10)']),
 'basilisk': dict(fights=['bite', 'claw', 'tail_sweep', 'stone_gaze']),
 'kobold': {},
 'gnome': dict(comments=['traps = "quake"                     # set beforehand, sprung by a foot (section 10)']),
 'dwarf_outcast': dict(scale=0.8),
 'dwarf_shot': dict(scale=0.8),
 'rune_cutter': dict(scale=0.8),
 'gargoyle': dict(still=True, comments=['perch = { takes = 0 }                # stone on its perch; flesh in the air and a while after (section 10)']),
 'golem': dict(name='Golem', a='the Golem', boss='The Golem', fights=['ground_blow', 'slam', 'earthshaker', 'grasp', 'quake', 'fortify'],
               comments=['rises = { after_s = 6, unless_word = "rest" }    # blocks knocked off it walk back (section 10)',
                         'takes = { slash = 0, pierce = 0 }    # heavy blows only',
                         'goes_to = { every_s = 60, spot = "gallery_mouth", does = "shut" }    # Shut']),
 'tvrdan': dict(health=3000, might=2.5, fights=['warhammer', 'hammer', 'charge', 'parry'], scale=0.8, sight=300, leash=400, respawn=5,
                comments=['bout = { falls = 3 }                 # nobody dies; he does not strike one who is down (section 10)',
                          'says = { warhammer = "Hammer, high." }    # he names each blow first']),
 'cave_folk': dict(a='one of the cave-folk'),
 'psoglav_digger': {},
 'stone_elemental': dict(a='a thing of stone', comments=['takes = { slash = 0, pierce = 0 }    # edges do nothing (section 10)',
                                   'weak_spot = { after = "slam", for_ms = 3000 }    # its heart-stone shows']),
 'lynx': {},
 'rib_wasp': dict(fights=['venom_thorn', 'bite', 'dash'], comments=['nest = { sends = 2, every_s = 20 }      # a nest that sends more until it is burned (section 10)']),
 'bone_borer': dict(fights=['bite', 'ground_blow', 'burrow']),
 'marrow_worm': dict(fights=['bite', 'ground_blow', 'grasp', 'murk']),
 'kamenjar_claw': dict(src='kamenjar', name="Kamenjar's Claw", a="Kamenjar's claw", boss=True, loot=False, health=6000, model=None,
                       nomodel="a dragon's claw through a wall, a new rig (section 11)", body=['a dragon in parts'],
                       fights=['claw', 'ground_blow', 'quake', 'rockfall'], still=True,
                       line='One claw of the stone dragon, through the wall. The rest of him is the hill.',
                       tip='When the foot lifts, step back. Beat the claw and the head comes up.'),
 'kamenjar': dict(name='Kamenjar', a='Kamenjar', boss='Kamenjar', health=6000, model=None, body=['a dragon in parts'],
                  nomodel="a dragon's head through the ground, a new rig (section 11)",
                  fights=['bite', 'ground_blow', 'breath_ground', 'rockfall', 'quake'], still=True,
                  loot=dict(components=4, standard=['core/steel', 'frame/ironwood', 'catalyst/basalt', 'gem/garnet'],
                            top=['core/giantbone', 'frame/whalebone', 'catalyst/basalt', 'gem/opal'], coin=5),
                  comments=['yields = { at = 0.25 }               # a dragon is beaten, not killed (section 10)',
                            "BOSSES.md gives a great dragon's top list only: the standard list here is a step below it"]),
 'outcast_leader': dict(src='dwarf_outcast', name='Dargan', a='Dargan', boss='The Outcasts', rank='VI', health=1400, might=2.2, scale=0.8,
                        fights=['axe', 'shield_bash', 'fortify', 'keg'],
                        line='He leads the three the king put out. He sells the thunder to anyone.',
                        tip='Keep him away from the kegs. Kick the lit one back, or leave its lane.',
                        comments=['yields = { when_last = true }       # he is walked to the Door, or let go: QH-J2',
                                  'the kind throws `fireball`; Dargan, in a hall of kegs, does not']),
 'outcast_shot': dict(src='dwarf_shot', name='Olovan', a='Olovan', boss=True, loot=False, rank='VI', health=900, might=2.2, scale=0.8,
                      fights=['musket', 'carbine', 'brace', 'deadeye'],
                      line="The Outcasts' shot. His slow-match glows before he fires down a line.",
                      tip='Get behind a pillar when the match glows. Run at him while he loads.'),
 'outcast_cutter': dict(src='rune_cutter', name='Bakren', a='Bakren', boss=True, loot=False, rank='VI', health=1100, might=2.2, scale=0.8,
                        line="The Outcasts' cutter. He cuts rings on the ground, and they silence you.",
                        tip='Step off his marks, or break one with a heavy blow on the ground.'),
 'tall_son': dict(free=dict(name='The Fourth Son', rank='IV', frame='striker', elems=[], fkeys=['fists', 'kick', 'brace', 'charge'], health=400, might=1.3,
                            new='Re-dress', line='The fourth of nine. A head taller than you, and in no hurry.',
                            tip='Three falls end it, yours or his. Brace when he comes in low.'),
                  a='the fourth son', scale=1.25, sight=300, leash=400, respawn=5,
                  comments=['bout = { falls = 3 }                 # as Tvrdan: a bout, and nobody dies (section 10)']),
}

ROW_NOTE = '''
Two rows have no entry in BESTIARY.md. `kamenjar_claw` is the dragon's second body: BOSSES.md
has him as bodies of 6,000 and a row has one shape. `tall_son` is one of the people, the
fourth son of the tall family, and his bout is the Sparring Master's with other numbers.
The three Outcasts are rows of their own beside their kinds, since the kinds stand in the
galleries at a third of the strength: `outcast_leader`, `outcast_shot` and `outcast_cutter`
are the names of the trade that BOSSES.md gives whoever holds the hall next. Their health
adds to 3,400, which is rank VI together. `ogre` is Ogrim's row, as `kept` is Sadron's.
`tvrdan` is the king in his bout; the king who names the price is the person `mountain_king`
of section 7.
'''

ABILITIES = {
 'great_blow': dict(name='Great Blow', loads=True,
  line='The club goes up in both hands. Step aside. It sticks, and that is your opening.',
  leaves='nothing: the long recovery is the club in the ground',
  toml='''# The club goes up in both hands, comes down, and sticks: the long recovery is the opening.
[[ability]]
key = "great_blow"
name = "Great Blow"
slot = "active"
creature = true
cooldown_ms = 14000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 0
''' + _arc(150, 50, 1200, 30, 'blunt', 400, 120, targets=4, parry='false', rec=2500, hs=60, hh=60, active=100)),
 'roar': dict(name='Roar', loads=True,
  line='It fills its chest. Brace, or be staggered.',
  leaves='the brace: whether a guard stops what an area does is the engine\'s to say',
  toml='''# A chest filled, and everyone round it is Staggered.
[[ability]]
key = "roar"
name = "Roar"
slot = "active"
creature = true
cooldown_ms = 18000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1200
[ability.step.area_effect]
shape = { cylinder = { radius = 300, height = 128 } }
origin = "self_feet"
damage = { amount = 2, type = "blunt", knockback = 0, stagger = 150 }
effects = [ { status = "stagger", duration_ms = 1500, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = false
exclude_actor = true'''),
 'keg': dict(name='Keg', loads=True,
  line='A lit keg rolled down a marked lane. Kick it back, or leave the lane.',
  leaves='the kick that sends it back (section 10)',
  toml='''# A lit keg rolled down a lane. It bursts on the first body it meets, or when the fuse ends.
[[ability]]
key = "keg"
name = "Keg"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 16000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 900
[ability.step.projectile]
speed = 260
gravity = 0
radius = 20
lifetime_ms = 2500
damage = { amount = 2, type = "blunt", knockback = 100, stagger = 20 }
spawn = { weapon = [16, 4, -2] }
spread = 0
[[ability.step.projectile.on_hit]]
[ability.step.projectile.on_hit.area]
shape = { sphere = { radius = 150 } }
origin = "impact"
damage = { amount = 22, type = "fire", knockback = 300, stagger = 80 }
effects = [ ''' + _st('burn', 5000, 1, 'area') + ''' ]
falloff = "linear"
max_targets = 8
requires_los = true
exclude_actor = false
[[ability.step.projectile.on_expire]]
[ability.step.projectile.on_expire.area]
shape = { sphere = { radius = 150 } }
origin = "impact"
damage = { amount = 22, type = "fire", knockback = 300, stagger = 80 }
effects = [ ''' + _st('burn', 5000, 1, 'area') + ''' ]
falloff = "linear"
max_targets = 8
requires_los = true
exclude_actor = false'''),
 'rockfall': dict(name='Rockfall', loads=True,
  line='Dust runs down the walls and rings are marked. Get out of the rings.',
  leaves='the several rings: today one ring to a cast',
  toml='''# Dust, a marked ring, a count, and the roof comes down in it.
[[ability]]
key = "rockfall"
name = "Rockfall"
slot = "active"
aspect = "ground"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 600
[ability.step.area_effect]
shape = { cylinder = { radius = 140, height = 256 } }
origin = { aim = 900 }
delay_ms = 1800
damage = { amount = 18, type = "ground", knockback = 150, stagger = 60 }
effects = [ { status = "knockdown", duration_ms = 1000, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true'''),
}

AB_NOTE = '''
`dragon_breath` is one name in BESTIARY.md and six rows on these sheets, since a row has one
element: `breath_ground` is Kamenjar's, and the other five come with their dragons.
'''

# key, name in PEOPLE.md, a, line, where, options
PEOPLE = [
 ('hvalimir', 'Hvalimir', 'Hvalimir', 'Head of the Subici, zupan of the Quarry Hills. He wants the carts moving.', 'klesari'),
 ('kosmat', 'Kosmat', 'Kosmat', 'Master cutter of Klesari. He wants eleven men dug out of a spoil heap.', 'klesari'),
 ('dragoslav', 'Dragoslav', 'Dragoslav', 'A carter on the cart road, beside a dead ox.', 'cart_road'),
 ('tral', 'Tral', 'Tral', "An orc who left the Horde. He sharpens the cutters' tools, outside the fence.", 'klesari', dict(nomodel='an orc\'s head on a built body')),
 ('mountain_king', 'Tvrdan', 'Tvrdan', 'The Mountain King. He holds a stone of the people as a pledge.', 'tvrdans_hall', dict(scale=0.8)),
 ('gvozden', 'Gvozden', 'Gvozden', 'The trader at the Dwarf Door. Fixed prices, and bare faces only.', 'dwarf_door', dict(scale=0.8)),
 ('mlat', 'Mlat', 'Mlat', 'The powder-master. He proves every pipe before it is sold.', 'powder_mill', dict(scale=0.8)),
 ('mrva', 'Mrva', 'Mrva', "A gnome in the walls of the mill's sheds. Red cap, clever hands.", 'powder_mill', dict(scale=0.6)),
 ('stanislav', 'Stanislav', 'Stanislav', "Head of a tall family. The village calls them the divs' children.", 'highland_farm', dict(scale=1.2)),
 ('draga', 'Draga', 'Draga', 'A bone-digger at the rib. She works the marrow gallery with four others.', 'red_cut'),
 ('kremen', 'Kremen', 'Kremen', 'A dwarf, master of the footing gang. He has an opinion of every wall in Pomer.', 'lowest_stair', dict(scale=0.8)),
 ('dargan', 'Dargan', 'Dargan', 'He led the three the king put out of his hall. He has yielded.', 'powder_hall',
  dict(free=True, scale=0.8, hello='He keeps the thunder for a kingdom that never paid for seven stones.', prompt='Hear Dargan out', **{'from': 'BOSSES.md 3, the Outcasts'})),
]

PEOPLE_NOTE = '''
Hvalimir's hall is in Pomer (PEOPLE.md 2) and QH-S1 is given in Klesari: a row stands in
one place, so he is in Klesari here, and SLICE-POMER.md says when he is at home. Kremen is
PEOPLE.md 4's and stands in Pomer. Dargan has no entry in PEOPLE.md: he is `outcast_leader`
until he yields, and this row after, for QH-J2. Tvrdan is two rows, as the miller of the
Vale is: `mountain_king` to speak to and `tvrdan` for the bout.
'''

QUESTS = {
 'PM-B6': ('stanislav', 'highland_farm'),
 'QH-S1': ('hvalimir', 'klesari'),
 'QH-S2': ('mountain_king', 'tvrdans_hall'),
 'QH-S3': ('kremen', 'lowest_stair'),
 'QH-S4': ('kremen', 'lowest_stair'),
 'QH-S5': ('mountain_king', 'tvrdans_hall'),
 'QH-S6': ('mountain_king', 'dwarf_door'),
 'QH-J1': ('mlat', 'powder_mill'),
 'QH-J2': ('dargan', 'powder_hall'),
 'QH-J3': ('mountain_king', 'tvrdans_hall'),
 'QH-T1': ('kosmat', 'klesari'),
 'QH-T2': ('dragoslav', 'cart_road'),
 'QH-T3': ('tral', 'klesari'),
 'QH-T4': ('mlat', 'powder_mill'),
 'QH-T5': ('mlat', 'powder_mill'),
 'QH-T6': ('mrva', 'powder_mill'),
 'QH-T7': ('stanislav', 'highland_farm'),
 'QH-T8': ('kosmat', 'klesari'),
 'QH-F1': ('draga', 'red_cut'),
 'QH-F2': ('draga', 'red_cut'),
 'QH-F3': ('gvozden', 'under_quarry'),
}

QUEST_NOTE = '''
PM-B6 is a Brute's second step and is done here (GRAPH.md 3). QH-S3 and QH-S4 are given in
Pomer. QH-F3 ends in the Vale, with brother Krsevan, whose row is on
SLICE-QUEENS-VALE-REST.md.
'''

BOSSES = [
 dict(name='Ogrim', rows=['ogre', 'war_drummer', 'goblin'],
  intro='''Rank V, for one or a few: `ogre` with a drummer and five goblins at his fire, one encounter. He is
the first div most characters meet, and the first boss of the land.''',
  blows=[
   ('The Great Blow', '`great_blow`: a long lift, a blow that cannot be parried, and two and a half seconds with the club in the ground', 'nothing'),
   ('Goblin', '`stone_throw`, and the five goblins already at the fire', 'a blow that leaves a body (section 10): the goblin he throws lands, and stands up with `fury`'),
   ('Bellow', '`roar` (section 6)', 'a guard that stops what an area does, if it does not already'),
   ('Supper', 'nothing: he fights on', 'a spot a boss walks to (section 10), and a cauldron that can be tipped before the fight'),
  ],
  note='''The drummer is `war_drummer`: `tail_wind` on the fire's goblins, and `interrupt = "on_stagger"` is
the beat that can be broken. QH-T3 has the drum silenced first, and that is only the order of the kill.'''),
 dict(name='The Outcasts', rows=['outcast_leader', 'outcast_shot', 'outcast_cutter'],
  intro='''Rank VI together, for a few: three rows in one encounter, `outcasts`, which is how the table says
three bosses fight as one. The loot is on `outcast_leader`, who is the last to stand.''',
  blows=[
   ('Shot', '`deadeye` on `outcast_shot`, with `musket` and `carbine` between', 'the marked line, which is the client\'s; the pillars, which are the map\'s'),
   ('Marks', '`seal_of_silence` on `outcast_cutter`: an aimed ring that silences', 'a mark that a blow breaks (section 10): today the ring lasts its time'),
   ('Keg', '`keg` on `outcast_leader` (section 6)', 'a thing kicked back (section 10)'),
   ('No fire here', 'nothing', 'fire that bursts a cloud (SLICE-QUEENS-VALE.md 10), with kegs for the cloud'),
  ],
  note='''Dargan yields when he is the last: `yields`, as the robbers of the Vale do. Then he is the person
`dargan`, and QH-J2 is what is done with him.'''),
 dict(name='The Golem', rows=['golem'],
  intro='''Rank VI, for several. It is not killed: it is Staggered, and a word is put in its mouth.''',
  blows=[
   ('Slam', '`earthshaker`, and `slam` between', 'nothing'),
   ('Pin', '`grasp` (SLICE-QUEENS-VALE.md 6)', 'a hold that only a stagger of the holder ends: today it runs its time'),
   ('Shut', 'nothing: it stays in the fight', 'a spot a boss walks to (section 10): the gallery mouth, and the fight is lost there'),
  ],
  note='''The word is the fight. A carried thing (SLICE-QUEENS-VALE.md 10) is brought down, and a hand on a
staggered body (section 10) puts it in. Until both exist the Golem `rises`, and nothing ends it, so
its post should stay empty.'''),
 dict(name='Kamenjar', rows=['kamenjar_claw', 'kamenjar'],
  intro='''Rank VII, for many, a great dragon: two bodies of 6,000 that come in turn, `kamenjar_claw` and then
`kamenjar`, the head. The tail is never seen. He is beaten at a quarter and not killed, and he
does not wake at all for one who has done QH-T8.''',
  blows=[
   ('Rockfall', '`rockfall` (section 6), on both bodies', 'the several rings; a blow that leaves a body (section 10), for the stone elementals born of what falls'),
   ('Breath', '`breath_ground`: a marked cone that leaves you Slowed', 'the blindness, which is the client\'s, as with `murk`'),
   ('Turning', 'nothing', 'a room that turns (section 10)'),
  ],
  note='''The two stone elementals at the head's post stand in for what the rockfall should leave. The head
comes up when the claw is beaten: a post keyed to a clear (SLICE-QUEENS-VALE.md 10).'''),
 dict(name="Tvrdan's bout", rows=['tvrdan'],
  intro='''Rank VII, for one, and not a kill. No squad and no mender: that is the post's to enforce, as the
Sparring Ring does.''',
  blows=[
   ('Hammer', '`warhammer`, which can be parried, and `hammer`', 'a line said before a blow: he names each one (section 10)'),
   ('Shoulder', '`charge`: a run, a blow, and a knockdown on whoever it meets', 'a bout to falls (section 10): the knockdown is a fall, and three end it'),
  ]),
]

MATERIAL_NOTE = '''
None is new. The Golem's and Kamenjar's top core is `core/giantbone`, whose row is
SLICE-QUEENS-VALE.md 9. Until that row is in `items.toml` their lists name dragonbone, as the
Seal's does.
'''

RULE_TOKENS = ['goes_to', 'mends', 'takes', 'bout', 'rider', 'perch', 'wakes_on', 'sleeps_when', 'traps', 'nest', 'weak_spot', 'says', 'outcasts']

RULES_NEW = [
 ('A bout to falls', "Tvrdan's bout (QH-J3); the fourth son (PM-B6)", "the Sparring Ring's rule with a count on the post: `bout = { falls = 3 }`; a knockdown is a fall, nobody dies, and a body that is down is not struck", 'a fight to the death with a king, and with a farmer\'s son'),
 ('A spot a boss walks to', "Ogrim's Supper; the Golem's Shut", 'a creature field: `goes_to = { at or every_s, spot, does }`, and a body in its way that staggers it stops the walk', 'Ogrim never eats, and the Golem never shuts the gallery'),
 ('A hand on a staggered body', 'the Golem\'s word (QH-S5)', 'a held `E` on a creature while it is Staggered, for whoever carries the thing', 'the Golem cannot be ended'),
 ('`mends`', 'the troll (QH-T4)', 'a creature field: `mends = { per_s, unless = [statuses] }`', 'a big body with no answer to find'),
 ('Blows that do not count', 'the stone elemental (QH-T1); the Golem', 'a creature field: `takes = { slash = 0, pierce = 0 }`, and `weak_spot` for the heart-stone that shows after a slam', 'they are only big'),
 ('A count to hold through', 'QH-T1: the heap, while the cutters dig', 'a quest step: hold an encounter for a time, with nobody of it dead', 'the stone elemental is killed, which is not the quest'),
 ('A cart that is walked', 'QH-T2; QH-S6, with the stone on it', 'a body that keeps to a path while its escort is near, and a mind that prefers it: the slingers stone the ox', 'the escort is a walk'),
 ('A blow that leaves a body', "Ogrim's Goblin; what Kamenjar's rockfall leaves", 'a trigger: `on_hit = [ { creature = "goblin" } ]`, standing up at the impact', 'the goblins and the elementals are there from the start'),
 ('Two bodies that part', '`wolf_rider`', 'a creature field: `rider = "goblin"`, a second body that stands up when the first is Rooted or falls', 'a wolf with a name'),
 ('A perch', '`gargoyle`; `barrow_dead` on his slab', 'a creature field: `perch = { takes = 0 }` while it stands on its post; off it, or knocked off it, it is flesh', 'the gargoyle is a flyer and the chief is a swordsman'),
 ('A taking that wakes', 'the Nameless Barrow (QH-S2)', 'a thing on the map whose taking turns a post on whoever took it: `wakes_on`', 'the chief fights everybody, or nobody'),
 ('One that sleeps', 'the fire newt (QH-T5)', 'a creature field: `sleeps_when = [statuses]`; asleep, it is a thing carried', 'the newt is killed on a woodpile beside the powder'),
 ('Ground that does something', 'the lime pit (QH-T4); the kegs', 'a volume on the map with a status in it', 'the troll has to be burned by hand'),
 ('A trap', 'the gnomes\' ground', 'an area that waits for a foot: `traps = "quake"`', 'a gnome throws what he should have laid'),
 ('A mark that a blow breaks', "Bakren's Marks", 'an area with health, which a heavy blow on the ground ends', 'the ring is waited out'),
 ('A thing kicked back', "Dargan's Keg", 'a projectile that a kick turns round', 'the lane is left, always'),
 ('A room that turns', "Kamenjar's Turning", 'a step that strikes a named volume of the map after a count: half the cave', 'he is two bodies in a cave'),
 ('A nest', '`rib_wasp`', 'a thing on the map that sends more of a kind until it is burned', 'four wasps'),
 ('A bare face', 'the Dwarf Door: QH-S1, and Gvozden\'s trade', 'a giver that reads one slot of what a character wears', 'the Door trades with anybody'),
 ('A line said before a blow', "Tvrdan's bout", 'a string on an ability step, said by the body that makes it: `says`', 'he fights like anything else'),
]

RULES_OLD = [
 ('`rises`', 'the Golem, until its word is changed; `mud_man`'),
 ('A choice kept', 'Dargan (QH-J2); what the gnome is asked (QH-T6); the oath at the moot (QH-T7); whose silver pays the digger (QH-F2)'),
 ('A thing carried', 'the tally (QH-S2); the asking (QH-S4); the word (QH-S5); the pipe (QH-J1); the last man (QH-T1); the newt (QH-T5); the count and the dripstone (QH-F3)'),
 ('Night, or a step', 'the dusk patrol; the stone at the Lying Columns after QH-S6; Kamenjar, who does not wake after QH-T8; the marrow worm'),
 ('`call`', 'the lookout on the columns; the fires of the Ridge Camp'),
 ('A way that opens on a clear', "Kamenjar's head after his claw; the breach walled after the Golem"),
 ('Enemies that yield', 'Dargan; Kamenjar at a quarter; a five of goblins when its orc falls; the hirelings, when the pay-chest is overturned'),
 ('One who does not strike first', 'the shots behind the Door; the gargoyle; the chief on his slab; the newt'),
 ('Fire that bursts a cloud', 'the kegs of the Powder Hall; the mill'),
 ('One that follows a light', "the diggers' gallery, behind Draga's lamp (QH-F1)"),
 ('A louse that holds on', '`bone_louse` by the rib'),
]

RULE_NOTE = '''
A bout to falls is the cheapest of the new ones, since the Sparring Ring is most of it, and
it gives the land its king. A spot a boss walks to and a hand on a staggered body together
make the Golem, and with it the stone.
'''

LOOKS = [
 ('Props', 'a cauldron, a kettle drum, kegs, a lead slip, a split tally stick, an ox and cart, a red cap, a wet sack', 'none'),
 ('The map', 'a village, a road under a ridge, a camp, a mill and its bridge, a door in a cliff, a barrow, a cut into red earth, three depths of gallery', 'the Main Quarry and the North Road, which are built'),
]

CHANGES = [
 ('BESTIARY.md', 'twelve entries. A second element for four: `goblin_slinger`, `imp`, `gnome`, `pale_archer`. `homunculus` is fire or water by its flask, and `lizard_skulker` grass and air, as the venomer\'s blows want. One ability changed in six: `scraper`, `barrow_dead`, `cave_stalker`, `lizard_spear`, `marsh_wyvern`, `sea_witch`', 'the loader refuses a body that holds an ability of an element it has not got. Writing rows found it; the second round\'s check did not look'),
 ('SLICE-QUEENS-VALE.md', 'the proposed limit of a quest\'s name is 34, not 28', 'four titles are longer than 28, and the longest is 33'),
]

OPEN = '''
The Vale's own sheet is its smallest set. Six of its quests (QV-T2, QV-T4, QV-T5, QV-T6,
QV-F2, QV-F4), four body steps done there (PM-B2, PM-B7, PM-B8, PM-B10) and five of its
people are on SLICE-QUEENS-VALE-REST.md.
'''
