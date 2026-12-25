# Mirine sheet (story content 10, v0)

Every row a builder would add to make Mirine playable, in the engine's own formats, as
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
| Places | 14 words rows | a map of the dead city; the Arena is built |
| Creatures | 29 kinds at their posts: 1 built, 5 from earlier sheets, 23 new rows | the looks of section 11 |
| Bosses | 6 | the rules of section 10 |
| New abilities | 9 rows, 9 of which load today | nothing |
| People | 9 rows and their words | the quest table |
| Quests | 15 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 134 bodies at 36 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. Seven creature rows are second and third
bodies of the Titan and of Zeravac, which BESTIARY.md has as one entry each.

## 2. The walk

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

## 3. Places

Fourteen places. The Arena is built, as `place.arena`, with its gate and its road, and its
row says only what is done there: what lies under it is this sheet's. The Storehouse, the
Sparring Ring and the Threshold of the Dungeon are built too, and three of this land's
quests are given at them.

```toml
[place.mirine]
name = "Mirine"
the = "Mirine"
line = "A dead city of the old empire. Its garrison still keeps the watches."

[place.boundary_stones]
name = "Boundary Stones"
the = "the boundary stones"
line = "Four stones ring the dead city, each cut with a decree. One socket is empty."

[place.mirine_gate]
name = "Mirine Gate"
the = "the north gate of Mirine"
line = "The dead garrison challenges here by night. A sentry scratched words in it."

[place.high_street]
name = "High Street"
the = "the High Street"
line = "The paved street of the dead city, from the north gate to where the harbour was."

[place.forum]
name = "Forum"
the = "the forum"
line = "The square of the dead city. Each statue is a citizen with a piece missing."

[place.baths]
name = "Baths"
the = "the Baths"
line = "Wet halls and a drain. Something screams here at dusk. Do not follow it."

[place.lime_kiln]
name = "Lime Kiln"
the = "the kiln behind the Baths"
line = "A lime-burner's kiln. He burns marble for the villages' mortar."

[place.cistern]
name = "Cistern"
the = "the Cistern"
line = "The old cistern under the city. People are sold on its dry bed by lamplight."

[place.prefects_house]
name = "Prefect's House"
the = "the Prefect's House"
line = "The last governor is still at his table. Bronze lions keep the door."

[place.street_of_tombs]
name = "Street of Tombs"
the = "the Street of Tombs"
line = "Tombs along the road out of the city. Some lids are pushed off."

[place.aqueduct]
name = "Aqueduct"
the = "the aqueduct"
line = "Arches over the dead city. Harpies roost in them and eat what the dead are left."

[place.bronze_giant]
name = "Bronze Giant"
the = "the bronze giant"
line = "A made thing at the end of the High Street. Some mornings it stands elsewhere."

[place.harbour_mole]
name = "Harbour Mole"
the = "the harbour mole"
line = "Where the harbour was. The empire's stone sits on blocks no crane could lift."

[place.greeks_camp]
name = "Greeks' Camp"
the = "the Greeks' Camp"
line = "The envoy's camp outside the stones: a silk tent, a chapel tent, a market row."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| an arch over the High Street | `arch` | `lookout` × 1, `cutthroat` × 3 | any | the Faithless, pulling the stones |
| east of the empty socket | `chips` | `homunculus` × 3 | any | MI-H1: stopped on the way |
| the north gate of Mirine | `night_watch` | `legion_dead` × 4 | night | MI-H2: they challenge, and stand down for the word |
| the High Street, a rank on its round | `street` | `legion_dead` × 4 | night | the watches of a garrison |
| the High Street, before the Prefect's House | `mask` | `gilded` × 1, `cutthroat` × 2 | any | PM-B4 |
| the High Street, copying | `class` | `apprentice` × 2, `homunculus` × 1 | any | those in the School's pay |
| the forum | `forum` | `walking_statue` × 3 | night | MI-T1 |
| the scaffold on the High Street | `scaffold` | `harpy` × 4 | the night the dead are fed | MI-T2 |
| the aqueduct's arches | `arches` | `harpy` × 4 | any | they eat what is left for the dead |
| the Baths, the halls | `baths` | `legion_dead` × 4 | night | the watches of a garrison |
| the Baths, the drain | `cry` | `screamer` × 1 | dusk | MI-T4: not followed |
| the Baths, the warm room | `warm` | `basilisk` × 1, `horned_viper` × 3 | any | warm ground, this winter |
| the Baths, the diggings | `diggings` | `automaton` × 1, `homunculus` × 2 | any | one that ran down and walked off |
| the gate of the Greeks' Camp | `greek_gate` | `automaton` × 2 | any | sentries: they leave the peaceful alone |
| the Street of Tombs | `tombs` | `skeleton` × 4 | night | MI-T4, MI-T6 |
| the same, under the envoy's stone | `gravestone` | `restless` × 1 | when the stone is moved | MI-T3 |
| the same, over the offerings | `offerings` | `harpy` × 4 | the night the dead are fed | MI-T6 |
| the same, the second coming | `offerings#2` | `harpy` × 4 | the night the dead are fed | MI-T6 |
| the night road to the Cistern | `night_road` | `slaver` × 2, `cutthroat` × 2 | night | MI-H3 |
| the Cistern, the stair | `pay_chest` | `paymaster` × 1, `cutthroat` × 4 | any | MI-H3 |
| the Cistern, the dry bed | `market` | `market_master` × 1, `cutthroat` × 2 | any | MI-H3 |
| the same, down the stair | `market#2` | `legion_dead` × 2 | at each quarter of his strength | MI-H3: the buyers |
| the door of the Prefect's House | `lions` | `bronze_lion` × 2 | any | MI-H4, MI-H5 |
| the audience cellar | `pen` | `hand_pen` × 1, `legion_dead` × 4 | any | MI-H5 |
| the passage outside it | `pen#2` | `legion_dead` × 4 | unless the watchword is said | MI-H5: the guard he calls |
| the cellars of the Prefect's House | `prefect` | `prefect` × 1, `legion_dead` × 8 | if it comes to a fight | MI-H4 |
| the boundary stones, by night | `line` | `legion_dead` × 4, `skeleton` × 4 | the watch | MI-H4: the watch |
| the same, the second coming | `line#2` | `walking_statue` × 2, `legion_dead` × 4 | the watch | MI-H4 |
| the same, before dawn | `line#3` | `legion_dead` × 8 | the watch | MI-H4 |
| the end of the High Street | `titan` | `titan_foot` × 2, `titan` × 1 | night, unless it was oiled | the Titan |
| inside its chest | `titan#2` | `titan_hoops` × 1 | when both feet are down | the Titan |
| the Arena's sand | `sand` | `ember_elemental` × 3, `horned_viper` × 2 | night | the sand is warm |
| the same, round the brazier | `brazier` | `ember_elemental` × 4 | when the Arena cracks | Zeravac: the first stage |
| under the Arena | `zeravac` | `zeravac` × 1, `zeravac_claw` × 2, `zeravac_tail` × 1 | the waking | Zeravac |
| the highest arch of the Arena | `feather` | `firebird` × 1 | dusk | the Firebird: a feather, not a kill |
| by the Arena Gate | `donkey` | `orko` × 1 | night | a ride to one place |

By kind: `legion_dead` 46, `harpy` 16, `cutthroat` 13, `skeleton` 8, `ember_elemental` 7,
`homunculus` 6, `walking_statue` 5, `horned_viper` 5, `automaton` 3, `apprentice` 2, `slaver`
2, `bronze_lion` 2, `titan_foot` 2, `zeravac_claw` 2, `lookout` 1, `gilded` 1, `screamer` 1,
`basilisk` 1, `restless` 1, `paymaster` 1, `market_master` 1, `hand_pen` 1, `prefect` 1,
`titan` 1, `titan_hoops` 1, `zeravac` 1, `zeravac_tail` 1, `firebird` 1, `orko` 1.

BESTIARY.md has a newer pair of bronze lions before the envoy's tent, which only roar: they
are a look, not a post. `lookout`, `restless`, `basilisk`, `slaver` and `gilded` are rows of
earlier sheets, and `cutthroat` is built.

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `cutthroat` | built: `assets/content/creatures.toml` |
| `lookout` | SLICE-QUEENS-VALE.md 4 |
| `gilded` | SLICE-SALTMARSH.md 4 |
| `basilisk` | SLICE-QUARRY-HILLS.md 4 |
| `restless` | SLICE-QUEENS-VALE.md 4 |
| `slaver` | SLICE-SALTMARSH.md 4 |

23 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `legion_dead`: `kick` added as the second blow the table wants.
- `legion_dead`: a row has one guard: `shield_wall` is kept, `brace` is not.
- `walking_statue`: BESTIARY.md names no weapon blow: `ground_blow` is the nearest.
- `harpy`: `bite` added as the second blow the table wants.
- `screamer`: BESTIARY.md names no weapon blow: `air_blow` is the nearest.
- `screamer`: `kick` added as the second blow the table wants.
- `automaton`: `kick` added as the second blow the table wants.
- `skeleton`: `kick` added as the second blow the table wants.
- `paymaster`: `kick` added as the second blow the table wants.
- `market_master`: `kick` added as the second blow the table wants.

The Titan is four bodies in three rows: two of `titan_foot`, the head and hand as `titan`,
which carries the table, and `titan_hoops`, the room inside its chest. Zeravac is every great
dragon's four bodies in three rows: `zeravac`, the head and wings, two of `zeravac_claw` and
`zeravac_tail`. `market_master`, `hand_pen`, `prefect` and `firebird` are named rows of their
own kind, since each is one of a kind.

```toml
[[creature]]
key = "homunculus"
name = "Homunculus"
model = "venomer"            # a stand-in until it has a look of its own
scale = 0.6
frame = "caster"
aspects = ["fire", "water"]
attributes = { str = 6, agi = 8, con = 8, int = 16, spr = 12 }
health = 40
might = 1.0
primary = "firebolt"
secondary = "ice_shard"
actives = ["slip"]
sight = 800
leash = 600
respawn_s = 600
# BESTIARY.md: fire or water, by its flask. One row holds both flasks
# carries = { to = "its master", gives = "fury" }    # stop it on the way (section 10)

[[creature]]
key = "legion_dead"
name = "Legion Dead"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 130
might = 1.0
primary = "thrust"
secondary = "kick"
guard = "shield_wall"
sight = 500
leash = 800
respawn_s = 600
# rank = 4                             # they keep a line and cover each other from the front (section 10)
# stands_down = "the watchword"         # MI-H2 (section 10)

[[creature]]
key = "apprentice"
name = "Apprentice"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["electric", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 17, spr = 13 }
health = 110
might = 1.0
primary = "wand"
secondary = "spark"
actives = ["blink"]
sight = 800
leash = 600
respawn_s = 600
# BESTIARY.md: one element each. This row is the spark's; fire's and water's differ in one line

[[creature]]
key = "walking_statue"
name = "Walking Statue"
model = "ironclad"            # a stand-in until it has a look of its own
holds = ""
frame = "colossus"
aspects = ["ground"]
attributes = { str = 18, agi = 6, con = 18, int = 4, spr = 6 }
health = 210
might = 1.0
primary = "ground_blow"
secondary = "slam"
actives = ["overhead"]
sight = 500
leash = 700
respawn_s = 600
# takes = { slash = 0 }                # statues turn blades (SLICE-QUARRY-HILLS.md 10)
# weak_side = true                     # each lacks a piece, and that side is flesh (section 10)

[[creature]]
key = "harpy"
name = "Harpy"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 110
might = 1.0
primary = "claw"
secondary = "bite"
actives = ["swoop", "screech"]
sight = 700
leash = 500
respawn_s = 600
# under a roof it cannot swoop (section 10)

[[creature]]
key = "screamer"
name = "Screamer"
model = "cutthroat"            # a stand-in until it has a look of its own
holds = ""
frame = "infiltrator"
aspects = ["air"]
attributes = { str = 8, agi = 18, con = 7, int = 10, spr = 6 }
health = 100
might = 1.0
primary = "air_blow"
secondary = "kick"
actives = ["shadow_slash", "dash", "screech"]
sight = 700
leash = 500
respawn_s = 600
# weakened_by = "a light"              # section 10

[[creature]]
key = "horned_viper"
name = "Horned Viper"
frame = "infiltrator"              # no model: serpent, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 40
might = 1.0
primary = "bite"
secondary = "grass_blow"
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "automaton"
name = "Automaton"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["electric", "ground"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 180
might = 1.0
primary = "thrust"
secondary = "kick"
guard = "brace"
actives = ["charge"]
sight = 500
leash = 800
respawn_s = 600
# round = ["thrust", "thrust", "charge", "brace"]    # a fixed round of blows (section 10)
# it leaves the peaceful alone (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "skeleton"
name = "Skeleton"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 12, agi = 12, con = 10, int = 6, spr = 6 }
health = 50
might = 1.0
primary = "sword"
secondary = "kick"
guard = "brace"
sight = 500
leash = 800
respawn_s = 600
# rises = { after_s = 8 }             # unless its answer is met: BESTIARY.md, and section 10

[[creature]]
key = "paymaster"
name = "Paymaster"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["fire"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 300
might = 1.3
primary = "crossbow"
secondary = "kick"
actives = ["slip", "war_standard", "tail_wind"]
sight = 800
leash = 600
respawn_s = 600
# chest = "overturn"                   # the hirelings leave when the pay is in the dust (section 10)

[[creature]]
key = "market_master"
name = "The Market-master"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water", "fire"]
attributes = { str = 16, agi = 16, con = 10, int = 6, spr = 6 }
health = 1400
might = 1.8
stagger_threshold = 400
primary = "mace"
secondary = "kick"
actives = ["snare", "charge", "sea_fire", "bellow"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# BESTIARY.md gives him water. The lamp he throws is `sea_fire`, which is fire's: the row has both
# water = { stages = 3, at = [0.75, 0.5, 0.25] }    # the sluices (SLICE-SALTMARSH.md 10)
[creature.loot]
components = 3
standard = ["core/iron", "frame/oak", "catalyst/rime"]
top = ["core/steel", "frame/ash", "catalyst/rime"]
coin = 2

[[creature]]
key = "bronze_lion"
name = "Bronze Lion"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["fire", "ground"]
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 500
might = 1.4
primary = "bite"
secondary = "claw"
actives = ["leap", "tiger_roar"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "hand_pen"
name = "The Pen"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["electric"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 2800
might = 2.2
stagger_threshold = 400
primary = "spark"
secondary = "static"
actives = ["forfeit", "exile", "seal_of_silence", "horn_call"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# warns = "the Latin letters"          # a reader sees each mark a breath early (section 10)
# the Hand is `seal_of_silence` until a sentence can fall on who strikes (section 10)
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/thunderstone", "gem/quartz"]
top = ["core/steel", "frame/yew", "catalyst/thunderstone", "gem/garnet"]
coin = 3

[[creature]]
key = "prefect"
name = "The Prefect"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 17, agi = 17, con = 10, int = 6, spr = 6 }
health = 3500
might = 2.2
stagger_threshold = 400
primary = "sword"
secondary = "shield_bash"
actives = ["javelins", "the_tenth", "war_standard"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# stands_down = ["the writ", "the watch"]    # he can be released by a word (section 10)
# the table pays from the fight only; the watch gives his seal ring
[creature.loot]
components = 4
standard = ["core/bronze", "frame/ash", "catalyst/basalt", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/basalt", "gem/opal"]
coin = 3

[[creature]]
key = "titan_foot"
name = "Titan's Foot"
frame = "colossus"              # no model: a bronze foot the height of a house, a new rig (section 11)
aspects = ["electric", "ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "ground_blow"
secondary = "slam"
actives = ["trample", "earthshaker", "quake"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "titan"
name = "Titan"
frame = "colossus"              # no model: a bronze head and a hand above the roofs, a new rig (section 11)
aspects = ["electric", "ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "electric_blow"
secondary = "ground_blow"
actives = ["thunderbolt", "tail_sweep"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# the head and the hand: `thunderbolt` is the Eyes and `tail_sweep` the Sweep
[creature.loot]
components = 4
standard = ["core/bronze", "frame/ash", "catalyst/thunderstone", "gem/garnet"]
top = ["core/dragonbone", "frame/ironwood", "catalyst/thunderstone", "gem/opal"]   # core/giantbone once its row is in
coin = 5

[[creature]]
key = "titan_hoops"
name = "The Three Hoops"
frame = "colossus"              # no model: three bronze hoops and a tooth, inside the chest (section 11)
aspects = ["electric", "ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3000
might = 2.5
stagger_threshold = 600
primary = "electric_blow"
secondary = "static"
actives = ["thunderclap"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600

[[creature]]
key = "ember_elemental"
name = "Ember"
frame = "striker"              # no model: shapeless, a new rig (section 11)
aspects = ["fire"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 130
might = 1.0
primary = "fire_blow"
secondary = "flame_burst"
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "zeravac"
name = "Zeravac"
frame = "colossus"              # no model: a dragon, a new rig (section 11)
aspects = ["fire", "air"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "fire_blow"
actives = ["gust", "breath_fire", "vent", "ember_rain"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# yields = { at = 0.25, or = "the brazier lit" }    # a dragon is beaten, not killed
# BESTIARY.md gives him fire. The wings' Gust is air's: this body has both
# BOSSES.md gives a great dragon's top list only: the standard list here is a step below it
[creature.loot]
components = 4
standard = ["core/steel", "frame/ironwood", "catalyst/ember", "gem/garnet"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/ember", "gem/opal"]
coin = 5

[[creature]]
key = "zeravac_claw"
name = "Zeravac's Claw"
frame = "colossus"              # no model: a dragon's foreleg (section 11)
aspects = ["fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "claw"
secondary = "fire_blow"
actives = ["flame_burst"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "zeravac_tail"
name = "Zeravac's Tail"
frame = "colossus"              # no model: a dragon's tail (section 11)
aspects = ["fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "fire_blow"
secondary = "flame_burst"
actives = ["tail_sweep"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "firebird"
name = "Firebird"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["fire", "air"]
attributes = { str = 8, agi = 20, con = 7, int = 13, spr = 6 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "claw"
secondary = "fire_blow"
actives = ["gust", "breath_fire", "swoop"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# rises = { after_s = 20 }               # struck, it burns and comes back, and gives no feather
# feather = "a hand on the tail, unseen"    # the taking (SLICE-SALTMARSH.md 10)
# the Glare is `breath_fire` and the Wing is `gust`

[[creature]]
key = "orko"
name = "Orko"
frame = "infiltrator"              # no model: four legs, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 100
might = 1.0
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
respawn_s = 600
# ride = { to = "one place" }          # mounted, it grows, and carries its rider there (section 10)
# BESTIARY.md: it does not fight. The two blows are the table's, and with no sight it never uses them
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Four are written here, since the row has no entry there
or is one body of several: `titan_foot`, `titan_hoops`, `zeravac_claw`, `zeravac_tail`.

```toml
[creature.homunculus]
name = "Homunculus"
a = "a homunculus"
line = "A bottle-born servant no higher than your knee. It fetches for its master."
tip = "It is carrying something to its master. Stop it before it arrives."

[creature.legion_dead]
name = "Legion Dead"
a = "a legion dead"
line = "The empire's dead, still in rank. Four shields that move as one."
tip = "Do not push the front. Take the end man from the side and the wall opens."

[creature.apprentice]
name = "Apprentice"
a = "an apprentice"
line = "A pupil with one spell and a great deal of confidence."
tip = "It knows one spell. Get close and it has nothing else."

[creature.walking_statue]
name = "Walking Statue"
a = "a walking statue"
line = "Marble, a citizen of the dead city, missing a piece and looking for it."
tip = "Marble turns a blade. Strike from the side where the piece is missing."

[creature.harpy]
name = "Harpy"
a = "a harpy"
line = "A woman's face, a vulture's body and a voice like tearing cloth."
tip = "It cannot swoop under a roof. Fight from a doorway and it has to walk."

[creature.screamer]
name = "Screamer"
a = "a screamer"
line = "The cry in the dark is one who was buried without a name."
tip = "Do not follow the cry. Stand in the light and let it come to you."

[creature.horned_viper]
name = "Horned Viper"
a = "a horned viper"
line = "A small grey viper with a horn on its nose. It does not move until you do."
tip = "You stepped on it. Watch warm stones, and wash the venom out."

[creature.automaton]
name = "Automaton"
a = "an automaton"
line = "A brass horseman from the emperor's clock. It does the same thing every time."
tip = "It repeats itself exactly. Watch one round, then stand where it does not strike."

[creature.skeleton]
name = "Skeleton"
a = "a skeleton"
line = "Bones in old mail. Cut down, they pull themselves together."
tip = "A hammer or a mace scatters them for good. A blade only knocks them over."

[creature.paymaster]
name = "Paymaster"
a = "a paymaster"
line = "Carries the foreign pay-chest. Men fight hard beside it."
tip = "Go for him and the chest. Unpaid men remember they have homes."

[creature.market_master]
name = "The Market-master"
a = "the Market-master"
line = "Sells people by lamplight in the old cistern. Keeps the keys himself."
tip = "Free the chained while you fight. He cannot watch you and them."

[creature.bronze_lion]
name = "Bronze Lion"
a = "a bronze lion"
line = "One of a pair from the emperor's throne. It roars, and its twin leaps."
tip = "Never stand before both. Pull one away and each has a pause."

[creature.hand_pen]
name = "The Pen"
a = "the Pen"
line = "Sudislav the judge. He wrote the bargain in letters the people cannot read."
tip = "Every sentence he reads comes true on the ground. Read the marks and step out."

[creature.prefect]
name = "The Prefect"
a = "the Prefect"
line = "The last governor of the dead city. He asks if you are the relief."
tip = "He holds the line he swore to hold. Know his decree before you draw."

[creature.titan_foot]
name = "Titan's Foot"
a = "a foot of the Titan"
line = "One foot of the bronze giant. The pin of its ankle is as thick as a man."
tip = "Break the pins of both ankles and it kneels. Then its arm is a ramp."

[creature.titan]
name = "Titan"
a = "the Titan"
line = "The bronze giant of the dead city. Some mornings it stands somewhere else."
tip = "It is a made thing with a Giant's tooth in its chest. Open the chest."

[creature.titan_hoops]
name = "The Three Hoops"
a = "the three hoops"
line = "Three bronze hoops in the chest of the giant, and a tooth hung in them."
tip = "Break the hoops. Those outside keep the hand off the door."

[creature.ember_elemental]
name = "Ember"
a = "an ember"
line = "A walking heap of live coals. Fire feeds it. Water shrinks it."
tip = "Do not use fire on it. Water or frost shrinks it to nothing."

[creature.zeravac]
name = "Zeravac"
a = "Zeravac"
line = "The fire dragon asleep under the Arena. The sand above him is warm."
tip = "He wakes by stages. Stop at the first and he sleeps again."

[creature.zeravac_claw]
name = "Zeravac's Claw"
a = "a claw of Zeravac"
line = "A foreleg of the fire dragon. It rakes whoever stands at the shoulder."
tip = "When the foot lifts, step back."

[creature.zeravac_tail]
name = "Zeravac's Tail"
a = "the tail of Zeravac"
line = "The tail of the fire dragon. It guards his back."
tip = "When the tail coils, do not stand behind him."

[creature.firebird]
name = "Firebird"
a = "the firebird"
line = "A bird of fire the size of a boat. One feather lights a hall for a year."
tip = "Do not try to kill it. Take one feather while it feeds, and run."

[creature.orko]
name = "Orko"
a = "an orko"
line = "A small donkey on the night road. It was not there a moment ago."
tip = "It drops whoever strikes it. Get off when it stops, not before."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 The Market-master

Rank V, for one or a few: `market_master` and two hirelings on the dry bed, with the chained
along the pillars.

| Blow | Built as | Waits for |
|---|---|---|
| Net | `snare` | the cutting: today the net holds for its time |
| Lamp | `sea_fire`: a pool that burns where the lamp lands | the spreading over wet ground |
| The Sluices | nothing | water that rises and falls, by stages (SLICE-SALTMARSH.md 10); captives (the same), who here shut a sluice each |
| Buyers | the post `market#2`: two `legion_dead` | `call`, to bring them at each quarter (SLICE-QUEENS-VALE.md 10) |

### 5.2 The Pen

Rank VI, for several, one of the Five Hands: `hand_pen` behind a rank of four `legion_dead`.

| Blow | Built as | Waits for |
|---|---|---|
| Forfeit | `forfeit` (section 6) | nothing |
| Exile | `exile` (section 6): the half he points at is thrown back and down | the passage and its lictors: a blow that puts a body out of the room |
| The Hand | `seal_of_silence`: a ring round one of you | a sentence on who strikes (section 10); and its parry, which turns the sentence on him |
| Appeal | `horn_call`, and the post `pen#2` | `call`; a word to an enemy (section 10): with the decree and the watchword the guard does not come |

The golden hand writes each word in the air before its mark appears. That is a warning for a
reader (section 10), and it is why MI-H1 and MI-H2 come first.

### 5.3 The Prefect

Rank VI, for several, and only if it comes to a fight. The writ and the watch are MI-H4.

| Blow | Built as | Waits for |
|---|---|---|
| Javelins | `javelins` (section 6), from the Prefect himself | a rank (section 10), to throw them |
| Advance | nothing: the eight stand where they are posted | a rank that walks the room as a wall, with a gap at its end |
| The Tenth | `the_tenth` (section 6) | a blow that is shared (section 10) |

The watch is the posts `line`, `line#2` and `line#3` at the boundary stones, held from dusk to
dawn with his seal in hand: a count to hold through (SLICE-QUARRY-HILLS.md 10).

### 5.4 The Titan

Rank VII, for many, an apex: two feet, the head and hand, and the hoops inside the chest. It
does not walk at all if MI-T2 was done this season.

| Blow | Built as | Waits for |
|---|---|---|
| Stride | `trample` on each foot | a lane the length of the street |
| Stamp | `earthshaker`, and `slam` and `quake` | nothing |
| The Eyes | `thunderbolt` on `titan` | the line of light that crawls; the jump to who stands close |
| Sweep | `tail_sweep` on `titan` | the rooftops: the arc is at their height, and jumping down is the answer |

Both feet down, and it kneels: its arm is a ramp to the chest door, and `titan#2` is the room
inside. That is a boss one climbs (section 10). Until it exists the hoops stand in the street.

### 5.5 Zeravac

Rank VII, for many, a great dragon: head, two claws and tail, each a body of 6,000. He wakes
by the count of bouts fought in the Arena, and sleeps again if the brazier is relit at the
first stage.

| Blow | Built as | Waits for |
|---|---|---|
| Vent | `vent` (section 6) | nothing |
| Ember Rain | `ember_rain` (section 6) | the several rings |

The rest is every great dragon's: `breath_fire`, `claw`, `tail_sweep` and `gust`. The first
stage is the post `brazier`, held against four embers. The sand that burns whoever stands
still, and the patch that water or frost cools, are ground that can be cooled (section 10).

### 5.6 The Firebird

Rank VI, for one or a few: a feather, not a kill.

| Blow | Built as | Waits for |
|---|---|---|
| Glare | `breath_fire`: a marked cone that leaves you Burning | a pillar to be behind; and its going until tomorrow, for whoever is seen |
| Wing | `gust` | nothing |

The taking is a hand unseen (SLICE-SALTMARSH.md 10), on a body. Whoever strikes it fights a
thing that `rises`, and gets no feather.

## 6. New abilities

9 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `screech` | yes | nothing |
| `sea_fire` | yes | the spreading over wet ground: today one pool where the pot lands |
| `forfeit` | yes | the square: today it is round |
| `exile` | yes | the passage: today whoever stays is thrown back and down, and not out of the room |
| `javelins` | yes | the rank: today the three come from the one who commands |
| `the_tenth` | yes | the sharing: today the blow is as heavy on each. It wants `falloff = "shared"` |
| `breath_fire` | yes | the cone drawn on the ground first, which is the client's |
| `vent` | yes | the crack: today it is a round patch |
| `ember_rain` | yes | the several rings: today one ring to a cast |

From earlier sheets, used here: `claw` (SLICE-QUEENS-VALE.md 6), `bite` (SLICE-QUEENS-VALE.md
6), `swoop` (SLICE-QUARRY-HILLS.md 6), `snare` (SLICE-SALTMARSH.md 6), `horn_call`
(SLICE-QUEENS-VALE.md 6), `trample` (SLICE-QUARRY-HILLS.md 6), `thunderbolt`
(SLICE-QUARRY-HILLS.md 6), `tail_sweep` (SLICE-QUARRY-HILLS.md 6).

`breath_fire` is Zeravac's row of `dragon_breath`, and the Firebird's Glare.

```toml
# A cone that Staggers and interrupts.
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
effects = [ { status = "stagger", duration_ms = 800, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 6
requires_los = true
exclude_actor = true

# A thrown pot. Where it lands a pool burns for eight seconds.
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
effects = [ { status = "burn", duration_ms = 4000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false

# A sentence read, a mark under one of you, and what stands in it loses every helpful effect.
[[ability]]
key = "forfeit"
name = "Forfeit"
slot = "active"
aspect = "electric"
creature = true
cooldown_ms = 12000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 100, height = 192 } }
origin = { aim = 800 }
delay_ms = 1500
damage = { amount = 6, type = "electric", knockback = 0, stagger = 30 }
effects = [ { status = "dispel", duration_ms = 0, target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# A sentence read, a line across the room, and the half he points at is thrown back.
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
exclude_actor = true

# Three javelins down three lanes, each through whoever stands in it.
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
count = 3

# He points, a count, and a blow that kills one who stands alone. Shared, it is survived (section 10).
[[ability]]
key = "the_tenth"
name = "The Tenth"
slot = "active"
aspect = "ground"
creature = true
cooldown_ms = 25000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 800
[ability.step.area_effect]
shape = { cylinder = { radius = 90, height = 192 } }
origin = { aim = 800 }
delay_ms = 2200
damage = { amount = 40, type = "ground", knockback = 0, stagger = 30 }
effects = [ { status = "stagger", duration_ms = 800, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# `dragon_breath` for a dragon of fire. A row has one element, so the six dragons have six rows.
[[ability]]
key = "breath_fire"
name = "Fire Breath"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 14, type = "fire", knockback = 200, stagger = 40 }
effects = [ { status = "burn", duration_ms = 6000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true

# A crack glows, opens, and burns for a while.
[[ability]]
key = "vent"
name = "Vent"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 8000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 100, height = 192 } }
origin = { aim = 800 }
delay_ms = 1500
duration_ms = 5000
interval_ms = 1000
damage = { amount = 6, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 3000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# Rings on the sand, a count, and embers fall in them.
[[ability]]
key = "ember_rain"
name = "Ember Rain"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 130, height = 192 } }
origin = { aim = 800 }
delay_ms = 1600
damage = { amount = 14, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 5000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
```

### 6.1 Their words

```toml
[ability.screech]
name = "Screech"
line = "A cry in a cone. It staggers you and breaks what you were doing."

[ability.sea_fire]
name = "Sea Fire"
line = "Fire that burns on water. The pool spreads over wet ground."

[ability.forfeit]
name = "Forfeit"
line = "A square under one of you. Leave it, or lose every helpful effect you have."

[ability.exile]
name = "Exile"
line = "A line across the room, and he points. Cross to the side he does not point at."

[ability.javelins]
name = "Javelins"
line = "A rank raises its arms and lanes are marked. Leave the lanes."

[ability.the_tenth]
name = "The Tenth"
line = "He points at one of you. Stand together: the blow is shared by all who stand close."

[ability.breath_fire]
name = "Fire Breath"
line = "The chest glows and a cone is marked. Leave the cone, or burn."

[ability.vent]
name = "Vent"
line = "A crack in the sand glows. Get off it before it opens."

[ability.ember_rain]
name = "Ember Rain"
line = "Rings are marked on the sand, and embers fall in them. Get out of the rings."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Vladislav | `vladislav` | High Street | 9. Mirine |
| Teodozije | `teodozije` | Greeks' Camp | 9. Mirine |
| Varjak | `varjak` | Greeks' Camp | 9. Mirine |
| Nikifor | `nikifor` | Greeks' Camp | 9. Mirine |
| Kalinik | `kalinik` | Greeks' Camp | 9. Mirine |
| Dmitar | `dmitar` | Lime Kiln | 9. Mirine |
| Dragamuz | `dragamuz` | Arena | 9. Mirine |
| Gojslav | `gojslav` | Sparring Ring | 1. Pomer: the king and the court |
| Godeslav | `godeslav` | Threshold | 5. Pomer: the townspeople |

Built already, giving quests here: `storage` (`person.storage` in the words table).

Gojslav and Godeslav stand in Pomer (PEOPLE.md 1 and 5) and each gives one quest that is done
here. MI-H5 is given by Dobrogost the bailiff, who is the Storekeeper and is built: his key
is `storage`, and his `hello` in the table is empty, which a quest-giver's cannot be.

```toml
[[creature]]
key = "vladislav"
name = "Vladislav"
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
role = "vladislav"

[[creature]]
key = "teodozije"
name = "Teodozije"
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
role = "teodozije"

[[creature]]
key = "varjak"
name = "Varjak"
model = "quartermaster"
scale = 1.15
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
role = "varjak"

[[creature]]
key = "nikifor"
name = "Nikifor"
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
role = "nikifor"

[[creature]]
key = "kalinik"
name = "Kalinik"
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
role = "kalinik"

[[creature]]
key = "dmitar"
name = "Dmitar"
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
role = "dmitar"

[[creature]]
key = "dragamuz"
name = "Dragamuz"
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
role = "dragamuz"

[[creature]]
key = "gojslav"
name = "Gojslav"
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
role = "gojslav"

[[creature]]
key = "godeslav"
name = "Godeslav"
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
role = "godeslav"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md.

```toml
[person.vladislav]
name = "Vladislav"
a = "Vladislav"
line = "An apprentice, copying inscriptions onto wax. One of a class of twelve."
hello = "We are eleven and me. No. We are twelve. I must stop counting it that way."
prompt = "Talk to Vladislav"

[person.teodozije]
name = "Teodozije"
a = "Teodozije"
line = "The emperor's envoy, in a silk tent. He says the dead city is his master's."
hello = "The city is the emperor's. It has only been mislaid for a few centuries."
prompt = "Talk to Teodozije"

[person.varjak]
name = "Varjak"
a = "Varjak"
line = "The envoy's guard: a big northerner of the emperor's axe-guard."
hello = "At home we swear by Perun and by Volos. You do the same and call it a stone."
prompt = "Talk to Varjak"

[person.nikifor]
name = "Nikifor"
a = "Nikifor"
line = "The envoy's chaplain. He keeps the Greeks' count of the world's years."
hello = "From the Making to this winter: 6,605 years. It is written. Stones cannot count."
prompt = "Talk to Nikifor"

[person.kalinik]
name = "Kalinik"
a = "Kalinik"
line = "A Greek merchant: oil, silk, glass, and mirrors of polished bronze."
hello = "A mirror shows a man what others must put up with. I sell very few."
prompt = "Talk to Kalinik"

[person.dmitar]
name = "Dmitar"
a = "Dmitar"
line = "A lime-burner. He burns marble for the villages' mortar."
hello = "It was only stone when I broke the arm off. It has stood outside my door for a week."
prompt = "Talk to Dmitar"

[person.dragamuz]
name = "Dragamuz"
a = "Dragamuz"
line = "The sand-keeper of the Arena. He has kept one brazier lit for thirty years."
hello = "I rake at dusk and keep one brazier lit. In thirty years I have asked nothing else."
prompt = "Talk to Dragamuz"

[person.gojslav]
name = "Gojslav"
a = "Gojslav"
line = "A sparring master, the youngest of the three, from Solila."
hello = "A kick is not a blow. It is a question. He answers, and then you hit him."
prompt = "Talk to Gojslav"

[person.godeslav]
name = "Godeslav"
a = "Godeslav"
line = "The Ironclad of the lent squad, in the heaviest harness the Yard has."
hello = "Stay behind me until you know what you are doing. Then stay behind me anyway."
prompt = "Talk to Godeslav"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 15 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B4 Veteran: a face he knows | `godeslav` | PM-B3 (Pomer) | PM-B19 (Pomer) |
| MI-H1 No armed man crosses this line | `vladislav` | the Latin letters (PM-C7), or Vladislav beside you | MI-H2 |
| MI-H2 The watchword | `vladislav` | MI-H1; by night | MI-H3 |
| MI-H3 The Market of Men | `gojslav` | MI-H2 | MI-H4, PM-E3 (Pomer) |
| MI-H4 Are you the relief | `vladislav` | MI-H3 | MI-H5 |
| MI-H5 The Pen | `storage` | MI-H4 | PM-C5 (Pomer) |
| MI-T1 The arm of a senator | `dmitar` | nothing | none |
| MI-T2 Twelve jars | `kalinik` | the night the dead are fed; twelve carriers | MI-F2 |
| MI-T3 Gold of full weight | `teodozije` | nothing | none |
| MI-T4 A name for the one who cries | `nikifor` | nothing | none |
| MI-T5 Eleven and me | `vladislav` | nothing | FC-D3 (The Five Churches) |
| MI-T6 Bread on the tombs | `varjak` | the night the dead are fed | US-T3 (The Unsworn Shore) |
| MI-F1 Whose wall | `vladislav` | nothing | MI-F2 |
| MI-F2 In the likeness | `nikifor` | MI-F1, PM-C7 (Pomer); the Latin letters | MI-F3 |
| MI-F3 It is written | `nikifor` | MI-F2 | QV-F4 (Queen's Vale) |

PM-B4 is a Veteran's second step and is done here (GRAPH.md 3). MI-H3 and MI-H5 are given in
Pomer. MI-T2 and MI-T6 are on the night the dead are fed, which is the year's (QUESTS.md 11).

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b4"
giver = "godeslav"
place = "threshold"
kinds = ["find"]
needs = [["pm_b3"]]
opens = ["pm_b19"]
reward = { coin = 0 }

[[quest]]
key = "mi_h1"
giver = "vladislav"
place = "high_street"
kinds = ["read", "find"]
needs = []
opens = ["mi_h2"]
# also: the Latin letters (PM-C7), or Vladislav beside you
reward = { coin = 0 }

[[quest]]
key = "mi_h2"
giver = "vladislav"
place = "mirine_gate"
kinds = ["read"]
needs = [["mi_h1"]]
opens = ["mi_h3"]
# also: by night
night = true
reward = { coin = 0 }

[[quest]]
key = "mi_h3"
giver = "gojslav"
place = "yard_ring"
kinds = ["fight"]
needs = [["mi_h2"]]
opens = ["mi_h4", "pm_e3"]
reward = { coin = 0 }

[[quest]]
key = "mi_h4"
giver = "vladislav"
place = "prefects_house"
kinds = ["choose"]
needs = [["mi_h3"]]
opens = ["mi_h5"]
reward = { coin = 0 }

[[quest]]
key = "mi_h5"
giver = "storage"
place = "storehouse"
kinds = ["fight", "choose"]
needs = [["mi_h4"]]
opens = ["pm_c5"]
reward = { coin = 0 }

[[quest]]
key = "mi_t1"
giver = "dmitar"
place = "lime_kiln"
kinds = ["carry"]
needs = []
opens = []
night = true
reward = { coin = 0 }

[[quest]]
key = "mi_t2"
giver = "kalinik"
place = "greeks_camp"
kinds = ["carry", "hold"]
needs = []
opens = ["mi_f2"]
# also: the night the dead are fed; twelve carriers
reward = { coin = 0 }

[[quest]]
key = "mi_t3"
giver = "teodozije"
place = "greeks_camp"
kinds = ["choose"]
needs = []
opens = []
reward = { coin = 2 }

[[quest]]
key = "mi_t4"
giver = "nikifor"
place = "greeks_camp"
kinds = ["find", "read"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "mi_t5"
giver = "vladislav"
place = "high_street"
kinds = ["choose"]
needs = []
opens = ["fc_d3"]
reward = { coin = 0 }

[[quest]]
key = "mi_t6"
giver = "varjak"
place = "street_of_tombs"
kinds = ["hold"]
needs = []
opens = ["us_t3"]
# also: the night the dead are fed
reward = { coin = 0 }

[[quest]]
key = "mi_f1"
giver = "vladislav"
place = "high_street"
kinds = ["find"]
needs = []
opens = ["mi_f2"]
reward = { coin = 0 }

[[quest]]
key = "mi_f2"
giver = "nikifor"
place = "bronze_giant"
kinds = ["read"]
needs = [["mi_f1"], ["pm_c7"]]
opens = ["mi_f3"]
# also: the Latin letters
reward = { coin = 0 }

[[quest]]
key = "mi_f3"
giver = "nikifor"
place = "greeks_camp"
kinds = ["carry"]
needs = [["mi_f2"]]
opens = ["qv_f4"]
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b4]
name = "Veteran: a face he knows"
do = "Name the man behind the gilded mask in Mirine"
said = "I know that walk. So will you. Do not ask me to say the name first."
said_done = "He stopped when you said it. A breath. That was the man."

[quest.mi_h1]
name = "No armed man crosses this line"
do = "Find the boundary stone that was pulled up"
said = "This one says: no armed man crosses this line. Somebody has pulled the next one up."
said_done = "Four again. They will not cross it now. I do not know why that works. It does."

[quest.mi_h2]
name = "The watchword"
do = "Learn tonight's watchword of the dead garrison"
said = "They ask for a word. I have never dared answer. It is cut inside the arch."
said_done = "They let you through? Then they are still soldiers. That is almost a comfort."

[quest.mi_h3]
name = "The Market of Men"
do = "Shut the market in the Cistern and bring out the ledger"
said = "I have been for sale in that place. Go down. I will tell you his face."
said_done = "A judge. Bought by the head, for a house that needs servants. Whose house?"

[quest.mi_h4]
name = "Are you the relief"
do = "Relieve the last governor of the dead city"
said = "He asks everybody the same thing. Nobody has ever said yes."
said_done = "Relieved. He stood up, and saluted, and lay down. I wrote it on the wax."

[quest.mi_h5]
name = "The Pen"
do = "Put down the steward of the Prefect's House"
said = "A judge of my kindred went missing in 1089. I would like to stop not speaking of him."
said_done = "His hand. I taught him that hand. Read it to me. I will stand witness to it."

[quest.mi_t1]
name = "The arm of a senator"
do = "Take the marble arm back to the statue it came from"
said = "It was only stone when I broke the arm off. It has stood outside my door for a week."
said_done = "It climbed up by itself? Then I burn field-stone from now on."

[quest.mi_t2]
name = "Twelve jars"
do = "Carry oil up the scaffold to the bronze giant's joints"
said = "Oil for a statue? I have heard stranger. Twelve jars. You pay for breakage."
said_done = "It did not walk? Then I have sold peace by the jar. I should charge more."

[quest.mi_t3]
name = "Gold of full weight"
do = "Bring the envoy the stone he wants from the Street of Tombs"
said = "A small stone. Nobody is using it. I pay in gold of full weight."
said_done = "A copy. Cleverer than the stone. You should have been born in the City."

[quest.mi_t4]
name = "A name for the one who cries"
do = "Find the name of the woman who screams in the Baths"
said = "She is a soul in pain, in my camp's hearing. I have prayed. It needs something else."
said_done = "You said her name. That was all. Eight hundred years, for want of a name."

[quest.mi_t5]
name = "Eleven and me"
do = "Hear the apprentice out about his class of twelve"
said = "We are eleven and me. No. We are twelve. I must stop counting it that way."
said_done = "I will go tonight. I will stay. I do not know. Thank you for asking."

[quest.mi_t6]
name = "Bread on the tombs"
do = "Guard the offerings on the tombs until dawn"
said = "At home we feed them too. Birds do not dare. Here they dare. Stand in that door."
said_done = "All eaten by morning, and not by birds. Good. Now I sing. You listen."

[quest.mi_f1]
name = "Whose wall"
do = "Find three places where the empire built on older stone"
said = "My master said not to draw the bottom course. He did not say why. So look at it."
said_done = "The same chisel in three places. Wider than a hand. I will not show him these."

[quest.mi_f2]
name = "In the likeness"
do = "Read what the old empire wrote on the giant's base"
said = "My people built that. I had rather know why than not. Read me the back."
said_done = "They dug one up. And made this. And they also do not say what it had done."

[quest.mi_f3]
name = "It is written"
do = "Carry the chaplain's letter to the monk, and the answer"
said = "From the Making to this winter: 6,605 years. It is written. Take him that."
said_done = "Ten thousand, he says. Vile, yes, and buried for it. He will not move me on the year."
```

## 9. Materials

None is new. The Titan's top core is `core/giantbone` (SLICE-QUEENS-VALE.md 9), splinters of
the tooth; until its row is in, the list names dragonbone.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A word to an enemy | the watchword at the gate (MI-H2); a name said to a gilded mask (PM-B4); the decree and the watchword against the Appeal; a name said over a grave (MI-T4); the Prefect, released by a word | a line a character with the deed may say to an encounter before it fights: `stands_down` | the dead garrison is a fight, every night |
| A warning for a reader | the Pen | a tell shown a breath early to whoever has a deed: `warns` | the letters are worth nothing in the fight they were learned for |
| A sentence on who strikes | the Pen's Hand | a status: who strikes while under it takes the blow himself | the Hand is a silence |
| A rank | `legion_dead`; the Prefect's Advance | a creature field: `rank = 4`, bodies that keep a line, cover each other from the front, and are taken from the end | four spearmen |
| A blow that is shared | the Prefect's Tenth | a falloff: `"shared"`, the amount divided among all it lands on | standing together is wrong, as it is everywhere else |
| A boss one climbs | the Titan | a body that is ground once it kneels, and a room inside it that an encounter opens | the hoops stand in the street |
| A count the server keeps | Zeravac's waking, by the Arena's bouts | a number many characters add to, and an encounter that opens at a mark | he wakes on a clock, or never |
| Ground that can be cooled | the Arena's sand over Zeravac | a volume whose status a packet of water turns off for a while | the menders have nowhere to stand |
| A carrier | `homunculus` | a body that walks to another and gives it a status on arrival: `carries` | three weak casters |
| A weak side | `walking_statue` | a creature field: damage counts only from the side of the piece it lacks | a heap of health |
| A fixed round of blows | `automaton` | a creature field: `round = [...]`, its blows in one order, always | it fights like a man |
| A light that weakens | `screamer` | a carried light, and a status on what it shines on | the cry is followed, and nothing comes of not following it |
| Under a roof | the covered stair (MI-T2); a tomb's doorway (MI-T6) | a volume where `swoop` cannot land | the harpies come down the stair |
| A ride | `orko` | a body one mounts, which carries its rider to one fixed place and drops whoever strikes it | a donkey on a road |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A reading | SLICE-QUEENS-VALE.md 10 | the decree on the stones (MI-H1); the word in the arch (MI-H2); the lead curse (MI-T4); the base of the giant (MI-F2); the charter, read to the bailiff (MI-H5) |
| `rises` | SLICE-QUEENS-VALE.md 10 | `skeleton`; the firebird |
| A choice kept | SLICE-QUEENS-VALE.md 10 | writ, watch or fight (MI-H4); all of the charter or only the names (MI-H5); the stone, sold, refused or copied (MI-T3); the apprentice (MI-T5) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the arm (MI-T1); twelve jars (MI-T2); the ledger (MI-H3); the writ and the seal (MI-H4); the letter and the dripstone (MI-F3) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the garrison by night; the feast when the dead are fed; the screamer at dusk; the Titan, which stands still if it was oiled |
| `call` | SLICE-QUEENS-VALE.md 10 | the Pen's Appeal; the Market-master's Buyers; the lookout on the arch |
| Lamps | SLICE-QUEENS-VALE.md 10 | the sand-keeper's brazier |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | Zeravac, at a quarter or when the brazier is lit; the hirelings, when the pay-chest is overturned |
| One who does not strike first | SLICE-QUEENS-VALE.md 10 | the automatons at the camp's gate; the Prefect; the garrison, until an armed man crosses the line |
| Water that rises and falls | SLICE-SALTMARSH.md 10 | the Cistern's three sluices |
| Captives | SLICE-SALTMARSH.md 10 | the chained along the pillars, who shut the sluices |
| A hand unseen | SLICE-SALTMARSH.md 10 | the firebird's feather |
| A table paid without a death | SLICE-SALTMARSH.md 10 | Zeravac; the Titan, which stops and is not broken |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | the Prefect's watch; the offerings until the cocks crow (MI-T6); the brazier |
| Blows that do not count | SLICE-QUARRY-HILLS.md 10 | the statues, which turn blades |
| Ground that does something | SLICE-QUARRY-HILLS.md 10 | the warm sand |
| A cart that is walked | SLICE-QUARRY-HILLS.md 10 | the statue that walks beside its arm (MI-T1); twelve carriers on the scaffold (MI-T2) |
| A spot a boss walks to | SLICE-QUARRY-HILLS.md 10 | the Titan, which walks to where the harbour was |

A word to an enemy is the land's rule: the dead city is held by a decree, and almost every
fight in it has a sentence that ends it. A reading, which the Vale needed first, is its
other half.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A small body | `homunculus` | a built body, drawn to scale |
| A flyer that lands | `harpy`, `firebird` | the body's own mannequin |
| A body with no legs | `horned_viper` | the body's own mannequin |
| A body of its own | `skeleton` | the body's own mannequin |
| The four-legged rig | `bronze_lion`, `orko` | the body's own mannequin |
| A made giant in four bodies | `titan_foot`, `titan`, `titan_hoops` | the body's own mannequin |
| A shapeless body | `ember_elemental` | the body's own mannequin |
| A dragon whole | `zeravac`, `zeravac_claw`, `zeravac_tail` | nothing: it needs it |
| 9 looks on built rigs | `legion_dead`, `apprentice`, `walking_statue`, `screamer`, `automaton`, `paymaster`, `market_master`, `hand_pen`, `prefect` | the built bodies named in the rows |
| 9 faces | the people | the six townspeople that are built |
| Props | boundary stones, a lead curse, a marble arm, twelve jars and a scaffold, cages and three sluice wheels, a ledger, a writ, a seal ring, a charter, a brazier, a feather | none |
| The map | a street from a gate to a dead harbour, a forum, baths, a cistern on three levels, a house with cellars, a street of tombs, an aqueduct, a camp outside the stones | the Arena, which is built |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 257 strings, each under its key, against `assets/words/lint.toml` as it stands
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

| File | What | Why |
|---|---|---|
| QUESTS.md | QV-T5's steps: the old queen's epitaph reads mother of orphans, keeper of widows | the director's correction from the research: the other wording was a guess |

BESTIARY.md's `apprentice` and `homunculus` are kinds that differ by element from one to the
next. Each is one row here. A builder who wants the others copies the row and changes one
line.
