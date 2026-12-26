# The Five Churches sheet (story content 14, v0)

Every row a builder would add to make the Five Churches playable, in the engine's own formats, as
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
| Places | 19 words rows | a map of the field, of which nothing is built |
| Creatures | 18 kinds at their posts: 0 built, 3 from earlier sheets, 15 new rows | the looks of section 11 |
| Bosses | 7 | the rules of section 10 |
| New abilities | 4 rows, 4 of which load today | nothing |
| People | 9 rows and their words | the quest table |
| Quests | 20 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 77 bodies at 11 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. The field opens when five stones speak
and the Five Hands are dead. This is act III, and its last fight is the Traitor King.

## 2. The walk

What a character does in the land, start to end. Every step is a quest of section 8. The
land opens on five stones woken and the Five Hands dead. Almost all of it is for twelve.

1. **The Watch.** Ride north with the weekly relief. The captain of the Watch looks at the
   five proofs and counts the stones that speak. Stand one night on the wall (FC-W1). Walk
   to the Assembly Mound and back by the bell: a hundred breaths, and a second bell that is
   not the watchman's (FC-W2). A lost column of the pope's Templars asks the way (FC-W3).
2. **The five doors.** Each proof opens one church, by day, and none of the five is a kill.
   Cross between the strokes of a seal (FC-D1). Step where a shade with a lantern steps
   (FC-D2). Read one line aloud while the rest keep the script off the reader (FC-D3).
   Overturn a counting table before the count is done (FC-D4). Stand under a look for a
   hundred breaths and strike nothing (FC-D5).
3. **The night.** The traitor's retinue musters round the Mound. Call its twelve captains
   home by name, from the Widows' Book, or cut them down until dawn (FC-N1). A Kept who
   talks wants his name read to him (FC-N2). Some nights a hand lifts out of the five
   mounds with a dragon's skull on it (FC-N3). The holes are filled by day (FC-N4).
4. **The School.** Its door is a Kept who examines twelve, element by element (FC-R1).
   Inside, the Voice says the people's oath backwards, and the School keeps one of the
   twelve (FC-R2). Beyond the lesson-room is the master's chair, and the book of names
   (FC-R5).
5. **The stone.** Twelve stand at twelve marks round Tuga's stone. Each speaks the people's
   oath on their own weapon, holding the guard through the curse that answers. Then iron
   bites, and at the end all twelve strike on one bell-note (FC-R3). The bell in Pomer rings
   once. Water is carried north from the well, and the stone is washed (FC-R4).
6. **Three bodies' steps.** A Veteran stands at dusk on the peg where he stood (PM-B20). A
   Sorceress brings her teacher to the man she left at the door (PM-B26). An Elder writes
   the fourth remedy back into the book (PM-B12).

## 3. Places

Sixteen places of the field and four in Pomer. Nothing of this land is in the words table.
The Bell Tower and the king's hall are there already, or on an earlier sheet.

```toml
[place.five_churches]
name = "Five Churches"
the = "the Five Churches"
line = "A grey field under the mountain wall. Five roofless churches, and fog."

[place.the_watch]
name = "The Watch"
the = "the Watch"
line = "The king's watch at the field's edge, relieved every week for what it hears."

[place.kings_road]
name = "King's Road"
the = "the King's Road"
line = "The road north, straight across the field and up into the Gvozd."

[place.the_field]
name = "The Field"
the = "the field"
line = "The grey field by night. The fires of a camp nobody pitched give no heat."

[place.assembly_mound]
name = "Assembly Mound"
the = "the Assembly Mound"
line = "Where the people met, and killed a king. A man sits here who throws no shadow."

[place.tugas_stone]
name = "Tuga's Stone"
the = "Tuga's stone"
line = "A stone of the Seven. The traitor died against it, cursing, and has not left."

[place.seals_church]
name = "Seal's Church"
the = "the Seal's church"
line = "The first church. A seal the size of a millstone falls on its nave."

[place.fords_church]
name = "Ford's Church"
the = "the Ford's church"
line = "The second church, flooded to the knee. A shade with a lantern shows a ford."

[place.pens_church]
name = "Pen's Church"
the = "the Pen's church"
line = "The third church. Letters run over its walls and write on whoever stands still."

[place.purses_church]
name = "Purse's Church"
the = "the Purse's church"
line = "The fourth church. Gold counts itself out on the ground, and each heap is hot."

[place.witness_church]
name = "Witness's Church"
the = "the Witness's church"
line = "The fifth church. Twelve stone seats, and one shade who watches."

[place.the_knuckles]
name = "The Knuckles"
the = "the Knuckles"
line = "Five low mounds in a row under the five churches. Somebody has been digging."

[place.school_door]
name = "School's Door"
the = "the School's door"
line = "By day the School has no door. By night its door is a Kept, who examines."

[place.lesson_room]
name = "Lesson-room"
the = "the lesson-room"
line = "The Voice at his lectern, saying the people's oath backwards."

[place.masters_chair]
name = "Master's Chair"
the = "the master's chair"
line = "Nothing sits in it. Twelve lamps throw twelve shadows round it."

[place.tugomirici_hall]
name = "Tugomirici Hall"
the = "the hall of the Tugomirici"
line = "A hall in Pomer. It sends the Watch its relief each week."

[place.jamometici_hall]
name = "Jamometici Hall"
the = "the hall of the Jamometici"
line = "A hall in Pomer with twelve empty places."

[place.market_room]
name = "Room over the Market"
the = "the room over the Market"
line = "A room in Pomer. A woman lives here who came out of the School."

[place.town_wall]
name = "Town Wall"
the = "the wall"
line = "The wall of Pomer. The king walks it at dusk, and looks north."
```

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the King's Road by the Watch | `road` | `guard_rider` × 2, `living_fog` × 1 | night | FC-W1: what the Watch hears |
| the field | `fog` | `living_fog` × 2, `wisp` × 5 | always | FC-W2: stay within reach |
| the Purse's church | `gilded_shades` | `gilded` × 4 | with the banner | FC-D4 |
| the field round the Mound, the ranks | `host` | `skeleton` × 24, `guard_rider` × 4 | night | FC-N1: ranks in waves, riders in lanes |
| the same, the captains | `captains` | `host_captain` × 12 | night | FC-N1 |
| over the five mounds | `hand` | `bone_dragon` × 1, `bone_wing` × 2 | some nights, once the five doors are open | FC-N3 |
| the School's door | `examiner` | `keltuzar` × 1 | night | FC-R1: twelve, sworn, no squads |
| the lesson-room | `lesson` | `nemir` × 1 | after FC-R1 | FC-R2 |
| the master's chair | `chair` | `thirteenth` × 1, `shadow_fire` × 2, `shadow_water` × 2, `shadow_grass` × 2, `shadow_electric` × 2, `shadow_ground` × 2, `shadow_air` × 2 | after FC-R2 | FC-R5 |
| Tuga's stone | `traitor` | `traitor_king` × 1 | when the five doors are open | FC-R3 |
| the same, his Call | `the_call` | `guard_rider` × 4 | when he lifts a hand to the north | FC-R3 |

By kind: `skeleton` 24, `host_captain` 12, `guard_rider` 10, `wisp` 5, `gilded` 4,
`living_fog` 3, `bone_wing` 2, `shadow_fire` 2, `shadow_water` 2, `shadow_grass` 2,
`shadow_electric` 2, `shadow_ground` 2, `shadow_air` 2, `bone_dragon` 1, `keltuzar` 1, `nemir`
1, `thirteenth` 1, `traitor_king` 1.

`wisp` and `gilded` are SLICE-SALTMARSH.md's and `skeleton` is SLICE-MIRINE.md's. Four of the
five churches have no body in them: what is there is a rule (section 5.1). The Templars of
FC-W3 are the pope's host, which has ranks and no creature row yet (`../ENEMY.md` 8), and
are not posted. The shade the twelfth fights in the lesson-room is made from that
character, and has no row (section 10).

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `wisp` | SLICE-SALTMARSH.md 4 |
| `gilded` | SLICE-SALTMARSH.md 4 |
| `skeleton` | SLICE-MIRINE.md 4 |

15 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `living_fog`: BESTIARY.md names no weapon blow: `water_blow` is the nearest.

Seven rows have no entry in BESTIARY.md: `host_captain`, the twelve named captains BOSSES.md
gives the Dead Host, and the six shadows of the master's chair, two bodies to each. The Host's
ranks are `skeleton`, as BESTIARY.md posts them now. Keltuzar has his own key, since
`kept` is Sadron's row. The Thirteenth's own row has no element, because a row holds two and
he has six: his shadows carry them. The Bone Dragon is three bodies of 6,000 in two rows: the
skull, which carries the table, and two of `bone_wing`.

```toml
[[creature]]
key = "guard_rider"
name = "Guard Rider"
frame = "striker"              # no model: rider, a new rig (section 11)
aspects = ["water", "ground"]
attributes = { str = 16, agi = 16, con = 10, int = 6, spr = 6 }
health = 1500
might = 1.8
primary = "spear"
secondary = "greatsword"
actives = ["trample", "overhead"]
sight = 500
leash = 800
respawn_s = 600
# rider = "a dead guardsman"           # root the horse and he is on foot, and slow (SLICE-QUARRY-HILLS.md 10)

[[creature]]
key = "living_fog"
name = "Living Fog"
frame = "caster"              # no model: shapeless, a new rig (section 11)
aspects = ["water", "air"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 16 }
health = 1200
might = 2.0
primary = "water_blow"
secondary = "chill_wave"
actives = ["murk"]
sight = 800
leash = 600
respawn_s = 600
# weak_spot = "its heart"              # it can be hit only there (SLICE-QUARRY-HILLS.md 10)
# scatters_on = ["gust", "tail_wind"]   # wind blows it thin (SLICE-SALTMARSH.md 10)

[[creature]]
key = "host_captain"
name = "Captain of the Host"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water", "ground"]
attributes = { str = 16, agi = 16, con = 10, int = 6, spr = 6 }
health = 1500
might = 1.8
stagger_threshold = 400
primary = "greatsword"
secondary = "shield_bash"
actives = ["chill_wave", "overhead", "will_of_steel"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# rises = { before = "dawn" }          # cut down, he musters again (SLICE-QUEENS-VALE.md 10)
# home_on = "his name read, and his widow's words"    # he lies down for a week
# the table is the fight's, paid by the last captain down or home (SLICE-UNSWORN-SHORE.md 10):
# loot = { components = 4, standard = ["core/iron", "frame/ash", "catalyst/rime", "gem/quartz"],
#          top = ["core/steel", "frame/ironwood", "catalyst/rime", "gem/opal"], coin = 5 }

[[creature]]
key = "bone_dragon"
name = "Bone Dragon"
frame = "colossus"              # no model: a dragon's skull on a thumb of bone, a new rig (section 11)
aspects = ["ground", "water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "ground_blow"
actives = ["breath_water", "swoop", "murk"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# the Shadow is `swoop`, or `breath_water` with `murk`: cold fog, Chilled and blind
# grounded_by = "the great crossbows"  # the Watch's two, on the Mound (SLICE-UNSWORN-SHORE.md 10)
# the skull is struck last: when both wings are broken
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/rime", "gem/garnet"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/rime", "gem/opal"]   # core/giantbone once its row is in
coin = 5

[[creature]]
key = "bone_wing"
name = "Wing of Bone"
frame = "colossus"              # no model: two fingers of a Giant, a new rig (section 11)
aspects = ["ground", "water"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "ground_blow"
secondary = "slam"
actives = ["rake"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# weak_spot = { when = "on the ground" }    # the joints (SLICE-QUARRY-HILLS.md 10)
# falls_with = "the other wing, within a count"    # together, or it rises on the one (SLICE-PONOR.md 10)

[[creature]]
key = "keltuzar"
name = "Keltuzar"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["water"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "staff"
secondary = "ice_shard"
actives = ["chill_wave", "unsaying", "overhead", "frost_nova"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# asks = ["fire", "water", "grass", "electric", "ground", "air"]    # the Question, all six (section 10)
# rises = { after_s = 10, unless_read = "the page in his sleeve" }    # stagger him and take it (SLICE-QUARRY-HILLS.md 10)
# `kept` is Sadron's row (SLICE-QUEENS-VALE.md 4): this is the same kind under his own key
[creature.loot]
components = 3
standard = ["core/bronze", "frame/yew", "catalyst/rime"]
top = ["core/steel", "frame/yew", "catalyst/rime"]
coin = 3

[[creature]]
key = "nemir"
name = "Nemir the Voice"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 18 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "wand"
secondary = "gust"
actives = ["unsaying", "binding_word", "seal_of_silence", "whirlwind"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# said_back = { within_s = 6, cuts = true }    # another who has the ability uses it, and it is said back (section 10)
# keeps = "one of the twelve"          # at his last tenth he points, and that one fights their own shade (section 10)
[creature.loot]
components = 4
standard = ["core/bronze", "frame/yew", "catalyst/zephyr", "gem/garnet"]
top = ["core/steel", "frame/yew", "catalyst/zephyr", "gem/opal"]
coin = 5

[[creature]]
key = "thirteenth"
name = "The Thirteenth"
frame = "caster"              # no model: nothing sits in the chair: a body made of shadows (section 11)
aspects = []
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 18 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "wand"
secondary = "staff_sweep"
actives = ["unsaying", "murk", "seal_of_silence", "whirlwind"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# teaches = true                       # each blow is shown once, slowly, with its answer, and does no harm (section 10)
# BESTIARY.md gives him all six elements, and a row holds two: the six are his shadows, two to each
# BOSSES.md: the catalyst is that of the last lamp put out. `catalyst/umbra` stands for it here
[creature.loot]
components = 4
standard = ["core/bronze", "frame/yew", "catalyst/umbra", "gem/garnet"]
top = ["core/steel", "frame/ironwood", "catalyst/umbra", "gem/opal"]
coin = 5

[[creature]]
key = "shadow_fire"
name = "Fire Shadow"
frame = "caster"              # no model: a shadow on a wall (section 11)
aspects = ["fire"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 500
might = 1.3
primary = "fire_blow"
secondary = "firebolt"
actives = ["fireball"]
sight = 800
leash = 600
respawn_s = 600
# lamp = true                          # put out its lamp and it is gone (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "shadow_water"
name = "Frost Shadow"
frame = "caster"              # no model: a shadow on a wall (section 11)
aspects = ["water"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 500
might = 1.3
primary = "water_blow"
secondary = "ice_shard"
actives = ["frost_nova"]
sight = 800
leash = 600
respawn_s = 600
# lamp = true                          # put out its lamp and it is gone (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "shadow_grass"
name = "Thorn Shadow"
frame = "caster"              # no model: a shadow on a wall (section 11)
aspects = ["grass"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 500
might = 1.3
primary = "grass_blow"
secondary = "thorn"
actives = ["entangle"]
sight = 800
leash = 600
respawn_s = 600
# lamp = true                          # put out its lamp and it is gone (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "shadow_electric"
name = "Storm Shadow"
frame = "caster"              # no model: a shadow on a wall (section 11)
aspects = ["electric"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 500
might = 1.3
primary = "electric_blow"
secondary = "spark"
actives = ["thunderclap"]
sight = 800
leash = 600
respawn_s = 600
# lamp = true                          # put out its lamp and it is gone (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "shadow_ground"
name = "Stone Shadow"
frame = "caster"              # no model: a shadow on a wall (section 11)
aspects = ["ground"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 500
might = 1.3
primary = "ground_blow"
secondary = "stone_throw"
actives = ["quake"]
sight = 800
leash = 600
respawn_s = 600
# lamp = true                          # put out its lamp and it is gone (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "shadow_air"
name = "Wind Shadow"
frame = "caster"              # no model: a shadow on a wall (section 11)
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 500
might = 1.3
primary = "air_blow"
secondary = "shadow_dart"
actives = ["gust"]
sight = 800
leash = 600
respawn_s = 600
# lamp = true                          # put out its lamp and it is gone (SLICE-QUEENS-VALE.md 10)

[[creature]]
key = "traitor_king"
name = "The Traitor King"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground", "electric"]
attributes = { str = 18, agi = 18, con = 10, int = 6, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "sword"
secondary = "shield_bash"
actives = ["foreign_sword", "the_name", "thunderclap", "quake"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# takes = { all = 0, until = "twelve have spoken the oath" }    # no blade bites while the name is on the people (SLICE-QUARRY-HILLS.md 10)
# ends_on = { blows = 12, within_ms = 3000, on = "a bell-note" }    # at his last tenth: all twelve at once (section 10)
# the Call is the post `the_call`, and the Bargain is a gift that is a debt (SLICE-PONOR.md 10)
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/basalt", "gem/garnet"]
top = ["core/steel", "frame/ironwood", "catalyst/thunderstone", "gem/opal"]
coin = 5
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Nine are written here, since the row has no entry there
or is one body of several: `host_captain`, `bone_wing`, `keltuzar`, `shadow_fire`,
`shadow_water`, `shadow_grass`, `shadow_electric`, `shadow_ground`, `shadow_air`.

```toml
[creature.guard_rider]
name = "Guard Rider"
a = "a guard rider"
line = "A horseman of the traitor's guard, eight years dead. He rides you down."
tip = "Step out of his lane and root the horse. On foot he is slow."

[creature.living_fog]
name = "Living Fog"
a = "a living fog"
line = "The fog on the field is one thing, and it is hunting."
tip = "It parts you from each other. Stay within reach, and blow it thin with wind."

[creature.host_captain]
name = "Captain of the Host"
a = "a captain of the Host"
line = "A captain of the traitor's retinue, eight years dead. His widow lives in Pomer."
tip = "Cut down, he stands again before dawn. Hold him still, and read him home."

[creature.bone_dragon]
name = "Bone Dragon"
a = "the Bone Dragon"
line = "A dragon's skull, flying on wings built from a Giant's hand."
tip = "The great crossbows bring it down. Break the joints of both wings together."

[creature.bone_wing]
name = "Wing of Bone"
a = "a wing of the Bone Dragon"
line = "Two fingers of a Giant, made into a wing. On the ground its knuckles are open."
tip = "Break the joints while it is down. Both wings within a count, or it rises on one."

[creature.keltuzar]
name = "Keltuzar"
a = "Keltuzar"
line = "The Kept at the door of the School. He examines whoever would go in."
tip = "He names an element. Strike him with it before he finishes the sentence."

[creature.nemir]
name = "Nemir the Voice"
a = "Nemir the Voice"
line = "He spoke the bargain aloud, in a tongue the people did not have."
tip = "What he unsays, another of the twelve must say. Nobody wins this alone."

[creature.thirteenth]
name = "The Thirteenth"
a = "the Thirteenth"
line = "The master of the Black School. He was kept twelve times."
tip = "He teaches as he fights. Whatever he shows you once, he uses twice."

[creature.shadow_fire]
name = "Fire Shadow"
a = "a fire shadow"
line = "A shadow thrown by one of the twelve lamps. It strikes with fire."
tip = "Put out its lamp and it is gone. So is the light that wall was read by."

[creature.shadow_water]
name = "Frost Shadow"
a = "a frost shadow"
line = "A shadow thrown by one of the twelve lamps. It strikes with frost."
tip = "Put out its lamp and it is gone. So is the light that wall was read by."

[creature.shadow_grass]
name = "Thorn Shadow"
a = "a thorn shadow"
line = "A shadow thrown by one of the twelve lamps. It strikes with thorn."
tip = "Put out its lamp and it is gone. So is the light that wall was read by."

[creature.shadow_electric]
name = "Storm Shadow"
a = "a storm shadow"
line = "A shadow thrown by one of the twelve lamps. It strikes with thunder."
tip = "Put out its lamp and it is gone. So is the light that wall was read by."

[creature.shadow_ground]
name = "Stone Shadow"
a = "a stone shadow"
line = "A shadow thrown by one of the twelve lamps. It strikes with stone."
tip = "Put out its lamp and it is gone. So is the light that wall was read by."

[creature.shadow_air]
name = "Wind Shadow"
a = "a wind shadow"
line = "A shadow thrown by one of the twelve lamps. It strikes with wind."
tip = "Put out its lamp and it is gone. So is the light that wall was read by."

[creature.traitor_king]
name = "The Traitor King"
a = "the Traitor King"
line = "Zvonimir, eight years dead, still saying the curse against the stone."
tip = "No blade bites until twelve have spoken the oath. Then put him down."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 The five doors

Five rooms of rank V, by day, for one or a few, and none is a kill. BOSSES.md prints no blow
in bold: each room has one rule. Only the Purse's church has bodies in it.

| Blow | Built as | Waits for |
|---|---|---|
| The Seal's church | nothing | a trap (SLICE-QUARRY-HILLS.md 10) that falls in a fixed round (SLICE-MIRINE.md 10), and a thing lifted between strokes |
| The Ford's church | nothing | one that is followed (SLICE-PERUNS-BROW.md 10): the shade with the lantern; off his line there is no bottom |
| The Pen's church | nothing | a reading (SLICE-QUEENS-VALE.md 10) held through a count, and script that Silences whoever stands still |
| The Purse's church | `gilded` at `gilded_shades` | a count that ends in fire, and a thing that ends a watch (SLICE-SALTMARSH.md 10): the table overturned |
| The Witness's church | nothing | a blow turned back (SLICE-UNSWORN-SHORE.md 10) and a hand that may not strike (SLICE-PERUNS-BROW.md 10), for a hundred breaths |

Each door opens to its proof, which is a thing carried, and shuts behind whoever goes in.

### 5.2 The Dead Host

Rank VII, for many, an apex: a battle round the Mound in the fog. BOSSES.md prints no blow in
bold. Its bodies are the posts `host` and `captains`.

| Blow | Built as | Waits for |
|---|---|---|
| Ranks in waves | `skeleton` at `host` | waves: a post that sends its bodies by eights (`call`, SLICE-QUEENS-VALE.md 10) |
| Riders in lanes | `guard_rider` with `trample` | nothing |
| A captain cut down | `host_captain` | `rises` (SLICE-QUEENS-VALE.md 10): he stands again before dawn |
| A captain called home | nothing | a reading over a held body (SLICE-QUARRY-HILLS.md 10): his name and his widow's words, and a week at home |

When all twelve are down or home at once the fires go out, and the table is paid: a table that
is the fight's (SLICE-UNSWORN-SHORE.md 10). The Watch's bell is where the line is.

### 5.3 Keltuzar

Rank VI, for twelve, sworn, no squads: one body at the School's door, by night.

| Blow | Built as | Waits for |
|---|---|---|
| Question | `unsaying` (SLICE-QUEENS-VALE.md 6), cast when no answer comes | a question (section 10): an element named, and a count |
| Rod | `overhead`, which is built | nothing |
| Frost | `frost_nova`, which is built | nothing |

He stands again unless the page is read, and the page is in his sleeve: a hand on a staggered
body (SLICE-QUARRY-HILLS.md 10).

### 5.4 Nemir

Rank VII, for twelve: one body of 6,000 at a lectern. BOSSES.md prints one blow in bold and
three strands of the Knot in italics.

| Blow | Built as | Waits for |
|---|---|---|
| Unsaying | `unsaying` (SLICE-QUEENS-VALE.md 6) | said back (section 10) |
| Homeland | nothing | a room that turns (SLICE-QUARRY-HILLS.md 10): marked ground is gone until the chant is broken |
| Family | `seal_of_silence`, which is built | hidden names (section 10) |
| God | `binding_word` (section 6) | the unbinding: the oath said at the knot-stone of his lectern |

At his last tenth the School keeps one, who fights a shade of their own (section 10) while the
eleven finish him.

### 5.5 The Thirteenth

Rank VII, for twelve, beyond the lesson: a chair with nothing in it, twelve lamps and twelve
shadows. BOSSES.md prints no blow in bold: there are twelve lessons, and they are the
shadows'.

| Blow | Built as | Waits for |
|---|---|---|
| A lesson shown | nothing | a blow taught first (section 10): once, slowly, with its answer on the wall in light |
| A lesson used | each shadow's three blows, in its element | the order, which is any |
| A lamp put out | nothing | lamps (SLICE-QUEENS-VALE.md 10): its shadow is gone, and so is the light that wall was read by |

The book of names lies on the seat. Whoever holds it casts no shadow until it is put down.

### 5.6 The Bone Dragon

Rank VII, for many, the apex that turns on a Giant: a skull and two wings, each a body of
6,000.

| Blow | Built as | Waits for |
|---|---|---|
| Shadow | `swoop` (SLICE-QUARRY-HILLS.md 6), or `breath_water` with `murk` | the shadow on the field, which is the client's |
| Rake | `rake` (section 6) | the marked line |

The two great crossbows are engines worked by hand (SLICE-UNSWORN-SHORE.md 10): one party
serves them and nothing else. On the ground the joints are weak places, and both wings break
within a count or it rises on the one (SLICE-PONOR.md 10).

### 5.7 The Traitor King

Rank VII, for twelve, the last of act III: one body of 6,000 against Tuga's stone. BOSSES.md
prints his blows inside the account of the oath and of the king.

| Blow | Built as | Waits for |
|---|---|---|
| The Name | `the_name` (section 6) | an oath under the guard (section 10): the speaker holds through it |
| The Sword | `foreign_sword` (section 6) | a blow turned back (SLICE-UNSWORN-SHORE.md 10) |
| The Call | the post `the_call` | `call` (SLICE-QUEENS-VALE.md 10) |
| The Bargain | nothing | a gift that is a debt (SLICE-PONOR.md 10): stay in the ring of gold, and you fight for him |

Until twelve have spoken, no blade bites. At his last tenth he begins the curse again, and all
twelve strike within one breath, on a bell-note: twelve at once (section 10). Then the bell in
Pomer rings, and is heard by all (section 10).

## 6. New abilities

4 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `rake` | yes | the length of the line: today it reaches as far as a blow can |
| `binding_word` | yes | the unbinding: today it runs its time. It should end when the oath is said at his lectern |
| `foreign_sword` | yes | a blow turned back (SLICE-UNSWORN-SHORE.md 10): today a failed parry is only a hit |
| `the_name` | yes | the weakening of the wave by each body it passes |

From earlier sheets, used here: `trample` (SLICE-QUARRY-HILLS.md 6), `murk`
(SLICE-QUEENS-VALE.md 6), `bite` (SLICE-QUEENS-VALE.md 6), `breath_water` (SLICE-PONOR.md 6),
`swoop` (SLICE-QUARRY-HILLS.md 6), `unsaying` (SLICE-QUEENS-VALE.md 6).

`unsaying` is SLICE-QUEENS-VALE.md's, and is the School's whole art: Keltuzar's Question
unanswered, Nemir's lesson and the Thirteenth's all use it.

```toml
# A finger-tip dragged along the ground: one long cut straight ahead.
[[ability]]
key = "rake"
name = "Rake"
slot = "active"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 160, arc = 30, half_height = 40, windup_ms = 900, active_ms = 80, recovery_ms = 600, damage = { amount = 26, type = "slash", knockback = 150, stagger = 60 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 30 }

# A word of the bargain binds one of you: Rooted and Silenced.
[[ability]]
key = "binding_word"
name = "Binding Word"
slot = "active"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 700
[ability.step.area_effect]
shape = { cylinder = { radius = 70, height = 192 } }
origin = { aim = 900 }
delay_ms = 600
damage = { amount = 2, type = "blunt", knockback = 0, stagger = 30 }
effects = [ { status = "root", duration_ms = 8000, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "area" }, { status = "silence", duration_ms = 8000, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# The sword he took from a foreign hand, raised for one great cut. It can be parried.
[[ability]]
key = "foreign_sword"
name = "Foreign Sword"
slot = "active"
creature = true
cooldown_ms = 14000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 150, arc = 90, half_height = 40, windup_ms = 1000, active_ms = 80, recovery_ms = 800, damage = { amount = 38, type = "slash", knockback = 200, stagger = 80 }, max_targets = 3, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 80 }

# The curse: a wave from the stone, down a wide lane.
[[ability]]
key = "the_name"
name = "The Name"
slot = "active"
creature = true
cooldown_ms = 12000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1200
[ability.step.area_effect]
shape = { cone = { length = 500, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 24, type = "blunt", knockback = 300, stagger = 70 }
effects = [ { status = "weaken", duration_ms = 5000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true
```

### 6.1 Their words

```toml
[ability.rake]
name = "Rake"
line = "A finger-tip drags a marked line. Get off the line."

[ability.binding_word]
name = "Binding Word"
line = "He says the bargain, word by word. Each word binds one of you. The free unbind them."

[ability.foreign_sword]
name = "Foreign Sword"
line = "The sword rises. Parry it, or be cut by your own weapon."

[ability.the_name]
name = "The Name"
line = "He says the name he called the people. A wave comes from the stone. Hold your guard."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Tugomir | `tugomir` | The Watch | 13. The Five Churches |
| Tvrdoslav | `tvrdoslav` | Assembly Mound | 13. The Five Churches |
| Galdot | `galdot` | Assembly Mound | 13. The Five Churches |
| Gilem | `gilem` | King's Road | 13. The Five Churches |
| Hrvatin | `hrvatin` | The Watch | 13. The Five Churches |
| Stana | `stana` | Tugomirici Hall | 2. Pomer: the twelve kindreds |
| Dobroslava | `dobroslava` | Jamometici Hall | 2. Pomer: the twelve kindreds |
| Vidomira | `vidomira` | Room over the Market | 4. Pomer: envoys and strangers |
| Zdeslav | `zdeslav` | Bell Tower | 3. Pomer: the two clergies |

From earlier sheets, giving quests here: `king` (SLICE-PONOR.md 7).

Stana and Dobroslava are PEOPLE.md 2's, Zdeslav is PEOPLE.md 3's and Vidomira PEOPLE.md 4's:
all four stand in Pomer. Tvrdoslav stands at the Mound's edge. Hrvatin gives no quest: he is
what the Templars did (FC-W3). The king gives FC-R3 from the wall at dusk; his row is
SLICE-PONOR.md's.

```toml
[[creature]]
key = "tugomir"
name = "Tugomir"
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
role = "tugomir"

[[creature]]
key = "tvrdoslav"
name = "Tvrdoslav"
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
role = "tvrdoslav"

[[creature]]
key = "galdot"
name = "Galdot"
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
role = "galdot"

[[creature]]
key = "gilem"
name = "Gilem"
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
role = "gilem"

[[creature]]
key = "hrvatin"
name = "Hrvatin"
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
role = "hrvatin"

[[creature]]
key = "stana"
name = "Stana"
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
role = "stana"

[[creature]]
key = "dobroslava"
name = "Dobroslava"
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
role = "dobroslava"

[[creature]]
key = "vidomira"
name = "Vidomira"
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
role = "vidomira"

[[creature]]
key = "zdeslav"
name = "Zdeslav"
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
role = "zdeslav"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md.

```toml
[person.tugomir]
name = "Tugomir"
a = "Tugomir"
line = "Head of the Tugomirici, captain of the Watch. His kindred keeps Tuga's stone."
hello = "My kindred kept that stone. A king died against it. We keep it from here now."
prompt = "Talk to Tugomir"

[person.tvrdoslav]
name = "Tvrdoslav"
a = "Tvrdoslav"
line = "The watchman with the bell. He rings it every hundred breaths, in the fog."
hello = "A hundred breaths, then the bell. If you hear two bells, one of them is not mine."
prompt = "Talk to Tvrdoslav"

[person.galdot]
name = "Galdot"
a = "Galdot"
line = "A Kept who talks. He sits on the Mound by day, and throws no shadow."
hello = "I do not want to stand again. Find my name. It is in a book of prayers, in a margin."
prompt = "Talk to Galdot"

[person.gilem]
name = "Gilem"
a = "Gilem"
line = "A Templar lost in the fog, with a starving horse. He was at the sack of Pomer."
hello = "They said you were heretics. I have seen your churches. They lied, and we did it."
prompt = "Talk to Gilem"

[person.hrvatin]
name = "Hrvatin"
a = "Hrvatin"
line = "A farmer of the north road, at the roadside by the Watch. He has one hand."
hello = "They took the sheep and then my hand. They were hungry. I am told that explains it."
prompt = "Talk to Hrvatin"

[person.stana]
name = "Stana"
a = "Stana"
line = "Of the Tugomirici, keeper of their hall. She sends the Watch its relief each week."
hello = "They come back after a week and do not say what they heard. I have stopped asking."
prompt = "Talk to Stana"

[person.dobroslava]
name = "Dobroslava"
a = "Dobroslava"
line = "A widow of the Jamometici. Her hall has twelve empty places."
hello = "He rode with the traitor and did not come home. I do not ask you to mourn him."
prompt = "Talk to Dobroslava"

[person.vidomira]
name = "Vidomira"
a = "Vidomira"
line = "A woman who came out of the School. One of eleven, from a class of twelve."
hello = "Twelve of us went in. I was not the slowest at the door. That is all I claim."
prompt = "Talk to Vidomira"

[person.zdeslav]
name = "Zdeslav"
a = "Zdeslav"
line = "The bell-ringer. He strikes a wooden board for the hours, and oils the bell."
hello = "It is his bell. We do not ring it. I oil it. That is not the same."
prompt = "Talk to Zdeslav"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 20 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B20 Veteran: the same ground | `tugomir` | PM-B19 (Pomer), FC-D5 | FC-R3 |
| PM-B26 Sorceress: the door | `vidomira` | PM-B25 (The Ponor), FC-W2 | FC-N2 |
| PM-B12 Elder: the fourth remedy | `galdot` | PM-B27 (The Ponor), FC-W2 | PM-B28 (Pomer), FC-N2 |
| FC-W1 The relief | `stana` | nothing | FC-W2 |
| FC-W2 A hundred breaths | `tvrdoslav` | FC-W1 | FC-W3, FC-D1 |
| FC-W3 Bread for the Templars | `gilem` | FC-W2 | none |
| FC-D1 The Seal's church | `tugomir` | FC-W2, QV-H4 (Queen's Vale); the seal | FC-D2 |
| FC-D2 The Ford's church | `tugomir` | FC-W2, SM-H4 (The Saltmarsh); the sceptre | FC-D3 |
| FC-D3 The Pen's church | `tugomir` | FC-W2, MI-H5 (Mirine); the charter; a reader of the people's letters (PM-L1), or Vladislav (MI-T5) | FC-D4 |
| FC-D4 The Purse's church | `tugomir` | FC-W2, US-H5 (The Unsworn Shore); the banner | FC-D5 |
| FC-D5 The Witness's church | `tugomir` | FC-W2, PO-H4 (The Ponor); the crown's cross | FC-N1, FC-N3 |
| FC-N1 Called home | `dobroslava` | FC-D1, FC-D2, FC-D3, FC-D4, FC-D5; many; the Widows' Book (PM-K2) for the word's way | FC-R1 |
| FC-N2 The margin | `galdot` | FC-W2, PM-B10 (Queen's Vale) or FC-R5; a name to read; an Elder's PM-B12 and a Sorceress's PM-B26 come first | FC-R1, FC-R5 |
| FC-N3 The knuckles | `tugomir` | FC-D5; one party at the crossbows | FC-N4 |
| FC-N4 The holes | `tugomir` | FC-W1; by day, once a week | none |
| FC-R1 The examination | `tugomir` | FC-N1; twelve, sworn, all six elements among them | FC-R2 |
| FC-R2 The lesson | `tugomir` | FC-R1; twelve | FC-R3, FC-R5 |
| FC-R3 The people's oath | `king` | FC-R2; twelve | FC-R4 |
| FC-R4 Once | `zdeslav` | FC-R3 | GV-C1 (Gvozd) |
| FC-R5 The master's chair | `galdot` | FC-R2 | FC-N2 |

PM-B20 is a Veteran's fourth step, PM-B26 a Sorceress's fourth and PM-B12 an Elder's third;
all three are done here (GRAPH.md 3). FC-W1, FC-N1, FC-R3, FC-R4 and PM-B26 are given in
Pomer.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b20"
giver = "tugomir"
place = "the_watch"
kinds = ["hold"]
needs = [["pm_b19"], ["fc_d5"]]
opens = ["fc_r3"]
reward = { coin = 0 }

[[quest]]
key = "pm_b26"
giver = "vidomira"
place = "market_room"
kinds = ["escort"]
needs = [["pm_b25"], ["fc_w2"]]
opens = ["fc_n2"]
reward = { coin = 0 }

[[quest]]
key = "pm_b12"
giver = "galdot"
place = "assembly_mound"
kinds = ["read"]
needs = [["pm_b27"], ["fc_w2"]]
opens = ["pm_b28", "fc_n2"]
reward = { coin = 0 }

[[quest]]
key = "fc_w1"
giver = "stana"
place = "tugomirici_hall"
kinds = ["promise"]
needs = []
opens = ["fc_w2"]
reward = { coin = 0 }

[[quest]]
key = "fc_w2"
giver = "tvrdoslav"
place = "assembly_mound"
kinds = ["learn"]
needs = [["fc_w1"]]
opens = ["fc_w3", "fc_d1"]
reward = { coin = 0 }

[[quest]]
key = "fc_w3"
giver = "gilem"
place = "kings_road"
kinds = ["choose"]
needs = [["fc_w2"]]
opens = []
reward = { coin = 0 }

[[quest]]
key = "fc_d1"
giver = "tugomir"
place = "the_watch"
kinds = ["hold"]
needs = [["fc_w2"], ["qv_h4"]]
opens = ["fc_d2"]
# also: the seal
reward = { coin = 0 }

[[quest]]
key = "fc_d2"
giver = "tugomir"
place = "the_watch"
kinds = ["find"]
needs = [["fc_w2"], ["sm_h4"]]
opens = ["fc_d3"]
# also: the sceptre
reward = { coin = 0 }

[[quest]]
key = "fc_d3"
giver = "tugomir"
place = "the_watch"
kinds = ["read", "hold"]
needs = [["fc_w2"], ["mi_h5"]]
opens = ["fc_d4"]
# also: the charter; a reader of the people's letters (PM-L1), or Vladislav (MI-T5)
reward = { coin = 0 }

[[quest]]
key = "fc_d4"
giver = "tugomir"
place = "the_watch"
kinds = ["fight"]
needs = [["fc_w2"], ["us_h5"]]
opens = ["fc_d5"]
# also: the banner
reward = { coin = 0 }

[[quest]]
key = "fc_d5"
giver = "tugomir"
place = "the_watch"
kinds = ["promise"]
needs = [["fc_w2"], ["po_h4"]]
opens = ["fc_n1", "fc_n3"]
# also: the crown's cross
reward = { coin = 0 }

[[quest]]
key = "fc_n1"
giver = "dobroslava"
place = "jamometici_hall"
kinds = ["read", "fight"]
needs = [["fc_d1"], ["fc_d2"], ["fc_d3"], ["fc_d4"], ["fc_d5"]]
opens = ["fc_r1"]
# also: many; the Widows' Book (PM-K2) for the word's way
reward = { coin = 0 }

[[quest]]
key = "fc_n2"
giver = "galdot"
place = "assembly_mound"
kinds = ["read", "choose"]
needs = [["fc_w2"], ["pm_b10", "fc_r5"]]
opens = ["fc_r1", "fc_r5"]
# also: a name to read; an Elder's PM-B12 and a Sorceress's PM-B26 come first
reward = { coin = 0 }

[[quest]]
key = "fc_n3"
giver = "tugomir"
place = "the_watch"
kinds = ["fight"]
needs = [["fc_d5"]]
opens = ["fc_n4"]
# also: one party at the crossbows
reward = { coin = 0 }

[[quest]]
key = "fc_n4"
giver = "tugomir"
place = "the_watch"
kinds = ["promise"]
needs = [["fc_w1"]]
opens = []
# also: by day, once a week
reward = { coin = 0 }

[[quest]]
key = "fc_r1"
giver = "tugomir"
place = "the_watch"
kinds = ["fight"]
needs = [["fc_n1"]]
opens = ["fc_r2"]
# also: twelve, sworn, all six elements among them
reward = { coin = 0 }

[[quest]]
key = "fc_r2"
giver = "tugomir"
place = "the_watch"
kinds = ["fight"]
needs = [["fc_r1"]]
opens = ["fc_r3", "fc_r5"]
# also: twelve
reward = { coin = 0 }

[[quest]]
key = "fc_r3"
giver = "king"
place = "town_wall"
kinds = ["promise", "fight"]
needs = [["fc_r2"]]
opens = ["fc_r4"]
# also: twelve
reward = { coin = 0 }

[[quest]]
key = "fc_r4"
giver = "zdeslav"
place = "bell_tower"
kinds = ["carry"]
needs = [["fc_r3"]]
opens = ["gv_c1"]
reward = { coin = 0 }

[[quest]]
key = "fc_r5"
giver = "galdot"
place = "assembly_mound"
kinds = ["fight"]
needs = [["fc_r2"]]
opens = ["fc_n2"]
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b20]
name = "Veteran: the same ground"
do = "Stand at dusk on the mark where you stood in 1089"
said = "One peg for each man who stood there. A black rag means a hood since. Find yours."
said_done = "He named what you did, and you answered him. I heard it from here. It carried."

[quest.pm_b26]
name = "Sorceress: the door"
do = "Bring your teacher to the man she left at the door"
said = "I tripped him at that door. I want to say it to him, not to a priest. Take me north."
said_done = "He said he knew. All this time he knew. I am Vidomira. Write it down, watchman."

[quest.pm_b12]
name = "Elder: the fourth remedy"
do = "Write the fourth remedy back into the book"
said = "You want it written. I am the one to ask. Sit. Spell it as I say it."
said_done = "That is right. That is what would end me. Keep it dry."

[quest.fc_w1]
name = "The relief"
do = "Take a place in the Watch's weekly relief"
said = "They come back after a week and do not say what they heard. Will you go?"
said_done = "A week, and then you are relieved. Do not tell the next man what you heard."

[quest.fc_w2]
name = "A hundred breaths"
do = "Walk to the Assembly Mound and back by the bell"
said = "A hundred breaths, then the bell. If you hear two bells, one of them is not mine."
said_done = "You counted. Most follow the nearer one. We bury what we find of them."

[quest.fc_w3]
name = "Bread for the Templars"
do = "Decide what the lost column is told"
said = "They said you were heretics. I have seen your churches. They lied, and we did it."
said_done = "Which way is Jerusalem? No. Which way is anywhere?"

[quest.fc_d1]
name = "The Seal's church"
do = "Cross the Seal's church between the strokes"
said = "Five doors. Each is what one of them did. Go in by day."
said_done = "We set no seal to it. What was sealed was sealed without us."

[quest.fc_d2]
name = "The Ford's church"
do = "Follow the lantern through the Ford's church"
said = "Off his line there is no bottom. Do not ask me how a church has no bottom."
said_done = "We showed no stranger the ford. Who crosses, crosses against us."

[quest.fc_d3]
name = "The Pen's church"
do = "Read the one line in the people's letters aloud"
said = "You need somebody who reads our letters. Guard that one like the king."
said_done = "We do not know the tongue it was written in. It does not bind us."

[quest.fc_d4]
name = "The Purse's church"
do = "Overturn the counting table before the count is done"
said = "Do not pick any of it up. I should not have to say so. I have had to."
said_done = "We took no gold. Let the gold answer for whoever took it."

[quest.fc_d5]
name = "The Witness's church"
do = "Stand under the watcher's look and strike nothing"
said = "This one is the hardest for soldiers. Take your hand off the hilt before you go in."
said_done = "We were there. We killed him. We say so with our faces bare."

[quest.fc_n1]
name = "Called home"
do = "Call the captains of the Dead Host home by name"
said = "Tell him the boy has his hands. Tell him to lie down."
said_done = "He heard it? In my words? Then he is not on that field tonight. That is enough."

[quest.fc_n2]
name = "The margin"
do = "Read the Kept man's name to him"
said = "I do not want to stand again. Find my name. It is in a book of prayers, in a margin."
said_done = "Yes. That was it. I had not heard it in so long. Say it once more. Slowly."

[quest.fc_n3]
name = "The knuckles"
do = "Bring down what rises from the five mounds"
said = "It comes up out of the mounds. We shoot it. We do not talk about what it is made of."
said_done = "It does that by itself, when the skull falls. We do not talk about that either."

[quest.fc_n4]
name = "The holes"
do = "Fill the holes at the five mounds before dusk"
said = "We filled them for six years. Then we stopped. I cannot tell you the day we stopped."
said_done = "Filled, and marked. What does the line say? Good. That is all it should say."

[quest.fc_r1]
name = "The examination"
do = "Pass the examiner at the School's door"
said = "Twelve go in. You know what is said about how many come out. Choose your twelve."
said_done = "Passed, he said? He says that. It is not the same as being let out."

[quest.fc_r2]
name = "The lesson"
do = "Break the Voice's lesson before the Knot is unsaid"
said = "He spoke it to the foreign lords in their tongue. He is still speaking. Stop his mouth."
said_done = "All twelve came out. All twelve. Count again. I want to hear it twice."

[quest.fc_r3]
name = "The people's oath"
do = "Speak the people's oath at Tuga's stone, and put him down"
said = "I cannot go. A king's oath was the one he broke. It must be yours. Go and say it."
said_done = "Call us faithless. We kept faith with God, family and homeland. You did not."

[quest.fc_r4]
name = "Once"
do = "Carry water from the well in Pomer to Tuga's stone"
said = "It rang. I was nowhere near the rope. I oiled it for eight years for that one stroke."
said_done = "Washed. He will be back at it tomorrow night. But it is washed."

[quest.fc_r5]
name = "The master's chair"
do = "Take the book of names from the master's chair"
said = "He was a boy the others left. Twelve times. I have some fellow feeling. End him anyway."
said_done = "You have the book. Mine is in it. Find it. Do not show me the others."
```

## 9. Materials

None is new. The Bone Dragon's top core is `core/giantbone` (SLICE-QUEENS-VALE.md 9): a
finger joint.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A question | Keltuzar, who asks for each of the six elements | a tell that names an element, and a count: a blow of that element answers it; unanswered, that element is taken from all | he is a Kept with frost |
| Said back | Nemir's Unsaying | an ability taken from one comes back when another who has it uses it within a count, and that cuts him | what he takes is gone, and twelve are twelve ones |
| Hidden names | Nemir's second strand | a state of a room: no name is shown, and no ability lands on a friend | the strand is one more silence |
| A shade of your own | the twelfth, whom the School keeps (FC-R2) | an enemy body made from one character's own build, fought alone | the School keeps nobody |
| A blow taught first | the Thirteenth, twelve lessons | a flag on a row: the first cast of each ability is slow, harmless and shows its answer | he is twelve shadows and a chair |
| An oath under the guard | the oath of twelve at Tuga's stone (FC-R3); the Veteran on his peg (PM-B20) | a held reading that the guard does not break, and a blow taken does | the oath is said in peace, or not at all |
| Twelve at once | the last blow on the Traitor King | an ending that wants blows from a set number of characters within one breath, on a sound | he is worn down like anything else |
| Heard by all | the bell in Pomer, once (FC-R4) | a sound and a line sent to every character in the land | the kingdom does not know |
| Fog | the field, always (FC-W2); the King's Road | a volume where nothing is seen beyond reach and friends' marks are gone: a bell is the only bearing, and one bell lies | a grey field |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| A reading | SLICE-QUEENS-VALE.md 10 | the line in the people's letters (FC-D3); a captain's name and his widow's words (FC-N1); Galdot's name (FC-N2); the fourth remedy written back (PM-B12) |
| A choice kept | SLICE-QUEENS-VALE.md 10 | what the lost column is told (FC-W3); Galdot read to, or kept talking (FC-N2) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the five proofs: the seal, the sceptre, the charter, the banner, the crown's cross; the Widows' Book; the book of names; water from the well (FC-R4) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the Host; the School's door; the Bone Dragon; each church to its proof |
| `rises` | SLICE-QUEENS-VALE.md 10 | a captain cut down, before dawn; Keltuzar, until his page is read |
| `call` | SLICE-QUEENS-VALE.md 10 | the Traitor King's Call; the Host's waves |
| Lamps | SLICE-QUEENS-VALE.md 10 | the twelve lamps of the master's chair |
| One ability taken | SLICE-QUEENS-VALE.md 10 | Keltuzar's Question unanswered; Nemir's Unsaying |
| A hand on a staggered body | SLICE-QUARRY-HILLS.md 10 | the page in Keltuzar's sleeve; a captain held still for the reader |
| Blows that do not count | SLICE-QUARRY-HILLS.md 10 | the Traitor King until twelve have spoken; the living fog but for its heart; the wings but for their joints |
| A count to hold through | SLICE-QUARRY-HILLS.md 10 | a hundred breaths under the watcher (FC-D5); the reader in the Pen's church (FC-D3); one night on the wall (FC-W1) |
| A trap | SLICE-QUARRY-HILLS.md 10 | the falling seal (FC-D1) |
| A fixed round of blows | SLICE-MIRINE.md 10 | the seal's pattern of rings |
| One that is followed | SLICE-PERUNS-BROW.md 10 | the shade with the lantern (FC-D2); Vidomira, who follows the nearer bell (PM-B26) |
| Ground that does something | SLICE-QUARRY-HILLS.md 10 | the Ford's church off the line; the script that writes on who stands still; the hot heaps |
| A thing that ends a watch | SLICE-SALTMARSH.md 10 | the counting table overturned (FC-D4) |
| A blow turned back | SLICE-UNSWORN-SHORE.md 10 | the Witness's church; the Foreign Sword |
| A hand that may not strike | SLICE-PERUNS-BROW.md 10 | the Witness's church (FC-D5) |
| A room that turns | SLICE-QUARRY-HILLS.md 10 | Nemir's first strand: the ground gone |
| A gift that is a debt | SLICE-PONOR.md 10 | the Traitor King's Bargain |
| Two bodies that part | SLICE-QUARRY-HILLS.md 10 | the guard riders |
| One that scatters | SLICE-SALTMARSH.md 10 | the living fog, blown thin |
| An engine worked by hand | SLICE-UNSWORN-SHORE.md 10 | the Watch's two great crossbows (FC-N3) |
| Staggered together | SLICE-PONOR.md 10 | the two wings, broken within a count |
| A table that is the fight's | SLICE-UNSWORN-SHORE.md 10 | the Dead Host |
| A count the server keeps | SLICE-MIRINE.md 10 | the holes filled, each a night longer (FC-N4); a captain home for a week |
| Weather | SLICE-PERUNS-BROW.md 10 | the fog, which does not lift |
| Men who stand with you | SLICE-SALTMARSH.md 10 | the relief on the wall; the Watch at the bell |
| A line said before a blow | SLICE-QUARRY-HILLS.md 10 | the curse, which says what you did (PM-B20) |

An oath under the guard is this land's rule, and the book's: guard and word together is the
first lesson of the Yard and the last fight of act III. Three fights here are for twelve
sworn characters and no squads, which the quest table has to be able to say.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A rider that comes off | `guard_rider` | the body's own mannequin |
| A shapeless body | `living_fog` | the body's own mannequin |
| A hand of bone with a skull | `bone_dragon`, `bone_wing` | the body's own mannequin |
| A body made of shadows | `thirteenth`, `shadow_fire`, `shadow_water`, `shadow_grass`, `shadow_electric`, `shadow_ground`, `shadow_air` | the body's own mannequin |
| 4 looks on built rigs | `host_captain`, `keltuzar`, `nemir`, `traitor_king` | the built bodies named in the rows |
| 9 faces | the people | the six townspeople that are built |
| Props | a hand-bell, pegs with black cloth, the Widows' Book, a prayer book with a name in its margin, two great crossbows, twelve lamps, a book of names, a lectern with a knot-stone, a seal the size of a millstone, a counting table | none |
| The map | a field in fog with a road across it, a mound, a stone, five roofless churches on five low mounds, a watch-post with a wall, a school that is there only by night | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

The checks are SLICE-QUEENS-VALE.md 12's, by the same code, and three more.

- **Words.** 250 strings, each under its key, against `assets/words/lint.toml` as it stands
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

The King's Road north is the closed way: it opens on the calendar, and what is on it is
Gvozd's, on SLICE-GVOZD.md.
