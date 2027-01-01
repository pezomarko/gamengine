# The kits: who has which ability, the order the table is closed in, and the first body

Draft A2 of team Abilities, 2026-12-24, read against `main` at `01c8fb99`. The kits below are
computed from the tables the way the code builds them (`gm-content/src/worn.rs` `worn_of` and
`essence_of`, `gm-core/src/build.rs` `bare_hands` and `kit_slots_with`) for each body holding its
starter weapon (`bodies.toml` `start`, START.md 4) and its suggested element. Every row is in
`AUDIT.md` with today's state and its target.

## 1. What a kit is

| Cell | Comes from | Opens | Key (Action / Classic / First Person) |
|---|---|---|---|
| Attack | the right hand's weapon (`prop`); a chain's stages and the weapon's other primaries (techniques) with it | from the first second | LMB / 1 / LMB |
| Second move | the left hand's thing if it names one (shield: Shield Bash; focus: Mend; pistol), else the weapon's (`secondary_of`), else the bare hands' Kick | the Yard | RMB / 2 / the hand on key 2 |
| Guard | the left hand's thing (a shield: Shield Wall; a focus: Block), else the bare hands' Parry; none in First Person | from the first second | X / Shift / none |
| Body skill | the body (`bodies.toml` `skill`) | from the first second | 1 (or Shift) / 3 / 4 |
| Weapon skill | the weapon (`spell_of`), the one of the body's element | the Gate | 2 / 4 / 5 |
| Signature | the Essence in a weapon of its form (`essence_of`) | the rite | 3 / 5 / 6 |

Without a weapon a body has its group's bare hands (BODIES.md 7.1): the Fists and their Hook
(melee), the Belt Knife (ranged), the Flick of its first element or the Force Bolt (magic).
First Person holds only what shoots, or a body's own melee (`Mode::holds`, GEAR.md 5.1): a
weapon's second move and Weapon skill come with it only if they shoot, the Signature comes with
any held weapon, and every body has the knife on key 3. The practice ground lifts every lock
(SKILLS.md 5), so all six cells can be shown on any body there.

Three things the code does that the documents say otherwise:

- **A two-hander brings no Block.** `worn_of` takes a guard only from the left hand's template;
  a greataxe, staff, spear or bow leaves the left hand empty, so the guard is the bare hands'
  Parry. BODIES.md 3.4's table says "a two-hander -> brace"; MODELS.md 9.1 and the audit follow
  the code. Four starter bodies parry: the Brute, the Huntress, the Sorceress, the Whelp.
- **Techniques may not be reachable.** The K page lists a weapon's other primaries and sets the
  build's stored primary (`character/kit.rs` 137-165), but the respec a client sends carries the
  body, the mode, the points and the elements and no primary (MATRIX.md 25), and the hub makes the
  primary the bare hands, so `worn_of` always picks the plain one. Not determined from reading
  whether a player can swing Thrust, Volley, Hammer Sweep or the Carbine today.
- **The lent Mender swings the staff's blow holding a wand** (`builds.toml` mender: `holds =
  "wand"`, primary `staff`). There is no blow row for a wand, so its blow is a procedural pose.

## 2. The eight bodies

Today's clip is the one `anims.toml` plays for the cell; "own" is a row naming the ability.
"Needs" is what the standard asks of the cell beyond the machinery every cell needs (its own
sounds, the identity's colours, the status marks), in AUDIT.md's words.

### Sorceress: staff, Fire, Classic first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Firebolt (`firebolt`) | cast 200 | `bolt` (left palm; staff at the side) | cast glow; the staff pointing row; fire bolt for everybody; Burn mark |
| Second move | Flame Burst (`flame_burst`) | cast 200 | `bolt` | the true cone (today a 220 u disc); a keyed staff push |
| Guard | Parry (`parry`) | window 150 | `block_two` | parry flash and star |
| Body skill | Quickening (`haste`) | at once | `cast` for one tick: nothing | a keyed gesture after the tick; Quickened streaks |
| Weapon skill | Fireball (`fireball`) | cast 400 | `cast` | cast glow through the 400 ms; flame missile; burst in the true footprint |
| Signature | Seal of Silence (`seal_of_silence`) | cast 400 | `cast` | the true circle at the aim through the cast; Silenced mark |
| Bare hands | Ember Flick (`fire_blow`) | cast 100 | `bolt` | small fire glow and bolt |

First Person: Firebolt, the Kick on key 2 (the staff's blasts do not shoot), Quickening,
Fireball, Seal of Silence, the knife. Her other staff bolts (Ice Shard, Stone Throw, Shadow Dart,
Spark, Thorn) and the staff's plain blow are its techniques.

### Soldier: sword and shield, Water, Action first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Sword (`sword`) | 150/60/300 | `slash` | slash identity; hit-stop; the strike-tick swing |
| chain | Backcut (`sword_2`) | 120/60/280 | `cut` (own) | the trail the other way |
| chain | Downcut (`sword_3`) | 260/70/450 | `smash` (own) | heavy layers, camera impulse, the knockdown clip |
| technique | Thrust (`thrust`) | 200/60/350 | `stab` (own) | pierce identity |
| Second move | Shield Bash (`shield_bash`) | 150/50/300 | `bash` (own) | blunt identity; the unparryable rim |
| Guard | Shield Wall (`shield_wall`) | held | `shield_up` | block flash and `block_shield`; the guard's arc on the floor |
| Body skill | Mighty Strike (`overhead`) | 350/60/500 | `smash` (own) | heavy layers, impulse |
| Weapon skill | Illusion Slash (`illusion_slash`) | cast 150 | `bolt` | an own `slash` row; the flying crescent; a line telegraph |
| Signature | Break Armor (`break_armor`) | 200/60/400 | `slash` | an own stroke; Exposed and Weakened marks |
| Bare hands | Fists, Hook (`fists`, `fists_2`) | 90/40/220, 80/40/260 | `punch`, `punch` | the library's unused `Melee_Hook` for the Hook |

First Person: the musket (its Carbine technique), the Kick, Mighty Strike, the knife; his sword,
shield and skills are not held there.

2026-12-31: Illusion Slash, Break Armor and Pommel Strike have effects of their own, and Exposed a
mark on its bearer (LOOK.md 13.14, "The blades' skills"); Illusion Slash does 9 (it did 6), Break
Armor 12 (8).

2027-01-01: the sword's three and the Thrust have effects of their own, and every blow without one
is drawn by its kind, in the air (LOOK.md 13.14, "The blows"); no wind-up draws on the floor.
The same day the katana, the claymore, the greatsword, the scythe, the axe and the greataxe got
effects of their own, and all but the greataxe, which had one, an icon.

2027-01-01: the dagger's three, the knives, the spear and the fists have effects of their own (LOOK.md
13.14), and the Rising Stab a clip of its own, `rise_stab` (MODELS.md 9.1).

2027-01-01: the Staff, Mace, Hammer, Hammer Sweep and Warhammer, and the creatures' Maul and Drill,
have effects of their own (LOOK.md 13.14, "The blunt weapons' blows"), and the Hammer, Hammer Sweep,
Mace and Warhammer icons of their own. Only Maul and Drill draw at the wind-up, in the air.

### Elder: wand and focus, Grass, Classic first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Wand (`wand`) | cast 120 | `zap` | blunt-white orb, glow at the tip |
| Second move | Mend (`mend`) | cast 150 | `zap` | heal mote missile; heal look and sound |
| Guard | Block (`brace`) | held | procedural (focus: no row) | a keyed focus guard; `block_weapon` |
| Body skill | Purify (`purify`) | cast 200 | `zap` | a keyed wash; Cleanse ring |
| Weapon skill | Briar Patch (`briar`) | cast 300 | `zap` | the true circle at the aim; a briar field for 10 s |
| Signature | Healing Spring (`sanctuary`) | cast 300 | `zap` | the true circle; a spring of motes for 10 s |
| Bare hands | Thorn Flick (`grass_blow`) | cast 100 | `bolt` | small thorn |

First Person: the wand, Mend, Purify, Healing Spring, the knife. The wand's own second move,
Dispel, comes only without the focus.

### Thief: dagger, Air, Action first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Dagger (`dagger`) | 100/40/200 | `jab` | slash identity, light |
| chain | Second Stab (`dagger_2`) | 80/40/180 | `stab` (own) | pierce identity |
| chain | Rising Stab (`dagger_3`) | 180/50/360 | `rise_stab` (own, 2027-01-01) | the Launched clip |
| technique | Belt Knife (`knife_hands`) | 100/40/200 | `jab` | |
| Second move | Throwing Knife (`throwing_knife`) | cast 100 | `throw` (own) | a spinning blade in flight |
| Guard | Parry (`parry`) | window 150 | `block` | |
| Body skill | Fade (`slip`) | at once | `cast` for one tick | gesture; the Hidden look |
| Weapon skill | Stealth (`vanish`) | at once | `cast` for one tick | gesture; the Hidden look |
| Signature | Shadow Slash (`shadow_slash`) | 150/50/300 | `jab` | a keyed lunge-stab; knockdown and bleed marks |

First Person: the musket, the Kick, Fade, the knife.

2026-12-31: Throwing Knife, Fade, Stealth and Shadow Slash have effects of their own, Shadow Slash a
clip of its own (`rise_cut`), and Hidden a look on oneself (LOOK.md 13.14, "The blades' skills").

### Brute: greataxe, Ground, Action first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Greataxe (`greataxe`) | 300/80/500 | `smash_two` | heavy layers, impulse |
| Second move | Kick (`kick`) | 120/50/250 | `kick` (own) | blunt identity |
| Guard | Parry (`parry`) | window 150 | `block_two` | |
| Body skill | Bull Rush (`charge`) | charge 400 | procedural, then a 4-tick `cast` | a keyed shoulder charge ending in `bash`; a line telegraph |
| Weapon skill | Tiger Roar (`tiger_roar`) | cast 200 | `bolt` | a keyed roar (the tiger's head and the ring in the air since 2026-12-28) |
| Signature | Primal Rage (`primal_rage`) | cast 300, held 300, half pace (2026-12-28; at once before) | `rage_two` (`rage` with the axe) | (the stance, the fire and Fury's look since 2026-12-28) |

First Person: the musket, the Kick, Bull Rush, the knife. His Ground element is in none of his
cells.

### Huntress: bow, Air, Action first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Bow (`bow`) | cast 150 | `draw` | pierce needle for everybody |
| technique | Volley (`volley`) | cast 350 | `draw` | |
| Second move | Kick (`kick`) | 120/50/250 | `kick` (own) | |
| Guard | Parry (`parry`) | window 150 | procedural (a bow has no guard row) | a keyed bow parry |
| Body skill | Leap (`leap`) | at once | `draw` for one tick, then `air` | the library's unused `Jump_Start` and `Jump_Land` |
| Weapon skill | Venom Cloud (`poison_cloud`) | cast 200 | `draw` | the true circle ahead; a cloud for 6 s |
| Signature | Arrow Rain (`arrow_rain`) | cast 400, held 500, the rain 1 s later for 4 s (2026-12-28) | `draw_high` | a keyed high draw; the true circle; falling needles |

2027-01-01: Bow, Volley, Crossbow, Musket, Carbine and Pistol have effects of their own (arrows and
bolts that fly and stand, muzzles that flash and smoke); the "needle" of these tables is gone. The
Pistol has its icon (LOOK.md 13.14, "The shots").

First Person: the bow (and Volley), the Kick, Leap, Arrow Rain, the knife; Venom Cloud does not
shoot.

### Veteran: crossbow, no element, Action first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Crossbow (`crossbow`) | cast 125 | `shoot` | its kick after the release; the needle for everybody |
| Second move | Kick (`kick`) | 120/50/250 | `kick` (own) | |
| Guard | Parry (`parry`) | window 150 | procedural (gun hold) | a keyed parry |
| Body skill | Bellow (`bellow`) | cast 200 | `shoot` (a shot, for a roar) | the keyed roar; the true circle |
| Weapon skill | Deadeye (`deadeye`) | cast 300 | `shoot` | an aiming line |
| Signature | Venom Bolt (`venom_bolt`) | cast 200 | `shoot` | green-trailed needle; bleed and slow marks |

First Person: everything but the Parry: the crossbow, the Kick, Bellow, Deadeye, Venom Bolt, the
knife.

### Whelp: spear, no element, Action first

| Cell | Ability | Timing (ms) | Clip today | Needs |
|---|---|---|---|---|
| Attack | Spear (`spear`) | 220/60/380 | `thrust` | pierce identity, heavy rim |
| Second move | Kick (`kick`) | 120/50/250 | `kick` (own) | |
| Guard | Parry (`parry`) | window 150 | `block_spear` | |
| Body skill | Dash (`dash`) | dash 150 | procedural | a keyed lunge; afterimages; the own dash heard |
| Weapon skill | War Standard (`war_standard`) | cast 200 | `bolt` | a keyed plant; the standard standing 12 s |
| Signature | Tail Wind (`tail_wind`) | cast 200 | `bolt` | a keyed rally; Quickened streaks |

First Person: the musket, the Kick, Dash, the knife.

## 3. The staff's elements

A staff or a wand brings the bolt, the blast and the spell of the body's element (BODIES.md 7.2,
`worn_of`); the wand's bolt is always its own blunt one (the wand's elemental bolts were never
built, BODIES.md 6.3), and the blasts are the staff's alone in the data (`secondary_of =
["staff"]`). Every staff's Signature is Seal of Silence, every wand's Healing Spring.

| Element | Staff's bolt | Staff's blast | Spell (staff and wand) | Empty hands | Starter body |
|---|---|---|---|---|---|
| Fire | Firebolt | Flame Burst (cone) | Fireball | Ember Flick | Sorceress |
| Water | Ice Shard | Frost Breath (`chill_wave`, cone) | Frost Nova | Rime Flick | none (the lent Frostweaver) |
| Grass | Thorn | Thorn Ring (`briar_burst`) | Briar Patch | Thorn Flick | Elder (wand) |
| Electric | Spark | Static Shock (`static`, cone) | Thunderclap | Storm Flick | none |
| Ground | Stone Throw | Stomp | Harden (`fortify`) | Stone Flick | none (the Brute's element; he holds no staff) |
| Air | Shadow Dart | Gust (cone) | Blink | Gale Flick | none |
| none | the staff's blow | Sweep (`staff_sweep`) | none | Force Bolt | none |

The bolts of Air, Electric and Grass, the wand's, their empty hands' and the Venom Thorn have
recipes of their own since 2027-01-01 (`docs/LOOK.md` 13.14).

Closed after the eight bodies, one element at a time: each is the Fire row's recipes in another
identity row (IDENTITY 2), the same clips, the same telegraphs. Thunderclap and Static Shock are
held by no starter body and no preset: nobody sees them unless a player picks Electric.

## 4. The creatures and the lent squad

What every newcomer meets on the journey (START.md 5):

| Who | Where | Kit | Theirs alone |
|---|---|---|---|
| Sparring master (`yard_master`) | the town's three rings (the Yard) | Drill Swing (`drill`, 700 ms wind-up, `smash` own), Kick; a buckler drawn, no guard | `drill` |
| Shield-bearer | the dungeon's Gate | Mace, Shield Bash, Shield Wall (tower shield) | none |
| Cutthroat x3 | the Hall | Dagger chain, Throwing Knife, Dash | none |
| Venomer x2 | the Antechamber | Venom Thorn (bleed three deep), Kick | `venom_thorn` |
| The Warden (boss, drawn 1.3x) | his chamber | Maul (550 ms, `smash_two` own), Stone Throw, Quake (a marked circle, 1.3 s), Stomp | `maul`, `quake` |
| Training dummy | the town | none: `still`, never acts | |
| Blacksmith | the town | none: an npc, never fights | |
| Sentinel | in no map (a test only) | Sword chain, Crossbow, Parry, Mighty Strike, Dash | |
| Lent Ironclad | the dungeon, with every newcomer | Greatsword, Shield Bash, Shield Wall, Bull Rush, Bellow, Harden | |
| Lent Mender | the same | the staff's blow (with a wand: procedural), Mend, Block, Purify, Quickening | |
| Lent Frostweaver | the same | Ice Shard, Frost Breath, Block, Quickening, Frost Nova, Blink | |

Most of this is closed with the bodies (the Shield-bearer's guard and bash with the Soldier, the
cutthroats' kit with the Thief, the Mender's with the Elder, the Frostweaver's with the Water
staff). What is left for this step: the Warden's Maul and Quake, the Venom Thorn, the Drill, the
Mace and the Greatsword.

## 5. The other weapons

Worn by choice, in no starter kit and with no creature: the hammer (Hammer, Hammer Sweep, Ground
Slam, Entangle for Grass, Earthshaker), the warhammer, the axe (Axe, Pommel Strike, Tiger Roar,
Primal Rage), the katana, the claymore, the scythe (with the greatsword's Whirlwind and Will of
Steel), the pistol, and the retired Backstab. Closed last: nobody meets them on the journey.
(2026-12-28: Earthshaker has its clips, `leap_smash` and `leap_smash_one`, and its recipe; Entangle
has its recipe and keeps `bolt`, the left palm thrust out. Neither has a sound of its own yet.)

## 6. The order the table is closed in

The brief's order is the eight bodies, then the staff's elements, then the creatures. Within it:

1. **Sorceress** (the first proof, 7 below), 9 rows with the Parry, the Kick and the knife she
   shares.
2. **Soldier**, 13 rows: the other half of the standard (blows, a block, hit-stop, impulse), and
   nearly every clip he needs exists. The Yard's first fight is a sword against the Drill.
3. **Elder**, 8 rows: the heal's look and sound, a guard with a focus, lasting fields at the
   aim; it finishes the lent Mender too.
4. **Thief**, 8 rows: chains, Stealth, Launched and Knockdown; it finishes the Hall's cutthroats.
5. **Brute**, 4 rows: two-handed heavy blows, the charge, the roar (shared with the Bellow), Fury.
6. **Huntress**, 5 rows: the bow, the leap (library clips exist), two fields.
7. **Veteran**, 4 rows: the crossbow, the roar again, the aiming line.
8. **Whelp**, 4 rows: the spear, the dash, the standard.
9. **The staff's other five elements**, 21 rows: recipes reused with another identity.
10. **The creatures and the lent squad**, 6 rows left.
11. **The other weapons**, 15 rows.

Every ability is closed once, in the first group that needs it (AUDIT.md lists them so).

## 7. The first body: the Sorceress

**Recommendation: finish the Sorceress's kit (staff, Fire) first**, shown as a reel of 1080p
frames and a WAV: Firebolt, Flame Burst, Parry, Quickening, Fireball, Seal of Silence and the Ember
Flick, in Classic, Action and First Person, on the practice ground (where her Gate and rite cells
are open) against the dummies and a sparring bot.

Why her:

- **Her kit is where today's gap is widest, and it is the gap the brief names.** Every one of
  her cells but the Parry is a cast: today a cast shows nothing in the world before its release (her Fireball
  and Seal are 400 ms of nothing but the left palm's raise), her Flame Burst is drawn as a
  220 u disc for a 60-degree cone, every cast sounds the same, and Quickening shows no motion at
  all. Both of the first owner's open remarks ("the damage area is guesswork"; "a bit longer
  animations so skilled players can react") are answered on her kit without touching a tick:
  the glow and the true shape make her existing wind-ups readable.
- **One identity dresses the whole reel.** All her cells but the Parry are Fire, so the reel shows the
  identity system working (colour, shape, timbre) and the reference's five spell beats on
  Fireball alone: hands glowing for the cast, the release, a missile with a trail, the impact,
  the Burn mark that stays.
- **She shows all three styles with her own weapon.** Classic is her style, and First Person
  holds her staff (it shoots: Firebolt and Fireball there). The Soldier, the Brute, the Whelp and
  the Thief are musketeers in First Person: their kits cannot be shown there at all.
- **No new library clip is needed.** `bolt`, `cast` and `block_two` exist and are stretched to
  her ticks; the targets add a keyed staff push and a keyed Quickening gesture, and a pointing
  row made the way `zap` is. The new machinery is triangles and patches: the cast glow, the true
  cone and circle telegraphs, another body's bolt known by its owner's acting ability, the cast's
  follow-through, the zero-time gesture, three status marks, the fire patches. Every piece is
  reused by every other caster and area (the Elder, the Huntress's fields, the five other
  elements, the Warden's Quake), so it is the shared cost paid first, not extra.

What she cannot show, and the honest alternative:

| Standard | Sorceress | Soldier |
|---|---|---|
| 1. anticipation on the body and true shapes before they land | yes: glow, cone, circle | half: blows only (the wedge exists); no area, no cone |
| 2. one strike moment | yes | yes (the own swing must move from the wind-up's first tick to the strike) |
| 3. confirmation: hit sound by kind, hit-stop, camera impulse | sound by element; no heavy blows, so no hit-stop to show | all of it (Downcut, Mighty Strike) |
| 4. identity | one element (Fire), three statuses (Burning, Silenced, Quickened) | two physical kinds (slash, blunt), three statuses (Knocked Down, Exposed, Weakened) |
| 5. follow-through and miss | a cast's tail after its release (cut today); a bolt that misses | recovery clips exist; a swing's miss |
| 6. all three styles, First Person | yes, with her staff | no: in First Person he holds a musket |
| reference beats | the spell's five | the blow's: weapon kinds, hit, miss, parry, block, flinch |
| new clips | 2 keyed, 1 made like `zap` | 0 keyed; 3 unused library clips (`Sword_Regular_C`, `Hit_Knockback`, `LayToIdle`) |

The Soldier needs the least new machinery of the eight, and his reel would show the blow half of
the standard completely. In A1's build plan (`A1-machinery-study.md` 10.2 and 10.4) his kit needs
packages P1 to P7, P8 for Illusion Slash's bolt only, and P10 to P13; the Sorceress's needs all of
P8 (effect recipes, the cast glow, everybody's bolts in their element) and P9 (telegraphs in the
true shape) besides. If Josip wants the smallest first step, the Soldier is the pick; the
Sorceress is recommended because those two packages are what the brief says is wrong today (a
cast shows nothing, an area is a disc whatever its shape), because her reel proves the identity
system and First Person, which the Soldier's cannot (in First Person he holds a musket), and
because every caster and area after her needs P8 and P9 anyway. The Soldier follows second at
small cost: his clips exist, and P3 to P7 and P10 to P13 are done by then.

**Reel shot list** (for the coder's package; COMMON.md 4 judges on 1920x1080 captures):

1. Classic, a dummy targeted: Firebolt (glow from the first tick, release, fire bolt, burst,
   Burning mark), then Fireball (the 400 ms glow, roar in flight, burst in the true footprint).
2. Action, a sparring bot in front: Flame Burst (the cone filling through 200 ms, the fan of
   tongues), the bot's blow parried (flash, star, reel, clang).
3. Seal of Silence on two dummies (the ring at the aim through 400 ms, the strike, the Silenced
   marks), Quickening (the gesture and the streaks while running).
4. First Person: Firebolt and Fireball from the staff's glowing head; the Kick on key 2.
5. Another player's view of the same casts (another's bolt in fire colours, another's cone).
6. The WAV: the same sequence from `--sound-dump`, with the cue log, judged from the file.

## 8. Not determined from reading

- Whether a player can reach the techniques today (section 1).
- Whether the one-tick CAST of a zero-time ability, and Shock's one-tick mask bit, ever reach a
  snapshot at 20 Hz (it depends on the band schedule, `gm-net` bands; A1's to measure).
- Whether the lent Mender is drawn with a wand in its right hand in practice (the zone's `Look`
  for a recruit was not traced).
- How the clips read on each body: nothing was captured (this package builds and runs nothing).
