# The year sheet (story content 17, v0)

Every row a builder would add to make the year playable, in the engine's own formats, as
SLICE-QUEENS-VALE.md did for the Vale: creature rows as `assets/content/creatures.toml` has
them, ability rows as `abilities.toml`, words as `assets/words/en.toml`, and the posts as a
map places them. This sheet is the whole ring of six feasts. A row that an earlier
sheet wrote is named and not repeated: its key is the same everywhere.

Status (2026-12-25): v0, the content lead's, third round. **Proposals only.** Nothing under
`assets/` or `crates/` was changed, and none of this is built. The rows were checked as
section 12 says, by a port of the loader's rules and of the words lint, not by the tools
themselves.

## 1. What is on the sheet

| | Count | Waits for |
|---|---|---|
| Places | 7 words rows | seven small places in Pomer and the Vale; the rest are on other sheets |
| Creatures | 7 kinds at their posts: 0 built, 6 from earlier sheets, 1 new row | the looks of section 11 |
| Bosses | 0 | the rules of section 10 |
| New abilities | none | nothing |
| People | 1 row and its words | the quest table |
| Quests | 6 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 28 bodies at 6 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. The year is not a land. It is six feasts
in a ring, kept in Pomer and the Queen's Vale, which every sworn character can reach. A
feast is open for its own days, every year, before Gvozd and after it, and a character who
arrives between feasts begins with the next.

| Feast | Quest | Kept at | By the calendar on the wall |
|---|---|---|---|
| The turn of the year | YR-1 | the well, then five doors: Smithy, Tavern, Market, hall, side chapel | a night of the Twelve Days |
| The day winter ends | YR-2 | the Market to the river, by the south gate | a day in March |
| The Green Rider's day | YR-3 | the bounds of Mlini | 23 April |
| Midsummer | YR-4 | the hill above the Spring, and the water meadow | 24 June |
| The Thunderer's day | YR-5 | the law-bench, and a boundary in the Vale | 20 July |
| The night the dead are fed | YR-6 | the graves on the Vale road | the night of 1 November |

The days are a reading of the calendar, and the director's to set (INDEX.md 7, question 14).

## 2. The walk

What a character does in a year. Every step is a quest of section 8, and the sixth leads
back to the first.

1. **Seven masks.** The smith strikes the cold anvil three times and the singers set out
   from the well. The seventh mask has a fever: put it on and take the sack. Sing at five
   doors and count the masks at each. At the third there are eight. Do not speak to the
   eighth, and do not lift its mask (YR-1).
2. **The straw woman.** Carry her on a pole from the Market to the river, with the children
   behind. She grows heavier, and rimes come out of the ditches. Whoever carries cannot
   strike. Throw her in, walk back, and do not look round (YR-2).
3. **The green boy.** Walk a boy sewn into branches round the bounds of Mlini, with the
   flocks behind him. The Shepherd's wolves walk beside the round with their mouths shut,
   while no iron is drawn. Turn the men of the Wood with fists, a kick, a staff, a shout
   (YR-3).
4. **Over the fire.** Jump the midsummer fire hand in hand with another. Then go down and
   watch the vilas dance, from outside the ring of darker grass (YR-4).
5. **An oath-helper.** Two neighbours dispute a boundary stone. Walk the boundary first.
   Swear for the one who is right, on a raised weapon, under a dry storm, or refuse them
   both (YR-5).
6. **A place at table.** Carry a loaf to each grave with nobody left to bake for it. Tonight
   a restless one is not burnt: walk it home, let it stand at its own table while a candle
   lasts, and walk it back. Keep the dog-heads off the graves until cock-crow (YR-6).

Three things run through it. The well-woman's red thread takes a knot for each feast kept.
A feast kept as it should be leaves one small thing that nobody gave, and it makes the next
feast lighter. And several quests on other sheets fall on a feast day (section 8.1).

## 3. Places

Seven places, none built. The rest of what the feasts use is built or on an earlier sheet.
The well, the Market, the Smithy, the Tavern and the Dungeon's door are in the tree (`well`,
`market`, `smithy`, `tavern`, `threshold`), and so is the south gate, as `gateway`. The
law-bench, the side chapel and the nuns' house are SLICE-POMER.md's (`law_bench`,
`side_chapel`, `nuns_house`). Mlini and the king's hall are SLICE-QUEENS-VALE.md's (`mlini`,
`kings_hall`). The Spring is SLICE-QUEENS-VALE-REST.md's (`the_spring`).

```toml
[place.river_bank]
name = "River Bank"
the = "the river bank"
line = "Outside the south gate. The straw woman goes into the water here."

[place.mlinis_bounds]
name = "Mlini's Bounds"
the = "the bounds of Mlini"
line = "The marks round Mlini's fields. They are walked once a year."

[place.woods_edge]
name = "Wood's Edge"
the = "the edge of the Robbers' Wood"
line = "Where the fields stop. One day a year the wolves come this far, mouths shut."

[place.fire_hill]
name = "Fire Hill"
the = "the hill above the Spring"
line = "A bare hill above the Spring. The midsummer fire is lit on it."

[place.water_meadow]
name = "Water Meadow"
the = "the water meadow"
line = "Wet grass below the Spring. A ring of darker grass shows where they dance."

[place.boundary_stone]
name = "Boundary Stone"
the = "the boundary stone"
line = "A stone between two fields in the Vale. Its old bed is under the turf."

[place.road_graves]
name = "Graves by the Road"
the = "the graves on the Vale road"
line = "Graves beside the Vale road. Bread and wine go out to them before dark."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the ditches by the road to the river | `rimes` | `rime_elemental` × 4 | the day winter ends | YR-2: kept off whoever carries |
| the wood's edge | `shut_mouths` | `shepherds_wolf` × 6 | the Green Rider's day | YR-3: beside the round, while no iron is drawn |
| the bounds of Mlini, at three of the marks | `sheep_thieves` | `robber` × 4, `robber_bowman` × 2 | the Green Rider's day | YR-3: turned with fists, a kick, a staff, a shout |
| the water meadow | `dance` | `vila` × 7 | midsummer night | YR-4: watched from outside the ring |
| the graves on the Vale road | `diggers` | `psoglav_digger` × 4 | the night the dead are fed | YR-6: kept off until cock-crow |
| the same | `fed` | `restless` × 1 | the night the dead are fed | YR-6: walked home, and back |

By kind: `vila` 7, `shepherds_wolf` 6, `rime_elemental` 4, `robber` 4, `psoglav_digger` 4,
`robber_bowman` 2, `restless` 1.

`rime_elemental` and `shepherds_wolf` are SLICE-PERUNS-BROW.md's, `psoglav_digger` is
SLICE-QUARRY-HILLS.md's, and the robbers and the restless are SLICE-QUEENS-VALE.md's. The
six other singers, the children with torches, the green boy, the flocks and the two
neighbours are people who do not fight. As with captives on the earlier sheets, they have
no row: each is a look on a built townsperson (section 11).

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `rime_elemental` | SLICE-PERUNS-BROW.md 4 |
| `shepherds_wolf` | SLICE-PERUNS-BROW.md 4 |
| `robber` | SLICE-QUEENS-VALE.md 4 |
| `robber_bowman` | SLICE-QUEENS-VALE.md 4 |
| `psoglav_digger` | SLICE-QUARRY-HILLS.md 4 |
| `restless` | SLICE-QUEENS-VALE.md 4 |

1 new row. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

`vila` is the kind that Ildina is one of (`dark_vila`, SLICE-PERUNS-BROW.md 4). BESTIARY.md
gives the kind no Fights line: the row has the Spring's water and the ring. Nobody is asked
to fight seven of them.

```toml
[[creature]]
key = "vila"
name = "Vila"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
frame = "caster"
aspects = ["water", "grass"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 3000
might = 2.2
primary = "water_blow"
secondary = "chill_wave"
actives = ["fairy_ring", "entangle"]
sight = 800
leash = 600
respawn_s = 600
# dances = { on = "midsummer night" }  # then, and only then, they may be watched (section 10)
# the ring is `fairy_ring`: step in and you dance until dawn
# BESTIARY.md gives a vila her kind's element; these are the Spring's
```

### 4.3 Their words

The lines and tips are BESTIARY.md's.

```toml
[creature.vila]
name = "Vila"
a = "a vila"
line = "A lady of the Court. What she promises she does, and she holds you to yours."
tip = "She is strongest inside her ring. Fight her outside it, or not at all."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

None is on this sheet.

## 6. New abilities

None is new on this sheet.

From earlier sheets, used here: `fairy_ring` (SLICE-PERUNS-BROW.md 6).

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| The Eighth Mask | `eighth_mask` | Market | QUESTS.md, YR-1 |

From earlier sheets, giving quests here: `branigoj` (SLICE-POMER.md 7), `dobra`
(SLICE-POMER.md 7), `janja` (SLICE-POMER.md 7), `marusa` (SLICE-POMER.md 7), `vida`
(SLICE-PONOR.md 7), `wolf_shepherd` (SLICE-QUEENS-VALE.md 7).

The six who give the feasts have rows already. On its day each stands where the feast begins:
the ban at the law-bench, the Shepherd at the wood's edge. The eighth mask is a person row so
that `E` works on it, which is the thing not to do. It has no first line.

```toml
[[creature]]
key = "eighth_mask"
name = "The Eighth Mask"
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
role = "eighth_mask"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md, or in the file the table above names for one
who is not there.

```toml
[person.eighth_mask]
name = "The Eighth Mask"
a = "the eighth mask"
line = "A masked singer nobody brought. It knows a verse the others were not taught."
hello = ""
prompt = "Lift its mask"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 6 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| YR-1 Seven masks | `vida` | the turn of the year | YR-2 |
| YR-2 The straw woman | `janja` | the day winter ends | YR-3 |
| YR-3 The green boy | `wolf_shepherd` | the Green Rider's day | YR-4 |
| YR-4 Over the fire | `dobra` | midsummer night | YR-5 |
| YR-5 An oath-helper | `branigoj` | the Thunderer's day | YR-6 |
| YR-6 A place at table | `marusa` | the night the dead are fed | YR-1 |

**Quests on other sheets that a feast touches.** They are not part of the ring.

| Feast | Quest | What the feast does | Its sheet |
|---|---|---|---|
| The turn of the year | QV-T7 | nobody opens to a lone knock | SLICE-QUEENS-VALE.md |
| The day winter ends | PO-T1 | the mills at the falls stand still | SLICE-PONOR.md |
| The Green Rider's day | QV-T3 | the Shepherd reads his list aloud | SLICE-QUEENS-VALE.md |
| Midsummer | PB-S3 | the Vila's test can be begun | SLICE-PERUNS-BROW.md |
| The Thunderer's day | PB-S4 | the old priest pours milk at Kosenc's stone | SLICE-PERUNS-BROW.md |
| The night the dead are fed | MI-T2, MI-T6 | the Greeks feed theirs | SLICE-MIRINE.md |
| The night the dead are fed | FC-N1 | a name read on the field counts double | SLICE-FIVE-CHURCHES.md |
| Any feast | PM-L6 | the lesson is read in the people's letters | SLICE-POMER.md |

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "yr_1"
giver = "vida"
place = "well"
kinds = ["carry", "promise"]
needs = []
opens = ["yr_2"]
# also: the turn of the year
reward = { coin = 0 }

[[quest]]
key = "yr_2"
giver = "janja"
place = "threshold"
kinds = ["carry", "promise"]
needs = []
opens = ["yr_3"]
# also: the day winter ends
reward = { coin = 0 }

[[quest]]
key = "yr_3"
giver = "wolf_shepherd"
place = "woods_edge"
kinds = ["escort", "promise"]
needs = []
opens = ["yr_4"]
# also: the Green Rider's day
reward = { coin = 0 }

[[quest]]
key = "yr_4"
giver = "dobra"
place = "tavern"
kinds = ["promise", "learn"]
needs = []
opens = ["yr_5"]
# also: midsummer night
reward = { coin = 0 }

[[quest]]
key = "yr_5"
giver = "branigoj"
place = "law_bench"
kinds = ["hear", "choose"]
needs = []
opens = ["yr_6"]
# also: the Thunderer's day
reward = { coin = 0 }

[[quest]]
key = "yr_6"
giver = "marusa"
place = "nuns_house"
kinds = ["carry", "hold"]
needs = []
opens = ["yr_1"]
# also: the night the dead are fed
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.yr_1]
name = "Seven masks"
do = "Go round the doors of Pomer with the masked singers"
said = "Seven go out and seven come back. If you count eight, sing louder and look at your feet."
said_done = "Seven. Good. What is in the sack that nobody gave? Keep it. It is for the spring."

[quest.yr_2]
name = "The straw woman"
do = "Carry the straw woman to the river and do not look back"
said = "My grandmother drowned one every spring. Carry her straight. Do not look round after."
said_done = "Under, and you did not turn. She will be back in her season. That is what straw is for."

[quest.yr_3]
name = "The green boy"
do = "Walk the green boy round the bounds of Mlini"
said = "Today their mouths are shut. Keep your iron in its sheath and they stay shut. Walk."
said_done = "Round, and no blade out. I have read the list. Mlini is not on it this year."

[quest.yr_4]
name = "Over the fire"
do = "Jump the midsummer fire and watch the dance from outside"
said = "Jump it with somebody you would keep. Then go down and look. Stay off the dark grass."
said_done = "You saw them, and you are here. Most who see them are found at dawn, still dancing."

[quest.yr_5]
name = "An oath-helper"
do = "Walk the boundary, then swear for a neighbour or refuse"
said = "Each wants twelve to swear he is honest. Walk the boundary before you lift anything."
said_done = "The stone's bed was on his side? Then that is the judgement. The sky did not object."

[quest.yr_6]
name = "A place at table"
do = "Carry bread to the graves and walk one of the dead home"
said = "A loaf for each name with nobody left to bake for it. More every year. Carry them."
said_done = "All fed, and all gone home. Something was left at our table for you. I did not see who."
```

## 9. Materials

None. The thread, the twist of straw, the twig in bud, the dry sprig, the cold coal, the ear
of corn and the mask are quest things. The thread, six times knotted, is a named thing
against the ill look, and that is all it does.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A mask | the seven masks (YR-1); the mask left at the nuns' table (YR-6) | a worn thing that takes the name off its wearer, and a post whose bodies the wearer can count | the singers are a walk between doors |
| One not to be spoken to | the eighth mask (YR-1); whoever calls on the way back from the river (YR-2), or from inside the ring (YR-4) | an `E`, a turn or a step that breaks the quest's promise | there is nothing to refuse |
| A thread that takes knots | the red thread (YR-1 to YR-6) | a named thing with a count on it, one for each feast kept; at six it turns the ill look aside | six feasts with nothing to show for them |
| The thing nobody gave | the twist of straw, the twig in bud, the dry sprig, the cold coal, the ear of corn, the mask | a thing left on the map when a feast is kept as it should be, which changes one step of the next feast | each feast stands alone |
| A weight that grows | the straw woman (YR-2) | a carried thing that slows its carrier more the further it has come | she is a pole with straw on it |
| A fight without an edge | the men of the Wood on the Green Rider's day (YR-3) | a quest state in which a slash or a pierce breaks the promise; fists, a kick, a staff and a shout count | a hungry man dies on a feast day |
| Hand in hand | the midsummer fire (YR-4) | a thing two characters clear together, a cleanse for both, and a bond between them for a year | one jumps, and nothing is sworn |
| A truth set for the year | the stone's old bed (YR-5) | a fact the server draws once a year, which looking finds; the bolt falls nearest whoever swears against it | the right neighbour is the same one every year |
| One that is fed | the restless, on the night the dead are fed (YR-6) | a second answer on a row, good for one night: fed, it walks home and back, and lies still till the year turns | it is burnt on its own feast |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A day of the year | SLICE-POMER.md 10 | all six feasts |
| A promise | SLICE-POMER.md 10 | do not speak to it (YR-1); do not look round (YR-2); draw no iron (YR-3); do not step in (YR-4) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the sack; the straw woman on her pole; the basket of loaves |
| A hand that may not strike | SLICE-PERUNS-BROW.md 10 | whoever carries the straw woman (YR-2); the whole round, while the wolves walk beside it (YR-3) |
| A walk that fails on turning | SLICE-PERUNS-BROW.md 10 | the way back from the river (YR-2) |
| One who does not strike first | SLICE-QUEENS-VALE.md 10 | the Shepherd's wolves, while no iron is drawn (YR-3) |
| One that keeps off fire | SLICE-SALTMARSH.md 10 | the rimes, kept off with the children's torches (YR-2) |
| Captives | SLICE-SALTMARSH.md 10 | the singers; the children; the green boy and the flocks |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | the men of the Wood, turned and not killed (YR-3) |
| One that is followed | SLICE-PERUNS-BROW.md 10 | the green boy, from mark to mark (YR-3); the restless, walked home and back (YR-6) |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | the graves, until cock-crow; a candle at the table (YR-6) |
| A choice kept | SLICE-QUEENS-VALE.md 10 | whom to swear for, or neither (YR-5) |
| An oath under the guard | SLICE-FIVE-CHURCHES.md 10 | an oath-helper's word on a raised weapon (YR-5): the stone's rite in small |
| Weather | SLICE-PERUNS-BROW.md 10 | the dry storm over the Square (YR-5); the frost that gathers on the straw woman (YR-2) |
| A lure | SLICE-UNSWORN-SHORE.md 10 | whoever calls from inside the ring (YR-4) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the first night; midsummer night; the night the dead are fed |

Every feast is a promise and a thing not to do. The year asks for one new row and no new
blow. It asks for a calendar, and for a world that leaves something behind.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| 1 look on a built rig | `vila` | the built bodies named in the rows |
| 1 face | the people | the six townspeople that are built |
| Seven masks, and an eighth | the singers of YR-1: a bear, a horse, an eagle, a straw woman, a spinner, a smith, one with empty hands | the built townspeople, bare-faced |
| A coat of green branches | the green boy (YR-3) | a built townsperson at a child's size |
| A flock | the sheep of Mlini (YR-3) | none |
| Props | the red thread; a sack; a straw woman in a white shift, on a pole; children's torches; a fire to jump; a ring of darker grass; a boundary stone and its bed under the turf; a basket of loaves; a candle; the six things nobody gave | none |
| The map | a bank outside the south gate; marks round a village; a wood's edge; a bare hill; a wet meadow; a stone between two fields; graves beside a road | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 54 strings, each under its key, against `assets/words/lint.toml` as it stands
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

The feasts have an order and no dates of their own in the content: the days above are a
reading.
