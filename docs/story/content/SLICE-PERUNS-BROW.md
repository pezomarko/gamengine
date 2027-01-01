# Perun's Brow sheet (story content 11, v0)

Every row a builder would add to make Perun's Brow playable, in the engine's own formats, as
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
| Places | 16 words rows | a map of the mountain, of which nothing is built |
| Creatures | 51 kinds at their posts: 0 built, 14 from earlier sheets, 37 new rows | the looks of section 11 |
| Bosses | 8 | the rules of section 10 |
| New abilities | 7 rows, 7 of which load today | nothing |
| People | 12 rows and their words | the quest table |
| Quests | 23 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 157 bodies at 44 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. Five creature rows have no entry of their
own in BESTIARY.md, and seven are second bodies or named kinds of an entry that is there;
section 4.2 says which and why.

## 2. The walk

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

## 3. Places

Fifteen places of the mountain and one hall in Pomer. Nothing of this land is in the words
table. The Ring is `horde_ring`, since the table's `yard_ring` is called the Ring already.

```toml
[place.peruns_brow]
name = "Perun's Brow"
the = "Perun's Brow"
line = "A mountain with one oak on its summit. The people say it is a brow."

[place.drvar]
name = "Drvar"
the = "Drvar"
line = "The woodcutters' camp. It cuts oak for a fleet the king cannot build."

[place.lower_brow]
name = "Lower Brow"
the = "the lower Brow"
line = "Beech woods, huts and a crossroads. By night it is not the shepherds'."

[place.the_grove]
name = "The Grove"
the = "the Grove"
line = "The wood where no branch may be cut. The lady of the Court keeps it."

[place.high_meadows]
name = "High Meadows"
the = "the high meadows"
line = "Meadows under the Stair, on the bounds the Court agreed with the first dukes."

[place.thunder_stair]
name = "Thunder Stair"
the = "the Thunder Stair"
line = "The path to the summit. Scholars keep cells on it. A priest pours milk below."

[place.kosencs_stone]
name = "Kosenc's Stone"
the = "Kosenc's stone"
line = "A stone of the Seven on the Stair. It has not spoken to men since the axes came."

[place.summit]
name = "Summit"
the = "the summit"
line = "One oak, struck a hundred times and alive. Nobody strikes the tree."

[place.griffin_cliffs]
name = "Griffin Cliffs"
the = "the Griffin Cliffs"
line = "Ledges where griffins nest and wyverns rob them. A keeper takes one egg a year."

[place.high_pass]
name = "High Pass"
the = "the High Pass"
line = "The road over the mountain. A toll-keeper stands on it who is long dead."

[place.the_tarn]
name = "The Tarn"
the = "the Tarn"
line = "Black water high on the Brow. The people say it is an eye."

[place.the_roots]
name = "The Roots"
the = "the Roots"
line = "Under the Brow, where the Oak's roots come through the roof. Lamps are shot at."

[place.far_shoulder]
name = "Far Shoulder"
the = "the far shoulder"
line = "The Brow's far side, in sight of the Ring. A duke's ghost walks it."

[place.horde_ring]
name = "Ring of the Horde"
the = "the Ring"
line = "The Horde's fort of nine banks, a drum on each, in a hollow like an eye socket."

[place.the_eye]
name = "The Eye"
the = "the Eye"
line = "The middle of the Ring, inside a rim of bone. The Khagan sleeps here."

[place.desimirs_hall]
name = "Gusici Hall"
the = "the hall of the Gusici"
line = "The hall of the Gusici in Pomer. The zupan of the Brow sits by its fire."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| round Drvar, at the edge of the Grove | `axes` | `sprite` × 5 | any | PB-T1: not chased and not killed |
| the beech woods | `den` | `bear` × 1 | any | woken by the cutters |
| the wet beech woods | `newts` | `fire_newt` × 2 | after rain | no quest |
| the charcoal clamps | `clamps` | `ember_elemental` × 2 | any | no quest |
| the lower woods | `by_night` | `vukodlak` × 1 | night | by day he is a man with a trade |
| the crossroads on the lower Brow | `crossroads` | `black_dog` × 1, `white_dog` × 1 | midnight to cock-crow | PB-T2 |
| the rocks of the Brow | `rocks` | `lynx` × 1 | dusk | PM-B23: passed, not shot |
| the Brow, where the Shepherd sent them | `pack` | `shepherds_wolf` × 4 | any | each hunts what it was given |
| the stumps above Drvar | `stumps` | `walking_oak` × 1 | night | PB-S3: it walks down to the stacked trunks |
| the same, on the second promise | `second_promise` | `shepherds_wolf` × 4, `cutter` × 3 | the second promise | PB-S3: the leader may only guard |
| the road under the Brow | `brow_road` | `wolf_rider` × 3, `orc` × 2 | dusk | PM-B29: gone round; one rider is met on the seventh day |
| the mounds on the Brow's shoulder | `mounds` | `barrow_dead` × 1 | any | one in each, on his own slab |
| the Grove's edge | `hind` | `white_hind` × 1, `boar` × 1 | dawn to dusk | PM-B23: followed, and nothing loosed |
| the bounds of the Grove, in the trees | `bounds` | `elf` × 4 | any | they shoot the axe out of a hand first |
| the outer glades | `glades` | `satyr` × 2, `thorn_elemental` × 1 | any | the Grove keeps itself |
| the heart of the Grove | `heart` | `unicorn` × 1 | any | not to be killed |
| the high meadows | `meadows` | `centaur` × 3 | any | PB-S1: they keep the Court's law |
| the top meadow | `flights` | `winged_horse` × 1 | dawn | PB-T6: stood, not struck |
| the lower turns of the Thunder Stair | `stair` | `orc_archer` × 2, `orc` × 2 | any | PB-S2 |
| the open turns of the Stair | `turns` | `wind_elemental` × 2, `eagle` × 2 | any | PB-S2 |
| a cell on the Stair | `cell` | `wizard` × 1, `homunculus` × 3 | any | the School's man, not Medivoj |
| the summit paths | `weather` | `storm_elemental` × 2 | a storm | PB-S2 |
| the summit, the first kam | `storm` | `kam` × 1, `orc` × 4 | a storm | PB-S2 |
| the same, the second | `storm#2` | `kam` × 1, `orc` × 4 | a storm | PB-S2 |
| the same, the third | `storm#3` | `kam` × 1, `orc` × 4 | a storm | PB-S2 |
| the summit, the tree | `oak` | `old_oak` × 1, `oak_root` × 2 | a storm | PB-S2: not struck |
| the Griffin Cliffs, the ledges | `ledges` | `griffin` × 2 | any | PB-T3: she watches |
| the highest ledge | `egg_thief` | `wyvern` × 1 | any | PB-T3 |
| the lower ledges | `drakes` | `drake_electric` × 2 | any | they rob nests too |
| the High Pass | `pass` | `wyvern` × 1, `wind_elemental` × 2 | any | PB-T5 |
| the north side of the Brow | `north_side` | `rime_elemental` × 3 | winter | no quest |
| the black tarn | `grmalj` | `grmalj` × 1, `grmalj_claw` × 2, `grmalj_tail` × 1 | unless PB-T7 was promised | Grmalj |
| the Roots, the way down | `way_down` | `pale_archer` × 4 | night | PB-J2: they come up to shoot at lamps |
| the Roots, among the lamps | `ildina` | `dark_vila` × 1, `pale_archer` × 4 | unless she is shown the acorn | PB-J2 |
| the far shoulder, the watch-fires | `watch_fires` | `orc` × 3, `goblin` × 5 | any | PB-K1 |
| the outer gate of the Ring | `behemoth` | `behemoth` × 1, `behemoth_foot` × 2, `orc` × 4 | any | PB-K5 |
| the second bank | `cyclops` | `cyclops` × 1 | unless he has his hammer | PB-K2 |
| Goras's three banks | `goras` | `tudun_goras` × 1, `war_drummer` × 3, `orc` × 6 | any | PB-K3 |
| Kilgar's three banks | `kilgar` | `tudun_kilgar` × 1, `war_drummer` × 3, `wolf_rider` × 4 | any | PB-K3 |
| Kraghak's three banks | `kraghak` | `tudun_kraghak` × 1, `war_drummer` × 3, `troll` × 2 | any | PB-K3 |
| the Eye | `khagan` | `khagan` × 1 | if he is woken | PB-K4 |
| the same, a tribute refused | `khagan#2` | `wolf_rider` × 4 | for a drum left sounding | PB-K4: wolves |
| the same, another | `khagan#3` | `orc_archer` × 6 | for a drum left sounding | PB-K4: a volley |
| the same, another | `khagan#4` | `legion_dead` × 4 | for a drum left sounding | PB-K4: a rank of the dead empire's guard |

By kind: `orc` 29, `wolf_rider` 11, `war_drummer` 9, `shepherds_wolf` 8, `orc_archer` 8,
`pale_archer` 8, `sprite` 5, `goblin` 5, `elf` 4, `wind_elemental` 4, `legion_dead` 4,
`cutter` 3, `centaur` 3, `homunculus` 3, `kam` 3, `rime_elemental` 3, `fire_newt` 2,
`ember_elemental` 2, `satyr` 2, `eagle` 2, `storm_elemental` 2, `oak_root` 2, `griffin` 2,
`wyvern` 2, `drake_electric` 2, `grmalj_claw` 2, `behemoth_foot` 2, `troll` 2, `bear` 1,
`vukodlak` 1, `black_dog` 1, `white_dog` 1, `lynx` 1, `walking_oak` 1, `barrow_dead` 1,
`white_hind` 1, `boar` 1, `thorn_elemental` 1, `unicorn` 1, `winged_horse` 1, `wizard` 1,
`old_oak` 1, `grmalj` 1, `grmalj_tail` 1, `dark_vila` 1, `behemoth` 1, `cyclops` 1,
`tudun_goras` 1, `tudun_kilgar` 1, `tudun_kraghak` 1, `khagan` 1.

The Horde's rows are SLICE-QUARRY-HILLS.md's, and `legion_dead`, `homunculus` and
`ember_elemental` are SLICE-MIRINE.md's. The handlers of the Behemoth are `orc`. The Old Oak
is an encounter of its own, since it strikes the Horde and the people alike (section 10).

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `fire_newt` | SLICE-QUARRY-HILLS.md 4 |
| `ember_elemental` | SLICE-MIRINE.md 4 |
| `lynx` | SLICE-QUARRY-HILLS.md 4 |
| `wolf_rider` | SLICE-QUARRY-HILLS.md 4 |
| `orc` | SLICE-QUARRY-HILLS.md 4 |
| `barrow_dead` | SLICE-QUARRY-HILLS.md 4 |
| `boar` | SLICE-QUEENS-VALE.md 4 |
| `orc_archer` | SLICE-QUARRY-HILLS.md 4 |
| `homunculus` | SLICE-MIRINE.md 4 |
| `kam` | SLICE-QUARRY-HILLS.md 4 |
| `goblin` | SLICE-QUARRY-HILLS.md 4 |
| `war_drummer` | SLICE-QUARRY-HILLS.md 4 |
| `troll` | SLICE-QUARRY-HILLS.md 4 |
| `legion_dead` | SLICE-MIRINE.md 4 |

37 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `shepherds_wolf`: `claw` added as the second blow the table wants.
- `walking_oak`: BESTIARY.md names no weapon blow: `grass_blow` is the nearest.
- `elf`: `kick` added as the second blow the table wants.
- `unicorn`: BESTIARY.md names no weapon blow: `grass_blow` is the nearest.
- `winged_horse`: BESTIARY.md names no weapon blow: `air_blow` is the nearest.
- `eagle`: `bite` added as the second blow the table wants.
- `wizard`: BESTIARY.md names no weapon blow: `electric_blow` is the nearest.
- `oak_root`: `kick` added as the second blow the table wants.
- `griffin`: `bite` added as the second blow the table wants.

Five rows have no entry in BESTIARY.md: the two dogs of PB-T2, the white hind of PM-B23, the
cutters of the second promise, who are people, and `oak_root`, which BOSSES.md says is a body.
Grmalj is every great dragon's four bodies in three rows. The Behemoth is three bodies of
5,000 in two rows. The three tuduns are three rows of one entry, each with his own element,
which is his standard's. `drake_electric` is the Brow's drake: BESTIARY.md's `drake` takes its
land's element, and the Ponor's and the Shore's are rows of their own sheets. The Vila of the
Brow is not fought and has no creature row: she is a person of section 7.

```toml
[[creature]]
key = "sprite"
name = "Sprite"
scale = 0.6
frame = "caster"              # no model: wings, small body, a new rig (section 11)
aspects = ["grass", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 16, spr = 12 }
health = 40
might = 1.0
primary = "thorn"
secondary = "air_blow"
actives = ["slip"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "bear"
name = "Bear"
frame = "colossus"              # no model: four legs, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 18, agi = 6, con = 18, int = 4, spr = 6 }
health = 220
might = 1.0
primary = "claw"
secondary = "slam"
actives = ["bellow"]
sight = 500
leash = 700
respawn_s = 600

[[creature]]
key = "vukodlak"
name = "Vukodlak"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 420
might = 1.4
primary = "claw"
secondary = "bite"
actives = ["leap", "howl", "primal_rage"]
sight = 500
leash = 800
respawn_s = 600
# mends = { per_s = 30, unless = ["root"] }    # thorn stops his healing and holds him (SLICE-QUARRY-HILLS.md 10)
# by day he is a man with a trade, and no post (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "black_dog"
name = "Black Dog"
frame = "infiltrator"              # no model: four legs, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 19, con = 7, int = 11, spr = 6 }
health = 380
might = 1.3
primary = "bite"
secondary = "claw"
actives = ["leap", "vanish"]
sight = 700
leash = 500
respawn_s = 600
# BESTIARY.md has the kudlak as a man (`vampire`, SLICE-QUEENS-VALE.md 4.4): this is his other shape

[[creature]]
key = "white_dog"
name = "White Dog"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = []
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 380
might = 1.3
primary = "bite"
secondary = "claw"
actives = ["leap"]
sight = 500
leash = 800
respawn_s = 600
# side = "people"                      # SLICE-SALTMARSH.md 10
# a blow from you on him fails PB-T2 (section 10)

[[creature]]
key = "shepherds_wolf"
name = "Shepherd's Wolf"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 12, agi = 12, con = 10, int = 6, spr = 6 }
health = 60
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["leap", "howl"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "walking_oak"
name = "Walking Oak"
frame = "colossus"              # no model: a tree that walks, a new rig (section 11)
aspects = ["grass", "ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1800
might = 2.0
primary = "grass_blow"
secondary = "slam"
actives = ["stomp", "entangle", "briar"]
sight = 500
leash = 700
respawn_s = 600
# it roots itself to strike and cannot turn: `stomp` is the rooting

[[creature]]
key = "cutter"
name = "Cutter of Drvar"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = []
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 120
might = 1.0
primary = "axe"
secondary = "kick"
sight = 500
leash = 800
respawn_s = 600
# yields = { at = 0.5 }                # SLICE-QUEENS-VALE.md 10

[[creature]]
key = "white_hind"
name = "White Hind"
frame = "infiltrator"              # no model: four legs, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 100
might = 1.0
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
respawn_s = 600
# leads = { from = "dawn", to = "dusk" }    # she is followed (section 10)
# she does not fight: the two blows are the table's, and with no sight she never uses them

[[creature]]
key = "elf"
name = "Elf"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["grass", "air"]
attributes = { str = 8, agi = 18, con = 7, int = 10, spr = 6 }
health = 150
might = 1.0
primary = "bow"
secondary = "kick"
actives = ["deadeye", "slip", "vanish"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "satyr"
name = "Satyr"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["grass"]
attributes = { str = 6, agi = 8, con = 8, int = 17, spr = 13 }
health = 120
might = 1.0
primary = "staff"
secondary = "kick"
actives = ["fairy_ring", "entangle"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "thorn_elemental"
name = "Thorn"
frame = "colossus"              # no model: shapeless, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 18, agi = 6, con = 18, int = 4, spr = 6 }
health = 180
might = 1.0
primary = "grass_blow"
secondary = "briar_burst"
actives = ["entangle"]
sight = 500
leash = 700
respawn_s = 600

[[creature]]
key = "unicorn"
name = "Unicorn"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["grass", "water"]
attributes = { str = 16, agi = 16, con = 10, int = 6, spr = 6 }
health = 1300
might = 2.0
primary = "grass_blow"
secondary = "mend"
actives = ["dispel", "charge", "purify"]
sight = 500
leash = 800
respawn_s = 600
# nothing in the forest forgives its death: the Court's leave is lost by it (a deed on the books)

[[creature]]
key = "centaur"
name = "Centaur"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["ground", "air"]
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 450
might = 1.4
primary = "spear"
secondary = "bow"
actives = ["charge", "trample"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "winged_horse"
name = "Winged Horse"
frame = "striker"              # no model: four legs, wings, a new rig (section 11)
aspects = ["air"]
attributes = { str = 16, agi = 16, con = 10, int = 6, spr = 6 }
health = 1200
might = 2.0
primary = "air_blow"
secondary = "gust"
actives = ["swoop", "trample"]
sight = 500
leash = 800
respawn_s = 600
# it throws whoever grabs at it; stood three times, it lets one hand be put on it (section 10)

[[creature]]
key = "wind_elemental"
name = "Whirlwind"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 18, spr = 14 }
health = 160
might = 1.0
primary = "air_blow"
secondary = "gust"
actives = ["whirlwind"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "eagle"
name = "Eagle"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 90
might = 1.0
primary = "claw"
secondary = "bite"
actives = ["swoop"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "wizard"
name = "Wizard"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
frame = "caster"
aspects = ["electric", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 380
might = 1.3
primary = "electric_blow"
secondary = "gust"
actives = ["thunderbolt", "hail", "blink"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "storm_elemental"
name = "Storm"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["electric"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 420
might = 1.3
primary = "electric_blow"
secondary = "static"
actives = ["thunderbolt", "thunderclap"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "old_oak"
name = "The Old Oak"
frame = "colossus"              # no model: the tree itself: a thing of the map that strikes (section 11)
aspects = ["electric", "grass"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "electric_blow"
secondary = "grass_blow"
actives = ["thunderbolt", "entangle", "great_wind"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# takes = 0                            # nobody strikes the tree, and a blow on it does nothing
# side = "none"                        # it strikes everybody on the summit alike (section 10)
# the table is paid when the third kam is down (SLICE-SALTMARSH.md 10)
# goes_to = { every_s = 90, paces = 10 }    # it walks, and the one dry hollow is elsewhere
[creature.loot]
components = 4
standard = ["core/iron", "frame/oak", "catalyst/thunderstone", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/thunderstone", "gem/opal"]
coin = 5

[[creature]]
key = "oak_root"
name = "Root of the Oak"
frame = "colossus"              # no model: a root, a thing of the map that holds (section 11)
aspects = ["grass"]
attributes = { str = 18, agi = 6, con = 18, int = 4, spr = 6 }
health = 300
might = 1.0
primary = "grass_blow"
secondary = "kick"
actives = ["grasp"]
sight = 500
leash = 700
still = true
respawn_s = 600

[[creature]]
key = "griffin"
name = "Griffin"
frame = "striker"              # no model: four legs, wings, a new rig (section 11)
aspects = ["air", "ground"]
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 520
might = 1.4
primary = "claw"
secondary = "bite"
actives = ["swoop", "grasp", "screech"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "wyvern"
name = "Wyvern"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 19, con = 7, int = 11, spr = 6 }
health = 480
might = 1.4
primary = "bite"
secondary = "gust"
actives = ["swoop", "venom_bolt"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "drake_electric"
name = "Storm Drake"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["electric"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 150
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["static", "tail_sweep"]
sight = 500
leash = 800
respawn_s = 600
# BESTIARY.md: the land's element. Here it is thunder's, and its cone is `static`

[[creature]]
key = "rime_elemental"
name = "Rime"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["water"]
attributes = { str = 6, agi = 8, con = 8, int = 17, spr = 13 }
health = 130
might = 1.0
primary = "water_blow"
secondary = "ice_shard"
actives = ["chill_wave"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "grmalj"
name = "Grmalj"
frame = "colossus"              # no model: a dragon, the rig of SLICE-MIRINE.md 11
aspects = ["electric", "air"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "electric_blow"
actives = ["gust", "breath_electric", "thunderbolt", "burrow"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# yields = { at = 0.25 }               # a dragon is beaten, not killed
# the Dive is `burrow`; the wings' Gust is air's, so this body has both elements
# BOSSES.md gives a great dragon's top list only: the standard list here is a step below it
[creature.loot]
components = 4
standard = ["core/steel", "frame/ironwood", "catalyst/thunderstone", "gem/garnet"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/thunderstone", "gem/opal"]
coin = 5

[[creature]]
key = "grmalj_claw"
name = "Grmalj's Claw"
frame = "colossus"              # no model: a dragon's foreleg
aspects = ["electric"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "claw"
secondary = "electric_blow"
actives = ["static"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "grmalj_tail"
name = "Grmalj's Tail"
frame = "colossus"              # no model: a dragon's tail
aspects = ["electric"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "electric_blow"
secondary = "static"
actives = ["tail_sweep"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "pale_archer"
name = "Pale Archer"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["water", "air"]
attributes = { str = 8, agi = 18, con = 7, int = 10, spr = 6 }
health = 160
might = 1.0
primary = "bow"
secondary = "shadow_dart"
actives = ["vanish"]
sight = 700
leash = 500
respawn_s = 600
# prefers = "who carries a lamp"       # SLICE-QUEENS-VALE.md 10

[[creature]]
key = "dark_vila"
name = "Ildina"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
frame = "caster"
aspects = ["water", "ground"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "water_blow"
secondary = "chill_wave"
actives = ["murk", "fairy_ring", "rockfall"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# stands_down = "the acorn, with the Court's leave"    # she is walked up to see the sky (SLICE-MIRINE.md 10)
# the Dark is `murk`, and the lamps it puts out are SLICE-QUEENS-VALE.md 10's
[creature.loot]
components = 4
standard = ["core/bronze", "frame/yew", "catalyst/rime", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/rime", "gem/opal"]
coin = 3

[[creature]]
key = "behemoth"
name = "Behemoth"
frame = "colossus"              # no model: a head and horns the size of a gate, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 5000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "ground_blow"
actives = ["trample", "toss", "roar"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# chains = 4                           # cut the two rear ones and it can be turned (section 10)
# shuns = "fire"                       # turned with fire, it goes through the gate and away (SLICE-SALTMARSH.md 10)
# the table is paid only if it was killed
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/basalt", "gem/garnet"]
top = ["core/steel", "frame/ironwood", "catalyst/basalt", "gem/opal"]
coin = 5

[[creature]]
key = "behemoth_foot"
name = "Behemoth's Forefoot"
frame = "colossus"              # no model: a forefoot, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 5000
might = 2.5
stagger_threshold = 600
primary = "ground_blow"
secondary = "slam"
actives = ["earthshaker", "quake"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "cyclops"
name = "Cyclops"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["ground", "fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3200
might = 2.2
stagger_threshold = 400
primary = "ground_blow"
secondary = "stone_throw"
actives = ["slam", "rockfall", "whirlwind", "roar"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# weak_spot = { during = "rockfall" }    # the eye is open only while he lifts (SLICE-QUARRY-HILLS.md 10)
# blinded, he follows the holder by sound, and breaks the gate-post himself (section 10)
# stands_down = "his hammer"            # PB-K2: he takes it and walks out of the Ring
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/ember", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/ember", "gem/garnet"]
coin = 3

[[creature]]
key = "tudun_goras"
name = "Goras"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["fire"]
attributes = { str = 17, agi = 17, con = 10, int = 6, spr = 6 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "greataxe"
secondary = "fire_blow"
actives = ["shield_bash", "roar", "whirlwind"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# the War Cry is `roar` and the Cleave is `whirlwind`
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/ember", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/ember", "gem/garnet"]
coin = 3

[[creature]]
key = "tudun_kilgar"
name = "Kilgar"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water"]
attributes = { str = 17, agi = 17, con = 10, int = 6, spr = 6 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "dagger"
secondary = "water_blow"
actives = ["throwing_knife", "flaying_hook", "howl"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# he is the `rider` of a white war wolf, which is a `wolf_rider` row: Root it and he is on foot (SLICE-QUARRY-HILLS.md 10)
# Loose the Pack is `howl`: every war wolf goes for whoever is Bleeding
# stood_off = "the Shepherd's leave"     # the old man's own wolves hold his pack off (a deed on the books)
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/rime", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/rime", "gem/garnet"]
coin = 3

[[creature]]
key = "tudun_kraghak"
name = "Kraghak"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 17, agi = 17, con = 10, int = 6, spr = 6 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "warhammer"
secondary = "stone_throw"
actives = ["trample", "earthshaker", "quake"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# the Ram's Head is `trample`; the Break is a room that turns (SLICE-QUARRY-HILLS.md 10)
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/basalt", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/basalt", "gem/garnet"]
coin = 3

[[creature]]
key = "khagan"
name = "The Khagan"
model = "warden"            # a stand-in until it has a look of its own
scale = 2.0
frame = "colossus"
aspects = ["electric", "ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "spear"
secondary = "ground_blow"
actives = ["tribute", "thunderbolt", "quake", "roar"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# drums = 9                            # he wakes to as many as still sound: each gives him one tribute (section 10)
# asleep, he cannot be hurt: no post until he is woken
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/thunderstone", "gem/garnet"]
top = ["core/dragonbone", "frame/ironwood", "catalyst/thunderstone", "gem/opal"]   # core/giantbone once its row is in
coin = 5
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Eleven are written here, since the row has no entry
there or is one body of several: `black_dog`, `white_dog`, `cutter`, `white_hind`, `oak_root`,
`grmalj_claw`, `grmalj_tail`, `behemoth_foot`, `tudun_goras`, `tudun_kilgar`, `tudun_kraghak`.

```toml
[creature.sprite]
name = "Sprite"
a = "a sprite"
line = "A swarm of small bright things that sting and laugh. The Court's children."
tip = "Do not chase them into the trees. That is where they are leading you."

[creature.bear]
name = "Bear"
a = "a bear"
line = "A brown bear woken in winter. It stands up before it strikes."
tip = "When it stands up, its belly is open. Strike then and step back."

[creature.vukodlak]
name = "Vukodlak"
a = "a vukodlak"
line = "A man by day. By night a wolf that heals as fast as you cut."
tip = "Thorn stops his healing and holds him. Nothing else holds him long."

[creature.black_dog]
name = "Black Dog"
a = "the black dog"
line = "A black dog at a crossroads. By day it is somebody, and not from here."
tip = "It is the white one's fight. Help him, and never strike him."

[creature.white_dog]
name = "White Dog"
a = "the white dog"
line = "A white dog at a crossroads. A man lies asleep in a hut, and this is he."
tip = "He is on your side. Whatever you do, do not strike him."

[creature.shepherds_wolf]
name = "Shepherd's Wolf"
a = "a shepherd's wolf"
line = "A wolf of the Shepherd's count. It hunts what it was given, and no more."
tip = "One of them howls for the rest. Take that one first."

[creature.walking_oak]
name = "Walking Oak"
a = "a walking oak"
line = "An oak that got up. It roots itself to strike and cannot turn."
tip = "When its roots go down, get behind it. An axe bites deeper than a sword."

[creature.cutter]
name = "Cutter of Drvar"
a = "a cutter of Drvar"
line = "A woodcutter of Drvar with his axe up. He is frightened, and he is angry."
tip = "He is one of the people. He stops when he is down, and so should you."

[creature.white_hind]
name = "White Hind"
a = "the white hind"
line = "A white hind at the edge of the Grove. She looks back once, and goes."
tip = "Follow her from dawn to dusk. Loose nothing, at her or at what she passes."

[creature.elf]
name = "Elf"
a = "an elf"
line = "An archer of the Court. The first arrow is a warning. There is no second."
tip = "It moves after every shot. Go where the leaves stir, not where the arrow came from."

[creature.satyr]
name = "Satyr"
a = "a satyr"
line = "Goat legs and a set of pipes. Whoever hears them dances."
tip = "Break the piping with a kick. Or pull the dancer out of the ring."

[creature.thorn_elemental]
name = "Thorn"
a = "a thorn"
line = "A hedge that has pulled itself up and walks. It roots whoever comes near."
tip = "Stay out of its ring. A blade cuts a friend free of the roots."

[creature.unicorn]
name = "Unicorn"
a = "an unicorn"
line = "White, horned, and the Court's healer. Nothing in the forest forgives its death."
tip = "It heals the others. Break the healing, hold it off, and do not kill it."

[creature.centaur]
name = "Centaur"
a = "a centaur"
line = "Half horse, and the Court's law-keeper. He fights one of you, if you let him."
tip = "He challenged one of you. Keep the rest out and his kind stay out too."

[creature.winged_horse]
name = "Winged Horse"
a = "a winged horse"
line = "The vilas' mount. It lets itself be caught by one who can hold on."
tip = "It throws whoever grabs at it. Wait for it to land, and stand your ground."

[creature.wind_elemental]
name = "Whirlwind"
a = "a whirlwind"
line = "A whirl of wind with grit in it. It throws people off high places."
tip = "Put a wall behind you, not a drop. It cannot throw what is rooted."

[creature.eagle]
name = "Eagle"
a = "an eagle"
line = "The Thunderer's bird. It stoops on whoever climbs toward its nest."
tip = "Raise a shield when its shadow crosses you. Then leave its ledge."

[creature.wizard]
name = "Wizard"
a = "a wizard"
line = "A ragged scholar of the thirteenth school. He asks for milk, then calls hail."
tip = "The calm is at his feet. Get close and knock the book out of his hand."

[creature.storm_elemental]
name = "Storm"
a = "a storm"
line = "A thunderhead come down to walk. Its bolt jumps from one of you to the next."
tip = "Stand apart. It strikes the tallest thing, so do not be it."

[creature.old_oak]
name = "The Old Oak"
a = "the Old Oak"
line = "The oak on the summit. The Thunderer has struck it a hundred times."
tip = "It is not to be felled. Stand the storm, and take what falls."

[creature.oak_root]
name = "Root of the Oak"
a = "a root of the Oak"
line = "A root of the Old Oak, out of the ground and round somebody."
tip = "Cut it, and it lets go. It is not the tree."

[creature.griffin]
name = "Griffin"
a = "a griffin"
line = "An eagle's head and wings on a lion. It will not leave its eggs."
tip = "It fights for the nest. Back away from the ledge and it does not follow."

[creature.wyvern]
name = "Wyvern"
a = "a wyvern"
line = "Two legs, two wings and a sting. It fights from the air and lands to kill."
tip = "Be where it lands. Root it and it cannot take off again."

[creature.drake_electric]
name = "Storm Drake"
a = "a storm drake"
line = "A young dragon, wingless yet. Breath in front, tail behind."
tip = "Stand at its side. The front burns and the back knocks you down."

[creature.rime_elemental]
name = "Rime"
a = "a rime"
line = "Frost in the shape of something walking. Three of its breaths and you are ice."
tip = "Count its breaths. Step out before the third, and bring fire."

[creature.grmalj]
name = "Grmalj"
a = "Grmalj"
line = "The thunder dragon in the black tarn. The storm-scholars ride him when he lets them."
tip = "Stand apart. His bolt jumps from one of you to the next."

[creature.grmalj_claw]
name = "Grmalj's Claw"
a = "a claw of Grmalj"
line = "A foreleg of the thunder dragon, on the ice."
tip = "When the foot lifts, step back. Stay off the ice when the tarn hums."

[creature.grmalj_tail]
name = "Grmalj's Tail"
a = "the tail of Grmalj"
line = "The tail of the thunder dragon. It guards his back."
tip = "When the tail coils, do not stand behind him."

[creature.pale_archer]
name = "Pale Archer"
a = "a pale archer"
line = "An elf of the Court that went under. It shoots at whoever carries the light."
tip = "It aims at the light. Let your strongest carry the lamp."

[creature.dark_vila]
name = "Ildina"
a = "Ildina"
line = "Ildina, a vila who went under. She has not seen the sky since the first fleet."
tip = "She fights in the dark she brought. Carry a light and keep it lit."

[creature.behemoth]
name = "Behemoth"
a = "the Behemoth"
line = "The beast that broke the old walls. Its chain is the only kind thing here."
tip = "It is three fights: the head, and each forefoot. Never stand before the head."

[creature.behemoth_foot]
name = "Behemoth's Forefoot"
a = "a forefoot of the Behemoth"
line = "A forefoot of the beast that broke the old walls."
tip = "When it lifts, rings are marked. Get out of the rings."

[creature.cyclops]
name = "Cyclops"
a = "the Cyclops"
line = "One eye, and a boulder for whatever it sees."
tip = "When he lifts a boulder the eye is open. That is the only time to shoot."

[creature.tudun_goras]
name = "Goras"
a = "Goras the Loud"
line = "Goras the Loud, of the red standard. While a drum of his sounds, his men are quick."
tip = "Silence his drums. Strike from the sides: struck from behind, he turns."

[creature.tudun_kilgar]
name = "Kilgar"
a = "Kilgar the Flayer"
line = "Kilgar the Flayer, of the white standard. He rides a white war wolf."
tip = "Root the wolf and he is on foot. Whoever bleeds, his pack goes for."

[creature.tudun_kraghak]
name = "Kraghak"
a = "Kraghak the Breaker"
line = "Kraghak the Breaker, of the black standard. He has trolls on chains and a ram."
tip = "When he strikes the bank, cross to the half that stays. Burn his trolls."

[creature.khagan]
name = "The Khagan"
a = "the Khagan"
line = "The old master of this land, asleep five hundred years. He is not dead."
tip = "Nine drums wake him. Every drum you silence is strength he does not have."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 The Vila's test

Rank VII, for one, and not a kill: three promises, and no blow of hers. BOSSES.md prints no
blow in bold. Each promise is a rule.

| Blow | Built as | Waits for |
|---|---|---|
| The first: do not look back | nothing | a walk that fails on turning (section 10) |
| The second: draw no iron | the post `second_promise`, and `walking_oak` at `stumps`: your squad fights them | a hand that may not strike (section 10): you may guard, and nothing else |
| The third: give back what is given | nothing | a choice kept (SLICE-QUEENS-VALE.md 10), on two silver that spend like any other |

### 5.2 Ildina

Rank VI, for several, or no fight at all: `dark_vila` and four `pale_archer` among lamps.

| Blow | Built as | Waits for |
|---|---|---|
| Dark | `murk` (SLICE-QUEENS-VALE.md 6) | lamps (SLICE-QUEENS-VALE.md 10): each one she puts out must be relit, and without one her blows are only heard |
| The Ring | `fairy_ring` | the pulling out: today the ring holds for its time |
| Root-fall | `rockfall` (SLICE-QUARRY-HILLS.md 6) | the several rings |

### 5.3 The Old Oak

Rank VII, for many, an apex, and not felled. The enemy is three kams, each in a ring of four
orcs: the posts `storm`, `storm#2` and `storm#3`. The tree is the post `oak`, and strikes both
sides.

| Blow | Built as | Waits for |
|---|---|---|
| Bolt | `thunderbolt` (SLICE-QUARRY-HILLS.md 6) | a mind that goes first for whoever has a weapon raised: a hand that may not strike, read by an enemy |
| Roots | `entangle`, and two of `oak_root` standing | a blow that leaves a body (SLICE-QUARRY-HILLS.md 10): the root that seizes |
| Wind | `great_wind` (section 6) | rock to hold on to |
| It walks | nothing | a spot a boss walks to (SLICE-QUARRY-HILLS.md 10): ten paces, and the dry hollow is elsewhere |

Each kam down is a third of the storm gone: weather (section 10). The acorn falls, and the
table is paid, when the third is down.

### 5.4 Grmalj

Rank VII, for many, a great dragon: head, two claws and tail, on the tarn's shore and its ice.
He is not fought by one who has promised him what he is owed (PB-T7).

| Blow | Built as | Waits for |
|---|---|---|
| Chain Bolt | `thunderbolt` | the jump from one of you to the next |
| The Water | nothing | a room that turns (SLICE-QUARRY-HILLS.md 10): the tarn and its ice are a named ground, struck after a hum |
| Dive | `burrow`: gone, and up under somebody | the ripples, which are the client's |

The rest is every great dragon's: `breath_electric`, `claw`, `tail_sweep` and `gust`.

### 5.5 The Behemoth

Rank VII, for twelve or for many: a head and two forefeet, each a body of 5,000, and four
handlers.

| Blow | Built as | Waits for |
|---|---|---|
| Gore | `trample` on the head | nothing |
| Stamp | `earthshaker`, `slam` and `quake` on each forefoot | nothing |
| Toss | `toss` (section 6) | nothing |
| Bawl | `roar` (SLICE-QUARRY-HILLS.md 6) | the brace |

Killing it is long. The other way is chains that are cut (section 10) and one that keeps off
fire (SLICE-SALTMARSH.md 10): it goes through the gate of the first bank, and nothing is paid.

### 5.6 The Cyclops

Rank VI, for several: he is the gate of the second bank. He is not fought by one who brings
him his hammer (PB-K2).

| Blow | Built as | Waits for |
|---|---|---|
| Boulder | `rockfall`, and `stone_throw` between | a weak spot (SLICE-QUARRY-HILLS.md 10): the eye, open only while he lifts |

Blinded, he flails: `whirlwind`. Then he follows the holder's noise, and breaks the gate-post
himself: one that follows a light (SLICE-QUEENS-VALE.md 10), with a sound for the light.

### 5.7 The Tuduns

Rank VI each, for twelve, three fights: three rows, each with three drummers. BOSSES.md prints
each man's blows under his name.

| Blow | Built as | Waits for |
|---|---|---|
| War Cry | `roar` on `tudun_goras` | the brace |
| Cleave | `whirlwind` on `tudun_goras` | the turn: it should come only when he is struck from behind |
| Hook | `flaying_hook` on `tudun_kilgar` (section 6) | a pull (section 10) |
| Loose the Pack | `howl` on `tudun_kilgar` | `call` (SLICE-QUEENS-VALE.md 10), and a pack that goes for whoever bleeds |
| Break | nothing | a room that turns (SLICE-QUARRY-HILLS.md 10): half the bank slides into the ditch |
| Ram's Head | `trample` on `tudun_kraghak` | nothing |

While a drum sounds on a bank its men are Quickened: `tail_wind`, which is built. A standard
taken is a deed on the books, and three are counted.

### 5.8 The Khagan

Rank VII, for twelve: one body of 6,000, in the Eye. Asleep he cannot be hurt and has no post.

| Blow | Built as | Waits for |
|---|---|---|
| Tribute | `tribute` (section 6): one ring, a heavy blow, and he mends | a ring under each of you; the posts `khagan#2` to `khagan#4`, which come for a refusal (`call`) |
| The Standard | `thunderbolt` | rings along the rim of bone, and the overhang to stand under |
| The Old Land | nothing | a room that turns (SLICE-QUARRY-HILLS.md 10) |

He wakes to as many drums as still sound, and each gives him one tribute: strength set before
the fight (section 10). With none of that built he is one big body, which is the fight of
whoever silenced eight.

## 6. New abilities

7 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `fairy_ring` | yes | the blow that frees: today it holds for its time |
| `hail` | yes | the many circles: today it is one wide ground |
| `great_wind` | yes | the rock: holding on is standing against something fixed, which is the map's |
| `breath_electric` | yes | the cone drawn on the ground first, which is the client's |
| `toss` | yes | nothing |
| `flaying_hook` | yes | the pull: today the one it lands on is Rooted where they stand. It wants `pull` |
| `tribute` | yes | a ring under each of you; that he mends only when somebody stood in it; what comes for a refusal (section 10) |

From earlier sheets, used here: `claw` (SLICE-QUEENS-VALE.md 6), `bite` (SLICE-QUEENS-VALE.md
6), `howl` (SLICE-QUEENS-VALE.md 6), `trample` (SLICE-QUARRY-HILLS.md 6), `swoop`
(SLICE-QUARRY-HILLS.md 6), `thunderbolt` (SLICE-QUARRY-HILLS.md 6), `grasp`
(SLICE-QUEENS-VALE.md 6), `screech` (SLICE-MIRINE.md 6), `tail_sweep` (SLICE-QUARRY-HILLS.md
6), `burrow` (SLICE-QUARRY-HILLS.md 6), `murk` (SLICE-QUEENS-VALE.md 6), `rockfall`
(SLICE-QUARRY-HILLS.md 6), `roar` (SLICE-QUARRY-HILLS.md 6).

`breath_electric` is Grmalj's row of `dragon_breath`. `hail` is the wizard's, and is air's
row: the cold is in what it leaves.

```toml
# A ring that holds: Rooted and Silenced while it lasts, renewed twice a second.
[[ability]]
key = "fairy_ring"
name = "Fairy Ring"
slot = "active"
creature = true
cooldown_ms = 25000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 800
[ability.step.area_effect]
shape = { cylinder = { radius = 120, height = 96 } }
origin = { aim = 600 }
delay_ms = 800
duration_ms = 6000
interval_ms = 500
effects = [
  { status = "root", duration_ms = 800, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "area" },
  { status = "silence", duration_ms = 800, magnitude = 1, target = "area" },
]
falloff = "none"
max_targets = 6
requires_los = false
exclude_actor = true

# Hail over a wide ground for eight seconds. It is the storm's, so the row is air's: the cold
# is in what it leaves.
[[ability]]
key = "hail"
name = "Hailstorm"
slot = "active"
aspect = "air"
creature = true
cooldown_ms = 30000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1000
[ability.step.area_effect]
shape = { cylinder = { radius = 220, height = 256 } }
origin = { aim = 800 }
delay_ms = 1200
duration_ms = 8000
interval_ms = 1000
damage = { amount = 4, type = "air", knockback = 0, stagger = 5 }
effects = [ { status = "chill", duration_ms = 2000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = false
exclude_actor = true

# The crown leans, and everything on the summit is thrown back from the tree.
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
exclude_actor = true

# `dragon_breath` for a dragon of electric. A row has one element, so the six dragons have six rows.
[[ability]]
key = "breath_electric"
name = "Storm Breath"
slot = "active"
aspect = "electric"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 14, type = "electric", knockback = 200, stagger = 40 }
effects = [ { status = "shock", duration_ms = 3000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true

# A horn under one body: thrown up, and hurt by the landing.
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
melee_arc = { reach = 140, arc = 40, half_height = 60, windup_ms = 700, active_ms = 100, recovery_ms = 600, damage = { amount = 20, type = "pierce", knockback = 500, stagger = 80 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 60 }
[[ability.step]]
at_ms = 700
apply_status = { status = "launched", duration_ms = 1200, magnitude = 1, target = "hit" }

# A thrown hook: Rooted and Bleeding. The pull is the verb `hot_chain` waits for too.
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
  { status = { status = "root", duration_ms = 1500, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" } },
  { status = { status = "bleed", duration_ms = 8000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "hit" } },
]
# pull = { to = "actor" }           # a new verb: the one it lands on is dragged to the thrower

# A golden ring under one of you. Whoever stands in it is struck hard, and he mends.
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
apply_status = { status = "regen", duration_ms = 6000, magnitude = 20, max_stacks = 1, stacking = "refresh", target = "actor" }
```

### 6.1 Their words

```toml
[ability.fairy_ring]
name = "Fairy Ring"
line = "A ring on the grass. Step in and you dance until struck or pulled out."

[ability.hail]
name = "Hailstorm"
line = "Marked circles fall over a wide ground for a while. Stand between them."

[ability.great_wind]
name = "Great Wind"
line = "The crown leans. Hold on to rock, or be thrown."

[ability.breath_electric]
name = "Storm Breath"
line = "A cone of lightning, marked first. It shocks whoever is still in it."

[ability.toss]
name = "Toss"
line = "A horn goes under one of you, and that one is thrown. Menders, be ready."

[ability.flaying_hook]
name = "Flaying Hook"
line = "He whirls a hook. The one it takes is dragged to him, and bleeds."

[ability.tribute]
name = "Tribute"
line = "A golden ring under you. Stand in it and be taxed, or step out and fight."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Desimir | `desimir` | Gusici Hall | 2. Pomer: the twelve kindreds |
| Bratomir | `bratomir` | Drvar | 10. Perun's Brow |
| Dragovit | `dragovit` | Lower Brow | 10. Perun's Brow |
| Svetoslav | `svetoslav` | Thunder Stair | 10. Perun's Brow |
| Kitovras | `kitovras` | High Meadows | 10. Perun's Brow |
| The Vila of the Brow | `vila_of_brow` | The Grove | 10. Perun's Brow |
| Alerija | `alerija` | Drvar | 10. Perun's Brow |
| Gelun | `gelun` | The Grove | 10. Perun's Brow |
| Vojnomir | `vojnomir` | Far Shoulder | 10. Perun's Brow |
| Grgur | `grgur` | Griffin Cliffs | 10. Perun's Brow |
| Lotar | `lotar` | High Pass | 10. Perun's Brow |
| Medivoj | `medivoj` | Thunder Stair | 10. Perun's Brow |

From earlier sheets, giving quests here: `hranimir` (SLICE-SALTMARSH.md 7), `tral`
(SLICE-QUARRY-HILLS.md 7).

Desimir is PEOPLE.md 2's and stands in Pomer. Alerija stands in the trees above Drvar, and
her place is `drvar`. The Vila of the Brow has an entry in BESTIARY.md and no fight:
`vila_of_brow` is a person, as the Vila of the Spring is in the Vale.

```toml
[[creature]]
key = "desimir"
name = "Desimir"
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
role = "desimir"

[[creature]]
key = "bratomir"
name = "Bratomir"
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
role = "bratomir"

[[creature]]
key = "dragovit"
name = "Dragovit"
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
role = "dragovit"

[[creature]]
key = "svetoslav"
name = "Svetoslav"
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
role = "svetoslav"

[[creature]]
key = "kitovras"
name = "Kitovras"
holds = ""
frame = "striker"              # no model: a centaur: four legs and a man's upper body (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "kitovras"

[[creature]]
key = "vila_of_brow"
name = "The Vila of the Brow"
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
role = "vila_of_brow"

[[creature]]
key = "alerija"
name = "Alerija"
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
role = "alerija"

[[creature]]
key = "gelun"
name = "Gelun"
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
role = "gelun"

[[creature]]
key = "vojnomir"
name = "Vojnomir"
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
role = "vojnomir"

[[creature]]
key = "grgur"
name = "Grgur"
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
role = "grgur"

[[creature]]
key = "lotar"
name = "Lotar"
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
role = "lotar"

[[creature]]
key = "medivoj"
name = "Medivoj"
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
role = "medivoj"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md.

```toml
[person.desimir]
name = "Desimir"
a = "Desimir"
line = "Head of the Gusici, zupan of the Brow. He keeps the High Pass, and is old."
hello = "I put my name to one stone in my life. I chose a good one."
prompt = "Talk to Desimir"

[person.bratomir]
name = "Bratomir"
a = "Bratomir"
line = "Foreman of Drvar. He cuts oak for a fleet the king cannot build."
hello = "The king wants keels. The forest wants my head. I am paid by the keel."
prompt = "Talk to Bratomir"

[person.dragovit]
name = "Dragovit"
a = "Dragovit"
line = "The krsnik, in a shepherd's hut. He was born in a caul, and goes out at night."
hello = "I was born in a shirt. I go out at night, and I do not remember all of it."
prompt = "Talk to Dragovit"

[person.svetoslav]
name = "Svetoslav"
a = "Svetoslav"
line = "The old priest of the oak, the last of his kind on the Brow. He pours milk."
hello = "The bishop and I agree on one thing. An oath is heard. We differ on who listens."
prompt = "Talk to Svetoslav"

[person.kitovras]
name = "Kitovras"
a = "Kitovras"
line = "A centaur, the Court's law-speaker. The name is what the people call him."
hello = "Your duke and my grandsire walked this line together. I can show you where each stood."
prompt = "Talk to Kitovras"

[person.vila_of_brow]
name = "The Vila of the Brow"
a = "the Vila of the Brow"
line = "The lady of the Green Court on this mountain. She tests whoever asks her leave."
hello = "Three promises. Small ones. You will think they do not matter. That is the test."
prompt = "Talk to the Vila of the Brow"

[person.alerija]
name = "Alerija"
a = "Alerija"
line = "An elf, a tracker of the Court. She speaks to those who have the Court's leave."
hello = "I have had an arrow on you since the stream. Sit. I did not say I would loose it."
prompt = "Talk to Alerija"

[person.gelun]
name = "Gelun"
a = "Gelun"
line = "Captain of the Vila's archers, in the Grove. He asks nothing."
hello = "I was a cutter's son. I strayed at seven. I came back taller, and on the other side."
prompt = "Talk to Gelun"

[person.vojnomir]
name = "Vojnomir"
a = "Vojnomir"
line = "A duke's ghost on the far shoulder. He broke the Ring once, long ago."
hello = "I broke the Ring once, with the Franks at my back. They took the gold. I took this."
prompt = "Talk to Vojnomir"

[person.grgur]
name = "Grgur"
a = "Grgur"
line = "The griffin-keeper, in a hut under the cliffs. He takes one egg a year."
hello = "One egg a year, from a nest with three. She counts to two."
prompt = "Talk to Grgur"

[person.lotar]
name = "Lotar"
a = "Lotar"
line = "A Frankish toll-keeper, long dead. He takes toll for an emperor nobody remembers."
hello = "Toll for the emperor Charles. One denar."
prompt = "Talk to Lotar"

[person.medivoj]
name = "Medivoj"
a = "Medivoj"
line = "A storm-scholar in a cell on the Stair. He wants to ride the thunder dragon."
hello = "Milk, if you have it. If not, I regret what happens to your vines. I truly do."
prompt = "Talk to Medivoj"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 23 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B23 Huntress: the white hind | `vila_of_brow` | PM-B8 (Monastery Valley) | PM-B24 (Gvozd) |
| PM-B29 Whelp: word for word | `hranimir` | PM-B14 (Pomer) | PM-B30 (Gvozd) |
| PB-S1 The line they walked | `desimir` | nothing | PB-S2 |
| PB-S2 An acorn | `svetoslav` | PB-S1; a storm of the kams' drumming | PB-S3 |
| PB-S3 Three promises | `vila_of_brow` | PB-S2 | PB-S4, PB-J1, PB-J2, PB-T6 |
| PB-S4 Said exactly | `svetoslav` | PB-S3; the Thunderer's day | none |
| PB-J1 The foreman's brother | `gelun` | PB-S3 | GV-R2 (Gvozd) |
| PB-J2 The ones below | `alerija` | PB-S3; a second acorn (PB-S2 again) | PB-F2 |
| PB-K1 Nine banks | `vojnomir` | nothing | PB-K2, PB-K5 |
| PB-K2 The Breaker's tent | `tral` | PB-K1 | PB-K3 |
| PB-K3 Three standards | `desimir` | PB-K5 | PB-K4 |
| PB-K4 Wake him or not | `vojnomir` | PB-K3; the drums of all nine banks silenced | PB-F1 |
| PB-K5 The wall-breaker | `vojnomir` | PB-K1; twelve, or every party there | PB-K3 |
| PB-T1 By the keel | `bratomir` | PB-S1 | PB-S3 |
| PB-T2 The crossroads | `dragovit` | nothing | US-T9 (The Unsworn Shore) |
| PB-T3 One egg a year | `grgur` | nothing | PB-F1 |
| PB-T4 Fair weather for milk | `medivoj` | nothing | PB-T7, FC-R1 (The Five Churches) |
| PB-T5 One denar | `lotar` | nothing | none |
| PB-T6 Three flights | `vila_of_brow` | PB-S3 | none |
| PB-T7 The liar at the stone | `medivoj` | PB-T4 | FC-R3 (The Five Churches) |
| PB-F1 Two hollows | `grgur` | PB-T3 | PB-F2 |
| PB-F2 The seam | `alerija` | PB-F1, PB-J2 | PB-F3 |
| PB-F3 The fourth oak | `svetoslav` | PB-F2 | QV-F4 (Monastery Valley) |

PM-B23 is a Huntress's third step and PM-B29 a Whelp's third; both are done here
(GRAPH.md 3). PB-S1 and PB-K3 are given in Pomer, and PB-K2 in Klesari.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b23"
giver = "vila_of_brow"
place = "the_grove"
kinds = ["find", "promise"]
needs = [["pm_b8"]]
opens = ["pm_b24"]
reward = { coin = 0 }

[[quest]]
key = "pm_b29"
giver = "hranimir"
place = "yard_ring"
kinds = ["carry"]
needs = [["pm_b14"]]
opens = ["pm_b30"]
reward = { coin = 0 }

[[quest]]
key = "pb_s1"
giver = "desimir"
place = "desimirs_hall"
kinds = ["hear", "carry"]
needs = []
opens = ["pb_s2"]
reward = { coin = 0 }

[[quest]]
key = "pb_s2"
giver = "svetoslav"
place = "thunder_stair"
kinds = ["hold"]
needs = [["pb_s1"]]
opens = ["pb_s3"]
# also: a storm of the kams' drumming
reward = { coin = 0 }

[[quest]]
key = "pb_s3"
giver = "vila_of_brow"
place = "the_grove"
kinds = ["promise"]
needs = [["pb_s2"]]
opens = ["pb_s4", "pb_j1", "pb_j2", "pb_t6"]
reward = { coin = 0 }

[[quest]]
key = "pb_s4"
giver = "svetoslav"
place = "kosencs_stone"
kinds = ["read"]
needs = [["pb_s3"]]
opens = []
# also: the Thunderer's day
reward = { coin = 0 }

[[quest]]
key = "pb_j1"
giver = "gelun"
place = "the_grove"
kinds = ["choose"]
needs = [["pb_s3"]]
opens = ["gv_r2"]
reward = { coin = 0 }

[[quest]]
key = "pb_j2"
giver = "alerija"
place = "drvar"
kinds = ["escort", "choose"]
needs = [["pb_s3"]]
opens = ["pb_f2"]
# also: a second acorn (PB-S2 again)
reward = { coin = 0 }

[[quest]]
key = "pb_k1"
giver = "vojnomir"
place = "far_shoulder"
kinds = ["hear"]
needs = []
opens = ["pb_k2", "pb_k5"]
reward = { coin = 0 }

[[quest]]
key = "pb_k2"
giver = "tral"
place = "klesari"
kinds = ["find"]
needs = [["pb_k1"]]
opens = ["pb_k3"]
reward = { coin = 0 }

[[quest]]
key = "pb_k3"
giver = "desimir"
place = "desimirs_hall"
kinds = ["fight"]
needs = [["pb_k5"]]
opens = ["pb_k4"]
reward = { coin = 0 }

[[quest]]
key = "pb_k4"
giver = "vojnomir"
place = "the_eye"
kinds = ["choose", "fight"]
needs = [["pb_k3"]]
opens = ["pb_f1"]
# also: the drums of all nine banks silenced
reward = { coin = 0 }

[[quest]]
key = "pb_k5"
giver = "vojnomir"
place = "far_shoulder"
kinds = ["choose", "fight"]
needs = [["pb_k1"]]
opens = ["pb_k3"]
# also: twelve, or every party there
reward = { coin = 0 }

[[quest]]
key = "pb_t1"
giver = "bratomir"
place = "drvar"
kinds = ["bargain"]
needs = [["pb_s1"]]
opens = ["pb_s3"]
reward = { coin = 1 }

[[quest]]
key = "pb_t2"
giver = "dragovit"
place = "lower_brow"
kinds = ["hold"]
needs = []
opens = ["us_t9"]
reward = { coin = 0 }

[[quest]]
key = "pb_t3"
giver = "grgur"
place = "griffin_cliffs"
kinds = ["fight"]
needs = []
opens = ["pb_f1"]
reward = { coin = 0 }

[[quest]]
key = "pb_t4"
giver = "medivoj"
place = "thunder_stair"
kinds = ["choose"]
needs = []
opens = ["pb_t7", "fc_r1"]
reward = { coin = 0 }

[[quest]]
key = "pb_t5"
giver = "lotar"
place = "high_pass"
kinds = ["find", "choose"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "pb_t6"
giver = "vila_of_brow"
place = "high_meadows"
kinds = ["promise"]
needs = [["pb_s3"]]
opens = []
reward = { coin = 0 }

[[quest]]
key = "pb_t7"
giver = "medivoj"
place = "thunder_stair"
kinds = ["hear", "promise"]
needs = [["pb_t4"]]
opens = ["fc_r3"]
reward = { coin = 0 }

[[quest]]
key = "pb_f1"
giver = "grgur"
place = "griffin_cliffs"
kinds = ["find"]
needs = [["pb_t3"]]
opens = ["pb_f2"]
reward = { coin = 0 }

[[quest]]
key = "pb_f2"
giver = "alerija"
place = "the_roots"
kinds = ["find"]
needs = [["pb_f1"], ["pb_j2"]]
opens = ["pb_f3"]
reward = { coin = 0 }

[[quest]]
key = "pb_f3"
giver = "svetoslav"
place = "summit"
kinds = ["carry"]
needs = [["pb_f2"]]
opens = ["qv_f4"]
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b23]
name = "Huntress: the white hind"
do = "Follow the white hind from dawn to dusk and loose nothing"
said = "The Spring told me what you answered. Say it again. Then follow, and loose nothing."
said_done = "You had the shot four times. I counted. Walk where the deer walk, from now on."

[quest.pm_b29]
name = "Whelp: word for word"
do = "Carry the satnik's word to the zupan of the Brow"
said = "A word for the zupan of the Brow. Word for word, boy. Do not ask what it means."
said_done = "So he taught you to set it, and nobody cut it down. Good. Go and eat."

[quest.pb_s1]
name = "The line they walked"
do = "Walk the old boundary with the Court's law-speaker"
said = "The Court keeps its half of that boundary. I have not always kept ours. Go and see."
said_done = "Forty trees. I will say it to the king. He will say he needs keels."

[quest.pb_s2]
name = "An acorn"
do = "Climb to the Old Oak in the storm and take an acorn"
said = "They mean to burn it with its own fire. Go up. Do not touch it. It minds."
said_done = "It gave you one? Then it thinks well of you. It does not, of most."

[quest.pb_s3]
name = "Three promises"
do = "Keep three promises to the Vila of the Brow"
said = "Three promises. Small ones. You will think they do not matter. That is the test."
said_done = "You did not look back, you drew nothing, and you paid. The stone has heard."

[quest.pb_s4]
name = "Said exactly"
do = "Say the old words of the oath at Kosenc's stone"
said = "Above, the one who strikes the liar. Below, the one who takes him. Now you."
said_done = "Exactly so. The bishop would not like it. He would understand it."

[quest.pb_j1]
name = "The foreman's brother"
do = "Decide whether the foreman learns his brother lives"
said = "I was a cutter's son. I strayed at seven. I came back taller, and on the other side."
said_done = "You told him. He put the axe down. He has not picked it up."

[quest.pb_j2]
name = "The ones below"
do = "Go down to the Roots and bring the dark lady up"
said = "They were ours, the ones below. I shoot at them. I do not enjoy it."
said_done = "She wept at the stars. I had forgotten she could. So had she."

[quest.pb_k1]
name = "Nine banks"
do = "Hear from the duke's ghost how the Ring is entered"
said = "Nine banks. Nine drums. I silenced four. I have had time to regret the other five."
said_done = "That is all I know. I took one thing out of there. Ask me for it some day."

[quest.pb_k2]
name = "The Breaker's tent"
do = "Bring the one-eyed giant his hammer"
said = "He is not theirs. They have his hammer. I would get it myself, but I left."
said_done = "He walked out? Good. He was kind to the wolves."

[quest.pb_k3]
name = "Three standards"
do = "Bring a tudun's horse-tail standard to Pomer"
said = "My fathers kept that pass against them. Bring me one tail. One will do."
said_done = "One tail. Hang it low. Let the envoy walk under it."

[quest.pb_k4]
name = "Wake him or not"
do = "Decide what is done about the sleeper under the Ring"
said = "We beat him once and left him breathing. I have wondered ever since if that was mercy."
said_done = "It is quiet in there. Either way, it is quiet. I can stop listening."

[quest.pb_k5]
name = "The wall-breaker"
do = "Get the Horde's great beast off the gate of the Ring"
said = "I killed the beast at their gate. They dug up another. Think of something better."
said_done = "Through their own gate. I had three hundred years and did not think of it."

[quest.pb_t1]
name = "By the keel"
do = "Get the cutters' axes back from the tops of the trees"
said = "The king wants keels. The forest wants my head. I am paid by the keel."
said_done = "All forty. Stacked, and sharpened. I do not like that they sharpened them."

[quest.pb_t2]
name = "The crossroads"
do = "Guard the sleeping man until cock-crow"
said = "I go out at night, and I do not remember all of it. Do not wake me. Whatever comes."
said_done = "Did the white one win? I can never tell from the bruises."

[quest.pb_t3]
name = "One egg a year"
do = "Kill the wyvern that robs the griffin's nest"
said = "One egg a year, from a nest with three. She counts to two. The wyvern takes all."
said_done = "She let you past? Then walk that ledge when you like. Not the others."

[quest.pb_t4]
name = "Fair weather for milk"
do = "Settle Drvar's quarrel with the storm-scholar"
said = "Milk, if you have it. If not, I regret what happens to your vines. I truly do."
said_done = "I was not kept. I think of the one who was, each time I see my own shadow."

[quest.pb_t5]
name = "One denar"
do = "Pay the dead toll-keeper in his own emperor's coin"
said = "Toll for the emperor Charles. One denar."
said_done = "How long have I stood here? No. Do not tell me. Tell me if he still reigns."

[quest.pb_t6]
name = "Three flights"
do = "Stand through three flights of the winged horse"
said = "Every hero in your songs had one from us. Every one came with a condition."
said_done = "Once a season, and never to a war. Your king asked for it for Gvozd. I said no."

[quest.pb_t7]
name = "The liar at the stone"
do = "Ask the thunder dragon what he is owed"
said = "He will not carry me, and he will not say why. Go up and ask what he is owed."
said_done = "The liar at the stone. Then it is not mine to pay. I had hoped it was milk."

[quest.pb_f1]
name = "Two hollows"
do = "Look down at the Brow from the griffin's ledge"
said = "Go to the edge. Look down, and a little north. Do not say it aloud up here."
said_done = "You saw. We do not say it. The griffins nest on it all the same."

[quest.pb_f2]
name = "The seam"
do = "Follow the Old Oak's roots down to where they end"
said = "You want to know why nothing may cut it. Come down. Bring no fire."
said_done = "It holds that shut. It has for as long as we remember. Now you help guard it."

[quest.pb_f3]
name = "The fourth oak"
do = "Carry a fallen bough of the Old Oak to the monk"
said = "This is the fourth tree. The first was planted in mud. So the Court says."
said_done = "Rings in wood, rings in stone. They were vile, the Court says so too. And no more."
```

## 9. Materials

None is new. The Khagan's top core is `core/giantbone` (SLICE-QUEENS-VALE.md 9), from the
Eye's rim.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A walk that fails on turning | the first promise (PB-S3) | a path that begins again when the walker turns to face what is behind | a walk through a wood |
| A hand that may not strike | the second promise (PB-S3); the hind (PM-B23); the winged horse (PB-T6); the white dog (PB-T2); the sprites (PB-T1); the Oak | a quest state that locks the character's blows, or fails on one; the guard is left | every promise of the land is kept by not noticing it |
| A third side | the Old Oak, which strikes both; the griffin, who watches | a post that is nobody's, and strikes whoever is nearest: `side = "none"` | the tree is the Horde's, or it is scenery |
| Weather | the storm the kams drum up (PB-S2); a clear week (PB-T4); after rain; the Thunderer's day | a state of a land with a clock and a hand on it, which posts and blows can read | the storm is always on, and the scholar sells nothing |
| Strength set before the fight | the Khagan and his nine drums | a count of things left standing, read by a row when it wakes: `drums` | silencing the drums is for nothing |
| One that is followed | the white hind (PM-B23); the centaur who walks the line (PB-S1); the ghost on the shoulder (PB-K1) | a body that keeps to a path and waits for whoever follows: `leads` | a marker on a map |
| Chains that are cut | the Behemoth's four | a thing with health that holds a body to a post | it is killed, always, which is long |
| A pull | Kilgar's Hook; and `hot_chain` in the Ponor | a verb: the one a blow lands on is dragged to the striker | the hook only holds |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A reading | SLICE-QUEENS-VALE.md 10 | the oath's oldest form, said exactly (PB-S4) |
| A choice kept | SLICE-QUEENS-VALE.md 10 | the two silver (PB-S3); the brother (PB-J1); Ildina, fought or walked up (PB-J2); the sleeper (PB-K4); the beast (PB-K5); milk, the priest or the School (PB-T4); what Lotar is told (PB-T5) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the acorn; the complaint and the answer (PB-S1); the hammer (PB-K2); a standard (PB-K3); the denar (PB-T5); the bough (PB-F3); a word, carried word for word (PM-B29) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the vukodlak; the krsnik at midnight; the cyclops with his hammer; Grmalj after the promise; the Khagan asleep |
| `call` | SLICE-QUEENS-VALE.md 10 | Kilgar's pack; the Khagan's tributes |
| Men who stand with you | SLICE-SALTMARSH.md 10 | the white dog (PB-T2); the Shepherd's wolves at Kilgar's bank; your squad on the second promise |
| Lamps | SLICE-QUEENS-VALE.md 10 | Ildina's |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | Grmalj at a quarter; the cutters |
| One who does not strike first | SLICE-QUEENS-VALE.md 10 | the unicorn; the centaurs; the griffin; the bear until it is woken |
| One that follows a light | SLICE-QUEENS-VALE.md 10 | the pale archers, who aim at the lamp; the blinded cyclops, who follows a sound |
| A word to an enemy | SLICE-MIRINE.md 10 | the acorn shown to Ildina; the boundary's words said to the sprites (PB-T1) |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | the krsnik until cock-crow (PB-T2); the storm (PB-S2) |
| A table paid without a death | SLICE-SALTMARSH.md 10 | the Old Oak; Grmalj |
| A blow that leaves a body | SLICE-QUARRY-HILLS.md 10 | the Oak's roots |
| A spot a boss walks to | SLICE-QUARRY-HILLS.md 10 | the Oak, which walks |
| A room that turns | SLICE-QUARRY-HILLS.md 10 | Grmalj's Water; Kraghak's Break; the Khagan's Old Land |
| Two bodies that part | SLICE-QUARRY-HILLS.md 10 | Kilgar on his wolf; the wolf riders |
| `mends` | SLICE-QUARRY-HILLS.md 10 | the vukodlak; Kraghak's trolls |
| Blows that do not count | SLICE-QUARRY-HILLS.md 10 | the Oak; the Khagan asleep; the cyclops but for his eye |
| One that keeps off fire | SLICE-SALTMARSH.md 10 | the Behemoth, turned |
| A hand unseen | SLICE-SALTMARSH.md 10 | the Breaker's tent (PB-K2); the cutters' path (PM-B29) |
| A count the server keeps | SLICE-MIRINE.md 10 | what the hind leads to (PM-B23): a fire, a saw-pit or a grey root, by what the server has done |
| A ride | SLICE-MIRINE.md 10 | the winged horse: one rider, once a season, and never to a war |

A hand that may not strike is this land's rule: the Court's whole line is things not done.
Weather is its second, and the summit is nothing without it.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A flyer that lands | `sprite`, `winged_horse`, `eagle`, `griffin`, `wyvern` | the body's own mannequin |
| A small body | `sprite` | a built body, drawn to scale |
| The four-legged rig | `bear`, `vukodlak`, `black_dog`, `white_dog`, `shepherds_wolf`, `white_hind`, `unicorn`, `centaur`, `winged_horse`, `griffin`, `drake_electric` | the body's own mannequin |
| A tree that walks | `walking_oak`, `old_oak`, `oak_root` | the body's own mannequin |
| A shapeless body | `thorn_elemental`, `wind_elemental`, `storm_elemental`, `rime_elemental` | the body's own mannequin |
| A dragon whole | `grmalj`, `grmalj_claw`, `grmalj_tail` | nothing: it needs it |
| A great beast in three bodies | `behemoth`, `behemoth_foot` | the body's own mannequin |
| A big body | `cyclops`, `khagan` | a built body, drawn to scale |
| 9 looks on built rigs | `cutter`, `elf`, `satyr`, `wizard`, `pale_archer`, `dark_vila`, `tudun_goras`, `tudun_kilgar`, `tudun_kraghak` | the built bodies named in the rows |
| 12 faces | the people | the six townspeople that are built |
| Props | an acorn, axes in tree-tops, lamps, nine drums, three horse-tail standards, four chains and posts, a hammer, a denar, a caul-thread, a long spear, milk | none |
| The map | a camp, a grove, a stair with cells and a stone, a summit with one tree, cliffs, a pass, a tarn, a cave of roots, a fort of nine banks round a hollow | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 362 strings, each under its key, against `assets/words/lint.toml` as it stands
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

The Ring is for twelve, and BOSSES.md has it as three fights and a sleeper. Whether its nine
banks are one place or nine is the map's to say; the posts here are one to a governor.
