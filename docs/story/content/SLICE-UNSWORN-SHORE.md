# The Unsworn Shore sheet (story content 12, v0)

Every row a builder would add to make the Unsworn Shore playable, in the engine's own formats, as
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
| Places | 19 words rows | a map of the shore, of which nothing is built |
| Creatures | 27 kinds at their posts: 1 built, 8 from earlier sheets, 18 new rows | the looks of section 11 |
| Bosses | 6 | the rules of section 10 |
| New abilities | 11 rows, 11 of which load today | the verbs of section 10 |
| People | 9 rows and their words | the quest table |
| Quests | 20 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 70 bodies at 25 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. The land has no stone: nobody swore
here. It is the one land where a sworn character is the stranger.

## 2. The walk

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

## 3. Places

Eighteen places of the shore and one hall in Pomer. Nothing of this land is in the words
table.

```toml
[place.unsworn_shore]
name = "Unsworn Shore"
the = "the Unsworn Shore"
line = "Cliffs, coves and sea caves. Nobody swore here, and nothing shields the sworn."

[place.vala]
name = "Vala"
the = "Vala"
line = "The corsair town, in a cleft no chart shows. It keeps one law, and keeps it."

[place.jagas_house]
name = "Jaga's House"
the = "Jaga's house"
line = "The house where guest-right is kept. Nobody draws here and nobody steals."

[place.vala_quay]
name = "Quay of Vala"
the = "the quay of Vala"
line = "Ships that owe nobody an oath. One has forty people in its hold."

[place.cleft_hall]
name = "Hall in the Cleft"
the = "the hall in the cleft"
line = "The hall of the prince of Vala. His father lies under its threshold stone."

[place.upper_town]
name = "Upper Town"
the = "the upper town"
line = "The old houses of Vala. After midnight somebody knocks. Do not open."

[place.wreckers_lights]
name = "Wreckers' Lights"
the = "the Wreckers' Lights"
line = "A cliff path with false lights. The light you walk toward is the wrecker's."

[place.siren_rocks]
name = "Siren Rocks"
the = "the Siren Rocks"
line = "Rocks off the shore. Whoever hears the song walks into the sea. One siren talks."

[place.wreck_hut]
name = "Hut of Wreck-timber"
the = "the hut of wreck-timber"
line = "The sea-witch's hut on the rocks. She sells wind in a knotted rope."

[place.white_house]
name = "White House"
the = "the white house"
line = "The Binder's house above the Brass Caves. He keeps spirits in brass."

[place.brass_caves]
name = "Brass Caves"
the = "the Brass Caves"
line = "A binder's treasury in the cliff. Genies keep the outer doors."

[place.treasury_door]
name = "Treasury Door"
the = "the treasury door"
line = "A naga keeps it. Three binders running have not paid her."

[place.counting_hall]
name = "Counting Hall"
the = "the counting hall"
line = "Brass plates underfoot. The lord of the ifrits holds every deed here."

[place.cliff_stair]
name = "Cliff Stair"
the = "the cliff stair"
line = "The stair from the caves to the cliff top. At the top there is nowhere left."

[place.giants_causeway]
name = "Giant's Causeway"
the = "the Giant's Causeway"
line = "A reef of great stones running out to sea. The corsairs' breakwater."

[place.causeways_end]
name = "Causeway's End"
the = "the Causeway's end"
line = "The last stone, and deep water after it. A back has a head. This one has none."

[place.the_channel]
name = "The Channel"
the = "the channel"
line = "The water between the Causeway and the Stack. A serpent as long as the reef."

[place.the_stack]
name = "The Stack"
the = "the Stack"
line = "A rock in the sea with a watch-fire on it. A tenth of every cargo is left here."

[place.kacic_hall]
name = "Kacici Hall"
the = "the hall of the Kacici"
line = "The hall by the harbour stair in Pomer. The sea watch sits here, with no ships."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| Vala, for whoever breaks its peace | `peace` | `corsair` × 6 | guest-right broken | in Vala they fight nobody else |
| the upper town, the door of the hall | `old_prince` | `vampire` × 1 | the night after his grave is staked | US-T9 |
| the road under Vala's cliff | `donkeys` | `orko` × 3 | dusk | US-T6: ridden, not fought |
| the cliff path, the first light | `lights` | `wrecker` × 1, `corsair` × 2 | night | US-T1 |
| the same, the second light | `lights#2` | `wrecker` × 1, `corsair` × 2 | night | US-T1 |
| the same, the third light | `lights#3` | `wrecker` × 2, `corsair` × 2 | night | US-T1 |
| the Siren Rocks, out of reach | `song` | `siren` × 3 | any | US-T3: one of them talks, and is a person |
| the hut of wreck-timber | `cheated` | `sea_witch` × 1 | if she is cheated | US-T5: until then she is Vrana |
| the channel at the Siren Rocks | `rocks_channel` | `shark` × 2 | any | no quest |
| the outer doors of the Brass Caves | `outer_doors` | `genie` × 2 | any | US-H3: each has a vessel in the room |
| the inner halls | `inner_halls` | `ifrit` × 2 | any | US-H3 |
| the same, further in | `inner_halls#2` | `ifrit` × 2 | any | US-H4 |
| the treasury door | `naga` | `naga` × 1 | unless she has her wages in writing | US-H3 |
| the counting hall | `rangaros` | `rangaros` × 1, `ifrit` × 2 | unless the hearing is won | US-H4 |
| the counting hall, at its counting | `counting` | `cutthroat` × 3, `lookout` × 2, `paymaster` × 1 | by day | PM-B31: passed unseen |
| the caves, then the cliff stair | `purse` | `hand_purse` × 1 | once the deed is void, or its holder beaten | US-H5 |
| the Giant's Causeway, waist-deep | `reef_keeper` | `sea_giant` × 1 | unless his toll is paid | US-F1: then he is the Reef-keeper |
| the hollow stones of the Causeway | `hollows` | `bone_louse` × 5 | any | US-F2 |
| the Causeway, under whoever stands still | `tunnels` | `bone_borer` × 1 | any | US-F1 |
| the Causeway, in the wind | `reef_wind` | `wind_elemental` × 2 | any | no quest |
| the low gaps of the Causeway | `gaps` | `shark` × 1 | when a wave washes over | the Sea Giant's Wave |
| the channel | `serpent` | `sea_serpent` × 1, `sea_serpent_coil` × 1 | any | PM-B21, US-F1: it comes to look |
| the deep water off the Causeway's end | `kraken` | `kraken` × 4, `kraken_hold` × 4 | when the fourth ship sails | US-T8 |
| the sea caves under the Stack | `sea_caves` | `drake_air` × 3 | any | no quest |
| the top of the Stack | `vihor` | `vihor` × 1, `vihor_claw` × 2, `vihor_tail` × 1 | when the watch-fire is out | Vihor: US-T7 is done while he is away |

By kind: `corsair` 12, `ifrit` 6, `bone_louse` 5, `wrecker` 4, `kraken` 4, `kraken_hold` 4,
`orko` 3, `siren` 3, `shark` 3, `cutthroat` 3, `drake_air` 3, `genie` 2, `lookout` 2,
`wind_elemental` 2, `vihor_claw` 2, `vampire` 1, `sea_witch` 1, `naga` 1, `rangaros` 1,
`paymaster` 1, `hand_purse` 1, `sea_giant` 1, `bone_borer` 1, `sea_serpent` 1,
`sea_serpent_coil` 1, `vihor` 1, `vihor_tail` 1.

`vampire`, `bone_louse`, `lookout` and the built `cutthroat` are SLICE-QUEENS-VALE.md's;
`bone_borer` and `paymaster` are SLICE-QUARRY-HILLS.md's; `shark` is SLICE-SALTMARSH.md's;
`orko` is SLICE-MIRINE.md's; `wind_elemental` is SLICE-PERUNS-BROW.md's. In Vala
nothing is posted against a guest. The slavers on the quay are not fought there: to draw
steel in Vala ends guest-right for good (section 10).

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `cutthroat` | built: `assets/content/creatures.toml` |
| `vampire` | SLICE-QUEENS-VALE.md 4 |
| `orko` | SLICE-MIRINE.md 4 |
| `shark` | SLICE-SALTMARSH.md 4 |
| `lookout` | SLICE-QUEENS-VALE.md 4 |
| `paymaster` | SLICE-QUARRY-HILLS.md 4 |
| `bone_louse` | SLICE-QUEENS-VALE.md 4 |
| `bone_borer` | SLICE-QUARRY-HILLS.md 4 |
| `wind_elemental` | SLICE-PERUNS-BROW.md 4 |

18 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `genie`: BESTIARY.md names no weapon blow: `air_blow` is the nearest.

Rangaros is a row of his own under BESTIARY.md's `ifrit`, which names him the lord of his
kind. The Kraken is eight bodies in two rows: four of `kraken`, the arms that reach, and four
of `kraken_hold`, the arms that hold the ship. No arm carries the table, since any of the
eight may be the last. The sea serpent is two bodies of 900 in two rows. Vihor is every great
dragon's four bodies in three rows. `drake_air` is the Shore's drake. The old prince of
Vala is a `vampire`, and has no row of his own.

```toml
[[creature]]
key = "corsair"
name = "Corsair"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water", "air"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 140
might = 1.0
primary = "sword"
secondary = "throwing_knife"
actives = ["kick", "dash"]
sight = 500
leash = 800
respawn_s = 600
# yields = { at = 0.3 }                # SLICE-QUEENS-VALE.md 10

[[creature]]
key = "wrecker"
name = "Wrecker"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["fire"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 120
might = 1.0
primary = "backstab"
secondary = "firebolt"
actives = ["snare"]
sight = 700
leash = 500
respawn_s = 600
# lamp = true                          # put out his lantern and he is blind (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "siren"
name = "Siren"
frame = "caster"              # no model: a woman's upper body on a seal's, a new rig (section 11)
aspects = ["water", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 18, spr = 14 }
health = 150
might = 1.0
primary = "ice_shard"
secondary = "water_blow"
actives = ["siren_song", "screech"]
sight = 800
leash = 600
respawn_s = 600
# perch = { takes = 0 }                # out of reach on her rock (SLICE-QUARRY-HILLS.md 10)
# a shout ends her song on those who hear it (section 10)

[[creature]]
key = "sea_witch"
name = "Sea-witch"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
frame = "caster"
aspects = ["water", "electric"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 380
might = 1.3
primary = "water_blow"
secondary = "chill_wave"
actives = ["static", "thunderbolt", "murk", "three_knots"]
sight = 800
leash = 600
respawn_s = 600
# she is Vrana, a person of section 7, until somebody cheats her
# the three knots are `three_knots`: a stagger before the third stops the storm

[[creature]]
key = "genie"
name = "Genie"
frame = "caster"              # no model: shapeless below the waist, a new rig (section 11)
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 16 }
health = 1300
might = 2.0
primary = "air_blow"
secondary = "gust"
actives = ["whirlwind", "blink", "illusion_slash"]
sight = 800
leash = 600
respawn_s = 600
# vessel = { health = 200 }            # it is bound to a vessel in the room: reach that (SLICE-PERUNS-BROW.md 10)

[[creature]]
key = "ifrit"
name = "Ifrit"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1800
might = 2.0
primary = "fire_blow"
secondary = "flame_burst"
actives = ["fireball", "charge"]
sight = 500
leash = 700
respawn_s = 600
# coat = { takes = 0.3, out_on = "water", for_s = 6 }    # water puts out the flame it wears (section 10)

[[creature]]
key = "naga"
name = "Naga"
frame = "striker"              # no model: a serpent with a woman's upper body, a new rig (section 11)
aspects = ["water", "ground"]
attributes = { str = 17, agi = 17, con = 10, int = 6, spr = 6 }
health = 3400
might = 2.2
stagger_threshold = 400
primary = "sword"
secondary = "dagger"
actives = ["twin_blades", "tail_sweep", "hood"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# turn = "slow"                        # make her turn, and strike the side she turned from (section 10)
# stands_down = "three binders' wages, in writing"    # US-H3: she counts it twice, and leaves (SLICE-MIRINE.md 10)
[creature.loot]
components = 4
standard = ["core/bronze", "frame/ash", "catalyst/rime", "gem/quartz"]
top = ["core/steel", "frame/whalebone", "catalyst/rime", "gem/garnet"]
coin = 3

[[creature]]
key = "rangaros"
name = "Rangaros"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3600
might = 2.2
stagger_threshold = 400
primary = "fire_blow"
secondary = "flame_burst"
actives = ["fireball", "charge", "brand", "furnace"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# rules = ["not from behind", "not standing still", "not twice running"]    # one to each third of the fight (section 10)
# coat = { takes = 0.3, out_on = "water", for_s = 6 }    # as every ifrit
# stands_down = "the hearing"          # US-H4: he tears the deed himself (SLICE-MIRINE.md 10)
# BESTIARY.md has him under `ifrit`, as the lord of his kind and of rank VI: the health is that rank's
[creature.loot]
components = 4
standard = ["core/bronze", "frame/ash", "catalyst/ember", "gem/garnet"]
top = ["core/steel", "frame/ironwood", "catalyst/ember", "gem/opal"]
coin = 3

[[creature]]
key = "hand_purse"
name = "The Purse"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["fire"]
attributes = { str = 8, agi = 20, con = 7, int = 13, spr = 6 }
health = 2600
might = 2.2
stagger_threshold = 400
primary = "dagger"
secondary = "backstab"
actives = ["slip", "murk", "hot_coin", "golden_hand"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# takes = { all = 0, while = "rangaros" }    # owned, nothing can hurt him (SLICE-QUARRY-HILLS.md 10)
# runs = { along = "cliff_stair", stands_at = "the top" }    # a chase: he does not stand until there is nowhere left (section 10)
# the Gold Dust is `murk`, and the Knife is `slip` and then `backstab` on the last in line
[creature.loot]
components = 4
standard = ["core/iron", "frame/oak", "catalyst/ember", "gem/quartz"]
top = ["core/steel", "frame/yew", "catalyst/zephyr", "gem/garnet"]
coin = 3

[[creature]]
key = "sea_giant"
name = "Sea Giant"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["water", "ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3800
might = 2.2
stagger_threshold = 400
primary = "water_blow"
secondary = "slam"
actives = ["stomp", "chill_wave", "anchor"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# perch = { takes = 0.3 }              # waist-deep he is hard to hurt; on the reef he is slow, and flesh (SLICE-QUARRY-HILLS.md 10)
# goes_to = "a stone that was moved"   # he climbs up to put it right (SLICE-QUARRY-HILLS.md 10)
# stands_down = "his toll"             # US-F1: three stones set, and he is the Reef-keeper
[creature.loot]
components = 4
standard = ["core/iron", "frame/oak", "catalyst/rime", "gem/quartz"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/rime", "gem/opal"]   # core/giantbone once its row is in; gem/pearl once its row is in
coin = 3

[[creature]]
key = "sea_serpent"
name = "Sea Serpent"
frame = "colossus"              # no model: a neck out of the water, a new rig (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 900
might = 2.0
primary = "bite"
secondary = "water_blow"
actives = ["grasp"]
sight = 500
leash = 700
respawn_s = 600
# weak_spot = { after = "bite", for_ms = 3000 }    # the neck lies across the reef: cut then (SLICE-QUARRY-HILLS.md 10)

[[creature]]
key = "sea_serpent_coil"
name = "Serpent's Coil"
frame = "colossus"              # no model: a coil in the channel, a new rig (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 900
might = 2.0
primary = "water_blow"
secondary = "slam"
actives = ["tail_sweep"]
sight = 500
leash = 700
respawn_s = 600

[[creature]]
key = "kraken"
name = "Kraken's Arm"
frame = "colossus"              # no model: an arm out of deep water, a new rig (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3000
might = 2.5
stagger_threshold = 600
primary = "water_blow"
secondary = "slam"
actives = ["grasp", "murk"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# one of the four that reach: the Seize is `grasp` and the Ink is `murk`
# the table is the fight's, paid once when the eighth arm is cut (section 10):
# loot = { components = 4, standard = ["core/iron", "frame/oak", "catalyst/rime", "gem/garnet"],
#          top = ["core/steel", "frame/whalebone", "catalyst/rime", "gem/pearl"], coin = 5 }

[[creature]]
key = "kraken_hold"
name = "Holding Arm"
frame = "colossus"              # no model: an arm round a keel, a new rig (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3000
might = 2.5
stagger_threshold = 600
primary = "water_blow"
secondary = "slam"
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# holds = "the ship"                   # each one alive sinks the deck a stage (SLICE-SALTMARSH.md 10)

[[creature]]
key = "drake_air"
name = "Wind Drake"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["air"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 150
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["gust", "tail_sweep"]
sight = 500
leash = 800
respawn_s = 600
# BESTIARY.md: the land's element. Here it is the wind's, as Vihor is, and its cone is `gust`

[[creature]]
key = "vihor"
name = "Vihor"
frame = "colossus"              # no model: a dragon, the rig of SLICE-MIRINE.md 11
aspects = ["air"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "air_blow"
actives = ["gust", "breath_air", "swoop", "downdraft"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# yields = { at = 0.25 }               # a dragon is beaten, not killed
# the Lift is `swoop`, and what it takes up with it is a rule (section 10)
# BOSSES.md gives a great dragon's top list only: the standard list here is a step below it
[creature.loot]
components = 4
standard = ["core/steel", "frame/ironwood", "catalyst/zephyr", "gem/garnet"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/zephyr", "gem/opal"]
coin = 5

[[creature]]
key = "vihor_claw"
name = "Vihor's Claw"
frame = "colossus"              # no model: a dragon's foreleg
aspects = ["air"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "claw"
secondary = "air_blow"
actives = ["gust"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "vihor_tail"
name = "Vihor's Tail"
frame = "colossus"              # no model: a dragon's tail
aspects = ["air"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "air_blow"
secondary = "gust"
actives = ["tail_sweep"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Five are written here, since the row has no entry there
or is one body of several: `rangaros`, `sea_serpent_coil`, `kraken_hold`, `vihor_claw`,
`vihor_tail`.

```toml
[creature.corsair]
name = "Corsair"
a = "a corsair"
line = "A sea-robber of your own tongue who swore to nobody."
tip = "He kicks sand, then stabs. Guard after the kick."

[creature.wrecker]
name = "Wrecker"
a = "a wrecker"
line = "Shows a false light on the cliff and waits where the ship comes in."
tip = "Put out his lantern. He is blind without it."

[creature.siren]
name = "Siren"
a = "a siren"
line = "She sings from a rock. Whoever hears her walks into the sea."
tip = "A shout drowns the song. Roar or bellow, and your friends stop walking."

[creature.sea_witch]
name = "Sea-witch"
a = "the sea-witch"
line = "Sells wind in a knotted rope. The third knot is a storm."
tip = "She unties three knots. Break her hold before the third comes loose."

[creature.genie]
name = "Genie"
a = "a genie"
line = "A spirit of the air bound to a vessel. It fights because it was told to."
tip = "It is bound to a vessel in the room. Reach the vessel, not the genie."

[creature.ifrit]
name = "Ifrit"
a = "an ifrit"
line = "A spirit of smokeless fire. It keeps the letter of every bargain."
tip = "Water puts out the flame it wears. Hit it while the coat is out."

[creature.naga]
name = "Naga"
a = "the Naga"
line = "A serpent-woman from farther east than the binders. She guards what is not hers."
tip = "She strikes twice for each blow of yours. Make her turn: the coil is slow."

[creature.rangaros]
name = "Rangaros"
a = "Rangaros"
line = "The lord of the ifrits. He keeps the letter of every bargain, and expects it kept."
tip = "He names a rule on a brass plate and keeps it. Read the plate. Keep the rule."

[creature.hand_purse]
name = "The Purse"
a = "the Purse"
line = "Pribigoj of the ships. He counted the gold, and kept some."
tip = "He is owned. Strike him and his owner answers. Deal with the owner first."

[creature.sea_giant]
name = "Sea Giant"
a = "the Sea Giant"
line = "A div of the sea, five metres of him. He says the reef is his grandfather."
tip = "He fights from the water. Make him climb the reef, where he is slow."

[creature.sea_serpent]
name = "Sea Serpent"
a = "a sea serpent"
line = "A serpent as long as the reef. It lays its neck across the rocks to take you."
tip = "Stand on the high stones. When its neck lies across the reef, cut."

[creature.sea_serpent_coil]
name = "Serpent's Coil"
a = "a sea serpent's coil"
line = "The coil of a sea serpent, in the low water beside the reef."
tip = "It sweeps the low stones. Stand on the high ones."

[creature.kraken]
name = "Kraken's Arm"
a = "an arm of the Kraken"
line = "Arms out of deep water, each thicker than a mast. The rest stays down."
tip = "You fight the arms. Each one cut is one less holding the ship."

[creature.kraken_hold]
name = "Holding Arm"
a = "an arm that holds the ship"
line = "An arm of the Kraken round the ship's keel. It does nothing but pull."
tip = "Cut the four that hold first. Each one cut is one less pulling."

[creature.drake_air]
name = "Wind Drake"
a = "a wind drake"
line = "A young dragon, wingless yet. Breath in front, tail behind."
tip = "Stand at its side. The front burns and the back knocks you down."

[creature.vihor]
name = "Vihor"
a = "Vihor"
line = "The wind dragon of the Stack. When the watch-fire is out, he is home."
tip = "He takes one of you up with him. Hold on to something that is fixed."

[creature.vihor_claw]
name = "Vihor's Claw"
a = "a claw of Vihor"
line = "A foreleg of the wind dragon, on the bare top of the Stack."
tip = "When the foot lifts, step back. Mind the edge behind you."

[creature.vihor_tail]
name = "Vihor's Tail"
a = "the tail of Vihor"
line = "The tail of the wind dragon. It sweeps toward the edge."
tip = "When the tail coils, do not stand between it and the edge."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 The Naga

Rank VI, for several: one body at the treasury door. She is not fought by one who brings her
the Binder's written word (US-H3).

| Blow | Built as | Waits for |
|---|---|---|
| Twin Blades | `twin_blades` (section 6) | the answer: she should strike twice for each blow of yours |
| Coil | `tail_sweep` (SLICE-QUARRY-HILLS.md 6) | the hold on whoever does not jump it, and the jump |
| Hood | `hood` (section 6) | facing |

The coil is slow: a slow turn (section 10).

### 5.2 Rangaros

Rank VI, for several, a hearing or a fight: `rangaros` and two `ifrit`, on brass plates.

| Blow | Built as | Waits for |
|---|---|---|
| Brand | `brand` (section 6) | the next fire going to the mark |
| Furnace | `furnace` (section 6) | the plates of the hall, reddening from one end |

His three rules are not blows: nobody strikes him from behind, nobody stands still, nobody
strikes twice. Each is named on a plate at the start of a third and kept: a rule named and
kept (section 10). The hearing is a word to an enemy (SLICE-MIRINE.md 10) with two things
carried, the law and the proof, before a judge who is a person.

### 5.3 The Purse

Rank VI, for several, one of the Five Hands: a chase from the caves up the cliff stair, and a
stand at the top.

| Blow | Built as | Waits for |
|---|---|---|
| Gold Dust | `murk` (SLICE-QUEENS-VALE.md 6) | the blinding, which is the client's |
| Knife | `slip`, then `backstab` | a mind that comes for the last in line |
| Coin | `hot_coin` (section 6) | nothing |
| His own hand | `golden_hand` (section 6) | a blow turned back (section 10): parried, it cuts him |

While Rangaros holds his deed nothing hurts him. The chase is one that runs (section 10).

### 5.4 The Sea Giant

Rank VI, for several, a fight or a toll: one body, waist-deep, falling back from stone to
stone.

| Blow | Built as | Waits for |
|---|---|---|
| Anchor | `anchor` (section 6) | the marked line of the chain |
| Wave | nothing: the post `gaps` | water that rises and falls (SLICE-SALTMARSH.md 10): the low gaps wash over |

Move a stone he has set and he climbs up to put it right: a spot a boss walks to
(SLICE-QUARRY-HILLS.md 10). On the reef he is slow and can be hurt.

### 5.5 The Kraken

Rank VII, for many, an apex: eight arms of 3,000, four that reach and four that hold the ship.

| Blow | Built as | Waits for |
|---|---|---|
| Seize | `grasp` (SLICE-QUEENS-VALE.md 6): held where they stand | a body carried off (section 10): up, and then down |
| Slam | `slam`, which is built | the lane along the deck |
| Ink | `murk` (SLICE-QUEENS-VALE.md 6) | the black water, which is the client's |

The ship is a raft (SLICE-SALTMARSH.md 10) that sinks a stage for each arm still holding. The
siphon is `sea_fire` (SLICE-MIRINE.md 6) in a party's hands: an engine worked by hand (section
10). It burns on the water, and it burns the ship.

### 5.6 Vihor

Rank VII, for many, a great dragon: head, two claws and tail, on a top with no walls.

| Blow | Built as | Waits for |
|---|---|---|
| Lift | `swoop` (SLICE-QUARRY-HILLS.md 6) | a body carried off, and a hold (section 10): the iron rings |
| Downdraft | `downdraft` (section 6) | a cairn on the map |

The rest is every great dragon's: `breath_air`, `claw`, `tail_sweep` and `gust`. His breath
pushes toward the edge, and the edge is the map's.

## 6. New abilities

11 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `siren_song` | yes | the walk to the singer: today hearers are only Slowed. It wants a verb, `lure` |
| `three_knots` | yes | nothing |
| `twin_blades` | yes | the answer to your blow: today the two cuts come on their own time |
| `hood` | yes | facing: today it weakens whoever stands before her, looking or not |
| `brand` | yes | the fire that follows the mark: today the marked one is only Exposed |
| `furnace` | yes | the plates: today four patches, one after another, each where his eye is |
| `hot_coin` | yes | nothing |
| `golden_hand` | yes | the parry that turns it on him (section 10) |
| `anchor` | yes | the line the chain comes back along: today a sweep before him |
| `breath_air` | yes | the cone drawn on the ground first, which is the client's |
| `downdraft` | yes | nothing: the lee of the cairn is out of his sight |

From earlier sheets, used here: `snare` (SLICE-SALTMARSH.md 6), `screech` (SLICE-MIRINE.md 6),
`thunderbolt` (SLICE-QUARRY-HILLS.md 6), `murk` (SLICE-QUEENS-VALE.md 6), `tail_sweep`
(SLICE-QUARRY-HILLS.md 6), `bite` (SLICE-QUEENS-VALE.md 6), `grasp` (SLICE-QUEENS-VALE.md 6),
`claw` (SLICE-QUEENS-VALE.md 6), `swoop` (SLICE-QUARRY-HILLS.md 6).

`breath_air` is Vihor's row of `dragon_breath`: it pushes toward the edge. `siren_song` waits
for a verb, `lure`, as SLICE-QUARRY-HILLS.md's rows wait for theirs.

```toml
# A song that lasts. Today every hearer is Slowed while it runs; the walk to the singer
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
effects = [ { status = "slow", duration_ms = 1500, magnitude = 0.6, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = false
exclude_actor = true
# lure = { speed = 120 }            # a new verb: hearers walk to the singer

# Three knots untied in turn: a breeze, a wind, a storm. A stagger stops it.
[[ability]]
key = "three_knots"
name = "Three Knots"
slot = "active"
aspect = "electric"
creature = true
cooldown_ms = 26000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1000
[ability.step.area_effect]
shape = { cylinder = { radius = 300, height = 192 } }
origin = "self_feet"
damage = { amount = 2, type = "blunt", knockback = 200, stagger = 10 }
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
[[ability.step]]
at_ms = 3000
[ability.step.area_effect]
shape = { cylinder = { radius = 360, height = 192 } }
origin = "self_feet"
damage = { amount = 6, type = "blunt", knockback = 450, stagger = 40 }
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
[[ability.step]]
at_ms = 5500
[ability.step.area_effect]
shape = { cylinder = { radius = 420, height = 192 } }
origin = "self_feet"
damage = { amount = 28, type = "electric", knockback = 0, stagger = 80 }
effects = [ { status = "shock", duration_ms = 4000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# Both arms cross, and two cuts come one after the other.
[[ability]]
key = "twin_blades"
name = "Twin Blades"
slot = "active"
creature = true
cooldown_ms = 6000
move_scale = 0.3
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 110, arc = 100, half_height = 40, windup_ms = 500, active_ms = 80, recovery_ms = 100, damage = { amount = 12, type = "slash", knockback = 60, stagger = 30 }, max_targets = 2, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30 }
[[ability.step]]
at_ms = 750
melee_arc = { reach = 110, arc = 100, half_height = 40, windup_ms = 200, active_ms = 80, recovery_ms = 100, damage = { amount = 12, type = "slash", knockback = 60, stagger = 30 }, max_targets = 2, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30 }

# The hood spreads: whoever stands before her is Weakened.
[[ability]]
key = "hood"
name = "Hood"
slot = "active"
creature = true
cooldown_ms = 16000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 900
[ability.step.area_effect]
shape = { cone = { length = 300, half_angle = 45 } }
origin = "self_feet"
effects = [ { status = "weaken", duration_ms = 6000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# He points: a small ring on one of you, who is Exposed for a while.
[[ability]]
key = "brand"
name = "Brand"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 12000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 60, height = 192 } }
origin = { aim = 800 }
delay_ms = 600
damage = { amount = 2, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "expose", duration_ms = 10000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# The plates redden: four patches of heat, one after another.
[[ability]]
key = "furnace"
name = "Furnace"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 24000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 800
[ability.step.area_effect]
shape = { cylinder = { radius = 140, height = 192 } }
origin = { aim = 900 }
delay_ms = 700
damage = { amount = 16, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 4000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
[[ability.step]]
at_ms = 1900
[ability.step.area_effect]
shape = { cylinder = { radius = 140, height = 192 } }
origin = { aim = 900 }
delay_ms = 700
damage = { amount = 16, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 4000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
[[ability.step]]
at_ms = 3000
[ability.step.area_effect]
shape = { cylinder = { radius = 140, height = 192 } }
origin = { aim = 900 }
delay_ms = 700
damage = { amount = 16, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 4000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
[[ability.step]]
at_ms = 4100
[ability.step.area_effect]
shape = { cylinder = { radius = 140, height = 192 } }
origin = { aim = 900 }
delay_ms = 700
damage = { amount = 16, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 4000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# Gold thrown on the stair: a patch that burns whoever steps on it.
[[ability]]
key = "hot_coin"
name = "Hot Coin"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 90, height = 192 } }
origin = { aim = 300 }
delay_ms = 300
duration_ms = 8000
interval_ms = 1000
damage = { amount = 5, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 3000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# The golden hand, freed for one great blow. It can be parried.
[[ability]]
key = "golden_hand"
name = "Golden Hand"
slot = "active"
creature = true
cooldown_ms = 20000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 130, arc = 70, half_height = 40, windup_ms = 1100, active_ms = 80, recovery_ms = 900, damage = { amount = 40, type = "blunt", knockback = 300, stagger = 90 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 80 }

# The anchor comes down on a ring; then the chain sweeps back.
[[ability]]
key = "anchor"
name = "Anchor"
slot = "active"
creature = true
cooldown_ms = 14000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1000
[ability.step.area_effect]
shape = { cylinder = { radius = 130, height = 192 } }
origin = { aim = 700 }
delay_ms = 900
damage = { amount = 26, type = "blunt", knockback = 200, stagger = 80 }
effects = [ { status = "knockdown", duration_ms = 1200, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
[[ability.step]]
at_ms = 2600
melee_arc = { reach = 160, arc = 140, half_height = 40, windup_ms = 500, active_ms = 80, recovery_ms = 500, damage = { amount = 14, type = "blunt", knockback = 250, stagger = 50 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 30 }

# `dragon_breath` for a dragon of air. A row has one element, so the six dragons have six rows.
[[ability]]
key = "breath_air"
name = "Gale Breath"
slot = "active"
aspect = "air"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 14, type = "air", knockback = 200, stagger = 40 }
effects = [ { status = "launched", duration_ms = 800, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true

# The wind comes straight down on the whole top. What he cannot see, it does not reach.
[[ability]]
key = "downdraft"
name = "Downdraft"
slot = "active"
aspect = "air"
creature = true
cooldown_ms = 22000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1800
[ability.step.area_effect]
shape = { cylinder = { radius = 480, height = 256 } }
origin = "self_feet"
damage = { amount = 10, type = "air", knockback = 800, stagger = 70 }
effects = [ { status = "knockdown", duration_ms = 1500, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true
```

### 6.1 Their words

```toml
[ability.siren_song]
name = "Siren Song"
line = "Who hears it walks to the singer. Silence her, or stagger her."

[ability.three_knots]
name = "Three Knots"
line = "She unties three knots: a breeze, a wind, a storm. Stagger her before the third."

[ability.twin_blades]
name = "Twin Blades"
line = "Both arms cross, and she strikes twice. Guard twice."

[ability.hood]
name = "Hood"
line = "The hood spreads. Whoever faces it is weakened. Look away."

[ability.brand]
name = "Brand"
line = "He points, and one of you is marked. The next fire goes to the mark. Stand apart."

[ability.furnace]
name = "Furnace"
line = "The brass plates redden from one end of the hall. Walk ahead of the heat."

[ability.hot_coin]
name = "Hot Coin"
line = "Gold on the stair, hot from the hall. Do not step on it."

[ability.golden_hand]
name = "Golden Hand"
line = "He frees the golden hand for one great blow. Parry it, and it cuts him."

[ability.anchor]
name = "Anchor"
line = "The anchor goes up, and a ring is marked where it lands. Then the chain sweeps back."

[ability.breath_air]
name = "Gale Breath"
line = "A cone of wind, marked first. It throws whoever is in it off their feet."

[ability.downdraft]
name = "Downdraft"
line = "The gulls scatter, and the wind comes straight down. Lie in the lee of the cairn."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Vojmir | `vojmir` | Kacici Hall | 2. Pomer: the twelve kindreds |
| Ljutovid | `ljutovid` | Hall in the Cleft | 11. The Unsworn Shore |
| Miloslav | `miloslav` | Quay of Vala | 11. The Unsworn Shore |
| Jusuf | `jusuf` | White House | 11. The Unsworn Shore |
| Jaga | `jaga` | Jaga's House | 11. The Unsworn Shore |
| Desa | `desa` | Giant's Causeway | 11. The Unsworn Shore |
| Siren of the Rock | `third_siren` | Siren Rocks | 11. The Unsworn Shore |
| Vrana | `vrana` | Hut of Wreck-timber | 11. The Unsworn Shore |
| The Reef-keeper | `reef_keeper` | Giant's Causeway | 11. The Unsworn Shore |

Vojmir is PEOPLE.md 2's and stands in Pomer. `sea_giant` is the Reef-keeper if it comes to a
fight, and `sea_witch` is Vrana if she is cheated: each is a person first. The naga and
Rangaros are spoken to as enemies are (SLICE-MIRINE.md 10), and have no person's row.

```toml
[[creature]]
key = "vojmir"
name = "Vojmir"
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
role = "vojmir"

[[creature]]
key = "ljutovid"
name = "Ljutovid"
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
role = "ljutovid"

[[creature]]
key = "miloslav"
name = "Miloslav"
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
role = "miloslav"

[[creature]]
key = "jusuf"
name = "Jusuf"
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
role = "jusuf"

[[creature]]
key = "jaga"
name = "Jaga"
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
role = "jaga"

[[creature]]
key = "desa"
name = "Desa"
model = "smith"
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
role = "desa"

[[creature]]
key = "third_siren"
name = "Siren of the Rock"
holds = ""
frame = "striker"              # no model: a woman's upper body on a seal's (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "third_siren"

[[creature]]
key = "vrana"
name = "Vrana"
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
role = "vrana"

[[creature]]
key = "reef_keeper"
name = "The Reef-keeper"
scale = 2.8
holds = ""
frame = "striker"              # no model: short kin of the Giants: the big body of section 11 (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "reef_keeper"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md.

```toml
[person.vojmir]
name = "Vojmir"
a = "Vojmir"
line = "Head of the Kacici. He has the title of the sea watch, and no ships."
hello = "My cousins in Vala have ships. I have a title."
prompt = "Talk to Vojmir"

[person.ljutovid]
name = "Ljutovid"
a = "Ljutovid"
line = "The corsair prince of Vala. He owes nobody an oath, and reminds the sworn of it."
hello = "I owe nobody an oath. I will do it anyway. See how that sits with you."
prompt = "Talk to Ljutovid"

[person.miloslav]
name = "Miloslav"
a = "Miloslav"
line = "A Kacic of Vala, on the quay. Cousin to the head of the Kacici in Pomer."
hello = "Three ships sail under an old duke's name. They are mine. Do not tell my cousin."
prompt = "Talk to Miloslav"

[person.jusuf]
name = "Jusuf"
a = "Jusuf"
line = "The Binder: a learned man of the Saracen sea, who keeps spirits in brass."
hello = "I bind what God made of fire and of wind. I will answer for it. Not to you."
prompt = "Talk to Jusuf"

[person.jaga]
name = "Jaga"
a = "Jaga"
line = "The tavern-wife of Vala. She keeps guest-right, and knows every ship by its oars."
hello = "In my house nobody draws. Outside the door, I saw nothing."
prompt = "Talk to Jaga"

[person.desa]
name = "Desa"
a = "Desa"
line = "A diver at the Causeway. She dives for pearls, and for bone."
hello = "The reef is a back. Under each stone is a hollow where the marrow was. I dive for that."
prompt = "Talk to Desa"

[person.third_siren]
name = "Siren of the Rock"
a = "the Siren of the Third Rock"
line = "The siren of the third rock. She is the one who talks."
hello = "I know every song a sailor knows. Bring me one I do not, and you may pass."
prompt = "Talk to the Siren of the Third Rock"

[person.vrana]
name = "Vrana"
a = "Vrana"
line = "The sea-witch, in a hut of wreck-timber. She sells wind in a knotted rope."
hello = "One knot, a breeze. Two, a wind. Three, you should have bought two."
prompt = "Talk to Vrana"

[person.reef_keeper]
name = "The Reef-keeper"
a = "the Reef-keeper"
line = "A div of the sea, five metres of him, setting stones. He says the reef is kin."
hello = "Three stones are out since the storm. Set them, and you may walk on my grandfather."
prompt = "Talk to the Reef-keeper"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 20 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B21 Brute: the other end | `reef_keeper` | PM-B6 (Quarry Hills) | PM-B22 (Gvozd) |
| PM-B16 Thief: guest-right | `jaga` | PM-B15 (Pomer) | PM-B31, US-T1 |
| PM-B31 Thief: half a stick | `miloslav` | PM-B16 | PM-B32 (Gvozd) |
| US-H1 A Kacic counted that gold | `vojmir` | PM-C5 (Pomer), QV-H4 (Monastery Valley), SM-H4 (The Saltmarsh), MI-H5 (Mirine); the chamberlain has named Pribigoj | US-H2 |
| US-H2 He counted his change twice | `jaga` | US-H1 | US-H3 |
| US-H3 Three binders' wages | `jusuf` | US-H2 | US-H4 |
| US-H4 The hearing | `jusuf` | US-H3, MI-H5 (Mirine) or PM-L4 (Pomer) | US-H5 |
| US-H5 The Purse | `vojmir` | US-H4 | PM-C5 (Pomer) |
| US-T1 The Wreckers' Lights | `ljutovid` | nothing | US-T2, US-T8 |
| US-T2 Cargo | `jaga` | nothing | US-T4 |
| US-T3 A song she has not heard | `third_siren` | nothing | US-F2 |
| US-T4 Three ships | `miloslav` | nothing | GV-R2 (Gvozd) |
| US-T5 Three knots | `vrana` | nothing | US-T7 |
| US-T6 Where each one goes | `jaga` | nothing | US-T7 |
| US-T7 A tenth of the salt | `miloslav` | a crossing to the Stack (US-T5, US-T6 or the tithe-boat); a sack of Solila's salt | none |
| US-T8 The fourth ship | `ljutovid` | US-T1; a pearl of the reef (US-F2); sea fire from the Greeks' Camp | none |
| US-T9 The upper town | `jaga` | nothing | none |
| US-F1 Three stones | `reef_keeper` | nothing | US-F2, US-T8 |
| US-F2 A long back | `desa` | US-F1 | US-F3 |
| US-F3 No head | `reef_keeper` | US-F2 | QV-F4 (Monastery Valley) |

PM-B21 is a Brute's third step, PM-B16 a Thief's second and PM-B31 a Thief's third; all
three are done here (GRAPH.md 3). US-H1 and US-H5 are given in Pomer.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b21"
giver = "reef_keeper"
place = "giants_causeway"
kinds = ["carry"]
needs = [["pm_b6"]]
opens = ["pm_b22"]
reward = { coin = 0 }

[[quest]]
key = "pm_b16"
giver = "jaga"
place = "jagas_house"
kinds = ["promise"]
needs = [["pm_b15"]]
opens = ["pm_b31", "us_t1"]
reward = { coin = 0 }

[[quest]]
key = "pm_b31"
giver = "miloslav"
place = "vala_quay"
kinds = ["find", "choose"]
needs = [["pm_b16"]]
opens = ["pm_b32"]
reward = { coin = 2 }

[[quest]]
key = "us_h1"
giver = "vojmir"
place = "kacic_hall"
kinds = ["hear"]
needs = [["pm_c5"], ["qv_h4"], ["sm_h4"], ["mi_h5"]]
opens = ["us_h2"]
# also: the chamberlain has named Pribigoj
reward = { coin = 0 }

[[quest]]
key = "us_h2"
giver = "jaga"
place = "jagas_house"
kinds = ["find"]
needs = [["us_h1"]]
opens = ["us_h3"]
reward = { coin = 0 }

[[quest]]
key = "us_h3"
giver = "jusuf"
place = "white_house"
kinds = ["bargain"]
needs = [["us_h2"]]
opens = ["us_h4"]
reward = { coin = 0 }

[[quest]]
key = "us_h4"
giver = "jusuf"
place = "white_house"
kinds = ["hear", "choose"]
needs = [["us_h3"], ["mi_h5", "pm_l4"]]
opens = ["us_h5"]
reward = { coin = 0 }

[[quest]]
key = "us_h5"
giver = "vojmir"
place = "kacic_hall"
kinds = ["fight"]
needs = [["us_h4"]]
opens = ["pm_c5"]
reward = { coin = 0 }

[[quest]]
key = "us_t1"
giver = "ljutovid"
place = "cleft_hall"
kinds = ["learn", "fight"]
needs = []
opens = ["us_t2", "us_t8"]
reward = { coin = 0 }

[[quest]]
key = "us_t2"
giver = "jaga"
place = "jagas_house"
kinds = ["choose"]
needs = []
opens = ["us_t4"]
reward = { coin = 0 }

[[quest]]
key = "us_t3"
giver = "third_siren"
place = "siren_rocks"
kinds = ["bargain"]
needs = []
opens = ["us_f2"]
reward = { coin = 0 }

[[quest]]
key = "us_t4"
giver = "miloslav"
place = "vala_quay"
kinds = ["bargain", "choose"]
needs = []
opens = ["gv_r2"]
reward = { coin = 0 }

[[quest]]
key = "us_t5"
giver = "vrana"
place = "wreck_hut"
kinds = ["bargain"]
needs = []
opens = ["us_t7"]
reward = { coin = 0 }

[[quest]]
key = "us_t6"
giver = "jaga"
place = "jagas_house"
kinds = ["learn"]
needs = []
opens = ["us_t7"]
reward = { coin = 0 }

[[quest]]
key = "us_t7"
giver = "miloslav"
place = "vala_quay"
kinds = ["carry", "bargain"]
needs = []
opens = []
# also: a crossing to the Stack (US-T5, US-T6 or the tithe-boat); a sack of Solila's salt
reward = { coin = 0 }

[[quest]]
key = "us_t8"
giver = "ljutovid"
place = "cleft_hall"
kinds = ["bargain", "fight"]
needs = [["us_t1"]]
opens = []
# also: a pearl of the reef (US-F2); sea fire from the Greeks' Camp
reward = { coin = 2 }

[[quest]]
key = "us_t9"
giver = "jaga"
place = "jagas_house"
kinds = ["find", "choose"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "us_f1"
giver = "reef_keeper"
place = "giants_causeway"
kinds = ["carry"]
needs = []
opens = ["us_f2", "us_t8"]
reward = { coin = 0 }

[[quest]]
key = "us_f2"
giver = "desa"
place = "giants_causeway"
kinds = ["find"]
needs = [["us_f1"]]
opens = ["us_f3"]
reward = { coin = 0 }

[[quest]]
key = "us_f3"
giver = "reef_keeper"
place = "causeways_end"
kinds = ["find", "carry"]
needs = [["us_f2"]]
opens = ["qv_f4"]
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b21]
name = "Brute: the other end"
do = "Lift the other end of the Reef-keeper's stone"
said = "This one wants four hands. I have two. You have small ones. They will do."
said_done = "Set. You kept step, cousin. Men mostly stop when the water is at the chin."

[quest.pm_b16]
name = "Thief: guest-right"
do = "Take nothing in Vala for three nights"
said = "I know what you are. So does the table. Three nights."
said_done = "Three nights and my key is where I left it. Sit down. You eat free."

[quest.pm_b31]
name = "Thief: half a stick"
do = "Lift the Purse's tally sticks from the counting hall"
said = "A Kacic counted that gold, and others of us took it. I would pay to know which."
said_done = "Notches. Good. I can read notches. So can you, it seems. Here."

[quest.us_h1]
name = "A Kacic counted that gold"
do = "Hear the head of the Kacici about his kinsman"
said = "A Kacic counted that gold. I paid to send him away. I thought away was far enough."
said_done = "Then go to Vala. Tell me before you tell the hall. I ask that much."

[quest.us_h2]
name = "He counted his change twice"
do = "Find where the ship's master set the Kacic down"
said = "The Kacic who wears the collar? He drank here once. He counted his change twice."
said_done = "Up at the Binder's. Nobody is made to go there. They go."

[quest.us_h3]
name = "Three binders' wages"
do = "Get the Binder's written word for the guard's wages"
said = "My servant's servant is unpaid? By my teachers, too. Sit. I will write it."
said_done = "She is gone? Then I have no door. I must think about what that costs me."

[quest.us_h4]
name = "The hearing"
do = "Argue before the Binder that the Purse's sale was no sale"
said = "My law forbids me to buy a free man. He told me he was not free. Show me otherwise."
said_done = "The sale is void. He is his own again. I do not think he will thank you."

[quest.us_h5]
name = "The Purse"
do = "Run down the Purse on the cliff stair"
said = "Bring the banner home. Him, I do not ask for. I have asked enough about him."
said_done = "The legate's banner. He sold that for a berth. Hang it where I must look at it."

[quest.us_t1]
name = "The Wreckers' Lights"
do = "Put out the false lights on the cliff path"
said = "I owe nobody an oath. But I will owe you a favour. See how that sits with you."
said_done = "Dark, the whole cliff. Ask me for something. Not today. When it matters."

[quest.us_t2]
name = "Cargo"
do = "Decide what is done about the people in the hold"
said = "Forty in the hold of the Swallow. I serve the captain his dinner. I tell you, that is all."
said_done = "He let them go? For you? He will sell the next forty. But not those."

[quest.us_t3]
name = "A song she has not heard"
do = "Sing the siren a song she does not know"
said = "I know every song a sailor knows. Bring me one I do not, and you may pass."
said_done = "Again. No. Once is the bargain. Go. I will be humming it for a year."

[quest.us_t4]
name = "Three ships"
do = "Ask the Kacic of Vala for three ships for the king"
said = "We did not leave the kingdom. It stopped coming down to the sea. Ask me properly."
said_done = "He gave it up? Without a price? Then he is a better Kacic than I am."

[quest.us_t5]
name = "Three knots"
do = "Buy a wind from the sea-witch"
said = "One knot, a breeze. Two, a wind. Three, you should have bought two."
said_done = "That is true, and I did not know it. Take your rope. Mind the third."

[quest.us_t6]
name = "Where each one goes"
do = "Ride three of the shore's donkeys to where they go"
said = "Do not strike it and do not jump. It has left men on roofs. It never dropped one."
said_done = "The Bell Tower? That is the one with the torn ear. Remember the ear."

[quest.us_t7]
name = "A tenth of the salt"
do = "Carry the kingdom's tenth of salt up the Stack"
said = "We pay him a tenth, and we sail. Your king pays nothing, and has no ships. Think on it."
said_done = "He weighed it? Then you are on his list. It is a better list than most."

[quest.us_t8]
name = "The fourth ship"
do = "Bring the prince's fourth ship home past the reef's end"
said = "Three ships. I will not lose a fourth, and I will not order my own to die for it."
said_done = "Afloat. I pay what I owe. Tell them in Pomer that you saw me do it."

[quest.us_t9]
name = "The upper town"
do = "Find who knocks at night in the upper town of Vala"
said = "Guests sleep in the lower town. Up there nobody opens after dark. Ask me no more."
said_done = "He was a hard man alive. Hawthorn, then. Do it at noon. I will hold the stake."

[quest.us_f1]
name = "Three stones"
do = "Set three stones back in the Causeway"
said = "Three stones are out since the storm. Set them, and you may walk on my grandfather."
said_done = "They sit right. He would not have felt it. He has not felt anything for a while."

[quest.us_f2]
name = "A long back"
do = "Dive under the Causeway and count its stones"
said = "The reef is a back. Come down and count it. Then tell me I am wrong."
said_done = "Vile, the ones it belonged to. Everybody says. It was a long back, I can tell you that."

[quest.us_f3]
name = "No head"
do = "Go to the Causeway's end and look for what should be there"
said = "You will look for the head. Everybody does. Go and look."
said_done = "No. Nobody found it. My grandfather's people did not speak of where it went."
```

## 9. Materials

None is new. `gem/pearl` (SLICE-SALTMARSH.md 9) is in the Sea Giant's top list and the
Kraken's, and Desa gives one (US-F2). The Sea Giant's top core is `core/giantbone`
(SLICE-QUEENS-VALE.md 9), from the reef he fell on.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| Guest-right | Jaga's house and all Vala: PM-B16, US-T2, US-T9 | a place where a drawn weapon or a taken thing is a deed that is never undone, and turns its posts on that character | Vala is a town like any other |
| A rule named and kept | Rangaros, a rule to each third of his fight | a list on a row: `rules`, each a condition and what answers it, with a line shown when it changes | he is an ifrit with more health |
| A coat an element puts out | `ifrit`; Rangaros | a creature field: `coat = { takes, out_on, for_s }` | water is one more element |
| A blow turned back | the Purse's golden hand, parried; Rangaros's third rule | a flag on a blow: parried, its damage goes to the striker | a parry only saves you |
| One that runs | the Purse, from the caves to the top of the stair | a body that keeps to a path away from whoever follows, and fights where it ends: `runs` | he stands in the counting hall |
| A body carried off | Vihor's Lift; the Kraken's Seize | a verb: the one held moves with the holder, and is let go at a height | a hold on the ground |
| A hold | the iron rings of the Stack (Vihor, US-T7); and already the rock of the Oak's Wind (SLICE-PERUNS-BROW.md 5) | a thing on the map that a held `E` grips: no push or lift moves who grips it, and they cannot strike | everybody goes over the edge, or nobody does |
| A table that is the fight's | the Kraken | loot on a post, paid once when its last body is down | one arm is the Kraken and seven are not |
| An engine worked by hand | the siphon of sea fire (US-T8) | a thing on the map that casts an ability row for whoever works it | no sea fire, and the fight is eight arms and patience |
| A lure | `siren_song` | a verb: who hears it walks to the singer; a shout near them ends it | the song only slows |
| A slow turn | the Naga; the Sea Giant on the reef | a creature field: `turn = "slow"` | the side she turned from is nowhere |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A choice kept | SLICE-QUEENS-VALE.md 10 | the prince's one favour (US-T2, US-T4); the tally sticks (PM-B31); the hearing or the fight (US-H4); the old prince staked or left (US-T9) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the written word (US-H3); the law and the proof (US-H4); the banner; a song (US-T3); a true thing (US-T5); the tenth sack (US-T7); the lime crust (US-F3) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the lights; the old prince; the Purse once freed; Vihor when the watch-fire is out |
| Lamps | SLICE-QUEENS-VALE.md 10 | the wreckers' lanterns (US-T1) |
| A trap | SLICE-QUARRY-HILLS.md 10 | the netted path to each light (US-T1) |
| `rises` | SLICE-QUEENS-VALE.md 10 | the old prince, until his grave is staked with hawthorn (US-T9) |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | the corsairs; Vihor at a quarter |
| A word to an enemy | SLICE-MIRINE.md 10 | the naga's wages (US-H3); the hearing (US-H4); the siren, who listens to the end (US-T3) |
| A hand unseen | SLICE-SALTMARSH.md 10 | the drain and the counting hall (PM-B31) |
| A hand that may not strike | SLICE-PERUNS-BROW.md 10 | the two who carry the stone (PM-B21); the sack on the Stack (US-T7); a guest in Vala |
| A haul by several hands | SLICE-SALTMARSH.md 10 | the Reef-keeper's stone (PM-B21); the three stones of the toll (US-F1) |
| A spot a boss walks to | SLICE-QUARRY-HILLS.md 10 | the Sea Giant, to a stone that was moved |
| A perch | SLICE-QUARRY-HILLS.md 10 | the sirens on their rocks; the Sea Giant waist-deep |
| Blows that do not count | SLICE-QUARRY-HILLS.md 10 | the Purse while he is owned; the sea serpent but for its neck |
| Water that rises and falls | SLICE-SALTMARSH.md 10 | the Wave over the low gaps; slack water (US-F2) |
| Rafts | SLICE-SALTMARSH.md 10 | the fourth ship, which sinks by stages; the tithe-boat |
| Breath | SLICE-SALTMARSH.md 10 | the dives under the Causeway (US-F2, US-F3) |
| A ride | SLICE-MIRINE.md 10 | the three donkeys (US-T6) |
| Chains that are cut | SLICE-PERUNS-BROW.md 10 | a genie's vessel |
| A table paid without a death | SLICE-SALTMARSH.md 10 | Vihor |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | three nights at Jaga's (PM-B16); the wait on the ledge (US-T7) |

Guest-right is this land's rule. Without it nothing in Vala costs anything: the purse on the
table, the forty in the hold and the stake that is not steel all rest on it.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A woman's upper body on a seal's | `siren` | the body's own mannequin |
| Shapeless below the waist | `genie` | the body's own mannequin |
| A big body | `ifrit`, `rangaros`, `sea_giant` | a built body, drawn to scale |
| A serpent with a woman's upper body | `naga` | the body's own mannequin |
| A serpent in two bodies | `sea_serpent`, `sea_serpent_coil` | the body's own mannequin |
| Arms out of deep water | `kraken`, `kraken_hold` | the body's own mannequin |
| The four-legged rig | `drake_air` | the body's own mannequin |
| A dragon whole | `vihor`, `vihor_claw`, `vihor_tail` | nothing: it needs it |
| 4 looks on built rigs | `corsair`, `wrecker`, `sea_witch`, `hand_purse` | the built bodies named in the rows |
| 9 faces | the people | the six townspeople that are built |
| Props | a purse, a ring and a key; tally sticks; lanterns and nets; a knotted rope; brass vessels and plates; a silk banner; an anchor; a siphon; iron rings; a sack of salt | none |
| The map | a town in a cleft with two levels, a cliff path, rocks in the sea, caves with a hall of plates, a stair, a reef of thirty-six great stones, a stack with a ledge | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 276 strings, each under its key, against `assets/words/lint.toml` as it stands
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

US-F2 counts thirty-six stones: five joined, twenty-four, and seven smaller. The map of the
Causeway has to have that many.
