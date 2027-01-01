# The Quarry Hills sheet (story content 8, v0)

Every row a builder would add to make the Quarry Hills playable, in the engine's own formats, as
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
| Places | 20 words rows | a map of the hills, of which the Main Quarry and its road are built |
| Creatures | 38 kinds at their posts: 1 built, 3 from earlier sheets, 34 new rows | the looks of section 11 |
| Bosses | 5 | the rules of section 10 |
| New abilities | 11 rows, 11 of which load today | nothing |
| People | 12 rows and their words | the quest table |
| Quests | 21 | the quest table (SLICE-QUEENS-VALE.md 8) |
| Materials | none new | nothing |
| Posts | 111 bodies at 36 posts | the map |

**Waits for** is as SLICE-QUEENS-VALE.md 1 has it: every row here breaks no rule of the
loader as it stands, and what a row cannot say yet is a comment in it and a line in
section 10. Two rows have no entry of their own in BESTIARY.md and one person none in
PEOPLE.md; sections 4.2 and 7 say which and why.

## 2. The walk

What a character does in the land, start to end. Every step is a quest of section 8. The
land opens to the sworn, beside Monastery Valley, and its stone is the second most will wake.

1. **Klesari.** The zupan wants his carts moving and sends you to the Door (QH-S1). The
   master cutter wants eleven men out from under a spoil heap, with a thing of stone
   standing on it (QH-T1). A carter wants one cart walked a mile under the ridge (QH-T2).
2. **The ridge.** An orc who left the Horde says how the camp lies. In at the feeding,
   the drum first, then Ogrim alone at his cauldron (QH-T3). That is the first div.
3. **The Door.** Knock two and one. The Mountain King names a price in three parts, and
   it was never coin (QH-S1). Whoever thinks it too high may say so in a bout to three
   falls (QH-J3).
4. **The price.** The people's half of the tally, out of a barrow that dog-heads are
   opening (QH-S2). A makers' mark on the first stone in Pomer (QH-S3). A dwarf asked to
   a feast (QH-S4). Then down under the Ribs, to change the word a stone servant carries
   (QH-S5), with the gnome's answer for where the word is written (QH-T6).
5. **The stone.** Tvrdan gives it back on an ox-cart. Walk it down the cart road to the
   Lying Columns, with the ridge's slingers stoning the ox (QH-S6). It speaks when the
   cart is unhitched. That is a stone, and for most it is the one that opens the Saltmarsh
   and Mirine, or the second.
6. **The mill.** A troll under the bridge (QH-T4), a fire newt on the woodpile (QH-T5),
   three shots beside the powder-master (QH-J1), and three outcasts in a hall of kegs,
   whose leader yields (QH-J2).
7. **Under it.** The diggers' gallery to the rib and back (QH-F1), a new man with a tooth
   in a sling (QH-F2), the dwarves' count of the red earth (QH-F3). A proving ground off
   the ribs, and a word said to a wall that breathes (QH-T8): the stone dragon is owed
   quiet, and whoever pays it never has to fight him.
8. **The tall family.** Surety at the moot for nine sons (QH-T7), and three falls with
   the fourth of them for whoever came up a Brute (PM-B6).

## 3. Places

Nineteen places of the land, and one in Pomer where a dwarf of these hills stands. The
land's own row is built: `place.quarry_hills`. So are `place.main_quarry`, the largest pit,
`place.great_crane` over it, and `place.north_tunnel`, a tunnel into the mountains that a
rockfall closes. The White Face is the Main Quarry's working wall in all but name, and the
North Tunnel is where a door that men did not make would be. Whether the map's names give
way to the story's or stand beside them is the director's to say (INDEX.md 7). The rows
below take new keys either way, so nothing built is renamed by this sheet.

```toml
[place.klesari]
name = "Klesari"
the = "Klesari"
line = "The cutters' village under the White Face. Stone is coin here."

[place.white_face]
name = "White Face"
the = "the White Face"
line = "A cliff quarried sheer. There is a door in it that men did not make."

[place.spoil_heap]
name = "Spoil Heap"
the = "the spoil heap"
line = "A cut went wrong here and buried a gang. A thing of stone stands on it."

[place.cart_road]
name = "Cart Road"
the = "the cart road"
line = "A mile of road under the ridge, from Klesari to the turn. One ox to a cart."

[place.lying_columns]
name = "Lying Columns"
the = "the Lying Columns"
line = "Half-cut columns, lying where the empire left them. A stone stood among them."

[place.ridge_camp]
name = "Ridge Camp"
the = "the Ridge Camp"
line = "The Horde's camp on the ridge. It counts the carts, and a drum keeps its hours."

[place.dwarf_door]
name = "Dwarf Door"
the = "the Dwarf Door"
line = "The door in the White Face, and the market before it. It trades and stays shut."

[place.tvrdans_hall]
name = "Tvrdan's Hall"
the = "the hall behind the Door"
line = "The Mountain King's hall. A stone of the people stands in it as a pledge."

[place.powder_mill]
name = "Powder Mill"
the = "the Powder Mill"
line = "Where the dwarves prove their pipes. No fire comes near its door."

[place.lime_pit]
name = "Lime Pit"
the = "the lime pit"
line = "The cutters' kiln and pit, down the road from the mill. Lime needs no flame."

[place.highland_farm]
name = "Highland Farm"
the = "the highland farm"
line = "A farm above the quarry. Its people are a head taller than any door."

[place.nameless_barrow]
name = "Nameless Barrow"
the = "the Nameless Barrow"
line = "A chief's mound with no name on it since his stone went. Somebody is digging."

[place.red_cut]
name = "Red Cut"
the = "the red cut"
line = "Where the quarry went through white stone into red earth. A gallery goes in."

[place.the_ribs]
name = "The Ribs"
the = "the Ribs"
line = "Ribs of a Giant in the red earth, each the height of the quarry face."

[place.marrow_gallery]
name = "Marrow Gallery"
the = "the marrow gallery"
line = "The hollow of the great rib. The diggers work its near end."

[place.breathing_wall]
name = "Breathing Wall"
the = "the wall that breathes"
line = "The bottom of the red cut. The wall is warm, and it moves when the hills do."

[place.under_quarry]
name = "Under-Quarry"
the = "the Under-Quarry"
line = "Galleries the dwarves cut and closed, below the line the people swore to keep."

[place.powder_hall]
name = "Powder Hall"
the = "the Powder Hall"
line = "An upper gallery of the Under-Quarry, stacked with kegs. Bring no fire."

[place.lowest_gallery]
name = "Lowest Gallery"
the = "the lowest gallery"
line = "Under the Ribs, which arch over it like a church roof. A stone servant keeps it."

[place.lowest_stair]
name = "Lowest Stair"
the = "the lowest stair"
line = "The bottom of Pomer's Undercroft. A dwarf's gang takes what has fallen."
```

`lowest_stair` is in Pomer. It is here because Kremen stands on it and gives two of this
land's quests; SLICE-POMER.md uses the same key.

## 4. Creatures

### 4.1 Where they stand

A post is a `gm_creature` on the map: a creature key and an encounter name. Creatures that
share a name fight, reset and are cleared together (COMPANIONS.md 9). `name#2` is a second
post of the same name.

| Place | Encounter | Stands there | When | For |
|---|---|---|---|---|
| the spoil heap under the White Face | `heap` | `stone_elemental` × 1 | any | QH-T1: held for a long count, not killed |
| above the Dwarf Door | `door_watch` | `gargoyle` × 1 | any | whoever breaks the peace of the market |
| the galleries behind the Door | `door_guard` | `dwarf_shot` × 4 | any | the same: they shoot only peace-breakers |
| Tvrdan's hall | `bout` | `tvrdan` × 1 | on the asking | QH-J3 |
| the Lying Columns, over the cart road | `columns` | `goblin_slinger` × 5, `orc` × 1, `lookout` × 1 | any | QH-T2, QH-S6 |
| the far end of the Lying Columns | `columns_cat` | `lynx` × 1 | dusk | no quest: it is why the wolves are blamed |
| the ridge above Klesari | `tally` | `goblin` × 5, `orc` × 1 | any | the count of carts |
| the ridge path to the Brow | `patrol` | `wolf_rider` × 3, `goblin` × 3 | dusk | they carry the count to the Ring |
| the Ridge road | `pay_road` | `paymaster` × 1, `cutthroat` × 4 | any | no quest: he buys the Horde's goodwill |
| the Ridge Camp's outer fires | `fires` | `goblin` × 5, `orc` × 1 | any | QH-T3 |
| the same, the second fire | `fires#2` | `goblin` × 5, `orc` × 1 | any | QH-T3 |
| the skyline above the camp | `skyline` | `orc_archer` × 2 | any | QH-T3 |
| the camp's gate | `camp_gate` | `orc` × 2, `orc_archer` × 2 | any | QH-T3 |
| the ram-yard | `ram_yard` | `troll` × 1 | any | QH-T3: the way round it is the feeding |
| the spirit-tent | `tent` | `kam` × 1, `orc` × 2 | any | QH-T3 |
| the cauldron, Ogrim's fire | `ogrim` | `ogre` × 1, `war_drummer` × 1, `goblin` × 5 | any | QH-T3 |
| the bridge below the Powder Mill | `bridge` | `troll` × 1 | any | QH-T4 |
| the mill's woodpile | `woodpile` | `fire_newt` × 1 | any | QH-T5: it is carried, not struck |
| the highland farm, the yard | `falls` | `tall_son` × 1 | on the asking | PM-B6 |
| the Nameless Barrow, the pit | `barrow_pit` | `psoglav_digger` × 4 | any | QH-S2 |
| the Nameless Barrow, the slab | `barrow` | `barrow_dead` × 1 | any | QH-S2: he lies still if only the tally is taken |
| the red cut | `cut` | `mud_man` × 2 | any | QH-F1 |
| the diggers' gallery | `gallery` | `bone_borer` × 1 | any | QH-F1: it comes up under whoever stands still |
| the same, by the rib | `gallery#2` | `bone_louse` × 5 | any | QH-F1 |
| the upper gallery, toward the head | `head_gallery` | `rib_wasp` × 4 | any | QH-F2 |
| the far end of the marrow gallery | `marrow` | `marrow_worm` × 1 | a season with no tremors | what Kamenjar proves |
| the bottom of the red cut | `kamenjar` | `kamenjar_claw` × 1 | unless QH-T8 is done | Kamenjar |
| the same, after the claw | `kamenjar#2` | `kamenjar` × 1, `stone_elemental` × 2 | unless QH-T8 is done | Kamenjar |
| the worked-out galleries | `old_works` | `kobold` × 4 | any | the way down to the breach |
| the Under-Quarry's breach | `breach` | `cave_folk` × 5 | any | QH-S5, QH-F3 |
| the machine rooms | `machines` | `gnome` × 3 | any | QH-S5 |
| the wet galleries | `wet` | `basilisk` × 1 | any | QH-S5 |
| the upper galleries | `upper` | `dwarf_outcast` × 3, `dwarf_shot` × 2 | any | QH-J2 |
| a sealed door | `sealed` | `rune_cutter` × 1, `dwarf_outcast` × 2 | any | QH-J2 |
| the Powder Hall | `outcasts` | `outcast_leader` × 1, `outcast_shot` × 1, `outcast_cutter` × 1 | any | QH-J2 |
| the lowest gallery, under the Ribs | `golem` | `golem` × 1 | any | QH-S5 |

By kind: `goblin` 23, `orc` 8, `dwarf_shot` 6, `goblin_slinger` 5, `bone_louse` 5, `cave_folk`
5, `dwarf_outcast` 5, `cutthroat` 4, `orc_archer` 4, `psoglav_digger` 4, `rib_wasp` 4,
`kobold` 4, `stone_elemental` 3, `wolf_rider` 3, `gnome` 3, `troll` 2, `mud_man` 2, `gargoyle`
1, `tvrdan` 1, `lookout` 1, `lynx` 1, `paymaster` 1, `kam` 1, `ogre` 1, `war_drummer` 1,
`fire_newt` 1, `tall_son` 1, `barrow_dead` 1, `bone_borer` 1, `marrow_worm` 1, `kamenjar_claw`
1, `kamenjar` 1, `basilisk` 1, `rune_cutter` 1, `outcast_leader` 1, `outcast_shot` 1,
`outcast_cutter` 1, `golem` 1.

BESTIARY.md posts a fire fiend at the Powder Mill once, if the Outcasts get their way. No
quest brings that about, so it has no post here. The goblins of the dusk patrol are the
riders, afoot: each stands up where its wolf is Rooted or falls (section 10).

### 4.2 The rows

These kinds have rows already and need only posts.

| Kind | Its row |
|---|---|
| `cutthroat` | built: `assets/content/creatures.toml` |
| `lookout` | SLICE-QUEENS-VALE.md 4 |
| `mud_man` | SLICE-QUEENS-VALE.md 4 |
| `bone_louse` | SLICE-QUEENS-VALE.md 4 |

34 new rows. Health and might are BESTIARY.md's. Attributes are free for a creature
(COMPANIONS.md 8.1) and follow the body: quick and thin for an infiltrator, heavy for what
holds ground. A model named here is a stand-in from the bodies that are built. The table wants
two weapon blows on every body, and four skills at most.

Where a row departs from its Fights line in BESTIARY.md:

- `goblin_slinger`: `kick` added as the second blow the table wants.
- `lynx`: `bite` added as the second blow the table wants.
- `paymaster`: `kick` added as the second blow the table wants.
- `war_drummer`: `kick` added as the second blow the table wants.
- `cave_folk`: `kick` added as the second blow the table wants.
- `gnome`: BESTIARY.md names no weapon blow: `electric_blow` is the nearest.
- `rune_cutter`: BESTIARY.md names no weapon blow: `ground_blow` is the nearest.
- `rune_cutter`: `kick` added as the second blow the table wants.
- `outcast_cutter`: BESTIARY.md names no weapon blow: `ground_blow` is the nearest.
- `outcast_cutter`: `kick` added as the second blow the table wants.

Two rows have no entry in BESTIARY.md. `kamenjar_claw` is the dragon's second body: BOSSES.md
has him as bodies of 6,000 and a row has one shape. `tall_son` is one of the people, the
fourth son of the tall family, and his bout is the Sparring Master's with other numbers.
The three Outcasts are rows of their own beside their kinds, since the kinds stand in the
galleries at a third of the strength: `outcast_leader`, `outcast_shot` and `outcast_cutter`
are the names of the trade that BOSSES.md gives whoever holds the hall next. Their health
adds to 3,400, which is rank VI together. `ogre` is Ogrim's row, as `kept` is Sadron's.
`tvrdan` is the king in his bout; the king who names the price is the person `mountain_king`
of section 7.

```toml
[[creature]]
key = "stone_elemental"
name = "Stone"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1500
might = 1.9
primary = "ground_blow"
secondary = "slam"
actives = ["quake", "earthshaker", "fortify"]
sight = 500
leash = 700
respawn_s = 600
# takes = { slash = 0, pierce = 0 }    # edges do nothing (section 10)
# weak_spot = { after = "slam", for_ms = 3000 }    # its heart-stone shows

[[creature]]
key = "gargoyle"
name = "Gargoyle"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["ground", "air"]
attributes = { str = 8, agi = 20, con = 7, int = 12, spr = 6 }
health = 1300
might = 2.0
primary = "claw"
secondary = "stone_throw"
actives = ["swoop", "fortify"]
sight = 700
leash = 500
still = true
respawn_s = 600
# perch = { takes = 0 }                # stone on its perch; flesh in the air and a while after (section 10)

[[creature]]
key = "dwarf_shot"
name = "Dwarf Shot"
model = "venomer"            # a stand-in until it has a look of its own
scale = 0.8
frame = "caster"
aspects = ["electric"]
attributes = { str = 6, agi = 8, con = 8, int = 18, spr = 14 }
health = 150
might = 1.0
primary = "musket"
secondary = "carbine"
guard = "brace"
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "tvrdan"
name = "Tvrdan"
model = "ironclad"            # a stand-in until it has a look of its own
scale = 0.8
frame = "colossus"
aspects = ["ground", "fire"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3000
might = 2.5
primary = "warhammer"
secondary = "hammer"
guard = "parry"
actives = ["charge"]
sight = 300
leash = 400
respawn_s = 5
# bout = { falls = 3 }                 # nobody dies; he does not strike one who is down (section 10)
# says = { warhammer = "Hammer, high." }    # he names each blow first

[[creature]]
key = "goblin_slinger"
name = "Goblin Slinger"
model = "venomer"            # a stand-in until it has a look of its own
scale = 0.6
frame = "caster"
aspects = ["air", "ground"]
attributes = { str = 6, agi = 8, con = 8, int = 16, spr = 12 }
health = 40
might = 1.0
primary = "stone_throw"
secondary = "kick"
actives = ["slip"]
sight = 900
leash = 300
respawn_s = 600
# yields = { when_down = "orc" }

[[creature]]
key = "orc"
name = "Orc"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 150
might = 1.0
primary = "axe"
secondary = "shield_bash"
actives = ["charge", "primal_rage"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "lynx"
name = "Lynx"
frame = "infiltrator"              # no model: four legs, a new rig (section 11)
aspects = ["air"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 100
might = 1.0
primary = "claw"
secondary = "bite"
actives = ["leap", "vanish"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "goblin"
name = "Goblin"
model = "yard_master"            # a stand-in until it has a look of its own
scale = 0.6
frame = "striker"
aspects = ["ground"]
attributes = { str = 12, agi = 12, con = 10, int = 6, spr = 6 }
health = 45
might = 1.0
primary = "thrust"
secondary = "kick"
sight = 500
leash = 800
respawn_s = 600
# yields = { when_down = "orc" }      # a five breaks when its driver falls (section 10)

[[creature]]
key = "wolf_rider"
name = "Wolf Rider"
frame = "striker"              # no model: four legs, rider, a new rig (section 11)
aspects = ["grass"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 160
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["leap", "trample"]
sight = 500
leash = 800
respawn_s = 600
# rider = "goblin"                    # the body on its back, thrown when the wolf is Rooted or falls (section 10)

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
key = "orc_archer"
name = "Orc Bowman"
model = "cutthroat"            # a stand-in until it has a look of its own
frame = "infiltrator"
aspects = ["air"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 110
might = 1.0
primary = "bow"
secondary = "volley"
actives = ["dash"]
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "troll"
name = "Troll"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["grass", "ground"]
attributes = { str = 19, agi = 6, con = 19, int = 4, spr = 6 }
health = 550
might = 1.4
primary = "fists"
secondary = "stone_throw"
actives = ["slam"]
sight = 500
leash = 1600
respawn_s = 600
# mends = { per_s = 20, unless = ["burn"] }    # section 10
# the long leash is for QH-T4: it is drawn down the road to the lime pit

[[creature]]
key = "kam"
name = "Kam"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["electric"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 350
might = 1.3
primary = "spark"
secondary = "mend"
actives = ["thunderbolt", "haste"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "ogre"
name = "Ogrim"
model = "warden"            # a stand-in until it has a look of its own
scale = 2.0
frame = "colossus"
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 1600
might = 2.0
stagger_threshold = 400
primary = "warhammer"
secondary = "stone_throw"
actives = ["slam", "stomp", "great_blow", "roar"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# goes_to = { at = 0.5, spot = "cauldron", does = "regen" }    # Supper (section 10)
# BESTIARY.md gives the kind `bellow`, which taunts: `roar` is the blow of the fight
[creature.loot]
components = 3
standard = ["core/iron", "frame/ash", "catalyst/basalt"]
top = ["core/steel", "frame/ironwood", "gem/garnet"]
coin = 2

[[creature]]
key = "war_drummer"
name = "War Drummer"
model = "venomer"            # a stand-in until it has a look of its own
frame = "caster"
aspects = ["air"]
attributes = { str = 6, agi = 8, con = 8, int = 18, spr = 14 }
health = 140
might = 1.0
primary = "staff"
secondary = "kick"
actives = ["tail_wind", "bellow"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "fire_newt"
name = "Fire Newt"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["fire"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 110
might = 1.0
primary = "bite"
secondary = "firebolt"
sight = 500
leash = 800
respawn_s = 600
# sleeps_when = ["chill"]             # and can be carried asleep (section 10)

[[creature]]
key = "tall_son"
name = "The Fourth Son"
model = "yard_master"            # a stand-in until it has a look of its own
holds = ""
scale = 1.25
frame = "striker"
aspects = []
attributes = { str = 15, agi = 15, con = 10, int = 6, spr = 6 }
health = 400
might = 1.3
primary = "fists"
secondary = "kick"
guard = "brace"
actives = ["charge"]
sight = 300
leash = 400
respawn_s = 5
# bout = { falls = 3 }                 # as Tvrdan: a bout, and nobody dies (section 10)

[[creature]]
key = "psoglav_digger"
name = "Psoglav Digger"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 13, agi = 13, con = 10, int = 6, spr = 6 }
health = 120
might = 1.0
primary = "mace"
secondary = "bite"
actives = ["murk"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "barrow_dead"
name = "Barrow-dead"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["water"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 200
might = 1.0
primary = "greatsword"
secondary = "chill_wave"
actives = ["overhead", "will_of_steel"]
sight = 500
leash = 800
still = true
respawn_s = 600
# wakes_on = "a taking"               # he lies still unless more than the tally is lifted (section 10)
# perch = { takes = 0 }                # on his slab nothing bites him (section 10)

[[creature]]
key = "bone_borer"
name = "Bone Borer"
frame = "striker"              # no model: serpent, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 200
might = 1.0
primary = "bite"
secondary = "ground_blow"
actives = ["burrow"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "rib_wasp"
name = "Rib Wasp"
frame = "infiltrator"              # no model: wings, a new rig (section 11)
aspects = ["air", "grass"]
attributes = { str = 8, agi = 17, con = 7, int = 9, spr = 6 }
health = 100
might = 1.0
primary = "venom_thorn"
secondary = "bite"
actives = ["dash"]
sight = 700
leash = 500
respawn_s = 600
# nest = { sends = 2, every_s = 20 }      # a nest that sends more until it is burned (section 10)

[[creature]]
key = "marrow_worm"
name = "Marrow Worm"
frame = "colossus"              # no model: serpent, a new rig (section 11)
aspects = ["water", "ground"]
attributes = { str = 19, agi = 6, con = 19, int = 4, spr = 6 }
health = 500
might = 1.4
primary = "bite"
secondary = "ground_blow"
actives = ["grasp", "murk"]
sight = 500
leash = 700
respawn_s = 600

[[creature]]
key = "kamenjar_claw"
name = "Kamenjar's Claw"
frame = "colossus"              # no model: a dragon's claw through a wall, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "claw"
secondary = "ground_blow"
actives = ["quake", "rockfall"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600

[[creature]]
key = "kamenjar"
name = "Kamenjar"
frame = "colossus"              # no model: a dragon's head through the ground, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 6000
might = 2.5
stagger_threshold = 600
primary = "bite"
secondary = "ground_blow"
actives = ["breath_ground", "rockfall", "quake"]
sight = 900
leash = 1100
still = true
boss = true
respawn_s = 3600
# yields = { at = 0.25 }               # a dragon is beaten, not killed (section 10)
# BOSSES.md gives a great dragon's top list only: the standard list here is a step below it
[creature.loot]
components = 4
standard = ["core/steel", "frame/ironwood", "catalyst/basalt", "gem/garnet"]
top = ["core/dragonbone", "frame/whalebone", "catalyst/basalt", "gem/opal"]   # core/giantbone once its row is in
coin = 5

[[creature]]
key = "kobold"
name = "Kobold"
model = "cutthroat"            # a stand-in until it has a look of its own
scale = 0.6
frame = "infiltrator"
aspects = ["ground"]
attributes = { str = 8, agi = 16, con = 7, int = 8, spr = 6 }
health = 45
might = 1.0
primary = "dagger"
secondary = "stone_throw"
sight = 700
leash = 500
respawn_s = 600

[[creature]]
key = "cave_folk"
name = "Cave-folk"
model = "yard_master"            # a stand-in until it has a look of its own
frame = "striker"
aspects = ["ground"]
attributes = { str = 12, agi = 12, con = 10, int = 6, spr = 6 }
health = 55
might = 1.0
primary = "thrust"
secondary = "kick"
guard = "brace"
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "gnome"
name = "Gnome"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
scale = 0.6
frame = "caster"
aspects = ["electric", "ground"]
attributes = { str = 6, agi = 8, con = 8, int = 17, spr = 13 }
health = 100
might = 1.0
primary = "electric_blow"
secondary = "pistol"
actives = ["slip", "quake"]
sight = 800
leash = 600
respawn_s = 600
# traps = "quake"                     # set beforehand, sprung by a foot (section 10)

[[creature]]
key = "basilisk"
name = "Basilisk"
frame = "striker"              # no model: four legs, a new rig (section 11)
aspects = ["ground"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 220
might = 1.0
primary = "bite"
secondary = "claw"
actives = ["tail_sweep", "stone_gaze"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "dwarf_outcast"
name = "Dwarf Outcast"
model = "yard_master"            # a stand-in until it has a look of its own
scale = 0.8
frame = "striker"
aspects = ["fire", "ground"]
attributes = { str = 14, agi = 14, con = 10, int = 6, spr = 6 }
health = 190
might = 1.0
primary = "axe"
secondary = "shield_bash"
actives = ["fortify", "fireball"]
sight = 500
leash = 800
respawn_s = 600

[[creature]]
key = "rune_cutter"
name = "Rune-cutter"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
scale = 0.8
frame = "caster"
aspects = ["ground"]
attributes = { str = 6, agi = 8, con = 8, int = 19, spr = 15 }
health = 400
might = 1.3
primary = "ground_blow"
secondary = "kick"
actives = ["seal_of_silence", "fortify", "quake"]
sight = 800
leash = 600
respawn_s = 600

[[creature]]
key = "outcast_leader"
name = "Dargan"
model = "yard_master"            # a stand-in until it has a look of its own
scale = 0.8
frame = "striker"
aspects = ["fire", "ground"]
attributes = { str = 17, agi = 17, con = 10, int = 6, spr = 6 }
health = 1400
might = 2.2
stagger_threshold = 400
primary = "axe"
secondary = "shield_bash"
actives = ["fortify", "keg"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# yields = { when_last = true }       # he is walked to the Door, or let go: QH-J2
# the kind throws `fireball`; Dargan, in a hall of kegs, does not
[creature.loot]
components = 4
standard = ["core/iron", "frame/ash", "catalyst/thunderstone", "gem/quartz"]
top = ["core/steel", "frame/ironwood", "catalyst/thunderstone", "gem/garnet"]
coin = 3

[[creature]]
key = "outcast_shot"
name = "Olovan"
model = "venomer"            # a stand-in until it has a look of its own
scale = 0.8
frame = "caster"
aspects = ["electric"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 900
might = 2.2
stagger_threshold = 400
primary = "musket"
secondary = "carbine"
guard = "brace"
actives = ["deadeye"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "outcast_cutter"
name = "Bakren"
model = "venomer"            # a stand-in until it has a look of its own
holds = ""
scale = 0.8
frame = "caster"
aspects = ["ground"]
attributes = { str = 6, agi = 8, con = 8, int = 20, spr = 17 }
health = 1100
might = 2.2
stagger_threshold = 400
primary = "ground_blow"
secondary = "kick"
actives = ["seal_of_silence", "fortify", "quake"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600

[[creature]]
key = "golem"
name = "Golem"
model = "warden"            # a stand-in until it has a look of its own
holds = ""
scale = 2.0
frame = "colossus"
aspects = ["ground"]
attributes = { str = 20, agi = 6, con = 20, int = 4, spr = 6 }
health = 3600
might = 2.2
stagger_threshold = 400
primary = "ground_blow"
secondary = "slam"
actives = ["earthshaker", "grasp", "quake", "fortify"]
sight = 900
leash = 1100
boss = true
respawn_s = 3600
# rises = { after_s = 6, unless_word = "rest" }    # blocks knocked off it walk back (section 10)
# takes = { slash = 0, pierce = 0 }    # heavy blows only
# goes_to = { every_s = 60, spot = "gallery_mouth", does = "shut" }    # Shut
[creature.loot]
components = 4
standard = ["core/bronze", "frame/ash", "catalyst/basalt", "gem/quartz"]
top = ["core/dragonbone", "frame/ironwood", "catalyst/basalt", "gem/garnet"]   # core/giantbone once its row is in
coin = 3
```

### 4.3 Their words

The lines and tips are BESTIARY.md's. Five are written here, since the row has no entry there
or is one body of several: `tall_son`, `kamenjar_claw`, `outcast_leader`, `outcast_shot`,
`outcast_cutter`.

```toml
[creature.stone_elemental]
name = "Stone"
a = "a thing of stone"
line = "A heap of quarry spoil with a shape and a grudge. Edges do nothing to it."
tip = "Only heavy blows count. After it slams, its heart-stone shows. Hit that."

[creature.gargoyle]
name = "Gargoyle"
a = "a gargoyle"
line = "Carved by dwarves to watch a door. It is stone until you have walked past."
tip = "On its perch it is stone. Strike it in the air, or just after it lands."

[creature.dwarf_shot]
name = "Dwarf Shot"
a = "a dwarf shot"
line = "A dwarf behind a thunder-pipe. One shot, a long time loading."
tip = "Wait for the shot behind stone. Then run at him while he loads."

[creature.tvrdan]
name = "Tvrdan"
a = "Tvrdan"
line = "The Mountain King. He was paid in a promise, and he has kept the receipt."
tip = "Three falls and the bout is his. He does not strike a man who is down."

[creature.goblin_slinger]
name = "Goblin Slinger"
a = "a goblin slinger"
line = "Slings stones from the rocks. Aims at the oxen first."
tip = "Do not stand in the open under them. Climb round and they scatter."

[creature.orc]
name = "Orc"
a = "an orc"
line = "A slave of the Templars once. He hates every human now, and bleeding makes it worse."
tip = "When he roars, give ground. The rage ends, and then he is open."

[creature.lynx]
name = "Lynx"
a = "a lynx"
line = "A big spotted cat that drops from the rocks on the last in line."
tip = "It will not fight in the open. Stand in the open and wait."

[creature.goblin]
name = "Goblin"
a = "a goblin"
line = "Small, many, and brave only while somebody bigger is watching."
tip = "Kill the one who drives them. The rest run."

[creature.wolf_rider]
name = "Wolf Rider"
a = "a wolf rider"
line = "A goblin on a war wolf. The wolf does the killing."
tip = "Root the wolf and the rider falls off. On foot it is only a goblin."

[creature.paymaster]
name = "Paymaster"
a = "a paymaster"
line = "Carries the foreign pay-chest. Men fight hard beside it."
tip = "Go for him and the chest. Unpaid men remember they have homes."

[creature.orc_archer]
name = "Orc Bowman"
a = "an orc bowman"
line = "A horn bow that outreaches yours. Backs away as fast as you come."
tip = "Do not chase in a straight line. Pin it between two of you."

[creature.troll]
name = "Troll"
a = "a troll"
line = "Its wounds close while you watch. It throws what it can lift."
tip = "Fire stops the healing. Keep it burning or start again."

[creature.kam]
name = "Kam"
a = "a kam"
line = "The host's spirit-man. Heals his own and calls thunder on you."
tip = "When he sits and sings he is out of his body. That is when to hit it."

[creature.ogre]
name = "Ogrim"
a = "Ogrim"
line = "A div of the short kin, four metres of him. Slow to turn, and hungry."
tip = "After the great blow his club sticks in the ground. Strike then, from behind."

[creature.war_drummer]
name = "War Drummer"
a = "a war drummer"
line = "Beats the pace for the rest. While he drums they do not tire."
tip = "Silence the drum first. Break his beat on the third stroke."

[creature.fire_newt]
name = "Fire Newt"
a = "a fire newt"
line = "Black and yellow, slow, hot to the touch. It comes out with the rain."
tip = "Do not strike it with your hands. Chill it and it sleeps."

[creature.tall_son]
name = "The Fourth Son"
a = "the fourth son"
line = "The fourth of nine. A head taller than you, and in no hurry."
tip = "Three falls end it, yours or his. Brace when he comes in low."

[creature.psoglav_digger]
name = "Psoglav Digger"
a = "a psoglav digger"
line = "A dog-head with a spade, down a hole in a graveyard."
tip = "Do not jump into the pit. It comes up loaded and slow. Wait at the edge."

[creature.barrow_dead]
name = "Barrow-dead"
a = "one of the barrow-dead"
line = "A chief who would not leave his mound. Cold comes off him like breath."
tip = "On his own slab nothing bites him. Knock him off it, then strike."

[creature.bone_borer]
name = "Bone Borer"
a = "a bone borer"
line = "A grub as long as a boat that eats tunnels in Giant bone."
tip = "It comes up under whoever stands still. Keep moving, and hit it as it turns."

[creature.rib_wasp]
name = "Rib Wasp"
a = "a rib wasp"
line = "A wasp as long as a hand, from a paper nest hung in a Giant's ribs."
tip = "Killing wasps does nothing. Smoke the nest, or burn it."

[creature.marrow_worm]
name = "Marrow Worm"
a = "a marrow worm"
line = "A pale worm in the marrow of a Giant's bone. It follows warmth."
tip = "Throw fire where you want it to go. It follows warmth, not you."

[creature.kamenjar_claw]
name = "Kamenjar's Claw"
a = "Kamenjar's claw"
line = "One claw of the stone dragon, through the wall. The rest of him is the hill."
tip = "When the foot lifts, step back. Beat the claw and the head comes up."

[creature.kamenjar]
name = "Kamenjar"
a = "Kamenjar"
line = "The stone dragon under the quarry. When he turns over, the hills move."
tip = "He is the cave you stand in. Fight what he sends up and let the rest sleep."

[creature.kobold]
name = "Kobold"
a = "a kobold"
line = "A miner's pest with a candle on its head. It knocks before the roof falls."
tip = "Put its candle out and it runs. It will not fight in the dark."

[creature.cave_folk]
name = "Cave-folk"
a = "one of the cave-folk"
line = "Eyeless and pale. It hears your heart from across the cave."
tip = "They hunt by sound. A thunderclap staggers every one that hears it."

[creature.gnome]
name = "Gnome"
a = "a gnome"
line = "A red cap, clever hands and a room full of things that go off."
tip = "Watch the ground, not him. Take the red cap and he gives up."

[creature.basilisk]
name = "Basilisk"
a = "a basilisk"
line = "A lizard the size of a calf. Its look turns the legs to stone."
tip = "Turn your back when it stares. Or meet the look with a raised shield."

[creature.dwarf_outcast]
name = "Dwarf Outcast"
a = "a dwarf outcast"
line = "A dwarf with no hall. He throws what powder he cannot sell."
tip = "When he lights a fuse both his hands are busy. That is your moment."

[creature.rune_cutter]
name = "Rune-cutter"
a = "a rune-cutter"
line = "Cuts strokes and notches in the ground. Each mark does one thing, for long."
tip = "Step off his marks or break them with a heavy blow. Then he is only a dwarf."

[creature.outcast_leader]
name = "Dargan"
a = "Dargan"
line = "He leads the three the king put out. He sells the thunder to anyone."
tip = "Keep him away from the kegs. Kick the lit one back, or leave its lane."

[creature.outcast_shot]
name = "Olovan"
a = "Olovan"
line = "The Outcasts' shot. His slow-match glows before he fires down a line."
tip = "Get behind a pillar when the match glows. Run at him while he loads."

[creature.outcast_cutter]
name = "Bakren"
a = "Bakren"
line = "The Outcasts' cutter. He cuts rings on the ground, and they silence you."
tip = "Step off his marks, or break one with a heavy blow on the ground."

[creature.golem]
name = "Golem"
a = "the Golem"
line = "A stone servant with a word in its mouth. It does what the word says."
tip = "Do not try to break it. Change the word."
```

## 5. The bosses

BOSSES.md has each fight. Here is each blow of it as something to build: what stands in for
it today, and what it waits for. A blow with nothing built behind it is a rule of section 10.

### 5.1 Ogrim

Rank V, for one or a few: `ogre` with a drummer and five goblins at his fire, one encounter.
He is the first div most characters meet, and the first boss of the land.

| Blow | Built as | Waits for |
|---|---|---|
| The Great Blow | `great_blow`: a long lift, a blow that cannot be parried, and two and a half seconds with the club in the ground | nothing |
| Goblin | `stone_throw`, and the five goblins already at the fire | a blow that leaves a body (section 10): the goblin he throws lands, and stands up with `fury` |
| Bellow | `roar` (section 6) | a guard that stops what an area does, if it does not already |
| Supper | nothing: he fights on | a spot a boss walks to (section 10), and a cauldron that can be tipped before the fight |

The drummer is `war_drummer`: `tail_wind` on the fire's goblins, and `interrupt =
"on_stagger"` is the beat that can be broken. QH-T3 has the drum silenced first, and that is
only the order of the kill.

### 5.2 The Outcasts

Rank VI together, for a few: three rows in one encounter, `outcasts`, which is how the table
says three bosses fight as one. The loot is on `outcast_leader`, who is the last to stand.

| Blow | Built as | Waits for |
|---|---|---|
| Shot | `deadeye` on `outcast_shot`, with `musket` and `carbine` between | the marked line, which is the client's; the pillars, which are the map's |
| Marks | `seal_of_silence` on `outcast_cutter`: an aimed ring that silences | a mark that a blow breaks (section 10): today the ring lasts its time |
| Keg | `keg` on `outcast_leader` (section 6) | a thing kicked back (section 10) |
| No fire here | nothing | fire that bursts a cloud (SLICE-QUEENS-VALE.md 10), with kegs for the cloud |

Dargan yields when he is the last: `yields`, as the robbers of the Vale do. Then he is the
person `dargan`, and QH-J2 is what is done with him.

### 5.3 The Golem

Rank VI, for several. It is not killed: it is Staggered, and a word is put in its mouth.

| Blow | Built as | Waits for |
|---|---|---|
| Slam | `earthshaker`, and `slam` between | nothing |
| Pin | `grasp` (SLICE-QUEENS-VALE.md 6) | a hold that only a stagger of the holder ends: today it runs its time |
| Shut | nothing: it stays in the fight | a spot a boss walks to (section 10): the gallery mouth, and the fight is lost there |

The word is the fight. A carried thing (SLICE-QUEENS-VALE.md 10) is brought down, and a hand
on a staggered body (section 10) puts it in. Until both exist the Golem `rises`, and nothing
ends it, so its post should stay empty.

### 5.4 Kamenjar

Rank VII, for many, a great dragon: two bodies of 6,000 that come in turn, `kamenjar_claw` and
then `kamenjar`, the head. The tail is never seen. He is beaten at a quarter and not killed,
and he does not wake at all for one who has done QH-T8.

| Blow | Built as | Waits for |
|---|---|---|
| Rockfall | `rockfall` (section 6), on both bodies | the several rings; a blow that leaves a body (section 10), for the stone elementals born of what falls |
| Breath | `breath_ground`: a marked cone that leaves you Slowed | the blindness, which is the client's, as with `murk` |
| Turning | nothing | a room that turns (section 10) |

The two stone elementals at the head's post stand in for what the rockfall should leave. The
head comes up when the claw is beaten: a post keyed to a clear (SLICE-QUEENS-VALE.md 10).

### 5.5 Tvrdan's bout

Rank VII, for one, and not a kill. No squad and no mender: that is the post's to enforce, as
the Sparring Ring does.

| Blow | Built as | Waits for |
|---|---|---|
| Hammer | `warhammer`, which can be parried, and `hammer` | a line said before a blow: he names each one (section 10) |
| Shoulder | `charge`: a run, a blow, and a knockdown on whoever it meets | a bout to falls (section 10): the knockdown is a fall, and three end it |

## 6. New abilities

11 new on this sheet. New rows go at the end of `abilities.toml`, since stored builds name
abilities by their place in it. All are `creature = true`: no player build can slot them.

| Key | Loads today | What today's row leaves out |
|---|---|---|
| `swoop` | yes | the mark where it lands, which is the client's |
| `trample` | yes | the lane drawn first, which is the client's |
| `thunderbolt` | yes | the jump to who stands close: today a wider strike that is weaker at its edge |
| `great_blow` | yes | nothing: the long recovery is the club in the ground |
| `roar` | yes | the brace: whether a guard stops what an area does is the engine's to say |
| `burrow` | yes | the time under: today it is gone and back in one step |
| `rockfall` | yes | the several rings: today one ring to a cast |
| `breath_ground` | yes | the cone drawn on the ground first, which is the client's |
| `tail_sweep` | yes | behind: today it sweeps all round |
| `stone_gaze` | yes | facing: today it holds whoever stands in the line, looking or not |
| `keg` | yes | the kick that sends it back (section 10) |

From earlier sheets, used here: `claw` (SLICE-QUEENS-VALE.md 6), `bite` (SLICE-QUEENS-VALE.md
6), `murk` (SLICE-QUEENS-VALE.md 6), `grasp` (SLICE-QUEENS-VALE.md 6).

`dragon_breath` is one name in BESTIARY.md and six rows on these sheets, since a row has one
element: `breath_ground` is Kamenjar's, and the other five come with their dragons.

```toml
# Up, and down on somebody: a leap that cannot be struck, then a rake all round where it
# lands. A mind reads the leap and uses it to close.
[[ability]]
key = "swoop"
name = "Swoop"
slot = "active"
creature = true
cooldown_ms = 9000
interrupt = "never"
[[ability.step]]
move_self = { leap = { forward = 520, up = 420 }, iframes_ms = 500 }
[[ability.step]]
at_ms = 700
melee_arc = { reach = 90, arc = 360, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 300, damage = { amount = 8, type = "slash", knockback = 260, stagger = 40 }, max_targets = 4, cleave_falloff = 0.8, parryable = false, hit_stop_ms = 40 }

# A run that does not stop on the first body: three blows along it, each a knockdown.
[[ability]]
key = "trample"
name = "Trample"
slot = "active"
creature = true
cooldown_ms = 12000
interrupt = "never"
[[ability.step]]
move_self = { charge = { speed = 800, duration_ms = 900, stop_on_hit = false } }
[[ability.step]]
at_ms = 250
melee_arc = { reach = 70, arc = 140, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 0, damage = { amount = 6, type = "blunt", knockback = 300, stagger = 50 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 20 }
[[ability.step]]
at_ms = 250
apply_status = { status = "knockdown", duration_ms = 1200, magnitude = 1, target = "hit" }
[[ability.step]]
at_ms = 550
melee_arc = { reach = 70, arc = 140, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 0, damage = { amount = 6, type = "blunt", knockback = 300, stagger = 50 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 20 }
[[ability.step]]
at_ms = 550
apply_status = { status = "knockdown", duration_ms = 1200, magnitude = 1, target = "hit" }
[[ability.step]]
at_ms = 850
melee_arc = { reach = 70, arc = 140, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 0, damage = { amount = 6, type = "blunt", knockback = 300, stagger = 50 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 20 }
[[ability.step]]
at_ms = 850
apply_status = { status = "knockdown", duration_ms = 1200, magnitude = 1, target = "hit" }

# A marked spot, a count of a second and a half, a heavy strike that Shocks.
[[ability]]
key = "thunderbolt"
name = "Thunderbolt"
slot = "active"
aspect = "electric"
creature = true
cooldown_ms = 14000
move_scale = 0.3
interrupt = "on_stagger"
[[ability.step]]
at_ms = 400
[ability.step.area_effect]
shape = { cylinder = { radius = 110, height = 256 } }
origin = { aim = 900 }
delay_ms = 1500
damage = { amount = 16, type = "electric", knockback = 120, stagger = 50 }
effects = [ { status = "shock", duration_ms = 3000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "linear"
max_targets = 6
requires_los = false
exclude_actor = true

# The club goes up in both hands, comes down, and sticks: the long recovery is the opening.
[[ability]]
key = "great_blow"
name = "Great Blow"
slot = "active"
creature = true
cooldown_ms = 14000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 150, arc = 50, half_height = 60, windup_ms = 1200, active_ms = 100, recovery_ms = 2500, damage = { amount = 30, type = "blunt", knockback = 400, stagger = 120 }, max_targets = 4, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 60 }

# A chest filled, and everyone round it is Staggered.
[[ability]]
key = "roar"
name = "Roar"
slot = "active"
creature = true
cooldown_ms = 18000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1200
[ability.step.area_effect]
shape = { cylinder = { radius = 300, height = 128 } }
origin = "self_feet"
damage = { amount = 2, type = "blunt", knockback = 0, stagger = 150 }
effects = [ { status = "stagger", duration_ms = 1500, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = false
exclude_actor = true

# Under, and up beneath somebody: a step that cannot be struck, then a blow all round that
# throws up whoever stood there.
[[ability]]
key = "burrow"
name = "Burrow"
slot = "active"
creature = true
cooldown_ms = 12000
interrupt = "never"
[[ability.step]]
move_self = { blink = { distance = 420 }, iframes_ms = 900 }
[[ability.step]]
at_ms = 900
melee_arc = { reach = 80, arc = 360, half_height = 48, windup_ms = 0, active_ms = 80, recovery_ms = 500, damage = { amount = 8, type = "pierce", knockback = 200, stagger = 40 }, max_targets = 4, cleave_falloff = 0.8, parryable = false, hit_stop_ms = 40 }
[[ability.step]]
at_ms = 900
apply_status = { status = "launched", duration_ms = 600, magnitude = 1, target = "hit" }

# Dust, a marked ring, a count, and the roof comes down in it.
[[ability]]
key = "rockfall"
name = "Rockfall"
slot = "active"
aspect = "ground"
creature = true
cooldown_ms = 9000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 600
[ability.step.area_effect]
shape = { cylinder = { radius = 140, height = 256 } }
origin = { aim = 900 }
delay_ms = 1800
damage = { amount = 18, type = "ground", knockback = 150, stagger = 60 }
effects = [ { status = "knockdown", duration_ms = 1000, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = true

# `dragon_breath` for a dragon of ground. A row has one element, so the six dragons have six rows.
[[ability]]
key = "breath_ground"
name = "Grit Breath"
slot = "active"
aspect = "ground"
creature = true
cooldown_ms = 15000
move_scale = 0.0
interrupt = "never"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 30 } }
origin = "self_feet"
damage = { amount = 14, type = "ground", knockback = 200, stagger = 40 }
effects = [ { status = "slow", duration_ms = 4000, magnitude = 0.5, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 12
requires_los = true
exclude_actor = true

# A wide sweep that knocks down.
[[ability]]
key = "tail_sweep"
name = "Tail Sweep"
slot = "active"
creature = true
cooldown_ms = 9000
move_scale = 0.2
interrupt = "never"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 130, arc = 360, half_height = 40, windup_ms = 500, active_ms = 100, recovery_ms = 400, damage = { amount = 9, type = "blunt", knockback = 320, stagger = 60 }, max_targets = 6, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 40 }
[[ability.step]]
at_ms = 500
apply_status = { status = "knockdown", duration_ms = 1200, magnitude = 1, target = "hit" }

# A long, narrow cone after a held look. Whoever is in it is Rooted long and Exposed.
[[ability]]
key = "stone_gaze"
name = "Stone Gaze"
slot = "active"
creature = true
cooldown_ms = 18000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 1500
[ability.step.area_effect]
shape = { cone = { length = 480, half_angle = 12 } }
origin = "self_feet"
effects = [
  { status = "root", duration_ms = 5000, magnitude = 0, max_stacks = 1, stacking = "refresh", target = "area" },
  { status = "expose", duration_ms = 5000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "area" },
]
falloff = "none"
max_targets = 6
requires_los = true
exclude_actor = true

# A lit keg rolled down a lane. It bursts on the first body it meets, or when the fuse ends.
[[ability]]
key = "keg"
name = "Keg"
slot = "active"
aspect = "fire"
creature = true
cooldown_ms = 16000
move_scale = 0.0
interrupt = "on_stagger"
[[ability.step]]
at_ms = 900
[ability.step.projectile]
speed = 260
gravity = 0
radius = 20
lifetime_ms = 2500
damage = { amount = 2, type = "blunt", knockback = 100, stagger = 20 }
spawn = { weapon = [16, 4, -2] }
spread = 0
[[ability.step.projectile.on_hit]]
[ability.step.projectile.on_hit.area]
shape = { sphere = { radius = 150 } }
origin = "impact"
damage = { amount = 22, type = "fire", knockback = 300, stagger = 80 }
effects = [ { status = "burn", duration_ms = 5000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "linear"
max_targets = 8
requires_los = true
exclude_actor = false
[[ability.step.projectile.on_expire]]
[ability.step.projectile.on_expire.area]
shape = { sphere = { radius = 150 } }
origin = "impact"
damage = { amount = 22, type = "fire", knockback = 300, stagger = 80 }
effects = [ { status = "burn", duration_ms = 5000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "linear"
max_targets = 8
requires_los = true
exclude_actor = false
```

### 6.1 Their words

```toml
[ability.swoop]
name = "Swoop"
line = "It leaves the ground and cannot be struck. It lands where the ground is marked."

[ability.trample]
name = "Trample"
line = "A run down a marked lane. It knocks down all in it. Leave the lane."

[ability.thunderbolt]
name = "Thunderbolt"
line = "A marked spot, a count, a heavy strike. It jumps to who stands close."

[ability.great_blow]
name = "Great Blow"
line = "The club goes up in both hands. Step aside. It sticks, and that is your opening."

[ability.roar]
name = "Roar"
line = "It fills its chest. Brace, or be staggered."

[ability.burrow]
name = "Burrow"
line = "It goes under and comes up where the ground is marked. Move off the mark."

[ability.rockfall]
name = "Rockfall"
line = "Dust runs down the walls and rings are marked. Get out of the rings."

[ability.breath_ground]
name = "Grit Breath"
line = "A cone of grit, marked first. It leaves you slow and half blind."

[ability.tail_sweep]
name = "Tail Sweep"
line = "The tail coils, then sweeps. Whoever stands behind is knocked down."

[ability.stone_gaze]
name = "Stone Gaze"
line = "A held look down a marked line. Face it and you are stone. Look away."

[ability.keg]
name = "Keg"
line = "A lit keg rolled down a marked lane. Kick it back, or leave the lane."
```

## 7. People

Each is a creature row with `npc = true`, as the smith is: it cannot be hurt, and `E` speaks
to it. `role` is the person's key in the words table. The models are stand-ins from the
townspeople that are built.

| Person | Row | Stands at | In PEOPLE.md |
|---|---|---|---|
| Hvalimir | `hvalimir` | Klesari | 2. Pomer: the twelve kindreds |
| Kosmat | `kosmat` | Klesari | 7. Quarry Hills |
| Dragoslav | `dragoslav` | Cart Road | 7. Quarry Hills |
| Tral | `tral` | Klesari | 7. Quarry Hills |
| Tvrdan | `mountain_king` | Tvrdan's Hall | 7. Quarry Hills |
| Gvozden | `gvozden` | Dwarf Door | 7. Quarry Hills |
| Mlat | `mlat` | Powder Mill | 7. Quarry Hills |
| Mrva | `mrva` | Powder Mill | 7. Quarry Hills |
| Stanislav | `stanislav` | Highland Farm | 7. Quarry Hills |
| Draga | `draga` | Red Cut | 7. Quarry Hills |
| Kremen | `kremen` | Lowest Stair | 4. Pomer: envoys and strangers |
| Dargan | `dargan` | Powder Hall | BOSSES.md 3, the Outcasts |

Hvalimir's hall is in Pomer (PEOPLE.md 2) and QH-S1 is given in Klesari: a row stands in
one place, so he is in Klesari here, and SLICE-POMER.md says when he is at home. Kremen is
PEOPLE.md 4's and stands in Pomer. Dargan has no entry in PEOPLE.md: he is `outcast_leader`
until he yields, and this row after, for QH-J2. Tvrdan is two rows, as the miller of the
Vale is: `mountain_king` to speak to and `tvrdan` for the bout.

```toml
[[creature]]
key = "hvalimir"
name = "Hvalimir"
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
role = "hvalimir"

[[creature]]
key = "kosmat"
name = "Kosmat"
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
role = "kosmat"

[[creature]]
key = "dragoslav"
name = "Dragoslav"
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
role = "dragoslav"

[[creature]]
key = "tral"
name = "Tral"
holds = ""
frame = "striker"              # no model: an orc's head on a built body (section 11)
aspects = []
attributes = { str = 5, agi = 5, con = 5, int = 5, spr = 5 }
health = 100
primary = "fists"
secondary = "kick"
sight = 0
leash = 0
still = true
npc = true
role = "tral"

[[creature]]
key = "mountain_king"
name = "Tvrdan"
model = "weaponsmith"
scale = 0.8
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
role = "mountain_king"

[[creature]]
key = "gvozden"
name = "Gvozden"
model = "smith"
scale = 0.8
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
role = "gvozden"

[[creature]]
key = "mlat"
name = "Mlat"
model = "keeper"
scale = 0.8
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
role = "mlat"

[[creature]]
key = "mrva"
name = "Mrva"
model = "outfitter"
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
role = "mrva"

[[creature]]
key = "stanislav"
name = "Stanislav"
model = "quartermaster"
scale = 1.2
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
role = "stanislav"

[[creature]]
key = "draga"
name = "Draga"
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
role = "draga"

[[creature]]
key = "kremen"
name = "Kremen"
model = "weaponsmith"
scale = 0.8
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
role = "kremen"

[[creature]]
key = "dargan"
name = "Dargan"
model = "smith"
scale = 0.8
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
role = "dargan"
```

### 7.1 Their words

`hello` is each one's first line in PEOPLE.md, or in BOSSES.md for one who is not there.

```toml
[person.hvalimir]
name = "Hvalimir"
a = "Hvalimir"
line = "Head of the Subici, zupan of the Quarry Hills. He wants the carts moving."
hello = "Stone is coin. The ridge is costing me forty carts a month."
prompt = "Talk to Hvalimir"

[person.kosmat]
name = "Kosmat"
a = "Kosmat"
line = "Master cutter of Klesari. He wants eleven men dug out of a spoil heap."
hello = "Eleven of mine are under that heap. Dig them out and it will lie down."
prompt = "Talk to Kosmat"

[person.dragoslav]
name = "Dragoslav"
a = "Dragoslav"
line = "A carter on the cart road, beside a dead ox."
hello = "They do not aim at me. They aim at the ox. A cart with no ox is a pile of stone."
prompt = "Talk to Dragoslav"

[person.tral]
name = "Tral"
a = "Tral"
line = "An orc who left the Horde. He sharpens the cutters' tools, outside the fence."
hello = "I left. That is all. I did not come over to you. I only left."
prompt = "Talk to Tral"

[person.mountain_king]
name = "Tvrdan"
a = "Tvrdan"
line = "The Mountain King. He holds a stone of the people as a pledge."
hello = "The price is the promise. It was a small one. That is why it galls."
prompt = "Talk to Tvrdan"

[person.gvozden]
name = "Gvozden"
a = "Gvozden"
line = "The trader at the Dwarf Door. Fixed prices, and bare faces only."
hello = "We do not sell to a face we cannot see. That rule lost us customers this winter."
prompt = "Talk to Gvozden"

[person.mlat]
name = "Mlat"
a = "Mlat"
line = "The powder-master. He proves every pipe before it is sold."
hello = "Three shots before it is sold. If it bursts, it bursts on me."
prompt = "Talk to Mlat"

[person.mrva]
name = "Mrva"
a = "Mrva"
line = "A gnome in the walls of the mill's sheds. Red cap, clever hands."
hello = "Give it back. I will tell you where there is gold. I did not say whose."
prompt = "Talk to Mrva"

[person.stanislav]
name = "Stanislav"
a = "Stanislav"
line = "Head of a tall family. The village calls them the divs' children."
hello = "My grandfather was a head taller than your door. We are sworn like you. Ask the stone."
prompt = "Talk to Stanislav"

[person.draga]
name = "Draga"
a = "Draga"
line = "A bone-digger at the rib. She works the marrow gallery with four others."
hello = "We do not take from the head. Nobody made that rule. Nobody breaks it."
prompt = "Talk to Draga"

[person.kremen]
name = "Kremen"
a = "Kremen"
line = "A dwarf, master of the footing gang. He has an opinion of every wall in Pomer."
hello = "The low course was here before your city, and before the empire's."
prompt = "Talk to Kremen"

[person.dargan]
name = "Dargan"
a = "Dargan"
line = "He led the three the king put out of his hall. He has yielded."
hello = "He keeps the thunder for a kingdom that never paid for seven stones."
prompt = "Hear Dargan out"
```

## 8. Quests

The row is the one SLICE-QUEENS-VALE.md 8 proposes: `quests.toml`, one `[[quest]]` a row.

### 8.1 The graph

GRAPH.md has the whole of it. These are its rows for the 21 quests of this sheet. A need or
an opening in another land is named with its land.

| Quest | Giver | Needs | Opens |
|---|---|---|---|
| PM-B6 Brute: tall family | `stanislav` | PM-B5 (Pomer) | PM-B21 (The Unsworn Shore), QH-T7 |
| QH-S1 The knock at the Door | `hvalimir` | the kobolds' knock (QV-T6), or three days at the market with a bare face | QH-S2, QH-J3 |
| QH-S2 The Seven's half | `mountain_king` | QH-S1 | QH-S3 |
| QH-S3 A mark beside the knot | `kremen` | QH-S2; the king's leave | QH-S4, PM-F1 (Pomer) |
| QH-S4 A place at table | `kremen` | QH-S3 | QH-S5 |
| QH-S5 The word rest | `mountain_king` | QH-S4 | QH-S6 |
| QH-S6 The stone comes home | `mountain_king` | QH-S5 | QH-J1, QH-J2 |
| QH-J1 Three shots | `mlat` | QH-S6 | GV-R2 (Gvozd) |
| QH-J2 Dargan's hearing | `dargan` | the Outcasts put down | none |
| QH-J3 To three falls | `mountain_king` | QH-S1; alone | QH-J2 |
| QH-T1 Eleven under the heap | `kosmat` | nothing | QH-F1, QH-T8 |
| QH-T2 They aim at the ox | `dragoslav` | nothing | QH-T3 |
| QH-T3 Where the drummer stands | `tral` | nothing | PB-K1 (Perun's Brow) |
| QH-T4 Lime | `mlat` | nothing | none |
| QH-T5 The worst place | `mlat` | nothing | none |
| QH-T6 A better question | `mrva` | nothing | QH-S5 |
| QH-T7 Nine sons | `stanislav` | nothing | GV-R2 (Gvozd) |
| QH-T8 Quiet | `kosmat` | nothing | none |
| QH-F1 Where the quarry stops | `draga` | nothing | QH-F2 |
| QH-F2 Not from the head | `draga` | QH-F1 | QH-F3 |
| QH-F3 Courses | `gvozden` | QH-F2 | QV-F4 (Monastery Valley) |

PM-B6 is a Brute's second step and is done here (GRAPH.md 3). QH-S3 and QH-S4 are given in
Pomer. QH-F3 ends in the Vale, with brother Krsevan, whose row is on
SLICE-QUEENS-VALE-REST.md.

### 8.2 The rows

`needs` is a list of lists: every inner list must be met, by any one of its quests. `opens` is
the quest's own Next line (GRAPH.md 1): where it leads on. It holds nothing shut. A line that
begins `# also:` is a gate no quest gives, in GRAPH.md's words. `reward.coin` is silver and is
the most the quest can pay.

```toml
[[quest]]
key = "pm_b6"
giver = "stanislav"
place = "highland_farm"
kinds = ["fight"]
needs = [["pm_b5"]]
opens = ["pm_b21", "qh_t7"]
reward = { coin = 0 }

[[quest]]
key = "qh_s1"
giver = "hvalimir"
place = "klesari"
kinds = ["bargain"]
needs = []
opens = ["qh_s2", "qh_j3"]
# also: the kobolds' knock (QV-T6), or three days at the market with a bare face
reward = { coin = 0 }

[[quest]]
key = "qh_s2"
giver = "mountain_king"
place = "tvrdans_hall"
kinds = ["find", "promise"]
needs = [["qh_s1"]]
opens = ["qh_s3"]
reward = { coin = 0 }

[[quest]]
key = "qh_s3"
giver = "kremen"
place = "lowest_stair"
kinds = ["bargain"]
needs = [["qh_s2"]]
opens = ["qh_s4", "pm_f1"]
# also: the king's leave
reward = { coin = 0 }

[[quest]]
key = "qh_s4"
giver = "kremen"
place = "lowest_stair"
kinds = ["carry"]
needs = [["qh_s3"]]
opens = ["qh_s5"]
reward = { coin = 0 }

[[quest]]
key = "qh_s5"
giver = "mountain_king"
place = "tvrdans_hall"
kinds = ["fight"]
needs = [["qh_s4"]]
opens = ["qh_s6"]
reward = { coin = 0 }

[[quest]]
key = "qh_s6"
giver = "mountain_king"
place = "dwarf_door"
kinds = ["escort"]
needs = [["qh_s5"]]
opens = ["qh_j1", "qh_j2"]
reward = { coin = 0 }

[[quest]]
key = "qh_j1"
giver = "mlat"
place = "powder_mill"
kinds = ["learn", "carry"]
needs = [["qh_s6"]]
opens = ["gv_r2"]
reward = { coin = 0 }

[[quest]]
key = "qh_j2"
giver = "dargan"
place = "powder_hall"
kinds = ["escort", "choose"]
needs = []
opens = []
# also: the Outcasts put down
reward = { coin = 0 }

[[quest]]
key = "qh_j3"
giver = "mountain_king"
place = "tvrdans_hall"
kinds = ["fight"]
needs = [["qh_s1"]]
opens = ["qh_j2"]
# also: alone
reward = { coin = 0 }

[[quest]]
key = "qh_t1"
giver = "kosmat"
place = "klesari"
kinds = ["hold"]
needs = []
opens = ["qh_f1", "qh_t8"]
reward = { coin = 0 }

[[quest]]
key = "qh_t2"
giver = "dragoslav"
place = "cart_road"
kinds = ["escort"]
needs = []
opens = ["qh_t3"]
reward = { coin = 1 }

[[quest]]
key = "qh_t3"
giver = "tral"
place = "klesari"
kinds = ["hear", "fight"]
needs = []
opens = ["pb_k1"]
reward = { coin = 0 }

[[quest]]
key = "qh_t4"
giver = "mlat"
place = "powder_mill"
kinds = ["learn"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "qh_t5"
giver = "mlat"
place = "powder_mill"
kinds = ["carry"]
needs = []
opens = []
reward = { coin = 1 }

[[quest]]
key = "qh_t6"
giver = "mrva"
place = "powder_mill"
kinds = ["bargain", "choose"]
needs = []
opens = ["qh_s5"]
reward = { coin = 0 }

[[quest]]
key = "qh_t7"
giver = "stanislav"
place = "highland_farm"
kinds = ["hear", "choose"]
needs = []
opens = ["gv_r2"]
reward = { coin = 0 }

[[quest]]
key = "qh_t8"
giver = "kosmat"
place = "klesari"
kinds = ["find", "bargain"]
needs = []
opens = []
reward = { coin = 0 }

[[quest]]
key = "qh_f1"
giver = "draga"
place = "red_cut"
kinds = ["learn"]
needs = []
opens = ["qh_f2"]
reward = { coin = 0 }

[[quest]]
key = "qh_f2"
giver = "draga"
place = "red_cut"
kinds = ["find", "bargain"]
needs = [["qh_f1"]]
opens = ["qh_f3"]
reward = { coin = 0 }

[[quest]]
key = "qh_f3"
giver = "gvozden"
place = "under_quarry"
kinds = ["carry"]
needs = [["qh_f2"]]
opens = ["qv_f4"]
reward = { coin = 0 }
```

### 8.3 Their words

The `quest` family of SLICE-QUEENS-VALE.md 8.3. The strings are QUESTS.md's, unchanged.

```toml
[quest.pm_b6]
name = "Brute: tall family"
do = "Wrestle a son of the tall family to three falls"
said = "My grandfather was a head taller than your door. Let us see what yours was."
said_done = "Down twice, up three times. You are one of ours, or near enough."

[quest.qh_s1]
name = "The knock at the Door"
do = "Get a hearing from the Mountain King"
said = "They took the stone forty years back and will not say why. Ask. I am tired of asking."
said_done = "We cut seven stones. Ask any child of yours who made them. Go on. Ask."

[quest.qh_s2]
name = "The Seven's half"
do = "Bring the people's half of the tally from the barrow"
said = "Your half is in the ground with the man who made the promise. Fetch it. Read it."
said_done = "Three notches. A mark, a line and a place at table. That was all we asked."

[quest.qh_s3]
name = "A mark beside the knot"
do = "Have the makers' mark cut on the first stone"
said = "Five strokes and two notches. Not deep. It is a name, not a boast."
said_done = "There. Forty years of my king's temper, and it took a morning."

[quest.qh_s4]
name = "A place at table"
do = "Ask a dwarf to the next feast kept at a stone"
said = "Nobody has asked us to anything in five hundred years. Ask. See what happens."
said_done = "One of us will come. He will not enjoy it. He will come every year."

[quest.qh_s5]
name = "The word rest"
do = "Close the Under-Quarry with the dwarves' own word"
said = "It was told to guard. Nobody told it to stop. That word is ours to give."
said_done = "It sat down? Then wall it in. Let it rest where it sits."

[quest.qh_s6]
name = "The stone comes home"
do = "Bring Klukas's stone back to the Lying Columns"
said = "The price is paid. Take your stone. Mind the ox."
said_done = "It is where it stood. And it has our name on it now, which it should always have had."

[quest.qh_j1]
name = "Three shots"
do = "Stand the proving of a pipe and carry it to the king"
said = "Three shots before it is sold. If it bursts, it bursts on me. Stand there."
said_done = "Tell your king it will not burst. Tell him I said three."

[quest.qh_j2]
name = "Dargan's hearing"
do = "Decide whether Dargan goes before his king"
said = "I sold powder to anybody. I know what I am. Take me in or turn your back."
said_done = "He came back on his own feet? Then I must hear him. Curse you for it."

[quest.qh_j3]
name = "To three falls"
do = "Stand a bout of three falls with the Mountain King"
said = "Too high, you say. Say it with your feet, then. I will name each blow."
said_done = "Nothing off the price. It was never coin. Sit down and drink with me."

[quest.qh_t1]
name = "Eleven under the heap"
do = "Hold the thing on the spoil heap while the cutters dig"
said = "Eleven of mine are under that heap. Dig them out and it will lie down."
said_done = "Eleven graves. It has not moved since. It only wanted them out."

[quest.qh_t2]
name = "They aim at the ox"
do = "Walk the cart from Klesari to the turn"
said = "They do not aim at me. They aim at the ox. Walk on her left."
said_done = "Forty-one. Let him count that from his stocks."

[quest.qh_t3]
name = "Where the drummer stands"
do = "Silence the drum of the Ridge Camp before the fight"
said = "Do not ask me to fight them. Ask me where the drummer stands."
said_done = "It is quiet up there. I should be glad. I am something."

[quest.qh_t4]
name = "Lime"
do = "Get the troll out from under the powder-master's bridge"
said = "Burn it, they say. Here? Find me a fire that is not a fire."
said_done = "Lime. I should have thought of lime. I am ashamed, a little."

[quest.qh_t5]
name = "The worst place"
do = "Carry the fire newt off the powder-master's woodpile"
said = "Of every woodpile in the kingdom. Do not hit it. Do not even frown at it."
said_done = "In the kiln? It will be happy there. So am I. Sit, your hands are shaking."

[quest.qh_t6]
name = "A better question"
do = "Trade the gnome's cap for one true answer"
said = "Give it back. I will tell you where there is gold. I did not say whose."
said_done = "True, every word. You should have asked a better question. Or you did."

[quest.qh_t7]
name = "Nine sons"
do = "Stand surety for the tall family at Klesari's moot"
said = "They sell us no bread and call us short kin. Then they want our sons. Speak for us."
said_done = "Sworn like you. I said so. Now the stone has heard somebody else say it."

[quest.qh_t8]
name = "Quiet"
do = "Find the powder-master a proving ground off the ribs"
said = "The hills move each time he proves a pipe. Something under us is keeping count."
said_done = "Wedges and water, as my grandfather split it. Slower. The hills have not moved since."

[quest.qh_f1]
name = "Where the quarry stops"
do = "Walk the diggers' gallery to the rib and back"
said = "When we reach a rib, the cutters stop and we begin. Keep your feet moving."
said_done = "That is one rib. There are twenty-four. We have not gone looking for the rest."

[quest.qh_f2]
name = "Not from the head"
do = "Bring back the new digger from the upper gallery"
said = "We do not take from the head. Nobody made that rule. He is breaking it now."
said_done = "Back in the jaw. Do not ask me why it matters. I dig bone. I do not dig for reasons."

[quest.qh_f3]
name = "Courses"
do = "Take the dwarves' count of the red earth to the monk"
said = "Four hundred courses of mud, laid in one season. I have never seen such a mason."
said_done = "The dwarf says one season. One. Write that down. No, I will."
```

## 9. Materials

None is new. The Golem's and Kamenjar's top core is `core/giantbone`, whose row is
SLICE-QUEENS-VALE.md 9. Until that row is in `items.toml` their lists name dragonbone, as the
Seal's does.

## 10. What rows cannot say

New on this sheet. Each has the smallest form that would do, and what the land is without it.

| What | Where this land needs it | Smallest form | Without it |
|---|---|---|---|
| A bout to falls | Tvrdan's bout (QH-J3); the fourth son (PM-B6) | the Sparring Ring's rule with a count on the post: `bout = { falls = 3 }`; a knockdown is a fall, nobody dies, and a body that is down is not struck | a fight to the death with a king, and with a farmer's son |
| A spot a boss walks to | Ogrim's Supper; the Golem's Shut | a creature field: `goes_to = { at or every_s, spot, does }`, and a body in its way that staggers it stops the walk | Ogrim never eats, and the Golem never shuts the gallery |
| A hand on a staggered body | the Golem's word (QH-S5) | a held `E` on a creature while it is Staggered, for whoever carries the thing | the Golem cannot be ended |
| `mends` | the troll (QH-T4) | a creature field: `mends = { per_s, unless = [statuses] }` | a big body with no answer to find |
| Blows that do not count | the stone elemental (QH-T1); the Golem | a creature field: `takes = { slash = 0, pierce = 0 }`, and `weak_spot` for the heart-stone that shows after a slam | they are only big |
| A count to hold through | QH-T1: the heap, while the cutters dig | a quest step: hold an encounter for a time, with nobody of it dead | the stone elemental is killed, which is not the quest |
| A cart that is walked | QH-T2; QH-S6, with the stone on it | a body that keeps to a path while its escort is near, and a mind that prefers it: the slingers stone the ox | the escort is a walk |
| A blow that leaves a body | Ogrim's Goblin; what Kamenjar's rockfall leaves | a trigger: `on_hit = [ { creature = "goblin" } ]`, standing up at the impact | the goblins and the elementals are there from the start |
| Two bodies that part | `wolf_rider` | a creature field: `rider = "goblin"`, a second body that stands up when the first is Rooted or falls | a wolf with a name |
| A perch | `gargoyle`; `barrow_dead` on his slab | a creature field: `perch = { takes = 0 }` while it stands on its post; off it, or knocked off it, it is flesh | the gargoyle is a flyer and the chief is a swordsman |
| A taking that wakes | the Nameless Barrow (QH-S2) | a thing on the map whose taking turns a post on whoever took it: `wakes_on` | the chief fights everybody, or nobody |
| One that sleeps | the fire newt (QH-T5) | a creature field: `sleeps_when = [statuses]`; asleep, it is a thing carried | the newt is killed on a woodpile beside the powder |
| Ground that does something | the lime pit (QH-T4); the kegs | a volume on the map with a status in it | the troll has to be burned by hand |
| A trap | the gnomes' ground | an area that waits for a foot: `traps = "quake"` | a gnome throws what he should have laid |
| A mark that a blow breaks | Bakren's Marks | an area with health, which a heavy blow on the ground ends | the ring is waited out |
| A thing kicked back | Dargan's Keg | a projectile that a kick turns round | the lane is left, always |
| A room that turns | Kamenjar's Turning | a step that strikes a named volume of the map after a count: half the cave | he is two bodies in a cave |
| A nest | `rib_wasp` | a thing on the map that sends more of a kind until it is burned | four wasps |
| A bare face | the Dwarf Door: QH-S1, and Gvozden's trade | a giver that reads one slot of what a character wears | the Door trades with anybody |
| A line said before a blow | Tvrdan's bout | a string on an ability step, said by the body that makes it: `says` | he fights like anything else |

From earlier sheets, needed here too.

| What | First on | Where this land needs it |
|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md 10 | everything here |
| A deed on the books | SLICE-QUEENS-VALE.md 10 | everything here |
| People who talk | SLICE-QUEENS-VALE.md 10 | everything here |
| `rises` | SLICE-QUEENS-VALE.md 10 | the Golem, until its word is changed; `mud_man` |
| A choice kept | SLICE-QUEENS-VALE.md 10 | Dargan (QH-J2); what the gnome is asked (QH-T6); the oath at the moot (QH-T7); whose silver pays the digger (QH-F2) |
| A thing carried | SLICE-QUEENS-VALE.md 10 | the tally (QH-S2); the asking (QH-S4); the word (QH-S5); the pipe (QH-J1); the last man (QH-T1); the newt (QH-T5); the count and the dripstone (QH-F3) |
| Night, or a step | SLICE-QUEENS-VALE.md 10 | the dusk patrol; the stone at the Lying Columns after QH-S6; Kamenjar, who does not wake after QH-T8; the marrow worm |
| `call` | SLICE-QUEENS-VALE.md 10 | the lookout on the columns; the fires of the Ridge Camp |
| A way that opens on a clear | SLICE-QUEENS-VALE.md 10 | Kamenjar's head after his claw; the breach walled after the Golem |
| Enemies that yield | SLICE-QUEENS-VALE.md 10 | Dargan; Kamenjar at a quarter; a five of goblins when its orc falls; the hirelings, when the pay-chest is overturned |
| One who does not strike first | SLICE-QUEENS-VALE.md 10 | the shots behind the Door; the gargoyle; the chief on his slab; the newt |
| Fire that bursts a cloud | SLICE-QUEENS-VALE.md 10 | the kegs of the Powder Hall; the mill |
| One that follows a light | SLICE-QUEENS-VALE.md 10 | the diggers' gallery, behind Draga's lamp (QH-F1) |
| A louse that holds on | SLICE-QUEENS-VALE.md 10 | `bone_louse` by the rib |

A bout to falls is the cheapest of the new ones, since the Sparring Ring is most of it, and
it gives the land its king. A spot a boss walks to and a hand on a staggered body together
make the Golem, and with it the stone.

## 11. New looks and things

| What | For | Stands in until then |
|---|---|---|
| A big body | `stone_elemental`, `troll`, `ogre`, `golem` | a built body, drawn to scale |
| A flyer that lands | `gargoyle`, `rib_wasp` | the body's own mannequin |
| A small body | `goblin_slinger`, `goblin`, `kobold`, `gnome` | a built body, drawn to scale |
| The four-legged rig | `lynx`, `wolf_rider`, `fire_newt`, `basilisk` | the body's own mannequin |
| A rider that comes off | `wolf_rider` | the body's own mannequin |
| A body with no legs | `bone_borer`, `marrow_worm` | the body's own mannequin |
| A dragon in parts: a claw through a wall, a head through the ground | `kamenjar_claw`, `kamenjar` | nothing: it needs it |
| 16 looks on built rigs | `dwarf_shot`, `tvrdan`, `orc`, `paymaster`, `orc_archer`, `kam`, `war_drummer`, `tall_son`, `psoglav_digger`, `barrow_dead`, `cave_folk`, `dwarf_outcast`, `rune_cutter`, `outcast_leader`, `outcast_shot`, `outcast_cutter` | the built bodies named in the rows |
| 12 faces | the people | the six townspeople that are built |
| Props | a cauldron, a kettle drum, kegs, a lead slip, a split tally stick, an ox and cart, a red cap, a wet sack | none |
| The map | a village, a road under a ridge, a camp, a mill and its bridge, a door in a cliff, a barrow, a cut into red earth, three depths of gallery | the Main Quarry and the North Road, which are built |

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

| File | What | Why |
|---|---|---|
| BESTIARY.md | twelve entries. A second element for four: `goblin_slinger`, `imp`, `gnome`, `pale_archer`. `homunculus` is fire or water by its flask, and `lizard_skulker` grass and air, as the venomer's blows want. One ability changed in six: `scraper`, `barrow_dead`, `cave_stalker`, `lizard_spear`, `marsh_wyvern`, `sea_witch` | the loader refuses a body that holds an ability of an element it has not got. Writing rows found it; the second round's check did not look |
| SLICE-QUEENS-VALE.md | the proposed limit of a quest's name is 34, not 28 | four titles are longer than 28, and the longest is 33 |

The Vale's own sheet is its smallest set. Six of its quests (QV-T2, QV-T4, QV-T5, QV-T6,
QV-F2, QV-F4), four body steps done there (PM-B2, PM-B7, PM-B8, PM-B10) and five of its
people are on SLICE-QUEENS-VALE-REST.md.
