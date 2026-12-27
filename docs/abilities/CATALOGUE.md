# The catalogue of new abilities: a spell book for this game

Draft A3 of team Abilities (designer seat), 2026-12-24, read against `main` at `01c8fb99`.
**Proposed, not decided.** Nothing here is built; no row is in the repository. Every number
is proposed and is tuned at the dummy and in the arena before it ships (MATRIX.md 9.1).

Josip asked for new abilities in the spirit of the spell books of Heroes of Might and Magic
III and IV: schools, a ladder from small to great, blessings and curses as pairs, forms for
one target and for many, the ground as a tool. This page finds the holes in today's 97
abilities (section 1), says what a spell book is in this game's own terms (section 2),
writes each proposed ability as it would stand in `assets/content/abilities.toml`
(section 3), picks a first batch of thirteen and says how each is tested against the arena
(section 4), and lists what was left out and why (section 5).

How to read an entry: each has a table (what it is for, school and rung, who holds it and in
which cell, cost and timing, its words for `assets/words/en.toml`, and whether it is data
only), its row in TOML, its look and sound beat by beat by `IDENTITY.md`, what counters it,
and where the idea also exists. **Data only** means the row alone does it: appended at the
end of the table, read by today's code, no existing number moved. **Needs P1/P2/P3** means
the row is data but a kit rule must change first for it to be reached (section 2.5: Josip's
decision). **Needs code** means a seventh verb, a twenty-first status or a new parameter
(section 3.8).

Every look and sound below is written in the vocabulary of `IDENTITY.md` and uses only the
family patches it plans (`patch_budget.py`): **no entry asks for a patch of its own**. The
looks wait for the standard's machinery like every row of today (A1's packages P8 effect
recipes, P9 true-shape telegraphs, P12 status marks); a new row costs no work there beyond
naming its recipe.

---

## 1. The holes

What exists, counted from `abilities.toml` with the team's `gamedata.py` and `holders.py`
(the kit rules of `worn.rs` and `build.rs` reproduced, read-only). "Player-held" leaves out
the four creature rows (Maul, Quake, Drill Swing, Venom Thorn) and the retired Backstab:
**92 rows**. A row's school is its `aspect` when it has one, else the kind of its packets,
else "plain" (no element and no damage).

### 1.1 By school and rung

The rungs are the cells of the bar, from small to great (section 2.2). Names are the
players' (`en.toml`).

| School | I Flick (empty hands) | II Attack | III Second move | IV Weapon skill | V Signature | Body skill, guard |
|---|---|---|---|---|---|---|
| Fire | Ember Flick | Firebolt | Flame Burst | Fireball | **none** | |
| Water | Rime Flick | Ice Shard | Frost Breath | Frost Nova | **none** | |
| Grass | Thorn Flick | Thorn | Thorn Ring | Briar Patch; Entangle (hammers) | **none** | |
| Electric | Storm Flick | Spark | Static Shock | Thunderclap | **none** | |
| Ground | Stone Flick | Stone Throw | Stomp | Harden | **none** | (Quake: the Warden's only) |
| Air | Gale Flick | Shadow Dart | Gust | Blink; Stealth (dagger); Venom Cloud (bow) | **none** | |
| Slash | Belt Knife | Sword, Backcut, Downcut, Dagger, Second Stab, Axe, Katana, Claymore, Greataxe, Greatsword, Scythe, Knife | **none of its own** (the Pommel is blunt) | Illusion Slash, Whirlwind | Break Armor | Mighty Strike; Parry |
| Pierce | | Spear, Bow, Volley, Crossbow, Musket, Carbine, Thrust, Rising Stab | Throwing Knife, Pistol | Deadeye | Shadow Slash, Arrow Rain, Venom Bolt | |
| Blunt | Fists, Hook, Force Bolt | Hammer, Hammer Sweep, Mace, Warhammer, Staff, Wand | Kick, Pommel Strike, Shield Bash, Ground Slam, Sweep | **none** | Earthshaker, Seal of Silence | Bull Rush |
| Plain | | | Mend, Dispel | War Standard, Tiger Roar | Primal Rage, Will of Steel, Tail Wind, Healing Spring | Dash, Leap, Quickening, Fade, Bellow, Purify; Shield Wall, Block |

What it shows:

- **Every element is the same four rows on one weapon**: a flick, the staff's bolt, the
  staff's blast, the staff's spell. Grass and Air have a row or two more on the hammers, the
  dagger and the bow. **No element has a signature**: all ten forms of the Essence are of no
  element or a physical kind.
- **The ladder of an element stops at rung IV**, and on rung IV each element has exactly one
  spell for the staff and the wand. Nothing great is elemental.
- **Blunt has no weapon skill** at all (the hammers' only one is Grass's Entangle), and
  **slash has no second move of its own**.

### 1.2 By verb, reach and purpose (player-held rows)

Reach: **one** (a blow on one, a bolt), **many** (an arc that cleaves, a bolt that bursts or
passes through, an instant area), **ground** (an area that lasts or waits: a place on the
floor), **self**. Purpose: **harm** (damage), **hinder** (a harmful status on whoever is hit),
**help** (a boon or a heal: on others, or on oneself), **protect** (a guard or Hardened),
**move**.

| School | Rows | Arc | Bolt | Area | Status | Move | Guard | One | Many | Ground | Self | Harm | Hinder | Help others | Help self | Protect | Move |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Fire | 4 | 0 | 3 | 1 | 0 | 0 | 0 | 2 | 2 | **0** | 0 | 4 | 3 | **0** | 0 | 0 | 0 |
| Water | 4 | 0 | 2 | 2 | 0 | 0 | 0 | 2 | 2 | **0** | 0 | 4 | 2 | **0** | 0 | 0 | 0 |
| Grass | 5 | 0 | 2 | 3 | 0 | 0 | 0 | 2 | 2 | 1 | 0 | 5 | 3 | 1 | 0 | 0 | 0 |
| Electric | 4 | 0 | 2 | 2 | 0 | 0 | 0 | 2 | 2 | **0** | 0 | 4 | 2 | **0** | 0 | 0 | 0 |
| Ground | 4 | 0 | 2 | 1 | 1 | 0 | 0 | 2 | 1 | **0** | 1 | 3 | 1 | **0** | 1 | 1 | 0 |
| Air | 6 | 0 | 2 | 2 | 1 | 1 | 0 | 2 | 1 | 1 | 2 | 3 | 1 | **0** | 1 | 0 | 1 |
| Slash | 18 | 16 | 1 | 0 | 2 | 0 | 1 | 6 | 11 | 0 | 1 | 18 | 3 | 0 | 0 | 1 | 0 |
| Pierce | 14 | 4 | 9 | 1 | 2 | 0 | 0 | 12 | 1 | 1 | 0 | 14 | 8 | 0 | 0 | 0 | 0 |
| Blunt | 17 | 12 | 2 | 3 | 1 | 1 | 0 | 9 | 8 | 0 | 1 | 17 | 3 | 0 | 0 | 0 | 1 |
| Plain | 16 | 0 | 2 | 6 | 5 | 2 | 2 | 2 | 5 | 1 | 9 | 0 | 3 | 5 | 5 | 5 | 2 |
| **All** | **92** | 32 | 27 | 21 | 12 | 4 | 3 | 41 | 35 | **4** | 14 | 72 | 29 | **6** | 7 | 7 | 4 |

A row may count in several columns (Bellow taunts, hardens itself and is an area).

- **The ground is four rows**: Briar Patch (Grass), Venom Cloud (Air), Healing Spring and
  Arrow Rain. No slowing ground, no burning ground, no frozen ground, no delayed burst a
  player can throw (the Warden's Quake is his alone).
- **Help for others is six rows, five of them plain** (Mend, Healing Spring, War Standard,
  Purify, Tail Wind) and one Grass (Briar Patch's Regen). Fire, Water, Electric, Ground and
  Air help nobody but, for Ground and Air, oneself.
- Moving is four rows and guarding three; nearly every other row is an arc, a bolt or an
  area.

### 1.3 By status: who can put it on whom

The twenty statuses (MATRIX.md 8), by the form that carries them.

| Status | On oneself | On one | On many (an area or a cleave) | On one's own side only |
|---|---|---|---|---|
| Slowed | | Musket, Pistol, Carbine, Venom Bolt | Stomp, Earthshaker, Arrow Rain | |
| Quickened | Quickening | **none** | | Tail Wind |
| Rooted | | **none** | Thorn Ring, Entangle | |
| Bleeding | | Thorn, Venom Bolt, Shadow Slash | Venom Cloud | |
| Burning | | Firebolt | Fireball, Flame Burst | |
| Chilled (Frozen) | | Ice Shard | Frost Nova | |
| Shocked | | Spark | Thunderclap | |
| Silenced | | **none** | Seal of Silence | |
| Staggered | | Parry (and any build-up) | Tiger Roar | |
| Hardened | Harden, Bellow, Will of Steel | **none** | War Standard (on everyone near) | |
| Weakened | | Break Armor | Tiger Roar | |
| Exposed | Primal Rage (its price) | Deadeye, Break Armor | **none** | |
| Mending | Will of Steel | Mend | | Briar Patch, Healing Spring, Purify |
| Hidden | Fade, Stealth | | | **none** |
| Knocked Down | | Bull Rush, Downcut, Shadow Slash | Earthshaker | |
| Airborne | | Rising Stab | **none** | |
| Taunted | | | Bellow | |
| Fury | Primal Rage | **none** | | **none** |
| Cleanse | | **none** (the shrine) | | Purify, Healing Spring |
| Dispel | | Dispel | **none** | |

**The holes in the pairs**: no Haste, Hardened, Fury or Cleanse for one other body; no Fury
for many; no Exposed, Dispel or Airborne for many; no Silenced or Rooted for one; no Hidden
for one's side. Mend is the only blessing a body can throw at another.

### 1.4 By control style: the eight starter kits

The kits of `KITS.md`, computed for each body with its starter weapon and suggested element.
**Kick** and **(none)** are the holes.

| Body (element) | Action and Classic: Attack / Second move / Body skill / Weapon skill / Signature | First Person: Attack / Second move / Body skill / Weapon skill / Signature |
|---|---|---|
| Brute (Ground) | Greataxe / **Kick** / Bull Rush / Tiger Roar / Primal Rage | Musket / **Kick** / Bull Rush / **(none)** / **(none)** |
| Veteran (none) | Crossbow / **Kick** / Bellow / Deadeye / Venom Bolt | Crossbow / **Kick** / Bellow / Deadeye / Venom Bolt |
| Soldier (Water) | Sword / Shield Bash / Mighty Strike / Illusion Slash / Break Armor | Musket / **Kick** / Mighty Strike / **(none)** / **(none)** |
| Huntress (Air) | Bow / **Kick** / Leap / Venom Cloud / Arrow Rain | Bow / **Kick** / Leap / **(none)** / Arrow Rain |
| Sorceress (Fire) | Firebolt / Flame Burst / Quickening / Fireball / Seal of Silence | Firebolt / **Kick** / Quickening / Fireball / Seal of Silence |
| Elder (Grass) | Wand / Mend / Purify / Briar Patch / Healing Spring | Wand / Mend / Purify / **(none)** / Healing Spring |
| Whelp (none) | Spear / **Kick** / Dash / War Standard / Tail Wind | Musket / **Kick** / Dash / **(none)** / **(none)** |
| Thief (Air) | Dagger / Throwing Knife / Fade / Stealth / Shadow Slash | Musket / **Kick** / Fade / **(none)** / **(none)** |

**First Person holds 41 of the 92 rows**: of each element only its flick and the staff's bolt
(and Fire's Fireball); the staff's blasts and the other five spells are areas or moves and do
not shoot (`Mode::holds`, GEAR.md 5.1). Of the 24 cells after the Attack, **17 are the Kick
or empty in First Person, 4 in Action and Classic**.

### 1.5 By weapon and element: which cells fall to the Kick or stay empty

From `worn_of`'s pick, for each weapon and each of the seven choices of element (none and
the six). In First Person only the weapons that shoot are held.

| Weapon | Second move | Weapon skill | Signature |
|---|---|---|---|
| Bow | **Kick** for every element | Venom Cloud for Air; **none** for the other five and none; **none** for all in First Person | Arrow Rain |
| Crossbow | **Kick** | Deadeye | Venom Bolt |
| Spear | **Kick** | War Standard | Tail Wind |
| Greataxe | **Kick** | Tiger Roar | Primal Rage |
| Claymore, greatsword, scythe | **Kick** | Whirlwind | Will of Steel |
| Hammer, warhammer, mace | Ground Slam | Entangle for Grass; **none** for the other five and none | Earthshaker |
| Dagger | Throwing Knife | Stealth for Air; **none** for the other five and none | Shadow Slash |
| Staff | the element's blast; Sweep for none; **Kick** for all in First Person | the element's spell; **none** for none; in First Person **none** but for Fire | Seal of Silence |
| Wand | Dispel (Mend with the focus) | the staff's spells; **none** for none; in First Person **none** but for Fire | Healing Spring |
| Musket (First Person only) | **Kick** | **none** | **none** (START.md 3.2: "A firearm takes no form") |
| Sword, katana, axe | Pommel Strike | Illusion Slash (sword, katana), Tiger Roar (axe) | Break Armor, Primal Rage |

### 1.6 The holes that matter most to a player, in order

1. **First Person.** A musketeer has the Kick on key 2, nothing on key 5 and nothing on
   key 6: three of the ladder's unlocks bring the Brute, the Soldier, the Whelp and the
   Thief nothing in that style (START.md 15). The Huntress has no weapon skill and the
   Kick, the Veteran the Kick, the Sorceress the Kick, the Elder no weapon skill.
2. **Four starter bodies kick in Action and Classic**: the Brute, the Veteran, the
   Huntress and the Whelp have no second move of their weapon's.
3. **No element blesses anyone, has a great spell, or uses the ground** but Grass (Briar
   Patch) and Air (Venom Cloud). A Fire, Water or Electric body cannot help a friend.
4. **The pairs have one side**: a body can be made faster, harder or furious only by
   itself, and only Mend reaches another. A crowd cannot be exposed or dispelled.
5. **The element is gated out of whole weapon families**: a dagger, a bow or a hammer of
   any element but its one (Air, Air, Grass) carries no weapon skill.
6. **The Brute's Ground acts in none of his cells.** (The Soldier's Water is a defence by
   design, MATRIX.md 14; the Whelp and the Veteran have no element.)
7. Blunt has no weapon skill; slash has no second move of its own.

---

## 2. The book's shape here

### 2.1 Schools

**Six schools of magic: the elements.** Fire, Water, Grass, Electric, Ground, Air (MATRIX.md
5). A spell of a school carries `aspect` = its element: it needs that element in the build
(a body holds two at most), its packets are of that element and meet the matrix and the
target's spell defence, it is paid in **mana** (which comes back only while resting, so a
fight's mana is a budget), Intellect and the element's affinity scale it, and **Silence
stops it** (`kit.elemental`, mover.rs 1284). Heroes III had four schools by element and IV
five by alignment; this game's six are its matrix's.

**Yes, the three physical kinds have a book too: the Book of Arms.** Slash, Pierce, Blunt.
A skill of arms has no aspect: it is paid in **stamina** (which comes back standing), weapon
defence takes it, Strength scales it, **Silence never stops it**. Its page is the weapon
family's: blades slash, points and shot pierce, hammers, staves, shields and fists are
blunt. Two reasons it is a book and not an appendix: the kinds hold 49 of the 92 rows, and
every starter body but the Sorceress attacks with one (the Elder's wand throws blunt force);
a book of the elements alone would leave the Brute, the Veteran, the Soldier and the Whelp
outside it, and the Huntress and the Thief with one cell each in it.

**And a plain page**: what has no element and deals no damage (cures, blessings, cries,
moves: Mend, Purify, Dispel, Tail Wind, War Standard, Bellow, the body skills). Either pool;
never silenced.

**Who reads which page is decided by what the hand holds and what the body is**, as today
(BODIES.md 7.2, "the weapon carries the spells"): the weapon names its rows (`prop`,
`secondary_of`, `spell_of`, `essence_of`), the element picks among them. Nothing is learned
and nothing is bought (MATRIX.md 20). The school decides the look and the sound
(`IDENTITY.md`: the element or the kind colours the effect).

### 2.2 The ladder: five rungs without levels

There are no levels, so a rung is not a level. In this game **a rung is a cell of the bar**,
and what a character must hold or have done to use it is exactly what the cells already ask:

| Rung | Cell | What the character must hold or have done | Price | Wind-up | Cooldown | Reach | Rows today |
|---|---|---|---|---|---|---|---|
| **I. Small** | Attack with empty hands | nothing in hand; a magic body's first element | free | 100 ms | 0.6 s | one, weak (2) | 10: the six flicks, Force Bolt, Fists and Hook, Belt Knife |
| **II.** | Attack | the weapon ("a staff is the next level", BODIES.md 7) | free (a draw or a span: 2 or 3 ST) | 100 to 320 ms | 0.4 to 1.8 s | one; an arc | 32, with the chains' stages and the techniques |
| **III.** | Second move | the weapon, or the off hand's thing; **the Yard** | 1 or 2 MP (a spell) or ST (arms) | 100 to 250 ms (400 heavy) | 1.5 to 8 s | one, or near (a cone or ring at the feet) | 15 |
| **IV.** | Weapon skill | the weapon and, for a spell, the element; **the Gate** | 3 or 4 MP, or 2 to 4 ST | 150 to 600 ms | 6 to 25 s | many at the aim, or one hard | 14 |
| **V. Great** | Signature | **the Rite**, and the Essence in a weapon of its form | 60% of a pool | up to 800 ms (proposed) | 30 to 40 s | many, great, long effects | 10 |

The body skill stands beside the ladder: it is the body's, owned from the first second,
and never of an element (BODIES.md 6).

How the references' ladder maps onto it:

- **A spell's level is its cell.** Heroes IV prices its five levels at 2, 3, 5, 8 and 12
  mana; here the rungs cost 0, 0, 1 to 2, 3 to 4 and 60% of a pool, which for a caster of
  16 mana is about 10: the same curve, a little steeper at the top.
- **What gates a level is the journey, not a skill.** Heroes III wants Wisdom for level 3
  and up; Heroes IV wants the school's skill at the spell's level. Here the Yard opens rung
  III, the Gate rung IV and the Rite rung V (`journey.toml`), each once and for good.
- **Mastery's mass forms become a rung**: in Heroes III a higher mastery turns Haste on one
  into Haste on all; Heroes IV puts Mass Bless two levels above Bless. Here **the form for
  many sits a rung above the form for one, or costs more on the same rung**: Mend (III, one)
  and Healing Spring (V, many); Dispel (III, one) and Discharge (IV, many, below); Shield
  Charm (IV, one) and War Standard (IV, many, a longer cooldown).
- **Great means slow and readable.** Today's longest cast is 400 ms. The great rows below
  cast for 600 to 800 ms and show their true circle the whole time (A1 4.4), using the
  library's unused held cast (`Spell_Simple_Idle_Loop`, CLIP-GAPS.md). The first owner's
  "a bit longer animations so skilled players can react" is the rule of rung V.

### 2.3 Blessings and curses as pairs, on the twenty statuses

The statuses already come in pairs, and the matrix already says which school owns which
side: GEAR.md 6 has "fire burns, water chills, electric shocks, grass weakens, ground slows,
air exposes". The book makes each pair a blessing of one school and a curse of its
opposite, as Heroes III put Haste in Air and Slow in Earth, Stone Skin in Earth and
Disrupting Ray in Air, Bloodlust in Fire and Weakness in Water, and Heroes IV put Bless and
Curse, Spiritual Armor and Disrupting Ray, Exorcism and Cancellation on the same rungs of
Life and Death.

| Axis | Blessing (school) | For one | For many | Curse (school) | For one | For many |
|---|---|---|---|---|---|---|
| Speed | Quickened (Air) | **Haste** (P1); Quickening (oneself) | Tail Wind | Slowed (Ground), Chilled (Water) | the guns' hits, Venom Bolt; **Pinning Shot** roots | Stomp, Earthshaker, Arrow Rain, Frost Nova; **Quicksand**, **Dust Pot** |
| Defence | Hardened (Ground) | **Shield Charm**; Harden, Bellow, Will of Steel (oneself) | War Standard | Exposed (Air) | Deadeye, Break Armor | **Cutting Wind** (P1), **Tempest** (P2) |
| Damage | Fury (Fire) | **Bloodlust** (P1); Primal Rage (oneself) | **War Cry** (P1) | Weakened (Grass) | Break Armor; **Wilt** (P1) | Tiger Roar; **Blight** (P1), **Overgrowth** (P2) |
| Health over time | Mending (Water, Grass) | Mend; **Cure** (P1) | Healing Spring, Purify, Briar Patch | Burning (Fire), Bleeding (Grass, pierce) | Firebolt, Thorn, Venom Bolt | Fireball, Flame Burst, Venom Cloud; **Fire Ring**, **Fire Pot**, **Firestorm** (P2) |
| Effects | Cleanse (Water) | **Cure** (P1); the shrine | Purify, Healing Spring | Dispel (Electric) | Dispel; **Shatter** | **Discharge** (P1) |
| Sight | Hidden (Air) | Fade, Stealth (oneself) | **Smoke Pot** | (nothing reveals: Dispel strips it) | Dispel, Shatter | Discharge |

New rows in bold. The controls have no blessing side (Rooted, Frozen, Shocked, Silenced,
Staggered, Knocked Down, Airborne, Taunted): their answer is Cleanse and the diminishing
returns (MATRIX.md 8), and the book adds them where a school owns them (section 3).

Three rules hold for every pair, all of them today's:

- **A curse for many hits whoever stands in it**, friend or foe (`target = "area"`):
  friendly fire is the game's (VOCABULARY.md 8). **A blessing for many lands on one's own
  side** (`target = "allies"`, as Tail Wind and Healing Spring). **A blessing for one lands on
  whoever it hits** (`target = "hit"`, as Mend: "a healer aims"): a blessing thrown wide can
  harden a foe. This keeps aim the skill.
- **The pairs meet in the pipeline, not by cancelling each other**: Quickened and Slowed
  multiply (status.rs 231-243: a Slowed 0.5 body hasted 0.3 runs at 0.65); Fury and Weakened
  subtract (zone.rs 219: damage dealt × (1 − weaken + fury)); Hardened and Exposed are two
  layers (Hardened cuts every packet unless it ignores magic shields, Exposed lifts weapon
  defence); Cleanse and Dispel each take the other side's.
- **Stacking does not multiply a blessing**: a refreshed status keeps the larger magnitude
  (status.rs 186-195), so eight War Cries are one War Cry (the Briar Patch's lesson,
  MATRIX.md 17).

### 2.4 Where a new ability lives today

The rule of the kit (`worn_of`, gm-content worn.rs 88-155): **a weapon brings one row per
cell; of the rows that name it, the first in the file whose element the body holds wins,
else the first of no element**. A player's build names none of its own (nothing is
bought). Five consequences decide every home below:

1. A new row of an element that the weapon already has in that cell **never plays** (it
   comes later in the file).
2. A new row of no element where the weapon already has a row of no element **never plays**.
3. A new row of an element where the weapon has only a row of no element **takes the cell**
   from that row for every body of the element (a Water sword spell would take Illusion
   Slash from every Water Soldier: rejected, section 5).
4. A new row of no element **fills the cell for every element that has nothing there**.
5. First Person keeps only rows that shoot, so **a row that shoots, appended after rows that
   do not, plays in First Person only** and changes nothing in Action and Classic.

So these cells are free today, and each entry of section 3 names its home:

| Home (weapon, cell) | Free for | Filled by |
|---|---|---|
| Musket, Second move | everyone (First Person) | Powder Pot; later the pots by element |
| Musket, Weapon skill | everyone | Double Charge |
| Musket, Signature | everyone (needs P3) | Powder Keg |
| Staff, Second move in First Person | everyone | Force Blast (shoots; Action and Classic keep their blasts) |
| Staff and wand, Weapon skill | no element; First Person for all but Fire | Shield Charm |
| Bow, Second move | everyone | Pinning Shot |
| Bow, Weapon skill | every element but Air; everyone in First Person | Skewer |
| Crossbow, Second move | everyone | Blunt Bolt |
| Spear, Second move | everyone | Trip |
| Greataxe, claymore, greatsword, scythe, Second move | everyone | Hew |
| Dagger, Weapon skill | every element but Air | Throat Strike |
| Hammer, warhammer, mace, Weapon skill | each element but Grass, and none | Fire Ring, Hoarfrost, Storm Circle, Quicksand, Updraft; Shatter for none |

The rest of section 3 needs a kit change to be reached: the pairs (3.6) need P1 in Action and
Classic (three of them would play in First Person at once, which is why they wait for it), and
the great spells (3.7) need P2.

Filling these cells changes no rule of the kit, but two written lines describe today's empty
cells and move with them, in the same package (COMMON.md 2: documents first): BODIES.md
3.6's table gives "the rest" of the weapons the Kick as their second move (the bow, the
crossbow, the spear and the big two-handers get their own), and START.md 15 notes that a
musket brings nothing to three unlocks. START.md 3.2's "A firearm takes no form" is a rule,
and is P3.

### 2.5 The kit changes (separate proposals: rule changes, Josip's decision)

Today's kits carry one weapon skill per weapon and element and one form per weapon family.
A full book has more than one spell of a school for a weapon. Three changes, each kept apart:

**P1. A choice in the cell (recommended).** The character chooses which of the rows its
weapon offers sits in a cell: the Weapon skill among the weapon's spells of the body's
elements and its plain ones, and, with it, the Attack among the techniques (which
KITS.md 1 found may be unreachable today, by the same missing piece) and the Second move
among the weapon's. The choice is part of the build: changed freely while unbound, like the
points and the elements, out of a fight; bound at the Rite. Without a choice the cell holds
what it holds today, so **no kit changes until a player chooses**. What changes:

- `gm-core` `Build` gains `chosen: Vec<u16>` (at most one chosen row for each cell of each
  weapon model), read by `worn_of` as "the build's own" where it reads `build.primary`,
  `build.secondary` and `build.actives` today; never a cell of its own (`kit_slots_with`
  unchanged).
- `BuildChoice::Body` carries it (protocol +1), the hub's `SetBuild` stores and validates it
  (each chosen row is one the weapon offers to the body's elements; refused in words
  otherwise), `PLAYER_VERSION` +1, `HUB_VERSION` +1.
- MATRIX.md 25 says what a body's choice carries; BODIES.md 7.2 ("the weapon carries the
  spells": several, one chosen); WORDS.md 2.5 gains the word for the choice; the K page lists
  each weapon's offers; the practice ground's rack lets one try them (START.md 3.3).
- Measured by: the journey gate and the own-part table for the eight bodies (defaults
  unchanged, so they should not move), and the arena's gate (presets fight in nothing:
  unchanged).
- Rejected: a second Weapon skill cell (the free fourth active and the `skill4` key exist,
  but every body would gain power and the journey and the arena would move); buying spells
  (MATRIX.md 20); learning them from scrolls or trainers (no trainer, no chores).

**P2. A choice of form at the Rite.** Today the form is the first row whose `essence_of`
names the weapon (`form_for`, worn.rs 53-59; the hub's `form_of`, hub/mod.rs 1512-1521). With
several forms for a weapon, the rite card lists them and the character picks one: the
commit is already the Rite's (START.md 3.2), and the practice ground's Form button cycles
them. What changes: `form_of` takes the chosen key (`essence_of` already matches a key,
worn.rs 25-50), the rite card, SKILLS.md 4 ("ten forms, one per weapon family"), START.md 3.2.
It is what lets the six great spells (3.7) be a Sorceress's form instead of Seal of Silence.

**P3. A firearm takes a form.** START.md 3.2 says "A firearm takes no form." It is a sentence,
not code: `form_for` finds a musket's form the moment a row names it. The change is the
sentence, the rite card's words and one test (worn.rs 277 asserts `form_for(musket)` is
none). It gives the musket its Signature (Powder Keg).

---

## 3. The entries

Thirty-two entries, thirty-seven rows. Keys are new and unique; names are checked against
every name a player can hold today (WORDS.md 2.13: three words at most, 16 characters,
Title Case, no name twice, nothing banned in `assets/words/lint.toml`). Each row is written
as it would be appended to `abilities.toml`; section 6 says how the rows were checked.

The groups, in the order of the holes of 1.6:

- 3.1 First Person: the musket's three cells, the staff's and the wand's (5 entries)
- 3.2 The second moves the Kick stands in for (4)
- 3.3 The weapon skills an element locks today (3)
- 3.4 The hammer's ground, by school (5)
- 3.5 The musket's pot, by school (1 entry, 6 rows)
- 3.6 The pairs: blessings and curses for one and for many (8, need P1)
- 3.7 The great spells (6, need P2)
- 3.8 What needs code (kept apart: no rows)

### 3.1 First Person

#### 3.1.1 Powder Pot (`powder_pot`)

| | |
|---|---|
| For | First Person: the musket's Second move, the Kick today, for the Brute, the Soldier, the Whelp and the Thief; the Yard's unlock that brings a musketeer nothing (START.md 15). Room and area denial for a gun that fires once in 1.2 s and reloads for 2.8. |
| School, rung | Blunt (arms), III |
| Holder, cell | Anyone holding a musket; Second move (key 2 in First Person: held, then thrown with the left button). A pistol in the off hand comes over it, as today. |
| Price, timing | 2 ST; thrown 250 ms after the press; cooldown 6 s |
| Words | name "Powder Pot"; line "Throw a pot of powder. It bursts where it lands and throws back everyone near." |
| Build | **Data only.** A `[[play]]` row for `throw`; a hand prop for the view model (art: until then First Person shows an empty hand). |

```toml
[[ability]]
key = "powder_pot"
name = "Powder Pot"
slot = "secondary"
secondary_of = ["musket"]
cooldown_ms = 6000
stamina = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 250
[ability.step.projectile]
speed = 900
gravity = 0.8
radius = 4
lifetime_ms = 2000
damage = { amount = 0, type = "blunt" }
spawn = { weapon = [12, 6, 6] }
spread = 0
[[ability.step.projectile.on_hit]]
[ability.step.projectile.on_hit.area]
shape = { sphere = { radius = 96 } }
origin = "impact"
damage = { amount = 3, type = "blunt", knockback = 300, stagger = 30 }
falloff = "linear"
max_targets = 8
requires_los = true
exclude_actor = false
```

- **Look and sound.** Wind-up (250 ms): `throw`, the Throwing Knife's own clip; in First
  Person the pot lifts in the right hand. Release: `blunt_swing` pitched up (1.2), a light
  toss. Travel: a round clay pot in blunt edge ink tumbling on its arc, a thin grey thread of
  powder smoke behind it; the arc is the warning. Impact: where it breaks, a flat blunt shock
  ring spreads to its true 96 units and slows, short radial dust strokes, a dome flash in
  blunt core, `blunt_hit_heavy`; the bodies it throws flinch. Mark: none; the dust settles in
  0.4 s. A pot that hits a body breaks on it (the zero packet only carries the burst).
- **Counters.** A dash's untouchable window, or a step out of the ring before it breaks (it
  is in the air half a second to a second); range (about 600 units at most); the thrower is
  in its own blast when close; a colossus is thrown less. A shield does not stop it: areas
  ignore guards, which is what a musketeer needs at the Gate.
- **References.** In neither spell book. The thrown grenade is First Person's own root
  (Counter-Strike 1.6, MODES.md 1.3).

#### 3.1.2 Double Charge (`double_charge`)

| | |
|---|---|
| For | First Person: the musket's Weapon skill, none today, opened at the Gate. A slow, heavy shot that goes through one body into the next, for the Hall's pack. It is not the firearm's own shot, so it has no headshot and never outdoes a ball to the head (11 × 4). |
| School, rung | Pierce (arms), IV |
| Holder, cell | Anyone holding a musket; Weapon skill (key 5 in First Person) |
| Price, timing | 3 ST; 600 ms wind-up (the body works a second charge, moving at 0.2; any damage breaks it); cooldown 15 s; draws no ball (an active cannot draw on a stack, mover.rs 1290-1300) |
| Words | name "Double Charge"; line "Load a second charge behind the ball: a slow, heavy shot that goes through." |
| Build | **Data only.** |

```toml
[[ability]]
key = "double_charge"
name = "Double Charge"
slot = "active"
spell_of = ["musket"]
cooldown_ms = 15000
stamina = 3
move_scale = 0.2
interrupt = "on_damage"
range = 1500
[[ability.step]]
at_ms = 600
projectile = { speed = 20000, gravity = 0.02, radius = 2, lifetime_ms = 400, damage = { amount = 13, type = "pierce", knockback = 300, stagger = 40 }, spawn = { weapon = [20, 4, -2] }, spread = 0, count = 1, pierce = 1 }
```

- **Look and sound.** Wind-up (600 ms): the gun hold's reload stance (the procedural RELOAD:
  the weapon low, the off hand working) with `reload` at its first tick; in First Person the
  view dips as for a reload. Release: `gunshot` pitched down (0.8), and the view's kick.
  Travel: the bullet's needle with a thicker pierce core. Impact: `pierce_hit` and a four-ray
  puncture star on each body it passes; the first is thrown back. Mark: none.
- **Counters.** The 600 ms in the open: step out of the line; any blow breaks it; a shield
  stops it; a dash's untouchable window.
- **References.** In neither spell book; a double-shotted gun is history's.

#### 3.1.3 Powder Keg (`powder_keg`)

| | |
|---|---|
| For | First Person: the musket's Signature. Today a firearm takes no form and a musketeer's Rite wakes nothing. The great rung of the musket's own ladder: Powder Pot (III, small, at once), Powder Keg (V, great, after a fuse). |
| School, rung | Blunt (arms), V |
| Holder, cell | Anyone whose Essence wakes in a musket; Signature (key 6) |
| Price, timing | 60% of stamina; thrown 400 ms after the press; bursts 1.2 s after it lands; cooldown 35 s |
| Words | name "Powder Keg"; line "Throw a keg on a burning fuse. Soon after, it knocks everyone near off their feet." |
| Build | **Needs P3** (START.md 3.2), then data only; the row is the rule change, so it waits for it. Test worn.rs 277 changes with it. |

```toml
[[ability]]
key = "powder_keg"
name = "Powder Keg"
slot = "active"
essence_of = ["musket"]
cooldown_ms = 35000
stamina_share = 600
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 400
[ability.step.projectile]
speed = 700
gravity = 1.0
radius = 6
lifetime_ms = 3000
damage = { amount = 0, type = "blunt" }
spawn = { weapon = [12, 6, 6] }
spread = 0
[[ability.step.projectile.on_hit]]
[ability.step.projectile.on_hit.area]
shape = { cylinder = { radius = 192, height = 128 } }
origin = "impact"
delay_ms = 1200
damage = { amount = 8, type = "blunt", knockback = 300, stagger = 0 }
effects = [ { status = "knockdown", duration_ms = 1500, magnitude = 1, target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = true
exclude_actor = false
```

- **Look and sound.** Wind-up (400 ms): `throw` with both hands. Release:
  `blunt_swing_heavy`. Travel: a keg, a larger dark round shape, tumbling, with two fire-core
  glints flickering at its fuse. Landing: the area exists from the landing, and its true
  circle (192 units) lies on the floor in blunt colours with the thrower's rim, filling over
  the 1.2 s delay (A1 4.4: a delayed area fills in its true shape); the fuse fizzes
  (`fire_tick`). Burst: a dome flash, a broad blunt shock ring to the circle's edge, dust and
  grit; `blunt_hit_heavy` with `ground_impact` under it, the heaviest sound of the Book of
  Arms; a camera impulse for those inside. Mark: Knocked Down: the fall, a dust ring,
  `knockdown_thud`, `get_up` at its end.
- **Counters.** 1.2 s to leave a circle drawn true (the Warden's lesson: "Move off it."); the
  second knockdown within 10 s lasts half; a dash; the throw is short (about 600 units) and
  slow in the air.
- **References.** In neither book (Heroes III's Land Mine and Earthquake are distant
  cousins). The Warden's Quake is ours; this is it in a player's hand.

#### 3.1.4 Force Blast (`force_blast`)

| | |
|---|---|
| For | First Person: a staff's Second move, the Kick today for every element (the blasts are cones and rings and do not shoot). A caster in First Person has no guard; this throws back what reaches it. The Sorceress in First Person. |
| School, rung | Blunt (plain force), III; a spell of no element, never silenced |
| Holder, cell | Anyone holding a staff; Second move, **in First Person only**: in Action and Classic every element's blast and the plain Sweep come first in the file (2.4, consequence 5) |
| Price, timing | 1 MP; 150 ms; cooldown 5 s; flies 420 units (about 13 m) |
| Words | name "Force Blast"; line "A blast of plain force from the staff that throws back whoever it hits." |
| Build | **Data only.** Test worn.rs 492 (a musketeer's staff brings no second move) changes. |

```toml
[[ability]]
key = "force_blast"
name = "Force Blast"
slot = "secondary"
secondary_of = ["staff"]
cooldown_ms = 5000
focus = 1
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 150
projectile = { speed = 1400, gravity = 0, radius = 8, lifetime_ms = 300, damage = { amount = 2, type = "blunt", knockback = 420, stagger = 20 }, spawn = { weapon = [16, 4, -2] }, spread = 0, count = 1 }
```

- **Look and sound.** Cast (150 ms): `bolt`; in First Person the staff's head glows in
  blunt core (the cast glow, A1 P8). Release: `blunt_swing` pitched up. Travel: a flat blunt
  ring, wide and fading at its edge, flying level: force, not fire. Impact: the blunt shock
  ring round the hit, `blunt_hit`; the body thrown back. Mark: none.
- **Counters.** It reaches 13 m and is a bolt: step aside; a shield stops it; a heavy body is
  thrown less; it deals almost nothing (2).
- **References.** Heroes IV's Displacement (Order, level 1) moves its target two yards. Gust is
  ours, Air's cone of the same push.

#### 3.1.5 Shield Charm (`shield_charm`)

| | |
|---|---|
| For | A blessing for one other body, the first besides Mend. The Weapon skill of a staff or wand body of no element (none today) and, in First Person, of every staff or wand body whose element's spell does not shoot: **the Elder in First Person**. |
| School, rung | Plain, IV; not silenced |
| Holder, cell | Staff or wand; Weapon skill: no element in every style; in First Person every element but Fire. Nothing it takes from anyone. |
| Price, timing | 3 MP; 250 ms; cooldown 15 s. Hardened 25% for 10 s on whoever it hits (Harden is 30% for 12 s on oneself) |
| Words | name "Shield Charm"; line "Throw a charm. Whoever it hits takes less damage for a while." |
| Build | **Data only** for the zone. The minds read a zero bolt as a heal only when it carries Regen (gm-ai kit.rs 159-165), so a bot or a companion would throw it at its foe: **needs a two-line change in the minds** (a zero bolt with a boon is a blessing, thrown at an ally) before the squad or the arena can use it right. |

```toml
[[ability]]
key = "shield_charm"
name = "Shield Charm"
slot = "active"
spell_of = ["staff", "wand"]
cooldown_ms = 15000
focus = 3
move_scale = 0.7
interrupt = "on_damage"
[[ability.step]]
at_ms = 250
[ability.step.projectile]
speed = 1600
gravity = 0.1
radius = 6
lifetime_ms = 3000
damage = { amount = 0, type = "blunt" }
spawn = { weapon = [16, 4, -2] }
spread = 0.3
on_hit = [ { status = { status = "fortify", duration_ms = 10000, magnitude = 0.25, max_stacks = 1, stacking = "refresh", target = "hit" } } ]
```

- **Look and sound.** Cast (250 ms): `zap` with a wand, `bolt` with a staff; the tip glows
  in heal core (a help takes *heal*, IDENTITY rule 3). Release: `boon_land` pitched for
  Hardened. Travel: a heal mote, a small diamond in heal ink with a soft trail. Impact: on
  whoever it hits, the Hardened mark (the tint toward stone grey, six small slabs circling at
  the waist) and `ground_release` soft. Mark: Hardened 10 s; its end a crumble
  (`ground_tick`).
- **Counters.** Dispel, Shatter and Discharge strip it; a hammer's blows ignore it
  (`bypass = magic_shield`); thrown wide it hardens a foe.
- **Later rows take part of its home.** Wilt, Cure and Haste (3.6) shoot, so once appended
  they come before it in First Person for Grass, Water and Air bodies: the Elder would throw
  Wilt instead. Hence the pairs wait for P1 (3.6).
- **References.** Heroes III's Stone Skin and Shield (Earth, level 1), on one or all; Heroes
  IV's Spiritual Armor (Life, 1) and its form for many, Celestial Armor (Life, 3).

### 3.2 The second moves the Kick stands in for

The bow, the crossbow, the spear and the four big two-handers bring no second move, so the
bare hands' Kick plays (1.5). Four starter bodies kick: the Brute, the Veteran, the Huntress,
the Whelp. Each row below is of no element, so it fills the cell for every body at once.

#### 3.2.1 Pinning Shot (`pinning_shot`)

| | |
|---|---|
| For | The bow's Second move, the Kick today: the Huntress, in all three styles (it shoots). A ranged body's answer to a diver: pin it, step back, shoot. |
| School, rung | Pierce (arms), III |
| Holder, cell | Any bow; Second move |
| Price, timing | 2 ST, as a draw; 200 ms; cooldown 6 s; Rooted 1.2 s |
| Words | name "Pinning Shot"; line "An arrow that pins whoever it hits to the spot for a moment." |
| Build | **Data only.** Test worn.rs 475 (a bow brings no second move) changes. |

```toml
[[ability]]
key = "pinning_shot"
name = "Pinning Shot"
slot = "secondary"
secondary_of = ["bow"]
cooldown_ms = 6000
stamina = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 200
projectile = { speed = 1600, gravity = 0.4, radius = 2, lifetime_ms = 3000, damage = { amount = 4, type = "pierce", knockback = 40, stagger = 10 }, spawn = { weapon = [16, 4, -2] }, spread = 0.3, count = 1, on_hit = [ { status = { status = "root", duration_ms = 1200, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "hit" } } ] }
```

- **Look and sound.** Wind-up (200 ms): `draw`. Release: `pierce_loose_bow`. Travel: the
  pierce needle. Impact: `pierce_hit` and a puncture star, then the Rooted mark: the arrow
  drawn standing slanted in the floor at the feet, in pierce colours, with a woody thock
  (`grass_impact`, soft). Mark: Rooted 1.2 s; its end a short snap.
- **Counters.** Root is a control: the second within 10 s lasts half, the third nothing;
  Cleanse frees; a dash; a pinned body still turns, strikes and guards (MATRIX.md 8).
- **References.** In neither book; pinning arrows are everyone's.

#### 3.2.2 Blunt Bolt (`blunt_bolt`)

| | |
|---|---|
| For | The crossbow's Second move, the Kick today: the Veteran, in all three styles. A slow colossus who taunts must stop a charge before it lands. |
| School, rung | Blunt (arms), III |
| Holder, cell | Any crossbow; Second move |
| Price, timing | 2 ST; 150 ms; cooldown 5 s; stagger 60 |
| Words | name "Blunt Bolt"; line "A blunt-headed bolt that knocks the wind out of whoever it hits." |
| Build | **Data only.** |

```toml
[[ability]]
key = "blunt_bolt"
name = "Blunt Bolt"
slot = "secondary"
secondary_of = ["crossbow"]
cooldown_ms = 5000
stamina = 2
move_scale = 0.7
interrupt = "never"
[[ability.step]]
at_ms = 150
projectile = { speed = 1500, gravity = 0.3, radius = 3, lifetime_ms = 2000, damage = { amount = 3, type = "blunt", knockback = 220, stagger = 60 }, spawn = { weapon = [16, 4, -2] }, spread = 0.3, count = 1 }
```

- **Look and sound.** Wind-up (150 ms): `shoot`. Release: `pierce_loose_crossbow` pitched
  down (0.8), a duller clack. Travel: a short thick stub in blunt main, not the needle.
  Impact: `blunt_hit` and the blunt ring round the hit; when the 60 crosses the body's poise,
  the reel, three sparks circling, `stagger`. Mark: Staggered, when it crosses.
- **Counters.** Poise (40 + 3 × Constitution: 115 at 25) and the 1 s stagger immunity after a
  stagger; a shield stops it.
- **References.** In neither book; blunt bolts are history's.

#### 3.2.3 Trip (`trip`)

| | |
|---|---|
| For | The spear's Second move, the Kick today: the Whelp. The spear has no chain and so no knockdown to open a gank with (MODES.md 4.5), and its 24-degree line misses what slips inside it. |
| School, rung | Blunt (arms: the shaft), III |
| Holder, cell | Any spear; Second move (Action and Classic: a spear does not shoot) |
| Price, timing | 2 ST; 200 ms wind-up; cooldown 8 s; Knocked Down 0.8 s on up to two |
| Words | name "Trip"; line "Sweep the shaft low and take the legs out from under whoever stands in front." |
| Build | **Data only.** It wants a keyed low sweep of the haft (no library clip fits, CLIP-GAPS.md); until then the spear's `thrust` plays, which reads wrong. |

```toml
[[ability]]
key = "trip"
name = "Trip"
slot = "secondary"
secondary_of = ["spear"]
cooldown_ms = 8000
stamina = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 90, arc = 100, half_height = 40, windup_ms = 200, active_ms = 60, recovery_ms = 350, damage = { amount = 2, type = "blunt", knockback = 0, stagger = 20 }, max_targets = 2, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30, assist = 20 }
[[ability.step]]
at_ms = 200
apply_status = { status = "knockdown", duration_ms = 800, magnitude = 1, target = "hit" }
```

- **Look and sound.** Wind-up (200 ms): the keyed low sweep; the wedge on the floor (90 units
  by 100 degrees) filling in blunt colours. Strike: `blunt_swing` pitched down, the blunt arc
  swept at ankle height. Impact: `blunt_hit`, dust strokes at the feet. Recovery (350 ms).
  Mark: Knocked Down: the fall, a dust ring, `knockdown_thud`, `get_up` at its end.
- **Counters.** A parry (it is parryable, and the Whelp reels); the diminishing returns; a
  dash; a guard takes the damage off, but a blocked blow is still a hit, so the fall lands.
- **References.** In neither book; a trip is everyone's.

#### 3.2.4 Hew (`hew`)

| | |
|---|---|
| For | The Second move of the four big two-handers, the Kick today: the Brute's greataxe, and the claymore, greatsword and scythe. Their weapon skills and forms are crowd and self skills; none breaks a guard, and the Gate's lesson is a shield. |
| School, rung | Slash (arms), III; heavy |
| Holder, cell | Any greataxe, claymore, greatsword or scythe; Second move. A shield in the off hand comes over it: the lent Ironclad keeps Shield Bash. |
| Price, timing | 2 ST; 400 ms wind-up; cooldown 6 s; cannot be parried; heavy (a guard pays twice, and a stagger does not stop it once begun, GEAR.md 7) |
| Words | name "Hew"; line "A slow two-handed chop that cannot be parried. A guard pays twice for it." |
| Build | **Data only.** |

```toml
[[ability]]
key = "hew"
name = "Hew"
slot = "secondary"
secondary_of = ["greataxe", "claymore", "greatsword", "scythe"]
heavy = true
cooldown_ms = 6000
stamina = 2
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 84, arc = 70, half_height = 44, windup_ms = 400, active_ms = 70, recovery_ms = 450, damage = { amount = 6, type = "slash", knockback = 220, stagger = 50 }, max_targets = 1, cleave_falloff = 1.0, parryable = false, hit_stop_ms = 40, assist = 25 }
```

- **Look and sound.** Wind-up (400 ms): `smash_two`, the heavy hold's overhead, stretched;
  the wedge filling with the heavy rim. Strike: `slash_swing_heavy`. Impact:
  `slash_hit_heavy`, the diagonal cut line with sparks, both bodies held 40 ms, a camera
  impulse; on a guard `block_shield` or `block_weapon` and the stamina bar drops twice.
  Recovery (450 ms); a miss plays the whole follow-through.
- **Counters.** The longest wind-up of any second move: step out or dash; keep away; a guard
  still takes its share off, at twice the price.
- **References.** In neither book.

### 3.3 The weapon skills an element locks today

The bow, the dagger and the hammers carry a weapon skill for one element each (Air, Air,
Grass). Each row below is of no element: it fills the cell for the other five elements and
for none, and takes nothing from the one.

#### 3.3.1 Skewer (`skewer`)

| | |
|---|---|
| For | The bow's Weapon skill for every element but Air, and for none; and for every bow body in First Person, where Venom Cloud does not shoot: **the Huntress in First Person**. |
| School, rung | Pierce (arms), IV |
| Holder, cell | Any bow; Weapon skill (an Air body keeps Venom Cloud in Action and Classic) |
| Price, timing | 3 ST; 450 ms, a full draw; cooldown 12 s; through up to three |
| Words | name "Skewer"; line "A full draw. The arrow goes through up to three enemies in a line." |
| Build | **Data only.** |

```toml
[[ability]]
key = "skewer"
name = "Skewer"
slot = "active"
spell_of = ["bow"]
cooldown_ms = 12000
stamina = 3
move_scale = 0.3
interrupt = "on_damage"
[[ability.step]]
at_ms = 450
projectile = { speed = 2400, gravity = 0.15, radius = 3, lifetime_ms = 1500, damage = { amount = 9, type = "pierce", knockback = 80, stagger = 15 }, spawn = { weapon = [16, 4, -2] }, spread = 0, count = 1, pierce = 2 }
```

- **Look and sound.** Wind-up (450 ms): `draw` held, the body still. Release:
  `pierce_loose_bow` pitched down (0.8). Travel: a long needle with a pierce-core glint at its
  head. Impact: `pierce_hit` and a puncture star on each of up to three bodies.
- **Counters.** The long draw; the narrow line (step out of it); a shield takes its share,
  but in today's code a blocked hit still lands, so the arrow goes on to the next body.
- **References.** In neither book. Illusion Slash is its sword twin (ours).

#### 3.3.2 Throat Strike (`throat_strike`)

| | |
|---|---|
| For | The dagger's Weapon skill for every element but Air, and for none. The first silence on one body: Seal of Silence, on many and at the Rite, is the only one today. |
| School, rung | Pierce (arms), IV |
| Holder, cell | Any dagger; Weapon skill (an Air body keeps Stealth) |
| Price, timing | 2 ST; 150 ms; cooldown 15 s; Silenced 4 s on a hit |
| Words | name "Throat Strike"; line "A stab at the throat. Whoever you hit cannot cast for a few seconds." |
| Build | **Data only.** |

```toml
[[ability]]
key = "throat_strike"
name = "Throat Strike"
slot = "active"
spell_of = ["dagger"]
cooldown_ms = 15000
stamina = 2
move_scale = 0.8
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 56, arc = 60, half_height = 40, windup_ms = 150, active_ms = 50, recovery_ms = 300, damage = { amount = 5, type = "pierce", knockback = 40, stagger = 15 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 30, assist = 30 }
[[ability.step]]
at_ms = 150
apply_status = { status = "silence", duration_ms = 4000, magnitude = 1, target = "hit" }
```

- **Look and sound.** Wind-up (150 ms): a stab raised to the throat (`stab` with its point
  turned up: the clip CLIP-GAPS lack 8 proposes for Rising Stab, shared). Strike: `pierce_swing`.
  Impact: `pierce_hit` and `silence_land`. Mark: Silenced: a broken ring over the head with a
  stroke through it; a cast tried under it fizzles at the hands in a grey puff; at its end a
  small chime.
- **Counters.** A parry; a guard; Silence stops spells only, so the plain page and every
  skill of arms go on; Cleanse lifts it.
- **References.** Heroes III's Forgetfulness (Water, 3: no shooting) and Heroes IV's Song of
  Peace (Life, 2: no attacking or casting) are curses that stop a kind of act.

#### 3.3.3 Shatter (`shatter`)

| | |
|---|---|
| For | The hammers' Weapon skill for a body of no element, none today; the first Dispel struck with a blow (the wand's bolt is the only one). The Book of Arms' answer to blessings. |
| School, rung | Blunt (arms), IV; heavy |
| Holder, cell | Hammer, warhammer or mace; Weapon skill, a body of no element (the elements get the hammer's ground, 3.4) |
| Price, timing | 3 ST; 350 ms; cooldown 12 s |
| Words | name "Shatter"; line "A crushing blow that breaks every helpful effect on whoever it hits." |
| Build | **Data only.** |

```toml
[[ability]]
key = "shatter"
name = "Shatter"
slot = "active"
spell_of = ["hammer", "warhammer", "mace"]
heavy = true
cooldown_ms = 12000
stamina = 3
move_scale = 0.4
interrupt = "on_stagger"
[[ability.step]]
at_ms = 0
melee_arc = { reach = 76, arc = 80, half_height = 40, windup_ms = 350, active_ms = 80, recovery_ms = 500, damage = { amount = 7, type = "blunt", knockback = 220, stagger = 40 }, max_targets = 1, cleave_falloff = 1.0, parryable = true, hit_stop_ms = 40 }
[[ability.step]]
at_ms = 350
apply_status = { status = "dispel", duration_ms = 0, target = "hit" }
```

- **Look and sound.** Wind-up (350 ms): `smash`; the wedge with the heavy rim. Strike:
  `blunt_swing_heavy`. Impact: `blunt_hit_heavy`, and the Dispel's look on the body hit: a
  violet-grey ring falling down it in 0.3 s, its boons' marks shattering, the falling glassy
  pop.
- **Counters.** A parry; the 350 ms wind-up; a blessing thrown again.
- **References.** Heroes III's Dispel (Water, 1); Heroes IV's Cancellation (Death, 1).

### 3.4 The hammer's ground, by school

The hammers (hammer, warhammer, mace) bring Entangle to a Grass body today: vines rise where
the hammer is aimed (MATRIX.md 17, the shaman's). The cell is empty for the other five
elements. These five rows make it the book's **ground page**: each school's field, raised
where the hammer comes down, lasting a few seconds. Shared by all five: Weapon skill of a
hammer, warhammer or mace; the school's element needed; aim within 500 units; cast 300 ms with
the slam's own clip (`smash`); the true circle at the aim filling over the cast (A1 P9).
To be appended in the order of `Element::ALL` (fire, water, electric, ground, air), so a body
of two elements gets the first's. Nothing is taken from anyone: no hammer has a spell of these
elements, or a plain one, today. No starter body holds a hammer: these are seen by whoever
takes one from the rack or the smith, by bots and companions in hammers, and in the practice
ground.

#### 3.4.1 Quicksand (`quicksand`)

| | |
|---|---|
| For | Ground's curse for many on the ground: the first slowing ground. Also the Brute's Ground at last, if he takes up a hammer. |
| School, rung | Ground, IV |
| Holder, cell | Hammer, warhammer or mace, a Ground body; Weapon skill |
| Price, timing | 3 MP; 300 ms; lasts 6 s; cooldown 15 s; Slowed by half while inside and 1.5 s after |
| Words | name "Quicksand"; line "The ground where you aim turns to sand. Whoever wades through it is slowed." |
| Build | **Data only.** |

```toml
[[ability]]
key = "quicksand"
name = "Quicksand"
slot = "active"
spell_of = ["hammer", "warhammer", "mace"]
aspect = "ground"
cooldown_ms = 15000
focus = 3
move_scale = 0.3
interrupt = "on_damage"
[[ability.step]]
at_ms = 300
[ability.step.area_effect]
shape = { cylinder = { radius = 144, height = 96 } }
origin = { aim = 500 }
duration_ms = 6000
interval_ms = 500
effects = [ { status = "slow", duration_ms = 1500, magnitude = 0.5, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false
```

- **Look and sound.** Cast: `smash`; the circle (144 units) fills in ground colours.
  Release: `ground_release`, a thump at the aim; a disc of ground main rises with its dark
  edge and the ground's cracks as dark lines. The field: sand grains, small dark diamonds,
  drifting slowly toward the middle; it never flickers (ground's motion). Pulses: `ground_tick`
  once a second, quiet (not at every half-second pulse). Mark: Slowed (dark umber clods at the
  feet, a short heavy dust trail). The disc sinks at its end, silent.
- **Counters.** Walk round it (its edge is drawn true); Quickened multiplies against it (Tail
  Wind's 40% makes 0.5 into 0.7); a dash, a leap or a blink cross it; Cleanse clears the slow
  but the field puts it back; it slows the caster's own side too.
- **References.** Heroes III Quicksand (Earth, 2) and Heroes IV Quicksand (Nature, 2): the plain
  idea of a patch that slows, under its plain name.

#### 3.4.2 Fire Ring (`fire_ring`)

| | |
|---|---|
| For | Fire's ground, the first burning ground: area denial. |
| School, rung | Fire, IV |
| Holder, cell | Hammer, warhammer or mace, a Fire body; Weapon skill |
| Price, timing | 4 MP; 300 ms; lasts 6 s; cooldown 15 s; 2 Fire a second and Burning while inside |
| Words | name "Fire Ring"; line "A ring of flames rises where you aim and burns everyone who stays inside." |
| Build | **Data only.** |

```toml
[[ability]]
key = "fire_ring"
name = "Fire Ring"
slot = "active"
spell_of = ["hammer", "warhammer", "mace"]
aspect = "fire"
cooldown_ms = 15000
focus = 4
move_scale = 0.3
interrupt = "on_damage"
[[ability.step]]
at_ms = 300
[ability.step.area_effect]
shape = { cylinder = { radius = 128, height = 96 } }
origin = { aim = 500 }
duration_ms = 6000
interval_ms = 1000
damage = { amount = 2, type = "fire", knockback = 0, stagger = 0 }
effects = [ { status = "burn", duration_ms = 3000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false
```

- **Look and sound.** Cast: `smash`; the circle fills in fire colours. Release:
  `fire_release` with its whoomph sine; a ring of fire tongues stands up on the circle's edge,
  apex up, jittered at about 10 Hz, embers low inside. Pulses: `fire_tick` (the crackle),
  quiet, each second. Mark: Burning (tongues at the shoulders and feet); its end a hiss.
- **Counters.** Leave it; Water and Fire bodies take a quarter less (MATRIX.md 5), Grass a
  quarter more; spell defence; Cleanse after leaving. Compared with Briar Patch (1 Grass a
  second for 10 s, and Regen for its own side) it hurts more for less time and heals nobody.
- **References.** Heroes III Fire Wall (Fire, 2: hexes that burn who crosses) and Heroes IV Fire
  Ring (Chaos, 3). A line of fire across the caster's facing needs a box turned with the
  facing: needs code (3.8).

#### 3.4.3 Hoarfrost (`hoarfrost`)

| | |
|---|---|
| For | Water's ground: a field that freezes whoever stays (three seconds inside, then the Freeze). |
| School, rung | Water, IV |
| Holder, cell | Hammer, warhammer or mace, a Water body; Weapon skill |
| Price, timing | 4 MP; 300 ms; lasts 6 s; cooldown 15 s; 1 Water and a layer of Chilled a second |
| Words | name "Hoarfrost"; line "Frost spreads over the ground where you aim. Stay on it and you freeze." |
| Build | **Data only.** |

```toml
[[ability]]
key = "hoarfrost"
name = "Hoarfrost"
slot = "active"
spell_of = ["hammer", "warhammer", "mace"]
aspect = "water"
cooldown_ms = 15000
focus = 4
move_scale = 0.3
interrupt = "on_damage"
[[ability.step]]
at_ms = 300
[ability.step.area_effect]
shape = { cylinder = { radius = 128, height = 96 } }
origin = { aim = 500 }
duration_ms = 6000
interval_ms = 1000
damage = { amount = 1, type = "water", knockback = 0, stagger = 0 }
effects = [ { status = "chill", duration_ms = 4000, magnitude = 0, max_stacks = 3, stacking = "extend", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false
```

- **Look and sound.** Cast: `smash`; the circle fills in water colours. Release:
  `water_release`; frost spreads in flat rings that slow as they spread, six-fold shards
  growing at the rim (water's motion: snaps in, holds). Pulses: `water_tick`. Mark: Chilled
  (frost shards at the feet, a ring a layer); at three layers Frozen: the ice prism round the
  body for its second (`water_impact`), ending in `freeze_shatter`.
- **Counters.** Three seconds to leave; the 2 s Chill immunity after a Freeze; Water, Grass
  take a quarter less; the Freeze is a Root of 1 s, not under the diminishing returns
  (MATRIX.md 8).
- **References.** Heroes III Frost Ring (Water, 3) is a burst, not a field; frozen ground is
  everyone's.

#### 3.4.4 Storm Circle (`storm_circle`)

| | |
|---|---|
| For | Electric's ground: lightning strikes the place each second, and each strike breaks what anyone in it was doing. A field where nobody casts or guards. |
| School, rung | Electric, IV |
| Holder, cell | Hammer, warhammer or mace, an Electric body; Weapon skill |
| Price, timing | 4 MP; 300 ms; lasts 4 s; cooldown 18 s; 3 Electric and Shocked each second |
| Words | name "Storm Circle"; line "Lightning strikes where you aim, again and again, breaking whatever anyone was doing." |
| Build | **Data only.** |

```toml
[[ability]]
key = "storm_circle"
name = "Storm Circle"
slot = "active"
spell_of = ["hammer", "warhammer", "mace"]
aspect = "electric"
cooldown_ms = 18000
focus = 4
move_scale = 0.3
interrupt = "on_damage"
[[ability.step]]
at_ms = 300
[ability.step.area_effect]
shape = { cylinder = { radius = 112, height = 128 } }
origin = { aim = 500 }
duration_ms = 4000
interval_ms = 1000
damage = { amount = 3, type = "electric", knockback = 40, stagger = 10 }
effects = [ { status = "shock", duration_ms = 16, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false
```

- **Look and sound.** Cast: `smash`; the circle fills in electric colours (yellow main,
  violet edge). Each pulse: a zigzag strike from above to a point inside, full length in one
  frame and gone in 60 to 150 ms, a jagged star on the floor; `electric_impact` (the crack,
  then thunder). Mark: Shocked (lightning crawling over the body for 0.3 s).
- **Counters.** Leave it; Ground, Grass and Electric take a quarter less; a Shock lasts one
  tick, so a body that does nothing loses nothing but health.
- **References.** In neither book as a field; Heroes III's Lightning Bolt (Air, 2), Heroes
  IV's Lightning (Chaos, 3) and both books' Chain Lightning are its strikes.

#### 3.4.5 Updraft (`updraft`)

| | |
|---|---|
| For | Air's ground: a marked spot that throws whoever stands on it into the air after a breath of warning. The first Airborne on many. |
| School, rung | Air, IV |
| Holder, cell | Hammer, warhammer or mace, an Air body; Weapon skill |
| Price, timing | 4 MP; 300 ms; bursts 600 ms after it is placed; cooldown 18 s; Airborne 0.9 s |
| Words | name "Updraft"; line "Wind gathers where you aim, then throws everyone in it into the air." |
| Build | **Data only.** |

```toml
[[ability]]
key = "updraft"
name = "Updraft"
slot = "active"
spell_of = ["hammer", "warhammer", "mace"]
aspect = "air"
cooldown_ms = 18000
focus = 4
move_scale = 0.3
interrupt = "on_damage"
[[ability.step]]
at_ms = 300
[ability.step.area_effect]
shape = { cylinder = { radius = 112, height = 128 } }
origin = { aim = 500 }
delay_ms = 600
damage = { amount = 2, type = "air", knockback = 0, stagger = 0 }
effects = [ { status = "launched", duration_ms = 900, magnitude = 360, target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false
```

- **Look and sound.** Cast: `smash`; the circle fills in air colours. Delay (600 ms): curling
  ribbons spiral up from the circle's edge, quickening; a rising breath (`air_charge`).
  Release: streams of thin parallel lines up through the circle; `air_release`. Mark:
  Airborne (thrown up, limbs loose), a dust ring where each lands, `knockdown_thud`, then
  `get_up`.
- **Counters.** 0.6 s to step off; the diminishing returns (Airborne is its own kind);
  Electric takes a quarter less of Air.
- **References.** In neither book.

### 3.5 The musket's pot, by school (one entry, six rows)

Once the plain Powder Pot (3.1.1) has been judged, the same throw can carry the body's
element: First Person's grenades in this game's six schools. Each row takes the Powder
Pot's cell for bodies of its element (2.4, consequence 3): **the Brute throws the Dust Pot
(his Ground acts at last), the Soldier the Frost Pot, the Thief the Smoke Pot; the Whelp keeps
the Powder Pot.** Because it changes what three starter bodies hold, it comes second, after
the plain pot. Shared by all six: Second move of a musket; the element needed; 2 MP (a
spell); cooldown 8 s; the Powder Pot's throw (250 ms, the same arc, a pot in its element's
edge ink); its burst in its school's shape (IDENTITY.md 2). **Data only.**

| Row | Burst | Words: line | Look of the burst | Sound | Counter |
|---|---|---|---|---|---|
| Fire Pot | a burning patch, 96 units, 4 s: 1 Fire a second and Burning | "Throw a pot of fire. It leaves a patch of flames where it bursts." | a low ring of tongues, embers | `fire_release`, `fire_tick` | leave the patch |
| Frost Pot | two layers of Chilled at once, 112 units, 2 Water | "Throw a pot of frost. It chills everyone near where it bursts." | a splash crown of spikes, shards | `water_impact` | one more layer freezes: keep clear of a second |
| Thorn Pot | Rooted 1.2 s, 96 units, 2 Grass | "Throw a pot of seeds. Thorns burst up where it lands and root everyone near." | thorns growing out of the floor | `grass_impact` | the diminishing returns; Cleanse |
| Spark Pot | Shocked, 128 units, 2 Electric | "Throw a pot of lightning. Its flash breaks whatever everyone near was doing." | a jagged star, forks along the floor | `electric_impact` | do nothing that a shock can break |
| Dust Pot | a slowing cloud, 112 units, 4 s, Slowed 40% | "Throw a pot of dust. Whoever walks through the cloud is slowed." | a low dust dome, clods | `ground_release`, `ground_tick` | walk round it; Quickened |
| Smoke Pot | a smoke, 128 units, 6 s: the thrower's side inside is Hidden beyond 256 units | "Throw a pot of smoke. Allies inside cannot be seen from afar." | a dome of violet-grey wisps (air's shadow); the hidden go dark with wisps | `air_release`, `stealth_in` | come within 256 units; an area still hits them; Dispel and Discharge strip it |

```toml
[[ability]]
key = "fire_pot"
name = "Fire Pot"
slot = "secondary"
secondary_of = ["musket"]
aspect = "fire"
cooldown_ms = 8000
focus = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 250
projectile = { speed = 900, gravity = 0.8, radius = 4, lifetime_ms = 2000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [12, 6, 6] }, spread = 0, on_hit = [ { area = { shape = { sphere = { radius = 96 } }, origin = "impact", duration_ms = 4000, interval_ms = 1000, damage = { amount = 1, type = "fire", knockback = 0, stagger = 0 }, effects = [ { status = "burn", duration_ms = 3000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = true, exclude_actor = false } } ] }

[[ability]]
key = "frost_pot"
name = "Frost Pot"
slot = "secondary"
secondary_of = ["musket"]
aspect = "water"
cooldown_ms = 8000
focus = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 250
projectile = { speed = 900, gravity = 0.8, radius = 4, lifetime_ms = 2000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [12, 6, 6] }, spread = 0, on_hit = [ { area = { shape = { sphere = { radius = 112 } }, origin = "impact", damage = { amount = 2, type = "water", knockback = 40, stagger = 10 }, effects = [ { status = "chill", duration_ms = 6000, magnitude = 0, max_stacks = 3, stacking = "extend", target = "area" }, { status = "chill", duration_ms = 6000, magnitude = 0, max_stacks = 3, stacking = "extend", target = "area" } ], falloff = "none", max_targets = 8, requires_los = true, exclude_actor = false } } ] }

[[ability]]
key = "thorn_pot"
name = "Thorn Pot"
slot = "secondary"
secondary_of = ["musket"]
aspect = "grass"
cooldown_ms = 8000
focus = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 250
projectile = { speed = 900, gravity = 0.8, radius = 4, lifetime_ms = 2000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [12, 6, 6] }, spread = 0, on_hit = [ { area = { shape = { sphere = { radius = 96 } }, origin = "impact", damage = { amount = 2, type = "grass", knockback = 0, stagger = 10 }, effects = [ { status = "root", duration_ms = 1200, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = true, exclude_actor = false } } ] }

[[ability]]
key = "spark_pot"
name = "Spark Pot"
slot = "secondary"
secondary_of = ["musket"]
aspect = "electric"
cooldown_ms = 8000
focus = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 250
projectile = { speed = 900, gravity = 0.8, radius = 4, lifetime_ms = 2000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [12, 6, 6] }, spread = 0, on_hit = [ { area = { shape = { sphere = { radius = 128 } }, origin = "impact", damage = { amount = 2, type = "electric", knockback = 40, stagger = 20 }, effects = [ { status = "shock", duration_ms = 16, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = true, exclude_actor = false } } ] }

[[ability]]
key = "dust_pot"
name = "Dust Pot"
slot = "secondary"
secondary_of = ["musket"]
aspect = "ground"
cooldown_ms = 8000
focus = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 250
projectile = { speed = 900, gravity = 0.8, radius = 4, lifetime_ms = 2000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [12, 6, 6] }, spread = 0, on_hit = [ { area = { shape = { sphere = { radius = 112 } }, origin = "impact", duration_ms = 4000, interval_ms = 500, effects = [ { status = "slow", duration_ms = 1000, magnitude = 0.4, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = true, exclude_actor = false } } ] }

[[ability]]
key = "smoke_pot"
name = "Smoke Pot"
slot = "secondary"
secondary_of = ["musket"]
aspect = "air"
cooldown_ms = 8000
focus = 2
move_scale = 0.6
interrupt = "on_stagger"
[[ability.step]]
at_ms = 250
projectile = { speed = 900, gravity = 0.8, radius = 4, lifetime_ms = 2000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [12, 6, 6] }, spread = 0, on_hit = [ { area = { shape = { cylinder = { radius = 128, height = 128 } }, origin = "impact", duration_ms = 6000, interval_ms = 500, effects = [ { status = "stealth", duration_ms = 1000, magnitude = 256, max_stacks = 1, stacking = "refresh", target = "allies" } ], falloff = "none", max_targets = 8, requires_los = false, exclude_actor = false } } ] }
```

- **Uncertain: the Smoke Pot may be too strong.** Nothing in the simulation ends Hidden but
  its time and Dispel (the only reader of Stealth is the snapshot filter, gm-server
  session.rs 102: an attack does not end it), so a musketeer in the smoke shoots unseen from
  beyond 256 units; its bolts are seen in flight. To be judged in the arena before it ships;
  the fallback is a smaller cloud or 4 s.
- **References.** The smoke and the flash are First Person's root's grenades (Counter-Strike
  1.6); neither spell book has a thrown pot.

### 3.6 The pairs: blessings and curses for one and for many (need P1)

These are the book's middle: the blessing and the curse of each axis of 2.3, in the school
that owns it, as a form for one (a bolt: a zero packet with the status on hit, or a bolt that
hurts a little) and a form for many (an area). They live on the staff and the wand, whose
Weapon skill cell already holds one spell of every element, so **in Action and Classic none
of them can be reached without P1** (2.4, consequence 1): each is written so that P1 can
offer it beside today's spell, and the default stays today's. War Cry lives on the axes
beside Tiger Roar. All are data; the blessing bolts also need the minds' change of 3.1.5.

**In First Person three of them would play the day they are appended** (consequence 5): Cure,
Wilt and Haste shoot, and Water's, Grass's and Air's spells (Frost Nova, Briar Patch, Blink)
do not, so they would become those schools' First Person Weapon skill, and **Wilt would take
the Elder's First Person cell from Shield Charm**. Shown by the kit re-run of section 6. That
is why the pairs are built with P1 and not before: with P1 the player chooses, without it a
healer in First Person would be handed a curse.

#### 3.6.1 Bloodlust (`bloodlust`)

| | |
|---|---|
| For | Fury for one other body (today Fury exists only on oneself, through Primal Rage, which pays for it with Exposed). Fire's blessing; the pair of Wilt. |
| School, rung | Fire, IV |
| Holder, cell | Staff or wand, a Fire body; Weapon skill, chosen (P1) beside Fireball |
| Price, timing | 3 MP; 250 ms; cooldown 15 s; Fury 20% for 8 s on whoever it hits |
| Words | name "Bloodlust"; line "A spark of rage. Whoever it hits deals more damage for a while." |
| Build | **Needs P1**; data otherwise; the minds' change. |

```toml
[[ability]]
key = "bloodlust"
name = "Bloodlust"
slot = "active"
spell_of = ["staff", "wand"]
aspect = "fire"
cooldown_ms = 15000
focus = 3
move_scale = 0.7
interrupt = "on_damage"
[[ability.step]]
at_ms = 250
projectile = { speed = 1600, gravity = 0.1, radius = 6, lifetime_ms = 3000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [16, 4, -2] }, spread = 0.3, count = 1, on_hit = [ { status = { status = "fury", duration_ms = 8000, magnitude = 0.2, max_stacks = 1, stacking = "refresh", target = "hit" } } ] }
```

- **Look and sound.** Cast: `bolt` or `zap`, a fire glow at the tip. Release: `fire_release`
  small and `boon_land`. Travel: a single fire tongue, rising as it flies (not the
  Firebolt's streak). Impact: the Fury mark (a crimson jagged aura at the shoulders pulsing at
  1.5 Hz) and `fury_land` (a heartbeat thump and a low roar). End: `boon_end` pitched down.
- **Counters.** Weakened subtracts from it (a Weakened 25% under Fury 20% deals 5% less);
  Dispel strips it; thrown wide it angers a foe.
- **References.** Heroes III Bloodlust (Fire, 1: melee attack up, one or all) and Heroes IV
  Bloodlust (Chaos, 1), with its form for many, Bloodfrenzy (Chaos, 3). The plain word.

#### 3.6.2 War Cry (`war_cry`)

| | |
|---|---|
| For | Fury for many, none today. The blessing beside Tiger Roar's curse on the same weapon: the axe-bearer chooses whether to weaken them or to rouse his own. |
| School, rung | Plain, IV |
| Holder, cell | Axe or greataxe; Weapon skill, chosen (P1) beside Tiger Roar |
| Price, timing | 3 ST; 200 ms; cooldown 20 s; Fury 20% for 8 s on one's side within 256 units, oneself among them |
| Words | name "War Cry"; line "A cry that sends you and every ally near you into a fury for a while." |
| Build | **Needs P1**; data otherwise. It wants the roar clip of CLIP-GAPS lack 4, shared with Tiger Roar and Bellow. |

```toml
[[ability]]
key = "war_cry"
name = "War Cry"
slot = "active"
spell_of = ["axe", "greataxe"]
cooldown_ms = 20000
stamina = 3
move_scale = 0.5
interrupt = "on_stagger"
[[ability.step]]
at_ms = 200
[ability.step.area_effect]
shape = { cylinder = { radius = 256, height = 128 } }
origin = "self_feet"
effects = [ { status = "fury", duration_ms = 8000, magnitude = 0.2, max_stacks = 1, stacking = "refresh", target = "allies" } ]
falloff = "none"
max_targets = 8
requires_los = true
exclude_actor = false
```

- **Look and sound.** Wind-up (200 ms): the keyed roar (chest out, head back, arms spread).
  Release: `roar`; a ring in heal ink (a helpful area, IDENTITY rule 3) spreading from the feet
  to 256 units. Each ally touched: the Fury mark and a quiet `fury_land`.
- **Counters.** Dispel and Discharge; Weakened; it rouses only who stands near and in sight.
  Eight War Cries are one: a refreshed Fury keeps the largest (2.3).
- **References.** Heroes IV Bloodfrenzy (Chaos, 3); the cry before a charge is everyone's.

#### 3.6.3 Wilt (`wilt`)

| | |
|---|---|
| For | Weakened on one, by a spell (only Break Armor, a Signature, weakens one today). Grass's curse; the pair of Bloodlust. |
| School, rung | Grass, IV |
| Holder, cell | Staff or wand, a Grass body; Weapon skill, chosen (P1) beside Briar Patch |
| Price, timing | 3 MP; 250 ms; cooldown 12 s; Weakened 25% for 10 s |
| Words | name "Wilt"; line "A seed of blight. Whoever it hits deals less damage for a while." |
| Build | **Needs P1** in Action and Classic; data otherwise. In First Person it would play today for every Grass staff or wand body and take the Elder's cell from Shield Charm: built with P1. |

```toml
[[ability]]
key = "wilt"
name = "Wilt"
slot = "active"
spell_of = ["staff", "wand"]
aspect = "grass"
cooldown_ms = 12000
focus = 3
move_scale = 0.7
interrupt = "on_damage"
[[ability.step]]
at_ms = 250
projectile = { speed = 1500, gravity = 0.15, radius = 4, lifetime_ms = 3000, damage = { amount = 2, type = "grass", knockback = 20, stagger = 5 }, spawn = { weapon = [16, 4, -2] }, spread = 0.3, count = 1, on_hit = [ { status = { status = "weaken", duration_ms = 10000, magnitude = 0.25, max_stacks = 1, stacking = "refresh", target = "hit" } } ] }
```

- **Look and sound.** Cast: `bolt`. Release: `grass_release`. Travel: a small seed with a pair
  of leaves on a thin branching trail. Impact: `grass_impact` (the thock) and the Weakened mark
  (wilting thorny tendrils round the wrists and the weapon hand, the body's colours a little
  drained) with the falling creak (`grass_charge` pitched down).
- **Counters.** Fury makes up for it; Cleanse washes it off; a guard does not stop a bolt's
  status.
- **References.** Heroes III Weakness (Water, 2) and Heroes IV Weakness (Death, 2).

#### 3.6.4 Blight (`blight`)

| | |
|---|---|
| For | Weakened on many where the caster aims (Tiger Roar weakens only round the roarer). Grass's mass curse, the form for many of Wilt, a rung's price above it. |
| School, rung | Grass, IV (4 MP, the top of the rung) |
| Holder, cell | Staff or wand, a Grass body; Weapon skill, chosen (P1) |
| Price, timing | 4 MP; 400 ms; lasts 5 s; cooldown 20 s; Weakened 20% while inside and 2 s after |
| Words | name "Blight"; line "The ground where you aim withers. Whoever stands in it deals less damage." |
| Build | **Needs P1**; data otherwise. |

```toml
[[ability]]
key = "blight"
name = "Blight"
slot = "active"
spell_of = ["staff", "wand"]
aspect = "grass"
cooldown_ms = 20000
focus = 4
move_scale = 0.5
interrupt = "on_damage"
[[ability.step]]
at_ms = 400
[ability.step.area_effect]
shape = { cylinder = { radius = 144, height = 96 } }
origin = { aim = 500 }
duration_ms = 5000
interval_ms = 1000
effects = [ { status = "weaken", duration_ms = 2000, magnitude = 0.2, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = false
exclude_actor = false
```

- **Look and sound.** Cast (400 ms): `bolt`; the circle fills in grass colours, darkened.
  The field: branching lines grow out of the ground over 200 ms, then darken and wither back
  into it (grass's motion), over and over. Pulses: a quiet rustle (`grass_tick`). Mark:
  Weakened.
- **Counters.** Step out; Fury; it weakens the caster's own side too.
- **References.** Heroes IV Mass Weakness (Death, 4).

#### 3.6.5 Haste (`air_haste`)

| | |
|---|---|
| For | Quickened on one other body (today only on oneself, or on all near by the spear's Signature). Air's blessing; the pair of Slowed. |
| School, rung | Air, IV |
| Holder, cell | Staff or wand, an Air body; Weapon skill, chosen (P1) beside Blink |
| Price, timing | 3 MP; 200 ms; cooldown 15 s; Quickened 30% for 8 s on whoever it hits |
| Words | name "Haste"; line "A breath of wind. Whoever it hits moves faster for a while." |
| Build | **Needs P1** in Action and Classic; data otherwise; the minds' change. In First Person it would play today for Air staff and wand bodies (Blink does not shoot). The key is `air_haste` because `haste` is Quickening's. |

```toml
[[ability]]
key = "air_haste"
name = "Haste"
slot = "active"
spell_of = ["staff", "wand"]
aspect = "air"
cooldown_ms = 15000
focus = 3
move_scale = 0.8
interrupt = "on_damage"
[[ability.step]]
at_ms = 200
projectile = { speed = 2000, gravity = 0.05, radius = 6, lifetime_ms = 2000, damage = { amount = 0, type = "blunt" }, spawn = { weapon = [16, 4, -2] }, spread = 0.3, count = 1, on_hit = [ { status = { status = "haste", duration_ms = 8000, magnitude = 0.3, max_stacks = 1, stacking = "refresh", target = "hit" } } ] }
```

- **Look and sound.** Cast: `bolt`. Release: `air_release`. Travel: a quick curling ribbon in
  air core. Impact: the Quickened mark (today's brightening and thin pale streaks behind a
  moving body) and `boon_land` pitched up. End: `boon_end`.
- **Counters.** Slowed and Chilled multiply against it; Dispel strips it; thrown wide it
  speeds a foe.
- **References.** Heroes III Haste (Air, 1, one or all); Heroes IV Haste (Chaos, 1) and Speed
  (Nature, 1), with Mass Speed (Nature, 3). The plain word.

#### 3.6.6 Cutting Wind (`cutting_wind`)

| | |
|---|---|
| For | Exposed on many, none today. Air's curse; the pair of Hardened. |
| School, rung | Air, IV |
| Holder, cell | Staff or wand, an Air body; Weapon skill, chosen (P1) |
| Price, timing | 3 MP; 300 ms; cooldown 15 s; a cone of 220 units and 35 degrees; Exposed 6 s |
| Words | name "Cutting Wind"; line "A cutting wind in front of you. Whoever it catches loses the use of their armour." |
| Build | **Needs P1**; data otherwise. |

```toml
[[ability]]
key = "cutting_wind"
name = "Cutting Wind"
slot = "active"
spell_of = ["staff", "wand"]
aspect = "air"
cooldown_ms = 15000
focus = 3
move_scale = 0.5
interrupt = "on_damage"
[[ability.step]]
at_ms = 300
[ability.step.area_effect]
shape = { cone = { length = 220, half_angle = 35 } }
origin = "self_feet"
damage = { amount = 3, type = "air", knockback = 60, stagger = 10 }
effects = [ { status = "expose", duration_ms = 6000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ]
falloff = "none"
max_targets = 6
requires_los = true
exclude_actor = true
```

- **Look and sound.** Cast (300 ms): `bolt`; the true cone fills from the feet in air colours
  (A1 4.4: a cone is a sector from the feet). Release: streams of thin lines along the cone,
  curling at its far edge; `air_release` and a low whistle. Impact: the Exposed mark (a
  cracked ring at chest height in air's edge violet, shards falling slowly) and `air_tick`.
- **Counters.** Stay out of the cone; Exposed lifts weapon defence only: spells and a hammer
  hurt it as before; Cleanse.
- **References.** Heroes III Disrupting Ray (Air, 2: defence down, one) and Heroes IV
  Disrupting Ray (Death, 1).

#### 3.6.7 Cure (`cure`)

| | |
|---|---|
| For | Cleanse for one other body, at range (today only Purify round the caster, Healing Spring at the Rite, and the shrine). Water's blessing; the pair of Dispel. |
| School, rung | Water, IV (at the rung's lowest price: its worth is the cleanse) |
| Holder, cell | Staff or wand, a Water body; Weapon skill, chosen (P1) beside Frost Nova |
| Price, timing | 2 MP; 200 ms; cooldown 8 s; Cleanse, then Mending 3 a second for 6 s |
| Words | name "Cure"; line "A drop of clean water. Whoever it hits is cleansed and heals a little." |
| Build | **Needs P1** in Action and Classic; data otherwise. In First Person it would play today for Water staff and wand bodies (Frost Nova does not shoot). Its Regen lands on whoever it hits, as Mend's, so the minds already read it as a heal (kit.rs 159-165). |

```toml
[[ability]]
key = "cure"
name = "Cure"
slot = "active"
spell_of = ["staff", "wand"]
aspect = "water"
cooldown_ms = 8000
focus = 2
move_scale = 0.7
interrupt = "on_damage"
[[ability.step]]
at_ms = 200
[ability.step.projectile]
speed = 1600
gravity = 0.1
radius = 6
lifetime_ms = 3000
damage = { amount = 0, type = "blunt" }
spawn = { weapon = [16, 4, -2] }
spread = 0.3
on_hit = [
  { status = { status = "cleanse", duration_ms = 0, target = "hit" } },
  { status = { status = "regen", duration_ms = 6000, magnitude = 3, max_stacks = 1, stacking = "refresh", target = "hit" } },
]
```

- **Look and sound.** Cast: `zap` or `bolt`. Release: `water_release`. Travel: a water drop,
  a long thin diamond in water core. Impact: the cleanse's look (a heal ring sweeping up the
  body in 0.3 s, the harmful marks popping off) and `heal_land` pitched up; then Mending motes
  at each pulse.
- **Counters.** It takes only what can be taken (a blow's stagger is applied not dispellable,
  SKILLS.md review); thrown wide it cleanses a foe.
- **References.** Heroes III Cure (Water, 1: removes harmful spells and heals, one or all);
  Heroes IV Exorcism (Life, 1) and Heal (Life, 2).

#### 3.6.8 Discharge (`discharge`)

| | |
|---|---|
| For | Dispel on many, none today; the counter to a party under War Cries, Shield Charms and Tail Wind, and to a smoke. Electric's curse; the form for many of Dispel. |
| School, rung | Electric, IV |
| Holder, cell | Staff or wand, an Electric body; Weapon skill, chosen (P1) beside Thunderclap |
| Price, timing | 4 MP; 350 ms; cooldown 20 s; 128 units at the aim; strips every helpful effect from all in it |
| Words | name "Discharge"; line "A crackling burst where you aim that strips every helpful effect from all in it." |
| Build | **Needs P1**; data otherwise. |

```toml
[[ability]]
key = "discharge"
name = "Discharge"
slot = "active"
spell_of = ["staff", "wand"]
aspect = "electric"
cooldown_ms = 20000
focus = 4
move_scale = 0.5
interrupt = "on_damage"
[[ability.step]]
at_ms = 350
[ability.step.area_effect]
shape = { cylinder = { radius = 128, height = 128 } }
origin = { aim = 500 }
damage = { amount = 2, type = "electric", knockback = 40, stagger = 10 }
effects = [ { status = "dispel", duration_ms = 0, target = "area" } ]
falloff = "none"
max_targets = 8
requires_los = true
exclude_actor = true
```

- **Look and sound.** Cast (350 ms): `bolt`; the circle fills in electric colours. Release: a
  jagged star of forks over the circle, a flash; `electric_impact`. Each body in it: the
  Dispel's look (a violet-grey ring falling down the body, its boons' marks shattering) and
  the falling glassy pop.
- **Counters.** Stand apart; blessings cast again; it strips the caster's own side if they
  stand in it.
- **References.** Heroes III Dispel at its higher mastery (Water, 1, all); Heroes IV Mass
  Dispel (Order, 3) and Mass Cancellation (Death, 3).

### 3.7 The great spells (need P2)

Rung V for the elements: no element has a signature today (1.1). Each school's great spell is
its field or burst at its largest, cast slowly and in the open: 600 to 800 ms with the
library's held cast (`Spell_Simple_Idle_Loop`, unused today), the staff's head glowing in the
element's core the whole time, the true circle (192 units) at the aim filling over the cast,
and any damage breaking it. Each is a **form of the staff's Essence** (`essence_of =
["staff"]`) of its element, beside Seal of Silence: today the first form wins and every staff
wakes Seal of Silence (`form_for`), so **each needs P2** (the Rite's choice of form). Shared
by all six: Signature; 60% of mana; cooldown 40 s; aim within 600 units; friendly fire, the
caster too if it stands in it. The ladder within a school reads across the book: Fireball
(IV, the staff) and Fire Ring (IV, the hammer) to Firestorm (V); Hoarfrost (IV) to Hailstorm
(V); Storm Circle (IV) to Thunderstorm (V); Quicksand and the Powder Keg's fuse to Earthquake
(V); Updraft and Cutting Wind (IV) to Tempest (V); Entangle and Briar Patch (IV) to
Overgrowth (V).

| Row | What it does | Words: line | Release sound | Mark | Counter |
|---|---|---|---|---|---|
| Firestorm | after 800 ms, 8 Fire falling off from the middle, and Burning 2 a second for 6 s | "A long cast, then fire falls where you aim and burns everyone under it, you too." | `fire_release` over `fire_impact`, a camera impulse | Burning | the 800 ms circle: leave it, or break the cast |
| Hailstorm | for 4 s, 3 Water and a layer of Chilled each second: three seconds under it freezes | "Hail falls where you aim for a few seconds. Whoever stays under it freezes." | `water_impact` at each pulse | Chilled, Frozen | leave before the third second; the Chill immunity |
| Overgrowth | at once Rooted 2.5 s and 3 Grass; then 6 s of thorns: 1 Grass and Weakened 20% while inside | "Vines erupt where you aim, root everyone, and keep sapping their strength." | `grass_impact` and a long creak (`grass_charge`) | Rooted, Weakened | the diminishing returns on Root; Cleanse; walk out once free |
| Thunderstorm | for 5 s, 4 Electric and Shocked each second | "A storm breaks where you aim. Lightning strikes everyone under it again and again." | `electric_impact` at each pulse | Shocked | leave; do nothing a shock breaks |
| Earthquake | 1.3 s after the cast the spot bursts: 9 Ground and Knocked Down 1.5 s | "The ground where you aim bursts a moment later. Move off it or be knocked down." | `ground_impact`, a camera impulse | Knocked Down | the 1.3 s: move off it (the Warden's Quake, for a player) |
| Tempest | 400 ms after the cast: 4 Air, Airborne 0.9 s and Exposed 8 s | "A gale gathers where you aim, then throws everyone in it into the air, armour torn." | `air_charge` rising, then `air_release` | Airborne, Exposed | the 0.4 s and the long cast; Cleanse for the Exposed |

```toml
[[ability]]
key = "firestorm"
name = "Firestorm"
slot = "active"
essence_of = ["staff"]
aspect = "fire"
cooldown_ms = 40000
focus_share = 600
move_scale = 0.2
interrupt = "on_damage"
[[ability.step]]
at_ms = 800
area_effect = { shape = { cylinder = { radius = 192, height = 128 } }, origin = { aim = 600 }, damage = { amount = 8, type = "fire", knockback = 160, stagger = 20 }, effects = [ { status = "burn", duration_ms = 6000, magnitude = 2, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "linear", max_targets = 8, requires_los = false, exclude_actor = false }

[[ability]]
key = "hailstorm"
name = "Hailstorm"
slot = "active"
essence_of = ["staff"]
aspect = "water"
cooldown_ms = 40000
focus_share = 600
move_scale = 0.2
interrupt = "on_damage"
[[ability.step]]
at_ms = 700
area_effect = { shape = { cylinder = { radius = 192, height = 160 } }, origin = { aim = 600 }, duration_ms = 4000, interval_ms = 1000, damage = { amount = 3, type = "water", knockback = 0, stagger = 10 }, effects = [ { status = "chill", duration_ms = 6000, magnitude = 0, max_stacks = 3, stacking = "extend", target = "area" } ], falloff = "none", max_targets = 8, requires_los = false, exclude_actor = false }

[[ability]]
key = "overgrowth"
name = "Overgrowth"
slot = "active"
essence_of = ["staff"]
aspect = "grass"
cooldown_ms = 40000
focus_share = 600
move_scale = 0.2
interrupt = "on_damage"
[[ability.step]]
at_ms = 700
area_effect = { shape = { cylinder = { radius = 176, height = 96 } }, origin = { aim = 600 }, damage = { amount = 3, type = "grass", knockback = 0, stagger = 20 }, effects = [ { status = "root", duration_ms = 2500, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = false, exclude_actor = false }
[[ability.step]]
at_ms = 700
area_effect = { shape = { cylinder = { radius = 176, height = 96 } }, origin = { aim = 600 }, delay_ms = 1000, duration_ms = 6000, interval_ms = 1000, damage = { amount = 1, type = "grass", knockback = 0, stagger = 0 }, effects = [ { status = "weaken", duration_ms = 1500, magnitude = 0.2, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = false, exclude_actor = false }

[[ability]]
key = "thunderstorm"
name = "Thunderstorm"
slot = "active"
essence_of = ["staff"]
aspect = "electric"
cooldown_ms = 40000
focus_share = 600
move_scale = 0.2
interrupt = "on_damage"
[[ability.step]]
at_ms = 700
area_effect = { shape = { cylinder = { radius = 192, height = 160 } }, origin = { aim = 600 }, duration_ms = 5000, interval_ms = 1000, damage = { amount = 4, type = "electric", knockback = 40, stagger = 15 }, effects = [ { status = "shock", duration_ms = 16, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = false, exclude_actor = false }

[[ability]]
key = "earthquake"
name = "Earthquake"
slot = "active"
essence_of = ["staff"]
aspect = "ground"
cooldown_ms = 40000
focus_share = 600
move_scale = 0.2
interrupt = "on_damage"
[[ability.step]]
at_ms = 600
area_effect = { shape = { cylinder = { radius = 192, height = 96 } }, origin = { aim = 600 }, delay_ms = 1300, damage = { amount = 9, type = "ground", knockback = 300, stagger = 0 }, effects = [ { status = "knockdown", duration_ms = 1500, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = false, exclude_actor = false }

[[ability]]
key = "tempest"
name = "Tempest"
slot = "active"
essence_of = ["staff"]
aspect = "air"
cooldown_ms = 40000
focus_share = 600
move_scale = 0.2
interrupt = "on_damage"
[[ability.step]]
at_ms = 700
area_effect = { shape = { cylinder = { radius = 192, height = 160 } }, origin = { aim = 600 }, delay_ms = 400, damage = { amount = 4, type = "air", knockback = 0, stagger = 0 }, effects = [ { status = "launched", duration_ms = 900, magnitude = 360, max_stacks = 1, stacking = "refresh", target = "area" }, { status = "expose", duration_ms = 8000, magnitude = 1, max_stacks = 1, stacking = "refresh", target = "area" } ], falloff = "none", max_targets = 8, requires_los = false, exclude_actor = false }
```

- **Look, beat by beat, for all six.** Cast (600 to 800 ms): the held cast, the staff's head
  in the element's core, `<element>_charge` from the first tick; the circle at the aim
  filling in the school's colours with the caster's rim. Release: the school's release patch
  over its impact patch, the heaviest of the school; a camera impulse for whoever is inside.
  The field or burst in the school's shape language at its largest (tongues falling, hail as
  six-fold shards falling and shattering, vines branching out of the floor, zigzags striking,
  slabs and radial cracks, ribbons spiralling up). Marks: its statuses'.
- **References.** Firestorm: Heroes III Inferno and Armageddon (Fire, 4), Heroes IV Inferno
  (Chaos, 4) and Armageddon (Chaos, 5); bounded here to 192 units (an area is at most 512,
  VOCABULARY.md 11). Earthquake: Heroes III Earthquake (Earth, 3, against walls) and Meteor
  Shower (Earth, 4). Thunderstorm: Chain Lightning in spirit (Heroes III Air, 4; IV Chaos, 5).
  Hailstorm, Overgrowth and Tempest: in neither book.

### 3.8 What needs code (kept apart: no rows)

Good ideas of the references that no row on today's six verbs and twenty statuses can be.
Each says what it needs; none is proposed for the first batch.

| Idea | In the references, and elsewhere | What it needs | Size |
|---|---|---|---|
| A wall that blocks bodies and bolts for a few seconds | Heroes III Force Field (Earth, 3); everyone's | A seventh verb, or an area parameter `solid`, that adds a box to the collision world for its time; the nav grid's answer (minds walk round it); the client draws and predicts it; on the wire | large: it touches movement prediction (PROTOCOL.md 7.5) |
| A line of fire across the caster's facing | Heroes III Fire Wall (Fire, 2) | `Shape::Box` turned by the area's direction: today it is world-aligned (zone.rs 2571-2580); the client's turned quad (the wire already carries the yaw) | small; it also makes lines of thorns and of frost |
| A mine that waits for the first body | Heroes III Land Mine (Fire, 3) | An area parameter: pulse when a body first overlaps, then end (zone.rs `pulse_areas`); seen by its owner's side only (a wire flag) | small to medium |
| Chain Lightning, a bolt that leaps from body to body | Heroes III (Air, 4), IV (Chaos, 5) | A projectile parameter `chain { jumps, radius, falloff }`: VOCABULARY.md 5.2 forbids projectiles that spawn projectiles, so the same bolt re-aims at the nearest body not yet hit | medium; a vocabulary change |
| A pull: vines or an undertow drawing a body in | everyone's | A written range for knockback that allows a pull (VOCABULARY.md 11 names none; a negative knockback would pull today, untested), or a verb that moves another body | small, and a rule |
| An aura that walks with its owner | Heroes III Fire Shield (Fire, 4), loosely | An area parameter `follows`: the origin is the owner's feet at each pulse (today an area stays where it was cast, zone.rs 1836-1861) | small to medium; it unlocks a blessing that walks with the party |
| Sleep or Blind: a long control that any damage ends | Heroes III Blind (Fire, 2); IV Blind (Order, 4) | A twenty-first status, or a flag on a status slot that ends it on damage; its mark; its kind under the diminishing returns | medium |
| Reflection: damage or a spell sent back | Heroes III Fire Shield, Magic Mirror (Air, 5); IV Pain Mirror (Order, 5), Retribution (Life, 2) | A twenty-first status that returns a share of each blow to its striker | medium |
| Summons: an elemental, a beast, an illusion | Heroes III Summon Elemental (each school, 5), Clone (Water, 4); IV many | A seventh verb that puts a creature under the caster for a time (the companions' machinery exists, COMPANIONS.md) | large; and a rule |
| Raising the fallen | Heroes III Resurrection (Earth, 4); IV Guardian Angel, Divine Intervention (Life, 5) | A revive verb, and a rule: death is the zone's respawn today, and a raise inside the Warden's fight changes the dungeon's numbers | large; the owner's rule |
| Moving another body to a point | Heroes III Teleport (Water, 3) | A verb that moves another body (`MoveSelf` moves only the actor) | medium |
| Draining mana | Heroes IV Power Drain (Order, 2), Spell Shackle (Chaos, 2), Magic Leech (Death, 3) | A packet on the mana pool; and a rule: mana comes back only at rest here, so a drain is crueller than in a game that regenerates it | medium; the owner's rule |
| Draining life | Heroes IV Vampiric Touch (Death, 4), Life Drain (Death, 2) | A heal on damage dealt (a status, or a field on the packet) | medium |
| A curse that spares one's own side | Heroes IV's Mass curses touch enemies only | A status target `foes` (Taunt's check, zone.rs 2027-2039, made general) | small code, but it bends friendly fire (VOCABULARY.md 8): not proposed |

---

## 4. A first batch: thirteen rows

| # | Row | Entry | Cell | Hole it fills | Build |
|---|---|---|---|---|---|
| 1 | Powder Pot | 3.1.1 | musket, Second move | First Person musketeers (Brute, Soldier, Whelp, Thief) | data only |
| 2 | Double Charge | 3.1.2 | musket, Weapon skill | the same | data only |
| 3 | Powder Keg | 3.1.3 | musket, Signature | the same | **P3**, then data only |
| 4 | Force Blast | 3.1.4 | staff, Second move (First Person) | the Sorceress in First Person | data only |
| 5 | Shield Charm | 3.1.5 | staff and wand, Weapon skill | the Elder in First Person; casters of no element; a blessing for one | data only; **the minds' two lines** |
| 6 | Pinning Shot | 3.2.1 | bow, Second move | the Huntress, every style | data only |
| 7 | Blunt Bolt | 3.2.2 | crossbow, Second move | the Veteran, every style | data only |
| 8 | Trip | 3.2.3 | spear, Second move | the Whelp | data only (a keyed clip wanted) |
| 9 | Hew | 3.2.4 | big two-handers, Second move | the Brute | data only |
| 10 | Skewer | 3.3.1 | bow, Weapon skill | the Huntress in First Person; bows of five elements | data only |
| 11 | Throat Strike | 3.3.2 | dagger, Weapon skill | daggers of five elements; silence for one | data only |
| 12 | Quicksand | 3.4.1 | hammers, Weapon skill (Ground) | slowing ground; Ground's curse for many | data only |
| 13 | Fire Ring | 3.4.2 | hammers, Weapon skill (Fire) | burning ground | data only |

**Why these.**

- **They fill every hole of every starter kit in every style.** After them no starter body
  kicks for want of a second move (4 of 4 in Action and Classic), and none has an empty cell
  in First Person (17 of 17: rows 1 to 7 and 10). Each takes nothing from anyone: every one
  lands in a cell that is the Kick or empty today (2.4).
- **They show the book's shape.** The ladder within one family: the musket's Pot (III, small,
  at once), Charge (IV), Keg (V, great, after a fuse). A school read off a weapon: the hammer's
  ground of Ground and of Fire. A blessing for one beside today's form for many (Shield Charm
  and War Standard). The ground as a tool five times (Pot, Keg, Quicksand, Fire Ring, and the
  Keg's fuse circle). Two curses for one that did not exist (Throat Strike's Silence,
  Pinning Shot's Root).
- **They can be judged without upsetting the arena.** None changes a preset: the arena's
  gated legs fight presets in nothing (`play`, gm-bot tests/arena.rs 46-55), and appended rows
  move no row's index (stored builds name abilities by position). All are data only but two:
  the Powder Keg waits for P3 (one sentence of START.md 3.2) and Shield Charm for the minds'
  change (3.1.5). If Josip declines P3, the batch is twelve.

**Not in the first batch.** The pairs (3.6) and the great spells (3.7) need P1 and P2, which
are code packages of their own (the build's choice through the hub and the wire, the rite
card): they are **batch two (with P1) and three (with P2)**, and they are the heart of the
book. The pots by school (3.5) change three starter bodies' First Person second move: they
follow the Powder Pot once it is judged. Hoarfrost, Storm Circle, Updraft and Shatter follow
Quicksand and Fire Ring on the same recipe.

**How each is tested against the arena's gates.**

1. **The fast lane**, as for any content change: `gm-tools content check` (VOCABULARY.md 11 at
   load), the fixture mirror (`crates/gm-core/src/sim/test_content.rs` mirrors every shipped
   row field by field: change both), `gm-tools words check`, the bundle rebuilt with
   `assets/content/VERSION` + 1 and reproduced, `gm-tools budget check`, and the three pinned
   tests of 2.4 changed on purpose (worn.rs 277, 475, 492).
2. **The arena gate unchanged**: `scripts/check-matrix.sh` on `main` and on the branch with the
   same seeds. No preset's kit changes, so the counts must be the same; a difference is a
   finding (something besides the rows moved), not noise.
3. **The catalogue round**: a new ignored test in `crates/gm-bot/tests/arena.rs`, written as
   `open_hands` is (lines 359-450): each holder below in the weapon that brings the row,
   against each of the seven presets in their own gear, both sides, `ARENA_SEEDS=6`, 60 s, on
   `main` (the cell as it is today) and on the branch. **Proposed bar**: no matchup's share
   of the kills moves by more than 10 points, and no holder's mean share passes 60% (MATRIX.md
   1 and 11: a counter tilts a fight, it does not decide it). The bar is a proposal: Josip
   sets it.
4. **The dummy** (MATRIX.md 9.1): each row's damage a use and a second, read at the practice
   ground's dummies on the Brute, the Sorceress and the Elder at their suggested spreads; and
   each status's length at Spirit 5, 10 and 25 (the status factor, 1.15 to 0.6).
5. **The journey**: `scripts/check-journey.sh` and the own-part table (COMPANIONS.md 11) for
   the bodies whose cells change (the Brute, the Veteran, the Huntress and the Whelp in
   Action; the eight bodies in First Person if the journey bot plays that style: to check).
6. **Feel**: a 1080p reel and a WAV of each row for Josip, once the standard's machinery
   (A1 P1, P8, P9, P12) can show it. PLAN.md 11.6: feel is judged by people.

| Row | Holder in the catalogue round | What to watch |
|---|---|---|
| Powder Pot, Double Charge | musketeer (a Soldier of no element, First Person) in a musket | a rush thrown back short; the thrower in its own blast; Double Charge against the dashers (blade, shade) |
| Powder Keg | the same, its form given as worn.rs's test gives one (`essence_of`) | knockdowns under the diminishing returns; how many leave the circle in its 1.2 s |
| Force Blast, Shield Charm | frostweaver turned to First Person in a test build (its staff then gives Ice Shard, Force Blast, Shield Charm, Seal of Silence); mender in First Person with wand and focus | does the blast keep the blade off; after the minds' change, who the charm lands on |
| Pinning Shot, Skewer | blade in a bow (as `open_hands` has it) | rooted seconds a fight; bodies hit per Skewer |
| Blunt Bolt | blade in a crossbow | staggers a fight |
| Trip | blade in a spear | knockdowns a fight; parries against it |
| Hew | ironclad in a greatsword, no shield | guards broken a fight |
| Throat Strike | blade (Water) in a dagger | silenced seconds on the frostweaver and the shaman |
| Quicksand | ironclad (Ground) in a hammer | **the one to watch**: a slowing field attacks the frostweaver's kite, the mechanism of MATRIX.md 11's second leg (not the gate, which fights in nothing, but the same matchup in gear) |
| Fire Ring | shaman turned to Fire, in its hammer | damage a field; how long the minds stand in it |

---

## 5. What was left out, and why

**By the game's rules** (not by code):

- **Luck and morale** (Fortune, Misfortune, Mirth, Sorrow and their mass forms): no chance in
  damage (MATRIX.md 1.5) and no morale.
- **Immunity** (Anti-Magic, Sanctuary, a ward that makes immune): "No immunity" (MATRIX.md
  1.4). A resistance by school would be a new status, and "ward" is a banned word besides.
- **Instant death and one-shot spells** (Hand of Death, Disintegrate, Implosion at their
  size): health is 70 to 150, and "everything can be killed by anything, slower".
- **Spells of the adventure map** (Visions, View Air and Earth, Disguise, Fly, Water Walk,
  Dimension Door, Town Portal, Town Gate, Summon and Scuttle Boat, Pathfinding, Terrain
  Walk): there is no adventure map; travel is the world's, and the game has no travel fees
  or level-skips (PLAN.md 0).
- **Spells against a kind of creature** (Holy Word, Holy Shout, Destroy Undead, Death
  Ripple, Slayer, Banish): there are no creature kinds.
- **Spells on the whole field** (Armageddon on everything, Plague, Mana Flare): an area is at
  most 512 units (VOCABULARY.md 11); Firestorm is the bounded form.
- **Taking another's body** (Hypnotize, Berserk, Steal Enchantment's gift to a random
  friend): no mind drives a player's body; Taunt is the nearest, and it exists (Bellow).

**By choice:**

- **Elemental arrows for the bow, elemental stabs for the dagger**: they repeat the staff's
  bolts (Firebolt burns, Ice Shard chills, Thorn bleeds); one plain row a weapon (Skewer,
  Throat Strike) fills the hole without repeating anything.
- **Elemental second moves for the crossbow, the spear and the two-handers**: the plain rows
  fill the cells, and an element's row there would take the cell from the plain row (2.4,
  consequence 3) for no new idea.
- **A Water spell for the sword**: it would take Illusion Slash from every Water Soldier, and
  Water is the Soldier's suggested element; MATRIX.md 14 keeps his Water a defence.
- **New body skills**: the presets' kits are what the arena measures (MATRIX.md 10), and every
  body's skill is a decided row of `bodies.toml`.
- **New weapons and off-hand things** (a tome, a horn, a sling): an item, a model and a price
  each, art and economy, not abilities.
- **The wand's own page, apart from the staff's**: it would take Briar Patch from the Elder;
  P1 offers the same choice and takes nothing.
- **Stone Skin, Ground's blessing for one**: Shield Charm is the plain form and Harden the
  form for oneself; a third is not earned.
- **A mass Haste of Air**: Tail Wind exists. **A slowing bolt**: the guns' hits, Venom Bolt
  and Pinning Shot cover the curse for one.
- **Tiers of one spell** (a lesser and a greater Fireball): the ladder is the cell, and a
  school's greater form is its great spell (3.7), not a copy with larger numbers.

**Needs code**, kept apart in 3.8: walls, a turned line of fire, mines, Chain Lightning, a
pull, an aura that walks with its owner, Sleep, reflection, summons, raising the fallen,
moving another body, draining mana or life, and a curse that spares one's own side.

---

## 6. How this page was made and checked

**Read** at `main` `01c8fb99`: `assets/content/abilities.toml` (all 97 rows), `bodies.toml`,
`items.toml`, `anims.toml`, `assets/words/en.toml` and `lint.toml`; docs VOCABULARY.md (all),
MATRIX.md (all), BODIES.md (all), SKILLS.md (all), MODES.md 1 to 5 and 13, GEAR.md 5 to 7,
WORDS.md 1 to 4, START.md (all), HANDOVER.md (all), PLAN.md 0, 3, 4 and 11.6, CONTRIBUTING.md;
the code that decides homes and rules: `gm-content` `worn.rs` and `lib.rs` (the loader's
schema), `gm-core` `build.rs`, `vocab.rs`, `status.rs`, `sim/zone.rs` (areas, bolts, damage,
statuses), `sim/mover.rs`, `gm-ai` `kit.rs`, `gm-hub` `hub/mod.rs`, `gm-bot` `tests/arena.rs`.
And the team's drafts: KITS.md, AUDIT.md and `audit.toml`, IDENTITY.md, CLIP-GAPS.md,
A1-machinery-study.md.

**Counted** with read-only Python against those tables: the team's `tools/gamedata.py` and
`tools/holders.py` (the kit rules reproduced), and five scripts of this package in the
session's scratchpad (`kitmatrix.py`, `holes.py`, `counts.py`, `statuses2.py`, `fpcount.py`;
their outputs are kept in `logs/A3-catalogue/`). The checker of
the next paragraph is kept beside the team's tools: `tools/catalogue_check.py`
(`python3 -I tools/catalogue_check.py CATALOGUE.md [key,key,...]`; with keys it re-runs the
kits for those rows only).

**The rows were checked** by a Python mirror of the loader, not by the loader (nothing was
built: this package builds and runs nothing in the repository): every field name and shape
of `gm-content` lib.rs 250-700 (`deny_unknown_fields` everywhere), every range of
VOCABULARY.md 11 and of `validate_verb` (vocab.rs 908-1029), the rules of
`ContentPack::validate` (an element's packets, a guard's one step), an area that does
something, a status's duration, a bolt's `range` within its flight, unique keys and names
against today's 97 rows and `en.toml`, the lengths and the banned words of `lint.toml`. The
mirror can be wrong where the loader is subtler; the coder's `gm-tools content check` is the
proof. Result: **37 rows and 37 words rows, no problem found** by the mirror.

**The homes were checked** by appending the rows to the team's kit model (`gamedata.py`, the
rules of `worn_of`) and comparing every starter kit and every weapon-by-element cell, in
Action and in First Person, before and after:

- **All 37 rows: no cell that holds something today changes** (0 of 154 changed cells held
  anything but the Kick or nothing). 21 starter cells change, all of them holes: 4 in Action
  and Classic, 17 in First Person. Eleven rows fill no cell without P1 or P2 (Bloodlust, War
  Cry, Blight, Cutting Wind, Discharge, the six great spells); Cure, Wilt and Haste fill First
  Person cells at once (3.6).
- **The first batch alone (13 rows)** closes the same 21 starter holes, 142 weapon-by-element
  cells in all, again with no filled cell changed; the Elder's First Person Weapon skill is
  Shield Charm.

The model reproduces `worn_of` and not the hub's refusals (a firearm worn in Action is refused
at the hub and is ignored here).

**The references**, read and not copied (nothing of theirs is saved here): the Heroes III
spell list at heroes.thelazy.net (<https://heroes.thelazy.net/index.php/Spells>), and the
Heroes IV schools at Age of Heroes (<http://www.heroesofmightandmagic.com/heroes4/spells_life.shtml>
and its pages for
[order](http://www.heroesofmightandmagic.com/heroes4/spells_order.shtml),
[death](http://www.heroesofmightandmagic.com/heroes4/spells_death.shtml),
[chaos](http://www.heroesofmightandmagic.com/heroes4/spells_chaos.shtml) and
[nature](http://www.heroesofmightandmagic.com/heroes4/spells_nature.shtml)). Qualities taken:
schools by element (III) and by alignment (IV); five levels priced 2, 3, 5, 8, 12 (IV);
higher levels gated by a skill (III's Wisdom, IV's school skill); a blessing and its curse on
the same level of opposed schools (IV: Bless and Curse, Spiritual Armor and Disrupting Ray,
Exorcism and Cancellation); the form for many two levels above the form for one (IV: Bless
and Mass Bless, Slow and Mass Slow); the ground as a tool (Quicksand, Fire Wall, Land Mine,
Force Field, Earthquake). Spells named in the entries are named as where an idea also exists;
no spell list is reproduced.

### 6.1 The words, as `en.toml` rows

```toml
[ability.powder_pot]
name = "Powder Pot"
line = "Throw a pot of powder. It bursts where it lands and throws back everyone near."
[ability.double_charge]
name = "Double Charge"
line = "Load a second charge behind the ball: a slow, heavy shot that goes through."
[ability.powder_keg]
name = "Powder Keg"
line = "Throw a keg on a burning fuse. Soon after, it knocks everyone near off their feet."
[ability.force_blast]
name = "Force Blast"
line = "A blast of plain force from the staff that throws back whoever it hits."
[ability.shield_charm]
name = "Shield Charm"
line = "Throw a charm. Whoever it hits takes less damage for a while."
[ability.pinning_shot]
name = "Pinning Shot"
line = "An arrow that pins whoever it hits to the spot for a moment."
[ability.blunt_bolt]
name = "Blunt Bolt"
line = "A blunt-headed bolt that knocks the wind out of whoever it hits."
[ability.trip]
name = "Trip"
line = "Sweep the shaft low and take the legs out from under whoever stands in front."
[ability.hew]
name = "Hew"
line = "A slow two-handed chop that cannot be parried. A guard pays twice for it."
[ability.skewer]
name = "Skewer"
line = "A full draw. The arrow goes through up to three enemies in a line."
[ability.throat_strike]
name = "Throat Strike"
line = "A stab at the throat. Whoever you hit cannot cast for a few seconds."
[ability.shatter]
name = "Shatter"
line = "A crushing blow that breaks every helpful effect on whoever it hits."
[ability.quicksand]
name = "Quicksand"
line = "The ground where you aim turns to sand. Whoever wades through it is slowed."
[ability.fire_ring]
name = "Fire Ring"
line = "A ring of flames rises where you aim and burns everyone who stays inside."
[ability.hoarfrost]
name = "Hoarfrost"
line = "Frost spreads over the ground where you aim. Stay on it and you freeze."
[ability.storm_circle]
name = "Storm Circle"
line = "Lightning strikes where you aim, again and again, breaking whatever anyone was doing."
[ability.updraft]
name = "Updraft"
line = "Wind gathers where you aim, then throws everyone in it into the air."
[ability.fire_pot]
name = "Fire Pot"
line = "Throw a pot of fire. It leaves a patch of flames where it bursts."
[ability.frost_pot]
name = "Frost Pot"
line = "Throw a pot of frost. It chills everyone near where it bursts."
[ability.thorn_pot]
name = "Thorn Pot"
line = "Throw a pot of seeds. Thorns burst up where it lands and root everyone near."
[ability.spark_pot]
name = "Spark Pot"
line = "Throw a pot of lightning. Its flash breaks whatever everyone near was doing."
[ability.dust_pot]
name = "Dust Pot"
line = "Throw a pot of dust. Whoever walks through the cloud is slowed."
[ability.smoke_pot]
name = "Smoke Pot"
line = "Throw a pot of smoke. Allies inside cannot be seen from afar."
[ability.bloodlust]
name = "Bloodlust"
line = "A spark of rage. Whoever it hits deals more damage for a while."
[ability.war_cry]
name = "War Cry"
line = "A cry that sends you and every ally near you into a fury for a while."
[ability.wilt]
name = "Wilt"
line = "A seed of blight. Whoever it hits deals less damage for a while."
[ability.blight]
name = "Blight"
line = "The ground where you aim withers. Whoever stands in it deals less damage."
[ability.air_haste]
name = "Haste"
line = "A breath of wind. Whoever it hits moves faster for a while."
[ability.cutting_wind]
name = "Cutting Wind"
line = "A cutting wind in front of you. Whoever it catches loses the use of their armour."
[ability.cure]
name = "Cure"
line = "A drop of clean water. Whoever it hits is cleansed and heals a little."
[ability.discharge]
name = "Discharge"
line = "A crackling burst where you aim that strips every helpful effect from all in it."
[ability.firestorm]
name = "Firestorm"
line = "A long cast, then fire falls where you aim and burns everyone under it, you too."
[ability.hailstorm]
name = "Hailstorm"
line = "Hail falls where you aim for a few seconds. Whoever stays under it freezes."
[ability.overgrowth]
name = "Overgrowth"
line = "Vines erupt where you aim, root everyone, and keep sapping their strength."
[ability.thunderstorm]
name = "Thunderstorm"
line = "A storm breaks where you aim. Lightning strikes everyone under it again and again."
[ability.earthquake]
name = "Earthquake"
line = "The ground where you aim bursts a moment later. Move off it or be knocked down."
[ability.tempest]
name = "Tempest"
line = "A gale gathers where you aim, then throws everyone in it into the air, armour torn."
```
