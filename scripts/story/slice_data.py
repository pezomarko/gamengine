# Data for SLICE-QUEENS-VALE.md: proposed rows, as TOML text. Checked by slice_gen.py.

ABILITIES = r'''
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
'''

# Only if QV-T7 is built with the slice.
ABILITIES_OPTIONAL = r'''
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
'''

# The one row that does not load today: its verb does not exist.
ABILITY_RAISE = r'''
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
'''

CREATURES = r'''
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
'''

CREATURES_OPTIONAL = r'''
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
'''

MATERIAL = r'''
[[material]]
id = "core/giantbone"
icon = "mat_giantbone"
price = 500
edge = 60
tint = [0.80, 0.74, 0.62]
'''

# People: key, name, a, line, hello, prompt, where (place key), model stand-in, scale
PEOPLE = [
 ("abbot", "Abbot Dobrovit", "the abbot", "Abbot of the Vale. He is roofing his church, and he has lost a brother.",
  "I build. When it burns, I build it again. That is the whole of my rule.", "Talk to the abbot", "vale_monastery", 1.0),
 ("cellarer", "Brother Stjepan", "the cellarer", "Keeps the monastery's wine. He pays in wine, and only for boars.",
  "A boar is a sin against vines. I absolve whoever kills one.", "Talk to the cellarer", "vale_monastery", 1.0),
 ("duje", "Brother Duje", "brother Duje", "The ninth brother. A Lasnicic by birth, and he has the feast by heart.",
  "I know the feast by heart. I have no right to say it. The child has.", "Talk to brother Duje", "black_mill", 1.0),
 ("reeve", "Ljudevit", "the reeve", "Reeve of Mlini. He wants the road safe and somebody hanged for it.",
  "Nobody goes to the Black Mill. We send our corn. It comes back ground.", "Talk to the reeve", "mlini", 1.0),
 ("dobrila", "Dobrila", "Dobrila", "The oldest woman in Mlini. She bakes the bread for a feast nobody keeps.",
  "Bread I can bake. A voice I cannot. She has not spoken since the last of them went.", "Talk to Dobrila", "mlini", 1.0),
 ("tiha", "Tiha", "the child Tiha", "The last child of the Lasnicici. She is eight, and she does not speak.",
  "", "Sit with the child", "mlini", 0.7),
 ("mislav", "Mislav", "the boy Mislav", "A boy of ten who digs where the children are told not to.",
  "I was told not to dig there. Nobody said why. So I dug.", "Talk to the boy", "the_sleeper", 0.75),
 ("miller", "Stanimir", "the miller", "The miller of the Black Mill, by day. Floury, helpful and cheap.",
  "Grinding is honest work. The stone does not ask whose corn it is.", "Talk to the miller", "black_mill", 1.1),
 ("ratimir", "Ratimir", "Ratimir", "Chief of the men in the Wood. He was a free man with a field.",
  "I put my mark under four lines. There are nine on it now. I cannot read. Can you?", "Hear Ratimir out", "burners_clearing", 1.0),
 ("wolf_shepherd", "The Wolf Shepherd", "the Wolf Shepherd", "A lame old man with a sack of bones. Every wolf in the forest answers to him.",
  "I tell each wolf what it may eat this year. Somebody has to.", "Talk to the Wolf Shepherd", "burners_clearing", 1.0),
 ("spring_vila", "Vila of the Spring", "the Vila of the Spring", "She keeps the river's spring, and asks every stranger one question.",
  "One question, stranger. Whose are you?", "Answer the vila", "vale_monastery", 1.0),
 ("trnovita", "Trnovita", "Trnovita", "The Vale's dragon. She is owed the first cup of the feast, and she counts.",
  "I do not eat people. I am owed by them. Do you see the difference?", "Speak to the dragon", "hawthorn_hill", 1.0),
 ("cupbearer", "Milogost", "the cupbearer", "He poured for the traitor for nine years, and did not swear with him.",
  "I poured for him for nine years. That night the door was shut, and I was outside it.", "Talk to the cupbearer", "kings_hall", 1.0),
 ("chamberlain", "Tjesimir", "the chamberlain", "He made the traitor's bed for nine years. He knows the five names.",
  "I made his bed for nine years. You learn what a man keeps under the pillow.", "Talk to the chamberlain", "kings_hall", 1.0),
 ("writer", "Drziha the Writer", "the Writer", "He cuts the people's letters at the altar above the first stone.",
  "A word in your own letters holds. That is not piety. I have tested it.", "Talk to the Writer", "bell_tower", 1.0),
 ("trpislav", "Trpislav", "the shield-bearer", "The king's shield-bearer. He wants the royal shield back, and clean.",
  "Mine is the office now. I mean to make it an honest one.", "Talk to the shield-bearer", "kings_hall", 1.0),
 ("notary", "Ivan the Notary", "the notary", "The king's notary. He writes what the books say, and teaches the Latin letters.",
  "A charter is a memory that cannot change its story. That is why men forge them.", "Talk to the notary", "kings_hall", 1.0),
 ("judge", "Dobromisl", "the judge", "Head of the Kukari and judge of the Walls. He sits at the law-bench.",
  "Twelve swear with you, or you are a man with an opinion.", "Talk to the judge", "square", 1.0),
]

# Places: key, name, the, line
PLACES = [
 ("queens_vale", "Queen's Vale", "the Queen's Vale", "Mills, vines and a monastery on a river island. One old stone in a vineyard."),
 ("vale_monastery", "Monastery", "the monastery", "A church without a roof on a river island. The abbot has eight brethren."),
 ("mlini", "Mlini", "Mlini", "The mill village. Its corn goes to the Black Mill. Its people do not."),
 ("bugas_stone", "Buga's Stone", "Buga's stone", "A boundary mark in a vineyard. The knot is whole. The name beside it is not."),
 ("burners_clearing", "Burners' Clearing", "the clearing", "Charcoal pits in the middle of the Robbers' Wood. Ratimir's men sleep here."),
 ("black_mill", "Black Mill", "the Black Mill", "It grinds the Vale's corn cheaply. Corn is left at the bridge. Nobody goes in."),
 ("the_jaw", "The Jaw", "the Jaw", "A low cave of bone under the mill. The race runs out between the teeth."),
 ("the_sleeper", "The Sleeper", "the Sleeper", "A long hill by the mill. The children are told not to dig there."),
 ("hawthorn_hill", "Hawthorn Hill", "the hawthorn hill", "Thorn trees over great ribs. The first cup of the feast is carried up here."),
 ("kings_hall", "King's Hall", "the king's hall", "Where the king sits when he is in Pomer. A scrubbed shield may hang here."),
]

# Creature words: key, name, a, line, tip
CREATURE_WORDS = [
 ("lookout", "Lookout", "a lookout", "Watches the road from a height. Blows a horn when he sees you.",
  "Look up first. Stop the horn and the men below get no help."),
 ("robber", "Robber", "a robber", "A hungry man with a club in the Robbers' Wood. Last year he had a plough.",
  "He wants your purse, not your life. Stand together and he thinks again."),
 ("robber_bowman", "Robber Bowman", "a robber bowman", "Shoots from a tree above the forest road, then climbs higher.",
  "Get under his tree. He cannot shoot straight down."),
 ("robber_chief", "Ratimir", "Ratimir", "Ratimir, who leads the men of the Wood. He was a free man with a field.",
  "He fights with both hands and no shield. Parry the first, strike before the second."),
 ("wolf", "Wolf", "a wolf", "A hungry wolf in a hard winter. It is not alone.",
  "They circle and one comes from behind. Keep a fire or a wall at your back."),
 ("boar", "Boar", "a boar", "A wild boar in the vines. It comes straight and does not stop.",
  "Step aside at the last moment, or set a spear and let it come."),
 ("restless", "Restless", "one of the restless", "A dead neighbour walking home. It hits whoever stands in its way.",
  "Burn it as it falls or it stands again. Fire is the whole answer."),
 ("mud_man", "Mud-man", "a mud-man", "Red mud in the shape of a man who drowned in it. It is climbing.",
  "Wet, it closes over every wound. Dry it with fire or freeze it, then break it."),
 ("bone_louse", "Bone Louse", "a bone louse", "A louse the size of a dog. It lived on a Giant and has not noticed the change.",
  "It bites and holds. Knock them off each other. Fire makes them let go."),
 ("hand_seal_miller", "The Miller", "the miller", "Stanimir, grinding by lamplight. A floury, helpful man with one golden hand.",
  "When he lifts a sack, get out of the cloud. Fire in the flour bursts it, on him too."),
 ("hand_seal", "The Seal", "the Seal", "Stanimir the miller. He pressed the kingdom's seal on the bargain.",
  "By night he is a wolf and thorn holds him. By day he is a miller. Come by night."),
 ("kept", "Sadron", "Sadron", "The pupil the Black School kept as its fee. He has no shadow.",
  "He stands again until his own name is read aloud to him. Find the page."),
]
CREATURE_WORDS_OPTIONAL = [
 ("vampire", "Vampire", "a vampire", "Knocks at night and drinks from who answers. Blades open him and he closes.",
  "Find his grave first and stake it with hawthorn. Then he stays down."),
]

# Ability words: key, name, line
ABILITY_WORDS = [
 ("bite", "Bite", "A quick bite at one of you. It comes again fast."),
 ("claw", "Claw", "A raking blow. The third in a row leaves a wound that bleeds."),
 ("claw_2", "Second Rake", "The second blow of the claws."),
 ("claw_3", "Third Rake", "The third blow of the claws. Its wound keeps bleeding."),
 ("howl", "Howl", "Head back, a long call, and the pack comes faster. Stagger it to stop it."),
 ("horn_call", "Horn Call", "A long note on a horn. Whoever hears it comes. Reach the horn first."),
 ("grasp", "Grasp", "It seizes one of you and holds on. Stagger it and it lets go."),
 ("unsaying", "Unsaying", "A chant at one of you. If it ends, you cannot cast for a while. Break it."),
 ("murk", "Murk", "A cloud you cannot see through. It slows whoever stands in it."),
 ("raise_dead", "Raise Dead", "A reading that stands the fallen up again. Break the reading."),
]
ABILITY_WORDS_OPTIONAL = [
 ("blood_drink", "Blood Drink", "It holds one of you and drinks. What you lose, it gains. Stagger it."),
]

MATERIAL_WORDS = [("core/giantbone", "Giant Bone", "Heavy as stone and harder than steel. It falls only in or on a Giant.")]

# Quests of the slice: id, giver person key, place key, needs (list of alternatives lists), night, coin
QUESTS = [
 ("PM-C3", "trpislav", "kings_hall", [], False, 0),
 ("PM-C4", "cupbearer", "kings_hall", [["PM-C3"]], False, 0),
 ("PM-C7", "notary", "kings_hall", [], False, 0),
 ("PM-L1", "writer", "bell_tower", [], False, 0),
 ("QV-S1", "abbot", "vale_monastery", [], False, 0),
 ("QV-S2", "dobrila", "mlini", [["QV-S1"]], False, 0),
 ("QV-S3", "dobrila", "mlini", [["QV-S2"]], False, 0),
 ("QV-S4", "dobrila", "mlini", [["QV-S3"], ["QV-H3"]], False, 0),
 ("QV-S5", "tiha", "bugas_stone", [["QV-S4"], ["QV-H4"]], False, 0),
 ("QV-H1", "reeve", "mlini", [["QV-S2", "PM-C4"]], False, 0),
 ("QV-H2", "dobrila", "mlini", [["QV-H1"]], False, 0),
 ("QV-H3", "abbot", "vale_monastery", [["QV-H2"]], True, 0),
 ("QV-H4", "duje", "vale_monastery", [["QV-H3"]], True, 0),
 ("QV-T1", "ratimir", "burners_clearing", [], False, 2),
 ("QV-T3", "wolf_shepherd", "burners_clearing", [], False, 0),
 ("QV-T7", "dobrila", "mlini", [], True, 0),
 ("QV-F1", "mislav", "the_sleeper", [], False, 0),
 ("QV-F3", "abbot", "the_sleeper", [["QV-F1"]], False, 0),
]
SLICE_DO = {"QV-S5": "Keep the feast at the stone while they come to pull it up"}

# Posts: place, encounter, what stands there, when, for which quest
POSTS = [
 ("Mlini's near fold", "fold", "wolf 4", "any", "QV-T3"),
 ("the far fold", "fold#2", "wolf 4", "any", "QV-T3; comes to the howl once `call` exists"),
 ("the gap in the cellarer's wall", "vines", "boar 1", "any", "QV-S3"),
 ("the forest road", "wood_road", "robber 4, robber_bowman 2", "any", "QV-T1"),
 ("the charcoal-burners' clearing", "clearing", "robber_chief 1, robber 2", "any", "QV-T1"),
 ("the churchyard of Mlini", "graves", "restless 3", "night", "the Vale road by night; QV-T7"),
 ("the boy's hole, the Sleeper", "hole", "mud_man 1", "dusk", "QV-F1"),
 ("the same hole", "hole#2", "bone_louse 5", "dusk", "QV-F3"),
 ("a boundary stone on the mill road", "marks", "cutthroat 3, lookout 1", "night", "the road to the mill"),
 ("Buga's stone, on the feast", "feast", "cutthroat 3, lookout 1", "the feast", "QV-S5, in place of the hail"),
 ("the same, the second coming", "feast#2", "cutthroat 3, sentinel 1", "the feast", "QV-S5"),
 ("the same, the third", "feast#3", "cutthroat 3, sentinel 2", "the feast", "QV-S5"),
 ("the mill's bridge and sluice", "sluice", "sentinel 2", "any", "QV-H3"),
 ("the mill's loft", "loft", "venomer 2, cutthroat 3", "any", "QV-H3"),
 ("the cellar, under the bed-stone", "sadron", "kept 1, restless 2", "any", "QV-H3"),
 ("the grinding room", "mill", "hand_seal_miller 1", "night", "QV-H4"),
 ("the Jaw", "jaw", "hand_seal 1", "night", "QV-H4"),
]
