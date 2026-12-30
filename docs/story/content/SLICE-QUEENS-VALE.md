# The Queen's Vale slice (story content 7, v0)

> **2026-12-30.** This sheet was written for "Queen's Vale": a valley in the south with its
> monastery on a river island and Dobrovit as its abbot. By Josip's word of that day the
> starting valley is the land as built, Monastery Valley in the north-east; the head of its
> monastery is Sveti Ćiril and Dobrovit is his prior (`docs/STORY.md` 2 and 7,
> `docs/story/LAND.md` 3). The sheet is kept as it was written and is not built in the
> round that moves the start. Whoever builds from it places its posts on the built land
> first, and does not type its rows `place.queens_vale` and `place.vale_monastery`: the
> words table's `place.monastery_valley` stands.

The smallest set of INDEX.md 4 as a build sheet: every row a builder would add to make one
land playable, in the engine's own formats. Creature rows as `assets/content/creatures.toml`
has them, ability rows as `abilities.toml`, words as `assets/words/en.toml`, and the posts as
a map places them. BESTIARY.md, BOSSES.md, PEOPLE.md and QUESTS.md say what each thing is;
this file says what to type.

Status (2026-12-25): v0, the content lead's, second round. **Proposals only.** Nothing under
`assets/` or `crates/` was changed, and none of this is built. The rows were checked against
the loader's rules and the words lint as section 12 says, by a port of those rules and not by
the tools themselves.

## 1. What is on the sheet

| | Count | Loads today | Waits for |
|---|---|---|---|
| Places | 10 words rows | all | a map of the Vale (section 3) |
| Creatures | 3 existing, 9 new rows | all 9 | three new rigs, nine new looks (section 11) |
| Bosses | 2, as 3 rows | all 3 | the rules of section 10 |
| New abilities | 9, in 10 rows | 9 rows | `raise_dead` waits for a verb; `rise_again` is a field of the body, not a row |
| People | 18 rows, 18 words rows | all | somebody to talk to: the quest table |
| Quests | 18 | none | the quest table, which is new (section 8) |
| Material | 1 | no | a row in `items.toml` (section 9) |
| Posts | 56 bodies at 17 posts | all | the map |

**Loads today** means the row breaks no rule of the loader as it stands: every field is one
the table has, every ability is in its slot, every element is on the body that uses it.
Where a row wants something the table cannot say yet, that thing is a comment in the row and
a line in section 10, so the row still loads without it.

Three things on this sheet are not in INDEX.md 4 as it was written. Drawing the graph and
writing the rows found them, and section 13 lists them: two more quests and three more
people in Pomer, a ninth new ability, and a second row for the Seal.

The vampire of QV-T7 and his `blood_drink` are in 4.4 and are not counted above.

Everything else the Vale holds is on SLICE-QUEENS-VALE-REST.md, written in the third round:
ten more quests, the dragon's fight, the hail, and the posts this sheet leaves empty. Its
section 8.4 has the rows of this sheet's quests as they are in the whole game.

## 2. The walk

What a character does in the slice, start to end. Every step is a quest of section 8.

1. **Pomer.** The Warden is down, which is built. The shield-bearer sends you for the
   royal shield (PM-C3). The cupbearer tells what he saw, and the chamberlain gives one
   name: the miller of the Vale (PM-C4). The Writer teaches the people's letters (PM-L1).
   The notary teaches the Latin ones (PM-C7).
2. **The stone.** The abbot ploughs round a boundary mark (QV-S1). Its feast was a
   family's, and one child is left, who does not speak (QV-S2). Bread and wine for the
   feast, and a boar (QV-S3).
3. **The Hand.** A marked sack goes to the Black Mill and comes back under a seal no
   miller owns (QV-H1). Nine graves, each cut on a new moon (QV-H2). By night into the
   mill for the ninth brother: sentinels, the loft, and Sadron under the bed-stone, who is
   ended by his name read from the hopper (QV-H3). Then the miller, and under him the wolf
   in the Jaw (QV-H4). The child asks if he is gone for good.
4. **The cup.** The first cup of the feast goes up the hawthorn hill to the dragon, who
   is paid and not fought (QV-S4).
5. **The feast.** The child says the words. Hirelings come to pull the stone up, three
   times. The stone speaks (QV-S5). That is one stone, and the Saltmarsh and Mirine open.
6. **Beside it.** A robber chief who wants his debt read (QV-T1). Wolves that are not on
   the Shepherd's list (QV-T3). A boy's hole in the long hill, a man of mud, and lice the
   size of dogs (QV-F1, QV-F3). The one who knocks (QV-T7), if the vampire is built.

## 3. Places

Seven places of the Vale, the land itself, the Jaw as a room players will hear named, and one
place in Pomer that is not built: the king's hall, where four of the slice's people stand.
The Writer is at the Bell Tower and the judge in the Square, which have rows already.

The words table has a row `place.monastery_valley` (Monastery Valley: a high valley beyond
the West Pass). If that valley is where the Vale is to be, its row is the one to rename, and
`queens_vale` below is its new text. That is the director's to say (INDEX.md 7).

```toml
[place.queens_vale]
name = "Queen's Vale"
the = "the Queen's Vale"
line = "Mills, vines and a monastery on a river island. One old stone in a vineyard."

[place.vale_monastery]
name = "Monastery"
the = "the monastery"
line = "A church without a roof on a river island. The abbot has eight brethren."

[place.mlini]
name = "Mlini"
the = "Mlini"
line = "The mill village. Its corn goes to the Black Mill. Its people do not."

[place.bugas_stone]
name = "Buga's Stone"
the = "Buga's stone"
line = "A boundary mark in a vineyard. The knot is whole. The name beside it is not."

[place.burners_clearing]
name = "Burners' Clearing"
the = "the clearing"
line = "Charcoal pits in the middle of the Robbers' Wood. Ratimir's men sleep here."

[place.black_mill]
name = "Black Mill"
the = "the Black Mill"
line = "It grinds the Vale's corn cheaply. Corn is left at the bridge. Nobody goes in."

[place.the_jaw]
name = "The Jaw"
the = "the Jaw"
line = "A low cave of bone under the mill. The race runs out between the teeth."

[place.the_sleeper]
name = "The Sleeper"
the = "the Sleeper"
line = "A long hill by the mill. The children are told not to dig there."

[place.hawthorn_hill]
name = "Hawthorn Hill"
the = "the hawthorn hill"
line = "Thorn trees over great ribs. The first cup of the feast is carried up here."

[place.kings_hall]
name = "King's Hall"
the = "the king's hall"
line = "Where the king sits when he is in Pomer. A scrubbed shield may hang here."
```

The Black Mill is three rooms on one map: the grinding room, the cellar under the bed-stone,
and the Jaw below, reached by the trap. The loft is above the grinding room. The Sleeper and
the hawthorn hill are one hill seen from two sides: the head is by the mill, the ribs are
under the thorns.

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| Mlini's near fold | `fold` | `wolf` × 4 | any | QV-T3 |
| the far fold | `fold#2` | `wolf` × 4 | any | QV-T3; comes to the howl once `call` exists |
| the gap in the cellarer's wall | `vines` | `boar` × 1 | any | QV-S3 |
| the forest road | `wood_road` | `robber` × 4, `robber_bowman` × 2 | any | QV-T1 |
| the charcoal-burners' clearing | `clearing` | `robber_chief` × 1, `robber` × 2 | any | QV-T1 |
| the churchyard of Mlini | `graves` | `restless` × 3 | night | the Vale road by night; QV-T7 |
| the boy's hole, the Sleeper | `hole` | `mud_man` × 1 | dusk | QV-F1 |
| the same hole | `hole#2` | `bone_louse` × 5 | dusk | QV-F3 |
| a boundary stone on the mill road | `marks` | `cutthroat` × 3, `lookout` × 1 | night | the road to the mill |
| Buga's stone, on the feast | `feast` | `cutthroat` × 3, `lookout` × 1 | the feast | QV-S5, in place of the hail |
| the same, the second coming | `feast#2` | `cutthroat` × 3, `sentinel` × 1 | the feast | QV-S5 |
| the same, the third | `feast#3` | `cutthroat` × 3, `sentinel` × 2 | the feast | QV-S5 |
| the mill's bridge and sluice | `sluice` | `sentinel` × 2 | any | QV-H3 |
| the mill's loft | `loft` | `venomer` × 2, `cutthroat` × 3 | any | QV-H3 |
| the cellar, under the bed-stone | `sadron` | `kept` × 1, `restless` × 2 | any | QV-H3 |
| the grinding room | `mill` | `hand_seal_miller` × 1 | night | QV-H4 |
| the Jaw | `jaw` | `hand_seal` × 1 | night | QV-H4 |

By kind: `cutthroat` 15, `wolf` 8, `robber` 6, `restless` 5, `bone_louse` 5, `sentinel` 5,
`robber_bowman` 2, `lookout` 2, `venomer` 2, `boar` 1, `robber_chief` 1, `mud_man` 1, `kept`
1, `hand_seal_miller` 1, `hand_seal` 1. The three built kinds are `cutthroat`, `sentinel` and
`venomer`: they need no new row, only posts.

**When** is not something a post can say yet. Section 10 has the smallest form of it.

### 4.2 The rows

Nine new kinds and the bosses' three. Health is by rank (BESTIARY.md): I 40 to 70, II 100 to
160, IV 300 to 600. Attributes are free for a creature (COMPANIONS.md 8.1), and these follow
the built ones: quick and thin for the infiltrators, heavy for what holds ground.

The table wants two weapon blows on every body. Where BESTIARY.md names one, the row adds
the nearest second: the wolf rakes as well as bites, the boar bites as well as gores, a
man with a bow has a boot or a knife.

```toml
# ---------- Queen's Vale: the road and the Wood ----------

[[creature]]
key = "lookout"
name = "Lookout"
model = "cutthroat"            # until he has a look of his own: section 11
frame = "infiltrator"
aspects = ["air"]
attributes = { str = 8, agi = 16, con = 6, int = 8, spr = 8 }
health = 40
might = 1.0
primary = "bow"
secondary = "dagger"
actives = ["slip", "horn_call"]
sight = 900
leash = 300
respawn_s = 600

[[creature]]
key = "robber"
name = "Robber"
model = "cutthroat"
frame = "striker"
aspects = ["ground"]
attributes = { str = 12, agi = 10, con = 10, int = 6, spr = 6 }
health = 60
might = 1.0
primary = "mace"
secondary = "kick"
sight = 420
leash = 600
respawn_s = 600
# yields = { at = 0.3, or_when_down = "robber_chief" }      # a new field: section 10

[[creature]]
key = "robber_bowman"
name = "Robber Bowman"
model = "cutthroat"
frame = "infiltrator"
aspects = ["air"]
attributes = { str = 8, agi = 15, con = 7, int = 6, spr = 6 }
health = 45
might = 1.0
primary = "bow"
secondary = "kick"
actives = ["slip"]
sight = 700
leash = 300
respawn_s = 600

[[creature]]
key = "robber_chief"
name = "Ratimir"
model = "yard_master"
frame = "striker"
aspects = ["ground"]
attributes = { str = 16, agi = 12, con = 16, int = 8, spr = 10 }
health = 400
might = 1.3
primary = "axe"
secondary = "sword"
actives = ["whirlwind", "kick"]
sight = 600
leash = 800
respawn_s = 600

# ---------- the folds and the vines ----------

[[creature]]
key = "wolf"
name = "Wolf"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 10, agi = 16, con = 8, int = 4, spr = 6 }
health = 55
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["leap", "howl"]
sight = 700
leash = 900
respawn_s = 600

[[creature]]
key = "boar"
name = "Boar"
frame = "striker"              # no model: the four-legged rig
aspects = ["ground"]
attributes = { str = 16, agi = 10, con = 16, int = 2, spr = 4 }
health = 150
might = 1.0
primary = "claw"
secondary = "bite"
actives = ["charge"]
sight = 400
leash = 800
respawn_s = 600

# ---------- the graves and the long hill ----------

[[creature]]
key = "restless"
name = "Restless"
model = "smith"
holds = ""
frame = "striker"
aspects = ["ground"]
attributes = { str = 14, agi = 8, con = 16, int = 4, spr = 4 }
health = 140
might = 1.0
primary = "fists"
secondary = "kick"
actives = ["overhead"]
sight = 300
leash = 900
respawn_s = 600
# rises = { after_s = 8, unless = ["burn"] }                 # a new field: section 10

[[creature]]
key = "mud_man"
name = "Mud-man"
model = "smith"
holds = ""
frame = "striker"
aspects = ["ground", "water"]
attributes = { str = 15, agi = 6, con = 18, int = 4, spr = 4 }
health = 140
might = 1.0
primary = "fists"
secondary = "kick"
actives = ["grasp"]
sight = 500
leash = 900
respawn_s = 600
# rises = { after_s = 6, unless = ["burn", "chill"] }        # dry or frozen when it breaks

[[creature]]
key = "bone_louse"
name = "Bone Louse"
scale = 0.6
frame = "infiltrator"          # no model: many legs, a new rig
aspects = ["ground"]
attributes = { str = 8, agi = 14, con = 8, int = 2, spr = 2 }
health = 45
might = 1.0
primary = "bite"
secondary = "claw"
sight = 360
leash = 500
respawn_s = 600

# ---------- the Black Mill ----------

# The Seal is one man in two shapes, and the table has one shape to a row: two rows, two
# rooms, two fights. The miller falls and the trap opens (section 10); the wolf is the one
# that drops. 1,500 and 1,500 are his 3,000.
[[creature]]
key = "hand_seal_miller"
name = "The Miller"
model = "smith"
scale = 1.1
frame = "striker"
aspects = ["grass"]
attributes = { str = 18, agi = 10, con = 18, int = 10, spr = 12 }
health = 1500
might = 2.2
stagger_threshold = 400
primary = "hammer"
secondary = "hammer_sweep"
actives = ["murk"]
sight = 700
leash = 900
boss = true
respawn_s = 3600

[[creature]]
key = "hand_seal"
name = "The Seal"
scale = 1.4
frame = "striker"              # no model: the four-legged rig, with one golden forepaw
aspects = ["grass"]
attributes = { str = 18, agi = 16, con = 16, int = 6, spr = 12 }
health = 1500
might = 2.2
stagger_threshold = 400
primary = "bite"
secondary = "claw"
actives = ["leap", "howl"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
[creature.loot]
components = 4
standard = ["core/iron", "frame/oak", "catalyst/umbra", "gem/quartz"]
top = ["core/dragonbone", "frame/ironwood", "catalyst/umbra", "gem/garnet"]   # core/giantbone once section 9 is in
coin = 3

[[creature]]
key = "kept"
name = "Sadron"
model = "venomer"
scale = 1.1
frame = "caster"
aspects = ["water"]
attributes = { str = 8, agi = 10, con = 14, int = 20, spr = 18 }
health = 3000
might = 2.2
stagger_threshold = 400
primary = "ice_shard"
secondary = "staff"
actives = ["frost_nova", "unsaying"]      # and "raise_dead" once its verb exists
sight = 800
leash = 900
boss = true
respawn_s = 3600
# rises = { after_s = 10, unless_read = "sadron_page" }     # stands again until his name is read
[creature.loot]
components = 3
standard = ["core/bronze", "frame/yew", "catalyst/rime"]
top = ["core/steel", "frame/yew", "catalyst/rime"]
coin = 3
```

### 4.3 Their words

The lines and tips are BESTIARY.md's, unchanged. The Miller's are new, since his row is.

```toml
[creature.lookout]
name = "Lookout"
a = "a lookout"
line = "Watches the road from a height. Blows a horn when he sees you."
tip = "Look up first. Stop the horn and the men below get no help."

[creature.robber]
name = "Robber"
a = "a robber"
line = "A hungry man with a club in the Robbers' Wood. Last year he had a plough."
tip = "He wants your purse, not your life. Stand together and he thinks again."

[creature.robber_bowman]
name = "Robber Bowman"
a = "a robber bowman"
line = "Shoots from a tree above the forest road, then climbs higher."
tip = "Get under his tree. He cannot shoot straight down."

[creature.robber_chief]
name = "Ratimir"
a = "Ratimir"
line = "Ratimir, who leads the men of the Wood. He was a free man with a field."
tip = "He fights with both hands and no shield. Parry the first, strike before the second."

[creature.wolf]
name = "Wolf"
a = "a wolf"
line = "A hungry wolf in a hard winter. It is not alone."
tip = "They circle and one comes from behind. Keep a fire or a wall at your back."

[creature.boar]
name = "Boar"
a = "a boar"
line = "A wild boar in the vines. It comes straight and does not stop."
tip = "Step aside at the last moment, or set a spear and let it come."

[creature.restless]
name = "Restless"
a = "one of the restless"
line = "A dead neighbour walking home. It hits whoever stands in its way."
tip = "Burn it as it falls or it stands again. Fire is the whole answer."

[creature.mud_man]
name = "Mud-man"
a = "a mud-man"
line = "Red mud in the shape of a man who drowned in it. It is climbing."
tip = "Wet, it closes over every wound. Dry it with fire or freeze it, then break it."

[creature.bone_louse]
name = "Bone Louse"
a = "a bone louse"
line = "A louse the size of a dog. It lived on a Giant and has not noticed the change."
tip = "It bites and holds. Knock them off each other. Fire makes them let go."

[creature.hand_seal_miller]
name = "The Miller"
a = "the miller"
line = "Stanimir, grinding by lamplight. A floury, helpful man with one golden hand."
tip = "When he lifts a sack, get out of the cloud. Fire in the flour bursts it, on him too."

[creature.hand_seal]
name = "The Seal"
a = "the Seal"
line = "Stanimir the miller. He pressed the kingdom's seal on the bargain."
tip = "By night he is a wolf and thorn holds him. By day he is a miller. Come by night."

[creature.kept]
name = "Sadron"
a = "Sadron"
line = "The pupil the Black School kept as its fee. He has no shadow."
tip = "He stands again until his own name is read aloud to him. Find the page."
```

### 4.4 The thirteenth, if the one who knocks is built

QV-T7 is among the eighteen quests, and INDEX.md 4 says it can wait: it wants one more kind
and one more ability. They are here and are counted nowhere above. He stands at one door of
Mlini by night, in an encounter of his own, `knock`. His grave is a spot on the map with no
grass on it, and staking it is a deed (section 10): until then he is whole again at it.

```toml
[[creature]]
key = "vampire"
name = "Vampire"
model = "smith"
holds = ""
frame = "infiltrator"
aspects = ["air", "water"]
attributes = { str = 14, agi = 16, con = 12, int = 10, spr = 10 }
health = 380
might = 1.3
primary = "claw"
secondary = "kick"
actives = ["blood_drink", "vanish"]
sight = 600
leash = 700
respawn_s = 600
# rises = { after_s = 10, unless_done = "grave_staked" }     # whole again at his grave
```

```toml
# A seize that feeds the drinker: the hold of `grasp`, and each squeeze mends the holder.
[[ability]]
key = "blood_drink"
name = "Blood Drink"
slot = "active"
creature = true
cooldown_ms = 16000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 60, arc = 50, half_height = 40, windup_ms = 350, active_ms = 80, recovery_ms = 100, damage = { amount = 3, type = "pierce", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30 }
[[ability.step]]
at_ms = 350
apply_status = { status = "root", duration_ms = 1200, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" }
[[ability.step]]
at_ms = 350
apply_status = { status = "regen", duration_ms = 1000, magnitude = 6, max_stacks = 1, stacking = "refresh", target = "actor" }
[[ability.step]]
at_ms = 1000
melee_arc = { reach = 60, arc = 50, half_height = 40, windup_ms = 100, active_ms = 60, recovery_ms = 100, damage = { amount = 3, type = "pierce", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 0 }
[[ability.step]]
at_ms = 1100
apply_status = { status = "root", duration_ms = 1200, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" }
[[ability.step]]
at_ms = 1100
apply_status = { status = "regen", duration_ms = 1000, magnitude = 6, max_stacks = 1, stacking = "refresh", target = "actor" }
[[ability.step]]
at_ms = 2000
melee_arc = { reach = 60, arc = 50, half_height = 40, windup_ms = 100, active_ms = 60, recovery_ms = 300, damage = { amount = 3, type = "pierce", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 0 }
[[ability.step]]
at_ms = 2100
apply_status = { status = "regen", duration_ms = 1000, magnitude = 6, max_stacks = 1, stacking = "refresh", target = "actor" }
```

```toml
[creature.vampire]
name = "Vampire"
a = "a vampire"
line = "Knocks at night and drinks from who answers. Blades open him and he closes."
tip = "Find his grave first and stake it with hawthorn. Then he stays down."
```

```toml
[ability.blood_drink]
name = "Blood Drink"
line = "It holds one of you and drinks. What you lose, it gains. Stagger it."
```

## 5. The two bosses

### 5.1 The Seal

BOSSES.md has the fight. Here is each blow of it as something to build.

| Blow | Shape | Built as | Waits for |
|---|---|---|---|
| Flour | the miller | `murk`, new: a cloud he throws and stands in | fire that bursts it (section 10) |
| The Stone | the miller | `hammer_sweep`, built: a wide swing of the mill-pick | the runner stone itself, which is the room's |
| Leap | the wolf | `leap`, built, then `bite` | teeth to stand behind: the room's |
| Howl | the wolf | `howl`, new | the lamps (section 10); alone, a mind never howls (section 6) |
| The Trough | the wolf | nothing yet | a rule: at a third he runs for it, and drinks unless held |
| Thorn | yours | `entangle` and every thorn blow, built | a rule: Rooted, he does not mend |

Two rows, `hand_seal_miller` and `hand_seal`, in two encounters, `mill` and `jaw`. The trap
between them opens when the first is cleared. Only the wolf drops, so the pieces fall once.
His table is BOSSES.md's: four pieces, coin 3. The top core is Giant Bone, a tooth of the
Sleeper, and until section 9's row is in the table the row says dragonbone.

### 5.2 Sadron

| Blow | Built as | Waits for |
|---|---|---|
| Raise | two `restless` posted with him from the start | `raise_dead`, which needs a verb (section 6) |
| Frost | `frost_nova`, built | nothing |
| Unsaying | `unsaying`, new: today it lands as Silenced | a status that takes one ability and leaves the rest |
| He sits down and stands again | nothing yet | `rises`, and the reading that ends it (section 10) |

One row, `kept`, in the encounter `sadron`. Until `rises` exists he is a fight that ends when
his health does, and the page in the hopper is only a thing to read. That is the part of
the slice most worth building early, because every Kept after him is beaten the same way.

## 6. New abilities

Nine. Seven are rows that load today, and `claw` is three rows because it is a chain. One
waits for a verb. One is not an ability at all.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `bite` | yes | nothing |
| `claw`, `claw_2`, `claw_3` | yes | nothing |
| `grasp` | yes | nothing: the hold is made of what there is |
| `murk` | yes | not seeing out of the cloud, which is the client's |
| `unsaying` | yes | it silences every spell, where the fight wants one ability taken |
| `howl` | yes | the call: today the pack is only Quickened |
| `horn_call` | yes | the call: today the pack under him is Quickened and in Fury |
| `raise_dead` | no | the whole of it |
| `rise_again` | not a row | it is a property of the body: `rises`, section 10 |

New rows go at the end of `abilities.toml`, since stored builds name abilities by their
place in it (`assets/content/README.md`). All are `creature = true`: no player build can
slot them.

**How a mind uses them.** A creature's mind reads an ability by its first verb (gm-ai,
`KitPlan`). `bite`, `claw` and `grasp` are swings. `unsaying` and `murk` are aimed areas,
and a mind sends an aimed area at the farthest body it sees, which is right for both.
`howl` and `horn_call` are harmless bursts, and a mind fires one only with a packmate
inside it. So a wolf howls in a pack, and the Seal alone in the Jaw never does. Either two
wolves of his are posted in the Jaw with him, or the mind's rule is widened for a boss.
The first is cheaper, and BOSSES.md does not forbid it.

```toml
# The beasts' quick blow: the dagger's numbers and no chain. Nothing is held.
[[ability]]
key = "bite"
name = "Bite"
slot = "primary"
creature = true
cooldown_ms = 400
move_scale = 0.8
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 56, arc = 70, half_height = 40, windup_ms = 100, active_ms = 40, recovery_ms = 200, damage = { amount = 4, type = "pierce", knockback = 60, stagger = 10 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30 }

# A raking blow: the axe's numbers. A chain of three as the sword's is (MODES.md 4.3); the
# third leaves a wound that bleeds.
[[ability]]
key = "claw"
name = "Claw"
slot = "primary"
creature = true
cooldown_ms = 800
move_scale = 0.55
interrupt = "on_stagger"
chain = { next = "claw_2", window_ms = 400 }
[[ability.step]]
at_ms = 0
melee_arc = { reach = 70, arc = 80, half_height = 40, windup_ms = 200, active_ms = 60, recovery_ms = 350, damage = { amount = 7, type = "slash", knockback = 240, stagger = 30 }, max_targets = 2, cleave_falloff = 0.7, parryable = true, hit_stop_ms = 30 }

[[ability]]
key = "claw_2"
name = "Claw II"
slot = "extra"
creature = true
cooldown_ms = 800
move_scale = 0.55
interrupt = "on_stagger"
chain = { next = "claw_3", window_ms = 400 }
[[ability.step]]
at_ms = 0
melee_arc = { reach = 70, arc = 80, half_height = 40, windup_ms = 180, active_ms = 60, recovery_ms = 350, damage = { amount = 7, type = "slash", knockback = 120, stagger = 30 }, max_targets = 2, cleave_falloff = 0.7, parryable = true, hit_stop_ms = 30 }

[[ability]]
key = "claw_3"
name = "Claw III"
slot = "extra"
creature = true
cooldown_ms = 1000
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 72, arc = 80, half_height = 40, windup_ms = 240, active_ms = 60, recovery_ms = 420, damage = { amount = 8, type = "slash", knockback = 240, stagger = 40 }, max_targets = 2, cleave_falloff = 0.7, parryable = true, hit_stop_ms = 40 }
[[ability.step]]
at_ms = 240
apply_status = { status = "bleed", duration_ms = 8000, magnitude = 1, max_stacks = 3, stacking = "independent", target = "hit" }

# The pack's call. Today's verbs: a long wind-up that a stagger stops, then every packmate
# in hearing is Quickened. A mind fires it with a packmate near and its target in sight
# (gm-ai: a harmless burst). The call proper is the verb of section 10: `call`.
[[ability]]
key = "howl"
name = "Howl"
slot = "active"
creature = true
cooldown_ms = 20000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1200
[ability.step.area_effect]
shape = { cylinder = { radius = 480, height = 128 } }
origin = "self_feet"
effects = [ { status = "haste", duration_ms = 8000, magnitude = 0.25, max_stacks = 1, stacking = "refresh", target = "allies" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false

# The lookout's horn: a longer note, heard farther. Today the pack under him comes
# Quickened and in Fury; with `call` the next post's pack comes too.
[[ability]]
key = "horn_call"
name = "Horn Call"
slot = "active"
creature = true
cooldown_ms = 30000                 # prop: a horn, which is new (section 11)
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 2000
[ability.step.area_effect]
shape = { cylinder = { radius = 512, height = 192 } }
origin = "self_feet"
effects = [
  { status = "haste", duration_ms = 10000, magnitude = 0.25, max_stacks = 1, stacking = "refresh", target = "allies" },
  { status = "fury", duration_ms = 10000, magnitude = 0.2, max_stacks = 1, stacking = "refresh", target = "allies" },
]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# A seize and three squeezes. Each renews a short Root, so the hold lasts only while the
# script runs: stagger the holder and the script stops, and the Root runs out by itself.
# The seizing arc can be parried. No new verb.
[[ability]]
key = "grasp"
name = "Grasp"
slot = "active"
creature = true
cooldown_ms = 12000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 64, arc = 50, half_height = 40, windup_ms = 400, active_ms = 80, recovery_ms = 100, damage = { amount = 2, type = "blunt", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30 }
[[ability.step]]
at_ms = 400
apply_status = { status = "root", duration_ms = 1200, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" }
[[ability.step]]
at_ms = 1000
melee_arc = { reach = 64, arc = 50, half_height = 40, windup_ms = 100, active_ms = 60, recovery_ms = 100, damage = { amount = 3, type = "blunt", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 0 }
[[ability.step]]
at_ms = 1100
apply_status = { status = "root", duration_ms = 1200, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" }
[[ability.step]]
at_ms = 2000
melee_arc = { reach = 64, arc = 50, half_height = 40, windup_ms = 100, active_ms = 60, recovery_ms = 100, damage = { amount = 3, type = "blunt", knockback = 0, stagger = 0 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 0 }
[[ability.step]]
at_ms = 2100
apply_status = { status = "root", duration_ms = 1200, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "hit" }
[[ability.step]]
at_ms = 3000
melee_arc = { reach = 64, arc = 50, half_height = 40, windup_ms = 100, active_ms = 60, recovery_ms = 300, damage = { amount = 3, type = "blunt", knockback = 120, stagger = 20 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 0 }

# A held chant at one target. Today: the chant is the wind-up, and what lands is Silence.
# A mind sends an aimed area at the farthest body it sees, which is the mender. The
# narrower thing, one learned ability taken and not all of them, is a status to be made.
[[ability]]
key = "unsaying"
name = "Unsaying"
slot = "active"
creature = true
cooldown_ms = 25000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1800
[ability.step.area_effect]
shape = { cylinder = { radius = 48, height = 96 } }
origin = { aim = 700 }
effects = [ { status = "silence", duration_ms = 10000, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 1
requires_los = true
exclude_actor = true

# The miller's flour, and later ink and mud. Today: a cloud that lingers, and whoever
# stands in it is Slowed and Weakened, the thrower too. Not seeing out of it is the
# client's to make.
[[ability]]
key = "murk"
name = "Murk"
slot = "active"
creature = true
cooldown_ms = 14000
move_scale = 0.5
interrupt = "on_stagger"
[[ability.step]]
at_ms = 600
[ability.step.area_effect]
shape = { cylinder = { radius = 140, height = 96 } }
origin = { aim = 400 }
duration_ms = 8000
interval_ms = 1000
effects = [
  { status = "slow", duration_ms = 1500, magnitude = 0.4, max_stacks = 1, stacking = "refresh", target = "area" },
  { status = "weaken", duration_ms = 1500, magnitude = 0.25, max_stacks = 1, stacking = "refresh", target = "area" },
]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false
```

The one that does not load. The verb is section 10's, and the numbers are a first guess.

```toml
[[ability]]
key = "raise_dead"
name = "Raise Dead"
slot = "active"
creature = true
cooldown_ms = 30000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 2500
raise = { radius = 320, max = 3 }      # a new verb: section 10
```

### 6.1 Their words

Names fit the table's 16, and none is a name the table has. `raise_dead` has words here so
that they are ready; they go in with its row, not before, or the lint calls them orphans.

```toml
[ability.bite]
name = "Bite"
line = "A quick bite at one of you. It comes again fast."

[ability.claw]
name = "Claw"
line = "A raking blow. The third in a row leaves a wound that bleeds."

[ability.claw_2]
name = "Second Rake"
line = "The second blow of the claws."

[ability.claw_3]
name = "Third Rake"
line = "The third blow of the claws. Its wound keeps bleeding."

[ability.howl]
name = "Howl"
line = "Head back, a long call, and the pack comes faster. Stagger it to stop it."

[ability.horn_call]
name = "Horn Call"
line = "A long note on a horn. Whoever hears it comes. Reach the horn first."

[ability.grasp]
name = "Grasp"
line = "It seizes one of you and holds on. Stagger it and it lets go."

[ability.unsaying]
name = "Unsaying"
line = "A chant at one of you. If it ends, you cannot cast for a while. Break it."

[ability.murk]
name = "Murk"
line = "A cloud you cannot see through. It slows whoever stands in it."

[ability.raise_dead]
name = "Raise Dead"
line = "A reading that stands the fallen up again. Break the reading."
```

## 7. People

Fifteen of INDEX.md 4 and the three the graph adds (section 13). Each is a creature row
with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks to it. `role` is the
person's key in the words table. A role does nothing yet but for the smith's: what a
person says and asks is the quest table's to give (section 8).

The models are stand-ins from the townspeople that are built. Tiha and Mislav are children
and are drawn smaller. Trnovita is a dragon and has no model to stand in.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Abbot Dobrovit | `abbot` | Monastery | Dobrovit |
| Brother Stjepan | `cellarer` | Monastery | Stjepan |
| Brother Duje | `duje` | Black Mill | Duje |
| Ljudevit | `reeve` | Mlini | Ljudevit |
| Dobrila | `dobrila` | Mlini | Dobrila |
| Tiha | `tiha` | Mlini | Tiha |
| Mislav | `mislav` | The Sleeper | Mislav |
| Stanimir | `miller` | Black Mill | Stanimir |
| Ratimir | `ratimir` | Burners' Clearing | Ratimir |
| The Wolf Shepherd | `wolf_shepherd` | Burners' Clearing | The Wolf Shepherd |
| Vila of the Spring | `spring_vila` | Monastery | The Vila of the Spring |
| Trnovita | `trnovita` | Hawthorn Hill | Trnovita |
| Milogost | `cupbearer` | King's Hall | Milogost |
| Tjesimir | `chamberlain` | King's Hall | Tjesimir |
| Drziha the Writer | `writer` | Bell Tower | Drziha |
| Trpislav | `trpislav` | King's Hall | Trpislav |
| Ivan the Notary | `notary` | King's Hall | Ivan |
| Dobromisl | `judge` | Square | Dobromisl |

Duje is found in the mill's cellar and stands at the monastery after QV-H3. Stanimir stands
at the mill's bridge by day. Ratimir is one man with two rows: `ratimir` to hear, and
`robber_chief` to fight if swords are drawn first. Section 10 says what makes them one.

```toml
[[creature]]
key = "abbot"
name = "Abbot Dobrovit"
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
role = "abbot"

[[creature]]
key = "cellarer"
name = "Brother Stjepan"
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
role = "cellarer"

[[creature]]
key = "duje"
name = "Brother Duje"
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
role = "duje"

[[creature]]
key = "reeve"
name = "Ljudevit"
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
role = "reeve"

[[creature]]
key = "dobrila"
name = "Dobrila"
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
role = "dobrila"

[[creature]]
key = "tiha"
name = "Tiha"
model = "smith"
scale = 0.7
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
role = "tiha"

[[creature]]
key = "mislav"
name = "Mislav"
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
role = "mislav"

[[creature]]
key = "miller"
name = "Stanimir"
model = "outfitter"
scale = 1.1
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
role = "miller"

[[creature]]
key = "ratimir"
name = "Ratimir"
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
role = "ratimir"

[[creature]]
key = "wolf_shepherd"
name = "The Wolf Shepherd"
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
role = "wolf_shepherd"

[[creature]]
key = "spring_vila"
name = "Vila of the Spring"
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
role = "spring_vila"

[[creature]]
key = "trnovita"
name = "Trnovita"
scale = 3.0                    # no model: a dragon, new (section 11)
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
role = "trnovita"

[[creature]]
key = "cupbearer"
name = "Milogost"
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
role = "cupbearer"

[[creature]]
key = "chamberlain"
name = "Tjesimir"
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
role = "chamberlain"

[[creature]]
key = "writer"
name = "Drziha the Writer"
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
role = "writer"

[[creature]]
key = "trpislav"
name = "Trpislav"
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
role = "trpislav"

[[creature]]
key = "notary"
name = "Ivan the Notary"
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
role = "notary"

[[creature]]
key = "judge"
name = "Dobromisl"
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
role = "judge"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md. Tiha has none: she does not speak until the
feast, and her prompt says what there is to do instead.

```toml
[person.abbot]
name = "Abbot Dobrovit"
a = "the abbot"
line = "Abbot of the Vale. He is roofing his church, and he has lost a brother."
hello = "I build. When it burns, I build it again. That is the whole of my rule."
prompt = "Talk to the abbot"

[person.cellarer]
name = "Brother Stjepan"
a = "the cellarer"
line = "Keeps the monastery's wine. He pays in wine, and only for boars."
hello = "A boar is a sin against vines. I absolve whoever kills one."
prompt = "Talk to the cellarer"

[person.duje]
name = "Brother Duje"
a = "brother Duje"
line = "The ninth brother. A Lasnicic by birth, and he has the feast by heart."
hello = "I know the feast by heart. I have no right to say it. The child has."
prompt = "Talk to brother Duje"

[person.reeve]
name = "Ljudevit"
a = "the reeve"
line = "Reeve of Mlini. He wants the road safe and somebody hanged for it."
hello = "Nobody goes to the Black Mill. We send our corn. It comes back ground."
prompt = "Talk to the reeve"

[person.dobrila]
name = "Dobrila"
a = "Dobrila"
line = "The oldest woman in Mlini. She bakes the bread for a feast nobody keeps."
hello = "Bread I can bake. A voice I cannot. She has not spoken since the last of them went."
prompt = "Talk to Dobrila"

[person.tiha]
name = "Tiha"
a = "the child Tiha"
line = "The last child of the Lasnicici. She is eight, and she does not speak."
hello = ""
prompt = "Sit with the child"

[person.mislav]
name = "Mislav"
a = "the boy Mislav"
line = "A boy of ten who digs where the children are told not to."
hello = "I was told not to dig there. Nobody said why. So I dug."
prompt = "Talk to the boy"

[person.miller]
name = "Stanimir"
a = "the miller"
line = "The miller of the Black Mill, by day. Floury, helpful and cheap."
hello = "Grinding is honest work. The stone does not ask whose corn it is."
prompt = "Talk to the miller"

[person.ratimir]
name = "Ratimir"
a = "Ratimir"
line = "Chief of the men in the Wood. He was a free man with a field."
hello = "I put my mark under four lines. There are nine on it now. I cannot read. Can you?"
prompt = "Hear Ratimir out"

[person.wolf_shepherd]
name = "The Wolf Shepherd"
a = "the Wolf Shepherd"
line = "A lame old man with a sack of bones. Every wolf in the forest answers to him."
hello = "I tell each wolf what it may eat this year. Somebody has to."
prompt = "Talk to the Wolf Shepherd"

[person.spring_vila]
name = "Vila of the Spring"
a = "the Vila of the Spring"
line = "She keeps the river's spring, and asks every stranger one question."
hello = "One question, stranger. Whose are you?"
prompt = "Answer the vila"

[person.trnovita]
name = "Trnovita"
a = "Trnovita"
line = "The Vale's dragon. She is owed the first cup of the feast, and she counts."
hello = "I do not eat people. I am owed by them. Do you see the difference?"
prompt = "Speak to the dragon"

[person.cupbearer]
name = "Milogost"
a = "the cupbearer"
line = "He poured for the traitor for nine years, and did not swear with him."
hello = "I poured for him for nine years. That night the door was shut, and I was outside it."
prompt = "Talk to the cupbearer"

[person.chamberlain]
name = "Tjesimir"
a = "the chamberlain"
line = "He made the traitor's bed for nine years. He knows the five names."
hello = "I made his bed for nine years. You learn what a man keeps under the pillow."
prompt = "Talk to the chamberlain"

[person.writer]
name = "Drziha the Writer"
a = "the Writer"
line = "He cuts the people's letters at the altar above the first stone."
hello = "A word in your own letters holds. That is not piety. I have tested it."
prompt = "Talk to the Writer"

[person.trpislav]
name = "Trpislav"
a = "the shield-bearer"
line = "The king's shield-bearer. He wants the royal shield back, and clean."
hello = "Mine is the office now. I mean to make it an honest one."
prompt = "Talk to the shield-bearer"

[person.notary]
name = "Ivan the Notary"
a = "the notary"
line = "The king's notary. He writes what the books say, and teaches the Latin letters."
hello = "A charter is a memory that cannot change its story. That is why men forge them."
prompt = "Talk to the notary"

[person.judge]
name = "Dobromisl"
a = "the judge"
line = "Head of the Kukari and judge of the Walls. He sits at the law-bench."
hello = "Twelve swear with you, or you are a man with an opinion."
prompt = "Talk to the judge"
```

## 8. Quests

The engine has no quest table. It has the journey (`journey.toml`): stages in a fixed order,
each passed by a trial. A quest is the same kind of thing with three differences: it has a
giver, it needs other quests and not a place in a line, and it ends in a deed written on
the character's books and not in a trial passed. So the row below is modelled on the
stage's, and is a proposal: `quests.toml`, one `[[quest]]` a row.

### 8.1 The slice's graph

GRAPH.md has the whole of it. These are its rows for the 18 quests here, with needs kept to
the slice.

| Quest | Giver | Needs | Opens, inside the slice |
|---|---|---|---|
| PM-C3 The shield | `trpislav` | the Warden put down | PM-C4 |
| PM-C4 Seven at a door | `cupbearer` | PM-C3 | QV-H1 |
| PM-C7 Two pages | `notary` | nothing | none here |
| PM-L1 The first letter | `writer` | nothing | none here |
| QV-S1 The boundary mark | `abbot` | nothing | QV-S2 |
| QV-S2 The one who is left | `dobrila` | QV-S1 | QV-S3, QV-H1 |
| QV-S3 Bread and the first cup | `dobrila` | QV-S2 | QV-S4 |
| QV-S4 The first cup | `dobrila` | QV-S3, QV-H3 | QV-S5 |
| QV-S5 Buga's day | `tiha` | QV-S4, QV-H4 | none here |
| QV-H1 Corn that comes back ground | `reeve` | QV-S2 or PM-C4 | QV-H2 |
| QV-H2 One at each new moon | `dobrila` | QV-H1 | QV-H3 |
| QV-H3 The mill at night | `abbot` | QV-H2; by night | QV-S4, QV-H4 |
| QV-H4 The Seal | `duje` | QV-H3; by night | QV-S5 |
| QV-T1 Read it first | `ratimir` | a reader of Latin: PM-C7, or a friend who has it | none here |
| QV-T3 Not on his list | `wolf_shepherd` | nothing | none here |
| QV-T7 The one who knocks | `dobrila` | nothing; by night | none here |
| QV-F1 Where told not to | `mislav` | nothing | QV-F3 |
| QV-F3 Fill it in | `abbot` | QV-F1 | none here |

PM-C4 can also be reached from PM-E1 in the whole game; the slice has only the shield's way.
QV-T1 wants a reader of Latin, which is why PM-C7 is here. QV-S5 ends the slice: its Next is
the Saltmarsh and Mirine.

**QV-S5 in the slice.** The whole quest is held against the hail (the Ala, BOSSES.md), which
is a fight for many and is left for later. Here the feast is held against the hirelings who
are paid to pull boundary stones up (BESTIARY.md, the cutthroat): three comings, the
encounters `feast`, `feast#2` and `feast#3`. Its objective is reworded for the slice and
goes back to QUESTS.md's when the Ala is built.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1), kept to the slice: where it leads on. It holds nothing
shut. `kinds` are QUESTS.md's. `reward.coin` is silver and is the most the quest can pay:
QV-T1 pays 2 only if the chief is handed over, and in the slice the reeve pays it out for the
steward. What a quest proves and what it gives besides coin are deeds and rights, and are code
(section 10).

```toml
[[quest]]
key = "pm_c3"
giver = "trpislav"
place = "kings_hall"
kinds = ["fight"]
needs = []
opens = ["pm_c4"]
after = "warden"                # the journey stage it follows
reward = { coin = 0 }

[[quest]]
key = "pm_c4"
giver = "cupbearer"
place = "kings_hall"
kinds = ["hear"]
needs = [["pm_c3"]]
opens = ["qv_h1"]
reward = { coin = 0 }

[[quest]]
key = "pm_c7"
giver = "notary"
place = "kings_hall"
kinds = ["read"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "pm_l1"
giver = "writer"
place = "bell_tower"
kinds = ["read"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "qv_s1"
giver = "abbot"
place = "vale_monastery"
kinds = ["find"]
needs = []
opens = ["qv_s2"]
reward = { coin = 0 }

[[quest]]
key = "qv_s2"
giver = "dobrila"
place = "mlini"
kinds = ["promise"]
needs = [["qv_s1"]]
opens = ["qv_s3", "qv_h1"]
reward = { coin = 0 }

[[quest]]
key = "qv_s3"
giver = "dobrila"
place = "mlini"
kinds = ["bargain", "fight"]
needs = [["qv_s2"]]
opens = ["qv_s4"]
reward = { coin = 0 }

[[quest]]
key = "qv_s4"
giver = "dobrila"
place = "mlini"
kinds = ["carry", "bargain"]
needs = [["qv_s3"], ["qv_h3"]]
opens = ["qv_s5"]
reward = { coin = 0 }

[[quest]]
key = "qv_s5"
giver = "tiha"
place = "bugas_stone"
kinds = ["hold"]
needs = [["qv_s4"], ["qv_h4"]]
opens = []
reward = { coin = 0 }

[[quest]]
key = "qv_h1"
giver = "reeve"
place = "mlini"
kinds = ["find"]
needs = [["qv_s2", "pm_c4"]]
opens = ["qv_h2"]
reward = { coin = 0 }

[[quest]]
key = "qv_h2"
giver = "dobrila"
place = "mlini"
kinds = ["read"]
needs = [["qv_h1"]]
opens = ["qv_h3"]
reward = { coin = 0 }

[[quest]]
key = "qv_h3"
giver = "abbot"
place = "vale_monastery"
kinds = ["escort", "fight"]
needs = [["qv_h2"]]
opens = ["qv_s4", "qv_h4"]
night = true
reward = { coin = 0 }

[[quest]]
key = "qv_h4"
giver = "duje"
place = "vale_monastery"
kinds = ["fight", "choose"]
needs = [["qv_h3"]]
opens = ["qv_s5"]
night = true
reward = { coin = 0 }

[[quest]]
key = "qv_t1"
giver = "ratimir"
place = "burners_clearing"
kinds = ["read", "hear", "choose"]
needs = []
opens = []
wants = ["pm_c7"]               # a deed in the party: one's own, or a friend's
reward = { coin = 2 }

[[quest]]
key = "qv_t3"
giver = "wolf_shepherd"
place = "burners_clearing"
kinds = ["find"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "qv_t7"
giver = "dobrila"
place = "mlini"
kinds = ["learn", "find"]
needs = []
opens = []
night = true
reward = { coin = 0 }

[[quest]]
key = "qv_f1"
giver = "mislav"
place = "the_sleeper"
kinds = ["learn"]
needs = []
opens = ["qv_f3"]
reward = { coin = 0 }

[[quest]]
key = "qv_f3"
giver = "abbot"
place = "the_sleeper"
kinds = ["hold"]
needs = [["qv_f1"]]
opens = []
reward = { coin = 0 }
```

### 8.3 Their words

A new family, `quest`, with four fields. `name` is the title, `do` the objective, `said` what
the giver says giving it, `said_done` what is said when it is done. The strings are
QUESTS.md's, unchanged but for QV-S5's objective. Limits to add to `lint.toml` with the
family. The name's is 34 and not the 28 this sheet first gave: across the nine lands four
titles are longer than 28, and the longest is 33 (SLICE-QUARRY-HILLS.md 13).

```toml
"quest.*.name" = 34
"quest.*.do" = 64
"quest.*.said" = 90
"quest.*.said_done" = 90
```

```toml
[quest.pm_c3]
name = "The shield"
do = "Win back the king's shield from the man at the Gate"
said = "He held it over a man who was selling us. I want it back, and I want it clean."
said_done = "Hang it there. Higher. Let the envoy from the north look at it every day."

[quest.pm_c4]
name = "Seven at a door"
do = "Learn who went in with the traitor in 1089"
said = "Seven went in. I was outside with the wine. I can tell you six of them."
said_done = "One name. Do something sensible with it and you may have another."

[quest.pm_c7]
name = "Two pages"
do = "Learn the Latin letters from the king's notary"
said = "I held the inkhorn for the man who wrote it. Sit. I will teach you to read him."
said_done = "Now you can read what was done to you. It is not a comfort."

[quest.pm_l1]
name = "The first letter"
do = "Learn the people's letters at the first stone"
said = "Az. That is the first, and it means I. Say it as if you meant to keep it."
said_done = "You read slowly. Good. It was cut slowly."

[quest.qv_s1]
name = "The boundary mark"
do = "Find who kept the feast of the stone in the vineyard"
said = "It is a boundary mark. My monks plough round it. Should they not?"
said_done = "The quiet one at my hearth. She is all of them that is left."

[quest.qv_s2]
name = "The one who is left"
do = "Come to the child's hearth on three evenings"
said = "She will not talk. Sit anyway. Come when you say you will come."
said_done = "Three evenings. Nobody has done that. She set a bowl for you."

[quest.qv_s3]
name = "Bread and the first cup"
do = "Get clean flour for the bread and wine for the cup"
said = "Not his flour. I would sooner bake with ash. Find me other."
said_done = "Hand-ground, and wine with no boar in it. Now we lack only a voice."

[quest.qv_s4]
name = "The first cup"
do = "Carry the first cup of the feast up the hawthorn hill"
said = "The first cup goes up the hill. It always did. Nobody remembers why."
said_done = "She took it? Then she remembers why. I am glad one of us does."

[quest.qv_s5]
name = "Buga's day"
do = "Keep the feast at the stone while they come to pull it up"
said = "Buga swore here. We kept her day. I am the one who is left, and I keep it."
said_done = "It answered. Did you hear? It said her name back."

[quest.qv_h1]
name = "Corn that comes back ground"
do = "Follow a marked sack to the Black Mill and back"
said = "We send our corn. It comes back ground. Nobody has asked more than that."
said_done = "That is not a miller's seal. Put it away. Do not show it in the village."

[quest.qv_h2]
name = "One at each new moon"
do = "Read the dates on the Lasnicici graves"
said = "I buried nine. I never set the days side by side. Read them to me."
said_done = "Every one at the dark of the moon. And the monk is of that blood."

[quest.qv_h3]
name = "The mill at night"
do = "Bring the ninth brother out of the Black Mill"
said = "I had nine brethren. I have eight. Find me the ninth."
said_done = "Nine. I will ring for vespers myself tonight."

[quest.qv_h4]
name = "The Seal"
do = "Put down the miller of the Black Mill"
said = "He was keeping me for the new moon. Go by night. By day he will only be kind."
said_done = "Is he gone? The miller. Is he gone for good?"

[quest.qv_t1]
name = "Read it first"
do = "Read the robber chief's debt before anyone draws"
said = "I put my mark under four lines. There are nine on it now. I cannot read. Can you?"
said_done = "Struck out. Five lines. I can go home and be poor honestly."

[quest.qv_t3]
name = "Not on his list"
do = "Find whose wolves came over the ice"
said = "I tell each wolf what it may eat this year. These were told by somebody else."
said_done = "Ridden. My wolves, ridden. I will remember that on the Brow."

[quest.qv_t7]
name = "The one who knocks"
do = "Find the grave of the one who knocks at night"
said = "Hawthorn for the one who knocks. First find where he lies. Do not open."
said_done = "No knock. I lay awake waiting for it. That is how one gets old."

[quest.qv_f1]
name = "Where told not to"
do = "See what the boy has dug out of the long hill"
said = "I was told not to dig there. Nobody said why. So I dug."
said_done = "It is only clay. It had fingers. It is only clay."

[quest.qv_f3]
name = "Fill it in"
do = "Guard the boy while he fills in the hole"
said = "He opened it. He shuts it. You see that he lives to finish."
said_done = "Done. He will dig somewhere else next year. Boys do."
```

## 9. One material

The Seal's top core is Giant Bone: a tooth of the Sleeper. BOSSES.md argues for it as the
heavy top core beside dragonbone, the light one. The numbers below are dragonbone's until
the director tunes them. With this row in `items.toml`, the Seal's `top` list takes
`core/giantbone` in place of dragonbone.

```toml
[[material]]
id = "core/giantbone"
icon = "mat_giantbone"
price = 500
edge = 60
tint = [0.80, 0.74, 0.62]
```

```toml
[material."core/giantbone"]
name = "Giant Bone"
line = "Heavy as stone and harder than steel. It falls only in or on a Giant."
```

## 10. What rows cannot say

The slice needs these, and no table has a field for them. Each has the smallest form that
would do, and what the slice is without it. They are in the order I would build them.

| What | Where the slice needs it | Smallest form | Without it |
|---|---|---|---|
| The quest table | everything in section 8 | `quests.toml` as in 8.2, a journal, a giver who offers | a land with creatures and nobody to ask |
| A deed on the books | every quest's proof; the seal; one stone | a set of keys on the character, as passed trials are kept | nothing opens |
| People who talk | all eighteen | `E` on an npc shows `hello` and what it offers | they stand and say one line |
| A reading | the page in the hopper (QV-H3); the graves (QV-H2); the bond (QV-T1) | a held `E` at a spot, for whoever has the letters' deed; a hit breaks it | Sadron is only a long fight |
| `rises` | `restless`, `mud_man`, `kept`; the vampire | a creature field: `rises = { after_s, unless = [statuses] }`, and for the Kept `unless_read = <a reading>` | they die once, like anything |
| A choice kept | what the child is told (QV-H4); Ratimir (QV-T1) | a quest that ends on one of two keys | QV-H4 is only a fight |
| A thing carried | the shield (PM-C3); the sack (QV-H1); the cup (QV-S4) | a prop in the hands that a knockdown spills | the cup is a walk |
| Night, or a step | the Seal by night; the restless; the miller by day | posts that are there by the hour, or for whoever has a deed | the kind miller and the wolf both stand, a room apart |
| `call` | `howl`, `horn_call` | a verb: every idle creature in hearing whose encounter is the caller's, or the next numbered post of its name, takes the caller's target | a howl only quickens the pack |
| A way that opens on a clear | the trap from the grinding room to the Jaw | a door keyed to an encounter | two fights with a walk between |
| Lamps | the Jaw | lights a howl puts out and a hand relights; he mends in the dark | the Jaw is one more room |
| `raise` | Sadron's Raise | a verb: stands up as many of the caster's fallen side as lie in reach | the restless are there from the start |
| Enemies that yield | the robbers; Ratimir | a creature field: `yields = { at, or_when_down }`, after which it is no enemy | they fight to the end, which is not what they are |
| One who does not strike first | Ratimir, while weapons are put up | the Yard's rule (`rest_s`), kept for a deed and not for a time | he is two rows |
| Fire that bursts a cloud | Flour | an area that a fire packet inside it sets off | flour is only murk |
| One that follows a light | the mud-man led to the oven (QV-F1) | a target the mind prefers: whoever carries the lamp | it follows whoever hit it last |
| A louse that holds on | `bone_louse` | a rider on its bite: Slowed, once for each louse holding | five weak biters |
| One ability taken | `unsaying` | a status with a slot in it | it is Silence |

The first three are one piece of work and nothing else here is worth much before it.
`rises` and a reading together make Sadron, and with him every Kept and most of Nav.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A four-legged rig | `wolf`, `boar`, `hand_seal`; later every beast | the body's own mannequin |
| A many-legged rig | `bone_louse` | the mannequin, drawn small |
| A dragon | Trnovita, to talk to: she is not fought here | nothing: she needs it |
| Nine looks on built rigs | `lookout`, `robber`, `robber_bowman`, `robber_chief`, `restless`, `mud_man`, `kept`, `hand_seal_miller`, and a child | `cutthroat`, `yard_master`, `smith`, `venomer` |
| Eighteen faces | the people | the six townspeople that are built |
| A body with no shadow | `kept` | he has one |
| Props | a horn, a mill-pick, the cup, the royal shield, a marked sack, a lamp, a hawthorn stake | the mace and the hammer stand in for two |
| The map | the Vale: an island, a village, a vineyard, a wood, a mill of three rooms, one long hill | nothing |

BESTIARY.md's Look line is the brief for each.

## 12. How it was checked

- **Words.** 268 strings, each under its key, against `assets/words/lint.toml` as
  `crates/gm-words/src/lint.rs` reads it: banned terms, the eight shapes, the characters,
  the lower-case start with its allow-list, and the limit of the longest pattern that
  matches the key. The check is a port of that code. Run on the shipped table it finds
  nothing in 2,154 entries, as the repo's own test says it should. On this sheet: no
  finding. The quest strings were held to the four limits proposed in 8.3. No key here is
  in the table already, and no ability or creature name is one the table has.
- **Ability rows.** Parsed as TOML and held to the loader's rules: only fields the row
  type has, a known slot and interrupt, one verb to a step, reach to 160, a radius to 512,
  an aimed range to 1,024, known statuses and targets, no elemental packet without its
  element, a chain whose next stage is an extra, and a first verb a mind can read.
  `raise_dead` is left out of this, since its verb is the thing proposed.
- **Creature rows.** Only fields the row type has, one of the four bodies, two elements
  at most, health from 1 to 6,000, four skills at most, every ability known and in a slot
  it may sit in, none twice, every element an ability wants on the body, a model that is
  in `assets/content/models/creatures`, and loot only of materials `items.toml` has.
- **Quests.** Every giver and place is on this sheet or in the table. Every need is met
  inside the slice, and agrees with GRAPH.md's.
- **Not done.** `gm-tools words check` and the loader itself were not run: there is no
  built tool in this tree, and I was told to change nothing under `assets/`. Numbers are
  first guesses for a first fight, not tuning.

## 13. What this changes in INDEX.md 4

| INDEX.md 4 said | The sheet has | Why |
|---|---|---|
| Quests 16 | 18 | PM-C4 needs PM-C3 or PM-E1, and QV-T1 needs a reader of Latin: PM-C3 and PM-C7 are added. Both stand on built things: the Warden, the Shield-bearer, three stones in Pomer |
| People 15 | 18 | their givers, Trpislav and Ivan, and Dobromisl the judge, to whom QV-T1's bond is taken |
| QV-F1 then QV-F3 | the same | but QV-F3 hung on QV-F2 in QUESTS.md. It now needs QV-F1 alone (GRAPH.md 15) |
| New abilities 8 | 9 | `murk`, for the miller's flour. BOSSES.md gave him the blow and INDEX.md 4 had no row for it |
| Bosses 2 | 2, as 3 rows | the table has one shape to a row |
| S5's hail left out | hirelings at the stone | a feast that is held needs something to hold against |
| Rules: six | eighteen, in section 10 | the six are the first six there, less night, which was missed |

INDEX.md 4 is brought in step with this.
