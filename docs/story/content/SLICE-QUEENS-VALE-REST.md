# The rest of the Queen's Vale: a second sheet (story content 18, v0)

> **2026-12-30.** This sheet was written for "Queen's Vale": a valley in the south with its
> monastery on a river island and Dobrovit as its abbot. By Josip's word of that day the
> starting valley is the land as built, Monastery Valley in the north-east; the head of its
> monastery is Sveti Ćiril and Dobrovit is his prior (`docs/STORY.md` 2 and 7,
> `docs/story/LAND.md` 3). The sheet is kept as it was written and is not built in the
> round that moves the start. Whoever builds from it places its posts on the built land
> first, and does not type its rows `place.queens_vale` and `place.vale_monastery`: the
> words table's `place.monastery_valley` stands.

Every row a builder would add to make the rest of the Queen's Vale playable, in the engine's
own formats, as SLICE-QUEENS-VALE.md did for the Vale: creature rows as
`assets/content/creatures.toml` has them, ability rows as `abilities.toml`, words as
`assets/words/en.toml`, and the posts as a map places them. This sheet is what
SLICE-QUEENS-VALE.md, the Vale's smallest set, left out. A row that an earlier sheet wrote is
named and not repeated: its key is the same everywhere.

Status (2026-12-25): v0, the content lead's, third round. **Proposals only.** Nothing under
`assets/` or `crates/` was changed, and none of this is built. The rows were checked as
section 12 says, by a port of the loader's rules and of the words lint, not by the tools
themselves.

## 1. What is on the sheet

| | Count | Waits for |
|---|---|---|
| Places | 18 words rows | an island, a spring, a mine, an estate and a hall of ribs, of which nothing is built |
| Creatures | 27 kinds at their posts: 1 built, 19 from earlier sheets, 7 new rows | the looks of section 11 |
| Bosses | 2 | the rules of section 10 |
| New abilities | 4 rows, 4 of which load today | the verbs of section 10 |
| People | 8 rows and their words | the quest table |
| Quests | 10 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 52 bodies at 23 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. That sheet is the Vale's smallest set:
eighteen quests, two fights and seventeen posts. This one is everything else that
BESTIARY.md, BOSSES.md, PEOPLE.md and QUESTS.md put in the Vale: ten quests, the dragon's
fight, the hail, and the posts the first sheet left empty. With it, every one of the 225
quests is on a sheet.

## 2. The walk

What a character does in the rest of the Vale. Each step is a quest of section 8 or a fight
of section 5.

1. **The furrow.** Three houses of Mlini are sick, and a pale woman was seen on the road.
   That night twin oxen draw a furrow round the village. Walk beside the plough. She walks
   outside the line. Keep the sick, who follow her, off the team, and do not strike her
   (QV-T2).
2. **The third cask.** A satyr is in the cellarer's third cask and will not come out. Sit
   down, drink one cup with him and hear the song to its end. It is long. He climbs out by
   himself, and says where a guest may cross the Grove's edge (QV-T4).
3. **The queen's grant.** A widow holds a field by the old queen's gift, and the estate's
   steward says there is no gift. Read the epitaph in the queen's church. Then find her
   mark on a stone sunk in the field's hedge (QV-T5).
4. **Two and one.** Something knocks in the Old Lead Mine. A miner's child teaches the
   code. Go in with one candle and answer. The kobold Zrna trades a knock for it: the knock
   the Dwarf Door answers to (QV-T6).
5. **A rib is a beam.** A bone-digger has a map of nine digs along the Sleeper. Guard his
   cart to the harbour stair by night. Or take the map to the abbot, who will have every
   hole filled. Or to the monk, who wants one look first (QV-F2).
6. **Ten thousand.** The monk has counted the dripstone under his island. He wants a ringed
   stone from the oldest place of each of seven lands, and counts each while you wait
   (QV-F4).
7. **Four steps of three bodies.** A Soldier finds the man who should stand on his left, at
   Ratimir's fire (PM-B2). A Huntress answers the Vila of the Spring (PM-B7), then follows
   four wolves the Shepherd did not count, without killing one (PM-B8). A Sorceress traces a
   prayer book with a name in its margin to the abbot's shelf (PM-B10).
8. **The dragon, unpaid.** Whoever comes to the Sleeper's ribs without the first cup of the
   feast fights Trnovita there (section 5). Whoever carried it does not (QV-S4).
9. **The hail.** On Buga's day the Ala comes for the grapes. Hold the rows. With the cup
   paid, the dragon comes at the half (QV-S5; section 5).

## 3. Places

Eighteen places, none built. The first sheet has the Vale itself, the monastery, Mlini,
Buga's stone, the clearing, the Black Mill, the Jaw, the Sleeper, the hawthorn hill and the
king's hall. LAND.md names four more, and they are here: the Queen's Island, the Robbers'
Wood, the Old Lead Mine and the Spring. `woods_edge` is SLICE-THE-YEAR.md's.

```toml
[place.queens_island]
name = "Queen's Island"
the = "the Queen's Island"
line = "The river island. The old queen's church stands beside the monastery."

[place.queens_church]
name = "Queen's Church"
the = "the old queen's church"
line = "Her tomb is here. The stone calls her mother of orphans, keeper of widows."

[place.island_wall]
name = "Ruined Wall"
the = "the island's ruined wall"
line = "An old wall at the head of the island. Leave its flat stones where they lie."

[place.monastery_cellar]
name = "Monastery Cellar"
the = "the monastery's cellar"
line = "Three great casks and a smell of must. The third one sings."

[place.writing_room]
name = "Writing Room"
the = "the writing room"
line = "One desk and two scripts. A monk counts the rings in stones here."

[place.dripstone_cave]
name = "Dripstone Cave"
the = "the cave under the island"
line = "Under the island. The dripstone has rings, and he has counted them twice."

[place.bee_yard]
name = "Bee-yard"
the = "the monastery's bee-yard"
line = "Straw hives in rows behind the monastery. Something has been at them."

[place.the_spring]
name = "The Spring"
the = "the Spring"
line = "The river comes out of the rock here, above the monastery. She asks first."

[place.robbers_wood]
name = "Robbers' Wood"
the = "the Robbers' Wood"
line = "Oak and beech south of the road. The men in it had fields once."

[place.estate_house]
name = "Estate House"
the = "the estate house"
line = "The Subici's house above the Vale. The debt roll is kept here."

[place.widows_field]
name = "Widow's Field"
the = "the widow's field"
line = "A field held by the old queen's gift. A stone is sunk in its hedge."

[place.vineyards]
name = "Vineyards"
the = "the vineyards"
line = "Rows of vines on the south slope. At harvest the vine-dressers are in them."

[place.mill_road]
name = "Mill Road"
the = "the mill road"
line = "From Mlini to the Black Mill's bridge. Nobody walks it after dark."

[place.mill_ponds]
name = "Mill-ponds"
the = "the mill-ponds"
line = "Still water above each mill. After rain, something stands up in it."

[place.sleepers_foot]
name = "Sleeper's Foot"
the = "the foot of the Sleeper"
line = "The low end of the long hill. A covered cart stands here by night."

[place.sleepers_ribs]
name = "Sleeper's Ribs"
the = "the ribs of the Sleeper"
line = "Under the hawthorn hill. Great ribs stand like pillars. She is coiled in them."

[place.old_lead_mine]
name = "Old Lead Mine"
the = "the Old Lead Mine"
line = "Worked out in the empire's day. Something knocks in the rock."

[place.lower_galleries]
name = "Lower Galleries"
the = "the lower galleries"
line = "Below the last timber. What lives here hunts by sound. Walk softly."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the road round Mlini | `pale_woman` | `plague_maiden` × 1 | one night of the winter | QV-T2: kept out, and not struck |
| the island's ruined wall | `flat_stones` | `old_serpent` × 2 | any | QV-T5 passes them: one under each flat stone |
| the Old Lead Mine, the adit | `adit` | `bat_swarm` × 2 | any | they scatter from fire and from a roar |
| the upper level | `knockers` | `kobold` × 4 | any | QV-T6: they need not be fought |
| the side workings | `webs` | `cave_spider` × 2 | any | a web closes a gallery |
| the lower galleries | `lower` | `cave_folk` × 5 | any | they hunt by sound |
| the deepest level | `deepest` | `cave_stalker` × 2 | any | they drop on the last in line |
| the mill-ponds | `ponds` | `drowned` × 3 | after rain | fought on dry ground |
| the mill road | `cry` | `screamer` × 1 | night | stand by a lamp and let it come |
| the same, nearer the mill | `night_wolf` | `vukodlak` × 1 | night | by day he is a man with a trade |
| the night road, between Mlini and the monastery | `night_ride` | `orko` × 1 | night | a ride, and no fight |
| the Black Mill's wheel-house | `wheel_house` | `gilded` × 1 | any | one at each place the Faithless mean to keep |
| Buga's stone | `pumice` | `scraper` × 1, `cutthroat` × 3 | night, until QV-S1 is done | the name beside the knot, half gone |
| the Lasnicici's vineyard | `wild_vines` | `thorn_elemental` × 1 | until the vineyard is pruned | beside the stone |
| the monastery's bee-yard | `hives` | `bear` × 1 | any | no quest |
| the Sleeper's ribs, the paper nests | `paper_nests` | `rib_wasp` × 3 | any | the nest sends more until it is smoked |
| the Robbers' Wood, by the pay-chest | `pay_night` | `paymaster` × 1, `robber` × 4 | pay night | fell him, or kick the chest over |
| one door of Mlini | `knock` | `vampire` × 1 | night | QV-T7: he is whole again at his grave until it is staked |
| a door in Mlini | `milk` | `wizard` × 1 | high summer | a ragged scholar asks for milk |
| the river ice, then the track north | `uncounted` | `wolf` × 4 | for a Huntress on PM-B8 | followed, and not one killed |
| the Sleeper's ribs | `thorn_dragon` | `thorn_dragon` × 1, `thorn_dragon_claw` × 2, `thorn_dragon_tail` × 1 | unless QV-S4 is done | Trnovita |
| over the vineyards | `hail_beast` | `ala` × 1, `ala_cloud` × 1 | Buga's day, and any harvest left unguarded | the Ala: QV-S5 |
| the same, at the half | `hail_beast#2` | `thorn_dragon` × 1 | if the cup was paid | on the people's side: the fight becomes hers |

By kind: `cave_folk` 5, `kobold` 4, `robber` 4, `wolf` 4, `drowned` 3, `cutthroat` 3,
`rib_wasp` 3, `old_serpent` 2, `bat_swarm` 2, `cave_spider` 2, `cave_stalker` 2,
`thorn_dragon` 2, `thorn_dragon_claw` 2, `plague_maiden` 1, `screamer` 1, `vukodlak` 1, `orko`
1, `gilded` 1, `scraper` 1, `thorn_elemental` 1, `bear` 1, `paymaster` 1, `vampire` 1,
`wizard` 1, `thorn_dragon_tail` 1, `ala` 1, `ala_cloud` 1.

`old_serpent`, `cave_spider` and `cave_stalker` are rows of SLICE-PONOR.md; `kobold`,
`cave_folk`, `rib_wasp` and `paymaster` of SLICE-QUARRY-HILLS.md; `drowned` and `gilded` of
SLICE-SALTMARSH.md; `screamer` and `orko` of SLICE-MIRINE.md; `vukodlak`, `thorn_elemental`,
`bear` and `wizard` of SLICE-PERUNS-BROW.md; `scraper` of SLICE-PONOR.md. The wolf, the
robbers and the one who knocks are the first sheet's. It wrote his row (its 4.4) and left
his post for when he is built: the post is here, `knock`. Each post is where BESTIARY.md
puts the kind in the Vale. The sick of Mlini, the plough-team and the vine-dressers are
people and beasts that do not fight. As with captives on the earlier sheets, they have no
row: each is a look (section 11). The bone-digger's cart meets the first sheet's posts on
its road and needs none of its own. The satyr that BESTIARY.md puts in the monastery's
cellar is Silvan, who is a person (section 7).

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `cutthroat` | built: `assets/content/creatures.toml` |
| `old_serpent` | SLICE-PONOR.md 4 |
| `kobold` | SLICE-QUARRY-HILLS.md 4 |
| `cave_spider` | SLICE-PONOR.md 4 |
| `cave_folk` | SLICE-QUARRY-HILLS.md 4 |
| `cave_stalker` | SLICE-PONOR.md 4 |
| `drowned` | SLICE-SALTMARSH.md 4 |
| `screamer` | SLICE-MIRINE.md 4 |
| `vukodlak` | SLICE-PERUNS-BROW.md 4 |
| `orko` | SLICE-MIRINE.md 4 |
| `gilded` | SLICE-SALTMARSH.md 4 |
| `scraper` | SLICE-PONOR.md 4 |
| `thorn_elemental` | SLICE-PERUNS-BROW.md 4 |
| `bear` | SLICE-PERUNS-BROW.md 4 |
| `rib_wasp` | SLICE-QUARRY-HILLS.md 4 |
| `paymaster` | SLICE-QUARRY-HILLS.md 4 |
| `robber` | SLICE-QUEENS-VALE.md 4 |
| `vampire` | SLICE-QUEENS-VALE.md 4 |
| `wizard` | SLICE-PERUNS-BROW.md 4 |
| `wolf` | SLICE-QUEENS-VALE.md 4 |

7 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `plague_maiden`: BESTIARY.md names no weapon blow: `grass_blow` is the nearest.
- `plague_maiden`: `kick` added as the second blow the table wants.

Trnovita has two keys. `trnovita` is the row one talks to, on the first sheet, and it is
BESTIARY.md's key. The fight is `thorn_dragon` with its claw and its tail: every great
dragon's four bodies in three rows. The Ala is two rows: the cloud, which is never hurt, and
the jaw. `bat_swarm` is posted at the mine's mouth because BESTIARY.md posts it on the roof
of any cave with a way to the sky, and no other sheet has one.

```toml
[[creature]]
key = "plague_maiden"
name = "Plague Maiden"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
frame = "caster"
aspects = ["grass", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 16 }
health = 1300
might = 2.0
primary = "grass_blow"
secondary = "kick"
actives = ["fever", "poison_cloud", "slip"]
sight = 800
leash = 600
respawn_s = 600
# bars = "the furrow"                  # a line she cannot cross, once it is closed (section 10)
# leads = "the sick"                   # they follow her from door to door (SLICE-PERUNS-BROW.md 10)
# she is kept off the plough-team, and not struck, until the furrow closes (QV-T2)

[[creature]]
key = "bat_swarm"
name = "Bat Swarm"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 16, spr = 12 }
health = 45
might = 1.0
primary = "bite"
secondary = "air_blow"
actives = ["murk"]
sight = 800
leash = 600
respawn_s = 600
# scatters_on = ["burn", "stagger"]    # from fire and from a roar (SLICE-SALTMARSH.md 10)
# takes = { slash = 0, pierce = 0 }    # do not swing at them (SLICE-QUARRY-HILLS.md 10)

[[creature]]
key = "thorn_dragon"
name = "Trnovita"
frame = "colossus"              # no model: a dragon, the rig of SLICE-MIRINE.md 11
aspects = ["grass", "air"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "grass_blow"
actives = ["gust", "breath_grass", "thorn_fall", "entangle"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# yields = { at = 0.25 }               # a dragon is beaten, not killed
# the row to talk to is `trnovita` (SLICE-QUEENS-VALE.md 7): one dragon, two rows, as Ratimir is
# BESTIARY.md gives her grass. The wings' Gust is air's: this body has both
# BOSSES.md gives a great dragon's top list only: the standard list here is a step below it
[creature.loot]
components = 4
standard = ["core/steel", "frame/ironwood", "catalyst/umbra", "gem/garnet"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/umbra", "gem/opal"]   # core/giantbone once its row is in
coin = 5

[[creature]]
key = "thorn_dragon_claw"
name = "Trnovita's Claw"
frame = "colossus"              # no model: a dragon's foreleg
aspects = ["grass"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "claw"
secondary = "grass_blow"
actives = ["briar_burst", "briar"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "thorn_dragon_tail"
name = "Trnovita's Tail"
frame = "colossus"              # no model: a dragon's tail
aspects = ["grass"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "grass_blow"
secondary = "briar_burst"
actives = ["tail_sweep"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "ala"
name = "The Ala"
frame = "caster"              # no model: a jaw of cloud, let down from a storm: a new rig (section 11)
aspects = ["air", "water"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 18 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "air_blow"
actives = ["gust", "the_mouth"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# weak_spot = { after = "the_mouth", for_ms = 4000 }    # it can be hurt only while it is down (SLICE-QUARRY-HILLS.md 10)
# this row is the jaw, the one body that can be reached, and it carries the table
[creature.loot]
components = 4
standard = ["core/iron", "frame/yew", "catalyst/zephyr", "gem/quartz"]
top = ["core/steel", "frame/yew", "catalyst/zephyr", "gem/opal"]
coin = 5

[[creature]]
key = "ala_cloud"
name = "Hail Cloud"
frame = "caster"              # no model: a storm front over a whole slope: a new rig (section 11)
aspects = ["air", "water"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 18 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "air_blow"
secondary = "gust"
actives = ["hail", "great_wind"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# perch = { takes = 0 }                # it never lands (SLICE-QUARRY-HILLS.md 10)
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Three are written here, since the row has no entry there
or is one body of several: `thorn_dragon_claw`, `thorn_dragon_tail`, `ala_cloud`.

```toml
[creature.plague_maiden]
name = "Plague Maiden"
a = "a plague maiden"
line = "A woman in white going from door to door. Who she touches sickens."
tip = "Do not stand close to the sick. Close the furrow and she cannot cross."

[creature.bat_swarm]
name = "Bat Swarm"
a = "a bat swarm"
line = "A roof full of bats, and then a face full of bats."
tip = "They scatter from fire and from a roar. Do not swing at them."

[creature.thorn_dragon]
name = "Trnovita"
a = "Trnovita"
line = "The thorn dragon of the Vale, coiled in the Sleeper's ribs. She keeps the hail off."
tip = "She is owed the first cup of the feast. Pay it and there is no fight."

[creature.thorn_dragon_claw]
name = "Trnovita's Claw"
a = "a claw of Trnovita"
line = "A foreleg of the thorn dragon, among the ribs."
tip = "When the foot lifts, step back. Cut a rooted friend free before you strike."

[creature.thorn_dragon_tail]
name = "Trnovita's Tail"
a = "the tail of Trnovita"
line = "The tail of the thorn dragon. It guards her back."
tip = "When the tail coils, do not stand behind her."

[creature.ala]
name = "The Ala"
a = "the Ala"
line = "The hail-beast. A black cloud with a mouth, coming for the vineyards."
tip = "It is fought from the ground, in the vines. Hold the rows until the dragon comes."

[creature.ala_cloud]
name = "Hail Cloud"
a = "the hail cloud"
line = "The body of the Ala, over the vines. Nothing you carry reaches it."
tip = "Do not shoot at the cloud. Watch where it darkens, and leave the rings."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 Trnovita

Rank VII, for many, a great dragon: head, two claws and tail, among the ribs of the Sleeper.
She does not fight a character who carried her the first cup (QV-S4). That one she talks to,
and gives a thorn.

| Blow | Built as | Waits for |
|---|---|---|
| Briar Breath | `breath_grass` (section 6): a marked cone that roots | the blade that frees a rooted friend: today the root runs its time |
| Thorn Fall | `thorn_fall` (section 6) | the several rings: today one ring to a cast |
| Coil | nothing | cover that crumbles (SLICE-PONOR.md 10), and a room that turns (SLICE-QUARRY-HILLS.md 10): a rib is a pillar with a count on it, and its shadow is struck when it falls |

The rest is every great dragon's: `claw`, `tail_sweep` and `gust`. Each rib that falls makes
the room smaller, which is the map's. Beaten, she yields and sleeps, and a summer in which she
was beaten is a summer the Ala finds the Vale open.

### 5.2 The Ala

Rank VII, for many, an event: over the vineyards on Buga's day (QV-S5), and at any harvest the
dragon does not guard. Two bodies: `ala_cloud`, which nothing reaches, and `ala`, the jaw,
which can be hurt only while it is down. It is fought from the ground, a party to each block
of vines.

| Blow | Built as | Waits for |
|---|---|---|
| Hail | `hail` (SLICE-PERUNS-BROW.md 6), from the cloud | rows that are counted (section 10): hail on a row of vines kills the row |
| The Mouth | `the_mouth` (section 6): a lane along one row, and the jaw is Exposed after it | blows that do not count (SLICE-QUARRY-HILLS.md 10), so that it is hurt at no other time |
| Wind | `great_wind` (SLICE-PERUNS-BROW.md 6) | the wall to hold on to, which is the map's |

The count that matters is rows saved, and the vine-dressers are in the rows. For those who
paid the cup, `thorn_dragon` comes at the half on the people's side, and the fight is hers.
The first sheet kept the feast against men who came to pull up the stone (SLICE-QUEENS-VALE.md
4). This is the feast as QUESTS.md has it.

## 6. New abilities

4 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `fever` | yes | the passing on: today it stays with whom it lands on. It wants a field, `spreads` |
| `breath_grass` | yes | the cone drawn on the ground first, which is the client's |
| `thorn_fall` | yes | the several rings: today one ring to a cast |
| `the_mouth` | yes | the lane drawn first, which is the client's |

From earlier sheets, used here: `bite` (SLICE-QUEENS-VALE.md 6), `murk` (SLICE-QUEENS-VALE.md
6), `claw` (SLICE-QUEENS-VALE.md 6), `tail_sweep` (SLICE-QUARRY-HILLS.md 6), `hail`
(SLICE-PERUNS-BROW.md 6), `great_wind` (SLICE-PERUNS-BROW.md 6).

`breath_grass` is Trnovita's row of `dragon_breath`, and with it the six dragons have their
six rows. `fever` is the Plague Maiden's. Coil is not a blow: a rib is a thing on the map.

```toml
# A sickness: Weakened and slowly hurt for a long while, until it is purified.
[[ability]]
key = "fever"
name = "Fever"
slot = "active"
creature = true
cooldown_ms = 18000
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 700
[ability.step.area_effect]
shape = { cylinder = { radius = 90, height = 96 } }
origin = { aim = 500 }
effects = [
  { status = "weaken", duration_ms = 20000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" },
  { status = "bleed", duration_ms = 20000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" },
]
falloff = "none"
max_targets = 3
requires_los = true
exclude_actor = true
# spreads = { radius = 96, every_ms = 4000 }     # a new field: it passes to who stands close

# `dragon_breath` for a dragon of grass. A row has one element, so the six dragons have six rows.
[[ability]]
key = "breath_grass"
name = "Briar Breath"
slot = "active"
aspect = "grass"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 14, type = "grass", knockback = 200, stagger = 40 }
effects = [ { status = "root", duration_ms = 2500, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true

# Hawthorn shaken down from the ribs on a marked ring. The cuts bleed.
[[ability]]
key = "thorn_fall"
name = "Thorn Fall"
slot = "active"
aspect = "grass"
creature = true
cooldown_ms = 14000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 500
[ability.step.area_effect]
shape = { cylinder = { radius = 150, height = 192 } }
origin = { aim = 800 }
delay_ms = 1300
damage = { amount = 16, type = "grass", knockback = 0, stagger = 30 }
effects = [ { status = "bleed", duration_ms = 8000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# A jaw let down along one row of vines: three bites down a lane.
# It is Exposed afterwards, and that is when it can be hurt.
[[ability]]
key = "the_mouth"
name = "The Mouth"
slot = "active"
creature = true
cooldown_ms = 18000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
move_self = { charge = { speed = 700, duration_ms = 1200, stop_on_hit = false } }
[[ability.step]]
at_ms = 300
melee_arc = { reach = 90, arc = 120, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 0, damage = { amount = 12, type = "pierce", knockback = 200, stagger = 40 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 20 }
[[ability.step]]
at_ms = 700
melee_arc = { reach = 90, arc = 120, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 0, damage = { amount = 12, type = "pierce", knockback = 200, stagger = 40 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 20 }
[[ability.step]]
at_ms = 1100
melee_arc = { reach = 90, arc = 120, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 0, damage = { amount = 12, type = "pierce", knockback = 200, stagger = 40 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 20 }
[[ability.step]]
at_ms = 1300
apply_status = { status = "expose", duration_ms = 4000, magnitude = 1, target = "actor" }
```

### 6.1 Their words

```toml
[ability.fever]
name = "Fever"
line = "A sickness that passes to who stands close. Purify it, and stand apart."

[ability.breath_grass]
name = "Briar Breath"
line = "A cone of briars, marked first. It roots whoever is still in it."

[ability.thorn_fall]
name = "Thorn Fall"
line = "She shakes the ribs and hawthorn comes down. Rings are marked. Get out of the rings."

[ability.the_mouth]
name = "The Mouth"
line = "The cloud lowers a jaw along one row. Leave the row, then strike the jaw while it is down."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Krsevan | `krsevan` | Writing Room | 6. Queen's Vale |
| Budimir | `budimir` | Estate House | 6. Queen's Vale |
| Vojislav | `vojislav` | Sleeper's Foot | 6. Queen's Vale |
| Silvan | `silvan` | Monastery Cellar | 6. Queen's Vale |
| Zrna | `zrna` | Old Lead Mine | 6. Queen's Vale |
| Widow of Mlini | `widow` | Queen's Island | QUESTS.md, QV-T5 |
| Miner's Child | `miners_child` | Old Lead Mine | QUESTS.md, QV-T6 |
| Stojan | `stojan` | Burners' Clearing | QUESTS.md, PM-B2 |

From earlier sheets, giving quests here: `cellarer` (SLICE-QUEENS-VALE.md 7), `hranimir`
(SLICE-SALTMARSH.md 7), `reeve` (SLICE-QUEENS-VALE.md 7), `spring_vila` (SLICE-QUEENS-VALE.md
7), `vidomira` (SLICE-FIVE-CHURCHES.md 7), `wolf_shepherd` (SLICE-QUEENS-VALE.md 7).

With these five, every person PEOPLE.md lists has a row. Three more are in no section of it:
the widow and the miner's child, whom QUESTS.md names by what they are, and the man on the
Soldier's left. QUESTS.md says only that the gap has a name. The name here, Stojan, is this
sheet's. He stands in the Yard, on the left, after PM-B2 or after Gvozd. With `the_spring` a
place, the Vila of the Spring stands there, and the Wolf Shepherd at `woods_edge`: the first
sheet had them at the monastery and the clearing for want of both.

```toml
[[creature]]
key = "krsevan"
name = "Krsevan"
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
role = "krsevan"

[[creature]]
key = "budimir"
name = "Budimir"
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
role = "budimir"

[[creature]]
key = "vojislav"
name = "Vojislav"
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
role = "vojislav"

[[creature]]
key = "silvan"
name = "Silvan"
holds = ""
frame = "striker"              # no model: a satyr: horns and hooves on a built body (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "silvan"

[[creature]]
key = "zrna"
name = "Zrna"
scale = 0.6
holds = ""
frame = "striker"              # no model: a kobold: a small body with a candle on its cap (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "zrna"

[[creature]]
key = "widow"
name = "Widow of Mlini"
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
role = "widow"

[[creature]]
key = "miners_child"
name = "Miner's Child"
model = "keeper"
scale = 0.75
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
role = "miners_child"

[[creature]]
key = "stojan"
name = "Stojan"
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
role = "stojan"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md, or in the file the table above names for one
who is not there.

```toml
[person.krsevan]
name = "Krsevan"
a = "brother Krsevan"
line = "The monk who counts the years. He has counted the dripstone twice."
hello = "The Greeks' books say 6,605 years. The stones say ten thousand. I have counted twice."
prompt = "Talk to brother Krsevan"

[person.budimir]
name = "Budimir"
a = "the steward"
line = "Steward of the Subici estate. He wants the runaways back alive."
hello = "A mark is a mark. He made it. What stands above it is my business."
prompt = "Talk to the steward"

[person.vojislav]
name = "Vojislav"
a = "the bone-digger"
line = "A bone-digger from Vala with a covered cart. He sells what the hill holds."
hello = "A rib is a beam. A tooth is a block. They have no more use for them."
prompt = "Talk to the bone-digger"

[person.silvan]
name = "Silvan"
a = "the satyr"
line = "A satyr in the third cask. He was a god here once, and prefers the cask."
hello = "I was a god here. There was an altar. Now there is a cask. I prefer the cask."
prompt = "Sit down with the satyr"

[person.zrna]
name = "Zrna"
a = "the kobold Zrna"
line = "A kobold of the Old Lead Mine. It speaks in knocks."
hello = "Three slow: run. Two and one: friend. Learn the second."
prompt = "Answer the knocking"

[person.widow]
name = "Widow of Mlini"
a = "the widow"
line = "She holds a field by the old queen's gift. The steward says there is no gift."
hello = "My field has a stone in its hedge. He says a stone is not a charter."
prompt = "Talk to the widow"

[person.miners_child]
name = "Miner's Child"
a = "the miner's child"
line = "A child who can follow the knocking in the Old Lead Mine."
hello = "Listen. There. Three slow. That one is not for us."
prompt = "Talk to the miner's child"

[person.stojan]
name = "Stojan"
a = "Stojan"
line = "The man who should stand on your left. He is at Ratimir's fire, with his reasons."
hello = "Hranimir sent you. I know what he said. I had a field before I had a shield."
prompt = "Talk to Stojan"
```

### 7.2 People of this land whose row is on an earlier sheet

| Person | Row | Row is on | Stands at |
|---|---|---|---|
| Dobrovit | `abbot` | SLICE-QUEENS-VALE.md 7 | Monastery |
| Stjepan | `cellarer` | SLICE-QUEENS-VALE.md 7 | Monastery |
| Duje | `duje` | SLICE-QUEENS-VALE.md 7 | Black Mill |
| Ljudevit | `reeve` | SLICE-QUEENS-VALE.md 7 | Mlini |
| Dobrila | `dobrila` | SLICE-QUEENS-VALE.md 7 | Mlini |
| Tiha | `tiha` | SLICE-QUEENS-VALE.md 7 | Mlini |
| Mislav | `mislav` | SLICE-QUEENS-VALE.md 7 | The Sleeper |
| Stanimir | `miller` | SLICE-QUEENS-VALE.md 7 | Black Mill |
| Ratimir | `ratimir` | SLICE-QUEENS-VALE.md 7 | Burners' Clearing |
| The Vila of the Spring | `spring_vila` | SLICE-QUEENS-VALE.md 7 | Monastery |
| The Wolf Shepherd | `wolf_shepherd` | SLICE-QUEENS-VALE.md 7 | Burners' Clearing |
| Trnovita | `trnovita` | SLICE-QUEENS-VALE.md 7 | Hawthorn Hill |

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 10 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B2 Soldier: the man on your left | `hranimir` | PM-B1 (Pomer) | PM-B17 (The Saltmarsh), GV-R2 (Gvozd) |
| PM-B7 Huntress: whose are you | `spring_vila` | nothing | PM-B8 |
| PM-B8 Huntress: over the ice | `wolf_shepherd` | PM-B7 | PM-B23 (Perun's Brow), QV-T3 |
| PM-B10 Sorceress: the margin | `vidomira` | PM-B9 (Pomer) | PM-B25 (The Ponor), FC-N2 (The Five Churches) |
| QV-T2 The furrow | `reeve` | nothing | none |
| QV-T4 The third cask | `cellarer` | nothing | PB-S1 (Perun's Brow), US-T3 (The Unsworn Shore) |
| QV-T5 The queen's grant | `widow` | nothing | none |
| QV-T6 Two and one | `miners_child` | nothing | QH-S1 (Quarry Hills) |
| QV-F2 A rib is a beam | `vojislav` | QV-F1 | QV-F3 |
| QV-F4 Ten thousand | `krsevan` | QV-F3, PM-F3 (Pomer), QH-F3 (Quarry Hills), SM-F3 (The Saltmarsh), MI-F3 (Mirine), PB-F3 (Perun's Brow), US-F3 (The Unsworn Shore), PO-F3 (The Ponor) | none |

Four are steps of three bodies: a Soldier's second, a Huntress's first and second and a
Sorceress's second (GRAPH.md 3). PM-B2 and PM-B10 are given in Pomer and done here. On
PM-B10 the trail is the supplier in the Market, who is built (`supplies`), then brother
Krsevan, then the abbot's shelf. QV-F4 is seven steps, each opened by another land's last
Mudflood quest. QV-F2 ends at Pomer's harbour stair (SLICE-POMER.md 3).

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b2"
giver = "hranimir"
place = "yard_ring"
kinds = ["find", "choose"]
needs = [["pm_b1"]]
opens = ["pm_b17", "gv_r2"]
reward = { coin = 0 }

[[quest]]
key = "pm_b7"
giver = "spring_vila"
place = "the_spring"
kinds = ["choose"]
needs = []
opens = ["pm_b8"]
reward = { coin = 0 }

[[quest]]
key = "pm_b8"
giver = "wolf_shepherd"
place = "woods_edge"
kinds = ["find"]
needs = [["pm_b7"]]
opens = ["pm_b23", "qv_t3"]
reward = { coin = 0 }

[[quest]]
key = "pm_b10"
giver = "vidomira"
place = "market_room"
kinds = ["find"]
needs = [["pm_b9"]]
opens = ["pm_b25", "fc_n2"]
reward = { coin = 0 }

[[quest]]
key = "qv_t2"
giver = "reeve"
place = "mlini"
kinds = ["escort", "hold"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "qv_t4"
giver = "cellarer"
place = "monastery_cellar"
kinds = ["bargain"]
needs = []
opens = ["pb_s1", "us_t3"]
reward = { coin = 0 }

[[quest]]
key = "qv_t5"
giver = "widow"
place = "queens_island"
kinds = ["find", "read"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "qv_t6"
giver = "miners_child"
place = "old_lead_mine"
kinds = ["learn"]
needs = []
opens = ["qh_s1"]
reward = { coin = 0 }

[[quest]]
key = "qv_f2"
giver = "vojislav"
place = "sleepers_foot"
kinds = ["choose"]
needs = [["qv_f1"]]
opens = ["qv_f3"]
reward = { coin = 2 }

[[quest]]
key = "qv_f4"
giver = "krsevan"
place = "writing_room"
kinds = ["carry", "read"]
needs = [["qv_f3"], ["pm_f3"], ["qh_f3"], ["sm_f3"], ["mi_f3"], ["pb_f3"], ["us_f3"], ["po_f3"]]
opens = []
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b2]
name = "Soldier: the man on your left"
do = "Find the man who should stand on your left"
said = "There is a gap on your left. It has a name. Go and ask it why."
said_done = "He is back. He will not thank you until the day he has to."

[quest.pm_b7]
name = "Huntress: whose are you"
do = "Answer the Vila of the Spring"
said = "I have looked at you before, and let you pass. One question. Whose are you?"
said_done = "The water remembers what you said. Say the same next time."

[quest.pm_b8]
name = "Huntress: over the ice"
do = "Track the wolves the Shepherd did not count"
said = "Four came over the ice that are not on my list. Do not kill one. Follow."
said_done = "Mine. Taken as cubs. Somebody on that ridge owes me four wolves."

[quest.pm_b10]
name = "Sorceress: the margin"
do = "Find the name in the margin of the prayer book"
said = "I was not the slowest at the door. I made sure of it. His name is in a book."
said_done = "You found it. I cannot take it to him. You can."

[quest.qv_t2]
name = "The furrow"
do = "Guard the plough until the furrow round Mlini closes"
said = "My grandmother saw it done. Twin oxen, at night, all the way round. Walk with them."
said_done = "Closed. She stood at the join until dawn, and then she was not there."

[quest.qv_t4]
name = "The third cask"
do = "Get the satyr out of the third cask"
said = "He is in the third cask. I cannot get him out, and he sings."
said_done = "Out, and gone, and he left the cask full. I do not ask how."

[quest.qv_t5]
name = "The queen's grant"
do = "Find the boundary stone with the old queen's mark"
said = "The queen gave it to my husband's mother's mother. He says show me. Show him."
said_done = "There. Her mark. A hundred years in a hedge and it still holds."

[quest.qv_t6]
name = "Two and one"
do = "Answer the knocking in the Old Lead Mine"
said = "It is not ghosts. It is counting. Three slow means run. I will show you."
said_done = "Two and one. It answered you. Now you are on its list of friends."

[quest.qv_f2]
name = "A rib is a beam"
do = "Decide what to do with the bone-digger's map"
said = "A rib is a beam. A tooth is a block. They have no more use for them."
said_done = "As you like. There are other hills. There are always other hills."

[quest.qv_f4]
name = "Ten thousand"
do = "Bring the monk a ringed stone from each of seven lands"
said = "The Greeks' books say 6,605 years. The stones say ten thousand. Bring me more stones."
said_done = "Seven lands, one number. What were they? Vile. I only ever asked how long ago."
```

### 8.4 The first sheet's rows, in the whole game

SLICE-QUEENS-VALE.md 8 keeps its eighteen rows to the slice: a need or an opening outside it
is left off. With every quest on a sheet, these ten rows are wider. The other eight are the
same in the slice and in the whole game.

| Row | `needs` on the first sheet | In the whole game | `opens` on the first sheet | In the whole game |
|---|---|---|---|---|
| `pm_c4` | `pm_c3` | `pm_c3` or `pm_e1` | `qv_h1` | `qv_h1`, `pm_c5` |
| `pm_c7` | nothing | the same | none | `pm_l4` |
| `pm_l1` | nothing | the same | none | `pm_l2`, `pm_l6` |
| `qv_s5` | `qv_s4`, `qv_h4` | the same | none | `sm_s1`, `mi_h1` |
| `qv_h4` | `qv_h3` | the same | `qv_s5` | `qv_s5`, `pm_c5` |
| `qv_t1` | nothing | the same | none | `pm_b2` |
| `qv_t3` | nothing | the same | none | `pb_k3` |
| `qv_t7` | nothing | the same | none | `pb_t2` |
| `qv_f1` | nothing | the same | `qv_f3` | `qv_f2`, `qv_f3` |
| `qv_f3` | `qv_f1` | the same | none | `qv_f4` |

`qv_s5` has the slice's objective on the first sheet,
"Keep the feast at the stone while they come to pull it up". In the whole game it is
QUESTS.md's, "Keep the feast at the stone while the hail comes": the men come first, and the
hail after (section 5.2).

## 9. Materials

None is new. Trnovita's top core is `core/giantbone`, whose row is SLICE-QUEENS-VALE.md 9.
The Ala's table is BOSSES.md's, and every piece of it is in `items.toml` today.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A furrow | the plough round Mlini (QV-T2) | a line that a walked body leaves behind it, which one named row cannot cross; closed on its own start, it holds for a year | she is one more thing to kill, and cannot be killed |
| A sickness that passes | `fever`: the sick of Mlini | an ability field: `spreads = { radius, every_ms }`, so that it goes to whoever stands close | standing close to the sick costs nothing |
| A knock | the miner's child and Zrna (QV-T6); the Dwarf Door (QH-S1) | a spot that takes a count of presses with a pause in it, and something behind it that answers the right one | the knock is a line of words |
| A trail read | the four wolves over the ice (PM-B8); the three kills (QV-T3) | marks on the ground that a character with the deed or the body sees, laid from a kill to a den | the wolves are found by walking about |
| Asked again | the one question: at the Spring (PM-B7), on the Brow (PM-B23) and at Gvozd (PM-B24) | a kept choice that is asked for again, on every visit and by others who were told; a different answer is a deed, and shuts a place | she asks once, like anybody |
| Rows that are counted | the vines under the hail (the Ala; QV-S5) | still bodies on the people's side with health of their own, which only the weather strikes; the proof is how many stand | the Ala is a boss in a field |
| Help at the half | Trnovita, for those who paid the cup (the Ala) | a post on the people's side that arrives when a named body is at half, for whoever has the deed | the cup buys a talk and nothing more |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A cart that is walked | SLICE-QUARRY-HILLS.md 10 | the plough-team (QV-T2); the bone-digger's cart (QV-F2) |
| A hand that may not strike | SLICE-PERUNS-BROW.md 10 | the pale woman is not struck (QV-T2); not one wolf killed (PM-B8) |
| A fight without an edge | SLICE-THE-YEAR.md 10 | the sick, pushed off the team and not cut (QV-T2) |
| Captives | SLICE-SALTMARSH.md 10 | the sick of Mlini; the vine-dressers in the rows |
| One that is followed | SLICE-PERUNS-BROW.md 10 | the pale woman, by the sick; the four wolves, up to the Ridge Camp (PM-B8) |
| A thing that ends a watch | SLICE-SALTMARSH.md 10 | the furrow, closed (QV-T2) |
| A day of the year | SLICE-POMER.md 10 | one night of the winter (QV-T2); Buga's day and the harvest (the Ala); high summer, for the scholar at the door |
| A reading | SLICE-QUEENS-VALE.md 10 | the queen's epitaph and her mark in the hedge (QV-T5); the satyr's song, heard to its end (QV-T4); the margin (PM-B10) |
| A choice kept | SLICE-QUEENS-VALE.md 10 | the map: the digger, the abbot or the monk (QV-F2); the man on the left, brought back or left (PM-B2) |
| A quest come back to | SLICE-POMER.md 10 | seven stones, one from each land's last Mudflood step (QV-F4) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | one candle (QV-T6); the map (QV-F2); the prayer book (PM-B10); a ringed stone (QV-F4) |
| One who does not strike first | SLICE-QUEENS-VALE.md 10 | the kobolds, for one who knocks two and one; the scholar at the door |
| A word to an enemy | SLICE-MIRINE.md 10 | the scholar, given milk: he leads the hail past this vineyard |
| Weather | SLICE-PERUNS-BROW.md 10 | the hail; rain, for the mill-ponds |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the screamer, the night wolf and the night ride; Trnovita, who does not fight one who paid the cup |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | Trnovita, at a quarter; the robbers, when the pay-chest is overturned |
| Cover that crumbles | SLICE-PONOR.md 10 | the ribs, which are the pillars of her hall |
| A room that turns | SLICE-QUARRY-HILLS.md 10 | Coil: a rib leans, and its shadow is struck |
| Blows that do not count | SLICE-QUARRY-HILLS.md 10 | the Ala, but for its jaw while it is down; the bats |
| A perch | SLICE-QUARRY-HILLS.md 10 | the hail cloud, which never lands; the cave-stalkers on the roof |
| Men who stand with you | SLICE-SALTMARSH.md 10 | the dragon, at the half |
| One that scatters | SLICE-SALTMARSH.md 10 | the bats, from fire and from a roar |
| A taking that wakes | SLICE-QUARRY-HILLS.md 10 | a flat stone lifted on the island wall |
| A ride | SLICE-MIRINE.md 10 | the night ride between Mlini and the monastery |
| A nest | SLICE-QUARRY-HILLS.md 10 | the paper nests in the ribs |
| A light that weakens | SLICE-MIRINE.md 10 | the screamer on the mill road |
| `mends` | SLICE-QUARRY-HILLS.md 10 | the night wolf, unless thorn holds him |
| `rises` | SLICE-QUEENS-VALE.md 10 | the drowned, unless they are fought on dry ground; the one who knocks, until his grave is staked |
| A sense | SLICE-PONOR.md 10 | the cave-folk in the lower galleries, who hunt by sound |
| A blow turned back | SLICE-UNSWORN-SHORE.md 10 | the Gilded at the wheel-house |
| A neighbour covered | SLICE-GVOZD.md 10 | why the man on the left matters (PM-B2, then PM-B18) |
| Hidden names | SLICE-FIVE-CHURCHES.md 10 | a Kept's name, found in a margin (PM-B10) |

The Vale's rest asks for seven things, and five of them are small. The furrow and the
counted rows are the two that make a night and a harvest into something to do.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A shapeless body | `bat_swarm` | the body's own mannequin |
| A dragon whole | `thorn_dragon`, `thorn_dragon_claw`, `thorn_dragon_tail` | nothing: it needs it |
| A jaw of cloud | `ala` | the body's own mannequin |
| A storm front | `ala_cloud` | the body's own mannequin |
| 1 look on a built rig | `plague_maiden` | the built bodies named in the rows |
| 8 faces | the people | the six townspeople that are built |
| A plough and twin oxen | the furrow (QV-T2) | none |
| The sick of Mlini | QV-T2 | the built townspeople |
| Vines in rows, in blocks, and vine-dressers | the Ala; QV-S5 | none |
| A pillar of bone that can fall | Coil: the ribs of Trnovita's hall | none |
| Props | a cask with a satyr in it, and a cup; the queen's epitaph; a boundary stone sunk in a hedge; one candle; a covered cart and a map of nine digs; seven ringed stones; a prayer book with a name in its margin; a pay-chest; a bowl of milk | none |
| The map | an island with a church, a monastery and a ruined wall; a spring; a cellar; a mine on four levels; an estate house; a hall of ribs under a hill; vineyards in blocks | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 170 strings, each under its key, against `assets/words/lint.toml` as it stands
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
- **People.** Every person PEOPLE.md lists for the land has a row: here or on an earlier
  sheet (7.2).
- **Not done.** `gm-tools words check` and the loader itself were not run: there is no
  compiler on this machine. Numbers are first guesses, not tuning.

## 13. What this sheet changed elsewhere

| File | What | Why |
|---|---|---|
| SLICE-PONOR.md | `evil_eye` has its row and a post there, with the pack at the approach to the Maze | BESTIARY.md posts it with any large pack of cave-folk, and no sheet had it |
| SLICE-QUARRY-HILLS.md, SLICE-POMER.md, SLICE-THE-YEAR.md | the notes that said the rest of the Vale was on no sheet | it is on this one |

The first sheet's QV-S5 keeps the feast against cutthroats, and says so. The Ala here is the
same day as QUESTS.md has it, and the two do not need to be chosen between: the men come
first, and the hail after.
