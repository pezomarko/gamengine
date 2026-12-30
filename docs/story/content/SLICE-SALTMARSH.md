# The Saltmarsh sheet (story content 9, v0)

Every row a builder would add to make the Saltmarsh playable, in the engine's own formats, as
SLICE-QUEENS-VALE.md did for the Vale: creature rows as `assets/content/creatures.toml` has
them, ability rows as `abilities.toml`, words as `assets/words/en.toml`, and the posts as a
map places them. This sheet is the whole land, not its smallest set. A row that an earlier
sheet wrote is named and not repeated: its key is the same everywhere.

Status (2026-12-25): v0, the content lead's, third round. **Proposals only.** Nothing under
`assets/` or `crates/` was changed, and none of this is built. The rows were checked as
section 12 says, by a port of the loader's rules and of the words lint, not by the tools
themselves.

## 1. What is on the sheet

| | Count | Waits for |
|---|---|---|
| Places | 16 words rows | a map of the lagoon, of which nothing is built |
| Creatures | 27 kinds at their posts: 1 built, 1 from earlier sheets, 25 new rows | the looks of section 11 |
| Bosses | 5 | the rules of section 10 |
| New abilities | 4 rows, 4 of which load today | nothing |
| People | 11 rows and their words | the quest table |
| Quests | 19 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | 1 new | a row in `items.toml` (section 9) |
| Posts | 121 bodies at 31 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. One creature row and two people have no
entry of their own in BESTIARY.md or PEOPLE.md; sections 4.2 and 7 say which and why.

## 2. The walk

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

## 3. Places

Sixteen places. Nothing of this land is in the words table: `place.river_mouth` is the
nearest thing built, a harbour south of the City, and LAND.md has the Saltmarsh to the west.
The Yard and its Sparring Ring, where Hranimir stands, have rows already.

```toml
[place.saltmarsh]
name = "Saltmarsh"
the = "the Saltmarsh"
line = "A lagoon behind a bar of sand: reeds, white salt pans and a road on stakes."

[place.solila]
name = "Solila"
the = "Solila"
line = "The salt-workers' village. The last house stands at the water."

[place.salt_pans]
name = "Salt Pans"
the = "the salt pans"
line = "White pans along the lagoon. The water is a hand higher every month."

[place.oldest_pan]
name = "Oldest Pan"
the = "the oldest pan"
line = "A pan that was never dug out. Each year has left a crust."

[place.stilt_hut]
name = "Hut on Stilts"
the = "the hut on stilts"
line = "The herb-woman's hut at Solila's edge."

[place.stake_road]
name = "Stake Road"
the = "the Stake Road"
line = "A causeway of stakes across the lagoon, with smoke pots against the midges."

[place.third_bridge]
name = "Third Bridge"
the = "the third bridge"
line = "The last bridge the people hold. The lizard-folk say the pans beyond are theirs."

[place.reed_channels]
name = "Reed Channels"
the = "the reed channels"
line = "Channels through the reeds on both sides of the road. The lizard-folk hold them."

[place.sea_gate]
name = "Sea-gate"
the = "the sea-gate"
line = "The old gate at the bar. It should stand shut on the flood. It is held open."

[place.ship_graves]
name = "Ship Graves"
the = "the Ship Graves"
line = "Ribs of old ships in the mud. A captain keeps his watch on the largest."

[place.dog_kings_mound]
name = "Dog-king's Mound"
the = "the Dog-king's Mound"
line = "An islet heaped with all the dog-heads have dug up. Cages stand round it."

[place.dukes_islet]
name = "Dukes' Islet"
the = "the Dukes' Islet"
line = "Where the first dukes lie. It shows at the lowest tide, with a stone on it."

[place.sunken_court]
name = "Sunken Court"
the = "the Sunken Court"
line = "A house the mud covered. Its upper windows are its doors. One is lit green."

[place.pot_hall]
name = "Pot Hall"
the = "the Pot Hall"
line = "A flooded store-room of upturned pots. Something knocks under each."

[place.open_lagoon]
name = "Open Lagoon"
the = "the open lagoon"
line = "Deep water beyond the stakes. Nobody goes out on it after dark."

[place.wet_meadow]
name = "Wet Meadow"
the = "the wet meadow"
line = "A meadow on the road from the Vale. It belongs to one bull."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the Stake Road, at each cold pot | `midges` | `midge_cloud` × 5 | dusk and dawn | SM-T4 |
| off the Stake Road, over the deep mud | `lights` | `wisp` × 3 | night | they lead off the road |
| the Stake Road, under water | `high_water` | `drowned` × 4 | high water | the road is shut by them twice a day |
| the toll bridge on the Stake Road | `toll` | `gilded` × 1, `cutthroat` × 2 | any | the Ford's toll |
| the Stake Road, the line | `line` | `levy_man` × 9 | low water | PM-B17: on your side |
| the far end of the Stake Road | `raid` | `psoglav` × 4, `slaver` × 2 | low water | PM-B17 |
| the same, the second coming | `raid#2` | `psoglav` × 4, `pack_lord` × 1, `slaver` × 1 | low water | PM-B17 |
| the reeds by the third bridge | `reeds` | `lizard_spear` × 3, `lizard_skulker` × 1, `dragonfly` × 3 | until the judge rules | SM-S2, SM-T3 |
| the far bridges | `far_bridges` | `lizard_spear` × 4, `lizard_skulker` × 2 | until the judge rules | SM-S2 |
| a reed channel, with a line of captives | `handover` | `slaver` × 2, `psoglav` × 2 | night | where people are handed over |
| the sea-gate at the bar | `gate` | `fish_folk` × 5 | any | SM-S1, SM-H2 |
| the same, the next shift | `gate#2` | `fish_folk` × 5 | any | SM-H2: they come to the conch |
| the last stake of the road | `last_stake` | `fish_folk` × 2 | dusk | SM-H1: watched, not fought |
| the mouth of the lagoon | `mouth` | `shark` × 2 | any | why nobody swims the bar |
| the causeway to the Mound | `causeway` | `psoglav` × 4 | any | SM-S3 |
| the gate of the Mound | `mound_gate` | `pack_lord` × 1, `psoglav` × 3 | any | SM-S3 |
| the Mound | `hogar` | `dog_king` × 1, `psoglav` × 4, `psoglav_digger` × 2 | any | SM-S3 |
| the same, at the first stroke of the bell | `hogar#2` | `psoglav` × 3 | unless the rope is cut | SM-S3 |
| the same, at the second | `hogar#3` | `psoglav` × 3 | unless the rope is cut | SM-S3 |
| the buried roof under the Mound | `niche` | `clay_watchman` × 1 | after Hogar | SM-F2: it keeps one door |
| the largest wreck | `wreck` | `drowned_captain` × 1, `drowned` × 4 | every tide, until the bell is rung | SM-T2 |
| a broken hull beside it | `hull` | `marsh_wyvern` × 1 | any | SM-T2: between the captain and his bell |
| the Sunken Court, the stair | `court` | `fish_folk` × 5, `drowned` × 3 | any | SM-F1, SM-H3 |
| the Sunken Court, a door | `court_door` | `clay_watchman` × 1 | any | SM-F1 |
| the Pot Hall | `pots` | `vodenjak` × 1 | if it comes to a fight | SM-H3 |
| the same, from under the pots | `pots#2` | `drowned` × 4 | if it comes to a fight | SM-H3: what he taps |
| the great hall of the Sunken Court | `ford` | `hand_ford` × 1 | any | SM-H4 |
| the Dukes' Islet | `hydra` | `marsh_hydra` × 6, `hydra_old_head` × 1 | the lowest tide | SM-S4 |
| a sleeping house of Solila | `sleeper` | `mora` × 1 | midnight to cock-crow | SM-T1: struck off, not killed |
| the open lagoon, off the stakes | `boom` | `bukavac` × 1, `bukavac_hind` × 1 | night | the Bukavac |
| the wet meadow | `meadow` | `aurochs` × 1 | any | SM-T6: led round, not killed |

By kind: `psoglav` 27, `fish_folk` 17, `drowned` 15, `levy_man` 9, `lizard_spear` 7,
`marsh_hydra` 6, `midge_cloud` 5, `slaver` 5, `wisp` 3, `lizard_skulker` 3, `dragonfly` 3,
`cutthroat` 2, `pack_lord` 2, `shark` 2, `psoglav_digger` 2, `clay_watchman` 2, `gilded` 1,
`dog_king` 1, `drowned_captain` 1, `marsh_wyvern` 1, `vodenjak` 1, `hand_ford` 1,
`hydra_old_head` 1, `mora` 1, `bukavac` 1, `bukavac_hind` 1, `aurochs` 1.

`psoglav_digger` is SLICE-QUARRY-HILLS.md's row and `cutthroat` is built. The nine of the
levy are on the people's side, which no post can say yet (section 10).

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `cutthroat` | built: `assets/content/creatures.toml` |
| `psoglav_digger` | SLICE-QUARRY-HILLS.md 4 |

25 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `drowned`: `kick` added as the second blow the table wants.
- `pack_lord`: `kick` added as the second blow the table wants.
- `lizard_spear`: `kick` added as the second blow the table wants.
- `lizard_skulker`: `kick` added as the second blow the table wants.
- `fish_folk`: `kick` added as the second blow the table wants.
- `drowned_captain`: `kick` added as the second blow the table wants.
- `marsh_wyvern`: `claw` added as the second blow the table wants.

`levy_man` has no entry in BESTIARY.md: he is one of the people, nine times, and stands on
your side. The Marsh Hydra is seven rows' worth of two: six of `marsh_hydra`, a head of 500,
and `hydra_old_head`, which does not die and carries the table. The Bukavac is two bodies of
6,000: BOSSES.md does not divide it, and fore and hind is the simplest division of six legs.
`drowned_captain` is Muncimir to fight and `muncimir` of section 7 is the same man at the
turn of the tide. `vodenjak` is the Pot-keeper if it comes to a fight, and `pot_keeper` is
he who dices.

```toml
[[creature]]
key = "midge_cloud"
name = "Midge Cloud"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 16, spr = 12 }
health = 45
might = 1.0
primary = "air_blow"
secondary = "gust"
actives = ["midges"]
sight = 300
leash = 200
still = true
respawn_s = 600
# takes = { slash = 0, pierce = 0, blunt = 0 }    # a blade goes through it (SLICE-QUARRY-HILLS.md 10)
# scatters_on = ["burn", "launched"]   # fire, smoke or a gust (section 10)
# the table wants two blows and a cloud has none: `air_blow` and `gust` stand in, and `midges` is all it does

[[creature]]
key = "wisp"
name = "Wisp"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["fire", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 16, spr = 12 }
health = 40
might = 1.0
primary = "firebolt"
secondary = "air_blow"
actives = ["blink"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "drowned"
name = "The Drowned"
model = "yard_master"            # a stand-in until it has a look of its own
holds = ""
frame = "striker"
aspects = ["water"]
attributes = { str = 12, agi = 12, con = 10, int = 6, spr = 6 }
health = 60
might = 1.0
primary = "fists"
secondary = "kick"
actives = ["grasp"]
sight = 500
leash = 800
respawn_s = 600
# rises = { after_s = 8 }             # unless its answer is met: BESTIARY.md, and section 10

[[creature]]
key = "gilded"
name = "The Gilded"
model = "warden"            # a stand-in until it has a look of its own
scale = 1.3
frame = "colossus"
aspects = ["ground"]
attributes = { str = 19, agi = 6, con = 19, int = 4, spr = 6 }
health = 450
might = 1.4
primary = "warhammer"
secondary = "stomp"
actives = ["overhead", "fortify"]
sight = 500
leash = 700
respawn_s = 600
# BESTIARY.md: the Warden's body will do, gilded

[[creature]]
key = "levy_man"
name = "Levy Man"
model = "shieldbearer"
frame = "striker"
aspects = []
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 140
might = 1.0
primary = "spear"
secondary = "shield_bash"
guard = "shield_wall"
sight = 500
leash = 800
respawn_s = 600
# side = "people"                      # he stands with you, and enemies go for him (section 10)

[[creature]]
key = "psoglav"
name = "Psoglav"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 140
might = 1.0
primary = "axe"
secondary = "bite"
actives = ["charge"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "slaver"
name = "Slaver"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 130
might = 1.0
primary = "mace"
secondary = "kick"
actives = ["snare"]
sight = 500
leash = 800
respawn_s = 600
# captives = 4                         # roped behind him; they walk home when he is down (section 10)

[[creature]]
key = "pack_lord"
name = "Pack-lord"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 480
might = 1.4
primary = "greataxe"
secondary = "kick"
actives = ["charge", "tiger_roar", "howl"]
sight = 500
leash = 800
respawn_s = 600
# yields = { pack = true }              # when he falls the pack carries off its dead and goes

[[creature]]
key = "lizard_spear"
name = "Lizard Spear"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 170
might = 1.0
primary = "thrust"
secondary = "kick"
actives = ["tail_sweep", "dash", "burrow"]
sight = 500
leash = 800
respawn_s = 600
# the burrow is a dive: it goes under the water and comes up behind

[[creature]]
key = "lizard_skulker"
name = "Lizard Skulker"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["grass", "air"]
attributes = { str = 8, agi = 18, con = 7, int = 10, spr = 6 }
health = 120
might = 1.0
primary = "venom_thorn"
secondary = "kick"
actives = ["vanish", "poison_cloud"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "dragonfly"
name = "Great Dragonfly"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 40
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["dash"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "fish_folk"
name = "Fish-folk"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water"]
attributes = { str = 12, agi = 12, con = 10, int = 6, spr = 6 }
health = 50
might = 1.0
primary = "thrust"
secondary = "kick"
actives = ["snare", "horn_call"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "shark"
name = "Shark"
frame = "striker"              # no model: a swimmer, a new rig (section 11)
aspects = ["water"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 200
might = 1.0
primary = "bite"
secondary = "water_blow"
actives = ["charge"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "dog_king"
name = "Hogar"
model = "warden"            # a stand-in until it has a look of its own
scale = 2.0
frame = "colossus"
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1600
might = 2.0
stagger_threshold = 400
primary = "warhammer"
secondary = "stone_throw"
actives = ["howl", "trample", "bellow"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# `stone_throw` is Fetch: the pack should run to where the bone lands (section 10)
[creature.loot]
components = 3
standard = ["core/iron", "frame/oak", "catalyst/basalt"]
top = ["core/steel", "frame/whalebone", "gem/garnet"]
coin = 2

[[creature]]
key = "clay_watchman"
name = "Clay Watchman"
model = "ironclad"            # a stand-in until it has a look of its own
holds = ""
frame = "colossus"
aspects = ["ground"]
attributes = { str = 18, agi = 6, con = 18, int = 4, spr = 6 }
health = 210
might = 1.0
primary = "ground_blow"
secondary = "slam"
actives = ["stomp", "fortify"]
sight = 500
leash = 200
still = true
respawn_s = 600
# it guards one door and does not follow past it: the short leash

[[creature]]
key = "drowned_captain"
name = "Muncimir"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water"]
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 500
might = 1.4
primary = "sword"
secondary = "kick"
actives = ["overhead", "war_standard"]
sight = 500
leash = 800
respawn_s = 600
# BESTIARY.md gives him `sword_3`, which is the third stroke of `sword` and comes with it
# also in BESTIARY.md: `raise_dead`, which waits for its verb (SLICE-QUEENS-VALE.md 6)
# ends_on = "the bell"                 # rung, his watch is over (section 10)

[[creature]]
key = "marsh_wyvern"
name = "Marsh Wyvern"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["water", "grass"]
attributes = { str = 8, agi = 20, con = 7, int = 12, spr = 6 }
health = 1400
might = 2.0
primary = "bite"
secondary = "claw"
actives = ["swoop", "burrow", "venom_bolt"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "vodenjak"
name = "The Pot-keeper"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
frame = "caster"
aspects = ["water"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 16 }
health = 1400
might = 2.0
stagger_threshold = 400
primary = "water_blow"
secondary = "chill_wave"
actives = ["grasp", "frost_nova"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# also in BESTIARY.md: `raise_dead`, which waits for its verb (SLICE-QUEENS-VALE.md 6)
# weakened_by = "a pot turned"         # each one frees a soul (section 10)
[creature.loot]
components = 3
standard = ["core/bronze", "frame/oak", "catalyst/rime"]
top = ["core/steel", "frame/whalebone", "catalyst/rime"]
coin = 2

[[creature]]
key = "hand_ford"
name = "The Ford"
model = "warden"            # a stand-in until it has a look of its own
scale = 2.0
frame = "colossus"
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3200
might = 2.2
stagger_threshold = 400
primary = "mace"
secondary = "water_blow"
actives = ["chill_wave", "overhead", "grasp", "frost_nova"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# water = { high = "slow all but him, and he mends", low = "he backs to the stair-well", dry = "he can be ended" }    # section 10
# ends_on = "the pot broken on the dais"
[creature.loot]
components = 4
standard = ["core/iron", "frame/oak", "catalyst/rime", "gem/quartz"]
top = ["core/steel", "frame/whalebone", "catalyst/rime", "gem/opal"]   # gem/pearl once its row is in
coin = 3

[[creature]]
key = "marsh_hydra"
name = "Hydra Head"
frame = "colossus"              # no model: a neck and a head, a new rig (section 11)
aspects = ["water", "grass"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 500
might = 2.2
stagger_threshold = 400
primary = "bite"
secondary = "water_blow"
actives = ["spit", "murk"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# rises = { after_s = 10, unless = ["burn"], double = true }    # it grows back double unless the stump is Burning

[[creature]]
key = "hydra_old_head"
name = "The Old Head"
frame = "colossus"              # no model: a neck and a head, a new rig (section 11)
aspects = ["water", "grass"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "bite"
secondary = "water_blow"
actives = ["spit", "murk", "tail_sweep"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# never_below = 0.1                    # it does not die: the stone raised ends the fight (section 10)
# gem/pearl is on this sheet (section 9)
[creature.loot]
components = 4
standard = ["core/iron", "frame/oak", "catalyst/umbra", "gem/quartz"]
top = ["core/steel", "frame/whalebone", "catalyst/rime", "gem/opal"]   # gem/pearl once its row is in
coin = 3

[[creature]]
key = "mora"
name = "Mora"
frame = "caster"              # no model: a shapeless body, a new rig (section 11)
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 16 }
health = 1200
might = 2.0
primary = "shadow_dart"
secondary = "air_blow"
actives = ["night_weight", "slip", "vanish"]
sight = 800
leash = 600
respawn_s = 600
# yields = { at_hour = "cock-crow" }    # she is not killed (section 10)

[[creature]]
key = "bukavac"
name = "The Bukavac"
frame = "colossus"              # no model: six legs and horns, a new rig (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "water_blow"
actives = ["swoop", "trample", "grasp", "roar"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# shuns = "fire"                       # it will not come near a lit pot (section 10)
# perch = { takes = 0, where = "deep water" }    # under water it cannot be hurt
[creature.loot]
components = 4
standard = ["core/iron", "frame/oak", "catalyst/rime", "gem/garnet"]
top = ["core/steel", "frame/whalebone", "catalyst/rime", "gem/opal"]
coin = 5

[[creature]]
key = "bukavac_hind"
name = "Bukavac's Hind Legs"
frame = "colossus"              # no model: the hind four of six legs, a new rig (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "claw"
secondary = "water_blow"
actives = ["chill_wave", "tail_sweep"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# shuns = "fire"

[[creature]]
key = "aurochs"
name = "Aurochs"
frame = "colossus"              # no model: four legs, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 19, agi = 6, con = 19, int = 4, spr = 6 }
health = 550
might = 1.4
primary = "ground_blow"
secondary = "slam"
actives = ["charge", "trample"]
sight = 500
leash = 500
respawn_s = 600
# it wants its meadow and nothing else: it turns back at the trees (the short leash)
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Three are written here, since the row has no entry there
or is one body of several: `levy_man`, `hydra_old_head`, `bukavac_hind`.

```toml
[creature.midge_cloud]
name = "Midge Cloud"
a = "a midge cloud"
line = "A grey cloud over the reeds that bites all over at once."
tip = "A blade goes through it. Fire, smoke or a gust scatters it."

[creature.wisp]
name = "Wisp"
a = "a wisp"
line = "A small light over the marsh. It wants you to follow it off the road."
tip = "It hurts only those who leave the road. Stay on the stakes."

[creature.drowned]
name = "The Drowned"
a = "the Drowned"
line = "Comes out of the water for whoever walks beside it. Drags them in."
tip = "Fight it on dry ground. In the water it gets up again."

[creature.gilded]
name = "The Gilded"
a = "the Gilded"
line = "A sworn traitor, more gold than man. Blades slide off the gold."
tip = "Parry his heavy blow and his own weapon cuts him. Strike where it bleeds."

[creature.levy_man]
name = "Levy Man"
a = "a man of the levy"
line = "One of the zupan's levy. He has a shield, a spear and no idea of a line."
tip = "Your shield covers the man on your left. Step out and the line opens there."

[creature.psoglav]
name = "Psoglav"
a = "a psoglav"
line = "A man's body, a dog's head, iron teeth. It smells who is bleeding."
tip = "They all go for whoever bleeds. Bind the wound or stand behind a shield."

[creature.slaver]
name = "Slaver"
a = "a slaver"
line = "Takes people alive for the market. Nets one of you and drags."
tip = "Cut the net off your friend at once. He cannot fight and pull together."

[creature.pack_lord]
name = "Pack-lord"
a = "a pack-lord"
line = "The biggest dog-head, on a horse's legs. When he howls, more come."
tip = "He throws his head back to howl. Break it, or count on two more."

[creature.lizard_spear]
name = "Lizard Spear"
a = "a lizard spear"
line = "A lizard that walks upright and keeps the reed channels. Cold slows it."
tip = "It goes under and comes up behind you. Chill the water and it is slow."

[creature.lizard_skulker]
name = "Lizard Skulker"
a = "a lizard skulker"
line = "A blowpipe in the reeds. You see the dart before you see the lizard."
tip = "Reeds that move against the wind are hiding it. Burn them or blow them flat."

[creature.dragonfly]
name = "Great Dragonfly"
a = "a great dragonfly"
line = "A dragonfly as long as an arm. It hovers, then it is on you."
tip = "It darts in a straight line. Step aside and hit it while it hovers."

[creature.fish_folk]
name = "Fish-folk"
a = "a fish-folk"
line = "Big-headed, wide-mouthed, out of the sea in fives. One carries a conch."
tip = "Draw them up the beach. Dry, they are slow. Take the conch first."

[creature.shark]
name = "Shark"
a = "a shark"
line = "A grey fin in the channel. It comes to blood in the water."
tip = "Get out of the water. If you cannot, do not bleed."

[creature.dog_king]
name = "Hogar"
a = "Hogar"
line = "Hogar, king of the dog-heads, on a mound of everything they dug up."
tip = "He throws bones for his pack to fetch. Do not stand where one lands."

[creature.clay_watchman]
name = "Clay Watchman"
a = "a clay watchman"
line = "A figure of fired clay from a buried house. It guards one door."
tip = "Blades skid off fired clay. A hammer cracks it. It does not leave its door."

[creature.drowned_captain]
name = "Muncimir"
a = "the drowned captain"
line = "Captain of a ship that sank. He and his crew come up with every tide."
tip = "Ring the ship's bell. It ends the watch, and the crew lies down."

[creature.marsh_wyvern]
name = "Marsh Wyvern"
a = "a marsh wyvern"
line = "A mud-coloured wyvern that nests in a wreck. It comes up from under you."
tip = "It cannot come up through timber. Stand on the wreck, not the mud."

[creature.vodenjak]
name = "The Pot-keeper"
a = "the Pot-keeper"
line = "The water-man. He keeps the souls of the drowned under pots, on the bottom."
tip = "Turn his pots over. Every soul let out is strength he loses."

[creature.hand_ford]
name = "The Ford"
a = "the Ford"
line = "Drzivoj of the salt. He showed the foreign host where to cross."
tip = "He cannot drown and cannot leave the water. Break his pot, then fight him dry."

[creature.marsh_hydra]
name = "Hydra Head"
a = "a head of the hydra"
line = "Seven heads, coiled round the drowned stone on the Dukes' Islet."
tip = "Seven heads and one tide. Burn each stump, and watch the water."

[creature.hydra_old_head]
name = "The Old Head"
a = "the old head"
line = "The seventh head, and the oldest. It does not die at all."
tip = "Keep it off the ropes. The fight ends when the stone stands."

[creature.mora]
name = "Mora"
a = "a mora"
line = "A weight on the chest of a sleeper. By day she is somebody's neighbour."
tip = "She sits on one at a time. The others must strike her off."

[creature.bukavac]
name = "The Bukavac"
a = "the Bukavac"
line = "Six legs, twisted horns and a boom like a drum under water. It comes at night."
tip = "The boom comes before the leap. When the lagoon goes quiet, leave the water."

[creature.bukavac_hind]
name = "Bukavac's Hind Legs"
a = "the Bukavac's hind legs"
line = "The hind legs of the thing in the lagoon. They are on the bottom only in the shallows."
tip = "Herd it into the shallows with fire. There it cannot dive."

[creature.aurochs]
name = "Aurochs"
a = "an aurochs"
line = "A wild bull as high as a man at the shoulder. The meadow is his."
tip = "Leave his meadow and he lets you go. Stay, and stand beside a tree."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 Hogar

Rank V, for one or a few: `dog_king` on his heap with six of the pack, and two more posts of
the same name for the bell.

| Blow | Built as | Waits for |
|---|---|---|
| Fetch | `stone_throw`: a bone, at one of you | `call`, pointed at a spot: the pack runs to where the bone lands (SLICE-QUEENS-VALE.md 10) |
| The Crown | `trample`: a run down a lane that knocks down all in it | captives (section 10): the cages are in the lane if you stood before them |
| The Bell | `howl`, and the posts `hogar#2` and `hogar#3` | `call`, to bring them; a hand unseen (section 10), to cut the rope before the fight |

### 5.2 The Pot-keeper

Rank V, for one or a few, and only if it comes to a fight. The bargain and the dice are SM-H3
and need people who talk and a stake (section 10).

| Blow | Built as | Waits for |
|---|---|---|
| Drag | `grasp` (SLICE-QUEENS-VALE.md 6) | a hold that only a stagger of the holder ends |
| Cold | `frost_nova`, and `chill_wave` | water that rises and falls (section 10): out of the water is the answer, and the hall has to have a dry place |
| The Drowned | the post `pots#2`: four `drowned`, there from the start | `raise` (SLICE-QUEENS-VALE.md 10) |

Every pot turned weakens him: that is the Vale's lamps over again, a thing in the room that a
hand changes and the boss feels. The wrong pot warns the Ford, which is a deed on the books.

### 5.3 The Ford

Rank VI, for several, one of the Five Hands. The fight is the water: high, low and dry.

| Blow | Built as | Waits for |
|---|---|---|
| The Sceptre | `overhead`, which can be parried, and `mace` between | a parry that turns the blow on the striker, if the guard does not already |
| Under | `grasp` | a hold on the bottom that only his stagger ends |
| Break the pot | nothing | a thing carried and a reading at the dais (SLICE-QUEENS-VALE.md 10); water that rises and falls (section 10), with three plugs to pull |

Until the water exists he is a big body with a mace. The sea-gate shut beforehand (SM-H2) is a
deed on the books that keeps the tide from coming back.

### 5.4 The Marsh Hydra

Rank VI, for several: six heads of 500 and the old head, one encounter. Nothing here is killed
for good. The fight ends when four of you have hauled the stone upright.

| Blow | Built as | Waits for |
|---|---|---|
| Bite | `bite` (SLICE-QUEENS-VALE.md 6) | nothing |
| Spit | `spit` (section 6) | nothing |
| Mist | `murk` (SLICE-QUEENS-VALE.md 6) | not seeing out of it, which is the client's |

A head grows back double unless its stump is Burning: `rises`, with `unless` and `double`. The
haul is a haul by several hands, and the tide is water that rises and falls (section 10). The
table is paid when the stone stands: a table paid without a death (section 10).

### 5.5 The Bukavac

Rank VII, for many, an apex: two bodies of 6,000, fought from rafts tied to the stakes of the
old road, at night.

| Blow | Built as | Waits for |
|---|---|---|
| The Boom | `roar` (SLICE-QUARRY-HILLS.md 6), then `swoop` onto where it was aimed | the leap to where the most people stand: a mind that counts heads; rafts (section 10) |
| Horns | `trample` | the raft as the lane |
| Strangle | `grasp` | a hold under water that only a stagger ends |

It will not come near fire, and lit reed-pots herd it into the shallows: one that keeps off
fire (section 10). Under deep water it cannot be hurt: a perch (SLICE-QUARRY-HILLS.md 10).

## 6. New abilities

4 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `midges` | yes | nothing |
| `snare` | yes | the cutting and the burning: today it holds for six seconds, and a cleanse ends it |
| `spit` | yes | nothing |
| `night_weight` | yes | nothing: the hold is made of what there is |

From earlier sheets, used here: `grasp` (SLICE-QUEENS-VALE.md 6), `bite` (SLICE-QUEENS-VALE.md
6), `howl` (SLICE-QUEENS-VALE.md 6), `tail_sweep` (SLICE-QUARRY-HILLS.md 6), `burrow`
(SLICE-QUARRY-HILLS.md 6), `claw` (SLICE-QUEENS-VALE.md 6), `horn_call` (SLICE-QUEENS-VALE.md
6), `trample` (SLICE-QUARRY-HILLS.md 6), `swoop` (SLICE-QUARRY-HILLS.md 6), `murk`
(SLICE-QUEENS-VALE.md 6), `roar` (SLICE-QUARRY-HILLS.md 6).

```toml
# The cloud itself: whoever stands in it is Weakened and slowly hurt.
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
  { status = "weaken", duration_ms = 1500, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" },
  { status = "bleed", duration_ms = 1500, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" },
]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# A thrown net: whoever it lands on is Rooted.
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
on_hit = [ { status = { status = "root", duration_ms = 6000, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" } } ]

# A head swells at the throat, a ring is marked, and venom lands in it.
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
effects = [ { status = "bleed", duration_ms = 6000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 6
requires_los = false
exclude_actor = true

# Sits on one target: Knocked Down, squeezed twice and left Weakened, and the sitter mends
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
melee_arc = { reach = 60, arc = 50, half_height = 40, windup_ms = 500, active_ms = 80, recovery_ms = 100, damage = { amount = 2, type = "blunt", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30 }
[[ability.step]]
at_ms = 500
apply_status = { status = "knockdown", duration_ms = 1500, magnitude = 1, target = "hit" }
[[ability.step]]
at_ms = 500
apply_status = { status = "regen", duration_ms = 4000, magnitude = 5, max_stacks = 1, stacking = "refresh", target = "actor" }
[[ability.step]]
at_ms = 1800
melee_arc = { reach = 60, arc = 50, half_height = 40, windup_ms = 100, active_ms = 60, recovery_ms = 100, damage = { amount = 3, type = "blunt", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 0 }
[[ability.step]]
at_ms = 1900
apply_status = { status = "knockdown", duration_ms = 1500, magnitude = 1, target = "hit" }
[[ability.step]]
at_ms = 3200
melee_arc = { reach = 60, arc = 50, half_height = 40, windup_ms = 100, active_ms = 60, recovery_ms = 300, damage = { amount = 3, type = "blunt", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 0 }
[[ability.step]]
at_ms = 3300
apply_status = { status = "weaken", duration_ms = 6000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "hit" }
```

### 6.1 Their words

```toml
[ability.midges]
name = "Midges"
line = "It bites all over at once. You weaken and bleed while you stand in it."

[ability.snare]
name = "Snare"
line = "A thrown net. You are held until a friend cuts it or it burns."

[ability.spit]
name = "Spit"
line = "A head swells at the throat and a ring is marked. Get out of the ring."

[ability.night_weight]
name = "Night Weight"
line = "It sits on one of you and drains them. Strike the sitter."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Ljudogoj | `ljudogoj` | Solila | 8. The Saltmarsh |
| Gostislav | `gostislav` | Salt Pans | 8. The Saltmarsh |
| Rusa | `rusa` | Hut on Stilts | 8. The Saltmarsh |
| Neda | `neda` | Solila | 8. The Saltmarsh |
| Slavac | `slavac` | Reed Channels | 8. The Saltmarsh |
| Suska | `suska` | Third Bridge | 8. The Saltmarsh |
| The Pot-keeper | `pot_keeper` | Pot Hall | 8. The Saltmarsh |
| Muncimir | `muncimir` | Ship Graves | 8. The Saltmarsh |
| Hranimir | `hranimir` | Sparring Ring | 1. Pomer: the king and the court |
| Old Salt-worker | `old_salter` | Solila | QUESTS.md, SM-T5 |
| Salt Carter | `salt_carter` | Wet Meadow | QUESTS.md, SM-T6 |

Hranimir is PEOPLE.md 1's and stands in Pomer: he is the Sparring Master, whose row to fight
is built (`yard_master`), and this is the same man to speak to. The old salt-worker and the
salt carter give SM-T5 and SM-T6 and have no entry in PEOPLE.md; their `hello` is new here.

```toml
[[creature]]
key = "ljudogoj"
name = "Ljudogoj"
model = "keeper"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "ljudogoj"

[[creature]]
key = "gostislav"
name = "Gostislav"
model = "outfitter"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "gostislav"

[[creature]]
key = "rusa"
name = "Rusa"
model = "quartermaster"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "rusa"

[[creature]]
key = "neda"
name = "Neda"
model = "armourer"
scale = 0.9
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "neda"

[[creature]]
key = "slavac"
name = "Slavac"
model = "weaponsmith"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "slavac"

[[creature]]
key = "suska"
name = "Suska"
holds = ""
frame = "striker"              # no model: a lizard's head and tail on a built body (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "suska"

[[creature]]
key = "pot_keeper"
name = "The Pot-keeper"
model = "keeper"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "pot_keeper"

[[creature]]
key = "muncimir"
name = "Muncimir"
model = "outfitter"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "muncimir"

[[creature]]
key = "hranimir"
name = "Hranimir"
model = "quartermaster"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "hranimir"

[[creature]]
key = "old_salter"
name = "Old Salt-worker"
model = "armourer"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "old_salter"

[[creature]]
key = "salt_carter"
name = "Salt Carter"
model = "weaponsmith"
holds = ""
frame = "striker"
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "salt_carter"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md, or in the file the table above names for one
who is not there.

```toml
[person.ljudogoj]
name = "Ljudogoj"
a = "Ljudogoj"
line = "Head of the Polecici, zupan of the Saltmarsh. His brother is the Ford."
hello = "My brother is in that water. I leave bread on the last stake. It is gone by morning."
prompt = "Talk to Ljudogoj"

[person.gostislav]
name = "Gostislav"
a = "Gostislav"
line = "The pan-master. He wants the sea-gate shut before the spring tides."
hello = "A hand higher every month. The pans do not care whose fault it is."
prompt = "Talk to Gostislav"

[person.rusa]
name = "Rusa"
a = "Rusa"
line = "The herb-woman, in a hut on stilts at Solila's edge."
hello = "Say to her: come tomorrow and I will give you salt. Then watch your door at dawn."
prompt = "Talk to Rusa"

[person.neda]
name = "Neda"
a = "Neda"
line = "A girl of fourteen who sleeps badly. She is tired every morning."
hello = "I sleep ten hours and wake as if I had walked all night."
prompt = "Talk to Neda"

[person.slavac]
name = "Slavac"
a = "Slavac"
line = "A smuggler in a flat boat in the reeds. He knows every channel."
hello = "No toll to the king, the Ford or the lizards. A little to each. It comes cheaper."
prompt = "Talk to Slavac"

[person.suska]
name = "Suska"
a = "Suska"
line = "A lizard-woman in exile. She said her people's claim could be argued."
hello = "We had the pans first. I said: tell them so. They said: bite them. So I am here."
prompt = "Talk to Suska"

[person.pot_keeper]
name = "The Pot-keeper"
a = "the Pot-keeper"
line = "A water-man in a green coat with a wet left sleeve. He keeps pots."
hello = "Each pot, a soul. I do not hurt them. I like to hear them knock."
prompt = "Talk to the Pot-keeper"

[person.muncimir]
name = "Muncimir"
a = "Muncimir"
line = "A drowned captain at the rail of his wreck. He talks at the turn of the tide."
hello = "Is the war over? Nobody came to tell me. I would have come up."
prompt = "Talk to Muncimir"

[person.hranimir]
name = "Hranimir"
a = "Hranimir"
line = "The satnik, captain of the Yard. He taught the king."
hello = "Guard first. Who can guard may learn the rest. Who cannot is dead."
prompt = "Talk to Hranimir"

[person.old_salter]
name = "Old Salt-worker"
a = "an old salt-worker"
line = "One of three old men of Solila. Each knows a part of what bellows."
hello = "It bellows, and the boats stay in. My father saw it once. I never have."
prompt = "Talk to an old salt-worker"

[person.salt_carter]
name = "Salt Carter"
a = "a salt carter"
line = "A carter with salt for the Vale, stopped at the edge of a meadow."
hello = "I have crossed here twenty years. He has never once let me forget whose it is."
prompt = "Talk to a salt carter"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 19 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B17 Soldier: a file of ten | `hranimir` | PM-B2 (Monastery Valley) | PM-B18 (Gvozd) |
| PM-B11 Elder: the cut leaf | `rusa` | nothing | PM-B27 (The Ponor) |
| SM-S1 A hand higher | `gostislav` | nothing | SM-S2, SM-H1 |
| SM-S2 Forty names | `suska` | SM-S1 | SM-S3 |
| SM-S3 The Dog-king's Mound | `gostislav` | SM-S2 | SM-S4, SM-F2 |
| SM-S4 The lowest tide | `ljudogoj` | SM-S3; the year's lowest tide, or the sea-gate shut (SM-H2) | PB-S1 (Perun's Brow), US-T1 (The Unsworn Shore), PO-S1 (The Ponor) |
| SM-H1 Bread on the last stake | `ljudogoj` | SM-S1 or PM-C5 (Pomer) | SM-H2 |
| SM-H2 Shut the gate | `gostislav` | SM-H1 | SM-H3 |
| SM-H3 A pot for a pot | `pot_keeper` | SM-H2 | SM-H4 |
| SM-H4 The Ford | `ljudogoj` | SM-H3 | PM-C5 (Pomer) |
| SM-T1 Come tomorrow for salt | `rusa` | nothing | none |
| SM-T2 Is the war over | `muncimir` | the turn of the tide | SM-H3 |
| SM-T3 A sack of nails | `slavac` | nothing | none |
| SM-T4 The pots that went out | `gostislav` | nothing | none |
| SM-T5 What bellows | `old_salter` | nothing | none |
| SM-T6 His meadow | `salt_carter` | nothing | none |
| SM-F1 Windows for doors | `gostislav` | nothing | SM-F2 |
| SM-F2 Under the heap | `ljudogoj` | SM-F1, SM-S3 | SM-F3 |
| SM-F3 The oldest pan | `gostislav` | SM-F2 | QV-F4 (Monastery Valley) |

PM-B17 is a Soldier's third step and PM-B11 an Elder's first; both are done here
(GRAPH.md 3). SM-S2 ends at the law-bench in Pomer, before the judge of
SLICE-QUEENS-VALE.md 7. SM-F3 ends in the Vale with brother Krsevan.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b17"
giver = "hranimir"
place = "yard_ring"
kinds = ["hold"]
needs = [["pm_b2"]]
opens = ["pm_b18"]
reward = { coin = 0 }

[[quest]]
key = "pm_b11"
giver = "rusa"
place = "solila"
kinds = ["find"]
needs = []
opens = ["pm_b27"]
reward = { coin = 0 }

[[quest]]
key = "sm_s1"
giver = "gostislav"
place = "salt_pans"
kinds = ["find"]
needs = []
opens = ["sm_s2", "sm_h1"]
reward = { coin = 0 }

[[quest]]
key = "sm_s2"
giver = "suska"
place = "third_bridge"
kinds = ["escort", "hear"]
needs = [["sm_s1"]]
opens = ["sm_s3"]
reward = { coin = 0 }

[[quest]]
key = "sm_s3"
giver = "gostislav"
place = "salt_pans"
kinds = ["fight"]
needs = [["sm_s2"]]
opens = ["sm_s4", "sm_f2"]
reward = { coin = 0 }

[[quest]]
key = "sm_s4"
giver = "ljudogoj"
place = "solila"
kinds = ["hold"]
needs = [["sm_s3"]]
opens = ["pb_s1", "us_t1", "po_s1"]
# also: the year's lowest tide, or the sea-gate shut (SM-H2)
reward = { coin = 0 }

[[quest]]
key = "sm_h1"
giver = "ljudogoj"
place = "solila"
kinds = ["find"]
needs = [["sm_s1", "pm_c5"]]
opens = ["sm_h2"]
reward = { coin = 0 }

[[quest]]
key = "sm_h2"
giver = "gostislav"
place = "sea_gate"
kinds = ["hold"]
needs = [["sm_h1"]]
opens = ["sm_h3"]
reward = { coin = 1 }

[[quest]]
key = "sm_h3"
giver = "pot_keeper"
place = "pot_hall"
kinds = ["bargain", "choose"]
needs = [["sm_h2"]]
opens = ["sm_h4"]
reward = { coin = 0 }

[[quest]]
key = "sm_h4"
giver = "ljudogoj"
place = "solila"
kinds = ["fight", "choose"]
needs = [["sm_h3"]]
opens = ["pm_c5"]
reward = { coin = 0 }

[[quest]]
key = "sm_t1"
giver = "rusa"
place = "stilt_hut"
kinds = ["learn", "choose"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "sm_t2"
giver = "muncimir"
place = "ship_graves"
kinds = ["find"]
needs = []
opens = ["sm_h3"]
# also: the turn of the tide
reward = { coin = 0 }

[[quest]]
key = "sm_t3"
giver = "slavac"
place = "reed_channels"
kinds = ["carry", "choose"]
needs = []
opens = []
reward = { coin = 2 }

[[quest]]
key = "sm_t4"
giver = "gostislav"
place = "stake_road"
kinds = ["learn", "carry"]
needs = []
opens = []
reward = { coin = 1 }

[[quest]]
key = "sm_t5"
giver = "old_salter"
place = "solila"
kinds = ["learn"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "sm_t6"
giver = "salt_carter"
place = "wet_meadow"
kinds = ["learn", "escort"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "sm_f1"
giver = "gostislav"
place = "salt_pans"
kinds = ["find"]
needs = []
opens = ["sm_f2"]
reward = { coin = 0 }

[[quest]]
key = "sm_f2"
giver = "ljudogoj"
place = "dog_kings_mound"
kinds = ["find"]
needs = [["sm_f1"], ["sm_s3"]]
opens = ["sm_f3"]
reward = { coin = 0 }

[[quest]]
key = "sm_f3"
giver = "gostislav"
place = "oldest_pan"
kinds = ["carry"]
needs = [["sm_f2"]]
opens = ["qv_f4"]
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b17]
name = "Soldier: a file of ten"
do = "Hold the Stake Road with nine men of the levy"
said = "Nine of the levy, and none of them has stood. You are the tenth. Make it a line."
said_done = "Nine went out and nine came back. You did not step out once. I asked."

[quest.pm_b11]
name = "Elder: the cut leaf"
do = "Find who cut the fourth leaf from the old book"
said = "Hawthorn, fire, a name. There was a fourth. Mine is cut out too. Look at the stub."
said_done = "A razor. Somebody paid for that. Nobody pays for what does not work."

[quest.sm_s1]
name = "A hand higher"
do = "Find why the lagoon rises a hand every month"
said = "A hand higher every month. The pans do not care whose fault it is. I do."
said_done = "Holding it open? Fish do not think of gates. Somebody thought of it for them."

[quest.sm_s2]
name = "Forty names"
do = "Bring the lizard-woman before the judge in Pomer"
said = "Bring me your judge. I have forty names to read to him."
said_done = "He listened to all forty. They will have me back now, or they will not."

[quest.sm_s3]
name = "The Dog-king's Mound"
do = "Bring Solila's people back from the Dog-king's Mound"
said = "Seven of ours are in his cages. He sells in the spring. It is nearly spring."
said_done = "Seven. All seven. I had the graves marked out. I will unmark them."

[quest.sm_s4]
name = "The lowest tide"
do = "Raise Lobel's stone at the lowest tide"
said = "My fathers are buried on that islet under the water. Bring rope. Bring everybody."
said_done = "It stands. It is wet, and it is speaking. Salt and ships, we were. We may be again."

[quest.sm_h1]
name = "Bread on the last stake"
do = "See who takes the bread from the last stake"
said = "My brother is in that water. I leave bread. I have not looked to see who takes it."
said_done = "Then he is fed by those things. He would have hated that. He liked to be served well."

[quest.sm_h2]
name = "Shut the gate"
do = "Shut the sea-gate and hold it through one tide"
said = "Shut it on the flood and hold it till the ebb. It has not been shut since 1089."
said_done = "Dry pans by midsummer. I had stopped saying those words."

[quest.sm_h3]
name = "A pot for a pot"
do = "Get the Ford's pot from the water-man"
said = "Dice? For a pot? You are the first to ask in forty years. Sit down."
said_done = "Take it. He knocks louder than the rest. I shall not miss him."

[quest.sm_h4]
name = "The Ford"
do = "Put down the Ford in the Sunken Court"
said = "Do it in the water, where he is. I will not ask you to be kind."
said_done = "Did he say anything? No. Tell me. I am his brother before I am zupan."

[quest.sm_t1]
name = "Come tomorrow for salt"
do = "Find out who sits on Solila's sleepers"
said = "Say to her: come tomorrow and I will give you salt. Then watch your door at dawn."
said_done = "Neda. I thought it would be. Leave her to me. Say nothing in the street."

[quest.sm_t2]
name = "Is the war over"
do = "Ring the ship's bell for the drowned captain"
said = "Is the war over? Nobody came to tell me. I would have come up."
said_done = "Then I am relieved. Say that somebody came. It was a long watch."

[quest.sm_t3]
name = "A sack of nails"
do = "Carry the smuggler's sack to the third bridge"
said = "Nails. For a bridge. Do not open it, it is packed just so."
said_done = "Whatever you did with it, I was never here. I never am."

[quest.sm_t4]
name = "The pots that went out"
do = "Relight the smoke pots along the Stake Road"
said = "A pot that has gone out means somebody did not come back to tend it. Five are out."
said_done = "All lit. And a pair of boots. I know whose. I will take them to his mother."

[quest.sm_t5]
name = "What bellows"
do = "Learn what the old salt-workers know about the bellowing"
said = "My father saw it. Ask the ferryman about the legs and the net-mender about the fire."
said_done = "Shallows, fire, rafts. That is all of it. Now we need a dark night and fools."

[quest.sm_t6]
name = "His meadow"
do = "Get the salt cart across the wet meadow"
said = "That meadow is his. We go round. You walk on the side he is on."
said_done = "He watched us the whole way. He always does. I like to know he is there."

[quest.sm_f1]
name = "Windows for doors"
do = "Find the door of the Sunken Court"
said = "No door. My grandfather looked, and his. Go and not find it yourself."
said_done = "A storey down, under the mud. Then who built the windows so high?"

[quest.sm_f2]
name = "Under the heap"
do = "Look at what the dog-heads were digging toward"
said = "They dug for forty years in one place. Dogs do not do that for bones."
said_done = "Another roof. Shut the hole. I have enough under my marsh."

[quest.sm_f3]
name = "The oldest pan"
do = "Cut a core from the oldest salt pan for the monk"
said = "We have worked this pan since we came. Count down. You will see who had it before."
said_done = "Ours, then theirs, then the mud. So it was here waiting when anybody came."
```

## 9. Materials

One is new: Pearl, the Tide's gem (BOSSES.md, INDEX.md 3). The Ford's and the Hydra's top
lists name it here, and the Sea Giant's and the Kraken's will on the Shore. The numbers are
opal's and the element is water's, as garnet's is fire's. Until the row is in `items.toml`
the two lists name opal.

```toml
[[material]]
id = "gem/pearl"
icon = "mat_pearl"
price = 300
edge = 30
ward = "water"
```

```toml
[material."gem/pearl"]
name = "Pearl"
line = "Worn, a chill leaves you sooner. On a weapon, your chill lasts longer."
```

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| Water that rises and falls | the Ford's hall; the Dukes' Islet; the Stake Road at high water; the Pot Hall | a state of a place with a clock or a hand: `water = { high_s, low_s }`, Slowed in it for all but a row that says otherwise, and things a hand pulls to drain it | the Ford is a big body in a dry room |
| A haul by several hands | Lobel's stone (SM-S4); the sea-gate's wheel (SM-H2) | a held `E` at a spot that needs a count of hands at once, and a hit on any of them sets it back | the stone stands when the heads are dead, and they do not die |
| A table paid without a death | the Marsh Hydra; and already Kamenjar and the Golem (SLICE-QUARRY-HILLS.md 5) | loot paid when an encounter ends, however it ends: a yield, a word, a stone raised | the best fights of the book pay nothing |
| Men who stand with you | the nine of the levy (PM-B17) | a post on the people's side: `side = "people"`; enemies see them, and a quest counts who is left | the tenth stands alone |
| Captives | Hogar's cages; a slaver's rope | bodies that cannot fight, that a lane can hurt, and that walk home when their keepers are down | nothing is at stake at the Mound |
| A hand unseen | the rope of Hogar's bell (SM-S3) | a thing on the map that only one who is unseen can use | the bell always rings |
| One that scatters | `midge_cloud` | a creature field: `scatters_on = [statuses]`, and it is gone for a while | a cloud that a blade kills |
| One that keeps off fire | the Bukavac; the reed-pots of SM-T5 | a mind that will not enter a lit volume: `shuns = "fire"` | it is fought where it stands, in deep water |
| Rafts | the Bukavac | ground with health, which a leap sinks | a boss on a beach |
| A stake | the dice in the Pot Hall (SM-H3) | a bargain with something put up on both sides, and a cheat that a watcher can catch | the pot is fought for, always |
| Breath | the door of the Sunken Court (SM-F1) | a count that runs while the head is under water | the Court is a dry cellar |
| A thing that ends a watch | the captain's bell (SM-T2) | a thing on the map whose use ends an encounter for good: `ends_on` | the captain is killed every tide |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A reading | SLICE-QUEENS-VALE.md 10 | Suska reads her forty dead to the judge (SM-S2); the pot broken on the dais |
| `rises` | SLICE-QUEENS-VALE.md 10 | `drowned`; the hydra's heads, double unless Burning |
| A choice kept | SLICE-QUEENS-VALE.md 10 | what the brother is told (SM-H4); the dice, the trade or the fight (SM-H3); who is told (SM-T1); where the sack goes (SM-T3) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the pot (SM-H3); the sack (SM-T3); fire for the smoke pots (SM-T4); the core (SM-F3) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the tides, which are a second clock; the mora; the captain at the turn of the tide; the far bridges after the judge rules |
| `call` | SLICE-QUEENS-VALE.md 10 | the conch at the sea-gate; Hogar's bone and his bell; the pack-lord's howl |
| A way that opens on a clear | SLICE-QUEENS-VALE.md 10 | the roof under the heap, after Hogar |
| Lamps | SLICE-QUEENS-VALE.md 10 | the Pot-keeper's pots; the smoke pots of the Stake Road; the reed-pots that herd the Bukavac |
| `raise` | SLICE-QUEENS-VALE.md 10 | the Pot-keeper's Drowned; the captain's crew |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | the pack, when its lord falls; the mora at cock-crow; the hydra, when the stone stands |
| One who does not strike first | SLICE-QUEENS-VALE.md 10 | the aurochs; the clay watchman; the lizard-folk, once the road is open by treaty |
| One that follows a light | SLICE-QUEENS-VALE.md 10 | the raid of PM-B17, which goes for whoever bleeds |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | the line (PM-B17); the gate through one tide (SM-H2); the sleeper until cock-crow (SM-T1) |
| A cart that is walked | SLICE-QUARRY-HILLS.md 10 | the salt carts (PM-B17, SM-T6); Suska, walked to Pomer (SM-S2) |
| A perch | SLICE-QUARRY-HILLS.md 10 | the Bukavac under deep water |
| Blows that do not count | SLICE-QUARRY-HILLS.md 10 | `midge_cloud`; the old head, which does not die |
| A spot a boss walks to | SLICE-QUARRY-HILLS.md 10 | the Ford's stair-well at low water |
| Ground that does something | SLICE-QUARRY-HILLS.md 10 | the deep mud off the road; the shallows |

Water that rises and falls is this land: the Ford, the stone and the road all turn on it,
and the Shore and the Ponor will want it again. A haul by several hands is a reading with a
count, and gives the land its stone.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A shapeless body | `midge_cloud`, `wisp`, `mora` | the body's own mannequin |
| A big body | `gilded`, `dog_king`, `hand_ford` | a built body, drawn to scale |
| A flyer that lands | `dragonfly`, `marsh_wyvern` | the body's own mannequin |
| A swimmer | `shark` | the body's own mannequin |
| A neck and a head | `marsh_hydra`, `hydra_old_head` | the body's own mannequin |
| Six legs | `bukavac`, `bukavac_hind` | the body's own mannequin |
| The four-legged rig | `aurochs` | the body's own mannequin |
| 11 looks on built rigs | `drowned`, `levy_man`, `psoglav`, `slaver`, `pack_lord`, `lizard_spear`, `lizard_skulker`, `fish_folk`, `clay_watchman`, `drowned_captain`, `vodenjak` | the built bodies named in the rows |
| 11 faces | the people | the six townspeople that are built |
| Props | smoke pots and reed-pots, a conch, a bell on a spear, reed cages, upturned pots, dice, a sceptre, three bronze plugs, a windlass and ropes, a ship's bell, rafts | none |
| The map | a village on the water, pans, a road on stakes with three bridges, a gate at the bar, wrecks, an islet with a heap, an islet that shows at low tide, a house under mud with a ladder down | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 289 strings, each under its key, against `assets/words/lint.toml` as it stands
  in the tree: banned terms, the shapes, the characters, the lower-case start with its
  allow-list, and each key's limit. No finding. No key here is in the table or on an
  earlier sheet, and no creature or ability name is taken.
- **Creature rows.** The loader's rules: only fields the row type has, one of the four
  bodies, two elements at most, health from 1 to 6,000, four skills at most, every ability
  known and in a slot it may sit in, every element an ability wants on the body, a model
  that exists, loot only of materials `items.toml` has.
- **Ability rows.** The loader's rules, now with the fields of a projectile, of a move and
  of what a projectile sets off.
- **Quests.** Every quest of the land is here. Every giver has a row, here or on an
  earlier sheet. Needs and openings are GRAPH.md's.
- **Bosses.** Every blow that BOSSES.md prints in bold has a line in section 5, and every
  key named there is a row or a rule.
- **People.** Every person PEOPLE.md lists for the land is here.
- **Not done.** `gm-tools words check` and the loader itself were not run: there is no
  compiler on this machine. Numbers are first guesses, not tuning.

## 13. What this sheet changed elsewhere

Nothing. The four content files and the graph stand as they were.

The tide is a clock the content uses and no chapter defines: how long a tide is, and whether
it is the world's or each character's, is the director's to say.
