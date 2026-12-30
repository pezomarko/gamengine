# The Ponor sheet (story content 13, v0)

Every row a builder would add to make the Ponor playable, in the engine's own formats, as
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
| Places | 21 words rows | a map of the gorge and of what is under it, of which nothing is built |
| Creatures | 36 kinds at their posts: 0 built, 7 from earlier sheets, 29 new rows | the looks of section 11 |
| Bosses | 11 | the rules of section 10 |
| New abilities | 8 rows, 8 of which load today | the verbs of section 10 |
| People | 11 rows and their words | the quest table |
| Quests | 20 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 203 bodies at 37 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. One quest here has Gvozd's letters:
GV-C1, the descent for the crown, is given by the king and done at the foot of the Pit.

## 2. The walk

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

## 3. Places

Nineteen places of the land and two in Pomer. Nothing of this land is in the words table.
The well and the king's hall are there already, or on an earlier sheet.

```toml
[place.the_ponor]
name = "The Ponor"
the = "the Ponor"
line = "A gorge of green water and mills. The whole river drops into a hole and is gone."

[place.slapovi]
name = "Slapovi"
the = "Slapovi"
line = "The mills at the falls. Three millers, and one day a year that is owed."

[place.highest_mill]
name = "Highest Mill"
the = "the highest mill"
line = "Dragomir's mill. His daughter is a statue in the garden above the Maze."

[place.lowest_mill]
name = "Lowest Mill"
the = "the lowest mill"
line = "Something cries under its wheel at dusk. It is small."

[place.hanging_bridge]
name = "Hanging Bridge"
the = "the Hanging Bridge"
line = "Forty planks over the gorge. Harpies have two of its ropes for a nest."

[place.hermits_cave]
name = "Hermit's Cave"
the = "the Hermit's Cave"
line = "A cave above the gorge, with bees. The Hermit has seen the Lame One."

[place.hermits_path]
name = "Hermit's Path"
the = "the Hermit's path"
line = "The path up to the cave. Under one flat stone a snake wears a gold crown."

[place.dragon_pools]
name = "Dragon Pools"
the = "the Dragon Pools"
line = "Pools down the gorge, each with white blind newts. Their mother counts them."

[place.deepest_cave]
name = "Deepest Cave"
the = "the deepest cave"
line = "The last of the pools, underground. The mother of the pools is black, and sees."

[place.statue_garden]
name = "Statue Garden"
the = "the Statue Garden"
line = "A garden above the Maze. Every statue in it was somebody."

[place.maze_door]
name = "Maze's Outer Door"
the = "the Maze's outer door"
line = "The way into the Maze. A bull-head keeps it, and would rather talk."

[place.the_maze]
name = "The Maze"
the = "the Maze"
line = "The cellar of a buried house, with men's corridors cut through it."

[place.round_hall]
name = "Round Hall"
the = "the round hall"
line = "The middle of the Maze. Twelve doors, and Muhlo's stone at the centre."

[place.the_mouth]
name = "The Mouth"
the = "the Mouth"
line = "The hole the river falls into. Blind folk live on its ledges."

[place.hall_of_ice]
name = "Hall of Ice"
the = "the hall of ice"
line = "Cold water under the fall. The river comes down to the frost dragon here."

[place.pit_stair]
name = "Pit's Stair"
the = "the Pit's stair"
line = "The stair down from the Maze. Three heads keep it, and one is always awake."

[place.chain_hall]
name = "Chain Hall"
the = "the Chain Hall"
line = "Walls hung with people who signed for small things. Every link is a name."

[place.pits_mouth]
name = "Pit's Mouth"
the = "the Pit's Mouth"
line = "The foot of the stair, where bargains are witnessed. Offer nothing here."

[place.the_sump]
name = "The Sump"
the = "the Sump"
line = "Where the mud of this country drained. Men of mud stand on its slope."

[place.lapcani_hall]
name = "Lapcani Hall"
the = "the hall of the Lapcani"
line = "A hall in Pomer with its shutters closed. Its kindred is living something down."

[place.bishops_church]
name = "Bishop's Church"
the = "the bishop's church"
line = "The bishop's church in Pomer. The archdeacon stands at his elbow."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the Hanging Bridge, the nest | `nest` | `harpy` × 4 | any | PO-S1: fought from the bridge-house door |
| the far end of the bridge | `far_end` | `hell_hound` × 2, `imp` × 3 | any | they wait for whoever owes the Pit |
| the Dragon Pools, the upper pools | `pools` | `dragon_spawn` × 5 | any | PO-T2: not killed |
| the same, the middle pools | `pools#2` | `dragon_spawn` × 5 | any | PO-T2 |
| the same, the lower pools | `pools#3` | `dragon_spawn` × 5 | any | PO-T2 |
| the upper ledges of the pools | `ledges` | `drake_water` × 2 | any | no quest |
| the lowest pool, where the river slows | `slow_water` | `hydra` × 3 | any | no quest |
| the deepest cave | `oniksa` | `pool_mother` × 1 | unless the party came dry | PO-T2 |
| the same, when she calls | `brood` | `dragon_spawn` × 8 | her Brood | each one killed now counts too |
| the Hermit's path, under a flat stone | `flat_stone` | `old_serpent` × 1 | any | not the Serpent King, who is a person |
| the spray of the Mouth | `spray` | `rime_elemental` × 2 | winter | no quest |
| the Statue Garden, the warm ground | `warm_ground` | `basilisk` × 1, `horned_viper` × 3 | any | PO-S3 |
| the same, among the statues | `statues` | `medusa` × 2 | any | PO-S3 |
| the inner court | `ljutica` | `medusa_queen` × 1 | unless she is given a mirror | PO-S3 |
| the same, at the half | `daughters` | `medusa` × 2 | when she is at half | her Daughters |
| the approach to the Maze | `approach` | `cave_folk` × 5, `evil_eye` × 1 | any | PO-S4 |
| the first turnings | `turnings` | `cave_stalker` × 3 | any | PO-S4: they drop on the last in line |
| the dry wells | `wells` | `cave_spider` × 2 | any | a web closes the gallery |
| the upper ring | `upper_ring` | `pale_archer` × 3 | any | PO-S4 |
| the inner gates, the first | `gate` | `minotaur` × 1 | any | PO-S4 |
| the same, the second | `gate#2` | `minotaur` × 1 | any | PO-S5 |
| the middle ring | `manticore` | `manticore` × 1 | unless it was shown the thread | PO-S4 |
| the round hall, and all the Maze | `lord` | `lord_of_maze` × 1 | from the first word of the oath | PO-S5 |
| the galleries under the Maze | `galleries` | `horned_demon` × 3 | any | PO-H2 |
| the ledges of the Mouth | `blind_folk` | `cave_folk` × 5 | any | PO-T4: traded with, not fought |
| the same, lower | `mouth_imps` | `imp` × 3 | any | PO-F1 |
| the hall of ice | `studen` | `studen` × 1, `studen_claw` × 2, `studen_tail` × 1, `ice_dam` × 1 | unless the cold day was kept | Studen: PO-T1 |
| the Pit's stair | `hound` | `three_heads` × 3 | unless it was given the cake | PO-H2 |
| the same, when a head howls | `howl` | `imp` × 3 | if the howl is not broken | PO-H2 |
| the furnace hall | `furnace_hall` | `fire_fiend` × 2, `horned_demon` × 2 | any | PO-H2 |
| the Chain Hall | `zeron` | `tormentor` × 1 | any | PO-H2 |
| the same, a name read | `ledger` | `chained` × 1 | each time he reads a name | not to be killed |
| the foot of the stair | `manorot` | `prince_of_fiends` × 1 | any | PO-H3 |
| the Pit's Mouth | `witness` | `hand_witness` × 1, `witness_face` × 1 | after PO-H3 | PO-H4 |
| the same, for twelve | `lame_one` | `lame_one` × 1 | for the crown | GV-C1 |
| the Sump, inside the braziers | `cast` | `scraper` × 4 | any | PO-F2 |
| the Sump, the slope | `slope` | `mud_man` × 99 | for any light | PO-F1, PO-F2: the Ninety-nine |

By kind: `mud_man` 99, `dragon_spawn` 23, `cave_folk` 10, `imp` 9, `horned_demon` 5, `harpy`
4, `medusa` 4, `scraper` 4, `hydra` 3, `horned_viper` 3, `cave_stalker` 3, `pale_archer` 3,
`three_heads` 3, `hell_hound` 2, `drake_water` 2, `rime_elemental` 2, `cave_spider` 2,
`minotaur` 2, `studen_claw` 2, `fire_fiend` 2, `pool_mother` 1, `old_serpent` 1, `basilisk` 1,
`medusa_queen` 1, `evil_eye` 1, `manticore` 1, `lord_of_maze` 1, `studen` 1, `studen_tail` 1,
`ice_dam` 1, `tormentor` 1, `chained` 1, `prince_of_fiends` 1, `hand_witness` 1,
`witness_face` 1, `lame_one` 1.

`harpy`, `horned_viper` and `basilisk` are rows of SLICE-MIRINE.md and SLICE-QUARRY-HILLS.md;
`cave_folk` is SLICE-QUARRY-HILLS.md's; `pale_archer` and `rime_elemental` are
SLICE-PERUNS-BROW.md's; `mud_man` is SLICE-QUEENS-VALE.md's. The slope of the Sump has
hundreds: ninety-nine is the name, and as many as stand up at once.

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `harpy` | SLICE-MIRINE.md 4 |
| `rime_elemental` | SLICE-PERUNS-BROW.md 4 |
| `basilisk` | SLICE-QUARRY-HILLS.md 4 |
| `horned_viper` | SLICE-MIRINE.md 4 |
| `cave_folk` | SLICE-QUARRY-HILLS.md 4 |
| `pale_archer` | SLICE-PERUNS-BROW.md 4 |
| `mud_man` | SLICE-QUEENS-VALE.md 4 |

29 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `dragon_spawn`: `claw` added as the second blow the table wants.
- `old_serpent`: `claw` added as the second blow the table wants.
- `evil_eye`: `kick` added as the second blow the table wants.
- `cave_spider`: `claw` added as the second blow the table wants.
- `minotaur`: `kick` added as the second blow the table wants.
- `horned_demon`: `kick` added as the second blow the table wants.
- `fire_fiend`: BESTIARY.md names no weapon blow: `fire_blow` is the nearest.
- `scraper`: `kick` added as the second blow the table wants.

Four rows have no entry in BESTIARY.md: `ice_dam` and `witness_face`, which BOSSES.md says
are bodies, `chained`, who are people of this land and are not killed, and `drake_water`,
the Ponor's drake. Studen is every great dragon's four bodies in three rows. The Three-headed
Hound is three of `three_heads`, and no head carries its table. The Ninety-nine have no row:
they are `mud_man`, and an event (section 5). `hydra` is the gorge's, three heads of it.
`dragon_spawn` is named Dragon's Young: the table's lint refuses the other word in any
string, and BESTIARY.md's heading now says the same. `evil_eye` goes with the pack at the
approach: BESTIARY.md puts it with any large pack of cave-folk.

```toml
[[creature]]
key = "hell_hound"
name = "Hell-hound"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["fire"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 150
might = 1.0
primary = "bite"
secondary = "flame_burst"
actives = ["leap"]
sight = 500
leash = 800
respawn_s = 600
# prefers = "who runs"                 # it runs down whoever runs (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "imp"
name = "Imp"
model = "venomer"            # a stand-in until it has a look of its own
scale = 0.6
frame = "caster"
aspects = ["fire", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 16, spr = 12 }
health = 40
might = 1.0
primary = "firebolt"
secondary = "fire_blow"
actives = ["blink"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "dragon_spawn"
name = "Dragon's Young"
scale = 0.6
frame = "infiltrator"              # no model: four legs, small body, a new rig (section 11)
aspects = ["water"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 40
might = 1.0
primary = "bite"
secondary = "claw"
sight = 700
leash = 500
respawn_s = 600
# senses = "water"                    # blind: out of the water, they do not know you are there (section 10)
# each one killed is entered against the party, and their mother names the number (SLICE-PERUNS-BROW.md 10)

[[creature]]
key = "drake_water"
name = "Frost Drake"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["water"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 150
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["chill_wave", "tail_sweep"]
sight = 500
leash = 800
respawn_s = 600
# BESTIARY.md: the land's element. Here it is the frost's, as Studen is, and its cone is `chill_wave`

[[creature]]
key = "hydra"
name = "Pool Hydra"
frame = "colossus"              # no model: a neck and a head, the rig of SLICE-SALTMARSH.md 11
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 500
might = 2.0
primary = "bite"
secondary = "water_blow"
actives = ["venom_bolt", "tail_sweep"]
sight = 500
leash = 700
still = true
respawn_s = 600
# rises = { after_s = 10, unless = ["burn"], double = true }    # as the Marsh Hydra's heads (SLICE-SALTMARSH.md 4)

[[creature]]
key = "pool_mother"
name = "Oniksa"
frame = "colossus"              # no model: a serpent with four legs, a new rig (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3600
might = 2.2
stagger_threshold = 400
primary = "bite"
secondary = "water_blow"
actives = ["chill_wave", "tail_sweep", "murk", "grasp"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# strength = "her young killed on the way down"    # she names the number first (SLICE-PERUNS-BROW.md 10)
# stands_down = "a party that came dry"    # PO-T2: she asks who taught them, and says where the river goes
# the Lash is `tail_sweep`, the Silt is `murk`, and the Under is `grasp`
[creature.loot]
components = 4
standard = ["core/bronze", "frame/oak", "catalyst/rime", "gem/quartz"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/rime", "gem/opal"]
coin = 3

[[creature]]
key = "old_serpent"
name = "Old Serpent"
frame = "infiltrator"              # no model: serpent, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 8, agi = 18, con = 7, int = 10, spr = 6 }
health = 200
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["venom_bolt", "grasp"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "medusa"
name = "Medusa"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["ground", "grass"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 420
might = 1.3
primary = "bow"
secondary = "venom_thorn"
actives = ["stone_gaze"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "medusa_queen"
name = "Ljutica"
frame = "caster"              # no model: a serpent with a woman's upper body, the rig of SLICE-UNSWORN-SHORE.md 11
aspects = ["ground"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 3500
might = 2.2
stagger_threshold = 400
primary = "bow"
secondary = "ground_blow"
actives = ["stone_gaze", "deadeye", "slip"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# stands_down = "a mirror"             # PO-S3: she looks, and is stone, and the statue nearest her wakes (SLICE-MIRINE.md 10)
# the Look is `stone_gaze`, the Arrow is `deadeye`, and Unseen is `slip`
[creature.loot]
components = 4
standard = ["core/bronze", "frame/yew", "catalyst/basalt", "gem/garnet"]
top = ["core/steel", "frame/yew", "catalyst/basalt", "gem/opal"]
coin = 3

[[creature]]
key = "evil_eye"
name = "Evil Eye"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 18, spr = 14 }
health = 130
might = 1.0
primary = "shadow_dart"
secondary = "kick"
actives = ["ill_look"]
sight = 800
leash = 600
respawn_s = 600
# the eye sees where the pole points: stagger the bearer and the look swings away

[[creature]]
key = "cave_stalker"
name = "Cave Stalker"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["ground"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 50
might = 1.0
primary = "backstab"
secondary = "dagger"
actives = ["slip"]
sight = 700
leash = 500
respawn_s = 600
# drops = true                         # it hangs from the roof and falls on the last in line: a perch (SLICE-QUARRY-HILLS.md 10)

[[creature]]
key = "cave_spider"
name = "Cave Spider"
frame = "infiltrator"              # no model: many legs, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 120
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["leap", "snare"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "minotaur"
name = "Minotaur"
model = "warden"            # a stand-in until it has a look of its own
scale = 2.0
frame = "colossus"
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1700
might = 2.0
primary = "greataxe"
secondary = "kick"
actives = ["charge", "bellow", "earthshaker"]
sight = 500
leash = 700
respawn_s = 600
# he needs a straight run: at a corner `charge` has no lane

[[creature]]
key = "manticore"
name = "Manticore"
frame = "striker"              # no model: four legs, wings, a new rig (section 11)
aspects = ["grass", "fire"]
attributes = { str = 17, agi = 17, con = 10, int = 6, spr = 6 }
health = 3300
might = 2.2
stagger_threshold = 400
primary = "bite"
secondary = "claw"
actives = ["spines", "leap", "three_rows"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# follows = "the thread"               # shown it, it follows the thread out, past Karn (SLICE-QUEENS-VALE.md 10)
# the Pounce is `leap`
[creature.loot]
components = 4
standard = ["core/iron", "frame/yew", "catalyst/umbra", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/umbra", "gem/garnet"]
coin = 3

[[creature]]
key = "lord_of_maze"
name = "Lord of the Maze"
model = "warden"            # a stand-in until it has a look of its own
scale = 2.0
frame = "colossus"
aspects = ["ground", "fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "greataxe"
secondary = "ground_blow"
actives = ["trample", "rockfall", "roar", "earthshaker"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# roams = "the_maze"                   # he has no post: his bellow tells where he is (section 10)
# stops_on = "the stone speaks"        # he can be finished then, or left sitting by it (SLICE-SALTMARSH.md 10)
# the table is paid only if he was finished
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/basalt", "gem/garnet"]
top = ["core/steel", "frame/ironwood", "catalyst/basalt", "gem/opal"]
coin = 5

[[creature]]
key = "horned_demon"
name = "Horned Demon"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["fire", "ground"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 200
might = 1.0
primary = "greataxe"
secondary = "kick"
actives = ["charge", "tiger_roar"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "studen"
name = "Studen"
frame = "colossus"              # no model: a dragon, the rig of SLICE-MIRINE.md 11
aspects = ["water", "air"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "water_blow"
actives = ["gust", "breath_water", "ice_fall", "frost_nova"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# yields = { at = 0.25 }               # a dragon is beaten, not killed
# chill = { stacks = 3, then = "root" }    # his cold comes in layers, and the third freezes (section 10)
# the Still Water is `frost_nova`; the wings' Gust is air's, so this body has both elements
# BOSSES.md gives a great dragon's top list only: the standard list here is a step below it
[creature.loot]
components = 4
standard = ["core/steel", "frame/ironwood", "catalyst/rime", "gem/garnet"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/rime", "gem/opal"]
coin = 5

[[creature]]
key = "studen_claw"
name = "Studen's Claw"
frame = "colossus"              # no model: a dragon's foreleg
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "claw"
secondary = "water_blow"
actives = ["chill_wave"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "studen_tail"
name = "Studen's Tail"
frame = "colossus"              # no model: a dragon's tail
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "water_blow"
secondary = "chill_wave"
actives = ["tail_sweep"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "ice_dam"
name = "Ice Dam"
frame = "colossus"              # no model: a frozen fall, a thing of the map with health (section 11)
aspects = ["water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1500
might = 1.0
primary = "water_blow"
secondary = "kick"
sight = 0
leash = 0
still = true
respawn_s = 600
# rises = { on = "The Fall Stops" }      # it is there only when he has breathed on the fall
# it does not fight: the two blows are the table's, and with no sight it never uses them

[[creature]]
key = "three_heads"
name = "Hound's Head"
frame = "colossus"              # no model: three heads on four legs, a new rig (section 11)
aspects = ["fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 600
might = 2.0
stagger_threshold = 400
primary = "bite"
secondary = "flame_burst"
actives = ["howl"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# sleeps_when = { stagger = "all three", within_ms = 3000 }    # together, or not at all (section 10)
# the table is the fight's, paid if it was killed (SLICE-UNSWORN-SHORE.md 10):
# loot = { components = 3, standard = ["core/iron", "frame/ash", "catalyst/ember"],
#          top = ["core/steel", "frame/ash", "catalyst/ember"], coin = 2 }

[[creature]]
key = "fire_fiend"
name = "Fire Fiend"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["fire"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 400
might = 1.3
primary = "fire_blow"
secondary = "flame_burst"
actives = ["fireball", "sea_fire"]
sight = 800
leash = 600
respawn_s = 600
# mends = { per_s = 40, from = "fire" }    # it drinks from the fires round it: put those out first (SLICE-QUARRY-HILLS.md 10)

[[creature]]
key = "tormentor"
name = "Zeron"
model = "yard_master"            # a stand-in until it has a look of its own
holds = ""
frame = "striker"
aspects = ["fire"]
attributes = { str = 16, agi = 16, con = 10, int = 6, spr = 6 }
health = 1500
might = 1.9
stagger_threshold = 400
primary = "fire_blow"
secondary = "flame_burst"
actives = ["hot_chain", "whirlwind", "overhead"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# a pillar between him and the one he looks at takes the chain, and he is held (SLICE-PERUNS-BROW.md 10)
# the Ledger is `call`: one of `chained`, loosed at you (SLICE-QUEENS-VALE.md 10)
[creature.loot]
components = 3
standard = ["core/iron", "frame/ash", "catalyst/ember"]
top = ["core/steel", "frame/ironwood", "catalyst/ember"]
coin = 2

[[creature]]
key = "chained"
name = "One of the Chained"
model = "yard_master"            # a stand-in until it has a look of its own
holds = ""
frame = "striker"
aspects = []
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 120
might = 1.0
primary = "fists"
secondary = "kick"
sight = 500
leash = 800
respawn_s = 600
# yields = { at = 0.5, to = "the wall" }    # knocked down, it goes back; it cannot be killed (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "prince_of_fiends"
name = "Manorot"
scale = 2.0
frame = "colossus"              # no model: wings, big body, a new rig (section 11)
aspects = ["fire", "ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3800
might = 2.2
stagger_threshold = 400
primary = "fire_blow"
secondary = "ground_blow"
actives = ["trample", "earthshaker", "burning_seal", "fireball"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# gifts = ["wounds closed", "a blow doubled"]    # one on the ground for each of you, and each is real (section 10)
# the Call turns whoever took one, for a count; the Tusks are `trample` and the Wings `earthshaker`
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/ember", "gem/garnet"]
top = ["core/steel", "frame/ironwood", "catalyst/ember", "gem/opal"]
coin = 3

[[creature]]
key = "hand_witness"
name = "The Witness"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["ground"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 3400
might = 2.2
stagger_threshold = 400
primary = "staff"
secondary = "staff_sweep"
actives = ["ill_look", "crown_cold", "whirlwind"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# drops = "witness_face"               # staggered while the arm is up, he drops it: two bodies that part (SLICE-QUARRY-HILLS.md 10)
# blind without it, he swings at sound: `whirlwind` (SLICE-QUEENS-VALE.md 10)
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/basalt", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/basalt", "gem/garnet"]
coin = 3

[[creature]]
key = "witness_face"
name = "The Witness's Face"
frame = "caster"              # no model: a face in a golden hand, a thing carried (section 11)
aspects = ["ground"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 600
might = 1.0
stagger_threshold = 400
primary = "ground_blow"
secondary = "kick"
actives = ["ill_look"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# carried = true                       # it can be picked up and turned to the wall (SLICE-QUEENS-VALE.md 10)
# it has no hands: the two blows are the table's, and it never uses them

[[creature]]
key = "lame_one"
name = "The Lame One"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["fire", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 18 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "staff"
secondary = "flame_burst"
actives = ["gust", "overhead", "fireball", "whirlwind"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# says = true                          # he says each blow before he makes it, in words (SLICE-QUARRY-HILLS.md 10)
# offers = ["gifts", "the fallen stood up", "the crown"]    # he can take nothing that was not offered (section 10)
# refused three times, he fights in earnest: fire, wind and a stick, at a limp
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/ember", "gem/garnet"]
top = ["core/steel", "frame/ironwood", "catalyst/ember", "gem/opal"]
coin = 5

[[creature]]
key = "scraper"
name = "Scraper"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["ground"]
attributes = { str = 6, agi = 8, con = 8, int = 18, spr = 14 }
health = 90
might = 1.0
primary = "stone_throw"
secondary = "kick"
actives = ["slip", "unsaying"]
sight = 800
leash = 600
respawn_s = 600
# they work inside a ring of braziers, which dries whatever comes near
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Five are written here, since the row has no entry there
or is one body of several: `studen_claw`, `studen_tail`, `ice_dam`, `chained`, `witness_face`.

```toml
[creature.hell_hound]
name = "Hell-hound"
a = "a hell-hound"
line = "Black, hot and patient. It runs down whoever runs."
tip = "Do not run. Brace when it leaps and it lands badly."

[creature.imp]
name = "Imp"
a = "an imp"
line = "A small fiend that throws fire and is elsewhere when you swing."
tip = "It blinks away from the nearest blade. Come at it from two sides."

[creature.dragon_spawn]
name = "Dragon's Young"
a = "a dragon's young"
line = "The dragon's young: white, blind, as long as your arm. They feel you wade."
tip = "They are blind. Stay out of the water and they do not know you are there."

[creature.drake_water]
name = "Frost Drake"
a = "a frost drake"
line = "A young dragon, wingless yet. Breath in front, tail behind."
tip = "Stand at its side. The front burns and the back knocks you down."

[creature.hydra]
name = "Pool Hydra"
a = "a head of the pool hydra"
line = "Three heads now. Cut one and count again."
tip = "Burn the stump as the head falls, or two grow where one was."

[creature.pool_mother]
name = "Oniksa"
a = "Oniksa"
line = "Oniksa, mother of the pools. Her young are white and blind. She is neither."
tip = "She counts her young. Every one you killed on the way down, she knows."

[creature.old_serpent]
name = "Old Serpent"
a = "an old serpent"
line = "A snake nobody has seen for a hundred years. It is growing legs."
tip = "When it coils someone, stagger it. It lets go for nothing else."

[creature.medusa]
name = "Medusa"
a = "a medusa"
line = "Snakes for hair and a bow. The snakes rise just before she looks."
tip = "When the snakes rise, get behind a statue. Stone cannot be turned to stone."

[creature.medusa_queen]
name = "Ljutica"
a = "Ljutica"
line = "Ljutica, queen of the garden. Every statue here was looking at her."
tip = "Do not look for her. Look for her shadow on the ground."

[creature.evil_eye]
name = "Evil Eye"
a = "an evil eye"
line = "A blind elder carrying one great eye in a cage. The eye does the looking."
tip = "The eye sees where the pole points. Stagger the bearer and it looks away."

[creature.cave_stalker]
name = "Cave Stalker"
a = "a cave stalker"
line = "Hangs from the roof of a low gallery and drops on the last in line."
tip = "Dust falls before it does. Step aside and it lands badly."

[creature.cave_spider]
name = "Cave Spider"
a = "a cave spider"
line = "A spider the size of a sheep. What its web holds, it eats first."
tip = "Cut your friend out of the web at once. It goes for who is stuck."

[creature.minotaur]
name = "Minotaur"
a = "a minotaur"
line = "A bull's head on a giant's shoulders. He knows every turning."
tip = "He needs a straight run. Fight him at a corner and he cannot charge."

[creature.manticore]
name = "Manticore"
a = "the Manticore"
line = "A lion's body, a man's face, a tail that throws spines. It talks as it kills."
tip = "The tail throws at the farthest of you. Stand close and it has only teeth."

[creature.lord_of_maze]
name = "Lord of the Maze"
a = "the Lord of the Maze"
line = "The lord of the bull-heads. He holds the stone at the middle of the Maze."
tip = "His bellow tells you where he is. When it stops, he is behind you."

[creature.horned_demon]
name = "Horned Demon"
a = "a horned demon"
line = "Horns, hooves and a brand that glows before it runs at you."
tip = "Stand before a wall and step aside. It cannot turn once it runs."

[creature.studen]
name = "Studen"
a = "Studen"
line = "The frost dragon under the Mouth. The falls freeze where he breathes."
tip = "Three layers of his cold and you are ice. Stand in the mist and they thaw."

[creature.studen_claw]
name = "Studen's Claw"
a = "a claw of Studen"
line = "A foreleg of the frost dragon, in the cold water under the fall."
tip = "When the foot lifts, step back. Stand in the mist."

[creature.studen_tail]
name = "Studen's Tail"
a = "the tail of Studen"
line = "The tail of the frost dragon. It guards his back."
tip = "When the tail coils, do not stand behind him."

[creature.ice_dam]
name = "Ice Dam"
a = "the ice dam"
line = "The waterfall, frozen where he breathed on it. No mist comes off it."
tip = "Break it. Without the fall there is no mist, and no thaw."

[creature.three_heads]
name = "Hound's Head"
a = "a head of the three-headed hound"
line = "Three heads on the stair down. One of them is always awake."
tip = "Stagger all three heads together and it sleeps. One at a time does nothing."

[creature.fire_fiend]
name = "Fire Fiend"
a = "a fire fiend"
line = "A fiend made of forge-fire. Where it walks, the ground burns."
tip = "Put out the fires round it first. It drinks from them."

[creature.tormentor]
name = "Zeron"
a = "Zeron"
line = "Keeper of those who signed. His chain is hot and long."
tip = "Keep a pillar between him and your healer. A wrapped chain holds him."

[creature.chained]
name = "One of the Chained"
a = "one of the chained"
line = "One of this land, who signed for a small thing. He is loosed at you, and weeps."
tip = "Knock him down and he goes back to the wall. He is not to be killed."

[creature.prince_of_fiends]
name = "Manorot"
a = "Manorot"
line = "A lord of the Pit. He offers each of you one thing, and means it."
tip = "Whoever takes his offer fights for him. Refuse, and tell the others to."

[creature.hand_witness]
name = "The Witness"
a = "the Witness"
line = "Vitomisl. He stood witness to the bargain, and he took the crown."
tip = "He carries his face in his hands. Make him drop it."

[creature.witness_face]
name = "The Witness's Face"
a = "the Witness's face"
line = "His own face, in a golden hand. On the ground it still looks, one way only."
tip = "Pick it up and turn it to the wall. It looks at you the whole time."

[creature.lame_one]
name = "The Lame One"
a = "the Lame One"
line = "He limps, he is courteous, and everything he says is true."
tip = "He can take nothing that was not offered. Offer nothing."

[creature.scraper]
name = "Scraper"
a = "a scraper"
line = "Scrapes names off stone. What he unsays, you cannot do for a while."
tip = "Break his chant with a kick or a spark. Watch his lips, not his hands."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 Oniksa

Rank VI, for several, a fight or none: one body in the deepest cave, as strong as the count of
her young that the party killed on the way down.

| Blow | Built as | Waits for |
|---|---|---|
| Lash | `tail_sweep` (SLICE-QUARRY-HILLS.md 6) | the wave, and the stones to stand on |
| Silt | `murk` (SLICE-QUEENS-VALE.md 6) | the black water, which is the client's |
| Brood | the post `brood` | `call` (SLICE-QUEENS-VALE.md 10), and the count going on |
| Under | `grasp` (SLICE-QUEENS-VALE.md 6) | nothing |

The count is strength set before the fight (SLICE-PERUNS-BROW.md 10), kept against a party.

### 5.2 Studen

Rank VII, for many, a great dragon: head, two claws and tail, in a hall of ice under the fall.
He is not fought in a year when the cold day was kept (PO-T1).

| Blow | Built as | Waits for |
|---|---|---|
| Ice Fall | `ice_fall` (section 6) | the several rings |
| Still Water | `frost_nova`, which is built | the pool as a named ground that sets |
| The Fall Stops | the body `ice_dam` | ground that does something (SLICE-QUARRY-HILLS.md 10): the mist of the fall, which thaws |

His cold comes in layers and the third freezes: a third layer (section 10). The rest is every
great dragon's: `breath_water`, `claw`, `tail_sweep` and `gust`.

### 5.3 Ljutica

Rank VI, for several, a fight or a mirror: one body in the inner court, and two `medusa` at
the half.

| Blow | Built as | Waits for |
|---|---|---|
| The Look | `stone_gaze` (SLICE-QUARRY-HILLS.md 6) | cover that crumbles (section 10): a statue shelters twice |
| Arrow | `deadeye`, which is built | nothing |
| Unseen | `slip`, which is built | her reflection in the pool and her shadow on the ground, which are the client's |
| Daughters | the post `daughters` | `call` (SLICE-QUEENS-VALE.md 10) |

Krasna is one of the statues, and crumbles like the rest. The mirror is a word to an enemy
(SLICE-MIRINE.md 10) with a thing carried: she looks, and is stone, and Krasna wakes.

### 5.4 The Manticore

Rank VI, for several: one body in the middle ring. It asks every party the way out.

| Blow | Built as | Waits for |
|---|---|---|
| Spines | `spines` (section 6) | the farthest of you |
| Pounce | `leap`, which is built | the brace |
| Three Rows | `three_rows` (section 6) | nothing |

Shown the thread, it follows it out: a thread laid (section 10). Then it is loose in the gorge
by the bridge, and that is a deed on the books.

### 5.5 The Lord of the Maze

Rank VII, for twelve, the Ponor's deep place: one body of 6,000 that walks the Maze. BOSSES.md
gives his blows inside the account of the middle.

| Blow | Built as | Waits for |
|---|---|---|
| Charge | `trample` (SLICE-QUARRY-HILLS.md 6) | the door that darkens first; the stone is never in the lane |
| Bring Down | `rockfall` (SLICE-QUARRY-HILLS.md 6) | the pillar |
| Lights Out | `roar` (SLICE-QUARRY-HILLS.md 6) | lamps (SLICE-QUEENS-VALE.md 10): the torches die, and are relit |
| Twelve Doors | nothing | a spot a boss walks to (SLICE-QUARRY-HILLS.md 10): out by one door and in by another |

The walk in is one that roams (section 10). The oath is a reading (SLICE-QUEENS-VALE.md 10)
said through a count (SLICE-QUARRY-HILLS.md 10) by one who may not be struck while speaking.
When the stone speaks he stops: a thing that ends a watch (SLICE-SALTMARSH.md 10).

### 5.6 The Three-headed Hound

Rank V, for a few: three heads of 600 on the stair. BOSSES.md prints no blow in bold.

| Blow | Built as | Waits for |
|---|---|---|
| One head bites | `bite` (SLICE-QUEENS-VALE.md 6) | nothing |
| One breathes fire | `flame_burst`, which is built | nothing |
| One howls | `howl` (SLICE-QUEENS-VALE.md 6), and the post `howl` | `call` (SLICE-QUEENS-VALE.md 10) |

Every head has all three until a row can be told which head it is. Staggered together, it
sleeps (section 10). The honey-cake does the same once, and is a thing carried.

### 5.7 Zeron

Rank V, for a few: one body in the Chain Hall, and the chained on its walls.

| Blow | Built as | Waits for |
|---|---|---|
| Hot Chain | `hot_chain` (section 6) | a pull (SLICE-PERUNS-BROW.md 10), and a pillar that takes the chain and holds him |
| Whirl | `whirlwind`, which is built | the safe ground inside the ring |
| The Ledger | the post `ledger` | `call` (SLICE-QUEENS-VALE.md 10) |

The ledger is burned or left: a choice kept.

### 5.8 Manorot

Rank VI, for several: one body at the foot of the stair. He begins with an offer to each of
you.

| Blow | Built as | Waits for |
|---|---|---|
| The Call | nothing | a gift that is a debt (section 10) |
| Tusks | `trample` (SLICE-QUARRY-HILLS.md 6) | nothing |
| Wings | `earthshaker`, which is built | the brace |
| Seal | `burning_seal` (section 6) | nothing |

The squad takes a gift unless told not to: the order is COMPANIONS.md's, and has to be given
before he speaks.

### 5.9 The Witness

Rank VI, for several, one of the Five Hands: a body, and the face it carries, which is a body
too.

| Blow | Built as | Waits for |
|---|---|---|
| Witness | `ill_look` (section 6) | sight: who is out of the face's sight is free of it |
| The Crown | `crown_cold` (section 6) | nothing |

Staggered while the arm is up, he drops the face: two bodies that part (SLICE-QUARRY-HILLS.md
10). The face still looks, one way only, and can be carried to the wall. Without it he swings
at sound (SLICE-QUEENS-VALE.md 10).

### 5.10 The Ninety-nine

Rank VI, for several, an event and not a kill: the post `slope` and the post `cast`. BOSSES.md
prints no blow, and nothing is paid.

| Blow | Built as | Waits for |
|---|---|---|
| The slope climbs to a light | `mud_man` at `slope` | one that follows a light (SLICE-QUEENS-VALE.md 10), for a hundred bodies |
| The braziers dry what comes near | nothing | ground that can be cooled (SLICE-MIRINE.md 10): put out with water or frost |
| The cast is broken | nothing | a choice kept (SLICE-QUEENS-VALE.md 10): it may be looked at first |

### 5.11 The Lame One

Rank VII, for twelve, act IV: one body of 6,000 at the foot of the Pit's Mouth. He makes three
offers before any blow.

| Blow | Built as | Waits for |
|---|---|---|
| The Stick | `overhead`, which is built | a line said before a blow (SLICE-QUARRY-HILLS.md 10): he says who |
| Fire | `fireball`, which is built | the same: he says where |
| The Fall | nothing | a room that turns (SLICE-QUARRY-HILLS.md 10): the ground goes, and the stair stays |

The three offers are gifts that are debts (section 10). The third ends the fight: the crown
goes up with a debt on it, and that is a choice kept for everyone.

## 6. New abilities

8 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `ill_look` | yes | sight: today it runs its time whether the look holds or not |
| `spines` | yes | the farthest: today the ring is where it looks |
| `three_rows` | yes | nothing |
| `breath_water` | yes | the cone drawn on the ground first, which is the client's |
| `ice_fall` | yes | the several rings: today one ring to a cast |
| `hot_chain` | yes | the pull: today the one it lands on is Rooted where they stand. It wants a verb, `pull` |
| `burning_seal` | yes | nothing |
| `crown_cold` | yes | nothing |

From earlier sheets, used here: `bite` (SLICE-QUEENS-VALE.md 6), `claw` (SLICE-QUEENS-VALE.md
6), `tail_sweep` (SLICE-QUARRY-HILLS.md 6), `murk` (SLICE-QUEENS-VALE.md 6), `grasp`
(SLICE-QUEENS-VALE.md 6), `stone_gaze` (SLICE-QUARRY-HILLS.md 6), `snare` (SLICE-SALTMARSH.md
6), `trample` (SLICE-QUARRY-HILLS.md 6), `rockfall` (SLICE-QUARRY-HILLS.md 6), `roar`
(SLICE-QUARRY-HILLS.md 6), `howl` (SLICE-QUEENS-VALE.md 6), `sea_fire` (SLICE-MIRINE.md 6),
`unsaying` (SLICE-QUEENS-VALE.md 6).

`breath_water` is Studen's row of `dragon_breath`. `ill_look` is the Witness's lifted face.
`hot_chain` waits for the pull that SLICE-PERUNS-BROW.md 10 names.

```toml
# A held look at one target: Weakened and Silenced.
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
  { status = "weaken", duration_ms = 6000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" },
  { status = "silence", duration_ms = 6000, magnitude = 1, target = "area" },
]
falloff = "none"
max_targets = 1
requires_los = true
exclude_actor = true

# The tail lifts: spines come down on a ring, far off.
[[ability]]
key = "spines"
name = "Spines"
slot = "active"
creature = true
cooldown_ms = 8000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 110, height = 192 } }
origin = { aim = 1000 }
delay_ms = 900
damage = { amount = 14, type = "pierce", knockback = 0, stagger = 30 }
effects = [ { status = "bleed", duration_ms = 6000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# It bites and holds: Rooted and Bleeding until it is staggered.
[[ability]]
key = "three_rows"
name = "Three Rows"
slot = "active"
creature = true
cooldown_ms = 14000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 90, arc = 60, half_height = 40, windup_ms = 500, active_ms = 80, recovery_ms = 100, damage = { amount = 12, type = "pierce", knockback = 0, stagger = 20 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30 }
[[ability.step]]
at_ms = 500
apply_status = { status = "root", duration_ms = 3000, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" }
[[ability.step]]
at_ms = 520
apply_status = { status = "bleed", duration_ms = 12000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "hit" }
[[ability.step]]
at_ms = 1500
melee_arc = { reach = 90, arc = 60, half_height = 40, windup_ms = 100, active_ms = 80, recovery_ms = 100, damage = { amount = 8, type = "pierce", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 30 }
[[ability.step]]
at_ms = 2500
melee_arc = { reach = 90, arc = 60, half_height = 40, windup_ms = 100, active_ms = 80, recovery_ms = 100, damage = { amount = 8, type = "pierce", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 30 }

# `dragon_breath` for a dragon of water. A row has one element, so the six dragons have six rows.
[[ability]]
key = "breath_water"
name = "Rime Breath"
slot = "active"
aspect = "water"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 14, type = "water", knockback = 200, stagger = 40 }
effects = [ { status = "chill", duration_ms = 4000, magnitude = 0.4, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true

# The roof cracks, and ice comes down on a ring.
[[ability]]
key = "ice_fall"
name = "Ice Fall"
slot = "active"
aspect = "water"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 130, height = 192 } }
origin = { aim = 800 }
delay_ms = 1500
damage = { amount = 22, type = "water", knockback = 0, stagger = 30 }
effects = [ { status = "chill", duration_ms = 4000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# A thrown chain: Rooted and Burning. The pull is a verb to be made (section 10).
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
  { status = { status = "root", duration_ms = 1500, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" } },
  { status = { status = "burn", duration_ms = 5000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "hit" } },
]
# pull = { to = "actor" }           # a new verb: the one it lands on is dragged to the thrower

# A ring pressed into the ground, which burns for a while.
[[ability]]
key = "burning_seal"
name = "Burning Seal"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 12000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 150, height = 192 } }
origin = { aim = 600 }
delay_ms = 1200
duration_ms = 7000
interval_ms = 1000
damage = { amount = 6, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 3000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# He reaches for where the crown was: a ring of cold round him.
[[ability]]
key = "crown_cold"
name = "The Crown"
slot = "active"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 900
[ability.step.area_effect]
shape = { cylinder = { radius = 220, height = 192 } }
origin = "self_feet"
damage = { amount = 8, type = "blunt", knockback = 0, stagger = 20 }
effects = [ { status = "chill", duration_ms = 5000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" }, { status = "slow", duration_ms = 3000, magnitude = 0.4, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true
```

### 6.1 Their words

```toml
[ability.ill_look]
name = "Ill Look"
line = "A held look at one of you: weak and silent while it lasts. Break its sight."

[ability.spines]
name = "Spines"
line = "The tail lifts, and rings are marked on the farthest of you. Move."

[ability.three_rows]
name = "Three Rows"
line = "It bites and holds. Stagger it. The wound keeps bleeding."

[ability.breath_water]
name = "Rime Breath"
line = "A cone of cold, marked first. Whoever stays in it is chilled to the bone."

[ability.ice_fall]
name = "Ice Fall"
line = "The roof cracks, and rings are marked. Get out of the rings."

[ability.hot_chain]
name = "Hot Chain"
line = "A thrown chain. It drags one of you to the thrower and leaves you burning."

[ability.burning_seal]
name = "Burning Seal"
line = "He presses a ring into the ground. The ring burns. Stay out of it."

[ability.crown_cold]
name = "The Crown"
line = "He reaches for where the crown was. A ring of cold opens round him."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Prvoslav | `prvoslav` | Slapovi | 2. Pomer: the twelve kindreds |
| Mikula | `mikula` | Hermit's Cave | 12. The Ponor |
| Dragomir | `dragomir` | Highest Mill | 12. The Ponor |
| Krasna | `krasna` | Statue Garden | 12. The Ponor |
| Hvala | `hvala` | Hanging Bridge | 12. The Ponor |
| Karn | `karn` | Maze's Outer Door | 12. The Ponor |
| The Serpent King | `serpent_king` | Hermit's Path | 12. The Ponor |
| Vida | `vida` | Well | 3. Pomer: the two clergies |
| Budislav | `budislav` | Lapcani Hall | 2. Pomer: the twelve kindreds |
| Gaudencije | `gaudencije` | Bishop's Church | 3. Pomer: the two clergies |
| King Marko | `king` | King's Hall | 1. Pomer: the king and the court |

Prvoslav and Budislav are PEOPLE.md 2's, Vida and Gaudencije are PEOPLE.md 3's, and the king
is PEOPLE.md 1's: four of the five stand in Pomer. The king's row is here because GV-C1 is
his. Krasna has a row for the day she wakes (PO-S3): until then she is a statue of the map.
Karn is a `minotaur` if it comes to a fight, which he would rather it did not.

```toml
[[creature]]
key = "prvoslav"
name = "Prvoslav"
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
role = "prvoslav"

[[creature]]
key = "mikula"
name = "Mikula"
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
role = "mikula"

[[creature]]
key = "dragomir"
name = "Dragomir"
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
role = "dragomir"

[[creature]]
key = "krasna"
name = "Krasna"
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
role = "krasna"

[[creature]]
key = "hvala"
name = "Hvala"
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
role = "hvala"

[[creature]]
key = "karn"
name = "Karn"
scale = 1.6
holds = ""
frame = "striker"              # no model: a bull's head on a big body (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "karn"

[[creature]]
key = "serpent_king"
name = "The Serpent King"
holds = ""
frame = "striker"              # no model: a snake with a small gold crown (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "serpent_king"

[[creature]]
key = "vida"
name = "Vida"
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
role = "vida"

[[creature]]
key = "budislav"
name = "Budislav"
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
role = "budislav"

[[creature]]
key = "gaudencije"
name = "Gaudencije"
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
role = "gaudencije"

[[creature]]
key = "king"
name = "King Marko"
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
role = "king"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md.

```toml
[person.prvoslav]
name = "Prvoslav"
a = "Prvoslav"
line = "Head of the Karinjani, zupan of the Ponor. He wants one quiet year."
hello = "The river goes into a hole on my land. So do my taxes."
prompt = "Talk to Prvoslav"

[person.mikula]
name = "Mikula"
a = "Mikula"
line = "The Hermit, in a cave above the gorge, with bees. He has seen the Lame One."
hello = "Offer nothing. That is all I know, and it cost me a great deal to learn."
prompt = "Talk to Mikula"

[person.dragomir]
name = "Dragomir"
a = "Dragomir"
line = "The miller of the highest mill. His daughter is a statue in the garden."
hello = "I go up at noon, when they sleep. I tell her the news. She is a good listener now."
prompt = "Talk to Dragomir"

[person.krasna]
name = "Krasna"
a = "Krasna"
line = "The miller's daughter. She was a statue, third from the fountain, one hand raised."
hello = "I heard every word he said at noon. I could not tell him so."
prompt = "Talk to Krasna"

[person.hvala]
name = "Hvala"
a = "Hvala"
line = "The keeper of the Hanging Bridge. She mends its ropes and takes no toll."
hello = "Forty planks. I laid nineteen. I do not know who laid the rest, and they do not rot."
prompt = "Talk to Hvala"

[person.karn]
name = "Karn"
a = "Karn"
line = "A bull-head at the Maze's outer door. He talks before he fights, and would rather talk."
hello = "I keep this door. I have never been through it. Tell me what is on your side."
prompt = "Talk to Karn"

[person.serpent_king]
name = "The Serpent King"
a = "the Serpent King"
line = "A snake with a small gold crown, on a flat stone on the Hermit's path."
hello = "Hold out your tongue. Now you will hear what they say."
prompt = "Talk to the Serpent King"

[person.vida]
name = "Vida"
a = "Vida"
line = "The well-woman. She gives red thread against the ill look."
hello = "The well is the Spinner's on some days and Saint Mary's on others. Ask me today."
prompt = "Talk to Vida"

[person.budislav]
name = "Budislav"
a = "Budislav"
line = "Head of the Lapcani. His kindred carries the traitor's blood by marriage."
hello = "It was a claim to the crown once. Now it is a thing people remember at table."
prompt = "Talk to Budislav"

[person.gaudencije]
name = "Gaudencije"
a = "Gaudencije"
line = "The archdeacon. He watches anybody who can do what the Sorceress can."
hello = "The law of the king in the north says there are no witches. I would like him to visit."
prompt = "Talk to Gaudencije"

[person.king]
name = "King Marko"
a = "the king"
line = "The king, a smith's son the people chose. He wants every stone speaking before spring."
hello = "I was chosen. Nobody is born to this, whatever the bishop says."
prompt = "Talk to the king"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 20 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B25 Sorceress: the man who watches | `gaudencije` | PM-B10 (Monastery Valley) | PM-B26 (The Five Churches) |
| PM-B27 Elder: nobody named it | `dragomir` | PM-B11 (The Saltmarsh) | PM-B12 (The Five Churches) |
| PO-S1 Forty planks | `hvala` | nothing | PO-S2 |
| PO-S2 News of the sky | `vida` | PO-S1 | PO-S3 |
| PO-S3 A mirror | `dragomir` | PO-S2 | PO-S4 |
| PO-S4 Which way is out | `karn` | PO-S3 | PO-S5 |
| PO-S5 The middle | `prvoslav` | PO-S4; twelve | PO-H2 |
| PO-H1 Two words | `mikula` | PM-C5 (Pomer), QV-H4 (Monastery Valley), SM-H4 (The Saltmarsh), MI-H5 (Mirine), US-H5 (The Unsworn Shore); the chamberlain has named Vitomisl | PO-H2 |
| PO-H2 Every link a name | `mikula` | PO-H1, PO-S5 | PO-H3 |
| PO-H3 One thing each | `mikula` | PO-H2 | PO-H4 |
| PO-H4 The Witness | `budislav` | PO-H3 | PM-C5 (Pomer) |
| PO-T1 The cold day | `dragomir` | nothing | none |
| PO-T2 Dry feet | `mikula` | nothing | PO-T1 |
| PO-T3 Hold out your tongue | `serpent_king` | nothing | none |
| PO-T4 Salt for the blind | `prvoslav` | Vida's red thread; a block of Solila's salt | PO-F1 |
| PO-T5 Bees in winter | `mikula` | nothing | none |
| PO-F1 Where it drained | `prvoslav` | PO-T4 | PO-F2 |
| PO-F2 Break it unread | `mikula` | PO-F1 | PO-F3 |
| PO-F3 The last stone | `mikula` | PO-F2 | QV-F4 (Monastery Valley) |
| GV-C1 The descent | `king` | FC-R4 (The Five Churches); twelve | GV-C2 (Gvozd) |

PM-B25 is a Sorceress's third step and PM-B27 an Elder's second; both are done here
(GRAPH.md 3). PO-S2, PO-H4, PM-B25 and GV-C1 are given in Pomer. GV-C1 has Gvozd's letters
because the crown is for the king to wear there; its fight is at the foot of the Pit.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b25"
giver = "gaudencije"
place = "bishops_church"
kinds = ["choose"]
needs = [["pm_b10"]]
opens = ["pm_b26"]
reward = { coin = 0 }

[[quest]]
key = "pm_b27"
giver = "dragomir"
place = "highest_mill"
kinds = ["find", "choose"]
needs = [["pm_b11"]]
opens = ["pm_b12"]
reward = { coin = 0 }

[[quest]]
key = "po_s1"
giver = "hvala"
place = "hanging_bridge"
kinds = ["hold"]
needs = []
opens = ["po_s2"]
reward = { coin = 0 }

[[quest]]
key = "po_s2"
giver = "vida"
place = "well"
kinds = ["bargain"]
needs = [["po_s1"]]
opens = ["po_s3"]
reward = { coin = 0 }

[[quest]]
key = "po_s3"
giver = "dragomir"
place = "highest_mill"
kinds = ["choose"]
needs = [["po_s2"]]
opens = ["po_s4"]
reward = { coin = 0 }

[[quest]]
key = "po_s4"
giver = "karn"
place = "maze_door"
kinds = ["fight", "choose"]
needs = [["po_s3"]]
opens = ["po_s5"]
reward = { coin = 0 }

[[quest]]
key = "po_s5"
giver = "prvoslav"
place = "slapovi"
kinds = ["fight"]
needs = [["po_s4"]]
opens = ["po_h2"]
# also: twelve
reward = { coin = 0 }

[[quest]]
key = "po_h1"
giver = "mikula"
place = "hermits_cave"
kinds = ["hear"]
needs = [["pm_c5"], ["qv_h4"], ["sm_h4"], ["mi_h5"], ["us_h5"]]
opens = ["po_h2"]
# also: the chamberlain has named Vitomisl
reward = { coin = 0 }

[[quest]]
key = "po_h2"
giver = "mikula"
place = "hermits_cave"
kinds = ["fight", "choose"]
needs = [["po_h1"], ["po_s5"]]
opens = ["po_h3"]
reward = { coin = 0 }

[[quest]]
key = "po_h3"
giver = "mikula"
place = "hermits_cave"
kinds = ["fight", "promise"]
needs = [["po_h2"]]
opens = ["po_h4"]
reward = { coin = 0 }

[[quest]]
key = "po_h4"
giver = "budislav"
place = "lapcani_hall"
kinds = ["fight", "choose"]
needs = [["po_h3"]]
opens = ["pm_c5"]
reward = { coin = 0 }

[[quest]]
key = "po_t1"
giver = "dragomir"
place = "highest_mill"
kinds = ["bargain"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "po_t2"
giver = "mikula"
place = "dragon_pools"
kinds = ["learn"]
needs = []
opens = ["po_t1"]
reward = { coin = 0 }

[[quest]]
key = "po_t3"
giver = "serpent_king"
place = "hermits_path"
kinds = ["promise"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "po_t4"
giver = "prvoslav"
place = "slapovi"
kinds = ["bargain"]
needs = []
opens = ["po_f1"]
# also: Vida's red thread; a block of Solila's salt
reward = { coin = 0 }

[[quest]]
key = "po_t5"
giver = "mikula"
place = "hermits_cave"
kinds = ["carry"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "po_f1"
giver = "prvoslav"
place = "the_mouth"
kinds = ["find"]
needs = [["po_t4"]]
opens = ["po_f2"]
reward = { coin = 0 }

[[quest]]
key = "po_f2"
giver = "mikula"
place = "the_sump"
kinds = ["hold", "choose"]
needs = [["po_f1"]]
opens = ["po_f3"]
reward = { coin = 0 }

[[quest]]
key = "po_f3"
giver = "mikula"
place = "the_sump"
kinds = ["carry"]
needs = [["po_f2"]]
opens = ["qv_f4"]
reward = { coin = 0 }

[[quest]]
key = "gv_c1"
giver = "king"
place = "kings_hall"
kinds = ["promise", "fight"]
needs = [["fc_r4"]]
opens = ["gv_c2"]
# also: twelve
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b25]
name = "Sorceress: the man who watches"
do = "Bring the archdeacon's clerk back from the Ponor"
said = "My clerk followed you south and has not come back. You see why it is you I ask."
said_done = "He writes that you prayed and the ice went. He writes a poor hand. I shall believe it."

[quest.pm_b27]
name = "Elder: nobody named it"
do = "Give a name to the one who cries under the lowest mill"
said = "It has cried under the lowest wheel since my father's day. Have you a book, mother?"
said_done = "Quiet. I had forgotten what the falls sound like by themselves. What did you call it?"

[quest.po_s1]
name = "Forty planks"
do = "Hold the Hanging Bridge while its ropes are mended"
said = "Harpies take the ropes for their nests. I take them back. Stand in that door."
said_done = "Spliced. Cross in the middle of the planks. Not mine. The old ones. They are sounder."

[quest.po_s2]
name = "News of the sky"
do = "Leave the thread's end with the keeper of the Maze's door"
said = "Thread is a promise you can hold. Do not lose the end."
said_done = "Snow. Say that again, about snow. I will hold your thread. Go in."

[quest.po_s3]
name = "A mirror"
do = "Bring the miller's daughter out of the Statue Garden"
said = "I go up at noon, when they sleep. I tell her the news. She is a good listener now."
said_done = "Krasna. Sit. Eat. Do not tell me yet. Eat first."

[quest.po_s4]
name = "Which way is out"
do = "Get past the beast in the Maze's middle ring"
said = "It has asked me, through the door. I said I did not know either. It was a good talk."
said_done = "It went past me like weather. It did not even look. I think it was happy."

[quest.po_s5]
name = "The middle"
do = "Say the oath at Muhlo's stone in the middle of the Maze"
said = "My land has a stone nobody has stood at in my lifetime. Go and stand at it."
said_done = "It spoke, and the hole in my land is quieter. I will take one quiet year. One."

[quest.po_h1]
name = "Two words"
do = "Ask the Hermit how the Pit is walked"
said = "Offer nothing. That is all I know, and it cost me a great deal to learn."
said_done = "He offered me one thing. I will not say what. I still want it."

[quest.po_h2]
name = "Every link a name"
do = "Pass the Chain Hall and decide about the ledger"
said = "You will see neighbours on those walls. They signed. Decide before you go what that means."
said_done = "You burnt it. Or you did not. Do not tell me. He will tell you what he thinks."

[quest.po_h3]
name = "One thing each"
do = "Take nothing from the prince at the foot of the stair"
said = "He will offer the mender most. He always does. Warn yours."
said_done = "Nothing? Not one of you? Then you may go lower. That was the easy one."

[quest.po_h4]
name = "The Witness"
do = "Put down the Witness at the Pit's Mouth"
said = "My brother stood witness. I have stood in a corner ever since. Bring me the end of it."
said_done = "So it should not lie in the mud. He said that? He would. It may even be true."

[quest.po_t1]
name = "The cold day"
do = "Get every mill at the falls to stop for one day"
said = "The cold day? My father kept it. One day, no wheels. I took it for an old man's idleness."
said_done = "All three. On the same day. I never thought to see them agree on the weather."

[quest.po_t2]
name = "Dry feet"
do = "Cross the Dragon Pools without killing one of the young"
said = "Stay out of the water. Kill nothing white. She counts."
said_done = "She spoke to you? Then you have manners. She told me I had none."

[quest.po_t3]
name = "Hold out your tongue"
do = "Keep the Serpent King's gift a secret"
said = "Hold out your tongue. Now you will hear what they say."
said_done = "Tell nobody that you have it. The day you tell, you die. That part is not a tale."

[quest.po_t4]
name = "Salt for the blind"
do = "Trade salt to the cave-folk for a way past the Mouth"
said = "They have no salt down there. My grandfather traded with them. Nobody has since."
said_done = "White stones? Then they remember the old trade. Tread where they are. Say nothing."

[quest.po_t5]
name = "Bees in winter"
do = "Carry the Hermit's hives down to Slapovi"
said = "They are older friends than you. Walk. Whatever you meet, walk."
said_done = "All three humming. The miller's daughter used to mind them. He will be glad of the noise."

[quest.po_f1]
name = "Where it drained"
do = "Go down the Mouth to where the river ends"
said = "The river goes into a hole on my land. I have never asked where the hole goes."
said_done = "Do not tell me how many. Tell me only whether they are coming up."

[quest.po_f2]
name = "Break it unread"
do = "Break the cast the scrapers are taking in the Sump"
said = "They want to know what was unsaid. Do you? Decide on the way down, not there."
said_done = "Did you look? No. Do not answer. That is yours to carry."

[quest.po_f3]
name = "The last stone"
do = "Carry a ringed stone up from the Sump to the monk"
said = "It grew on one of them. Ten thousand years of drip on a raised hand. Take it gently."
said_done = "From the hand of one. Then I have my number from the very day. I will count."

[quest.gv_c1]
name = "The descent"
do = "Bring the crown up from the foot of the Pit"
said = "It was never his to give, or the Pit's to keep. Bring it up. Owe nothing for it."
said_done = "You offered him nothing. Then he could take nothing. Good. Give it here."
```

## 9. Materials

None is new. No table here names Giant Bone: the Maze is a house.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A third layer | Studen's cold | a count on a status: at the third stack of Chilled the body is Rooted, and a volume that takes stacks off | his cold is one more chill |
| Cover that crumbles | the statues of the garden | a thing on the map that stops a look or a shot a set number of times | the Look is dodged or it is not |
| One that roams | the Lord of the Maze | a body with a place and no post, heard before it is seen: `roams` | he waits in the round hall |
| Staggered together | the three heads | a creature field: `sleeps_when`, counting bodies of a post Staggered within a breath | three small fights |
| A gift that is a debt | Manorot's gifts; the Lame One's three offers | a thing on the ground that gives a real status and marks who took it; a call that turns the marked for a count | the prince is a big body with fire |
| A thread laid | the Spinner's clew (PO-S2, PO-S4, PO-S5) | a trail a character lays by walking, which others can follow back, and one beast can follow out | the Maze is a map with a marker |
| A sense | `dragon_spawn`, which feel only the water; `cave_folk`, who hunt by sound (PO-T4) | a creature field: `senses = "water"`, or `"sound"` | the pools are crossed by killing, and the blind folk see |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A reading | SLICE-QUEENS-VALE.md 10 | the oath at Muhlo's stone (PO-S5); a name said over a grave (PM-B27) |
| A choice kept | SLICE-QUEENS-VALE.md 10 | the mirror or the fight (PO-S3); the thread shown (PO-S4); the lord finished or left (PO-S5); the ledger (PO-H2); what is said of the Witness (PO-H4); the cast (PO-F2); the clerk (PM-B25); a name out of the book (PM-B27) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the clew; a mirror; the honey-cake; a block of salt; three hives; the face; the dripstone (PO-F3); the crown |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | Oniksa for a dry party; Ljutica with her mirror; Studen in a year the day was kept |
| `call` | SLICE-QUEENS-VALE.md 10 | Oniksa's Brood; Ljutica's Daughters; the howling head; the Ledger |
| `rises` | SLICE-QUEENS-VALE.md 10 | the hydra's heads; the ice dam |
| Lamps | SLICE-QUEENS-VALE.md 10 | the torches of the round hall; the lamp carried on the slope; no light past the last ledge (PO-F1) |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | the chained; Studen at a quarter |
| One that follows a light | SLICE-QUEENS-VALE.md 10 | the Ninety-nine; the Witness without his face, who follows sound; the manticore on the thread |
| `mends` | SLICE-QUARRY-HILLS.md 10 | the mud-men while wet; the fire fiend beside a fire |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | the bridge while Hvala splices (PO-S1); the oath (PO-S5) |
| A perch | SLICE-QUARRY-HILLS.md 10 | the cave stalker on the roof |
| A spot a boss walks to | SLICE-QUARRY-HILLS.md 10 | the Twelve Doors |
| Two bodies that part | SLICE-QUARRY-HILLS.md 10 | the Witness and his face |
| A room that turns | SLICE-QUARRY-HILLS.md 10 | the Lame One's Fall |
| Ground that does something | SLICE-QUARRY-HILLS.md 10 | the mist of the fall, which thaws; the braziers, which dry |
| A line said before a blow | SLICE-QUARRY-HILLS.md 10 | the Lame One, every blow |
| A thing that ends a watch | SLICE-SALTMARSH.md 10 | the stone speaking (PO-S5) |
| A word to an enemy | SLICE-MIRINE.md 10 | three things from under the sky, to Karn (PO-S2); the mirror; the way out, asked by the manticore |
| A warning for a reader | SLICE-MIRINE.md 10 | the mute tongue (PO-T3): what beasts say, heard by one who has the gift |
| A count the server keeps | SLICE-MIRINE.md 10 | the cold day, kept by three mills (PO-T1) |
| Ground that can be cooled | SLICE-MIRINE.md 10 | the braziers of the Sump |
| Under a roof | SLICE-MIRINE.md 10 | the bridge-house door, where the harpies have to land and walk (PO-S1) |
| Strength set before the fight | SLICE-PERUNS-BROW.md 10 | Oniksa's count |
| A hand that may not strike | SLICE-PERUNS-BROW.md 10 | the hives, carried at a walk (PO-T5); the pools crossed dry (PO-T2) |
| A pull | SLICE-PERUNS-BROW.md 10 | Zeron's chain |
| A table that is the fight's | SLICE-UNSWORN-SHORE.md 10 | the three heads |
| A hand unseen | SLICE-SALTMARSH.md 10 | no noise on the ledges of the Mouth (PO-T4) |

A gift that is a debt is this land's rule, and the Pit is nothing without it: every fight
below the Maze begins with something offered.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| The four-legged rig | `hell_hound`, `dragon_spawn`, `drake_water`, `manticore` | the body's own mannequin |
| A small body | `imp`, `dragon_spawn` | a built body, drawn to scale |
| A neck and a head | `hydra` | the body's own mannequin |
| A serpent with four legs | `pool_mother` | the body's own mannequin |
| A body with no legs | `old_serpent` | the body's own mannequin |
| A serpent with a woman's upper body | `medusa_queen` | the body's own mannequin |
| The many-legged rig | `cave_spider` | the body's own mannequin |
| A big body | `minotaur`, `lord_of_maze`, `prince_of_fiends` | a built body, drawn to scale |
| A flyer that lands | `manticore`, `prince_of_fiends` | the body's own mannequin |
| A dragon whole | `studen`, `studen_claw`, `studen_tail` | nothing: it needs it |
| A thing of the map with health | `ice_dam`, `witness_face` | the body's own mannequin |
| Three heads on four legs | `three_heads` | the body's own mannequin |
| A shapeless body | `fire_fiend` | the body's own mannequin |
| 9 looks on built rigs | `medusa`, `evil_eye`, `cave_stalker`, `horned_demon`, `tormentor`, `chained`, `hand_witness`, `lame_one`, `scraper` | the built bodies named in the rows |
| 11 faces | the people | the six townspeople that are built |
| Props | a clew of red thread, a mirror of polished bronze, a honey-cake, three hives, a ledger, a chain, golden gifts, a face in a golden hand, a crown, braziers, a cast in wet clay, white stones, a block of salt | none |
| The map | a gorge with mills and pools, a bridge of forty planks, a garden of statues, a maze with a round hall of twelve doors, a stair, a hall of chains, a hall of ice under a fall, a slope of red mud | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 330 strings, each under its key, against `assets/words/lint.toml` as it stands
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
| BESTIARY.md | the heading of `dragon_spawn` is Dragon's Young | the name is a string of the words table, and its lint bans the word that was there |
| SLICE-UNSWORN-SHORE.md | its drake is `drake_air`, Wind Drake, with `gust` for its cone; `drake_water` is this sheet's | a drake has its land's element, and the Stack's dragon is the wind dragon |

GV-C1 is here. The other eight quests of Gvozd are on SLICE-GVOZD.md, and the six of the year
on SLICE-THE-YEAR.md.
