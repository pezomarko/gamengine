# Gvozd sheet (story content 16, v0)

Every row a builder would add to make Gvozd playable, in the engine's own formats, as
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
| Places | 7 words rows | a road to a river, a wooded mountain and a grave, of which nothing is built |
| Creatures | 8 kinds at their posts: 0 built, 6 from earlier sheets, 2 new rows | the looks of section 11 |
| Bosses | 1 | the rules of section 10 |
| New abilities | none | nothing |
| People | 1 row and its words | the quest table |
| Quests | 13 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 51 bodies at 4 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. This is act IV. Since 2026-12-26 the day at
Gvozd is behind the book (`../CAMPAIGN.md` 6): it was the spring of 1097, King Petar's, and it
is walked as the dream at the King's Grave (GV-R7). The crown (GV-C2) and the road north
(GV-R1) are the present, King Marko's. The rows stand as they were written for the day, and
their order is still to be re-cut. Nothing on this sheet changes how the day ended. GV-C1,
the descent for the crown, is on SLICE-PONOR.md, where it is done.

## 2. The walk

What a character does, start to end. Every step is a quest of section 8.

1. **The crown.** It has been brought up from the Pit. Carry it to the traitor's daughter,
   the one living person who saw it on his head. She names it. Then carry it to the king,
   who sends it north unworn (GV-C2).
2. **The road north.** Ride to where the road meets the river. The foreign king's host is on
   the far bank. A herald rides over with terms. Carry them to the king as they were given
   (GV-R1).
3. **The muster.** At the Watch. What the server did is standing in the line: the lands whose
   stones speak, the dwarves' guns, the Vila's archers, nine tall sons, three crews from
   Vala, and the gaps. Choose where to stand (GV-R2).
4. **A mile in the fog.** A lame man walks at the king's stirrup and offers him the day.
   Everyone hears the king refuse. Then he offers each of the sworn one small thing (GV-R3).
   The night before, a Huntress is asked the one question again, by a lady who has never
   met the people, and is shown a way down (PM-B24).
5. **The mountain.** Three charges come up the slope in lanes as wide as the road. Stand in
   the gaps the trees leave. Between them, carry the wounded back and keep the king's flank
   (GV-R4). A Soldier keeps his shield over the man on his left (PM-B18). A Whelp ties the
   standard to his own spear (PM-B30). At the third charge the king falls.
6. **What is kept.** In the rout, one thing can be carried off: the king's body, his banner,
   a wounded man, or his last word (GV-R5). A Thief reaches the king's ring before the strippers
   do (PM-B32).
7. **After.** The heads of the twelve kindreds hear every sworn person once (GV-R6). A Brute
   carries the gravestone up, with whoever will take a corner (PM-B22). Those who sleep at
   the King's Grave dream the day: steps 3 to 6 are walked there (GV-R7).

## 3. Places

Seven places, none built. The Watch and the King's Road are SLICE-FIVE-CHURCHES.md's; the
halls and the gate are Pomer's.

```toml
[place.gvozd]
name = "Gvozd"
the = "Gvozd"
line = "A wooded mountain in the north. The King's Road climbs it out of the fog."

[place.the_river]
name = "The River"
the = "the river"
line = "Where the King's Road meets the river. A host is camped on the far bank."

[place.the_slope]
name = "The Slope"
the = "the slope"
line = "The south slope of Gvozd. The trees leave gaps as wide as the road."

[place.wood_of_gvozd]
name = "Wood of Gvozd"
the = "the wood of Gvozd"
line = "The wood on the mountain. Its lady has never met the people."

[place.hinds_way]
name = "Hinds' Way"
the = "the hinds' way"
line = "A deer path down the north face. No horse can follow it."

[place.mountains_foot]
name = "Mountain's Foot"
the = "the mountain's foot"
line = "Where the dwarves' cart stops. No cart goes up that slope."

[place.kings_grave]
name = "King's Grave"
the = "the King's Grave"
line = "The mountain, afterwards. Who sleeps beside the grave dreams the day."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the King's Road, the last mile | `stirrup` | `lame_one` × 1 | on the day, in the fog | GV-R3: he offers, and is not fought |
| the line, at the Watch and on the slope | `line` | `levy_man` × 12, `dwarf_shot` × 6, `elf` × 6, `tall_son` × 9, `corsair` × 6 | on the day; each kind if the server earned it | GV-R2, GV-R4: on the people's side |
| the slope, in the rout | `strippers` | `stripper` × 6 | after the third charge | PM-B32: they run with what they take |
| over the slope | `ring_of_birds` | `vulture` × 5 | after the third charge | a ring in the sky over a fight that is over |

By kind: `levy_man` 12, `tall_son` 9, `dwarf_shot` 6, `elf` 6, `corsair` 6, `stripper` 6,
`vulture` 5, `lame_one` 1.

The foreign host has no post and no row. BOSSES.md: its men are soldiers and people, and
none of them is in the bestiary. The three charges are lanes on the slope (section 10), and
nobody is asked to kill a number of anything. `lame_one` is SLICE-PONOR.md's, `levy_man` is
SLICE-SALTMARSH.md's, `dwarf_shot` and `tall_son` are SLICE-QUARRY-HILLS.md's, `elf` is
SLICE-PERUNS-BROW.md's and `corsair` is SLICE-UNSWORN-SHORE.md's. The herald of GV-R1, the
lame man's offers and the foreign sergeant of PM-B32 are in the quests' own words.

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `lame_one` | SLICE-PONOR.md 4 |
| `levy_man` | SLICE-SALTMARSH.md 4 |
| `dwarf_shot` | SLICE-QUARRY-HILLS.md 4 |
| `elf` | SLICE-PERUNS-BROW.md 4 |
| `tall_son` | SLICE-QUARRY-HILLS.md 4 |
| `corsair` | SLICE-UNSWORN-SHORE.md 4 |

2 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `vulture`: `bite` added as the second blow the table wants.

`stripper` has no entry in BESTIARY.md: PM-B32 names the trade. The vulture is posted here
because BESTIARY.md posts it wherever something is dying, and no other sheet has one.

```toml
[[creature]]
key = "stripper"
name = "Stripper"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["air"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 50
might = 1.0
primary = "dagger"
secondary = "kick"
actives = ["slip"]
sight = 700
leash = 500
respawn_s = 600
# runs = { with = "what he took", to = "the trees" }    # he fights only where the path ends (SLICE-UNSWORN-SHORE.md 10)

[[creature]]
key = "vulture"
name = "Vulture"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 60
might = 1.0
primary = "claw"
secondary = "bite"
actives = ["swoop"]
sight = 700
leash = 500
respawn_s = 600
# prefers = "the badly hurt"            # bind your wounds and it goes (SLICE-QUEENS-VALE.md 10)
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. One is written here, since the row has no entry there or
is one body of several: `stripper`.

```toml
[creature.stripper]
name = "Stripper"
a = "a stripper"
line = "A man who works a field after the battle. Rings first, then boots."
tip = "He runs with what he has taken. Reach him before the trees."

[creature.vulture]
name = "Vulture"
a = "a vulture"
line = "A great pale vulture. It waits for the hurt to stop moving."
tip = "It comes only for the badly hurt. Bind your wounds and it goes."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 The battle at Gvozd

An event, for everyone sworn, once, on the calendar. It has no rank, no table and no blow in
bold. The battle is lost and the king dies, and nothing a player does moves that. These are
its parts as things to build.

| Blow | Built as | Waits for |
|---|---|---|
| The muster | the post `line` | strength set before the fight (SLICE-PERUNS-BROW.md 10): each kind stands there if the server earned it |
| The road | `lame_one` at `stirrup` | heard by all (SLICE-FIVE-CHURCHES.md 10), and a gift that is a debt (SLICE-PONOR.md 10): one small thing, offered to each |
| The mountain | nothing | a charge (section 10): three, in lanes as wide as the road |
| The king falls | nothing | once on a server (section 10): at the third charge, wherever the players are |
| What is kept | nothing | a choice kept (SLICE-QUEENS-VALE.md 10), for good, and a quest nobody gives (section 10) |
| The dream | nothing | a dream that replays (section 10): the day, walked again at the grave |

No holder, no mender, no striker: a line, and who stands next to whom. It drops nothing and
does not stand again.

## 6. New abilities

None is new on this sheet.

From earlier sheets, used here: `claw` (SLICE-QUEENS-VALE.md 6), `bite` (SLICE-QUEENS-VALE.md
6), `swoop` (SLICE-QUARRY-HILLS.md 6).

A charge is not a blow of anybody's: it is ground (section 10).

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Vila of Gvozd | `vila_of_gvozd` | Wood of Gvozd | QUESTS.md, PM-B24 |

From earlier sheets, giving quests here: `branigoj` (SLICE-POMER.md 7), `hranimir`
(SLICE-SALTMARSH.md 7), `klaudija` (SLICE-POMER.md 7), `kosmat` (SLICE-QUARRY-HILLS.md 7),
`mratin` (SLICE-POMER.md 7), `trpislav` (SLICE-QUEENS-VALE.md 7).

Everybody else here has a row already. The king, the ban, Mratin, Klaudija, Trpislav and
Hranimir are Pomer's, and on this day they stand where the quest says: at the Watch, on the
road, on the slope. The king of that day is Petar, who has no row: in the dream his quests
begin by themselves. Kosmat stays in Klesari. The lady of the wood is in no section of
PEOPLE.md: her first line is PM-B24's.

```toml
[[creature]]
key = "vila_of_gvozd"
name = "Vila of Gvozd"
holds = ""
frame = "striker"              # no model: a vila, as the Vila of the Spring is (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "vila_of_gvozd"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md, or in the file the table above names for one
who is not there.

```toml
[person.vila_of_gvozd]
name = "Vila of Gvozd"
a = "the lady of the wood"
line = "The lady of the wood on Gvozd. She has never met the people."
hello = "You smell of the Spring and of the Brow. They let you pass. One question, then."
prompt = "Answer the lady of the wood"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 13 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B18 Soldier: the third charge | `hranimir` | PM-B17 (The Saltmarsh), GV-R3 | GV-R5 |
| PM-B22 Brute: the king's stone | `kosmat` | PM-B21 (The Unsworn Shore), GV-R6 | GV-R7 |
| PM-B24 Huntress: the way down | `vila_of_gvozd` | PM-B23 (Perun's Brow), GV-R3 | GV-R4 |
| PM-B30 Whelp: the standard | nobody | PM-B29 (Perun's Brow), GV-R3 | GV-R5 |
| PM-B32 Thief: for nothing | `trpislav` | PM-B31 (The Unsworn Shore), GV-R4 | GV-R6 |
| GV-C2 Whose crown | `klaudija` | GV-C1 | GV-R1 |
| GV-R1 The road north | `mratin` | the calendar | GV-R2 |
| GV-R2 The muster | `branigoj` | the calendar: on that day the Watch and the road are open to everyone sworn | GV-R3 |
| GV-R3 A mile in the fog | nobody | GV-R2 | GV-R4 |
| GV-R4 The mountain | nobody | GV-R3 | GV-R5 |
| GV-R5 What is kept | nobody | GV-R4 | GV-R6 |
| GV-R6 Twelve in the hall | `branigoj` | GV-R5 | GV-R7 |
| GV-R7 The King's Grave | `trpislav` | after the battle; open to those who came late | none |

Five are the last steps of five bodies: a Soldier's, a Brute's, a Huntress's, a Whelp's and a
Thief's (GRAPH.md 3). The Elder's last, PM-B28, is done in Pomer before the muster and is on
SLICE-POMER.md. Nobody gives GV-R5: it begins for everyone on the slope when the king falls.
Nobody gives GV-R3, GV-R4 or PM-B30 either: they are the dead king's, in the dream.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b18"
giver = "hranimir"
place = "the_slope"
kinds = ["hold"]
needs = [["pm_b17"], ["gv_r3"]]
opens = ["gv_r5"]
reward = { coin = 0 }

[[quest]]
key = "pm_b22"
giver = "kosmat"
place = "klesari"
kinds = ["carry"]
needs = [["pm_b21"], ["gv_r6"]]
opens = ["gv_r7"]
reward = { coin = 0 }

[[quest]]
key = "pm_b24"
giver = "vila_of_gvozd"
place = "wood_of_gvozd"
kinds = ["find", "choose"]
needs = [["pm_b23"], ["gv_r3"]]
opens = ["gv_r4"]
reward = { coin = 0 }

[[quest]]
key = "pm_b30"
giver = ""                # nobody gives it: it begins by itself (section 10)
place = "the_slope"
kinds = ["hold"]
needs = [["pm_b29"], ["gv_r3"]]
opens = ["gv_r5"]
reward = { coin = 0 }

[[quest]]
key = "pm_b32"
giver = "trpislav"
place = "the_slope"
kinds = ["find", "choose"]
needs = [["pm_b31"], ["gv_r4"]]
opens = ["gv_r6"]
reward = { coin = 2 }

[[quest]]
key = "gv_c2"
giver = "klaudija"
place = "lapcani_hall"
kinds = ["hear"]
needs = [["gv_c1"]]
opens = ["gv_r1"]
reward = { coin = 0 }

[[quest]]
key = "gv_r1"
giver = "mratin"
place = "north_gate"
kinds = ["find", "carry"]
needs = []
opens = ["gv_r2"]
# also: the calendar
reward = { coin = 0 }

[[quest]]
key = "gv_r2"
giver = "branigoj"
place = "the_watch"
kinds = ["choose"]
needs = []
opens = ["gv_r3"]
# also: the calendar: on that day the Watch and the road are open to everyone sworn
reward = { coin = 0 }

[[quest]]
key = "gv_r3"
giver = ""                # nobody gives it: it begins by itself (section 10)
place = "kings_road"
kinds = ["promise"]
needs = [["gv_r2"]]
opens = ["gv_r4"]
reward = { coin = 0 }

[[quest]]
key = "gv_r4"
giver = ""                # nobody gives it: it begins by itself (section 10)
place = "the_slope"
kinds = ["hold", "carry"]
needs = [["gv_r3"]]
opens = ["gv_r5"]
reward = { coin = 0 }

[[quest]]
key = "gv_r5"
giver = ""                # nobody gives it: it begins by itself (section 10)
place = "the_slope"
kinds = ["choose", "carry"]
needs = [["gv_r4"]]
opens = ["gv_r6"]
reward = { coin = 0 }

[[quest]]
key = "gv_r6"
giver = "branigoj"
place = "kings_hall"
kinds = ["hear"]
needs = [["gv_r5"]]
opens = ["gv_r7"]
reward = { coin = 0 }

[[quest]]
key = "gv_r7"
giver = "trpislav"
place = "kings_grave"
kinds = ["find"]
needs = []
opens = []
# also: after the battle; open to those who came late
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b18]
name = "Soldier: the third charge"
do = "Keep your shield over the man on your left to the end"
said = "I cannot hold the mountain. Nor can you. Hold the man beside you. That can be done."
said_done = "He is alive, and he is cursing. That is your doing. Sit down by him."

[quest.pm_b22]
name = "Brute: the king's stone"
do = "Carry the king's gravestone up the mountain"
said = "We cut it. The Knot, and no crown. He would have laughed at a crown. It is heavy."
said_done = "At the head, and level? Good. I will come up in the spring and look. Not before."

[quest.pm_b24]
name = "Huntress: the way down"
do = "Find the way down that horses cannot follow"
said = "You smell of the Spring and of the Brow. They let you pass. One question, then."
said_done = "The same, three times. I do not know your people. I know you. Go down by the hinds' way."

[quest.pm_b30]
name = "Whelp: the standard"
do = "Keep the king's standard up through the third charge"
said = "Boy. That spear. Tie it on and hold it up. Do not look at me. Look at the line."
said_done = "It was up when he fell. I saw it. They never did cut that spear down."

[quest.pm_b32]
name = "Thief: for nothing"
do = "Bring the king's ring to the council of the twelve"
said = "His ring. They will come for the ring. I cannot leave him. You know how it is done."
said_done = "On the table, and nobody paid you. I shall remember who brought it. So will they."

[quest.gv_c2]
name = "Whose crown"
do = "Carry the crown to the traitor's daughter, then to the king"
said = "That is it. I held the cushion. It is lighter than it looked on him."
said_done = "I will not wear it. Send it north. Let them all see what it bought, and what it did not."

[quest.gv_r1]
name = "The road north"
do = "Ride the King's Road to the river and count the fires"
said = "The road runs straight to that river. Go and see how many fires. Count honestly."
said_done = "More than we are. I knew it. I wanted to hear it from somebody who had looked."

[quest.gv_r2]
name = "The muster"
do = "Take your place in the king's line"
said = "Eleven kindreds said yes. You asked me once how many would come. Count them."
said_done = "Stand there, then. Know the man on your left. It will matter."

[quest.gv_r3]
name = "A mile in the fog"
do = "Ride the last mile beside the king"
said = "No. Whatever it is, no."
said_done = "He asked you too? And you said no. Then we are the same sort of fool."

[quest.gv_r4]
name = "The mountain"
do = "Hold the line through three charges"
said = "I know how it ends. I am going anyway. So are you, or you would not be here."
said_done = "Keep the tongue. Keep the law. The rest was only ever a crown."

[quest.gv_r5]
name = "What is kept"
do = "Carry one thing off the mountain"
said = "Take something. Anything. Do not go down empty."
said_done = "You carried that? Then somebody did. Good. Sit. You are bleeding."

[quest.gv_r6]
name = "Twelve in the hall"
do = "Speak once before the council of the twelve kindreds"
said = "A ban holds the land when the king is away. He is away. Say what you carried."
said_done = "Heard, and written. Now come out to the field. The people will say the rest."

[quest.gv_r7]
name = "The King's Grave"
do = "Sleep one night at the King's Grave"
said = "I had the shield and I was on the wrong side of him. Lie down there. You will see."
said_done = "You saw it. Then it is still the same. I keep hoping it will be different."
```

## 9. Materials

None. Nothing drops at Gvozd.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| Once on a server | the battle; the King's Road, which opens on its day; the king, who falls | an event with a date and a fixed end, which runs one time: `once` | the last stand is a fight that is there every evening |
| A dream that replays | the King's Grave (GV-R7) | a place where one who sleeps walks a copy of a finished event, alone, and may choose in it | whoever comes late has missed the book |
| A charge | the three charges up the slope (GV-R4) | lanes drawn on ground that run on a count, with nothing in them to kill; trees are the cover | the host has to be a kind of creature, and it must not be |
| A quest nobody gives | what is kept (GV-R5) | a quest that an event begins, for everyone there | a dead king hands out a quest |
| A neighbour covered | the man on the left (PM-B18); the standard on a spear (PM-B30) | a guard that takes a marked blow meant for the body beside it | a line is bodies standing close |
| The line read | the muster at the Watch (GV-R2) | a post whose bodies are there or not by what the server did, and a place in it that a character takes | act II leaves nothing to look at |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A choice kept | SLICE-QUEENS-VALE.md 10 | where to stand (GV-R2); the small thing refused, or not (GV-R3); what is carried off (GV-R5); the ring sold or laid on the table (PM-B32); the lady's question (PM-B24) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the crown (GV-C2); the banner; the standard on a spear (PM-B30); the ring (PM-B32) |
| A word carried | SLICE-POMER.md 10 | the herald's terms, as they were given (GV-R1); the king's last word (GV-R5) |
| A day of the year | SLICE-POMER.md 10 | the road's day |
| Fog | SLICE-FIVE-CHURCHES.md 10 | the last mile (GV-R3) |
| Heard by all | SLICE-FIVE-CHURCHES.md 10 | the king's refusal on the road |
| A gift that is a debt | SLICE-PONOR.md 10 | the one small thing the lame man offers (GV-R3) |
| Men who stand with you | SLICE-SALTMARSH.md 10 | the whole line |
| Strength set before the fight | SLICE-PERUNS-BROW.md 10 | the line at the muster: guns, archers, tall sons, crews |
| A count the server keeps | SLICE-MIRINE.md 10 | what Pomer is afterwards: the choices added up; the Knot, if enough are sworn (GV-R6) |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | each charge; the standard through the third (PM-B30) |
| A haul by several hands | SLICE-SALTMARSH.md 10 | the gravestone, with whoever will take a corner (PM-B22); the wounded carried back |
| A thread laid | SLICE-PONOR.md 10 | three cut twigs at each turn of the deer path (PM-B24) |
| A hand unseen | SLICE-SALTMARSH.md 10 | the king's ring, before the strippers (PM-B32) |
| One that runs | SLICE-UNSWORN-SHORE.md 10 | a stripper with the ring |
| One that follows a light | SLICE-QUEENS-VALE.md 10 | the vultures, which come only for the badly hurt |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the night before the battle (PM-B24); the grave, afterwards |
| A rank | SLICE-MIRINE.md 10 | the line |

The whole of this sheet is one event and what is left after it. It asks for no new blow and no
new body but a man with a knife. What it asks for is a server that remembers.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A flyer that lands | `vulture` | the body's own mannequin |
| 1 look on a built rig | `stripper` | the built bodies named in the rows |
| 1 face | the people | the six townspeople that are built |
| Props | the crown; a cushion; a standard and a broken pole; the king's ring; a gravestone with the Knot on it and no crown; three cut twigs; a bridge of boats half built | none |
| The map | a road straight to a river, with a camp on the far bank; a wooded slope whose trees leave gaps as wide as the road; a deer path down the north face; a grave | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 86 strings, each under its key, against `assets/words/lint.toml` as it stands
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

The present begins where GV-R6 ends: the people have chosen.
