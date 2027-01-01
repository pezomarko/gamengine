# Words: every word a player reads

The contract for the game's text: one glossary (a concept has one name), one voice, one file
that holds every string, a small crate that hands them to code by key, and a lint that keeps
developer language off the screen. `docs/VOCABULARY.md` is the engine's vocabulary (verbs,
units, ticks); this document is the player's. Where the two use different words for one
thing, the code keeps the engine's and the screen shows the player's.

Status, 2026-12-24: sections 2 to 4 are decided; 5 and 6 are built (the crate, the table, the
content's names, the client's and the servers' sentences by key, the check in CI and the two
nets over what is drawn); section 7 says what is missing and in which order it comes.

## 1. Decisions

- **2026-12-23, the director (acting, for Marko Pezo):** every player-facing string and display
  name comes from data, with a glossary and a voice guide; no content key, id, engine term or
  unit reaches a screen, and a lint keeps it so. Marko, the same day: "it's still fairly
  confusing and many things are machine language still".
- **This reverses CLIENT.md 12.x (2026-10-09)**, which kept `u`, `u/s` and the bare multipliers
  on the creation screen ("the game is measured in units everywhere"). The build's numbers are
  now **Weapon damage, Spell damage, Weapon defence, Spell defence, Dodge, Speed, Poise**, the
  first three and Speed as signed percents against one baseline (10 in the attribute): "Weapon
  damage −16%", never "blows x0.84"; lengths in words or metres, never in units.
- The bars keep **HP, ST, MP** (MATRIX.md 23, 2026-10-22); the words Health, Stamina, Mana
  are used wherever there is room. The code's `focus` is never shown.
- The control styles are **Action, Classic, First Person** (the code's `action`, `rpg`, `fps`);
  the word "mode" is not a player's.
- **"Trick" retires.** The cells of the bar are named by where they come from: Attack, Second
  move, Guard, Body skill, Weapon skill, Signature.
- Names are plain until the story: **Town, Dungeon, Arena; the Yard, the Gate, the Hall, the
  Antechamber, the Warden's Chamber.** The game's own name is one constant, `game.name`
  ("Gamengine" until Marko names it).
- **The Whelp is a boy of fourteen**, as `bodies.toml` always said. The copy had made him
  "barely eighteen" for a morning, to spare a store page; Marko, 2026-12-23: "whelps age stays
  as is, we don't care about 'minor' in game [...] it's a game, should be great and not care
  about ageism, political correctness, racism or anything else, it needs to be real, as they
  were in 90s". Closed. It is also a rule of the voice (3.1): nothing is softened.
- **2026-12-23 (evening), the director, with docs/START.md:** buttons are sentence case
  ("Bind this build", "Put in storage"), as the mockups and the game before had them; the Title
  Case rule for buttons, written here that morning, goes. Names and the titles of windows and
  cards keep their capitals. The Rite's button is "Bind this build" under the title "The
  Rite"; a death says "You died." (the mockup's "You fell" goes); the journey has **seven
  stages in data** and any "stage n of total" takes both numbers from data; after a death a
  player gets up as before (the zone's timer and spawn), so `death.returns_at` is filled per
  zone. An account's name may become a plain name without "@" (a hub change): the login says
  "Account name" already.
- A translation is not built. The layer is made for one: a table a language, plural forms
  `one` / `few` / `other`, the letters of Gaj's alphabet already in the atlas.
- **2026-12-30, Josip: the English table takes Gaj's ten letters** `č ć đ š ž Č Ć Đ Š Ž`, so
  that the head of the monastery is written Sveti Ćiril ("Increase charset for this"). Every
  string may hold them but those the display face draws, which keeps the old set (3.8).
  Rejected: widening the display face for them (no person's name is set in it).
- **Servers word their sentences from the same table** (`said.*`, section 5.4). Sending codes
  for the client to word was planned and put off on 2026-12-23: it would have changed the same
  messages and version bytes as the journey's packages. A game in two languages will need it.

## 2. The glossary: one concept, one name

"Never" lists the words a player must not meet for that concept; they are the lint's banned
list (`assets/words/lint.toml`). "Was" is what the game printed on main 76f3ba0.

### 2.1 The character

| Concept | The name | Never | Was |
|---|---|---|---|
| Who you are: one of the eight, with sex, age and build | **Body** (Brute, Veteran, Soldier, Huntress, Sorceress, Elder, Whelp, Thief) | class, archetype, preset, frame | "Brute \| colossus \| melee" |
| The hitbox, mass and gait (colossus, striker, caster, infiltrator) | *not shown.* Its effects are strengths and weaknesses on the body's card ("Hard to knock back", "Slow") | frame, colossus, striker (as a body word), infiltrator | "frame infiltrator (the body's)" |
| What the empty hands do (melee, magic, ranged, by_mode) | *not named.* The card prints "Empty-handed: Fists" from data | group | "melee", "magic" in the ribbon |
| Points + elements + control style | **Build** | spec, kit, sheet | "character", "stats", "attributes", "sheet" |
| The build can still change | **Unbound** | free, unlocked, respec | (did not exist) |
| The build is fixed for good | **Bound** | locked, committed, final | (did not exist) |
| The act that binds | **the Rite** (verb: *bind*; the button: "Bind this build") | commit, confirm build, lock in | "rite" as a bare trial key |
| What wakes in the weapon at the Rite | **the Essence** | awakening, ultimate | "Essence" (kept) |
| The lowest an attribute can go for a body | **base** ("base 7") | floor, minimum | "floor 7" |
| The points one places | **points** ("12 points to place") | attribute points, AP | four wordings (CA-11) |
| The spread the body suggests | **Suggested** | preset, template, default build | "Suggested spread" |

### 2.2 The five attributes

| Short | Name | One line | One point buys |
|---|---|---|---|
| STR | **Strength** | Weapon damage, and how far your blows knock enemies back. | weapon damage +4% |
| AGI | **Agility** | Speed, dodging, and stamina. | a little faster, dodge +1.5%, more stamina |
| CON | **Constitution** | Health, and how well you take a blow. | health +4, weapon defence +1.5%, harder to stagger |
| INT | **Intellect** | Spell damage and mana. | spell damage +4%, mana +0.5 |
| SPR | **Spirit** | Defence against spells. Harmful effects leave you sooner. | spell defence +2%, harmful effects 3% shorter |

The short form is for a tight row and always has the name on hover (or beside it where there is
room). The numbers in "one point buys" are `gm-core/src/matrix.rs:360-378` and are printed from
the formulas, not from this table.

### 2.3 The numbers a build comes to

Every signed percent is against **one baseline: a body with 10 in the attribute** (the formulas
give exactly x1.00 there; speed 300 is 10 Agility on a medium build). The tooltip says so once:
"0% is Strength 10."

| Was | The name | Written as | Tooltip |
|---|---|---|---|
| `HP 86`, `health 86` | **Health** | `Health 86` | What you can lose before you die. |
| `ST 10 (+0.7/s)` | **Stamina** | `Stamina 10 (+0.7/s)` | Spent by your guard, by bows and by the body's moves. It returns by itself. |
| `MP 13` (the code's `focus`) | **Mana** | `Mana 13` | Spent by spells. It returns only while you sit and rest. |
| `rest HP +1.4/s` | **Health while resting** | `+1.4/s` | Sit down for three seconds and health starts to return. |
| `rest ST`, `rest MP` | **Stamina while resting**, **Mana while resting** | `+1.4/s`, `+0.9/s` | |
| `blows x0.84` | **Weapon damage** | `−16%` | Damage of blades, hammers, arrows and shot. 0% is Strength 10. |
| `spells x1.16` | **Spell damage** | `+16%` | Damage of the six elements. 0% is Intellect 10. |
| `DEF 13%` (the code's `armour`) | **Weapon defence** | `13%` | You take this much less damage from weapons. The most is 50%. |
| `ward 50%` | **Spell defence** | `50%` | You take this much less damage from spells. The most is 60%. |
| `evasion 9%` | **Dodge** | `9%` | While you dash, leap or charge, hits do this much less. Standing still, nothing. |
| `speed 280 u/s` | **Speed** | `−7%` | How fast you run. 0% is Agility 10 on a medium build. |
| `stagger at 67` | **Poise** | `67` | Every hit adds toward a stagger. Past this number you stagger and lose your move. |
| `knockback in x1.11` | **Knockback taken** | `+11%` | How far a blow throws you. A bigger body is thrown less. |
| `knockback out x0.84` | **Knockback dealt** | `−16%` | How far your blows throw others. |
| `status time x0.70` | **Harmful effects on you** | `−30% time` | How long burning, chill and the rest stay on you. |

The campaign's first example was "melee damage −16%". The number (`physical_mult`) multiplies
arrows, bolts and shot too, so the glossary says **Weapon damage**: "melee" would be a small lie
on a Huntress's card. Its pair is **Spell damage** (the six elements).

The last four rows sit under a fold ("More numbers"): true, and nothing a new player needs.

### 2.4 The three pools

| Full name | On a bar and in a cost | Never |
|---|---|---|
| **Health** | HP | hit points, life |
| **Stamina** | ST | energy, endurance |
| **Mana** | MP | focus (the code's word), magic points |

The director's rule of 2026-10-22 stands (MATRIX.md 23: the bars say HP, ST, MP). This page adds:
wherever there is room for the word, the word is used (the sheet, tooltips, cards, prompts);
each short form is introduced once by a teaching prompt ("The yellow bar is stamina (ST).") and
has the full name on hover.

### 2.5 The bar: six cells and what fills them

| Cell | The name | Comes from | Never | Was |
|---|---|---|---|---|
| `primary` | **Attack** | the weapon in the main hand, or the empty hands | primary, weapon (as a cell), blow | "weapon", "the primary attack", "a blow" |
| `secondary` | **Second move** | the weapon, or a kick with empty hands | secondary, alt | "secondary", "the secondary", "the hands' second move" |
| `guard` | **Guard** | the off hand: Parry with nothing in it, Shield Wall with a shield, Block with a spellbook | block, parry (as the cell or the kind of move: they are the names of guards) | "guard" (kept) |
| first `active` | **Body skill** | the body; owned from the first second | active, trick, technique | "body skill", "the body's trick", "the actives" |
| second `active` | **Weapon skill** | the weapon in the main hand | active, the weapon's spell | "the weapon's spell", "spells", "actives" |
| third `active` | **Signature** | the Essence | ultimate, essence form | "Essence" row on the C sheet |
| item cells | **Item** | bandages and shot from the inventory | bar F, consumable | "bar F", "bar 8" |

- **Skill** is the umbrella word for everything on the bar that is not the Attack or the Guard.
- **Spell** is a kind, not a cell: a skill that costs mana. A staff's Weapon skill is a spell
  (Fireball); a sword's is not (Illusion Slash costs stamina). "Spell damage" is what spells do.
- **Trick** is retired. SKILLS.md 5 called the body skill "the body's trick" and locked it until
  the gate; since 2026-12-23 the body skill is the character's from the first second.
  decided 2026-12-23: the body skill is never locked, and the ladder is Yard →
  Second move, Gate → Weapon skill, Hall → spoils, Antechamber → the cleanse lesson, the
  Warden → the Rite may be performed, the Rite → Signature and the Arena. Every banner and
  objective line takes the cell's name and the ability's name from data.
- A cell that is not earned yet is **Locked**, and says where it is earned: "Earned at the Yard".

### 2.6 Elements

**Element** (never aspect). The six keep the director's plain names (MATRIX.md 19): **Fire,
Water, Grass, Electric, Ground, Air**. A build holds none ("No element"), one, or two.
The matrix is taught in proverbs, MATRIX.md 5's readings: "Fire burns grass." "Water drowns
fire and washes the ground away." "Grass drinks the water and splits the ground." "Lightning
strikes the water and whatever flies." "The ground smothers fire and takes the lightning."
"The wind tears the grass." The words on a tooltip: "hits harder on", "hits softer on", "you
take less from", "you take more from". Never "resist x0.75", "neutral", "affinity".

### 2.7 Effects (the engine's statuses)

**Effect** is the player's word; **harmful effect** and **helpful effect** are the two kinds.
The name on an icon is what you *are*:

| Engine | Name | Engine | Name |
|---|---|---|---|
| slow | **Slowed** | fortify | **Hardened** |
| haste | **Quickened** | weaken | **Weakened** |
| root | **Rooted** | expose | **Exposed** |
| bleed | **Bleeding** | regen | **Mending** |
| burn | **Burning** | stealth | **Hidden** |
| chill | **Chilled** (third layer: **Frozen**) | knockdown | **Knocked Down** |
| shock | **Shocked** | launched | **Airborne** |
| silence | **Silenced** | taunt | **Taunted** |
| stagger | **Staggered** | fury | **Fury** |

Two acts, never icons: **Cleanse** (removes every harmful effect: Purify, the shrine, Healing
Spring) and **Dispel** (removes every helpful effect from a target). Never: status, buff,
debuff, DoT, CC, proc, stack (say "layer": "the third layer freezes you").

### 2.8 Control styles

**Control style** (never mode). Three, each a name and a sentence:

| Engine | Name | The sentence |
|---|---|---|
| `action` | **Action** | The camera sits over your shoulder. You aim with the mouse and fight with its buttons. |
| `rpg` | **Classic** | The pointer is free. Click an enemy to pick it, again to walk up and strike: one click, one blow. |
| `fps` | **First Person** | Through your character's eyes. Made for bows and guns. |

What the hands do in each is the creation card's to say (`ui.create_style.rows_*`), beside the
key caps of the action map and for the body picked: its own skill by name, a dash on Space for
the one body that has one, the weapon that is in its hand on `1`. Under fingers a card and the
Controls page are sentences (`touch_*`, `ui.fingers`): a phone has no key to draw.

Never: mode, action mode, rpg mode, fps, gun build, third-person, 1st/3rd.

### 2.9 The journey and its places

**Journey** is the whole path from arrival to the Rite; a **stage** is one step of it; the
**journey map** shows them. (A **trial** is something else and later: an optional test of a role
against the Warden.) Stages: **Arrival, the Yard, the Gate, the Hall, the Antechamber, the
Warden, the Rite**.

| Place | Name | In a sentence | What it is |
|---|---|---|---|
| zone `town` | **Town** | the Town | where you train, trade and prepare |
| | **Gateway** | the Gateway | where new arrivals come in |
| | **The Yard** | the Yard | dummies, the rack, the range, the Sparring Master |
| | **Square**, **Smithy**, **Market**, **Tavern** | the Square … | the town's parts |
| | **Dungeon Road**, **Arena Gate** | the Dungeon Road … | the two ways out |
| zone `dungeon` | **Dungeon** | the Dungeon | four rooms down to the Warden |
| | **Gate**, **Hall**, **Antechamber**, **Warden's Chamber** | the Gate … | its rooms |
| | **altar**, **shrine**, **campfire** | the altar, a shrine | things, not places: lower case |
| zone `arena` | **Arena** | the Arena | bound characters fight each other |

**Capitalisation rule.** One of a kind in the world is a proper name and keeps its capital
inside a sentence: the Yard, the Gate, the Warden, the Sparring Master, the Rite, the Essence,
the Arena. What there can be more than one of is lower case in a sentence: a shrine, the smith,
a cutthroat, a training dummy. On a label (a nametag, a list row, a tooltip's title, a map)
every name is in Title Case: "Training Dummy", "Great Helm".

Never: zone, hub, map, instance, level, encounter, engaged, reset, cleared (as a state word),
"town town", a compass direction as the only help.

**Brother Toma's questions (2026-12-30; START.md 5; decided, not built).** A **question** is one
of the six that brother Toma asks, one for each cell of the bar; an **answer** is the deed that
answers it; a **letter** is what an answer lights in the cloister, by its name (Az, Buki, Vidi,
Glagolje, Dobro, Jest). In what a player reads they are never a quest, a task, a mission or a
lesson (a lesson is the Sparring Master's), and a question never names a key or a body. The
content's table and the words' family are named `quest`, which no player reads.

### 2.10 People

| Concept | Name | Never | Was |
|---|---|---|---|
| Other humans who travel together | **Party** | group, team | "party" (kept) |
| Computer fighters who follow you | **Squad**; one of them is a **companion** | bots, pets, minions, recruits | "squad" (kept), "companion" |
| A companion from another player, for coin | **Hired companion** | hire, mercenary | "hired 2x" |
| Squad roles | **Vanguard, Healer, Striker, Scout** | tank, heal, dps | "tank", "heal", "dps", "scout" |
| What a companion does | **at your side; follows you, 9 m; fights the Warden; heals you; waits for your first blow; holding here; on the way** | follow, hold, move, attack | its row in the squad (LOOK.md 3.1): what the zone says it does, a verb and whom |
| Someone who sells | **Seller** (Weapon Seller, Armour Seller, Supplier, Fine Goods, the **smith**) | NPC, vendor, Keeper, Quartermaster, Outfitter | five job titles and "Blacksmith" for one of them |
| The one who keeps your storage | **Storekeeper** | keeper, bank | "the keeper" |
| The engine's teams and servers | *not shown* | hub, zone, team 0, server (except "the game server" in a connection error) | "asking the hub" |

### 2.11 Things

| Concept | Name | Never | Was |
|---|---|---|---|
| What you carry | **Inventory** | bag, carried | "inventory", "Bag", "carried" |
| What you wear | **Gear** (a tab of My Character) | equipment, paperdoll | "Equipment", panel titled with the character's name |
| Where the rest is kept | **Storage** (button "Put in storage") | store (as a verb), bank, stash | "Store" beside "Storage" |
| Money | **Coin**: gold and silver, 100 silver to 1 gold, written "3 gold 20 silver" | g, s, "0 s" | "coin ◉ 0 s" |
| Places on the body | **Main hand, Off hand, Chest, Head, Legs, Accessory** | weapon (slot), off, armour (slot), right/left hand | "weapon", "off", "armour"; "right hand", "left hand", "body" |
| The four craft layers | **Core, Mount, Element Stone, Gem** | frame (it is the hitbox's word), catalyst, component, template | "core", "frame", "catalyst", "gem" |
| How good a made item is | **Quality** ("Quality 220 of 250") | edge, per mille | "a weapon, 220 of 250", "edge 30 of 250" |
| A thing used from the bar | **Bandage**, **Musket Ball**, **Pistol Round** | kit, ball, stack, consumable | "kit ×3", "ball" |
| Damage by kind | **Slash, Pierce, Blunt** (together: weapon damage); the six elements (together: spell damage) | physical, elemental, packets | "physical +11.0%" |

### 2.12 Fighting words

| Say | Not | Why |
|---|---|---|
| attack, blow, hit | primary, swing of 48 u | |
| second move | secondary, alt-fire | |
| guard, for the move whatever fills it; Parry, Block, Shield Wall for the thing on the cell | brace, mitigation; "block it, parry it" | one move, one name (2.14) |
| cooldown ("Cooldown 6 s") | CD, recharge, recovery | every player of the genre reads it |
| stagger, knock down, knock back; "45 toward a stagger" on a skill, against the Poise of whoever is hit | CC, interrupt (as a noun), poise damage; a bare "Stagger 45" | a number says what it counts toward |
| reach: arm's length, a long reach, "12 m" | 48 u, range 700 | 32 u = 1 m (VOCABULARY.md 2), rounded to whole metres above 3 m |
| "you died", "a cutthroat killed you", "kill the Warden"; then "you get up" | respawn; "fell", "defeated", "brought down" for a death | a death is said plainly (3.1) |
| "the Warden drops it" | loot table, boss core | |

### 2.13 Naming rules (for every row added later)

1. A name is three words at most (most are one or two), Title Case, at most 16 characters
   (abilities) or 20 (items). "Break Armor" keeps the spelling of the game it is borrowed from.
2. **Attacks** carry the weapon's name (Sword, Bow). A chain's later blows are named as moves
   (Backcut, Downcut), never numbered.
3. **Second moves and body skills** are plain verbs of the body (Kick, Leap, Dash, Bellow).
4. **Weapon skills and signatures** use the Tales of Pirates register the director chose:
   what it is, said grandly (Illusion Slash, Tiger Roar, Seal of Silence, Healing Spring).
   Never the mechanic (not "Cone Slow", "AoE Root").
5. **Spells** are things, not actions (Firebolt, Frost Nova, Thorn Ring).
6. No name twice among rows a player can hold; no name that differs from another only by a
   number or by case. `gm-tools words check` enforces both.
7. A name never contains its own key, an underscore, or a banned term.
8. A creature's name says what one sees (Shield-bearer has a shield). A person of the town is
   named by trade until the story names them.

### 2.14 One thing, one name: the keys, the moves and the notions of the start

Three people who had never seen the game played its first hour on 2026-12-25. They praised its
sentences and tripped over its names: one key had three ("LMB" on the bar, "Left click" in the
lesson), one move three ("Parry", "Guard", "Block it, parry it"), one place five. This is the
page a sentence is held to. **Said once** is where a new player first reads the word and is told
what it is, in a clause at that place; there is no glossary window.

| The thing | The one name, everywhere | Not | Said once |
|---|---|---|---|
| a key, a mouse button | what its cap on the bar says (`LMB`, `RMB`, `Shift`): `{k.*}` fills it, `words::cap` | "Left click", "Right button" | the first attack's lesson: "`LMB` (left mouse button) to attack it." |
| the four arrow keys, where they all do one thing (the keyboard alone) | one cap, `Arrows`; "the arrow keys" in a sentence | `Left` `Right` `Up` `Down` in a row, or one of them for all | the first lesson: "The arrow keys turn the view." |
| a control under a finger | what is written on it (Jump, Sit, Use, Menu), and "the bar at the bottom" for the row of pictures | `bar`, `second`, `tap` drawn as keys | the style's card and the Controls page, in sentences |
| Space | **jump**; **dash** too, for a body that has Dash, while it is ready | "dodge" | the card of the Action style, one line; Controls, one line |
| the move on `X` (Shift in Classic) | **your guard**, "guard it". What fills the cell keeps its own name on the cell: Parry, Shield Wall, Block | "block it, parry it" as the move | its cell in the Skills tab: "From your off hand. Nothing in it: Parry. A shield: Shield Wall. A spellbook: Block." |
| the enemy one is about to strike | **pick** it (Classic: the first click picks, each click after it is one blow; nothing fires by itself, the owner's call of 2026-10-08) | "choose", "target" as a verb; "walks up and fights it", which promises a fight that goes on by itself | the Classic card |
| leaving a blow's place | **step out of it** | "step back", "dodge" as an order | the guard's lesson: "or step out of reach" (2027-01-01: no shape is drawn on the ground for a blow; the Sparring Master says "when my weapon glows") |
| **Dodge** | the number of that name and nothing else: what a dash, a leap or a charge lets you off | a move, a key | its tip in the Build tab |
| the first skill | **body skill** ("Body skill: Bull Rush") | "first skill", "your body's own skill" | creation, "You start with" |
| the weapon's | **weapon skill** | "your weapon's skill" | the map, the Gate |
| the right button's | **second move** | "secondary" | the map, the Yard |
| the power that wakes in a weapon | **Essence**: what it is; it stays in that kind of weapon, and the smith moves it into another | "awakening" | the map, the Rite, and the third skill's cell in the Skills tab: "The strongest move you have. It comes from your Essence, the power that wakes in your weapon at the Rite." |
| the move it gives | **Signature**: the kind of move, a cell on the bar | "ultimate" | the same line; at the altar "Your signature." stands before what it does |
| that move's own name | Break Armor, Seal of Silence: **the name on the cell**, as Kick is a second move's | the name alone, with nothing that says it is the signature | the altar: "Your Essence, the power in your Sword, wakes as Break Armor" |
| the act | **the Rite** | "binding", "commit" | creation, the first step's foot: "the Rite, the act at the end of the dungeon that fixes your build". Nothing before that line dates a thing by it (a test counts) |
| a build that can change; one the Rite has fixed | **unbound**; **bound** | "free", "locked" | the name's step, before the word stands beside the name: "You begin unbound: until the Rite you can change everything but the body and the name." |
| **element** | that; "spells" are what is made of one | "aspect" | creation, under the element suggested, for that body (`body.*.element`, held to the content by a test): "An axe has no use for it. All it changes is which spells hurt you more, and which less." In the Build tab: what it is on your own bar, or that nothing there uses it |
| **Poise**, **stagger** | the number one has; what happens past it | "Stagger 45" | the tip of Poise; on a skill "45 toward a stagger" |
| where one arrives | **the Yard**: the sign, the log's line, the map, the signpost | "Training Yard"; "Town" for the Yard (the Town is what lies round it) | the sign at the arrival |
| the gold marker | what it stands on: Training Dummies, Sparring Master, Altar; else the place's name | the stage's name for a place, or a second name of the place | the first lesson about it |
| what a body has on it after a venomer | **venom**, washed off at the shrine | "bleeding", "cleanse" as an order | the effect's own tip |

## 3. The voice

### 3.1 Who speaks, to whom

- **Second person, present tense.** "You carry nothing yet." "Hold X to guard." Never "the
  player", never "we", never the game speaking of itself ("this client", "the hub").
- The body cards speak of the body in the **third person** ("He takes blows and gives them
  back harder."): they describe someone you are about to become.
- **Plain words, short declaratives.** One idea a sentence. No exclamation marks. No "please",
  no "sorry", no "oops", no "epic", no "you must". Dry humour is welcome where nothing is at
  stake ("A jerkin is cheaper than a healer."); never in a refusal, a death or the Rite.
- **Nothing about the machine.** No hub, zone, server (but "the game server" in a connection
  error), key, id, tick, frame, mode, build of the program, file name, protocol.
- **Frank, and of its world, as the games of the nineties were.** Nothing is softened or made
  vague for a rating or for anyone's comfort. A body is described by sex, age and build in
  plain words ("A boy of fourteen", "A small old woman"). A death is a death: "You died.",
  "A cutthroat killed you with Throwing Knife.", "Kill the Warden." No disclaimers, no
  euphemisms ("fell", "was defeated", "brought down"), no age-neutral phrasing.
- **No lore yet.** A line may say what a thing is like ("Light as ash and harder than steel.").
  It may not invent history, places or peoples: the story pass does that, in this same file.

### 3.2 One concept, one name

Section 2. If a word is not there, it is not a game term: write plain English around it.

### 3.3 How long (characters, after placeholders are filled)

| Surface | Limit | Shape |
|---|---|---|
| Button | 16 | a verb, sentence case: "Begin", "Put in storage", "Bind this build" |
| Hotbar label | 16, wraps at the space | the ability's name |
| Name: ability / item / body / place | 16 / 20 / 10 / 20 | Title Case, two words at most |
| Tooltip | title = the name; line 90; then the rules line | a sentence, then numbers |
| Toast (a result of what you just did) | 60 | "Bought. It is in your inventory." |
| Refusal | 100, two sentences at most | section 7 |
| Teaching prompt | 80 | one sentence where one will do, two short ones at most; the key cap first where it can be |
| Objective line | 64 | an order you can follow from where you stand |
| Banner | title 32, line 80 | the news, then what it means |
| Card | title 28; lines 64; five lines before the buttons | the Rite, death, a stage's result |
| Body blurb | 160 in all, three sentences, ASCII | who, what they are good at, the price |

A line that does not fit is rewritten, never cut: the toolkit wraps or the lint fails; nothing
ends in the middle of a word (today `hud_view.rs:405-416` and `:903` drop characters silently).

### 3.4 Capitals

- **Names** (abilities, items, bodies, places, effects, creatures on a label) and the titles
  of windows and cards that are names ("The Rite"): Title Case. "Bull Rush", "Great Helm",
  "Training Dummy".
- **Buttons**: sentence case, as the game always had them. "Log in", "Put in storage", "Bind
  this build", "Back to the Yard" (a name inside a button keeps its capital).
- **Everything else**: sentence case, with a full stop if it is a sentence. Panel titles and
  labels are sentence case without a stop: "Your characters", "Account name". (Today's panel
  titles are lower case in the display face: "inventory", "abılıtıes".)
- **In a sentence**, one-of-a-kind things keep their capital (the Yard, the Warden, the Rite,
  the Essence); kinds of thing do not (a shrine, the smith, a cutthroat). Game terms are not
  capitalised in a sentence: "your second move", "a harmful effect", "stamina".
- Short forms are capitals: HP, ST, MP, STR, AGI, CON, INT, SPR. Nothing else is abbreviated.

### 3.5 Numbers

| What | Written | Never |
|---|---|---|
| A change against the baseline | `+16%`, `−12%` (always signed, whole per cent; the sign is U+2212 or `+`) | `x1.16`, `×0.88`, `0.84` |
| A share or a cap | `13%`, "a quarter of the damage" | `0.13`, `130 per mille` |
| Time | `0.6 s`, `6 s`, `35 s`, `2 min`, `1 h 20 min` (tenths under ten seconds, a half rounding up); in a sentence "for a few seconds", "every second" | ticks, `ms`, `600 ms` |
| A rate | `+1.4/s` on a sheet; "a second" in a sentence | `u/s`, `/tick` |
| Distance | in words where a word is true: "arm's length" (to 2 m), "a long reach" (to 3 m); else whole metres, `12 m` (32 engine units = 1 m) | `48 u`, `range 700` |
| Speed | a signed percent against the baseline | `280 u/s`, `8.75 m/s` |
| A count of things | `×3` after a name (U+00D7); "3 of 5" | `x3`, `3/5` in a sentence |
| A range of a bar | `86 / 120` | `86/120 HP` twice on one frame |
| Coin | `3 gold 20 silver`; `20 silver`; "No coin"; tight columns `3g 20s` | `s` beside seconds, `320` bare |
| Damage on an ability | `6 Slash damage`, `2 Fire damage a second for 6 s` | `6 slash`, `burn 1 x6000` |
| A slider | a whole number a person would say: `Mouse speed 4`, `Volume 70%` | `0.07`, `70.00` |

Every number on a sheet has a name on its left and a tooltip that says what it means and, for
a signed percent, what 0% is. A number is never shown twice on one screen.

### 3.6 Description, then rules

Every ability and item has two lines, never merged:

1. **The line** (hand-written, from the tables): what it does, in words, no numbers.
   "Charge forward and knock down the first enemy you hit."
2. **The rules line** (generated from the content's numbers by one function,
   `gm-client/src/describe.rs` `rules_line`, from the chips of the table's `[rules]`):
   chips joined by ` · `, in this order: what it deals, what it puts on whom, how far it
   reaches, what it costs, when it is back, what it does to you.
   `Charge 9 m · 1 Blunt damage · arm's length · Knocked Down 1 s · 3 ST · Cooldown 6 s`

**One place says how long.** A time on a screen comes from `describe::seconds` (and a
cooldown from `describe::cooldown`), read from **the hub's pack at `describe::RATE`** (64 Hz),
wherever the character stands. A zone compiles the same content at its own rate and rounds
every time up to its tick: the town's pack (20 Hz) holds a katana's 520 ms as 550, the
arena's as 531. Found 2026-12-23 on the owner's stack: the selector (the hub's pack) said the
Fists are back in 0.5 s and the character page (the town's pack) 0.4 s; the content says 450
ms, and the page's `{:.1}` of 0.45 printed 0.4. `num::secs` rounds a half up in whole
numbers now (450 and 453 ms are both `0.5 s`), and a test holds the Fists to half a second
under both packs.

The line never states a number and never contradicts one; the rules line never tells a story.

### 3.7 How a refusal is said

**What happened. Why. What to do.** In that order, in one or two sentences, in the place where
the player was looking (inside the panel that refused, staying until the next action; not a
nine-second line at the top of the screen).

- "Not enough coin. It costs 15 silver and you have 4 silver."
- "The Arena opens when you are bound. Complete the Rite in the Dungeon first."
- "Firebolt needs Fire. Choose Fire as one of your elements."

Leave out a part only when it is obvious ("You are already there."). Never "invalid",
"refused", "error", "failed", "unable to", a code, or a blame ("you cannot" is fine; "you must"
is not). When the cause is ours, say so and say what to do: "The game server did not answer.
Try again."

### 3.8 Punctuation and glyphs

- Characters: printable ASCII, plus `×` (a count), `·` (the one separator between facts on a
  line), `…` (an ellipsis the toolkit adds), `→` (a change: `86 → 90`) and `−` (a negative
  number, written only by the number formatter); and since 2026-12-30 Gaj's ten letters
  `č ć đ š ž Č Ć Đ Š Ž` (Josip, for Sveti Ćiril; section 1), which every face holds, the small
  fallback face too, but the display face. A string the display face draws keeps the old set:
  `[charset] display` of `lint.toml` names them (the game's name, a body's name on the
  creation card, a card's headline, the journey's and travel's titles, and what a scene names
  large: a key, the place beyond a door, the Signature). That face is seventy characters and
  is not widened for the letters (rejected 2026-12-30: no person's name is set in it). Nothing
  else: no other accented letter, no Cyrillic, no Glagolitic (the monastery's letters are
  models). `gm-tools words check` enforces it.
- One separator: ` · `. Never `|`, a double space, or a colon chain.
- A colon introduces a name or a reason ("Body skill: Fade", "Locked: earned at the Yard").
- Key caps are drawn, not written: the table says `{k.guard}`, the screen draws the cap of the
  real key for this character's control style and platform. A literal key name in a string is
  a lint failure.
- Three dots only for something in progress: "Connecting...".

### 3.9 What is never shown

A content key or id (`fire_blow`, `core/iron`, `great_helm`, `yard`); an underscore; an engine
unit (`u`, `u/s`, ticks, per mille); a bare multiplier (`x0.84`); a ledger row; an internal
state (`engaged`, `reset`, `cooling`, `unaffordable`); a debug title (the window's is the game's
name, and the frame rate and the prediction's numbers stand in it under `--report` alone); a
file name or a flag (`config.json`, `--hub`); a transport's word for its own end ("timed out"); another screen's name for the same number; anything a player did not
do and cannot act on (someone else's fight starting). The banned list is `assets/words/lint.toml`.

## 4. The table

`assets/words/en.toml` holds every string. Its shapes:

```toml
[ability.fire_blow]            # a family: the second name is a content key
name = "Ember Flick"
line = "A weak flick of fire from an empty hand. A staff does it properly."

[ui.travel]                    # an interface section: fixed keys
title = "Travel"
going = "Travelling to {the}..."                       # {the} is filled by the code
players = { one = "{n} player", other = "{n} players" }   # a plural

[body.brute]
weak = ["Slow", "Spells hurt him"]                        # a short list: weak.0, weak.1
```

The families (`gm-words/src/source.rs` `FAMILIES`): ability, attribute, body, cell, companion,
creature, element, item, layer, material, person, place, stage, stat, status, style, trial.
Everything else is asked for by its typed key. A key is its dotted path: `ui.travel.title`,
`ability.fire_blow.name`, `ui.travel.players.one`, `body.brute.weak.0`.

What a family's rows carry:

| Family | Fields | Limits (characters) |
|---|---|---|
| `ability` | `name`, `line` | 16, 90 |
| `item`, `material` | `name`, `line` | 20, 90 |
| `body` | `name`, `who`, `blurb`, `good` and `weak` (lists), `play`, `element` (what one does for this body) | 10; blurb 160, ASCII, three sentences; a strength 28 |
| `creature` | `name`, `a` (the form in a sentence), `line`, `tip` (the death card's advice; `tip_<status>` in its place when that effect of its was the last blow) | line and tip 90 |
| `person` | `name`, `a`, `line`, `hello`, `prompt`; a giver of quests also `done` (what he says when all his are answered; TB-306) | 90 |
| `companion` | `name`, `line` | 90 |
| `place` | `name`, `the` (the form in a sentence), `line`, `line_bound` (what it is once the journey is done) | 20, 80 |
| `stage` | `name`, `do` (the objective), `teaches`, `gives`, `done` (the banner), `mark` (what the marker stands on) | do 64; teaches, gives 48; done 32 |
| `status` | `name` (what you are: Burning), `line` | line 80 |
| `attribute`, `stat`, `cell`, `style`, `element`, `layer`, `trial` | see the table | |
| `quest` (2026-12-30; in the table and held to `quests.toml` since TB-219, read by the zone and the client from TB-220 and TB-221) | `ask` (what the one who asks says over his head), `do` (the line under the objective), `letter` (the name of the letter an answer lights; since TB-306 only for a quest that lights one) | ask 90; do 64; letter 12 |

## 5. The layer

### 5.1 How code asks

`crates/gm-words` (no dependency at run time). Its build script compiles the table into an
enum with a variant a key, so a key that is not in the table does not compile:

```rust
use gm_words::{P, W, count, find, num, say, w};

w(W::UiCharactersPlay)                                   // "Play"
say(W::UiTravelGoing, &[("the", "the Town".into())])     // "Travelling to the Town..."
count(P::UiTravelPlayers, 8, &[])                        // "8 players"; 1 gives "1 player"
find("ability", &def.key, "name")                        // Some("Ember Flick"): a family, by content key
num::signed_pct(0.84)                                    // "−16%"   (a multiplier against its baseline)
num::secs(600)                                           // "0.6 s"
num::reach(384.0)                                        // "12 m"   (engine units in; a word under 3 m)
num::coin(320)                                           // "3 gold 20 silver"
gm_words::fill(template, &[("n", 3.into())])             // any template with named placeholders
```

`W::UiTravelGoing` is `ui.travel.going`; `P::UiTravelPlayers` is the plural `ui.travel.players`.
Every variant's documentation is its key and its English text, so an editor shows the sentence
on hover. A placeholder nobody names stays in the text (5.4). `num` is the only place a number
a player reads is formatted (3.5): no `format!("x{:.2}")` beside it.

**To add a string:** add the line to the section of `assets/words/en.toml` that owns the
screen (make a section for a new screen: sections are per screen so that two changes do not
touch the same lines), ask for it by its key, run `cargo run -p gm-tools -- words check`. If
the check refuses a word that is right, the glossary is where to argue, not the allow-list.

### 5.2 The blob

The build script writes `en.gmw` into its `OUT_DIR`: the magic `GMW1`; a hash of the keys in
order (`SCHEMA`); the language's tag; the count; `u32` offsets and the texts in key order (a
`W` is its index); then the families' keys, sorted, each with the index of its text, for
`find`. Nothing is parsed at run time and the keys' names are not in a program.
`Words::from_bytes` refuses a blob of another schema: an old file beside a new program.
Measured 2026-12-23: 1,492 strings, 40,361 bytes of text, a blob of 66,204 bytes (20,287 with
brotli -q 11).

### 5.3 Natively and in a browser

Natively the English blob is compiled in (`gm_words::ENGLISH`), and `w` works from the first
line of `main`. A browser build has no words in the wasm (the WebGL build had 74,628 bytes
left under its cap on 2026-12-23): the page fetches `words.en.gmw` beside the wasm
(`gm-tools words build --out`), hands the bytes to the client, and the client calls
`gm_words::install(Words::from_bytes(bytes)?)` before its first frame.

Built in W2 (2026-12-24). `scripts/build-web.sh` writes the blob to
`target/web/assets/words.en.gmw`: under `assets/`, which every way of serving the page copies
whole (`play.sh web` links `target/web/*`; `cloud.sh deploy` copies a list of files and
`assets/`), so neither needed a change. `web/boot.js` fetches it with the build's stamp while
the module loads and leaves it in `globalThis.gmWords`; the client's `main` installs it
(`words::install_from_page`) before anything is drawn. **Nothing is ever drawn without
words**: when the file cannot be fetched the page does not start the client and says "The
game did not finish loading. Reload the page."; when the client finds no words, or a blob of
another table (an old page beside a new program), it tells the page "This page is out of
date. Reload it to play." (the one sentence the client holds as a literal, held to the table
by a test) and stops.

**Key caps.** `crate::words::caps(text, style, platform)` fills every `{k.NAME}` from the
action map (`keys::cap`): an action's own name (`{k.guard}`, `{k.menu}`), an alias of the
table's (`{k.body}` is the first skill's key, `{k.build}` the character window's), or
`{k.move}`, the four of walking. A server's sentence goes through the same function (5.4).

What linking the crate costs a client, measured 2026-12-23 on main 76f3ba0 with a probe that
calls `install`, `w`, `say`, `count`, `find` and six of `num` (the probe is not committed):

| Build | Before | With gm-words | Added | Cap that morning | Cap since (budgets.toml) |
|---|---|---|---|---|---|
| WebGPU wasm | 1,471,360 | 1,477,745 | 6,385 | 2,097,152 | 2,097,152 |
| WebGPU wasm, brotli -q 11 | 492,324 | 494,295 | 1,971 | 786,432 | 786,432 |
| WebGL wasm | 3,464,316 | 3,471,680 | 7,364 | 3,538,944 | 4,194,304 |
| WebGL wasm, brotli -q 11 | 1,062,541 | 1,065,640 | 3,099 | 1,114,112 | see budgets.toml |
| The native client (release) | 10,404,928 | 10,486,320 | 81,392 | 10,485,760 | 12,582,912 |

The native client's 81,392 are the blob (66,226 then) and 15,166 of code. Against the cap of
that morning it was 560 bytes over: the client had been 80,832 under 10 MiB before any word.
The director raised the code caps once for the start phase the same day (the native client to
12 MiB, the WebGL wasm to 4 MiB), so the native client compiles the blob in as the servers and
the tools do. A browser still fetches it: text is not code, and a second language is then a
second file and not a second wasm.

### 5.4 The servers

The zone and the hub link `gm-words` natively and take every sentence a player can meet from
`said.*`: `say(W::SaidNoCoinText, &[("coin", &cost), ("have", &purse)])`. An argument that
names a thing is filled with its display name (`find("item", id, "name")`), never with its
key. A server cannot know a player's keys: it leaves `{k.people}` in the sentence, and the
client fills key caps in what a server said. (The sweep that moves the servers' literals to
the table runs after the journey's packages; `refusals` in the table lists, beside each
sentence, the line it replaces.)

**The sentence travels; the server takes it from the table** (decided 2026-12-24; the other
way, a key and its parts on the wire, is the job a second language would bring). Every
carrier of a refusal is a string already, so nothing of the wire changes and no version is
raised. The key is checked when the server is compiled: `W` is generated from the table, and
`w(W::SaidStallFarText)` does not build without `[said.stall_far]`. Two nets keep it so:

- `gm_words::say` stops a debug build on a placeholder its caller did not name (`unfilled`;
  a key cap's `{k.*}` apart): every test that walks a refusal proves its facts.
- `gm-server/src/zone/words.rs` has the table's doors (`w`, `said`, and `because` and
  `sentence` for a reason that still comes in somebody else's words) and a test that reads
  the files the sweep has been through and fails on any string of three words left in them.
  The list of files only grows: `zone/{market,smithy,social,conduct,step,shrine}.rs` since
  the first part (2026-12-24); `build`, `arrivals`, `travel`, `practice` and the zone's link
  to the hub since. `gm-hub/src/words.rs` has the same test over the hub's files.

**The hub** (2026-12-24, S2b). What it says to a player is a row; what only an operator or a
log reads stays in the code's words and is kept apart by its type: `EconError::Malformed`
(and `words::malformed`) carries what is wrong with a request that is none, and the asker is
told `said.not_possible`. No `Display` of an error reaches a player: the zone's link words
what the hub answers in a code (`hub_link.rs`, `zone/words.rs` `travel`), and a `BuildError`
is worded once for both servers (`gm_content::words::build_refused`). Where the client says a
refusal before it asks (a button that is off) and the hub says it after, it is one row,
whichever section it is in: `ui.inventory.worn_first`, `ui.inventory.wear_part`.

**An item** (2026-12-24, S3) is worded once, by the hub, wherever it is shown: `ItemSummary.
what` and `.does` are rows of the table filled from the content's numbers
(`gm-content/src/item_words.rs`), and a screen draws them as they come. The client's parsers of
the hub's old lines (`goods.rs`) are gone with the lines.

**A connection that ends** (2026-12-24, S4). `gm-client/src/net/mod.rs` `Ended` is what the
zone said (`Said`: its refusal at the door, or why it put the player out, a row of the table) or
the transport's own reason (`Lost`: "timed out", "stream read failed"), which is the log's: the
player reads `said.disconnected`, or `said.no_answer` where the zone had not let him in yet. He
reads it at his characters, still logged in, so these sentences send him to Play and not to the
login. The client puts no prefix before a server's sentence any more (`kicked: `, `rejected: `).
A client of another build is told so by the zone and by the hub alike, in one sentence by where
it runs: `ui.login_error.old_client` natively, `old_page` in a browser. (Until then the login
of an old client said that the game server did not answer.)

**A key that asks the zone for something answers on the screen.** F9 (report), B and N (a stall
of one's own) are a player's, stand on the Controls page and answer in a toast; their answers
were in the window's title and the log. T (travel to the zone the command line names) and F5
and F2 to F4 (the pack's builds, which only a team's arena grants) are a developer's: no page
offers them, and what was asked is in the log. The four ask for nothing outside the arena since
2026-12-25: until then the first of them was F1, where a player looks for help, and the zone's
refusal was his answer. F1 is the Controls page.

### 5.5 Plurals

An entry may be `{ one = "...", other = "..." }`; a language that needs it adds `few`.
`count(P, n, args)` picks the form by the blob's language (English: one for 1; Croatian: one
for 1, 21, 31; few for 2 to 4, 22 to 24; other for the rest) and fills `{n}`.

### 5.6 The content's names

The content tables say what things do; the words table says what they are called.
`gm_content::words::load_named` is `load_dir` with every ability, body, creature and trial
given its name from the table (a body its blurb too; a townsperson is named by trade,
`person.<role>`; a step of the journey as its stage). A hub and a zone serve that pack, so the
pack's shape on the wire is what it was. `load_dir` stays the tables as authored: the tests
and the bundle read it, and the tables' own `name` and `blurb` fields are what a row without
words falls back to. They are stripped from the tables once nothing reads them.

Item templates and materials have their names in the table (`item.*`, `material.*`); the
inventory prints them when it asks by key (W2).

## 6. The lint

`assets/words/lint.toml` holds the lists; the rules are `gm-words/src/lint.rs`.

2026-12-31 (TB-237): Gaj's ten letters are letters to the shapes and to the banned terms'
boundary, as ASCII letters are: `mač_ka` is snake case and `core/čelik` a material's key, and
`Šhub` holds no "hub" (a letter beside a term makes it part of a longer word). A body's blurb
stays printable ASCII (the orchestrator's decision: it is laid out on the creation card with
the display face near it), and the lint refuses the ten letters there as gm-content does,
saying why. The same day, after the tester's read, it refuses the five signs of `also`
there too (`× · … → −`), which gm-content refuses as well; elsewhere they pass as before.
Rejected: gm-content taking the ten letters into a blurb.

| Rule | Fails on |
|---|---|
| `Banned` | a banned term as a whole word, in any case: the engine's taxonomy (aspect, frame, floor, kit, mode, primary, secondary, active ...), the machine (hub, zone, respawn, invalid ...), slang and old names (dps, tank, ward, evasion, DEF, focus, bag ...) |
| `SnakeCase`, `MaterialId` | `fire_blow`, `core/iron` |
| `EngineUnit`, `BareMultiplier`, `FloatNoise` | `48 u`, `280 u/s`; `x0.84`; `70.00` |
| `Pipe`, `DoubleSpace` | the old ribbon's separators |
| `LowerStart` | a string that starts in lower case, `č` as `c` (forms read inside a sentence are allow-listed by key pattern) |
| `Charset` | a character outside printable ASCII, `× · … → −` and Gaj's ten letters; in a string the display face draws (`[charset] display`), one of those letters too (3.8, 2026-12-30); in a body's blurb (`[charset] ascii`), which gm-content holds to printable ASCII, any of those letters and signs too (2026-12-31, TB-237) |
| `TooLong` | a string over its surface's limit (3.3; the longest matching pattern of `[limit]`) |
| `Placeholder` | a `{name}` the lists do not know, a brace without its pair |
| `Missing`, `Orphan` | a content row a player can see without its words; words for a row the content does not have |
| `Duplicate` | one name on two rows of a family |
| `Brace` | (for a drawn string) a placeholder nobody filled |

**`gm-tools words check`** (CI runs it beside `content check`) applies every rule to every
string of the table, loads `assets/content` and requires words for all 97 abilities, 37 item
templates, 19 materials, 8 bodies, the creatures, the presets (the squad's companions), the
trials, the 20 statuses, the 3 control styles, the 6 elements and the 5 attributes, and
confirms that the table on disk is the one the program was built from. It prints the counts
and exits 1 with the list of what is wrong. `cargo test -p gm-words -p gm-tools` holds the
same: the shipped table breaks no rule; a banned term, an over-limit string, a missing row and
an orphan each fail; Gaj's ten letters pass and no other letter does, nor do they where the
display face draws (and that face is the one that lacks them, and every pattern of `display`
names a string of the table).

`lint::drawn(text, &lists)` is the same rule set for a string a screen drew (and it refuses a
line of the chat log that goes on in lower case, `* not hearing Bojan`: the shape of a fragment
some code wrote; elsewhere a lower-case start may be a wrapped row), and
`lint::key(text)` fails a drawn string that *is* a content key (`parry` on a hotbar; `Parry`
passes). Two nets call them:

- **What a test draws** (`gm-client/src/ui/words_net.rs`). Every layout test ends in `tidy`,
  and `tidy` hands the frame's record (`UiState::seen`) to `words_net::judge`: a breach fails
  the test that drew it, unless it is a line of `gm-client/src/words_debt.txt` (`screen |
  text`): what the screens said the day the net went up. A person's own text is not judged (a
  field's value; a picture's key is no text). **The debt only shrinks**: a screen's package
  deletes its lines as it takes its copy from the table, and `scripts/check-words-debt.sh`
  (CI runs it after the tests) fails on a line no test draws any more and on a breach that is
  in no line; `--write` rewrites the file after a screen's literals are gone. **It is empty since
  2026-12-24** (164 lines the day it went up, 20 in the end, all of them the game master's page).
- **What the real client drew.** `gm-client --words-log FILE` writes every distinct string
  that reaches the screen, the HUD's too (it is drawn outside the toolkit until it is
  rebuilt); `gm-tools words lint --log FILE` judges them (`--count` to count). It is the only
  net that sees a server's sentence and a string put together at run time.

**The questions' words (2026-12-30; built by TB-219: in `en.toml`, held by the words check).**
The family `quest` is held to the
pack's table of quests by `Missing` and `Orphan` as a stage is to the journey's. Beside it stand
a section of fixed keys, `questions` (the journey tab's heading and states, the line at an
answer, what brother Toma says when he asks nothing), and a second family, `questsay` (his own
sentence for an ability, `[questsay.<the ability's key>]` with `ask`, said in place of the
question's `ask`; limit 90; a family so that code can ask for a row by the ability's key).
`questsay` is
optional by design: a key there that no ability has is **not** an `Orphan`, so that an ability
removed from the content cannot turn the words check red for a sentence nobody will hear; a row
there whose ability exists is linted like any other. The rows as written, with their lengths
counted at the longest name a placeholder can take, are
`docs/world/monastery/TOMA-WORDS-2026-12-30.md`; they entered `en.toml` with the card that built
the table (TB-219). Rejected: the rows in `en.toml` before their family is in `FAMILIES` (the
table would hold strings no code can ask for).

*(2027-01-01, TB-306: any giver's quests.)* `letter` is held to the quests that light one: the
words check asks it of them (`Missing`) and calls one of a quest that lights none an `Orphan`
(`gm-tools` `words.rs`, `stray_letters`). A giver's line when all his are answered is his own,
`person.<role>.done` (held by the check for every giver; `questions.all`, which was brother
Toma's, became `person.toma.done`). `questions.asks` is `{who} asks`, with the giver's name, and
`questions.more` names the journey tab's page of the other givers' quests. WORDS.md 2.9's "never
a task" is said of brother Toma's six; the other givers' quests are named in the plain words of
the card that adds them.

The allow-list is short on purpose: `game.name` (the working title is a banned word everywhere
else), the lower-case forms, and `stat.*.format`. A string a player typed (a name, a chat
line) is not the game's word and is not judged.

**A sentence has readers that are not people.** The gates listen for some of them: a UI script's
`expect "..."`, a `grep` in a bot's log. Before a row is reworded: `git grep` its old words in
`scripts/`. A gate that reads a log for a sentence takes it from the table by its key
(`scripts/words.sh`, `words_of said.trials_for_one.text`): on 2026-12-25 the people gate was red
for a night because a sentence it had typed for itself had been given better words.

## 7. Not built yet, in order

1. **The screens ask by key.** *(The client links the crate and installs the table, W2.)*
   Each screen's package takes its copy by key as it rebuilds the screen and deletes its
   lines from the debt file. What W2 moved itself, because a player read it every second:
   the hotbar says the ability's name (`HotbarCell::name`; its `ability` stays the key, for
   the report and the icons), the objective line is the stage's `do` (with "In the Town:"
   before it where it cannot be done), the corner is the place's name and the two key caps.
2. *(Built, W2.)* What tests draw: section 6. The HUD is not in that net until it is drawn
   through the toolkit (`ui.saw`); the words log sees it.
3. *(Built, W2.)* What the real client drew: section 6. The capture harness can lint a whole
   journey with it.
4. **The servers' sweep** (5.4): text-only hunks in `gm-server` and `gm-hub`, no wire change.
   *(Built, 2026-12-24: the zone, the hub, the item words, the rite's with the rite, and the
   client's leftovers in `app/online.rs`, 5.4. To come: the squad's order refusals (`gm-ai`
   `director.rs`; no key gives an order today).)*
5. *(Built; every screen asks it since 2026-12-24.)* `describe.rs` has the rules line (3.6), the
   build's rows with their names, formats and baselines (2.3), `seconds`, `cooldown` and coin.
   The game master's page was the last with words of its own; it prints milliseconds, being for
   whoever tunes them (GM.md 4).
6. *(Built, W7, 2026-12-23.)* The people of the play stack have names on a fresh database
   (`scripts/dev/play.sh` `names`: sellers by trade, "Weapon Seller Mara"; the rest by first
   name; a database with the old bots keeps `Keeper` and `Walker000`, no row is renamed), and
   the web page takes `ui.login`, `ui.login_error` and `ui.web` by key from a JSON the build writes (`gm-tools web`, WEB.md 5; a test of `gm-tools` holds every key the page names to the table).
7. The tables lose `name` and `blurb`; the debt file (empty) and its script are deleted; the nets
   are strict.

## 8. Rejected

- **The numbers in the window's title of a debug build** (2026-12-24). A developer
  plays the release build as everybody does, so the flag that already prints the numbers,
  `--report`, shows them there too.
- **The page telling the client's reasons apart by their words** (until 2026-12-24, two
  patterns in `boot.js`): a reason for the player comes as `ended`, one of the machine's as
  `error` (WEB.md 5).
- **Names and lines as fields of each content table.** Nine files to rename the world, no home
  for interface strings, and every table is being edited by another change this month.
- **The words compiled into the wasm.** 40 KB of text into a build with 75 KB left.
- **A committed, generated blob** (as the content bundle is): every change that adds a word
  would conflict with every other in a binary file. The build script makes it; nothing
  generated is committed.
- **Regular expressions for the shapes.** Eight small scans in code cost no dependency in a
  crate the client links.
- **Review by Gemini 3.1 Pro of the copy (2026-12-23, findings only, 15).** Taken: "cleared"
  and "Store" used against the glossary, "It stacks", a signed percent inside a sentence, two
  refusals without their "what to do", one prompt made one sentence. Not taken: renaming Will
  of Steel and Break Armor (the director's names, borrowed with their spelling); four "two
  sentences in a prompt" (two short sentences read better than one long one for a reader whose
  first language is not English: the rule says so now); "Place every point first" as a blame.
- **Review by Gemini 3.1 Pro of the client's last sentences (2026-12-24, findings only, 10).**
  Taken: "Refused:" and two separators on the game master's page, its longest sentence cut in
  two, "Your way in has run out" (now "The way in has closed."). Not taken: the past tense as a
  fault ("You were away too long and were put out of the game": it happened); "Weak!" without
  its mark (it quotes the number on the screen); a full stop in "Strike, or take their blows on
  your guard, and the fight is yours", which would promise the fight to nobody in particular.
- **Review by Gemini 3.1 Pro of the hub's and the items' sentences (2026-12-24, findings only,
  11).** Taken: a full trade told "Make room" to whoever accepted last, who may not be the one
  without it; "The most one can carry is" became "The limit is"; the overfull storage said more
  plainly. Not taken: "reserved" for "kept for the game" (the character's name says "kept"
  too); "cell" for "key" (the banned key is a content key; this one is on the keyboard);
  "locked to you" (a place is open to one character of an account and not to another); "a
  parrying dagger is called a shield" (it is called "Off hand": the key was read for the word).
