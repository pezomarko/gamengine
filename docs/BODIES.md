# Bodies, gear skills and the softer matrix (v1, 2026-10-19)

Status: **taken in words** ("everything seems ok to me", 2026-10-19) and **being built**;
section 6 says what stands as built and where it departs from the plan. The review it comes from is the artifact "Gear and Body Redesign" (v2, with the
eight concept sheets); this is its implementation plan. It stands on GEAR.md 2 and 12
(the weapon brings the primary, there is no armour class), MATRIX.md 2, 3, 5, 6 and 9,
ITEMS.md 3 and PLAN.md 0. It moves three decided things on purpose and says so in 1.

## 1. What changes, in one paragraph

A player no longer picks a preset. They pick a **body** (eight, each a frame, five
attribute floors and one body skill), put thirty points on the attributes, and pick the
element, all on the creation screen. The weapon in hand brings the primary **and the
secondary**; the off hand brings the guard and overrides the secondary where it holds one;
the body skill fills the first active; points buy spells and a second element and nothing
else. A caster weapon's bolt and blast are the body's element, so a mender with a staff and
Electric has Spark and Thunderclap for free. Armour carries a **base mitigation** of its
type. The element matrix softens to **0.75 / 1.25** and the gear term widens to **1.5×**
against nothing. The three decided things that move: MATRIX.md principle 1 (counters no
longer move damage more than stats; the attribute band is the largest lever), PLAN.md 0's
25% gear edge (50%), and MATRIX.md 9's presets (bots' and creatures' only).

The director's reading of the mender after this: it does not trade staff blows with a
brute; it is thin and ranged, and wins by execution, kiting a big slow body with elemental
bolts. The arena's brain plays every build as a duelist (MATRIX.md 15), so the measured
mender row will stay low until the brain kites; the number to read after this job is the
mender's share with a kiting brain, or a human's, not the round robin's.

## 2. The constants (step 1, half a day)

- `gm_core::matrix::ELEMENT_MATRIX` (matrix.rs 75): every 2.0 → **1.25**, every 0.5 →
  **0.75**. `element_mult` and `Aspects::mult_against` are unchanged. The tests that
  assert a 4× hole or a 0.25× wall assert 1.5625 and 0.5625. MATRIX.md 5's table is
  rewritten with the same shape (every element beats one, is beaten by one, none further
  than one step from even) and principle 1 becomes: *stats and gear move damage as much as
  counters do; a counter tilts a fight, it does not decide it.* Logged as MATRIX.md v8.
- `Gear::SCALE` (matrix.rs 381): 2000 → **1100**. With `Gear::MAX` 250 standing, top
  against nothing is (1350/1100)² = 1.51, top against iron-and-oak (1350/1140)² = 1.40.
  ITEMS.md 3.1's bounds and the item words' scale (`e / 20` per cent, `100·e/(2000+e)`)
  are recomputed from `SCALE`, not retyped. PLAN.md 0's "25% at most" becomes 50%.
- The arena's cycle test (`gm-bot/tests/arena.rs`) asks for legs of 1.38–3.4 today; after
  the matrix the legs narrow to around 1.5. The test's gate becomes "every leg of the cycle
  still points the same way and the mirror is even", with the measured numbers written
  into MATRIX.md 18.
- Shipped to the LAN stack alone, the same evening, so the director feels the softer
  counter before the bodies land on top of it.

## 3. Bodies (step 2, two days plus the models)

### 3.1 Content: `bodies.toml`

```toml
[[body]]
key = "brute"
name = "Brute"
frame = "colossus"
floors = { str = 7, agi = 3, con = 9, int = 3, spr = 3 }   # sum 25
skill = "charge"                                           # the body's active, free
stamina = 100                                              # percent of the pool; the whelp 115
avatar = "brute"                                           # models/avatars/brute.glb
blurb = "A big man in his thirties. Takes and gives blows. Slow, and no head for magic."
```

The eight and their floors are the review's section 2 table (brute, veteran, soldier,
huntress, sorceress, elder, whelp, thief). The content validates: floors sum to exactly
25, each in 3..=25, the skill is an `active` with no `aspect`, the frame exists, the avatar
file exists when a `models/` dir is given (the mannequin stands in otherwise, as today).
`avatars.toml` gains a row per body (`body = "brute"`) and the frame row stays as the
fallback for a body without a model. Content version +1.

### 3.2 Core: the floor is the body's

- `Attributes::MIN` 5 → **3** and `FREE_POINTS` stays 30. `Attributes::cost` counts
  points above the body's floors, not above `MIN`: `Attributes::spent(&self, floors)`.
  The flat `MIN` stays only as the range check.
- `Build` gains `body: Option<u16>` (a pack index; `None` for a creature, a bot preset and
  every stored build from before). `Build::validate`: with a body, each attribute ≥ its
  floor and the sum above the floors ≤ 30; without one, as today. `Build::repaired` lifts
  each attribute to the floor first, then scales the rest down to 30.
- `Build.frame` is read from the body when there is one (`Build::frame(pack)`); the stored
  field stays for the bodiless.
- The kit (3.4) counts the body skill as active 1 at cost 0; `Build::cost` skips it.
- `PLAYER_VERSION` +1: a stored build without a `body` reads as before; the hub offers
  the body screen to such a character on its next login (3.5).

### 3.3 Presets

`builds.toml` stays, for `gm-ai`, the creatures, the arena and the Keeper's spar bots. The
hub's `New character` no longer takes a preset name; it takes a body key, five attributes
and the aspects (3.5). `showcase.rs`'s "a build is named by the preset it is" (line 94)
becomes "a build is named by its body" (`Brute | colossus`), and the selector's ribbon
and the equipment window's ribbon say the body.

### 3.4 The kit from the hands and the body

`Build::kit_slots(worn)` (build.rs 289) today: the worn primary in place of the build's,
the worn guard in place of the build's. After:

| slot | from | fallback |
|---|---|---|
| primary | the right hand's weapon (`Worn.primary`) | the build's (empty hands) |
| secondary | the left hand's item if its template names a `secondary` (shield → `shield_bash`, pistol → `pistol`, focus → `mend`); else the right hand's weapon's `secondary` (3.6) | `kick` |
| guard | the left hand's (`Worn.guard`); a two-hander → `brace` | `parry` |
| active 1 | the body's `skill` | the build's first active (bodiless) |
| actives 2–3 | the build's `actives` | |

`Worn` gains `secondary: Option<u16>` and `worn_of` (gm-content worn.rs 31) fills it from
the templates' new `secondary` key (items.toml: `secondary = "shield_bash"` on the three
shields, `"pistol"` on the pistol, `"mend"` on the focus). `Build.secondary` and
`Build.guard` stay stored and are what plays in nothing (creatures, companions, bots); the
K page stops offering them to a player with a body. `PROTOCOL_VERSION` +1 for the field in
`FromZone::Worn`.

### 3.5 The hub and the screens

- Hub: `CreateCharacter { body, attributes, aspects, actives }` replaces the preset form;
  `HUB_VERSION` +1. A character stored without a body gets `body = None` and the client
  shows the body screen before the town, once; choosing writes the body and repairs the
  attributes to its floors. Migration: none on the rows (the body is in the build JSON).
- The selector (`showcase.rs`): the new-character screen is the eight bodies in the
  3D selector, each in its avatar, the ribbon saying frame, floors and skill; then the
  attribute screen (the K page's attribute rows with the floors greyed as the budget's
  rows are greyed today, `why_not`: "the Brute's floor"); then the element screen (the
  six, with what each casts and is weak to, from the matrix); then spells.
- The K page: attributes, elements, spells. The primary, secondary and guard rows go;
  the equipment window says what the hands bring, as it does today for the primary.
- The trainer respecs all of it but the body (a body is a new character). (No trainer
  since MATRIX.md 20. Since 2026-12-23, MATRIX.md 25: until the rite binds it a character
  changes its points, its elements and its mode itself, in the world and out of a fight;
  the hub's `SetBuild` keeps the body, whatever it is sent, and a team zone's preset is a
  costume that is never saved, so the body is for keeps there too.)

  Nothing is bought at creation either (2026-12-24): the hub makes a new character of a
  body with no actives or of a preset's name, and refuses a whole build (`Custom`) in the
  words `SetBuild` has for it. Presets stay open to whoever names one: they are the bots',
  and a bot's account registers itself as a player's does.

### 3.6 The caster weapon's two moves (step 3, a day)

An ability row may say `secondary_of = "staff"` as a primary says `prop`; `worn_of` picks
the secondary for the right hand as it picks the primary (GEAR.md 2: the build's stored
one if it has that prop, else the first whose aspect the build holds, else the plain one).

| prop | element | primary (built) | secondary |
|---|---|---|---|
| staff, wand | Fire | firebolt | **flame burst** (new): cone 60 fire, 2.5 s, 15 focus, Burn |
| | Water | ice shard | **frost nova** (moves from the actives; `slot = "secondary"`) |
| | Grass | **thorn** (new): bolt 45 grass, Bleed 2 s | **briar burst** (new): cylinder 40 grass, Root 0.8 s |
| | Electric | spark | **thunderclap** (moves) |
| | Ground | stone throw | **stomp** (moves) |
| | Air | shadow dart | **gust** (new): cone 30 air, knockback 300 |
| | none | staff blow | **sweep** (new): arc 30 blunt, stagger 40 |
| hammer | | hammer | slam (exists) |
| sword, katana, axe | | the blow | **pommel** (new): 25 blunt, stagger 50, 1.5 s |
| dagger | | dagger | throwing knife (exists) |
| the rest | | the blow | kick |

The wand's six are the staff's with `projectile` shapes (narrower, faster, 0.8×). Frost
nova, thunderclap and stomp leave the preset actives: the frostweaver's and the mender's
and the ironclad's `actives` lists in builds.toml lose them and the budget they cost
(10 each) is left unspent or spent on a spell that stays. Every number is tuned at the
dummy before it ships (MATRIX.md 9.1).

### 3.7 Base mitigation on armour (step 5, half a day)

A template may say `armour = 0.15` or `ward = 0.15` (and `speed = 0.92`, `regen = 0.8`).
`Worn` gains the summed `armour`, `ward`, `speed`, `regen` of the six places (chest whole,
head and legs a third, the rest nothing); `Derived::compute` adds them before the caps
(0.50 and 0.60). The client predicts speed and regen, so they ride in `Worn` (protocol).
Numbers: robe ward +0.15; cuirass armour +0.08; mail shirt +0.15, regen ×0.9; plate
+0.22, ward −0.05, speed ×0.92, regen ×0.8; hood ward +0.05; helms armour +0.05;
trousers +0.05.

### 3.8 Techniques (step 6, a day)

A second primary per prop for sword (thrust), hammer (sweep), bow (volley) and dagger
(backstab), as rows; `worn_of` already takes the build's stored primary when it has the
prop, so the K page's primary row returns as "technique" listing the primaries of the
weapon in hand. No engine work.

## 4. Order, versions and gates

| step | what | versions | gate |
|---|---|---|---|
| 1 | the matrix 0.75 / 1.25, `Gear::SCALE` 1100, docs | content | arena cycle test rewritten; round robin logged in MATRIX.md 18 |
| 2 | bodies.toml, floors, body skill, hub create, the three screens | content, player, hub, protocol | the look gate walks each body; hub tests create by body; `Build::repaired` tests lift to the floor |
| 3 | the caster weapon's secondary, the six blasts, the three spells moved | content, protocol | dummy readings of each blast; the mender in the arena with a kiting brain |
| 4 | the off hand's secondary, the body skill in active 1 | protocol | hub tests wear a shield and read the bash |
| 5 | base mitigation | content, protocol | dummy: a brute in plate at CON 20 reads 50% |
| 6 | techniques | content | the K page lists two for a sword |

Each step its own PR on `main`, shipped to the LAN stack as it merges, the director
playing every one before the next. The eight models are a parallel job: the concept
sheets are the briefs; until a body has a mesh its frame's avatar stands in.

## 5. What the director decides before step 2

1. The eight floors as proposed, or his own numbers (they must sum to 25).
2. The Whelp's stamina 115%, or a floor only.
3. A character from before the change: the body screen once at login (recommended), or
   every old character becomes a Soldier.
4. Frost nova, thunderclap and stomp as the staff's secondary only (recommended), or
   kept as spells too for a caster with a sword in hand.

## 6. As built (2026-10-19)

The director's four decisions (5): the floors as proposed; the Whelp's stamina 115%; the
three moved spells as the staff's secondary only; and for the two body skills that carried
an aspect (the Elder's fortify, Ground; the Thief's vanish, Air) **aspectless skills
instead**: the Elder's is **sanctuary**, the Thief's a new **slip** (a three-second vanish
of no element, 20 stamina, 10 s). On the characters from before: his word was that they
may all go, so nothing asks an old character for a body; one plays on as the preset it is
(a bodiless build keeps the flat floor of five) and a new character is made with a body.

### 6.1 Step 1, the constants (MATRIX.md 19)

As planned: `MATRIX` 0.75 / 1.25 (`BEATS`, `RESISTED`), `Gear::SCALE` 1100, the words and
the bounds recomputed from the constant, MATRIX.md principle 1 rewritten as v8, PLAN.md 0
and ITEMS.md 3.1 at 50%. Measured on the reference machine: ironclad : blade 49 : 19
(2.58), frostweaver : ironclad 31 : 19 (1.63, from 3.0–3.6), blade : frostweaver 23 : 25,
mirror 40 : 33. The arena gate asks 1.2 on the two decided legs; the bot's counter-pick
margin is 1.2 (one matrix step and a little) where it was 1.5.

### 6.2 Step 2, the bodies

- **Content**: `bodies.toml` (3.1), eight rows: `key`, `name`, `frame`, `floors`,
  `skill`, `stamina` (default 100), `blurb`. No `avatar` field: a body's look is an
  `[[avatar]]` row of `avatars.toml` naming it (CONTENT.md 3.2; since 2026-10-23 all eight
  have one, seven made from Quaternius' CC0 base characters by
  `scripts/art/build.py people` (a row each in `scripts/art/people.toml`, CONTENT.md 7), the soldier's the striker's own; the frame's row stands
  in for a character from before the bodies). Validated by `ContentPack::validate`: floors in 3..=25 summing to 25, the
  skill a plain active (no aspect, no creature's), stamina above zero, and a build of the
  body in each mode validating with nothing bought. The fixture pack mirrors the eight.
  Content v22.
- **Core**: `Attributes::MIN` 3, `BASE` 5 (the bodiless floor), `FLOOR_SUM` 25,
  `spent(floors)`, `at_floors`. `Build.body: Option<u16>` (serde default `None`: every
  stored build reads), `BodyDef` in `ContentPack.bodies`. `Build::validate` with a body:
  the frame is the body's, every attribute at or above its floor, thirty points above
  the floors, at most three bought actives (the body skill is the fourth). `Build::cost`
  with a body counts the aspects and the bought actives only: **the hands cost nothing**
  (3.4, step 4's rule, taken here because a build must validate on creation). The kit
  (`kit_slots_in`) puts the body skill first among the actives; `Kit::from_build`,
  `check_kit` and `squad_capacity` read it there. `Build::of_body` makes a build of a
  body with the pack's **bare hands** (`ContentPack::bare_hands`: the cheapest plain
  primary of the mode, the kick, the parry; a gun build's firearm and no guard): what
  plays in nothing until something is worn. `Build::repaired` lifts to the floors first.
  `derived_in(pack)` scales the stamina pool by the body's percent; `Sheet` uses it.
- **Wire**: `BuildChoice::Body(BodyChoice { body, mode, attributes, aspects, actives })`
  (protocol v28, `HUB_VERSION` 21, `PLAYER_VERSION` 15). The hub's `CreateCharacter` and
  `SetBuild` and the zone's `Hello` and `Respec` take it; `Preset` stays for the bots,
  the arena's F-keys and the scripts. The trainer respecs everything but the body: a
  respec that would change a bodied character's body is refused in words.
- **Screens**: the new-character screen is the eight bodies in the selector (tabs by key,
  the body's name over the doll, its blurb under it, the floors plus six each on the
  left, the bare hands and the body skill on the right); **Next** opens the build
  editor on the draft (the K page's: the body's row with the mode, the attributes with
  `-` stopping at the floor and the floor said beside the row, the six elements, the
  spells up to three; the weapon, secondary and guard lists are gone for a body and a
  paragraph says what the hands bring); **Create** sends the `BodyChoice`. The plan's
  three screens after the body (points, element, spells) are one editor here: the K
  page already had the three and the room. The K page in the world is the same editor;
  a build is named by its body (`Soldier  |  striker  |  no aspect  |  action mode`) in
  the selector, the characters' list and the equipment window's ribbon.
- The gates' UI scripts make their characters as a Soldier (`click soldier`, `click
  Next`, `click Create`).

### 6.3 Step 3, the caster weapon's two moves

- `secondary_of` on an ability row (CONTENT.md 3), the secondary's counterpart of a
  primary's `prop`; `worn_of` picks the right hand's second move as it picks its primary
  (the build's own among the holders, else the first whose aspect the build holds, else
  the plain one). `Worn.secondary` rides to the client; the kit plays it over the build's
  (`kit_slots`). The wand holds the staff's six blasts (`secondary_of = ["staff",
  "wand"]`); the wand's own narrower bolts of 3.6 are **not built** (the wand's one blunt
  bolt stands), a content job for later.
- Moved: `frost_nova`, `thunderclap`, `stomp` are secondaries now (`slot =
  "secondary"`), the staff's and the wand's. New: `thorn` (Grass's bolt, 45, Bleed 2 s),
  `flame_burst` (Fire: a cone of 60, Burn), `briar_burst` (Grass: a cylinder of 40, Root
  0.8 s), `gust` (Air: a cone of 30, knockback 300), `staff_sweep` (no element: an arc of
  30 blunt, stagger 40), `pommel` (a sword's, a katana's and an axe's: 25 blunt, stagger
  50, 1.5 s). The slam is the hammer's, the warhammer's and the mace's (since 2026-12-28 it strikes round where
  the head lands, 44 units ahead, for 10); the throwing
  knife the dagger's. Numbers are the review's, **not yet tuned at the dummy**.
- The presets: the frostweaver stores the nova as its secondary (what plays in nothing)
  and takes blink; the mender keeps sanctuary and haste; the ironclad takes fortify
  beside the bellow. A creature may hold a secondary among its actives (the Warden's
  stomp), as it may a second primary.
- **Measured** (the arena, three seeds × 60 s, in nothing): ironclad : blade 50 : 16
  (3.1), frostweaver : ironclad 25 : 12 (2.1), blade : frostweaver **13 : 25**: the
  frostweaver has the nova as a second move now, used in reach every eight seconds, and
  the third leg turned. The gate asks only that the blade is not wiped out; the leg is
  the director's to tune.

### 6.4 Step 4, the off hand's second move

`secondary` on a template (CONTENT.md 3): `shield_bash` on the three shields, `pistol`
on the pistol (the gun mode only), `mend` on the focus (its aspect none, so any body
mends). `worn_of` takes it over the weapon's own. The body skill in active 1 was step 2's.

### 6.5 Step 5, base mitigation

`armour`, `ward`, `speed`, `regen` on an armour template, the review's numbers (robe ward
+0.15; cuirass armour +0.08; mail shirt +0.15, regen ×0.9; plate +0.22, ward −0.05, speed
×0.92, regen ×0.8; hood ward +0.05; the three helms armour +0.05; trousers +0.05). `worn_of`
sums the chest whole and the head and the legs a third into `Worn`; `Build::derived_wearing`
adds them before the caps and multiplies the speed and the regen; the sheet is built from
it on both ends. **Not yet read at the dummy** (the gate: a brute in plate at CON 20 reads
50%).

### 6.6 Step 6, techniques

Four rows: `thrust` (the sword's point, 70 pierce, reach 84, one target), `hammer_sweep`
(55 blunt, arc 140, five targets), `volley` (three arrows of 30, spread 2, 35 stamina),
`backstab` (the dagger's one heavy stab, 55 pierce, unparryable; the review's ×3 from
behind is not in the vocabulary, so it is a stab). `Worn.techniques` lists what the weapon
in hand can do; the K page offers them as the weapon's technique and the build's stored
primary is the one that swings (GEAR.md 2 already took it).

### 6.7 The creation screen, second pass (2026-10-19, evening)

The director played 6.2's screens and said: "Instead of having base attribute points
that we should add to freehand after model (base char) selection, we are capped. And
skills are totaly weird and broken, shouldn't really offer any skills to select at char
selection, and primary skill staff weapon wth, it's broken totally." Found behind it: the
draft spread the thirty points six each before the editor opened (so it opened at "0 of
30 left" with every `+` off), `bare_hands` took the cheapest plain primary of the mode,
which is the staff at cost 0, the spells list was every active (the white rows other
bodies' free skills), and the mode's chooser was drawn in a row a button tall where it
needs a label's line over its buttons. His decisions: a weak empty-handed punch and a
knife for the gun mode; neutral stays; the elements as pictures on a wheel, one or two
picked, what each does and is weak to on the pointer; the points start at the floors
("brute can't go below 7 con"). Built:

- **The bare hands**: `fists` (a two-blow chain, 18 and 22 blunt at 48 u, no prop: the
  fist is the grip) and `knife_hands` (the knife of MODES.md 3.7 held as the weapon,
  `gun_melee = true`: MODES.md 2's rule is now *a firearm, or a `gun_melee` blade*).
  Appended to abilities.toml (stored builds name abilities by position); `bare_hands`
  finds them by key and falls back to the old rule in a pack without them. Content v23.
  The fixture pack mirrors both.
- **The points**: the draft is `Build::of_body` at the floors, thirty in hand; the
  selector says `+ 30 points to place` under the floors; the editor's head reads `30 of
  30 points to place`; `-` stops at the floor and says so, `+` at the cap or when all are
  placed. Two buttons under the rows: **Suggested spread** (the thirty laid along the
  floors, the remainder to the highest) and **Back to the floors**. Create takes a draft
  with points in hand (the trainer places them too) and says how many are left.
- **The wheel** (`character::element_wheel`, `Ui::picture_box`): six pictures on a ring,
  Fire at the top and clockwise in `Element::ALL`'s order; a click takes an element or
  lets it go, a third is off ("two at most: let one go first"); the middle says the picks
  and the cost; the pointer on one reads its line, what the pack lets it cast, what it
  hits harder and weaker, what it resists and takes more from (from the matrix). The
  pictures are `icons/elem_<element>.png` at the four densities, made with the Gemini
  image model (`gemini-3.1-flash-image`) from one prompt each and packed as icons of no
  row (`gm-tools content build` takes them when the files are there; a pack without them
  draws the element's initial).
- **The creation editor** (`character::creation_editor`): the body's row with the mode
  (a field's height: the label over the three buttons), the attributes on the left, the
  wheel and a paragraph on the right (what the empty hands are, what the hands bring,
  the body skill, "spells are bought at the trainer in town"). No spells, no lists of
  the hands. The K page and the game master's page keep the full editor with the
  aspects as check boxes (the wheel needs more height than the body column has there).
- The characters list says where a character is without naming its body again (the
  ribbon over it does).

(The wheel and the creation editor went on 2026-12-24: creation places no points any more,
START.md 3, and my character's window has elements of its own.)

Decided 2026-10-20 (MATRIX.md 20): there is no trainer and nothing is bought, so a
body's skill is the body's alone by construction; the groups (melee, magic, ranged), the
weapons' spells and the stacking are section 7, the next job.


### 6.8 The bodies dressed (2026-12-23)

Until now a new player picked one of eight people standing in painted underwear. Each
body's model is now a dressed person (CONTENT.md 3.2: the clothes are the model's, not
items; armour paints over them or replaces them as before), made from its row of
`scripts/art/people.toml` (CONTENT.md 7), from the free tiers of the two packs: two shirt
cuts, so the eight differ by sex, build, head, hair, colour and one marker each.

| Body | Base, scale (w, h, d) | Hair, skin | Clothes | Colour | Marker | Triangles |
|---|---|---|---|---|---|---|
| Brute | man, 1.25 / 1.07 / 1.22 | buzzed and bearded, dark brown; light | shirt (no sleeves: bare arms), trousers, boots | cream set x rust | one shoulder plate, bracers | 8,899 |
| Veteran | man, 1.12 / 1.07 / 1.12 | parted and bearded, grey; light, 8% greyed | shirt, long sleeves, trousers, boots | grey set x slate blue | bracers, a short cape | 8,899 |
| Soldier | man, 1 / 1 / 1 | buzzed, brown; light | shirt, sleeves to the elbow, trousers, boots | cream set x muster red | none: plain | 8,900 |
| Huntress | woman, 1 / 1 / 1 | long, auburn; light | blouse and bodice, long sleeves, trousers, boots | cream set x forest green | bracers, a quiver on her back | 8,899 |
| Sorceress | woman, 0.97 / 1.02 / 0.97 | long, black; dark | blouse and bodice, sleeves, trousers, shoes | grey set x violet | a mantle to the knee | 8,465 |
| Elder | woman, 0.96 / 0.925 / 0.96 | buns, white; light, 25% greyed | blouse and bodice, sleeves, trousers, shoes | grey set x dun | a shawl | 8,692 |
| Whelp | man, 0.80 / 0.84 / 0.80, head x 1.15 | parted, light brown, no beard; light | shirt a size up, sleeves, trousers, shoes | cream set x pale | his size and his head | 8,900 |
| Thief | woman, 0.92 / 0.93 / 0.92 | buzzed, black; dark | blouse and bodice, long sleeves, trousers, boots | grey set x charcoal | two belts | 8,473 |

What the captures show, plainly (`shots/ch05` of the campaign: the eight in the town, the
creation screen of each, each in every piece of armour on its own paperdoll):

- They read as eight dressed people of two sexes and four sizes. The brute (bulk, beard,
  bare arms), the veteran (grey, cape), the elder (white buns, the smallest woman) and the
  whelp (the smallest, a large head) can be told as black silhouettes; **the huntress, the
  sorceress and the thief are one silhouette in three sizes** and are told by colour, hair
  and the quiver, and the soldier from the whelp by size.
- **The Whelp is a boy of fourteen on a man's mesh.** He is as young as the free tier
  allows: the smallest the infiltrator's band takes (head pivot 1.34 m of 1.32 to 1.55),
  the slightest build, a head 15% larger on it, no beard, a shirt too large, shoes. The
  face is a grown man's. The Teen base of the paid tier is `base = "teen"` in his row.
- **The Elder is a small woman with white hair and a young face.** Her skin is greyed a
  quarter; the shawl is a short grey cloth on her back and shoulders and does not read as
  a shawl from the front. A stoop is a posture, not a mesh: baked in, it would bend every
  overlay and the T-pose the rig is checked in; it waits for the clips (`posture`).
- Kept from the plan and dropped: the men's extra belt (the shirt has one; the ranger's,
  cut for the jerkin, sat inside it). Added to it: the veteran's set is tinted past 1.0 to
  reach blue (a multiply could only darken the grey-green).
- Armour on the dressed bodies: the cuirass and the trousers paint over the clothes on all
  eight; the hood and the three helms fit all eight (a helm is sized by the skull now,
  CONTENT.md 3.3); long hair and buns show under an open helm and beside the hood; the
  robe is the peasant's tunic dyed blue, and on the women its bodice stays dark.
- On the creation screen's doll (the first thing a player sees, from the front since
  2026-12-23) the bare bodies showed open seams at the shoulders, the neck and the wrists,
  the skull between the locks of the hair and a jagged waist with the painted briefs'
  strap. None of those is left: the torso, the legs and the covered arms are not there to
  have seams; the ring of skin round a neckline or a cuff is sunk under the cloth; the head
  under the hair is painted the hair's colour; trousers end inside the boots they are worn
  with. Checked on each of the eight from the front, both sides and the back at that
  framing. What a close look still finds: the pack's own buckles and studs at the wrists
  (small light bits), a slightly ragged collar at the back of the men's necks.
- Cost: 472,463 to 527,835 bytes a body ingested (about 365,000 bare), 943,829 bytes
  on the GPU each (cap 1,048,576); the characters' share of the art budget (the clips in it) 4,736,762
  of 8,388,608 bytes on a desktop and 3,749,729 of 5,242,880 on a phone.

Not done here: the soldier's file is still `striker_mail` (the name is pinned in the tests
of four crates other packages were editing); no portrait is rendered by the pipeline (the
bundle bakes each body's face from its model, CONTENT.md 5.3).

### 6.9 The bodies armed (2026-12-24)

A new character no longer arrives with bare hands: the hub gives it what its row's `start`
names (START.md 4; how, ECONOMY.md 9.1), of tin and oak, worn.

| Body | Action and RPG: right, left | FPS: right, left | FPS: in the bag |
|---|---|---|---|
| Brute | greataxe | musket | greataxe |
| Veteran | crossbow | crossbow | musket |
| Soldier | sword, shield | musket, shield | sword |
| Huntress | bow | bow | musket |
| Sorceress | staff | staff | musket |
| Elder | wand, focus | wand, focus | musket |
| Whelp | spear | musket | spear |
| Thief | dagger | musket | dagger |

Everyone has three kits besides (and no coin: a purse of 20 until 2026-12-24, ECONOMY.md 12.1), in FPS 30 balls too. A later change of mode
moves nothing between the hands and the bag: whoever goes back to the action or the RPG mode
with the musket in hand fights as with empty hands until the body's own weapon is worn again
(the first switch to FPS alone, which brings the musket, also puts it on).

### 6.10 The men of four bodies (2026-12-27)

Josip, 2026-12-26: "On character customization page, you should be able to pick male of
those which are currently female only. The current males stay only as males"; and on
2026-12-27: "in char creation, you can pick one or the other."

Four of the eight were women only: the Huntress, the Sorceress, the Elder and the Thief.
Each has a man now, picked on the first step of creation and kept like the body itself.

| Woman | Man | His key | Who he is |
|---|---|---|---|
| Huntress | Hunter | `hunter` | lean, auburn hair and beard, forest green, bracers, a quiver on his back |
| Sorceress | Sorcerer | `sorcerer` | tall and thin, dark skin, black hair and beard, violet, a mantle to the knee |
| Elder | Elder | `elderman` | a small old man, white hair cropped close, a white beard, dun wool, a shawl |
| Thief | Thief | `thiefman` | a small quick young man, dark skin, buzzed black hair, charcoal, two belts |

**A man is his woman's body.** He is a row of `bodies.toml` after the eight, with
`man_of = "<her key>"` (`BodyDef::man_of`, an index), and differs from her row in the key,
the name and the blurb and in nothing else: the frame (so the hitbox, the gait and the
reach), the floors, the group, the skill, the stamina, the element, the style and what he
starts with are hers. The pack refuses a man who differs (`ContentPack::validate`), one
without a woman before him, a second man of one woman and a man of a man, so a change of
her numbers that forgets him does not load. Nothing else knows that the two belong
together: to the hub, the zone, the wire and a stored character he is a body like the
other eight, by his own key and his own index (8 to 11: after the eight, so no stored
character's body changed its number). **No protocol and no schema changed.**

**The creation screen** (CLIENT.md 4.3) keeps its row of eight faces. Over the body on the
stage of the four that have a man is a switch, **Woman | Man**, the woman first; the man
picked, his face and his name stand in her place in the row, the cards say his words and
the body on the stage is his. Another face is that body's woman again; the arrows go from
face to face. The men of before (the Brute, the Veteran, the Soldier, the Whelp) have no
switch.

**The looks** are four rows of `scripts/art/people.toml` on the man's base, with her
colours and her marker, each with its own hood, robe, helms and baked cuirass and trousers
(32 files under `assets/content/models`; CONTENT.md 7.3), and four rows of `avatars.toml`.
Each is as tall as his woman where the man's base lets him be (his head pivot is at 1.60 m,
hers at 1.55): the Hunter 3% under the pack's man, the Sorcerer 1% under, the Elder and the
Thief a tenth. Two things the pack decided: its long hair is cut for the woman's head (on
the man's his crown stands bare over it), so the Hunter and the Sorcerer wear the parted
hair and a beard; and the man's shirt is the dark part of a colourway where the woman's
blouse is the light one, so the Sorcerer's and the Elder's cloth tints are their own, set
by eye to her violet and her dun.

**The words** are his own sections of `assets/words/en.toml` (`[body.hunter]` and the
others): hers with "he" for "she". The Elder and the Thief are named as their women are,
which the words' check allows a woman and her man alone (`Rows::same`).

**The cost** is in the characters' share of a first session (CONTENT.md 4): the heaviest
fourteen bodies are charged, and twelve of them are now a player's own weight. A desktop:
7,451,484 of 8 MiB. A phone: 5,954,205, over its 5 MiB, so `max_characters_bytes_phone` is
**6 MiB** (the number its own comment named for "the next body"); the session's 15 MiB did
not move (13,448,429 measured).

Rejected: a choice stored beside the body (a column of the hub's, a field of the build on
both wires, a second key in every look-up of a look, for something that changes a model
and a few words); the cast's lighter cut for the men (6,000 triangles and a 512 atlas: they
are met on the creation screen and are a player's own body, where the cast is never seen
so close); a woman for the four that are men (not asked for: "the current males stay only
as males").

**The scripts that walk creation** know the way to a man: his woman's face, then the
switch (`scripts/creation-steps.sh`, which every gate that makes a character sources;
`scripts/dev/stage.sh journey --body hunter`, whose templates have `{FACE}` and lines for
a man alone, `@man`). `scripts/check-journey.sh --bodies all` reads `bodies.toml` and so
walks twelve. Not done: the lists of bodies in `gm-ai`'s tests still name the eight, since
a man is his woman to the simulation; `gm-tools content pose` still draws the eight by
default.

## 7. The groups, the weapons' spells and the stacking (v2, 2026-10-20)

The director, after the skills overview (MATRIX.md 20): "we should change character
(body) attack types, lets group them into melee, magic, and ranged ... melee group would
have fist attacks as base, magic would have some weak magical (elemental or neutral)
blows as basic empty handed skill (staff gets it on the whole next level, changes base
magical attack into more powerful one). Ranged group has knife as base, which actually
makes them melee until they equip the gun (also makes melee if gun is out of ammo)."
Then: "veteran and huntress are ranged, sorceress and elder are magical, other are
melee, soldier can be melee or ranged, depending on game mode selected, FPS -> ranged,
others melee"; the mode stays a separate switch; nothing is respecced ("we are past
that testing phase"); and casting is the weapon's: "they don't cast unless they equip
weapon with casting skill ... having fire elemental selection + fireball on staff should
result in increased fireball base damage ... fire affinity + magical + int build = near
max damage dealt by fireball".

### 7.1 The group (built)

| Body | Group | Empty hands |
|---|---|---|
| Brute, Whelp, Thief | melee | `fists` |
| Veteran, Huntress | ranged | `knife_hands` |
| Soldier | by the mode: FPS ranged, else melee | the knife in FPS, else the fists |
| Sorceress, Elder | magic | `<element>_blow` of the first element held, else `force_blow` |

- `group` on a body row (`melee`, `magic`, `ranged`, `by_mode`); `BodyDef.group:
  BodyGroup`; `Build::group(pack)` is the body's in the build's mode, and for a build
  without a body (a preset, a creature) the mode's: FPS ranged, RPG magic, action melee,
  which is what the seven presets are. `Build::bare_hands(pack)` is what the group plays
  in nothing; `ContentPack::bare_hands(group, aspects, mode)` picks it, and falls back to
  the first plain primary of the mode in a pack without the rows.
- **The magic blows**: seven rows appended, `force_blow` and one per element, each a
  short bolt of 22 (force is blunt), 4 focus, 0.6 s, no status: the weak thing a caster
  does with empty hands. The creation editor follows the element: pick Fire and the
  hands are the fire blow. A staff is the next level (7.2).
- **The fists hold in FPS** (`gun_melee = true`): a melee body in the FPS mode is
  empty-handed until it takes a gun.
- **Out of ammo, the knife**: `Mover::in_hand` plays the knife when the firearm in hand
  has nothing in it and nothing to load, on the zone and in the prediction alike; the
  weapon in hand comes back with a reload. (The bow has no ammo: its draw is stamina.)
- The ribbon says the group (`Brute  |  colossus  |  melee  |  no aspect  |  action
  mode`), the creation paragraph says how the body fights, the K page's line too.
  Content v25, protocol v30 (the body's group rides with the pack).

### 7.2 The weapon carries the spells (built)

"They don't cast unless they equip weapon with casting skill": a spell is a weapon's
now, as the bolt and the blast already were, and nothing is learned.

| Element | Staff's bolt (primary) | Staff's blast (secondary) | Staff's spell (active 2) |
|---|---|---|---|
| Fire | firebolt | flame burst | fireball |
| Water | ice shard | **chill wave** (new) | frost nova (a secondary until now) |
| Grass | thorn | briar burst | briar |
| Electric | spark | **static** (new) | thunderclap (a secondary until now) |
| Ground | stone throw | stomp | fortify |
| Air | shadow dart | gust | blink |
| none | the staff's blow | staff sweep | nothing |

- `spell_of = ["staff", "wand"]` on an active row (a looks field beside `prop` and
  `secondary_of`); `Worn.spell` is the one the right hand's weapon brings, picked as
  the second move is (the build's own among the holders, else the first of the body's
  element, else none); `Build::kit_slots` puts it after the body skill. A caster with a
  sword in hand has no spell; a Brute with a Fire staff throws fireballs, weakly (7.3).
- The two new cones (30 of the element, 20 focus, 4 s) are the Water and Electric
  staffs' second move; the frostweaver preset stores the chill wave as what plays in
  nothing and the nova among its own actives, so the arena's frostweaver is what it was.
- **Frost Breath** (the chill wave) since 2026-12-27, the first skill of the director's one-by-one
  pass ("3 water damage is like joke here ... it needs to at least match the base attack, ice
  shard + potential status effect"): 8 water (a shard is 5) and the shard's own Chill on
  everybody in the cone (6 s, the third stack freezes), let go 400 ms after the press so that
  the pose is seen. The cone (200 units, 35 degrees to each side), 4 s and 2 MP are as they
  were. The numbers are Claude's proposal. Content 88. Since 2026-12-28 the body holds the
  pose 500 ms after the breath has left (`recovery_ms`, VOCABULARY.md 6: staggered or dashed
  out of), and keeps turned to its target through the wind-up (MODES.md 5.3). Content 89.
- **Flame Burst** since 2026-12-28, the second skill of the same pass, as the breath is: 8 fire
  (a firebolt is 6) and the bolt's own Burn (6 s) on everybody in the cone, let go 400 ms after
  the press, the pose held 500 ms after. The cone (220 units, 30 degrees to each side), 2.5 s
  and 2 MP are as they were. The numbers are Claude's proposal. Content 90.
- **The staff's four others** since 2026-12-28, finished as those two: let go 400 ms after the
  press (150 the cones, 250 the round ones), held 500 ms after. A second move deals its
  element's bolt and 2, no less than 6: **Gust** 6 (was 3), **Static Shock** 7 (3) and the
  spark's own Shock, **Thorn Ring** 6 (4), **Earth Pulse** 10 (4; "Stomp" until then, the key
  `stomp` stays). Shapes, cooldowns, mana, pushes and the other statuses are as they were. The
  Warden has the last of them among his skills, so his is as strong and as slow. Thorn Ring and
  Earth Pulse go off where the caster stands, whoever is picked (MODES.md 5.3). Content 91.
- **Will of Steel and Quickening** since 2026-12-28: at the press, on yourself (MODES.md 5.3).
  Will of Steel shows its shield (LOOK.md 13.14) and has its icon, Whirlwind has its own too.
  No number of the three moved. Content 92.
- **Primal Rage** since 2026-12-28 is a stance: the weapon goes straight up and at 300 ms Fury
  and Exposed land (they did at the press), 300 ms more to come down, at half pace meanwhile;
  no blow and no stagger takes it back. It still goes off whoever is picked. Its price, its
  cooldown and the two statuses are as they were, and so is every number of **Tiger Roar**.
  Ground Slam, Earthshaker and Entangle have icons of their own, Earth Pulse a new one (a ring
  of rock). Content 94.
- **Earthshaker and Entangle** since 2026-12-28. Earthshaker lands 550 ms after the press (was 300)
  and holds 600, round the point where the head lands, 44 units ahead (was the feet), radius 200 as
  it was, and deals 10 (was 6). Entangle deals 10 (was 2); its 300 ms, 112 units and 2.5 s of root
  are as they were. Both tens are the warhammer's base hit. Content 95, joined with the next as 97.
- Not yet moved: vanish, poison cloud and entangle (nobody's but the presets'), war
  standard, the four techniques: 7.5. Content v26, protocol v31 (`Worn.spell`).

### 7.3 The stacking (built)

"Fire affinity + magical + int build = near max damage dealt by fireball." Three
multipliers on a spell, one on a blow, all a body's (a preset in nothing and a creature
have the attribute alone, until 7.5 gives the arena's presets bodies):

| Lever | On a spell | On a blow |
|---|---|---|
| INT / STR (MATRIX.md 6) | x0.72 at 3 to x1.6 at 25 | the same, by STR |
| Affinity (`matrix::AFFINITY`): the spell's element is one of the body's | x1.25 | |
| Group (`matrix::group_mult`): magic | x1.25 | x0.75 |
| Group: melee | x0.75 | x1.25 |
| Group: ranged | x0.75 | x1.0 |
| The matrix against the target (MATRIX.md 5) | 0.75 / 1.25 | |

Worked (`matrix::tests::affinity_and_group_stack_on_a_spell`): a Sorceress of Fire at
INT 25 throws a staff's fireball at 1.6 x 1.25 x 1.25 = **x2.5** of the row; a Brute of
no element at INT 3 with the same staff at 0.72 x 0.75 = **x0.54**: four and a half
times apart before the target's element and gear. The Brute's fireball is a puff, and
nothing forbids it; its fist is a quarter more than its STR makes it (added after the
first arena run of 7.5: with the magic group's x1.56 on every spell and nothing for the
blade, the frostweaver wiped the blade out, 13 : 43 on CI). `AttackerStats.affinity` and `.group` ride with the attacker's
stats into every packet; a status's pulse takes neither, as it takes no gear
(ITEMS.md 3.1). The numbers are the overview's proposal, **to tune at the dummy**.

### 7.4 The hotbar (built)

Four buttons in every mode, in one order, a fifth with a staff or a wand: the blow, the
second move, the guard, the body skill, the weapon's spell (`LMB RMB C 1 2` in the
action mode, `1 2 Shift 3 4` in the RPG mode, the three weapons then `4 5` in FPS).
Nothing new on the HUD: the cells were the kit's already. What was wrong, and is fixed
here: `hud_view::hotbar` read each cell's picture from the build's own lists, so with a
body the body skill's cell was missing (the build buys no actives) and a worn weapon's
cell showed the empty hands. Every cell is read from the kit now, by the ability's id,
which is its row in the pack and one (gm-content numbers them so; the fixture pack
numbers its rows the same since this change).

### 7.5 The presets are bodies, and the orphan spells find a weapon (built)

- **A preset is a body** (`body` on a `builds.toml` row): ironclad a Brute, blade and
  musketeer a Soldier, frostweaver and shaman a Sorceress, shade a Thief, mender an
  Elder, each with the weapon it fights with in nothing and its attributes on the
  body's floors (the shade's INT 6 and STR 14, the shaman's SPR 6 and STR 12 moved a
  point to sit on them). The body skill is the first active, so the blade's overhead
  and the mender's sanctuary left their bought lists. The bots and the arena fight as
  bodies, so 7.3's factors are measured; the sim tests' numbers moved with them (the
  ironclad's stomp 25 -> 24, the frostweaver's nova 42 -> 66). A preset is still named
  by its name (`Ironclad`), a player's build by its body.
- **The orphan spells**: vanish is the dagger's spell (`spell_of = ["dagger"]`, an Air
  body), poison cloud the bow's, entangle the hammer's, the warhammer's and the mace's
  (a Grass body), the war standard the spear's (any body: it has no element). A
  proposal, so that nothing in the catalogue is reachable by nobody; the director's to
  keep or move.
- The content README's table is complete again (every row since the techniques and the
  bare hands). Content v27.
