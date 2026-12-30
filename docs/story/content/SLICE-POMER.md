# Pomer sheet (story content 15, v0)

Every row a builder would add to make Pomer playable, in the engine's own formats, as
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
| Places | 20 words rows | the king's hall, the bishop's church, the kindreds' halls and the harbour stair, none of which is built |
| Creatures | 11 kinds at their posts: 7 built, 2 from earlier sheets, 2 new rows | the looks of section 11 |
| Bosses | 2 | the rules of section 10 |
| New abilities | 3 rows, 3 of which load today | nothing |
| People | 28 rows and their words | the quest table |
| Quests | 40 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 24 bodies at 12 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. Pomer is the one land that is partly
built: the Yard, the Square, the Smithy, the Market, the Tavern, the Undercroft, the Warden
and the Rite are in the tree, and START.md has that first hour. This sheet is what the city
gives after it. Nothing here opens a land. Most of it is talk: four of its forty quests are
fights.

## 2. The walk

What a character does in the city, start to end. Every step is a quest of section 8. All of
it is open to whoever is sworn, and almost none of it is in any order.

1. **The hall.** The steward's grain is going somewhere by night (PM-C1). The ban's summons
   goes round the kindreds' halls, and each head's answer is carried back as it was given
   (PM-C2). The chamberlain sells the traitor's seven one name at a time, a proof for a name
   (PM-C5). The door-keeper has a tally he will not burn alone (PM-C6).
2. **The kindreds.** A belt in pawn at the Smithy (PM-K1). Twelve widows' words, written
   where a plain reader can say them (PM-K2). A boy who wants another name (PM-K3). One
   question to the traitor's daughter (PM-K4). A twelfth oath for a carter (PM-K5). The
   Writer's stone at the bishop's door, and three messages either way (PM-K6).
3. **The two clergies.** An old priest in the bishop's prison (PM-L2). One feather, and two
   who asked for it (PM-L3). What the traitor swore in 1075 (PM-L4). The archdeacon's
   question about a Frostweaver (PM-L5). A lesson read on a feast, in the people's letters
   (PM-L6). Oil for a bell that is not rung (PM-L7).
4. **Envoys and strangers.** A paper with the kingdom's own seal under it (PM-E1). Rome's
   clerk wants an answer in writing (PM-E2). A ship's mark in a slaver's ledger (PM-E3). A
   Norman sells a secret for a bout (PM-E4). A goblin in the stocks counts for his supper
   (PM-E5). A lamp answers one question (PM-E6).
5. **The Arena.** One bout, as it is built (PM-A1). Three masters, each beaten only by his
   own lesson (PM-A2). Live coals across the sand (PM-A3). Twelve blows on one beat
   (PM-A4).
6. **Under the city.** The footing gang goes down past the Warden to a stair whose steps are
   higher than a man (PM-F1). A doorway shut with red clay, and who hears of it first
   (PM-F2). A finger of dripstone for the monk who counts (PM-F3). Behind the seal a table is
   laid, and something is still laying it (PM-F4). The king asks whether it is better shut
   (PM-F5).
7. **Nine steps of seven bodies.** A Soldier stands the dusk watch (PM-B1). A Veteran tells
   the notary what he did (PM-B3), and later what he saw (PM-B19). A Brute carries a block
   up a stair (PM-B5). A Sorceress keeps a name three times (PM-B9). An Elder leaves a book
   to be copied (PM-B28). A Whelp runs a message along the wall (PM-B13) and brings back the
   king's horse (PM-B14). A Thief takes a letter from a table (PM-B15).

## 3. Places

Twenty places that are not built, all inside the wall or under it. The built places keep
their keys, and the table after the rows says what each is in the story. Eight more places
of the city are on earlier sheets, with the halls of the land each kindred keeps.

```toml
[place.pomer]
name = "Pomer"
the = "Pomer"
line = "The king's city: white stone and red tile inside a wall, under the Bell Tower."

[place.counting_room]
name = "Counting Room"
the = "the counting room"
line = "The steward's room off the king's hall. Split tallies, and very little silver."

[place.muster_ground]
name = "Muster Ground"
the = "the muster ground"
line = "Open ground inside the north gate. The ban counts here who will ride."

[place.hall_door]
name = "Hall Door"
the = "the door of the king's hall"
line = "The door of the king's hall. Fewer come to it each month."

[place.stables]
name = "Stables"
the = "the stables"
line = "By the north gate. Forty horses fit to ride, and the king wants every one."

[place.svacici_hall]
name = "Svacici Hall"
the = "the hall of the Svacici"
line = "The last king's kindred's hall: few, proud and poor."

[place.subici_hall]
name = "Subici Hall"
the = "the hall of the Subici"
line = "The richest hall in Pomer. Its carts carry the stone."

[place.cudomirici_hall]
name = "Cudomirici Hall"
the = "the hall of the Cudomirici"
line = "The hall nearest the Bell Tower. Its priests use the people's letters."

[place.karinjani_hall]
name = "Karinjani Hall"
the = "the hall of the Karinjani"
line = "A quiet hall. Its head is mostly at the falls."

[place.law_bench]
name = "Law-bench"
the = "the law-bench"
line = "A stone bench in the Square. Twelve swear here, or a man has an opinion."

[place.side_chapel]
name = "Side Chapel"
the = "the side chapel"
line = "A chapel of the bishop's church, lent to the people's rite month by month."

[place.nuns_house]
name = "Nuns' House"
the = "the nuns' house"
line = "In the old orchard the city may be named for. The book of women is kept here."

[place.bishops_prison]
name = "Bishop's Prison"
the = "the bishop's prison"
line = "A cell under the bishop's church. One old priest has been in it thirty years."

[place.envoys_house]
name = "Envoy's House"
the = "the envoy's house"
line = "A good house near the hall. The foreign king's bishop waits in it."

[place.clerks_room]
name = "Clerk's Room"
the = "the clerk's room"
line = "A rented room by the bishop's church. Rome's clerk counts what he is owed."

[place.harbour_stair]
name = "Harbour Stair"
the = "the harbour stair"
line = "Steps down to the water. Venice buys here, and takes a tenth."

[place.the_stocks]
name = "The Stocks"
the = "the stocks"
line = "By the north gate. A goblin sits in them, counting."

[place.the_footing]
name = "The Footing"
the = "the Footing"
line = "The lowest course under the Undercroft. It was here before the city."

[place.sealed_doorway]
name = "Sealed Doorway"
the = "the sealed doorway"
line = "A doorway in the low course, shut with red clay. The gang has told nobody."

[place.sealed_hall]
name = "Sealed Hall"
the = "the sealed hall"
line = "A hall of the first age. A table as high as a house, laid."
```

**The built places, and what each is in the story** (LAND.md 2). The keys are the tree's and
stay. Whether a built name gives way to the story's is the director's to say.

| Built key | Its `name` today | In the story |
|---|---|---|
| `town`, `city` | Town, City | Pomer |
| `gateway`, `yard`, `yard_ring` | Gateway, Training Yard, Sparring Ring | the south gate and the host's training ground |
| `square`, `well` | Square, Well | the old forum; the well is the Spinner's, or Saint Mary's |
| `smithy`, `market`, `tavern` | Smithy, Market, Tavern | the king's smith; the traders the five ways still let through; where a squad is hired |
| `bell_tower`, `altar` | Bell Tower, Altar | the upper stone, straight above the first |
| `dungeon`, `threshold`, `gate`, `hall`, `antechamber`, `warden`, `altar_room` | Dungeon and its rooms | the Undercroft, held shut from outside; the first stone is behind the Warden |
| `arena_gate`, `arena` | Arena Gate, Arena | the east gate, and the ring of stone at the edge of Mirine |
| `north_gate` | North Gate | the gate to the Quarry Hills and the King's Road; the Mogorovici keep it |
| `castle` | Castle | the king's hall stands here, if the map's hill is kept: `kings_hall` (SLICE-QUEENS-VALE.md 3) |
| `storehouse` | Storehouse | the bailiff's, by the Market |

**The twelve kindreds and their halls.** Each kindred has a hall in Pomer, or will. The
Karinjani and the Lapcani are counted as one of the twelve.

| Kindred | Head | Hall | The head's row |
|---|---|---|---|
| Svacici | Zelimir | `svacici_hall` | here |
| Subici | Hvalimir | `subici_hall` | SLICE-QUARRY-HILLS.md 7: he stands in Klesari |
| Kacici | Vojmir | `kacic_hall` | SLICE-UNSWORN-SHORE.md 7 |
| Gusici | Desimir | `desimirs_hall`, the Gusici Hall | SLICE-PERUNS-BROW.md 7 |
| Mogorovici | Mratin; the ban is his kinsman | `north_gate`, which they keep | here |
| Lapcani | Budislav | `lapcani_hall` | SLICE-PONOR.md 7 |
| Karinjani | Prvoslav | `karinjani_hall` | SLICE-PONOR.md 7: he stands at Slapovi |
| Kukari | Dobromisl the judge | `law_bench`, in the Square | SLICE-QUEENS-VALE.md 7 |
| Cudomirici | Cudomir | `cudomirici_hall` | here |
| Tugomirici | Stana; her father keeps the Watch | `tugomirici_hall` | SLICE-FIVE-CHURCHES.md 7 |
| Jamometici | Dobroslava | `jamometici_hall` | SLICE-FIVE-CHURCHES.md 7 |
| Polecici | Ljudogoj | none yet: he is in the Saltmarsh | SLICE-SALTMARSH.md 7 |
| Lasnicici | nobody: one child is left, in the Vale | none | SLICE-QUEENS-VALE.md 7 |

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the Yard | `dummies` | `dummy` × 6 | always | as built |
| the Sparring Ring | `masters` | `yard_master` × 3 | always | as built; PM-A2: each falls only to his own lesson |
| the Undercroft's Gate | `gate` | `shieldbearer` × 1 | always | as built |
| the Undercroft's Hall | `hall` | `cutthroat` × 3 | always | as built |
| the doors of the Hall | `hall_doors` | `sentinel` × 2 | always | BESTIARY.md's post: the row is built, and no built map posts one |
| the Antechamber | `antechamber` | `venomer` × 2 | always | as built |
| the Warden's Chamber | `warden` | `warden` × 1 | always | as built: the Warden |
| the sealed doorway, two niches | `niches` | `clay_watchman` × 2 | when the seal is broken | PM-F4 |
| the sealed hall | `steward` | `sealed_steward` × 1 | when the seal is broken | PM-F4: the Sealed Steward |
| the Arena | `bout` | `amik_bout` × 1 | when the bout is agreed | PM-E4: to three falls |
| the Arena, a post on the sand | `post` | `dummy` × 1 | when twelve are met | PM-A4: twelve blows on one beat, three beats running |
| the Arena Gate | `night_road` | `orko` × 1 | night | a ride to the Arena and back |

By kind: `dummy` 7, `yard_master` 3, `cutthroat` 3, `sentinel` 2, `venomer` 2, `clay_watchman`
2, `shieldbearer` 1, `warden` 1, `sealed_steward` 1, `amik_bout` 1, `orko` 1.

The first seven posts are the built town and dungeon, counted from the maps: six dummies,
one shield-bearer, three cutthroats, two venomers, the Warden. The town map places four
`yard_master`; the story names three, Hranimir, Borna and Gojslav. `clay_watchman` is
SLICE-SALTMARSH.md's and `orko` is SLICE-MIRINE.md's. Two fights here are bouts and are not
in BOSSES.md: Amik's, and the three masters'. Nobody dies in either.

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `dummy` | built: `assets/content/creatures.toml` |
| `yard_master` | built: `assets/content/creatures.toml` |
| `shieldbearer` | built: `assets/content/creatures.toml` |
| `cutthroat` | built: `assets/content/creatures.toml` |
| `sentinel` | built: `assets/content/creatures.toml` |
| `venomer` | built: `assets/content/creatures.toml` |
| `warden` | built: `assets/content/creatures.toml` |
| `clay_watchman` | SLICE-SALTMARSH.md 4 |
| `orko` | SLICE-MIRINE.md 4 |

2 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

`amik_bout` has no entry in BESTIARY.md: he is PEOPLE.md 4's, and this row is what he rides
out as. The Sealed Steward's Fights line gives `overhead`; here the dish he carries is a row
of its own.

```toml
[[creature]]
key = "sealed_steward"
name = "Sealed Steward"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["ground", "fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1500
might = 2.0
stagger_threshold = 400
primary = "fire_blow"
secondary = "slam"
actives = ["carry", "table_sweep", "lamp_light", "earthshaker"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# goes_to = { on = "a vessel upset", spot = "the vessel", does = "sets it right" }    # it leaves the fight to do it (SLICE-QUARRY-HILLS.md 10)
# takes = { all = 0, unless = "it is setting a vessel right" }    # its back is the only opening (SLICE-QUARRY-HILLS.md 10)
# six vessels, and each can be upset once (section 10)
[creature.loot]
components = 3
standard = ["core/bronze", "frame/oak", "catalyst/ember"]
top = ["core/steel", "frame/ironwood", "catalyst/ember"]
coin = 2

[[creature]]
key = "amik_bout"
name = "Amik the Norman"
frame = "striker"              # no model: rider, a new rig
aspects = []
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 600
might = 1.4
primary = "spear"
secondary = "shield_bash"
actives = ["trample", "charge"]
sight = 500
leash = 800
respawn_s = 600
# bout = { falls = 3 }                 # nobody dies, and a body that is down is not struck (SLICE-QUARRY-HILLS.md 10)
# rider = "a knight"                   # root the horse and he is on foot (SLICE-QUARRY-HILLS.md 10)
# he is a man of a living nation, and a person (section 7): this is his body for the bout
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. One is written here, since the row has no entry there or
is one body of several: `amik_bout`.

```toml
[creature.sealed_steward]
name = "Sealed Steward"
a = "Sealed Steward"
line = "A servant of fired clay, three metres of it, still laying a table for a Giant."
tip = "Upset something on the table. It stops to set it right, and turns its back."

[creature.amik_bout]
name = "Amik the Norman"
a = "Amik"
line = "A Norman knight on a tall horse. He fights as his people ride."
tip = "A lane, a turn, a lane. Step off the lane, and strike him in the turn."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 The Warden

Rank V, for one, and built: the last room of the Undercroft, in front of the first stone. His
three blows are rows in the tree.

| Blow | Built as | Waits for |
|---|---|---|
| Quake | `quake`, which is built | nothing |
| Stone Throw | `stone_throw`, which is built | nothing |
| Stomp | `stomp`, which is built | nothing |

BOSSES.md asks three lines of him and nothing else: a line said before a blow
(SLICE-QUARRY-HILLS.md 10).

### 5.2 The Sealed Steward

Rank V, for one or a few: a servant of fired clay in a hall of the first age, still laying a
table as high as a house. It works, and fights whoever is in the way of the work.

| Blow | Built as | Waits for |
|---|---|---|
| Carry | `carry` (section 6) | nothing |
| Sweep | `table_sweep` (section 6) | nothing |
| Lamp | `lamp_light` (section 6) | nothing |
| A vessel upset | nothing | a thing set right (section 10): it stops everything and turns its back |

There are six vessels, and its back is the only opening. Two clay watchmen stand in the niches
of the doorway and wake when the seal is broken. It drops no Giant Bone: it is a house, not a
Giant.

## 6. New abilities

3 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `carry` | yes | nothing |
| `table_sweep` | yes | nothing |
| `lamp_light` | yes | nothing |

From earlier sheets, used here: `trample` (SLICE-QUARRY-HILLS.md 6).

`trample` is SLICE-QUARRY-HILLS.md's: it is Amik's lane.

```toml
# A dish the size of a cart, set down where it is looking.
[[ability]]
key = "carry"
name = "Carry"
slot = "active"
creature = true
cooldown_ms = 8000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 900
[ability.step.area_effect]
shape = { cylinder = { radius = 110, height = 192 } }
origin = { aim = 700 }
delay_ms = 900
damage = { amount = 30, type = "blunt", knockback = 250, stagger = 80 }
falloff = "none"
max_targets = 6
requires_los = false
exclude_actor = true

# One arm along the table's edge: a wide arc, and a long way down.
[[ability]]
key = "table_sweep"
name = "Table Sweep"
slot = "active"
creature = true
cooldown_ms = 7000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 160, arc = 160, half_height = 40, windup_ms = 900, active_ms = 80, recovery_ms = 600, damage = { amount = 22, type = "blunt", knockback = 400, stagger = 60 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 30 }

# The light in its chest, let out in a cone. It leaves Burning.
[[ability]]
key = "lamp_light"
name = "Lamp"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 10000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1000
[ability.step.area_effect]
shape = { cone = { length = 400, half_angle = 25 } }
origin = "self_feet"
damage = { amount = 20, type = "fire", knockback = 0, stagger = 30 }
effects = [ { status = "burn", duration_ms = 6000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = true
exclude_actor = true
```

### 6.1 Their words

```toml
[ability.carry]
name = "Carry"
line = "It lifts a dish the size of a cart. Do not be under where it sets it down."

[ability.table_sweep]
name = "Table Sweep"
line = "It wipes the table's edge with one arm. Step off the edge."

[ability.lamp_light]
name = "Lamp"
line = "The light in its chest brightens, and a cone is marked. Stand aside, or burn."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Branigoj | `branigoj` | Muster Ground | 1. Pomer: the king and the court |
| Domavit | `domavit` | Counting Room | 1. Pomer: the king and the court |
| Borna | `borna` | Sparring Ring | 1. Pomer: the king and the court |
| Ostroslav | `ostroslav` | King's Hall | 1. Pomer: the king and the court |
| Dragobor | `dragobor` | Stables | 1. Pomer: the king and the court |
| Gostimir | `gostimir` | Hall Door | 1. Pomer: the king and the court |
| Zelimir | `zelimir` | Svacici Hall | 2. Pomer: the twelve kindreds |
| Mratin | `mratin` | North Gate | 2. Pomer: the twelve kindreds |
| Klaudija | `klaudija` | Lapcani Hall | 2. Pomer: the twelve kindreds |
| Cudomir | `cudomir` | Cudomirici Hall | 2. Pomer: the twelve kindreds |
| Zvonigoj | `zvonigoj` | Jamometici Hall | 2. Pomer: the twelve kindreds |
| Majo | `majo` | Bishop's Church | 3. Pomer: the two clergies |
| Marusa | `marusa` | Nuns' House | 3. Pomer: the two clergies |
| Stas | `stas` | Side Chapel | 3. Pomer: the two clergies |
| Ulf | `ulf` | Bishop's Prison | 3. Pomer: the two clergies |
| Mihajlo | `mihajlo` | Envoy's House | 4. Pomer: envoys and strangers |
| Donat | `donat` | Clerk's Room | 4. Pomer: envoys and strangers |
| Hicela | `hicela` | Harbour Stair | 4. Pomer: envoys and strangers |
| Amik | `amik` | Tavern | 4. Pomer: envoys and strangers |
| Solmir | `solmir` | Market | 4. Pomer: envoys and strangers |
| Skrip | `skrip` | The Stocks | 4. Pomer: envoys and strangers |
| The Three | `the_three` | Altar | 4. Pomer: envoys and strangers |
| Mila | `mila` | Threshold | 5. Pomer: the townspeople |
| Janja | `janja` | Threshold | 5. Pomer: the townspeople |
| Viseslav | `viseslav` | Tavern | 5. Pomer: the townspeople |
| Jakov | `jakov` | Tavern | 5. Pomer: the townspeople |
| Miroslav | `miroslav` | Tavern | 5. Pomer: the townspeople |
| Dobra | `dobra` | Tavern | 5. Pomer: the townspeople |

From earlier sheets, giving quests here: `chamberlain` (SLICE-QUEENS-VALE.md 7), `dobroslava`
(SLICE-FIVE-CHURCHES.md 7), `dragamuz` (SLICE-MIRINE.md 7), `gaudencije` (SLICE-PONOR.md 7),
`hranimir` (SLICE-SALTMARSH.md 7), `judge` (SLICE-QUEENS-VALE.md 7), `king` (SLICE-PONOR.md
7), `kremen` (SLICE-QUARRY-HILLS.md 7), `notary` (SLICE-QUEENS-VALE.md 7), `vidomira`
(SLICE-FIVE-CHURCHES.md 7), `writer` (SLICE-QUEENS-VALE.md 7), `zdeslav`
(SLICE-FIVE-CHURCHES.md 7).

The lent squad and the four for hire are built as `builds.toml` rows. Their rows here are the
same people standing where they wait, so that they can be asked something (section 10).
Hvalimir and Prvoslav have one row each, in the land they keep; for the muster they are at
home in Pomer. The Three are at the altar only on the night of a character's Rite. Solmir is
a lamp until somebody lights it (PM-L3).

```toml
[[creature]]
key = "branigoj"
name = "Branigoj"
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
role = "branigoj"

[[creature]]
key = "domavit"
name = "Domavit"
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
role = "domavit"

[[creature]]
key = "borna"
name = "Borna"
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
role = "borna"

[[creature]]
key = "ostroslav"
name = "Ostroslav"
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
role = "ostroslav"

[[creature]]
key = "dragobor"
name = "Dragobor"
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
role = "dragobor"

[[creature]]
key = "gostimir"
name = "Gostimir"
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
role = "gostimir"

[[creature]]
key = "zelimir"
name = "Zelimir"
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
role = "zelimir"

[[creature]]
key = "mratin"
name = "Mratin"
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
role = "mratin"

[[creature]]
key = "klaudija"
name = "Klaudija"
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
role = "klaudija"

[[creature]]
key = "cudomir"
name = "Cudomir"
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
role = "cudomir"

[[creature]]
key = "zvonigoj"
name = "Zvonigoj"
model = "weaponsmith"
scale = 0.6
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
role = "zvonigoj"

[[creature]]
key = "majo"
name = "Majo"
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
role = "majo"

[[creature]]
key = "marusa"
name = "Marusa"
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
role = "marusa"

[[creature]]
key = "stas"
name = "Stas"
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
role = "stas"

[[creature]]
key = "ulf"
name = "Ulf"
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
role = "ulf"

[[creature]]
key = "mihajlo"
name = "Mihajlo"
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
role = "mihajlo"

[[creature]]
key = "donat"
name = "Donat"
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
role = "donat"

[[creature]]
key = "hicela"
name = "Hicela"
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
role = "hicela"

[[creature]]
key = "amik"
name = "Amik"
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
role = "amik"

[[creature]]
key = "solmir"
name = "Solmir"
holds = ""
frame = "striker"              # no model: a brass lamp that speaks (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "solmir"

[[creature]]
key = "skrip"
name = "Skrip"
scale = 0.6
holds = ""
frame = "striker"              # no model: a goblin, a small body (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "skrip"

[[creature]]
key = "the_three"
name = "The Three"
holds = ""
frame = "striker"              # no model: three women spinning, one body (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "the_three"

[[creature]]
key = "mila"
name = "Mila"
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
role = "mila"

[[creature]]
key = "janja"
name = "Janja"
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
role = "janja"

[[creature]]
key = "viseslav"
name = "Viseslav"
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
role = "viseslav"

[[creature]]
key = "jakov"
name = "Jakov"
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
role = "jakov"

[[creature]]
key = "miroslav"
name = "Miroslav"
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
role = "miroslav"

[[creature]]
key = "dobra"
name = "Dobra"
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
role = "dobra"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md.

```toml
[person.branigoj]
name = "Branigoj"
a = "the ban"
line = "The ban, of the Mogorovici. He holds the land when the king is away."
hello = "A ban holds the land when the king is away. I held it forty days, after Gvozd."
prompt = "Talk to the ban"

[person.domavit]
name = "Domavit"
a = "Domavit"
line = "The palace steward, of the Subici. He wants the hall fed until spring."
hello = "Two silver. Do not look at me like that. It is two more than the king has."
prompt = "Talk to Domavit"

[person.borna]
name = "Borna"
a = "Borna"
line = "A sparring master. He wants one pupil in ten to live through the spring."
hello = "Again. Slower. You are not late, you are early."
prompt = "Talk to Borna"

[person.ostroslav]
name = "Ostroslav"
a = "Ostroslav"
line = "The king's sword-bearer. He carries a plain iron sword from the Yard."
hello = "It is a plain sword. The other one was prettier, and look whose it was."
prompt = "Talk to Ostroslav"

[person.dragobor]
name = "Dragobor"
a = "Dragobor"
line = "The master of horse. He wants remounts before the snow goes."
hello = "Forty horses fit to ride. He will take every one up the mountain. I know it."
prompt = "Talk to Dragobor"

[person.gostimir]
name = "Gostimir"
a = "Gostimir"
line = "The door-keeper of the king's hall. He notices who no longer comes."
hello = "Fewer come each month. I notice who. That is the whole office now."
prompt = "Talk to Gostimir"

[person.zelimir]
name = "Zelimir"
a = "Zelimir"
line = "Head of the Svacici, the last king's kindred. They are owed by everybody."
hello = "We gave the kingdom a king. It was all we had."
prompt = "Talk to Zelimir"

[person.mratin]
name = "Mratin"
a = "Mratin"
line = "Head of the Mogorovici, keeper of the King's Road. The ban is his kinsman."
hello = "The road runs straight across that field. Nobody ever thought to bend it."
prompt = "Talk to Mratin"

[person.klaudija]
name = "Klaudija"
a = "Klaudija"
line = "The traitor's daughter. She married into the Lapcani as a child, by his wish."
hello = "I am his daughter. I was eleven. Ask me what you like, once."
prompt = "Talk to Klaudija"

[person.cudomir]
name = "Cudomir"
a = "Cudomir"
line = "Head of the Cudomirici. He keeps the priests who use the people's letters."
hello = "A people that cannot read its own oath will have it read to them. We saw how that went."
prompt = "Talk to Cudomir"

[person.zvonigoj]
name = "Zvonigoj"
a = "Zvonigoj"
line = "A boy of nine, named for the traitor. He lives under the table, or on the wall."
hello = "They named me for him. Can a name be changed? Who do I ask?"
prompt = "Talk to Zvonigoj"

[person.majo]
name = "Majo"
a = "the bishop"
line = "The pope's bishop, of the Latin rite. His church is the one the Templars passed by."
hello = "The legate gave the traitor a banner. I serve the same pope. Sit. It is a long answer."
prompt = "Talk to the bishop"

[person.marusa]
name = "Marusa"
a = "the abbess"
line = "The abbess. Her house writes down who was left."
hello = "Men write down who ruled. We write down who was left."
prompt = "Talk to the abbess"

[person.stas]
name = "Stas"
a = "Stas"
line = "A priest of the people's rite, in a side chapel by leave renewed each month."
hello = "I say it in the tongue God hears us swear in. The bishop calls that an error."
prompt = "Talk to Stas"

[person.ulf]
name = "Ulf"
a = "Ulf"
line = "The branded priest. Thirty years in the bishop's prison, and very old."
hello = "They burnt the letter on my face so that I would stop teaching it. Come closer."
prompt = "Talk to Ulf"

[person.mihajlo]
name = "Mihajlo"
a = "the envoy"
line = "A bishop, envoy of the foreign king. He is waiting, and is polite about it."
hello = "I am in no hurry. That is the whole of my embassy."
prompt = "Talk to the envoy"

[person.donat]
name = "Donat"
a = "Donat"
line = "The legate's clerk. He is owed the traitor's yearly promise to Rome."
hello = "Two hundred bezants a year, eight years. I have stopped asking. I only keep count."
prompt = "Talk to Donat"

[person.hicela]
name = "Hicela"
a = "Hicela"
line = "The Venetian factor. She buys salt, stone and old bone."
hello = "Venice does not take sides. Venice takes a tenth."
prompt = "Talk to Hicela"

[person.amik]
name = "Amik"
a = "Amik"
line = "A Norman knight, landless and well armed, from over the water."
hello = "My uncle took a king of yours prisoner once. I thought I should come and be useful."
prompt = "Talk to Amik"

[person.solmir]
name = "Solmir"
a = "the lamp"
line = "A genie in a brass lamp on Zlata's stall. Nobody here can light it."
hello = "Light me and I am yours for one question. Nobody here knows how."
prompt = "Speak to the lamp"

[person.skrip]
name = "Skrip"
a = "Skrip"
line = "A goblin in the stocks. He was taken counting carts above Klesari."
hello = "Forty-one carts. Thirty-eight oxen. One of your guards limps. I count. It is all I do."
prompt = "Talk to Skrip"

[person.the_three]
name = "The Three"
a = "the Three"
line = "Three women at the altar on the night of a Rite. They say what is spun."
hello = "We do not say what will be. We say what is spun. It is not the same."
prompt = "Stand before the Three"

[person.mila]
name = "Mila"
a = "Mila"
line = "The Mender of the lent squad. A lay sister of the abbess's house."
hello = "Keep me alive and I keep you alive. It is not a hard bargain."
prompt = "Talk to Mila"

[person.janja]
name = "Janja"
a = "Janja"
line = "The Frostweaver of the lent squad. A salt-worker's daughter, with a distaff."
hello = "What I freeze stays where it is. Hit it then."
prompt = "Talk to Janja"

[person.viseslav]
name = "Viseslav"
a = "Viseslav"
line = "The Blade, for hire. A man of the host, paid by the day."
hello = "A sword and a parry. Get me close to him, and then stand back."
prompt = "Talk to Viseslav"

[person.jakov]
name = "Jakov"
a = "Jakov"
line = "The Shade, for hire. He grew up under the custom house."
hello = "You will not see me until it is done. If you do, something has gone wrong."
prompt = "Talk to Jakov"

[person.miroslav]
name = "Miroslav"
a = "Miroslav"
line = "The Musketeer, for hire. He sold a field and two oxen for his gun."
hello = "One shot. Then it is quiet for a while. I like the quiet."
prompt = "Talk to Miroslav"

[person.dobra]
name = "Dobra"
a = "Dobra"
line = "The Shaman, for hire. A woman of the old way, with a hammer wound in briar."
hello = "Stand in my briars. They know whose side you are on."
prompt = "Talk to Dobra"
```

### 7.2 People of this land whose row is on an earlier sheet

| Person | Row | Row is on | Stands at |
|---|---|---|---|
| Marko Kovacevic | `king` | SLICE-PONOR.md 7 | King's Hall |
| Hranimir | `hranimir` | SLICE-SALTMARSH.md 7 | Sparring Ring |
| Gojslav | `gojslav` | SLICE-MIRINE.md 7 | Sparring Ring |
| Trpislav | `trpislav` | SLICE-QUEENS-VALE.md 7 | King's Hall |
| Milogost | `cupbearer` | SLICE-QUEENS-VALE.md 7 | King's Hall |
| Tjesimir | `chamberlain` | SLICE-QUEENS-VALE.md 7 | King's Hall |
| Ivan | `notary` | SLICE-QUEENS-VALE.md 7 | King's Hall |
| Hvalimir | `hvalimir` | SLICE-QUARRY-HILLS.md 7 | Klesari |
| Vojmir | `vojmir` | SLICE-UNSWORN-SHORE.md 7 | Kacici Hall |
| Desimir | `desimir` | SLICE-PERUNS-BROW.md 7 | Gusici Hall |
| Budislav | `budislav` | SLICE-PONOR.md 7 | Lapcani Hall |
| Prvoslav | `prvoslav` | SLICE-PONOR.md 7 | Slapovi |
| Dobromisl | `judge` | SLICE-QUEENS-VALE.md 7 | Square |
| Stana | `stana` | SLICE-FIVE-CHURCHES.md 7 | Tugomirici Hall |
| Dobroslava | `dobroslava` | SLICE-FIVE-CHURCHES.md 7 | Jamometici Hall |
| Gaudencije | `gaudencije` | SLICE-PONOR.md 7 | Bishop's Church |
| Drziha | `writer` | SLICE-QUEENS-VALE.md 7 | Bell Tower |
| Zdeslav | `zdeslav` | SLICE-FIVE-CHURCHES.md 7 | Bell Tower |
| Vida | `vida` | SLICE-PONOR.md 7 | Well |
| Kremen | `kremen` | SLICE-QUARRY-HILLS.md 7 | Lowest Stair |
| Vidomira | `vidomira` | SLICE-FIVE-CHURCHES.md 7 | Room over the Market |
| Godeslav | `godeslav` | SLICE-MIRINE.md 7 | Threshold |

### 7.3 People of this land who are built

Seven of PEOPLE.md 5 are the townspeople the tree has. Their keys and their `name`, which is
the trade a newcomer reads, stay. What is proposed is one word each: a `line` that says who it
is, and a `hello` for the two who have none and give or take a quest.

| Person | Built row | Its `name` today | Stands at | In PEOPLE.md |
|---|---|---|---|---|
| Kresovit | `person.smith` | Smith | Smithy | 5. Pomer: the townspeople |
| Ratigoj | `person.weapons` | Weapon Seller | Market | 5. Pomer: the townspeople |
| Bratoslav | `person.armour` | Armour Seller | Market | 5. Pomer: the townspeople |
| Radmila | `person.supplies` | Supplier | Market | 5. Pomer: the townspeople |
| Zlata | `person.fine` | Fine Goods | Market | 5. Pomer: the townspeople |
| Dobrogost | `person.storage` | Storekeeper | Storehouse | 1. Pomer: the king and the court |
| Radogost | `person.tavern` | Tavern | Tavern | 5. Pomer: the townspeople |

```toml
[person.smith]
line = "Kresovit, the king's smith. He sells parts, and forges them into weapons and armour."

[person.weapons]
line = "Ratigoj. He sells finished weapons. A spear went through his knee."

[person.armour]
line = "Bratoslav. He sells armour, helms and shields, and buys back what has holes in it."

[person.supplies]
line = "Radmila. She sells bandages and shot, and winds bandages while she talks."

[person.fine]
line = "Zlata. She sells rings and the best-made gear in town, and a lamp she cannot sell."

[person.storage]
line = "Dobrogost the bailiff. He keeps what you do not want to carry."
hello = "What is left with me is here when you come back. That is all a bailiff is."

[person.tavern]
line = "Radogost's house. Hire another player's character for twelve hours, or offer yours."
hello = "A sword for twelve hours. What he does in the thirteenth is not my affair."
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 40 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-C1 The king's bread | `domavit` | nothing | PM-K2 |
| PM-C2 The muster | `branigoj` | nothing | PM-K1 |
| PM-C5 One name at a time | `chamberlain` | PM-C4, QV-H4 (Monastery Valley); one proof for each of five visits (section 14) | SM-H1 (The Saltmarsh), MI-H1 (Mirine), US-H1 (The Unsworn Shore), PO-H1 (The Ponor), FC-W1 (The Five Churches) |
| PM-C6 The door-keeper's tally | `gostimir` | nothing | GV-R2 (Gvozd) |
| PM-K1 A debt of honour | `zelimir` | nothing | none |
| PM-K2 Twelve empty places | `dobroslava` | nothing | FC-N1 (The Five Churches) |
| PM-K3 A name for the boy | `zvonigoj` | nothing | none |
| PM-K4 Ask me once | `klaudija` | nothing | GV-C2 (Gvozd) |
| PM-K5 The twelfth | `judge` | nothing | QH-T7 (Quarry Hills) |
| PM-K6 Stone and chisels | `cudomir` | nothing | PM-L6 |
| PM-L2 The branded priest | `stas` | PM-L1 | none |
| PM-L3 One feather | `marusa` | a feather of the Firebird, at the Arena | PM-E6 |
| PM-L4 A long answer | `majo` | PM-C7; the Latin letters | PM-E2 |
| PM-L5 The archdeacon's question | `gaudencije` | nothing | none |
| PM-L6 The feast in two tongues | `stas` | PM-L1; the people's letters; any feast of the year | FC-D3 (The Five Churches) |
| PM-L7 His bell | `zdeslav` | nothing | FC-R4 (The Five Churches) |
| PM-E1 The paper with the seal | `mihajlo` | nothing | PM-C4 |
| PM-E2 Two hundred bezants | `donat` | nothing | none |
| PM-E3 A tenth | `hicela` | MI-H3 (Mirine) | none |
| PM-E4 A bout for a secret | `amik` | nothing | GV-R1 (Gvozd) |
| PM-E5 To the man | `skrip` | nothing | QH-T3 (Quarry Hills) |
| PM-E6 One question | `solmir` | PM-L3; the feather given to Zlata | none |
| PM-A1 First sand | `hranimir` | nothing | PM-A2 |
| PM-A2 Three masters | `borna` | PM-A1 | PM-A4 |
| PM-A3 One brazier | `dragamuz` | nothing | none |
| PM-A4 On one note | `zdeslav` | PM-A2; twelve sworn | FC-R3 (The Five Churches) |
| PM-B1 Soldier: the dusk watch | `hranimir` | nothing | PM-B2 (Monastery Valley) |
| PM-B3 Veteran: before he is asked | `notary` | nothing | PM-B4 (Mirine) |
| PM-B19 Veteran: one who was there | `notary` | PM-B4 (Mirine), PO-H4 (The Ponor) | PM-B20 (The Five Churches) |
| PM-B5 Brute: strong from work | `kremen` | nothing | PM-B6 (Quarry Hills), PM-F1 |
| PM-B9 Sorceress: whom she does not name | `vidomira` | nothing | PM-B10 (Monastery Valley) |
| PM-B28 Elder: the copy | `writer` | PM-B12 (The Five Churches); before the muster | GV-R2 (Gvozd) |
| PM-B13 Whelp: taller than he is | `hranimir` | nothing | PM-B14 |
| PM-B14 Whelp: the king's horse | `dragobor` | PM-B13 | PM-B29 (Perun's Brow), FC-W3 (The Five Churches) |
| PM-B15 Thief: if it pays | `gostimir` | nothing | PM-B16 (The Unsworn Shore) |
| PM-F1 What has fallen | `kremen` | PM-B5 or QH-S3 (Quarry Hills); the Warden put down | PM-F2 |
| PM-F2 The sealed doorway | `kremen` | PM-F1 | PM-F3 |
| PM-F3 Two readers | `writer` | PM-F2 | PM-F4 |
| PM-F4 The table that is laid | `kremen` | PM-F3 | PM-F5 |
| PM-F5 Seal it again | `king` | PM-F4 | QV-F1 (Monastery Valley) |

Twenty-seven more quests have a Pomer number and are done elsewhere: PM-C3, PM-C4, PM-C7 and
PM-L1 on SLICE-QUEENS-VALE.md, and twenty-three of the bodies' steps in the land each is
walked in (GRAPH.md 3). Of those, the five walked at Gvozd are on SLICE-GVOZD.md, and the
four walked in the Vale on SLICE-QUEENS-VALE-REST.md. The nine steps here are a Soldier's first, a
Veteran's first and third, a Brute's first, a Sorceress's first, an Elder's fourth, a
Whelp's first and second and a Thief's first.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_c1"
giver = "domavit"
place = "counting_room"
kinds = ["find", "choose"]
needs = []
opens = ["pm_k2"]
reward = { coin = 1 }

[[quest]]
key = "pm_c2"
giver = "branigoj"
place = "muster_ground"
kinds = ["carry", "hear"]
needs = []
opens = ["pm_k1"]
reward = { coin = 0 }

[[quest]]
key = "pm_c5"
giver = "chamberlain"
place = "kings_hall"
kinds = ["choose"]
needs = [["pm_c4"], ["qv_h4"]]
opens = ["sm_h1", "mi_h1", "us_h1", "po_h1", "fc_w1"]
# also: one proof for each of five visits (section 14)
reward = { coin = 0 }

[[quest]]
key = "pm_c6"
giver = "gostimir"
place = "hall_door"
kinds = ["choose"]
needs = []
opens = ["gv_r2"]
reward = { coin = 0 }

[[quest]]
key = "pm_k1"
giver = "zelimir"
place = "svacici_hall"
kinds = ["promise"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "pm_k2"
giver = "dobroslava"
place = "jamometici_hall"
kinds = ["carry"]
needs = []
opens = ["fc_n1"]
reward = { coin = 0 }

[[quest]]
key = "pm_k3"
giver = "zvonigoj"
place = "jamometici_hall"
kinds = ["choose"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "pm_k4"
giver = "klaudija"
place = "lapcani_hall"
kinds = ["choose"]
needs = []
opens = ["gv_c2"]
reward = { coin = 0 }

[[quest]]
key = "pm_k5"
giver = "judge"
place = "law_bench"
kinds = ["hear", "choose"]
needs = []
opens = ["qh_t7"]
reward = { coin = 0 }

[[quest]]
key = "pm_k6"
giver = "cudomir"
place = "cudomirici_hall"
kinds = ["carry", "choose"]
needs = []
opens = ["pm_l6"]
reward = { coin = 0 }

[[quest]]
key = "pm_l2"
giver = "stas"
place = "side_chapel"
kinds = ["choose"]
needs = [["pm_l1"]]
opens = []
reward = { coin = 0 }

[[quest]]
key = "pm_l3"
giver = "marusa"
place = "nuns_house"
kinds = ["choose"]
needs = []
opens = ["pm_e6"]
# also: a feather of the Firebird, at the Arena
reward = { coin = 0 }

[[quest]]
key = "pm_l4"
giver = "majo"
place = "bishops_church"
kinds = ["read"]
needs = [["pm_c7"]]
opens = ["pm_e2"]
# also: the Latin letters
reward = { coin = 0 }

[[quest]]
key = "pm_l5"
giver = "gaudencije"
place = "bishops_church"
kinds = ["choose"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "pm_l6"
giver = "stas"
place = "side_chapel"
kinds = ["read"]
needs = [["pm_l1"]]
opens = ["fc_d3"]
# also: the people's letters; any feast of the year
reward = { coin = 0 }

[[quest]]
key = "pm_l7"
giver = "zdeslav"
place = "bell_tower"
kinds = ["read"]
needs = []
opens = ["fc_r4"]
reward = { coin = 0 }

[[quest]]
key = "pm_e1"
giver = "mihajlo"
place = "envoys_house"
kinds = ["read"]
needs = []
opens = ["pm_c4"]
reward = { coin = 0 }

[[quest]]
key = "pm_e2"
giver = "donat"
place = "clerks_room"
kinds = ["bargain"]
needs = []
opens = []
reward = { coin = 1 }

[[quest]]
key = "pm_e3"
giver = "hicela"
place = "harbour_stair"
kinds = ["find", "choose"]
needs = [["mi_h3"]]
opens = []
reward = { coin = 2 }

[[quest]]
key = "pm_e4"
giver = "amik"
place = "tavern"
kinds = ["fight"]
needs = []
opens = ["gv_r1"]
reward = { coin = 0 }

[[quest]]
key = "pm_e5"
giver = "skrip"
place = "the_stocks"
kinds = ["bargain", "choose"]
needs = []
opens = ["qh_t3"]
reward = { coin = 0 }

[[quest]]
key = "pm_e6"
giver = "solmir"
place = "market"
kinds = ["choose"]
needs = [["pm_l3"]]
opens = []
# also: the feather given to Zlata
reward = { coin = 0 }

[[quest]]
key = "pm_a1"
giver = "hranimir"
place = "arena_gate"
kinds = ["fight"]
needs = []
opens = ["pm_a2"]
reward = { coin = 1 }

[[quest]]
key = "pm_a2"
giver = "borna"
place = "yard_ring"
kinds = ["fight"]
needs = [["pm_a1"]]
opens = ["pm_a4"]
reward = { coin = 0 }

[[quest]]
key = "pm_a3"
giver = "dragamuz"
place = "arena"
kinds = ["carry", "promise"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "pm_a4"
giver = "zdeslav"
place = "arena"
kinds = ["hold"]
needs = [["pm_a2"]]
opens = ["fc_r3"]
# also: twelve sworn
reward = { coin = 0 }

[[quest]]
key = "pm_b1"
giver = "hranimir"
place = "town_wall"
kinds = ["hold"]
needs = []
opens = ["pm_b2"]
reward = { coin = 0 }

[[quest]]
key = "pm_b3"
giver = "notary"
place = "kings_hall"
kinds = ["choose"]
needs = []
opens = ["pm_b4"]
reward = { coin = 0 }

[[quest]]
key = "pm_b19"
giver = "notary"
place = "kings_hall"
kinds = ["hear", "choose"]
needs = [["pm_b4"], ["po_h4"]]
opens = ["pm_b20"]
reward = { coin = 0 }

[[quest]]
key = "pm_b5"
giver = "kremen"
place = "lowest_stair"
kinds = ["carry"]
needs = []
opens = ["pm_b6", "pm_f1"]
reward = { coin = 0 }

[[quest]]
key = "pm_b9"
giver = "vidomira"
place = "market_room"
kinds = ["promise"]
needs = []
opens = ["pm_b10"]
reward = { coin = 0 }

[[quest]]
key = "pm_b28"
giver = "writer"
place = "bell_tower"
kinds = ["choose"]
needs = [["pm_b12"]]
opens = ["gv_r2"]
# also: before the muster
reward = { coin = 0 }

[[quest]]
key = "pm_b13"
giver = "hranimir"
place = "yard"
kinds = ["carry"]
needs = []
opens = ["pm_b14"]
reward = { coin = 0 }

[[quest]]
key = "pm_b14"
giver = "dragobor"
place = "stables"
kinds = ["find"]
needs = [["pm_b13"]]
opens = ["pm_b29", "fc_w3"]
reward = { coin = 0 }

[[quest]]
key = "pm_b15"
giver = "gostimir"
place = "hall_door"
kinds = ["choose"]
needs = []
opens = ["pm_b16"]
reward = { coin = 2 }

[[quest]]
key = "pm_f1"
giver = "kremen"
place = "lowest_stair"
kinds = ["find"]
needs = [["pm_b5", "qh_s3"]]
opens = ["pm_f2"]
# also: the Warden put down
reward = { coin = 0 }

[[quest]]
key = "pm_f2"
giver = "kremen"
place = "lowest_stair"
kinds = ["choose"]
needs = [["pm_f1"]]
opens = ["pm_f3"]
reward = { coin = 0 }

[[quest]]
key = "pm_f3"
giver = "writer"
place = "bell_tower"
kinds = ["carry", "hear"]
needs = [["pm_f2"]]
opens = ["pm_f4"]
reward = { coin = 0 }

[[quest]]
key = "pm_f4"
giver = "kremen"
place = "sealed_doorway"
kinds = ["fight"]
needs = [["pm_f3"]]
opens = ["pm_f5"]
reward = { coin = 0 }

[[quest]]
key = "pm_f5"
giver = "king"
place = "town_wall"
kinds = ["choose"]
needs = [["pm_f4"]]
opens = ["qv_f1"]
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_c1]
name = "The king's bread"
do = "Find where the hall's grain is going"
said = "Forty sacks short since autumn. Somebody eats well. Find out who."
said_done = "Widows. Of course it is widows. Say nothing more. I will think."

[quest.pm_c2]
name = "The muster"
do = "Carry the king's summons to the kindreds' halls"
said = "Take this to every hall. Bring me what they say. Not what they mean. What they say."
said_done = "Eleven said yes. Now ask me how many will come."

[quest.pm_c5]
name = "One name at a time"
do = "Bring a proof to the chamberlain and hear the next name"
said = "I will give you one. Come back when you have done something sensible with it."
said_done = "That is five. Go to the Watch. I have nothing left under the pillow."

[quest.pm_c6]
name = "The door-keeper's tally"
do = "Decide what becomes of the door-keeper's tally"
said = "Three callers after dark. Two were ours. I cut a notch each time. Now what?"
said_done = "Good. It is off my door. I will sleep, or I will not."

[quest.pm_k1]
name = "A debt of honour"
do = "Redeem the pledge the king's kindred left with the smith"
said = "We owe the smith a belt. He will not take our silver. Find out what he will take."
said_done = "A boy in the Yard for a belt. We have done worse business."

[quest.pm_k2]
name = "Twelve empty places"
do = "Have the widows' words written in the abbess's book"
said = "I do not ask you to mourn him. I ask you to tell him to lie down."
said_done = "Twelve pages. Read mine slowly. He was never quick."

[quest.pm_k3]
name = "A name for the boy"
do = "Find out who can give the boy another name"
said = "They named me for him. Can a name be changed? Who do I ask?"
said_done = "I will ask. I am not afraid of him. I am a little afraid of him."

[quest.pm_k4]
name = "Ask me once"
do = "Ask the traitor's daughter one question"
said = "I am his daughter. I was eleven. Ask me what you like, once."
said_done = "That is the whole of it. Do not be gentle with his name on my account."

[quest.pm_k5]
name = "The twelfth"
do = "Decide whether to swear beside the accused"
said = "He has eleven. The law says twelve. You have eyes. Use them first."
said_done = "Sworn, and true. Remember how that felt. You will be asked again."

[quest.pm_k6]
name = "Stone and chisels"
do = "Carry the Writer's request to the bishop, and the answer"
said = "They have not spoken in four years. You will do their speaking. Mind how."
said_done = "Cut. In both. He was angrier than you said, and so he believed me."

[quest.pm_l2]
name = "The branded priest"
do = "Visit the old priest in the bishop's prison"
said = "Thirty years down there. Take him bread. He will try to teach you. Let him."
said_done = "He chose? Then that is his choice. I would have chosen the other."

[quest.pm_l3]
name = "One feather"
do = "Bring a firebird's feather to someone who asked for one"
said = "Bring me a light that lasts and I will tell you whose prayer it answers."
said_done = "It answers a widow's. She asked only that somebody would bring a light."

[quest.pm_l4]
name = "A long answer"
do = "Read what the traitor swore to the legate in 1075"
said = "Sit. It is a long answer, and I would rather you read it than heard it from me."
said_done = "Now you know what I am bishop of. I still say the kingdom is worth one Church."

[quest.pm_l5]
name = "The archdeacon's question"
do = "Answer the archdeacon about the Frostweaver's teacher"
said = "I ask once, politely. Who taught her? I am the man who will be asked afterwards."
said_done = "So. I will write down that you answered, and how."

[quest.pm_l6]
name = "The feast in two tongues"
do = "Read the lesson in the people's letters on the feast day"
said = "You will understand every word. So will they. That is the point."
said_done = "He stood at the back the whole time, counting us. Let him count."

[quest.pm_l7]
name = "His bell"
do = "Carry the oil up the tower and look at the bell"
said = "It is his bell. We do not ring it. I oil it. That is not the same."
said_done = "It will ring once. I was told that. I was not told when."

[quest.pm_e1]
name = "The paper with the seal"
do = "Look at the paper the foreign king's envoy carries"
said = "By all means. I did not write it. I only carried it back to where it was signed."
said_done = "Your own seal. I am sorry. It is a good impression."

[quest.pm_e2]
name = "Two hundred bezants"
do = "Get the legate's clerk an answer about the yearly sum"
said = "Eight years unpaid. I have stopped asking. I only want something to carry home."
said_done = "He declined. In writing. I shall hang it on my wall."

[quest.pm_e3]
name = "A tenth"
do = "Find which ship carried the Market's captives"
said = "Venice does not take sides. Venice takes a tenth. Of what, did you say?"
said_done = "He is yours. A slaver is bad for a tenth. Do not thank me."

[quest.pm_e4]
name = "A bout for a secret"
do = "Beat the Norman knight in the Arena"
said = "Silver, or sport. I am short of both. Choose."
said_done = "When the roads dry. Not before. He beat one king of yours. He is in no hurry."

[quest.pm_e5]
name = "To the man"
do = "Get the count of the Ridge Camp from the goblin"
said = "Forty-one carts. Thirty-eight oxen. Feed me and I will count you anything."
said_done = "Sixty and four, one ogre, one drum. I counted you too. It is all I do."

[quest.pm_e6]
name = "One question"
do = "Ask the genie in the lamp one question"
said = "Lit. After eleven years. Ask, and choose well. I do not do this twice."
said_done = "They were vile. I was there, in a manner. It is all that can be said."

[quest.pm_a1]
name = "First sand"
do = "Fight one bout in the Arena"
said = "One bout. Then come and tell me what beat you, or what you beat him with."
said_done = "You saw it coming and it landed anyway. Good. Now you know what to practise."

[quest.pm_a2]
name = "Three masters"
do = "Beat each sparring master with the lesson he teaches"
said = "Again. Slower. You are not late, you are early."
said_done = "That one I felt. Tie this on. It means I will not go easy again."

[quest.pm_a3]
name = "One brazier"
do = "Carry fire from the Smithy to the Arena's brazier"
said = "It is out. Thirty years, and it is out. Run. Do not spill."
said_done = "There. He turned over. He did not wake."

[quest.pm_a4]
name = "On one note"
do = "Strike the post with eleven others on one beat"
said = "On the board, not before it and not after. A king's weapon is his people."
said_done = "That was one sound. I have not heard that since before."

[quest.pm_b1]
name = "Soldier: the dusk watch"
do = "Stand the dusk watch on the wall"
said = "Shield, sword, bread. The first two are yours. Earn the third."
said_done = "He spoke to you. He does that. Do not make much of it. I did."

[quest.pm_b3]
name = "Veteran: before he is asked"
do = "Tell the notary what you did at the Five Churches"
said = "You were there. They all say so before I ask. Now say what you did."
said_done = "It is written. It is the first page of this that I believe."

[quest.pm_b19]
name = "Veteran: one who was there"
do = "Witness to the notary what you saw of the crown"
said = "He says he saved it from the mud. You were ten paces off. What did you see?"
said_done = "Written as you gave it. Seen, not heard. That is worth a page to me."

[quest.pm_b5]
name = "Brute: strong from work"
do = "Carry a fallen block up from the low course"
said = "You. The big one. That block. Up the stair. We will watch."
said_done = "Hm. Wide chisel, that. Wider than ours. Put it over there."

[quest.pm_b9]
name = "Sorceress: whom she does not name"
do = "Keep your teacher's name from the bishop's men"
said = "He will ask you who taught you. He will be kind about it. Do not."
said_done = "Three times. Then I owe you something. Come in and shut the door."

[quest.pm_b28]
name = "Elder: the copy"
do = "Leave the book to be copied before the ride north"
said = "You mean to ride north with the only copy in your sleeve. Mother. Think. Leave it here."
said_done = "It will be read after us. That is the whole of what a book is for."

[quest.pm_b13]
name = "Whelp: taller than he is"
do = "Carry the satnik's word along the wall, post to post"
said = "Word for word, boy. If it changes on the way, I will know."
said_done = "The same words. And you kept the spear long. Good. Never let them cut it."

[quest.pm_b14]
name = "Whelp: the king's horse"
do = "Bring back the horse that bolted through the north gate"
said = "The grey is through the gate. Go after her. Do not go past the second stone."
said_done = "And who gave you that coin? Keep it. Tell the ban what you saw."

[quest.pm_b15]
name = "Thief: if it pays"
do = "Take the letter from the foreign envoy's table"
said = "A letter came for the ban from the wrong house. I would like to hold it."
said_done = "I will not ask how. I never ask how."

[quest.pm_f1]
name = "What has fallen"
do = "Go down to the low course with the footing gang"
said = "We take only what has fallen. Come and see what it fell from."
said_done = "Higher than you are. Do not say what you are thinking. We all thought it."

[quest.pm_f2]
name = "The sealed doorway"
do = "Decide who is told about the sealed doorway"
said = "We found a door. We have told nobody for a month. It is getting heavy."
said_done = "Then he knows. Good. Now it is his door to lose sleep over."

[quest.pm_f3]
name = "Two readers"
do = "Bring a ringed stone from the Footing to the monk who counts"
said = "It says leave it. He will tell you it says a number. Take him his stone."
said_done = "Count with me. No. I have counted. It was sealed before the Greeks' world began."

[quest.pm_f4]
name = "The table that is laid"
do = "Open the sealed hall under Pomer"
said = "Stand back from the lintel. If it comes down, it comes down on a dwarf first."
said_done = "Laid for a meal. Ten thousand years, and it was still putting out cups."

[quest.pm_f5]
name = "Seal it again"
do = "Tell the king what is under his city"
said = "They were vile, and God buried them. I have a war. Is it better shut?"
said_done = "Then that is done. Tell the dwarf I thank him. Tell the monk to count quietly."
```

## 9. Materials

None is new.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A word carried | the kindreds' answers (PM-C2); the Writer's request and the bishop's reply (PM-K6); the satnik's word along the wall (PM-B13); what the twelve widows would say (PM-K2) | a line taken from one person to another, and a key for how it was given: as it was said, or softened | four errands with nothing in the hand |
| A quest come back to | the chamberlain's list: five proofs, five names (PM-C5) | numbered steps on one quest, each opened by another quest's deed | five quests with one name |
| A lesson asked for | the three masters (PM-A2) | a creature field: `falls_to`, so that a fall counts only after a held guard, a parry or a kick | three bouts that any blow wins |
| A thing set right | the six vessels of the sealed hall (PM-F4) | a thing on the map with two states, which a shove upsets, and a row whose `goes_to` is keyed to it | the Steward is a big body with a lamp |
| A day of the year | the lesson on a feast (PM-L6); the cold anvil struck three times on the first night | posts, givers and quest steps that are there on named days of the world's year | the feasts are spoken of and never kept |
| A promise | silence, three times on three days (PM-B9); one dusk a week at the brazier (PM-A3); a place in the Yard for the smith's son (PM-K1) | a quest that stays open after it is taken, and is kept or broken by what the character does later | a promise is a line somebody says |
| A face for a build | the seven of the squads: Godeslav, Mila, Janja, Viseslav, Jakov, Miroslav, Dobra | a name and a `role` on a row of `builds.toml`, and a post where it waits when it is not out | the squads are kits without names |
| What the wall shows | the dusk watch (PM-B1); the king, who looks north (PM-F5) | a place from which each land's mark is seen: which ways are open, and which stones speak | the wall is a wall |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A reading | SLICE-QUEENS-VALE.md 10 | the oath in the bishop's chest (PM-L4); the bell's lip (PM-L7); the envoy's paper (PM-E1); the lesson on a feast (PM-L6); the letter Ulf teaches (PM-L2) |
| A choice kept | SLICE-QUEENS-VALE.md 10 | the tally (PM-C6); the boy's name (PM-K3); one question (PM-K4, PM-E6); the twelfth oath (PM-K5); the feather (PM-L3); the goblin (PM-E5); who is told (PM-F2); shut or open (PM-F5); the copy (PM-B28); what the Veteran did (PM-B3) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the coals (PM-A3); the block (PM-B5); the finger of dripstone (PM-F3); the oil (PM-L7); the letter (PM-B15); a proof to the chamberlain (PM-C5); the ledger's mark (PM-E3) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the short sacks by night (PM-C1); the Three, on the night of a Rite; Hvalimir and Prvoslav at home for the muster (PM-C2); the orko |
| A bout to falls | SLICE-QUARRY-HILLS.md 10 | Amik (PM-E4); the three masters (PM-A2); the Arena as built (PM-A1) |
| A stake | SLICE-SALTMARSH.md 10 | Amik's secret against a bout (PM-E4) |
| Two bodies that part | SLICE-QUARRY-HILLS.md 10 | Amik and his horse |
| Twelve at once | SLICE-FIVE-CHURCHES.md 10 | the post in the Arena, three beats running (PM-A4) |
| One that is followed | SLICE-PERUNS-BROW.md 10 | the short sacks (PM-C1); the grey's hoof marks (PM-B14) |
| Fog | SLICE-FIVE-CHURCHES.md 10 | the King's Road outside the north gate (PM-B14) |
| A hand unseen | SLICE-SALTMARSH.md 10 | the letter on the envoy's table (PM-B15) |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | the dusk watch, to the board's first stroke (PM-B1) |
| A count the server keeps | SLICE-MIRINE.md 10 | three days of the archdeacon's asking (PM-B9); one dusk a week (PM-A3) |
| A spot a boss walks to | SLICE-QUARRY-HILLS.md 10 | the Steward, to a vessel that is upset |
| Blows that do not count | SLICE-QUARRY-HILLS.md 10 | the Steward, but for his back |
| A line said before a blow | SLICE-QUARRY-HILLS.md 10 | the Warden's three lines |
| Men who stand with you | SLICE-SALTMARSH.md 10 | the footing gang on the way down (PM-F1); the eleven at the post (PM-A4) |
| A ride | SLICE-MIRINE.md 10 | the orko by the Arena Gate |

The city asks least of the engine and most of the quest table: thirty-six of its forty quests
have no fight in them. A word carried and a choice kept are most of what it is.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A big body | `sealed_steward` | a built body, drawn to scale |
| A rider that comes off | `amik_bout` | the body's own mannequin |
| 28 faces | the people | the six townspeople that are built |
| A brass lamp that speaks | `solmir` | none |
| A goblin in the stocks | `skrip` | none |
| Three women spinning | `the_three` | none |
| Props | split tallies, a notched stick, a belt in pawn, a pot of coals, a wooden board and mallet, a jar of oil, a paper with a seal, a ledger, a finger of dripstone, a block with tool marks a hand apart, six great vessels, a dish the size of a cart | none |
| The map | the king's hall with a counting room and a door; the bishop's church with a side chapel and a prison; the nuns' house in an orchard; four kindreds' halls; the harbour stair; the stables, the muster ground and the stocks by the north gate; under the Warden, a stair with steps higher than a man, a doorway and a hall | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 383 strings, each under its key, against `assets/words/lint.toml` as it stands
  in the tree: banned terms, the shapes, the characters, the lower-case start with its
  allow-list, and each key's limit. No finding. No key here is in the table or on an
  earlier sheet, and no creature or ability name is taken.
  The 9 strings of 7.3 are the one exception: each is a change to a row the table has.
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
- **People.** Every person PEOPLE.md lists for the land has a row: here, on an earlier sheet
  (7.2), or in the tree (7.3).
- **Not done.** `gm-tools words check` and the loader itself were not run: there is no
  compiler on this machine. Numbers are first guesses, not tuning.

## 13. What this sheet changed elsewhere

| File | What | Why |
|---|---|---|
| SLICE-PERUNS-BROW.md, SLICE-UNSWORN-SHORE.md, SLICE-PONOR.md | one place name on each: Gusici Hall, Kacici Hall, Lapcani Hall | nine kindreds' halls in one city are named one way; the keys are as they were |
| BESTIARY.md | Cutthroat and Sentinel, the Post lines: the built Undercroft has three cutthroats in the Hall and none at the Gate, and no built map posts a sentinel | the posts here are counted from the maps |

Under the Footing are the empire's cisterns, and under those the Deep, which nobody in Pomer
speaks of: nothing is posted there. The year's six feasts are kept in Pomer and the Vale, and
are on SLICE-THE-YEAR.md.
