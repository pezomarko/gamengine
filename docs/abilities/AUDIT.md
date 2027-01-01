# The audit of every ability: what it shows and sounds like today, and the target

Draft A2 of team Abilities, 2026-12-24. Read against `main` at `01c8fb99`; nothing in the
repository was changed, built or run. The source of this page is `audit.toml` beside it (one
table per row of `assets/content/abilities.toml`); `tools/make_audit_md.py` makes the page from
it and `tools/build_audit.py` made it. The targets are written in the terms of `IDENTITY.md`;
the order in which the team closes the rows, and why, is `KITS.md`.

## How to read it

- **Row** is the ability's place in `abilities.toml`, which stored builds name abilities by.
  **Name** is the words table's (`assets/words/en.toml`), which wins over the row's own `name`
  (they differ for Backcut, Downcut, Second Stab, Rising Stab, Hook, Belt Knife, the six Flicks
  and Drill Swing).
- **Timing** is in milliseconds and ticks, `(64 Hz / 20 Hz)`: combat zones run at 64, the play
  stack's town at 20 (`scripts/dev/play.sh` `--hz 20`), and milliseconds round up to ticks
  (`gm-core/src/tick.rs` 43). A clip is stretched to these ticks; nothing here changes one.
- **Today** cells are derived from the tables and the client's rules (next section) and checked
  by hand against the code. **Target** cells are proposals. A cell that should stay empty says
  "by design, none" and why.
- **Holds** (`anims.toml [holds]`): blade = sword, katana, axe, mace, hammer, practice sword;
  heavy = greatsword, claymore, greataxe, warhammer, scythe, maul; staff = staff, thorn staff;
  gun = crossbow, musket, pistol; empty = no prop; anything else (the focus) is "other".
- Everywhere today, a body whose health the frame knows (the own, the party's, a creature's, the
  own target) sparks and is lit 0.14 s when hit, and numbers float (`fx.rs` 770-842, 1013-1032);
  since protocol v32 every hit's number and spark reach everyone (LOOK.md 13.13). Rows do not
  repeat this.

## The numbers (today)

- **97 rows**: 60 in a body's starter kit (its first weapon, in Action and Classic or First
  Person), 27 brought only by a weapon or an element nobody starts with, 5 empty-hand flicks of an element no
  body starts with, 4 a creature's alone, 1 retired (`backstab`).
- **Stance** (what the body does, `script_anim`): 34 blows (wind-up, swing, recover), 56 casts, 3 guards, 2 dashes, 1 leap, 1 blink.
- **A clip of its own: 15 rows** name an ability in `anims.toml` (14 live and the retired
  `backstab`); of these only **4** play a clip no other ability and no hold plays (
  `kick`, `shield_bash`, `sword_2`, `throwing_knife`); `fists`, `fists_2` and `pommel` name `punch`, the empty hands'
  clip anyway. Every other row plays its stance's clip for what is held.
- **No motion at all: 11 rows** have a one-tick script, so their cast clip is chosen and
  gone within a tick (`leap`, `blink`, `fortify`, `haste`, `vanish`, `slip`, `musket`, `pistol`, `carbine`, `primal_rage`, `will_of_steel`); the dash and the charge are a
  procedural pose; a guard with a bow, a gun or a focus is the procedural shield arm.
- **An effect of its own: 0.** There are six effects, by verb: 34 blows draw the wedge and
  the slash; 28 rows launch a bolt (the own in its damage's colour, everybody else's in the same amber); 22
  rows lay a disc, orange or green, whatever its shape (4 cones drawn as full discs:
  `flame_burst`, `gust`, `chill_wave`, `static`); self-buffs, moves and guards draw nothing.
- **A sound of its own: 0.** 0 rows set the `sound` key that CONTENT.md 3 defines and the
  manifest carries (`looks.rs` 20, `manifest.rs` 149); no code reads it. Twenty patches serve everything;
  10 rows make no sound at all for their own user when used
  (`shield_wall`, `brace`, `dash`, `blink`, `fortify`, `haste`, `vanish`, `slip`, `primal_rage`, `will_of_steel`); a leap is heard only when it lands,
  a charge only at its closing shove.
- **Telegraph**: the 34 blows show their true wedge through the wind-up; one area (`quake`) lies on the
  floor through its delay; the other 46 casts with a wind-up show nothing in the world
  before their release, only the clip.
- **Statuses**: 6 of the twenty can be seen on a body today (stagger, root, taunt, haste, knockdown, launched); Cleanse and Dispel are instants never on the wire; the other twelve show
  nothing on the body (the own HUD chip only).
- **First Person**: 41 rows can be in a First Person kit (what shoots, the bare hands, the knife,
  the kick, body skills, the Signatures of the staff, wand, bow and crossbow); its view model swings on a blow
  and kicks on a bolt, and shows nothing for a cast, an area or a buff.

## How today's cells were derived

| Cell | Rule (file:line at `01c8fb99`) |
|---|---|
| stance | the first step decides: a melee arc gives wind-up, swing, recover by its own ticks; anything else is CAST while the script runs; a dash or charge wins over both; the guard's block or parry wins over a script (`gm-core/src/sim/zone.rs` 2587-2604, 2618-2661) |
| script length | the latest step's time plus the length of a melee arc, a dash or a charge; a bolt, an area or a status adds nothing, so a cast's script ends at its release; at least one tick (`gm-core/src/build.rs` 1420-1454; the script is cleared when it ends, `sim/mover.rs` 717-743) |
| clip | of the rows for the stance: the ability's own, else the hold's, else any hold's; of several, the one whose clip strike is nearest the ability's time to its first step by ratio, the first when that time is zero (`gm-model/src/clips.rs` 386-454, `anim.rs` 303-333); a guard goes by the left hand's hold when it holds something, and a left-hand thing with no row is the procedural shield arm (`anim.rs` 631-640); the dummy and the smith never act and choose nothing |
| effect | a blow: the wedge in the wind-up and the slash on entering the swing, from the first step only (`fx.rs` 770-842, `app/view.rs` 333-348); a bolt: the own tracer in `damage_ink`, another's amber at radius 3 (`app/online.rs` 2056-2099, 2315-2383); an area: a disc of the wire's radius, a cone's length (`sim/zone.rs` 285-293, `gm-server/src/session.rs` 692-711), orange if `harmful` (`vocab.rs` 491), a burst when first seen, an instant area kept 100 ms on the wire (`sim/zone.rs` 265-267, 1863-1890) |
| sound | another body: `swing` on entering SWING, `cast` on entering CAST, `dash`, `stagger`, `death`, `parry` (a window closed within 0.25 s), `hit` when a carried health falls; a bolt: `launch` at its first sample, `impact` where it vanished; a harmful area: `burst` (`sound/cues.rs` 183-340); the own body: `swing` for the predicted `Action::Swing`, which is pushed when the arc's step starts, at the wind-up's first tick (`sim/mover.rs` 1394-1421), `cast` for a predicted `Fire` or `Area` at the release, nothing for its dash or its buffs (`cues.rs` 345-433); the twenty patches `synth.rs` 206-414 |
| telegraph | what is drawn before the strike: only the wedge, and a delayed area's disc |
| status visual | a body's tint for stagger and root (darker), taunt (red), haste (brighter), one at a time (`avatars.rs` 587-600); the DOWN and STAGGER stances; Freeze applies Root (`status.rs` 208-226); Stealth culls a body from others beyond its radius (`gm-server/src/session.rs` 492); Cleanse and Dispel are never stored (`status.rs` 146-160) |
| First Person | which rows a First Person kit can hold: primaries that shoot or are a body's own melee (`build.rs` 54-64), the weapon's second move and spell when they shoot, the left hand's second move, no guard, the body skill, the Signature of a held weapon (`gm-content/src/worn.rs` 25-50, 88-175); what it shows: the view model's swing by stance and its kick on a `Fire` (`app/online.rs` 2562-2634, `avatars.rs` 727-790) |
| hit-stop | `hit_stop_ms` is loaded into the vocabulary (`gm-content/src/lib.rs` 904, `vocab.rs` 420) and read by nothing |

## The table: one row per ability

Short cells; the full cells and the targets are in the cards below and in `audit.toml`. "Sound" is
what is heard when it is used; "(unseen)" marks a status nothing shows on a body today.

| Row | Key | Name | Who has it | Verbs | Timing ms | Clip today | Effect today | Sound today | Telegraph | Statuses | First Person |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | `sword` | Sword | Soldier Attack | arc 72x90 | 150/60/300, cd 600 | slash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 1 | `hammer` | Hammer | hammer | arc 76x80 | 300/80/500, cd 1000 | slash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 2 | `staff` | Staff | Sorceress technique; lent mender | arc 64x70 | 150/60/300, cd 600 | slash, procedural | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 3 | `dagger` | Dagger | Thief Attack; Cutthroat | arc 56x70 | 100/40/200, cd 400 | jab | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 4 | `crossbow` | Crossbow | Veteran Attack | bolt | cast 125, cd 1800 | bolt, shoot | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 5 | `firebolt` | Firebolt | Sorceress Attack | bolt | cast 200, cd 1200 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | burn (unseen) | yes |
| 6 | `ice_shard` | Ice Shard | Sorceress technique; lent frostweaver | bolt | cast 150, cd 1000 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | chill (unseen) | yes |
| 7 | `stone_throw` | Stone Throw | Sorceress technique; The Warden | bolt | cast 250, cd 1800 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 8 | `shadow_dart` | Shadow Dart | Sorceress technique | bolt | cast 100, cd 800 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 9 | `spark` | Spark | Sorceress technique | bolt | cast 150, cd 1200 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | shock (unseen) | yes |
| 10 | `shield_wall` | Shield Wall | Soldier Guard; Shield-bearer; lent ironclad | block | held | shield_up | none | none for its user | none | - | no |
| 11 | `parry` | Parry | Brute Guard, Huntress Guard, Sorceress Guard +3 | parry | window 150, cd 1000 | block, block_two, block_spear, procedural | none | parry clang on success | none | stagger | no |
| 12 | `brace` | Block | Elder Guard; lent frostweaver, mender | block | held | block, block_two, procedural | none | none for its user | none | - | no |
| 13 | `dash` | Dash | Whelp Body skill; Cutthroat | dash | dash 150, cd 1000 | procedural | none | dash (others only) | none | - | yes |
| 14 | `leap` | Leap | Huntress Body skill | leap | leap, at once, cd 1500 | draw, air, shoot (1 tick) | none | land | none | - | yes |
| 15 | `charge` | Bull Rush | Brute Body skill; lent ironclad | charge, arc 60x90, knockdown | charge 400, cd 6000 | cast, shoot, procedural | none | dash (others only) | none | knockdown | yes |
| 16 | `blink` | Blink | staff, wand (air); lent frostweaver | blink | blink, at once, cd 6000 | cast, zap (1 tick) | none | none for its user | none | - | no |
| 17 | `overhead` | Mighty Strike | Soldier Body skill | arc 80x60 | 350/60/500, cd 6000 | smash | wedge + slash | swing (own: at wind-up start) | wedge | - | yes |
| 18 | `stomp` | Stomp | staff (ground); The Warden | ring 128 | cast 250, cd 6000 | bolt | disc orange | cast + burst | none | slow (unseen) | no |
| 19 | `fortify` | Harden | staff, wand (ground); lent ironclad | fortify | at once, cd 20000 | cast, zap (1 tick) | none | none for its user | none | fortify (unseen) | no |
| 20 | `frost_nova` | Frost Nova | staff, wand (water); lent frostweaver | ring 160 | cast 300, cd 8000 | bolt, zap | disc orange | cast + burst | none | chill (unseen) | no |
| 21 | `haste` | Quickening | Sorceress Body skill; lent frostweaver, mender | haste | at once, cd 20000 | cast, zap (1 tick) | none | none for its user | none | haste | yes |
| 22 | `thunderclap` | Thunderclap | staff, wand (electric) | ring 140 | cast 250, cd 8000 | bolt, zap | disc orange | cast + burst | none | shock (unseen) | no |
| 23 | `vanish` | Stealth | Thief Weapon skill | stealth | at once, cd 20000 | cast (1 tick) | none | none for its user | none | stealth (unseen) | no |
| 24 | `slip` | Fade | Thief Body skill | stealth | at once, cd 12000 | cast, shoot (1 tick) | none | none for its user | none | stealth (unseen) | yes |
| 25 | `poison_cloud` | Venom Cloud | Huntress Weapon skill | area 96 lasting | cast 200, cd 12000 | draw, bolt | disc orange | cast + burst | none | bleed (unseen) | no |
| 26 | `fireball` | Fireball | Sorceress Weapon skill | bolt | cast 400, cd 8000 | cast, zap | tracer (own colour, others amber) + impact disc | cast + launch / impact | none | burn (unseen) | yes |
| 27 | `mend` | Mend | Elder Second move; lent mender | bolt | cast 150, cd 2000 | zap | tracer (own colour, others amber) | cast + launch / impact | none | regen (unseen) | yes |
| 28 | `sanctuary` | Healing Spring | Elder Signature | area 160 lasting | cast 300, cd 40000 | zap | disc green | cast | none | regen (unseen), cleanse (unseen) | yes |
| 29 | `war_standard` | War Standard | Whelp Weapon skill | ring 256 | cast 200, cd 25000 | bolt | disc green | cast | none | fortify (unseen) | no |
| 30 | `maul` | Maul | maul; The Warden | arc 125x120 | 550/80/600, cd 2000 | smash_two | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 31 | `quake` | Quake | The Warden | area 150 | cast 300, cd 9000 | bolt | disc orange | cast + burst | disc through the delay | - | no |
| 32 | `musket` | Musket | First Person: Brute, Soldier, Thief, Whelp; musket | bolt | at once | shoot (1 tick) | tracer (own colour, others amber) | cast + launch / impact | none | slow (unseen) | yes |
| 33 | `kick` | Kick | Brute Second move, Huntress Second move, Veteran Second move +1; Sparring master, Venomer | arc 64x60 | 120/50/250, cd 1500 | kick | wedge + slash | swing (own: at wind-up start) | wedge | - | yes |
| 34 | `shield_bash` | Shield Bash | Soldier Second move; Shield-bearer; lent ironclad | arc 60x60 | 150/50/300, cd 4000 | bash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 35 | `throwing_knife` | Throwing Knife | Thief Second move; Cutthroat | bolt | cast 100, cd 2000 | throw | tracer (own colour, others amber) | cast + launch / impact | none | - | no |
| 36 | `sword_2` | Backcut | Soldier chain | arc 76x110 | 120/60/280, cd 600 | cut | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 37 | `sword_3` | Downcut | Soldier chain | arc 80x70, knockdown | 260/70/450, cd 900 | smash | wedge + slash | swing (own: at wind-up start) | wedge | knockdown | no |
| 38 | `dagger_2` | Second Stab | Thief chain; Cutthroat | arc 58x80 | 80/40/180, cd 400 | stab | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 39 | `dagger_3` | Rising Stab | Thief chain; Cutthroat | arc 60x60, launched | 180/50/360, cd 800 | jab | wedge + slash | swing (own: at wind-up start) | wedge | launched | no |
| 40 | `knife` | Knife | First Person: everyone; dagger | arc 56x70 | 100/40/200, cd 400 | jab | wedge + slash | swing (own: at wind-up start) | wedge | - | yes |
| 41 | `pistol` | Pistol | presets: musketeer | bolt | at once | shoot (1 tick) | tracer (own colour, others amber) | cast + launch / impact | none | slow (unseen) | yes |
| 42 | `carbine` | Carbine | First Person: Brute, Soldier, Thief, Whelp; musket | bolt | at once | shoot (1 tick) | tracer (own colour, others amber) | cast + launch / impact | none | slow (unseen) | yes |
| 43 | `greatsword` | Greatsword | greatsword; lent ironclad | arc 96x120 | 320/90/520, cd 1100 | smash_two | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 44 | `bellow` | Bellow | Veteran Body skill; lent ironclad | ring 256, fortify | cast 200, cd 15000 | shoot, bolt | disc orange | cast + burst | none | taunt, fortify (unseen) | yes |
| 45 | `slam` | Ground Slam | hammer, mace, warhammer | ring 96 | cast 250, cd 4000 | smash | disc orange | cast + burst | none | - | no |
| 46 | `briar` | Briar Patch | Elder Weapon skill | area 140 lasting | cast 300, cd 15000 | bolt, zap | disc orange | cast + burst | none | regen (unseen) | no |
| 47 | `entangle` | Entangle | hammer, mace, warhammer (grass) | area 112 | cast 300, cd 12000 | bolt | disc orange | cast + burst | none | root | no |
| 48 | `axe` | Axe | axe | arc 70x80 | 200/60/350, cd 800 | slash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 49 | `spear` | Spear | Whelp Attack | arc 100x24 | 220/60/380, cd 900 | thrust | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 50 | `bow` | Bow | Huntress Attack | bolt | cast 150, cd 1100 | draw | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 51 | `wand` | Wand | Elder Attack | bolt | cast 120, cd 700 | zap | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 52 | `mace` | Mace | mace; Shield-bearer | arc 65x75 | 180/60/340, cd 750 | slash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 53 | `katana` | Katana | katana | arc 72x70 | 120/50/260, cd 520 | slash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 54 | `claymore` | Claymore | claymore | arc 90x110 | 280/80/480, cd 1000 | smash_two | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 55 | `greataxe` | Greataxe | Brute Attack | arc 80x90 | 300/80/500, cd 1100 | smash_two | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 56 | `warhammer` | Warhammer | warhammer | arc 85x100 | 320/90/520, cd 1200 | smash_two | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 57 | `scythe` | Scythe | scythe | arc 85x150 | 300/80/500, cd 1100 | smash_two | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 58 | `thorn` | Thorn | Sorceress technique | bolt | cast 150, cd 1000 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | bleed (unseen) | yes |
| 59 | `flame_burst` | Flame Burst | Sorceress Second move | cone 220 | cast 200, cd 2500 | bolt | full disc for a cone orange | cast + burst | none | burn (unseen) | no |
| 60 | `briar_burst` | Thorn Ring | staff (grass) | ring 128 | cast 250, cd 6000 | bolt | disc orange | cast + burst | none | root | no |
| 61 | `gust` | Gust | staff (air) | cone 200 | cast 150, cd 3000 | bolt | full disc for a cone orange | cast + burst | none | - | no |
| 62 | `staff_sweep` | Sweep | staff | arc 72x140 | 150/60/300, cd 2000 | slash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 63 | `pommel` | Pommel Strike | axe, katana, sword | arc 56x60 | 100/50/250, cd 1500 | punch | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 64 | `thrust` | Thrust | Soldier technique | arc 84x30 | 200/60/350, cd 700 | stab | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 65 | `hammer_sweep` | Hammer Sweep | hammer | arc 76x140 | 300/80/450, cd 1000 | slash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 66 | `volley` | Volley | Huntress technique | bolt x3 | cast 350, cd 1300 | draw | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 67 | `backstab` | Backstab | retired | arc 56x40 | 150/50/300, cd 500 | stab | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 68 | `fists` | Fists | Brute bare hands, Soldier bare hands, Thief bare hands +1 | arc 48x60 | 90/40/220, cd 450 | punch | wedge + slash | swing (own: at wind-up start) | wedge | - | yes |
| 69 | `fists_2` | Hook | Brute Hook, Soldier Hook, Thief Hook +1 | arc 48x60 | 80/40/260, cd 450 | punch | wedge + slash | swing (own: at wind-up start) | wedge | - | yes |
| 70 | `knife_hands` | Belt Knife | Huntress bare hands, Thief technique, Veteran bare hands | arc 56x70 | 100/40/200, cd 400 | jab | wedge + slash | swing (own: at wind-up start) | wedge | - | yes |
| 71 | `force_blow` | Force Bolt | empty hands, no element | bolt | cast 100, cd 600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 72 | `fire_blow` | Ember Flick | Sorceress bare hands | bolt | cast 100, cd 600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 73 | `water_blow` | Rime Flick | empty hands, water | bolt | cast 100, cd 600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 74 | `grass_blow` | Thorn Flick | Elder bare hands | bolt | cast 100, cd 600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 75 | `electric_blow` | Storm Flick | empty hands, electric | bolt | cast 100, cd 600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 76 | `ground_blow` | Stone Flick | empty hands, ground | bolt | cast 100, cd 600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 77 | `air_blow` | Gale Flick | empty hands, air | bolt | cast 100, cd 600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | yes |
| 78 | `chill_wave` | Frost Breath | staff (water); lent frostweaver | cone 200 | cast 150, cd 4000 | bolt | full disc for a cone orange | cast + burst | none | - | no |
| 79 | `static` | Static Shock | staff (electric) | cone 200 | cast 150, cd 4000 | bolt | full disc for a cone orange | cast + burst | none | - | no |
| 80 | `illusion_slash` | Illusion Slash | Soldier Weapon skill | bolt | cast 150, cd 6000 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | - | no |
| 81 | `tiger_roar` | Tiger Roar | Brute Weapon skill | ring 200 | cast 200, cd 15000 | bolt | disc orange | cast + burst | none | weaken (unseen), stagger | no |
| 82 | `whirlwind` | Whirlwind | claymore, greatsword, scythe | arc 96x360 | 250/90/450, cd 10000 | smash_two | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 83 | `deadeye` | Deadeye | Veteran Weapon skill | bolt | cast 300, cd 15000 | shoot | tracer (own colour, others amber) | cast + launch / impact | none | expose (unseen) | yes |
| 84 | `dispel` | Dispel | wand | bolt | cast 150, cd 8000 | zap | tracer (own colour, others amber) | cast + launch / impact | none | dispel (unseen) | yes |
| 85 | `purify` | Purify | Elder Body skill; lent mender | ring 160 | cast 200, cd 10000 | zap | disc green | cast | none | cleanse (unseen), regen (unseen) | yes |
| 86 | `break_armor` | Break Armor | Soldier Signature | arc 80x60, expose, weaken | 200/60/400, cd 30000 | slash | wedge + slash | swing (own: at wind-up start) | wedge | expose (unseen), weaken (unseen) | no |
| 87 | `primal_rage` | Primal Rage | Brute Signature | fury, expose | at once, cd 40000 | cast (1 tick) | none | none for its user | none | fury (unseen), expose (unseen) | no |
| 88 | `will_of_steel` | Will of Steel | claymore, greatsword, scythe | fortify, regen | at once, cd 35000 | cast (1 tick) | none | none for its user | none | fortify (unseen), regen (unseen) | no |
| 89 | `earthshaker` | Earthshaker | hammer, mace, warhammer | ring 200 | cast 300, cd 35000 | bolt | disc orange | cast + burst | none | knockdown, slow (unseen) | no |
| 90 | `tail_wind` | Tail Wind | Whelp Signature | ring 200 | cast 200, cd 35000 | bolt | disc green | cast | none | haste | no |
| 91 | `shadow_slash` | Shadow Slash | Thief Signature | arc 60x60, knockdown, bleed | 150/50/300, cd 30000 | jab | wedge + slash | swing (own: at wind-up start) | wedge | knockdown, bleed (unseen) | no |
| 92 | `arrow_rain` | Arrow Rain | Huntress Signature | area 160 lasting | cast 300, cd 35000 | draw | disc orange | cast + burst | none | slow (unseen) | yes |
| 93 | `venom_bolt` | Venom Bolt | Veteran Signature | bolt | cast 200, cd 30000 | shoot | tracer (own colour, others amber) | cast + launch / impact | none | bleed (unseen), slow (unseen) | yes |
| 94 | `seal_of_silence` | Seal of Silence | Sorceress Signature | area 128 | cast 400, cd 35000 | cast | disc orange | cast + burst | none | silence (unseen) | yes |
| 95 | `drill` | Drill Swing | practice_sword; Sparring master | arc 76x90 | 700/80/500, cd 2500 | smash | wedge + slash | swing (own: at wind-up start) | wedge | - | no |
| 96 | `venom_thorn` | Venom Thorn | thorn_staff (grass); Venomer | bolt | cast 300, cd 1600 | bolt | tracer (own colour, others amber) | cast + launch / impact | none | bleed (unseen) | no |

## The rows, in the order the table is closed

Each ability once, in the group where it is first needed (`KITS.md` says why this order).

### 1. Sorceress (staff, Fire): the first proof

#### 5 `firebolt`: Firebolt

- **State**: in a starter kit; slot primary; needs Fire; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: Attack (staff)
- **Who**: First Person: Sorceress: Attack (staff)
- **Who**: Weapons: the blow of staff (a body of Fire)
- **Verbs**: at 200: bolt 1400 u/s r 4, 6 fire, on hit burn
- **Timing**: cast 200 ms (13/4 t) to the release; script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 1200 ms (77/24 t); moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row for the staff: `bolt` mirrored with the staff pointed at the target (as `zap` is made for the wand); today the left palm casts and the staff hangs at the side |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (1.0, 0.42, 0.10), radius 4; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the left hand and the staff's head glow in the fire core (two glints growing with the cast); release: a flash at the head; flight: a flame head with tongues trailing and embers falling off, for everybody (today another's bolt is amber); impact: a small fire burst (a ring of tongues) |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `fire_charge` from the cast's first tick; `fire_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `fire_impact` where it ends, on a body, or quieter on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Burning (burn) on the body hit: nothing on the body (the own HUD chip with its picture only) | Burning on the hit body (IDENTITY 5) |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the weapon's head glows in the fire core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 59 `flame_burst`: Flame Burst

- **State**: in a starter kit; slot secondary; needs Fire; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: Second move (staff)
- **Who**: Weapons: the second move of staff (a body of Fire)
- **Verbs**: at 200: area cone 220 u x 60 deg at the feet, 6 fire, burn, one pulse
- **Timing**: cast 200 ms (13/4 t) to the release; script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 2500 ms (160/50 t); costs 2 MP; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row: the staff thrust out level in both hands (keyed), the blast from its head; today the left palm's `bolt` |
| Effect | a disc of 220 u (a cone of 60 deg is drawn as a full disc of its length) on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the staff's head glows in the fire core (two glints growing with the cast); strike: a fan of fire tongues leaning outward filling the true cone (today a full disc of the cone's length round the feet) |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `fire_charge` from the cast's first tick; `fire_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `fire_impact` once at the cone's far edge; per body hit the element's hit |
| Telegraph | none before it lands; then a full disc of the cone's length, not its shape | the true cone on the floor ahead from the cast's first tick, filling as the cast runs (as the melee wedge does), in the fire colours, the side in the rim's pattern |
| Status visual | Burning (burn) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Burning on the bodies caught |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 11 `parry`: Parry

- **State**: in a starter kit; slot guard; stance: parry
- **Who**: Bodies (starter hands, Action and Classic): Brute: Guard (greataxe); Huntress: Guard (bow); Sorceress: Guard (staff); Thief: Guard (dagger); Veteran: Guard (crossbow); Whelp: Guard (spear)
- **Who**: Everyone: the bare hands' guard, so the guard of anybody with nothing in the left hand (not in First Person)
- **Who**: Presets (bots, the arena, the lent squad): blade (Guard), shade (Guard)
- **Who**: Creatures: Sentinel (Guard; posted in no map)
- **Verbs**: guard: parry 90 deg, window 150 ms, whiff 400 ms; on success stagger and a riposte arc
- **Timing**: window 150 ms (10/3 t); a whiff locks 400 ms (26/8 t); cooldown 1000 ms (64/20 t); costs 1 ST
- **Note**: the guard of every two-hander today (greataxe, staff, spear, bow: no left-hand item, so the bare hands' parry; BODIES.md 3.4's "a two-hander -> Block" is not in the code)

| | Today | Target |
|---|---|---|
| Clip | blade, dagger: `block` on the `idle` legs; bow, gun: procedural guard; heavy, staff: `block_two` on the `idle` legs; spear: `block_spear` on the `idle` legs | keep the block clip of the hold (`block`, `block_two`, `block_spear`), raised at three times (exists); keyed parries for a bow and an aimed weapon (procedural today); a short off-balance on a whiff |
| Effect | none (a blow of the own hand that a guard takes whole says "Blocked" in grey) | the window (150 ms): a bright arc flash at the front when it opens; a parry that met a blow: the parry star at the contact and the attacker's reel; the riposte: a slash crescent |
| Sound on use | nothing when opened; `parry` (the clang) when the window closed within 0.25 s, that is when it met a blow | a short metal scrape when it opens (quiet) |
| Sound on hit | the riposte: `hit` if the attacker's health is carried; `stagger` (the riposte staggers) | `parry` as today when it met a blow; `slash_hit` for the riposte |
| Telegraph | none | the parry's arc as a quick flash at the feet for its 150 ms window |
| Status visual | Staggered (stagger) on the attacker: darkened to half (and the STAGGER stance: the procedural reel with the `hit` clip laid over) | Staggered on the attacker (IDENTITY 5) |
| First Person | not in First Person: First Person has no guard (MODES.md 3.7) | by design, none: First Person has no guard (MODES.md 3.7) |

#### 21 `haste`: Quickening

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: Body skill (staff)
- **Who**: First Person: Sorceress: Body skill (staff)
- **Who**: Presets (bots, the arena, the lent squad): frostweaver (Body skill), mender (active), shaman (Body skill)
- **Verbs**: at 0: haste on actor 10000 ms
- **Timing**: at once (no wind-up); script one tick; cooldown 20000 ms (1280/400 t); costs 3 MP

| | Today | Target |
|---|---|---|
| Clip | blade, staff: `cast` for one tick only (the script is one tick long): no motion is seen; wand: `zap` for one tick only (the script is one tick long): no motion is seen | a presentation gesture: a quick upward sweep of the arms, a light spring of the knees (keyed, about 0.3 s, cut by any stance); today a one-tick `cast` flick |
| Effect | none of its own | a pale ring rising up the body; then the Quickened streaks while it moves |
| Sound on use | own: nothing (an `ApplyStatus` makes no action the cues hear); another's: `cast` only if the one-tick CAST happens to be in a snapshot | `boon_land` pitched 1.2 |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | Quickened (haste) on the caster: brightened by 1.35 | Quickened on the caster: today's brightening kept, the streaks added |
| First Person | in First Person (a body skill: the body's in every style): nothing on the view model or in the view | a short pale edge of the screen and the sound |

#### 26 `fireball`: Fireball

(2026-12-31: 9 at the middle of the burst (was 3), for foes alone; the look is LOOK.md 13.14's. The table below is of before.)

- **State**: in a starter kit; slot active; needs Fire; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: Weapon skill (staff)
- **Who**: First Person: Sorceress: Weapon skill (staff)
- **Who**: Weapons: the Weapon skill of staff, wand (a body of Fire)
- **Verbs**: at 400: bolt 900 u/s r 6, 2 fire, on hit an area sphere r 96
- **Timing**: cast 400 ms (26/8 t) to the release; script 400 ms (26/8 t) (it ends at the release: no recovery on the server); cooldown 8000 ms (512/160 t); costs 4 MP; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | staff: `cast`; wand: `zap` | keep `cast` (the long raise for its 400 ms) and point the staff at the target |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (1.0, 0.42, 0.10), radius 6; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box; at the impact an area disc of 96 u, orange, with its burst (0.35 s), seen for the 100 ms echo | from the cast's first tick the left hand and the staff's head glow in the fire core (two glints growing with the cast); flight: a large flame head (radius 6) with a long tongue trail and falling embers; impact: a fire burst filling the true 96 u sphere's footprint, tongues leaning out |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `fire_charge` from the cast's first tick (pitch 0.8); `fire_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later); a low roar in flight (fire_charge pitched 0.6) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `burst` for the impact area; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `fire_impact` pitched 0.85 and the burst |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed and has no aim point to mark; its anticipation is the cast glow, and the 400 ms raise with the glow is what gives the target time to move |
| Status visual | Burning (burn) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Burning on the bodies in the burst |
| First Person | in First Person (the Weapon skill of a weapon the style holds, and it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the weapon's head glows in the fire core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 94 `seal_of_silence`: Seal of Silence

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: Signature (staff)
- **Who**: First Person: Sorceress: Signature (staff)
- **Who**: Weapons: the Signature of staff
- **Verbs**: at 400: area cylinder r 128 h 96 at the aim point (within 500 u), 5 blunt, silence, one pulse
- **Timing**: cast 400 ms (26/8 t) to the release; script 400 ms (26/8 t) (it ends at the release: no recovery on the server); cooldown 35000 ms (2240/700 t); costs 60% of MP; moves at 0.4x while it runs

| | Today | Target |
|---|---|---|
| Clip | `cast` (holding: staff) | keep `cast` (the long raise) and point the staff at the place |
| Effect | a disc of 128 u on the floor at the aim point (within 500 u), orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | a sealing ring drawn on the ground at the aim (128 u) through the cast, then struck with a dark flash; the Silenced mark on the caught |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `air_charge` pitched 0.7 through the cast; `silence_land` at the strike |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `silence_land` on each body silenced |
| Telegraph | none before it lands | the true circle at the aim point from the cast's first tick, filling as the cast runs (as the melee wedge does), in the blunt colours, the side in the rim's pattern (Silence's violet-grey) |
| Status visual | Silenced (silence) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Silenced on the bodies caught (8 s) |
| First Person | in First Person (the Signature of a weapon the style holds (a Signature is not filtered by the style: `essence_of` in worn.rs)): nothing on the view model; the disc on the floor as in third person | the staff glows; the ring on the ground ahead |

#### 72 `fire_blow`: Ember Flick

- **State**: in a starter kit; slot primary; needs Fire; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: bare hands (empty hands)
- **Who**: First Person: Sorceress: bare hands (empty hands)
- **Verbs**: at 100: bolt 1800 u/s r 3, 2 fire
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 600 ms (39/12 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: empty) | keep `bolt` (an empty hand's palm thrust fits) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (1.0, 0.42, 0.10), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the right palm glows in the fire core (two glints growing with the cast); flight: an ember, small; impact: a puff of tongues, small |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `fire_charge` from the cast's first tick (pitch 1.35, quieter); `fire_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `fire_impact` where it ends, on a body, or quieter on the world; pitch 1.35, quieter |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset; no prop, so no view model at all | no arms: a small fire glow at the lower right of the view through the cast, a flash there at the release |

#### 33 `kick`: Kick

- **State**: in a starter kit; slot secondary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Brute: Second move (greataxe); Huntress: Second move (bow); Veteran: Second move (crossbow); Whelp: Second move (spear)
- **Who**: First Person: Huntress: Second move (bow); Veteran: Second move (crossbow); Brute, Soldier, Thief, Whelp: Second move (musket); Sorceress: Second move (staff)
- **Who**: Everyone: the bare hands' second move, so the second move of every weapon without one of its own
- **Who**: Presets (bots, the arena, the lent squad): blade (Second move)
- **Who**: Creatures: Blacksmith (Second move; stands in the town, never fights), Sparring master (Second move; posted in the town), Training dummy (Second move; stands still in the town, never acts), Venomer (Second move; posted in the dungeon)
- **Verbs**: at 0: melee arc 64 u x 60 deg, 2 blunt
- **Timing**: wind-up 120 ms (8/3 t), active 50 ms (4/1 t), recovery 250 ms (16/5 t); script 420 ms (27/9 t); cooldown 1500 ms (96/30 t); costs 1 ST; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `kick` (own row) (holding: blade, bow, gun, heavy, spear, staff) | keep `kick` (own row) |
| Effect | wind-up: the wedge on the floor (64 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt short arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop; the struck body is shoved back |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (the bare hands' second move, which the style keeps when its weapon brings none): the view model is drawn back to the right through the wind-up, cut across to the left on the swing, half back in the recovery; the slash band crosses the view under the eye; the wedge on the floor | no legs in First Person: a short view nudge and the blunt ring at the hit; in First Person the view model is the musket in hand, so the swing moves the musket: show the blow as a view nudge instead |

#### 40 `knife`: Knife

- **State**: in a starter kit; slot extra; stance: blow
- **Who**: First Person: Huntress: the knife (key 3) (bow); Veteran: the knife (key 3) (crossbow); Brute, Soldier, Thief, Whelp: the knife (key 3) (musket); Sorceress: the knife (key 3) (staff); Elder: the knife (key 3) (wand)
- **Who**: Weapons: the blow of dagger
- **Who**: Everyone in First Person: the knife on key 3
- **Who**: Presets (bots, the arena, the lent squad): musketeer (the knife (key 3))
- **Verbs**: at 0: melee arc 56 u x 70 deg, 4 slash
- **Timing**: wind-up 100 ms (7/2 t), active 40 ms (3/1 t), recovery 200 ms (13/4 t); script 340 ms (22/7 t); cooldown 400 ms (26/8 t); moves at 1.0x while it runs

| | Today | Target |
|---|---|---|
| Clip | `jab` (holding: dagger) | keep `jab` (what others see of a gunman's knife) |
| Effect | wind-up: the wedge on the floor (56 u x 70 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash short crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); quiet (gain 0.5): "silent" in MODES.md 3.7 |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (the knife on key 3): the view model is drawn back to the right through the wind-up, cut across to the left on the swing, half back in the recovery; the slash band crosses the view under the eye; the wedge on the floor | the view model's swing as today (back, across, half back), the slash crescent crossing under the eye, the hit-stop held on the view model |

### 2. Soldier (sword and shield)

#### 0 `sword`: Sword

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Soldier: Attack (sword + shield)
- **Who**: Weapons: the blow of sword
- **Who**: Presets (bots, the arena, the lent squad): blade (Attack)
- **Who**: Creatures: Sentinel (Attack; posted in no map)
- **Verbs**: at 0: melee arc 72 u x 90 deg, 6 slash, up to 3 targets
- **Timing**: wind-up 150 ms (10/3 t), active 60 ms (4/2 t), recovery 300 ms (20/6 t); script 510 ms (33/11 t); cooldown 600 ms (39/12 t); moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: blade) | keep `slash` (the chain's first cut) |
| Effect | wind-up: the wedge on the floor (72 u x 90 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 36 `sword_2`: Backcut

- **State**: in a starter kit; slot extra; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Soldier: chain stage (sword + shield)
- **Who**: Weapons: the blow of sword
- **Who**: Presets (bots, the arena, the lent squad): blade (chain stage)
- **Who**: Creatures: Sentinel (chain stage; posted in no map)
- **Verbs**: at 0: melee arc 76 u x 110 deg, 6 slash, up to 3 targets
- **Timing**: wind-up 120 ms (8/3 t), active 60 ms (4/2 t), recovery 280 ms (18/6 t); script 460 ms (30/10 t); cooldown 600 ms (39/12 t); moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `cut` (own row) (holding: blade) | keep `cut` (own row): a cut back across, unlike the first |
| Effect | wind-up: the wedge on the floor (76 u x 110 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop; drawn the other way across (left to right) so the chain reads |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.08 so the second cut answers the first |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a stage of a melee weapon's chain | by design, none: a stage of a melee weapon's chain |

#### 37 `sword_3`: Downcut

- **State**: in a starter kit; slot extra; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Soldier: chain stage (sword + shield)
- **Who**: Weapons: the blow of sword
- **Who**: Presets (bots, the arena, the lent squad): blade (chain stage)
- **Who**: Creatures: Sentinel (chain stage; posted in no map)
- **Verbs**: at 0: melee arc 80 u x 70 deg, 8 slash, up to 2 targets; at 260: knockdown on hit 1500 ms
- **Timing**: wind-up 260 ms (17/6 t), active 70 ms (5/2 t), recovery 450 ms (29/9 t); knockdown at 260 ms (17/6 t); script 780 ms (50/16 t); cooldown 900 ms (58/18 t); moves at 0.4x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash` (own row) (holding: blade) | keep `smash` (own row); the target falls by the knockdown clip (see status) |
| Effect | wind-up: the wedge on the floor (80 u x 70 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse; a vertical crescent down to the floor and a blunt dust ring where it ends |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | Knocked Down (knockdown) on the body hit: the DOWN stance (a procedural pose on the ground) | Knockdown on the struck body (IDENTITY 5: a keyed fall, the dust ring, `LayToIdle` at the end) |
| First Person | not in First Person: a stage of a melee weapon's chain | by design, none: a stage of a melee weapon's chain |

#### 34 `shield_bash`: Shield Bash

- **State**: in a starter kit; slot secondary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Soldier: Second move (sword + shield)
- **Who**: Left hand: the second move of a shield, buckler or tower shield (over the weapon's own)
- **Who**: Presets (bots, the arena, the lent squad): ironclad (Second move)
- **Who**: Creatures: Shield-bearer (Second move; posted in the dungeon)
- **Verbs**: at 0: melee arc 60 u x 60 deg, 4 blunt, unparryable
- **Timing**: wind-up 150 ms (10/3 t), active 50 ms (4/1 t), recovery 300 ms (20/6 t); script 500 ms (32/10 t); cooldown 4000 ms (256/80 t); costs 2 ST; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bash` (own row) (holding: blade, heavy) | keep `bash` (own row) |
| Effect | wind-up: the wedge on the floor (60 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt short arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop; a shock ring at the shield's face |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone; `block_shield` layered (shield on body) |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double); a broken outer rim: it cannot be parried |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: the shield's second move does not shoot, so the style does not take it | by design, none: the shield's second move does not shoot, so the style does not take it |

#### 10 `shield_wall`: Shield Wall

- **State**: in a starter kit; slot guard; stance: guard
- **Who**: Bodies (starter hands, Action and Classic): Soldier: Guard (sword + shield)
- **Who**: Left hand: the guard of a shield, buckler or tower shield
- **Who**: Presets (bots, the arena, the lent squad): ironclad (Guard)
- **Who**: Creatures: Shield-bearer (Guard; posted in the dungeon)
- **Verbs**: guard: block 150 deg, 80%, stops bolts
- **Timing**: held while the guard key is down

| | Today | Target |
|---|---|---|
| Clip | `shield_up` (holding: blade + left shield, heavy + left shield) | keep `shield_up`; on a guard broken, the library's unused `Idle_Shield_Break` |
| Effect | none (a blow of the own hand that a guard takes whole says "Blocked" in grey) | while held: the block arc (150 degrees) as a faint band at the feet; each blocked blow: the block flash on the shield and glancing sparks; a broken guard: the shield thrown aside and a stagger |
| Sound on use | nothing when raised; nothing when a blow is blocked (a block is not heard) | nothing when raised, or a soft leather creak |
| Sound on hit | none (no damage) | `block_shield` on every blocked blow; `blunt_hit_heavy` when the guard breaks |
| Telegraph | none | the guard's own arc on the floor while it is held, so the attacker sees where it is shut |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: First Person has no guard (MODES.md 3.7) | by design, none: First Person has no guard (MODES.md 3.7) |

#### 17 `overhead`: Mighty Strike

- **State**: in a starter kit; slot active; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Soldier: Body skill (sword + shield)
- **Who**: First Person: Soldier: Body skill (musket)
- **Who**: Presets (bots, the arena, the lent squad): blade (Body skill), musketeer (Body skill)
- **Who**: Creatures: Sentinel (active; posted in no map)
- **Verbs**: at 0: melee arc 80 u x 60 deg, 8 slash, up to 3 targets
- **Timing**: wind-up 350 ms (23/7 t), active 60 ms (4/2 t), recovery 500 ms (32/10 t); script 910 ms (59/19 t); cooldown 6000 ms (384/120 t); costs 2 ST; moves at 0.4x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash` (own row) (holding: blade, gun) | keep `smash` (own row) |
| Effect | wind-up: the wedge on the floor (80 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash vertical crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse; a blunt dust ring where it lands |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (a body skill: the body's in every style): the view model is drawn back to the right through the wind-up, cut across to the left on the swing, half back in the recovery; the slash band crosses the view under the eye; the wedge on the floor | the view model's swing as today (back, across, half back), the slash crescent crossing under the eye, the hit-stop held on the view model; a view impulse on a hit; in First Person the view model is the musket in hand, so the swing moves the musket: show the blow as a view nudge instead |

#### 80 `illusion_slash`: Illusion Slash

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Soldier: Weapon skill (sword + shield)
- **Who**: Weapons: the Weapon skill of sword, katana
- **Verbs**: at 150: bolt 1200 u/s r 12, 6 slash, through 2
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 6000 ms (384/120 t); costs 2 ST; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: blade) | an own row: a fast horizontal cut that sends the wave (`slash` at the release tick; today the left palm's `bolt` with the sword at the side) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 12; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the blade glows in the slash core (two glints growing with the cast); release: the crescent leaves the blade; flight: a standing slash crescent, 24 u tall, flying 450 u, passing through up to three bodies; hit: a cut line on each |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `slash_swing` at the release, then a thin whistle in flight (`air_release` pitched 1.4, quiet) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on each body it passes through |
| Telegraph | none: the cast clip is the only sign before the release | a faint line on the floor ahead from the cast's first tick, its 450 u flight, its width the crescent's |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 86 `break_armor`: Break Armor

- **State**: in a starter kit; slot active; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Soldier: Signature (sword + shield)
- **Who**: Weapons: the Signature of sword, katana
- **Verbs**: at 0: melee arc 80 u x 60 deg, 8 slash; at 200: expose on hit 12000 ms; at 200: weaken on hit 12000 ms
- **Timing**: wind-up 200 ms (13/4 t), active 60 ms (4/2 t), recovery 400 ms (26/8 t); expose at 200 ms (13/4 t); weaken at 200 ms (13/4 t); script 660 ms (43/14 t); cooldown 30000 ms (1920/600 t); costs 60% of ST; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: blade) | an own row: a heavier cut (the library's `Sword_Regular_C`'s strongest stroke, or `cut` slowed), distinct from the plain sword |
| Effect | wind-up: the wedge on the floor (80 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop; the hit leaves the Exposed and Weakened marks |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone; a glassy crack (`air_tick`) as the armour breaks |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | Exposed (expose) on the body hit: nothing on the body (the own HUD chip with its picture only); Weakened (weaken) on the body hit: nothing on the body (the own HUD chip with its picture only) | Exposed and Weakened on the struck body, both 12 s (IDENTITY 5) |
| First Person | not in First Person: the Signature of a weapon the style does not hold | by design, none: the Signature of a weapon the style does not hold |

#### 64 `thrust`: Thrust

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Soldier: technique (sword + shield)
- **Who**: Weapons: the blow of sword
- **Verbs**: at 0: melee arc 84 u x 30 deg, 7 pierce
- **Timing**: wind-up 200 ms (13/4 t), active 60 ms (4/2 t), recovery 350 ms (23/7 t); script 610 ms (40/13 t); cooldown 700 ms (45/14 t); moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `stab` (own row) (holding: blade) | keep `stab` (own row) |
| Effect | wind-up: the wedge on the floor (84 u x 30 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the pierce thrust line sweeping the arc in its active ticks; hit: the pierce hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `pierce_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the pierce colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 68 `fists`: Fists

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Brute: bare hands (empty hands); Soldier: bare hands (empty hands); Thief: bare hands (empty hands); Whelp: bare hands (empty hands)
- **Who**: First Person: Brute, Thief, Whelp: bare hands (empty hands)
- **Verbs**: at 0: melee arc 48 u x 60 deg, 2 blunt
- **Timing**: wind-up 90 ms (6/2 t), active 40 ms (3/1 t), recovery 220 ms (15/5 t); script 350 ms (23/7 t); cooldown 450 ms (29/9 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `punch` (own row) (holding: empty) | keep `punch` (own row) |
| Effect | wind-up: the wedge on the floor (48 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt short arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop; a small ring at the fist |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.3, short (a fist, not a weapon) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: a body's own melee (`gun_melee`)): the view model is drawn back to the right through the wind-up, cut across to the left on the swing, half back in the recovery; the slash band crosses the view under the eye; the wedge on the floor; no prop, so no view model at all | no arms in First Person: a short view nudge forward at the strike and the blunt ring at the hit; nothing drawn of a hand |

#### 69 `fists_2`: Hook

- **State**: in a starter kit; slot extra; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Brute: chain stage of the bare hands (empty hands); Soldier: chain stage of the bare hands (empty hands); Thief: chain stage of the bare hands (empty hands); Whelp: chain stage of the bare hands (empty hands)
- **Who**: First Person: Brute, Thief, Whelp: chain stage of the bare hands (empty hands)
- **Verbs**: at 0: melee arc 48 u x 60 deg, 2 blunt
- **Timing**: wind-up 80 ms (6/2 t), active 40 ms (3/1 t), recovery 260 ms (17/6 t); script 380 ms (25/8 t); cooldown 450 ms (29/9 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `punch` (own row) (holding: empty) | the library's unused `Melee_Hook` and `Melee_Hook_Rec` (UAL2): a hook, as the words call it (today `punch` again) |
| Effect | wind-up: the wedge on the floor (48 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt short arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop; swept from the side (a hook) |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.2 |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (a stage of the chain of fists, which the style holds): the view model is drawn back to the right through the wind-up, cut across to the left on the swing, half back in the recovery; the slash band crosses the view under the eye; the wedge on the floor | as the fists, the nudge sideways |

#### 32 `musket`: Musket

- **State**: in a starter kit; slot primary; stance: cast
- **Who**: First Person: Brute, Soldier, Thief, Whelp: Attack (musket)
- **Who**: Weapons: the blow of musket
- **Who**: Presets (bots, the arena, the lent squad): musketeer (Attack)
- **Verbs**: at 0: bolt 20000 u/s r 2, 11 pierce, on hit slow
- **Timing**: at once (no wind-up); script one tick; cycle 1200 ms (77/24 t) (its cooldown), reload 2800 ms (180/56 t), magazine 1; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `shoot` for one tick only (the script is one tick long): no motion is seen (holding: gun) | the shot has no stance (its script is one tick): play the `shoot` clip's kick on the arms after the shot as presentation; the aim idle as today |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box; a dark mark where it meets the world (20 s) | a muzzle flash (a burst of short white-yellow rays) and a grey smoke puff that drifts up; the tracer as today; the bullet mark as today |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `gunshot` (loud, MODES.md 3.8: the reach of the thunderclap), then `reload` sounds while it reloads; `click_empty` on an empty magazine |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body; a ricochet tick on the world |
| Telegraph | none | by design, none: a shot is aimed; the cone is the crosshair |
| Status visual | Slowed (slow) on the body hit: nothing on the body (the own HUD chip with its picture only) | Slowed on the hit body (IDENTITY 5) |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the view kick and the recoil punch as today, plus the muzzle flash at the view model's muzzle |

#### 42 `carbine`: Carbine

- **State**: in a starter kit; slot primary; stance: cast
- **Who**: First Person: Brute, Soldier, Thief, Whelp: technique (musket)
- **Who**: Weapons: the blow of musket
- **Verbs**: at 0: bolt 20000 u/s r 2, 3 pierce, on hit slow
- **Timing**: at once (no wind-up); script one tick; cycle 100 ms (7/2 t) (its cooldown), reload 2400 ms (154/48 t), magazine 25; moves at 0.7x while it runs
- **Note**: drawn as the musket until it has a model (abilities.toml)

| | Today | Target |
|---|---|---|
| Clip | `shoot` for one tick only (the script is one tick long): no motion is seen (holding: gun) | as the musket, at its rate of 100 ms |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box; a dark mark where it meets the world (20 s) | muzzle flashes at the cycle; tracers; marks |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `gunshot` pitched 1.2 and shorter, one a shot |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` |
| Telegraph | none | by design, none: aimed; the crosshair |
| Status visual | Slowed (slow) on the body hit: nothing on the body (the own HUD chip with its picture only) | Slowed on the hit body |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | kick and flash a shot |

### 3. Elder (wand and focus, Grass)

#### 51 `wand`: Wand

- **State**: in a starter kit; slot primary; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Elder: Attack (wand + focus)
- **Who**: First Person: Elder: Attack (wand)
- **Who**: Weapons: the blow of wand
- **Verbs**: at 120: bolt 2000 u/s r 3, 4 blunt
- **Timing**: cast 120 ms (8/3 t) to the release; script 120 ms (8/3 t) (it ends at the release: no recovery on the server); cooldown 700 ms (45/14 t); moves at 0.8x while it runs

| | Today | Target |
|---|---|---|
| Clip | `zap` (holding: wand) | keep `zap` |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the wand's tip glows in the blunt core (two glints growing with the cast); flight: a small blunt-white orb with a faint ring trail; hit: the blunt shock ring |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `blunt_swing` pitched 1.4 as a soft whoosh at the release (a bolt of force) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` pitched 1.3 |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the wand's tip glows in the blunt core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 27 `mend`: Mend

- **State**: in a starter kit; slot secondary; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Elder: Second move (wand + focus)
- **Who**: First Person: Elder: Second move (wand)
- **Who**: Left hand: the second move of a focus (over the weapon's own)
- **Who**: Presets (bots, the arena, the lent squad): mender (Second move)
- **Verbs**: at 150: bolt 1600 u/s r 6, 0 blunt, on hit regen
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 2000 ms (128/40 t); costs 1 MP; moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `zap` (holding: wand) | keep `zap` with a wand; `bolt` with anything else (a toss) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0) (a zero packet of blunt: steel), radius 6; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the hand glows in the heal core (two glints growing with the cast); flight: a heal mote with a short sparkle trail; on whoever it hits: the heal motes rising |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `heal_land` pitched 1.2 at the release (soft) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body | `heal_land` on the body it heals, then a quiet shimmer at each Regen pulse |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Mending (regen) on the body hit: nothing on the body (the own HUD chip with its picture only) | Mending on whoever it hits (IDENTITY 5) |
| First Person | in First Person (a left-hand second move that shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the wand's tip glows in the heal core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 12 `brace`: Block

- **State**: in a starter kit; slot guard; stance: guard
- **Who**: Bodies (starter hands, Action and Classic): Elder: Guard (wand + focus)
- **Who**: Left hand: the guard of a focus
- **Who**: Presets (bots, the arena, the lent squad): frostweaver (Guard), mender (Guard), shaman (Guard)
- **Verbs**: guard: block 120 deg, 50%
- **Timing**: held while the guard key is down

| | Today | Target |
|---|---|---|
| Clip | blade: `block` on the `idle` legs; staff: `block_two` on the `idle` legs; wand + left other: procedural guard (the left hand holds a thing with no row: the shield arm pose) | a keyed guard for a focus in the left hand (the book held up before the chest; procedural today); `block` or `block_two` for a weapon as today |
| Effect | none (a blow of the own hand that a guard takes whole says "Blocked" in grey) | while held: the block arc (120 degrees) as a faint band at the feet; each blocked blow: the block flash and sparks |
| Sound on use | nothing when raised; nothing when a blow is blocked (a block is not heard) | nothing when raised |
| Sound on hit | none (no damage) | `block_weapon` on every blocked blow (a focus: a dull book thud, pitch 0.7) |
| Telegraph | none | the guard's own arc on the floor while it is held |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: First Person has no guard (MODES.md 3.7) | by design, none: First Person has no guard (MODES.md 3.7) |

#### 85 `purify`: Purify

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Elder: Body skill (wand + focus)
- **Who**: First Person: Elder: Body skill (wand)
- **Who**: Presets (bots, the arena, the lent squad): mender (Body skill)
- **Verbs**: at 200: area cylinder r 160 h 96 at the feet, cleanse, regen, one pulse
- **Timing**: cast 200 ms (13/4 t) to the release; script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 10000 ms (640/200 t); costs 3 MP; moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `zap` (holding: wand) | a keyed wash: both arms raised and lowered (today `zap`) |
| Effect | a disc of 160 u on the floor at the feet, green (0.25, 0.9, 0.45): helpful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | a heal ring rising from the feet out to 160 u; the Cleanse ring on each ally in it; heal motes |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `heal_land` pitched 1.2 |
| Sound on hit | nothing for the area (a helpful area is silent) | the Cleanse chime on each ally it took something off |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the heal colours, the side in the rim's pattern |
| Status visual | Cleanse (cleanse) on the allies it catches: nothing (instant, never stored, never on the wire); Mending (regen) on the allies it catches: nothing on the body (the own HUD chip with its picture only) | Cleanse and Mending on the allies in it |
| First Person | in First Person (a body skill: the body's in every style): nothing on the view model; the disc on the floor as in third person | a soft green edge of the screen and the sound |

#### 46 `briar`: Briar Patch

- **State**: in a starter kit; slot active; needs Grass; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Elder: Weapon skill (wand + focus)
- **Who**: Weapons: the Weapon skill of staff, wand (a body of Grass)
- **Who**: Presets (bots, the arena, the lent squad): shaman (active)
- **Verbs**: at 300: area cylinder r 140 h 96 at the aim point (within 500 u), 1 grass, regen, lasts 10000 ms (pulse 1000 ms)
- **Timing**: cast 300 ms (20/6 t) to the release; the area lasts 10000 ms (640/200 t), a pulse every 1000 ms (64/20 t); script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 15000 ms (960/300 t); costs 4 MP; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | blade, staff: `bolt`; wand: `zap` | keep `zap` with a wand; with a staff the staff's pointing row; with a hammer `bolt` |
| Effect | a disc of 140 u on the floor at the aim point (within 500 u), orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; lies for 10000 ms | from the cast's first tick the hand or the staff's head glows in the grass core (two glints growing with the cast); a patch of branching briars growing through the true cylinder (140 u) for its 10 s, swaying; heal motes on the allies in it |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `grass_charge` from the cast's first tick; `grass_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `grass_tick` each pulse (quiet); a soft shimmer for an ally healed |
| Telegraph | none before it lands | the true circle at the aim point from the cast's first tick, filling as the cast runs (as the melee wedge does), in the grass colours, the side in the rim's pattern |
| Status visual | Mending (regen) on the allies it catches: nothing on the body (the own HUD chip with its picture only) | Mending on the allies in it; the grass hit on everyone in it |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 28 `sanctuary`: Healing Spring

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Elder: Signature (wand + focus)
- **Who**: First Person: Elder: Signature (wand)
- **Who**: Weapons: the Signature of wand
- **Verbs**: at 300: area cylinder r 160 h 96 at the aim point (within 500 u), cleanse, regen, lasts 10000 ms (pulse 1000 ms)
- **Timing**: cast 300 ms (20/6 t) to the release; the area lasts 10000 ms (640/200 t), a pulse every 1000 ms (64/20 t); script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 40000 ms (2560/800 t); costs 60% of MP; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `zap` (holding: wand) | keep `zap` (the wand pointed at the place) |
| Effect | a disc of 160 u on the floor at the aim point (within 500 u), green (0.25, 0.9, 0.45): helpful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; lies for 10000 ms | a spring: heal motes welling up through the true cylinder (160 u) for its 10 s, a soft ring at each pulse; the Cleanse ring on each ally in it at a pulse |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `heal_land` pitched 0.8 as it opens |
| Sound on hit | nothing for the area (a helpful area is silent) | a quiet shimmer each pulse; the Cleanse chime when a pulse took something off |
| Telegraph | none before it lands | the true circle at the aim point from the cast's first tick, filling as the cast runs (as the melee wedge does), in the heal colours, the side in the rim's pattern |
| Status visual | Mending (regen) on the allies it catches: nothing on the body (the own HUD chip with its picture only); Cleanse (cleanse) on the allies it catches: nothing (instant, never stored, never on the wire) | Mending and Cleanse on the allies in it |
| First Person | in First Person (the Signature of a weapon the style holds (a Signature is not filtered by the style: `essence_of` in worn.rs)): nothing on the view model; the disc on the floor as in third person | the wand's tip glows; the spring on the ground ahead |

#### 74 `grass_blow`: Thorn Flick

- **State**: in a starter kit; slot primary; needs Grass; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Elder: bare hands (empty hands)
- **Who**: First Person: Elder: bare hands (empty hands)
- **Verbs**: at 100: bolt 1800 u/s r 3, 2 grass
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 600 ms (39/12 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: empty) | keep `bolt` (an empty hand's palm thrust fits) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.35, 0.80, 0.30), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the right palm glows in the grass core (two glints growing with the cast); flight: a thorn, small; impact: a few thorns, small |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `grass_charge` from the cast's first tick (pitch 1.35, quieter); `grass_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `grass_impact` where it ends, on a body, or quieter on the world; pitch 1.35, quieter |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset; no prop, so no view model at all | no arms: a small grass glow at the lower right of the view through the cast, a flash there at the release |

#### 84 `dispel`: Dispel

- **State**: by weapon (in no starter kit); slot secondary; stance: cast
- **Who**: Weapons: the second move of wand
- **Verbs**: at 150: bolt 1800 u/s r 4, 0 blunt, on hit dispel
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 8000 ms (512/160 t); costs 2 MP; moves at 0.7x while it runs
- **Note**: its colour is Dispel's violet-grey, not an element (it has none)

| | Today | Target |
|---|---|---|
| Clip | `zap` (holding: wand) | keep `zap` |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0) (a zero packet of blunt: steel), radius 4; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the wand's tip glows in the air core (two glints growing with the cast); flight: a small violet-grey orb; on the hit body: the Dispel ring falling and its boons' marks shattering |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `air_release` pitched 0.9 at the release |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body | the falling glassy pop of Dispel on the body hit |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Dispel (dispel) on the body hit: nothing (instant, never stored, never on the wire) | Dispel on whoever it hits (IDENTITY 5) |
| First Person | in First Person (the second move of a weapon the style holds, and it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the wand's tip glows in the air core through the cast; a flash and today's kick at the release; the missile as others see it |

### 4. Thief (dagger, Air)

#### 3 `dagger`: Dagger

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Thief: Attack (dagger)
- **Who**: Weapons: the blow of dagger
- **Who**: Presets (bots, the arena, the lent squad): shade (Attack)
- **Who**: Creatures: Cutthroat (Attack; posted in the dungeon)
- **Verbs**: at 0: melee arc 56 u x 70 deg, 4 slash
- **Timing**: wind-up 100 ms (7/2 t), active 40 ms (3/1 t), recovery 200 ms (13/4 t); script 340 ms (22/7 t); cooldown 400 ms (26/8 t); moves at 0.8x while it runs

| | Today | Target |
|---|---|---|
| Clip | `jab` (holding: dagger) | keep `jab` |
| Effect | wind-up: the wedge on the floor (56 u x 70 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash short crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.25 (a small blade) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 38 `dagger_2`: Second Stab

- **State**: in a starter kit; slot extra; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Thief: chain stage (dagger)
- **Who**: Weapons: the blow of dagger
- **Who**: Presets (bots, the arena, the lent squad): shade (chain stage)
- **Who**: Creatures: Cutthroat (chain stage; posted in the dungeon)
- **Verbs**: at 0: melee arc 58 u x 80 deg, 4 slash
- **Timing**: wind-up 80 ms (6/2 t), active 40 ms (3/1 t), recovery 180 ms (12/4 t); script 300 ms (20/6 t); cooldown 400 ms (26/8 t); moves at 0.8x while it runs

| | Today | Target |
|---|---|---|
| Clip | `stab` (own row) (holding: dagger) | keep `stab` (own row) |
| Effect | wind-up: the wedge on the floor (58 u x 80 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the pierce thrust line sweeping the arc in its active ticks; hit: the pierce hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `pierce_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the pierce colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a stage of a melee weapon's chain | by design, none: a stage of a melee weapon's chain |

#### 39 `dagger_3`: Rising Stab

- **State**: in a starter kit; slot extra; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Thief: chain stage (dagger)
- **Who**: Weapons: the blow of dagger
- **Who**: Presets (bots, the arena, the lent squad): shade (chain stage)
- **Who**: Creatures: Cutthroat (chain stage; posted in the dungeon)
- **Verbs**: at 0: melee arc 60 u x 60 deg, 6 pierce; at 180: launched on hit 900 ms
- **Timing**: wind-up 180 ms (12/4 t), active 50 ms (4/1 t), recovery 360 ms (24/8 t); launched at 180 ms (12/4 t); script 590 ms (38/12 t); cooldown 800 ms (52/16 t); moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `jab` (holding: dagger) | an own row: a rising stab, keyed from `stab` with the point turned up and the body rising onto the toes (today the hold's `jab`, the same as the first stab) |
| Effect | wind-up: the wedge on the floor (60 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the pierce thrust line sweeping the arc in its active ticks; hit: the pierce hit shape at `Hit.at`, both bodies held for the authored hit-stop; drawn rising; the struck body is thrown up (see status) |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `pierce_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 0.95 |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone; an `air_release` as the body leaves the ground |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the pierce colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | Airborne (launched) on the body hit: the DOWN stance, lifted by the zone's movement | Launched on the struck body (IDENTITY 5) |
| First Person | not in First Person: a stage of a melee weapon's chain | by design, none: a stage of a melee weapon's chain |

#### 35 `throwing_knife`: Throwing Knife

- **State**: in a starter kit; slot secondary; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Thief: Second move (dagger)
- **Who**: Weapons: the second move of dagger
- **Who**: Presets (bots, the arena, the lent squad): shade (Second move)
- **Who**: Creatures: Cutthroat (Second move; posted in the dungeon)
- **Verbs**: at 100: bolt 1200 u/s r 2, 4 pierce
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 2000 ms (128/40 t); costs 1 ST; moves at 0.8x while it runs

| | Today | Target |
|---|---|---|
| Clip | `throw` (own row) (holding: dagger) | keep `throw` (own row) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | flight: a small spinning blade (a crescent turning) 300 u and gone; hit: the puncture star |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `pierce_loose_bow` pitched 1.5 (a flick), a zip in flight |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 24 `slip`: Fade

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Thief: Body skill (dagger)
- **Who**: First Person: Thief: Body skill (musket)
- **Who**: Presets (bots, the arena, the lent squad): shade (Body skill)
- **Verbs**: at 0: stealth on actor 4000 ms
- **Timing**: at once (no wind-up); script one tick; cooldown 12000 ms (768/240 t); costs 2 ST

| | Today | Target |
|---|---|---|
| Clip | dagger: `cast` for one tick only (the script is one tick long): no motion is seen; gun: `shoot` for one tick only (the script is one tick long): no motion is seen | the same gesture as Stealth, shorter (0.2 s) |
| Effect | none of its own | a puff of shadow wisps, then the Hidden look |
| Sound on use | own: nothing (an `ApplyStatus` makes no action the cues hear); another's: `cast` only if the one-tick CAST happens to be in a snapshot | `stealth_in` pitched 1.2 |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | Hidden (stealth) on the caster: not sent to anybody further than its magnitude (256 u) and never past the PVS; drawn as usual within it | Hidden on the caster for 4 s |
| First Person | in First Person (a body skill: the body's in every style): nothing on the view model or in the view | a violet edge on the screen while Hidden |

#### 23 `vanish`: Stealth

- **State**: in a starter kit; slot active; needs Air; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Thief: Weapon skill (dagger)
- **Who**: Weapons: the Weapon skill of dagger (a body of Air)
- **Who**: Presets (bots, the arena, the lent squad): shade (active)
- **Verbs**: at 0: stealth on actor 10000 ms
- **Timing**: at once (no wind-up); script one tick; cooldown 20000 ms (1280/400 t); costs 3 MP

| | Today | Target |
|---|---|---|
| Clip | `cast` for one tick only (the script is one tick long): no motion is seen (holding: dagger) | a presentation gesture: a crouch and a sweep of the arm as if drawing a cloak (keyed, 0.3 s) |
| Effect | none of its own | shadow wisps gathering round the body, then the Hidden look |
| Sound on use | own: nothing (an `ApplyStatus` makes no action the cues hear); another's: `cast` only if the one-tick CAST happens to be in a snapshot | `stealth_in` |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | Hidden (stealth) on the caster: not sent to anybody further than its magnitude (256 u) and never past the PVS; drawn as usual within it | Hidden on the caster (IDENTITY 5: darkened, violet wisps; others beyond 256 u are not sent it at all) |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 91 `shadow_slash`: Shadow Slash

- **State**: in a starter kit; slot active; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Thief: Signature (dagger)
- **Who**: Weapons: the Signature of dagger
- **Verbs**: at 0: melee arc 60 u x 60 deg, 10 pierce, unparryable; at 150: knockdown on hit 2000 ms; at 150: bleed on hit 10000 ms
- **Timing**: wind-up 150 ms (10/3 t), active 50 ms (4/1 t), recovery 300 ms (20/6 t); knockdown at 150 ms (10/3 t); bleed at 150 ms (10/3 t); script 500 ms (32/10 t); cooldown 30000 ms (1920/600 t); costs 60% of ST; moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `jab` (holding: dagger) | an own row: a crouching lunge-stab (keyed from `stab`, the body low and forward); today the dagger's plain `jab` |
| Effect | wind-up: the wedge on the floor (60 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the pierce thrust line sweeping the arc in its active ticks; hit: the pierce hit shape at `Hit.at`, both bodies held for the authored hit-stop; drawn dark (air's shadow edge) and the knockdown |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `pierce_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) with a shadow inhale before it |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone; a wet tear for the bleed |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the pierce colours, the side shown by the rim (own whole, ally dashed, foe double); a broken outer rim: it cannot be parried |
| Status visual | Knocked Down (knockdown) on the body hit: the DOWN stance (a procedural pose on the ground); Bleeding (bleed) on the body hit: nothing on the body (the own HUD chip with its picture only) | Knocked Down 2 s and Bleeding 10 s on the struck body |
| First Person | not in First Person: the Signature of a weapon the style does not hold | by design, none: the Signature of a weapon the style does not hold |

#### 70 `knife_hands`: Belt Knife

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Huntress: bare hands (empty hands); Thief: technique (dagger); Veteran: bare hands (empty hands)
- **Who**: First Person: Huntress, Soldier, Veteran: bare hands (empty hands)
- **Who**: Weapons: the blow of dagger
- **Verbs**: at 0: melee arc 56 u x 70 deg, 4 slash
- **Timing**: wind-up 100 ms (7/2 t), active 40 ms (3/1 t), recovery 200 ms (13/4 t); script 340 ms (22/7 t); cooldown 400 ms (26/8 t); moves at 1.0x while it runs

| | Today | Target |
|---|---|---|
| Clip | `jab` (holding: dagger) | keep `jab` |
| Effect | wind-up: the wedge on the floor (56 u x 70 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash short crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.25 |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: a body's own melee (`gun_melee`)): the view model is drawn back to the right through the wind-up, cut across to the left on the swing, half back in the recovery; the slash band crosses the view under the eye; the wedge on the floor | the view model's swing as today (back, across, half back), the slash crescent crossing under the eye, the hit-stop held on the view model |

### 5. Brute (greataxe)

#### 55 `greataxe`: Greataxe

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Brute: Attack (greataxe)
- **Who**: Weapons: the blow of greataxe
- **Verbs**: at 0: melee arc 80 u x 90 deg, 9 slash, up to 2 targets
- **Timing**: wind-up 300 ms (20/6 t), active 80 ms (6/2 t), recovery 500 ms (32/10 t); script 880 ms (57/18 t); cooldown 1100 ms (71/22 t); moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash_two` (holding: heavy) | keep `smash_two` (over the head and into the ground: MODELS.md 9.1's strongest clip) |
| Effect | wind-up: the wedge on the floor (80 u x 90 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash vertical crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse; a blunt dust ring where the head meets the floor |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 15 `charge`: Bull Rush

- **State**: in a starter kit; slot active; stance: dash
- **Who**: Bodies (starter hands, Action and Classic): Brute: Body skill (greataxe)
- **Who**: First Person: Brute: Body skill (musket)
- **Who**: Presets (bots, the arena, the lent squad): blade (active), ironclad (Body skill)
- **Verbs**: at 0: charge 700 u/s for 400 ms, stops on what it meets; at 400: melee arc 60 u x 90 deg, 1 blunt, unparryable; at 400: knockdown on hit 1000 ms
- **Timing**: charge 400 ms (26/8 t); then at 400 ms (26/8 t) an arc: wind-up 0 ms (0/0 t), active 60 ms (4/2 t); knockdown at 400 ms (26/8 t); script 460 ms (30/10 t); cooldown 6000 ms (384/120 t); costs 3 ST

| | Today | Target |
|---|---|---|
| Clip | blade, heavy: procedural dash (no clip); then the cast stance for the rest of the script: `cast`; gun: procedural dash (no clip); then the cast stance for the rest of the script: `shoot` | a keyed shoulder charge on the stride's legs through the DASH (procedural today), ending in the `bash` shove at 400 ms (today a 4-tick flick of `cast`) |
| Effect | none; a second arc at 400 ms draws nothing (only a script's first step is drawn: `swing_of`) | a dust trail behind; at the end the blunt shock ring on whoever it stopped against; the knockdown on them |
| Sound on use | own: nothing (the own dash is not a cue); another's: `dash` when its stance turns to DASH; own: `swing` at the closing arc (its wind-up is 0, so this is the strike); another's: `cast` when DASH turns to CAST for the last 4 ticks (if a snapshot holds it) | the `dash` whoosh and footfalls through the run (own silent today); `blunt_swing_heavy` at the shove |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit_heavy` and `knockdown_thud` on the body it stops on |
| Telegraph | none | a line on the floor ahead from the first tick, the charge's length (700 u/s x 400 ms = 280 u), so the target can step aside; for another body only if the zone says which ability a DASH is (`acting` rides with a script's stances only: one byte a dash, A1 3.3 W3), else the own body's alone |
| Status visual | Knocked Down (knockdown) on the body hit: the DOWN stance (a procedural pose on the ground) | Knocked Down on the body it stops on (IDENTITY 5) |
| First Person | in First Person (a body skill: the body's in every style): nothing on the view model; the camera moves with the body | the camera rushes; a view impulse at the shove; in First Person the view model is the musket in hand, so the swing moves the musket: show the blow as a view nudge instead |

#### 81 `tiger_roar`: Tiger Roar

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Brute: Weapon skill (greataxe)
- **Who**: Weapons: the Weapon skill of axe, greataxe
- **Verbs**: at 200: area cylinder r 200 h 128 at the feet, stagger, weaken, one pulse
- **Timing**: cast 200 ms (13/4 t) to the release; script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 15000 ms (960/300 t); costs 3 ST; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: blade, heavy) | the keyed roar of the Bellow, the weapon raised |
| Effect | a disc of 200 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | a shock ring out to 200 u; the Weakened and Staggered marks on the caught |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `roar` pitched 0.9 |
| Sound on hit | `burst` at the area's first sample (its maker in sight) | `stagger` on each body staggered |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the blunt colours, the side in the rim's pattern |
| Status visual | Weakened (weaken) on the bodies it catches: nothing on the body (the own HUD chip with its picture only); Staggered (stagger) on the bodies it catches: darkened to half (and the STAGGER stance: the procedural reel with the `hit` clip laid over) | Weakened (10 s) and Staggered (0.4 s) on the bodies caught |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 87 `primal_rage`: Primal Rage

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Brute: Signature (greataxe)
- **Who**: Weapons: the Signature of axe, greataxe
- **Verbs**: at 0: fury on actor 12000 ms; at 0: expose on actor 12000 ms
- **Timing**: at once (no wind-up); expose at once; script one tick; cooldown 40000 ms (2560/800 t); costs 60% of ST

| | Today | Target |
|---|---|---|
| Clip | `cast` for one tick only (the script is one tick long): no motion is seen (holding: blade, heavy) | a presentation gesture: fists clenched, chest out, a short roar (keyed, 0.4 s) |
| Effect | none of its own | the Fury aura bursting on, a crimson ring rising; the Exposed crack on the caster |
| Sound on use | own: nothing (an `ApplyStatus` makes no action the cues hear); another's: `cast` only if the one-tick CAST happens to be in a snapshot | `fury_land` |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | Fury (fury) on the caster: nothing on the body (the own HUD chip with its picture only); Exposed (expose) on the caster: nothing on the body (the own HUD chip with its picture only) | Fury and Exposed on the caster (12 s) |
| First Person | not in First Person: the Signature of a weapon the style does not hold | by design, none: the Signature of a weapon the style does not hold |

### 6. Huntress (bow, Air)

#### 50 `bow`: Bow

- **State**: in a starter kit; slot primary; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Huntress: Attack (bow)
- **Who**: First Person: Huntress: Attack (bow)
- **Who**: Weapons: the blow of bow
- **Verbs**: at 150: bolt 1600 u/s r 2, 8 pierce
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 1100 ms (71/22 t); costs 2 ST; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `draw` (holding: bow) | keep `draw` |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | release: the string snaps (a short white line at the bow); flight: the pierce needle with a short trail, dropping; hit: the puncture star |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `pierce_loose_bow` at the release tick (the draw itself silent, or a soft creak through the 150 ms) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body; a thock on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the bow upright in the view; a kick at the release (exists); the needle leaving |

#### 66 `volley`: Volley

- **State**: in a starter kit; slot primary; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Huntress: technique (bow)
- **Who**: First Person: Huntress: technique (bow)
- **Who**: Weapons: the blow of bow
- **Verbs**: at 350: bolt 1600 u/s r 2, 3 pierce, x3
- **Timing**: cast 350 ms (23/7 t) to the release; script 350 ms (23/7 t) (it ends at the release: no recovery on the server); cooldown 1300 ms (84/26 t); moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `draw` (holding: bow) | keep `draw` |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | three needles fanned (the spread is the zone's); hits as the bow |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `pierce_loose_bow` pitched 0.9 with a doubled whip |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` per arrow, no more than three |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | as the bow |

#### 14 `leap`: Leap

- **State**: in a starter kit; slot active; stance: leap
- **Who**: Bodies (starter hands, Action and Classic): Huntress: Body skill (bow)
- **Who**: First Person: Huntress: Body skill (bow)
- **Who**: Presets (bots, the arena, the lent squad): musketeer (active)
- **Verbs**: at 0: leap 400 u/s forward, 320 u/s up, untouchable 100 ms
- **Timing**: leap, at once; untouchable 100 ms (7/2 t); script one tick; cooldown 1500 ms (96/30 t); costs 2 ST

| | Today | Target |
|---|---|---|
| Clip | bow: `draw` for one tick only (the script is one tick long): no motion is seen; then `air` (Jump_Loop) until it lands; gun: `shoot` for one tick only (the script is one tick long): no motion is seen; then `air` (Jump_Loop) until it lands | the library's unused `Jump_Start` (its take-off), `air`, then `Jump_Land` laid over when it lands (today a one-tick cast flick, then `air`) |
| Effect | none | a dust ring at the take-off and at the landing; the 100 ms untouchable as a shimmer |
| Sound on use | own and another's: nothing at the take-off; `land` when it comes down | a push-off (`blunt_swing` low) at the take-off; `land` as today |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (a body skill: the body's in every style): nothing on the view model; the camera moves with the body | the camera rises and falls; nothing on the view model |

#### 25 `poison_cloud`: Venom Cloud

- **State**: in a starter kit; slot active; needs Air; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Huntress: Weapon skill (bow)
- **Who**: Weapons: the Weapon skill of bow (a body of Air)
- **Who**: Presets (bots, the arena, the lent squad): shade (active)
- **Verbs**: at 200: area cylinder r 96 h 80 at the weapon offset [96, 0, -40], bleed, lasts 6000 ms (pulse 1000 ms)
- **Timing**: cast 200 ms (13/4 t) to the release; the area lasts 6000 ms (384/120 t), a pulse every 1000 ms (64/20 t); script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 12000 ms (768/240 t); costs 3 MP; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | bow: `draw`; dagger: `bolt` | keep `draw` (a venom arrow loosed at the ground ahead) |
| Effect | a disc of 96 u on the floor at the weapon offset [96, 0, -40], orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; lies for 6000 ms | a short dark-green arrow to the spot; then a low cloud filling the true cylinder (96 u) for its 6 s: air wisps tinted with grass's edge, curling, a ring of drops at each pulse |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `pierce_loose_bow`, then `air_impact` as the cloud blooms |
| Sound on hit | `burst` at the area's first sample (its maker in sight) | a wet tear on each body as its bleed lands, then nothing per pulse but the bleed's drip |
| Telegraph | none before it lands | the true circle where it will bloom (96 u ahead of the bow) from the cast's first tick, filling as the cast runs (as the melee wedge does), in the air colours, the side in the rim's pattern |
| Status visual | Bleeding (bleed) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Bleeding on the bodies in it (pulses each second) |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 92 `arrow_rain`: Arrow Rain

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Huntress: Signature (bow)
- **Who**: First Person: Huntress: Signature (bow)
- **Who**: Weapons: the Signature of bow
- **Verbs**: at 300: area cylinder r 160 h 128 at the aim point (within 700 u), 3 pierce, slow, lasts 4000 ms (pulse 1000 ms)
- **Timing**: cast 300 ms (20/6 t) to the release; the area lasts 4000 ms (256/80 t), a pulse every 1000 ms (64/20 t); script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 35000 ms (2240/700 t); costs 60% of ST; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `draw` (holding: bow) | a keyed high draw: `draw` with the bow aimed up at 45 degrees |
| Effect | a disc of 160 u on the floor at the aim point (within 700 u), orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; lies for 4000 ms | a volley of needles falls into the true cylinder (160 u) at each pulse for 4 s, each striking with a small puncture star |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `pierce_loose_bow` doubled at the release |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | a patter of `pierce_hit` (pitch varied) at each pulse |
| Telegraph | none before it lands | the true circle at the aim point from the cast's first tick, filling as the cast runs (as the melee wedge does), in the pierce colours, the side in the rim's pattern |
| Status visual | Slowed (slow) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Slowed on the bodies caught |
| First Person | in First Person (the Signature of a weapon the style holds (a Signature is not filtered by the style: `essence_of` in worn.rs)): nothing on the view model; the disc on the floor as in third person | the bow raised; the falling needles in the view |

### 7. Veteran (crossbow)

#### 4 `crossbow`: Crossbow

- **State**: in a starter kit; slot primary; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Veteran: Attack (crossbow)
- **Who**: First Person: Veteran: Attack (crossbow)
- **Who**: Weapons: the blow of crossbow
- **Who**: Creatures: Sentinel (Second move; posted in no map)
- **Verbs**: at 125: bolt 1800 u/s r 2, 8 pierce
- **Timing**: cast 125 ms (8/3 t) to the release; script 125 ms (8/3 t) (it ends at the release: no recovery on the server); cooldown 1800 ms (116/36 t); costs 3 ST; moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | blade: `bolt`; gun: `shoot` | keep `shoot`; let its tail (the kick) play after the release for its recovery, cut by any new stance (today the script ends at the bolt and the kick is never seen) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | release: a flash and a puff at the prod; flight: the pierce needle streak with a short trail, for everybody (today only the own bolt has a colour); hit: the pierce puncture star |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `pierce_loose_crossbow` at the release tick; a faint zip in flight |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body, a thock on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the crossbow raised, a kick and a flash at the release (the kick exists); the needle streak away from the view |

#### 44 `bellow`: Bellow

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Veteran: Body skill (crossbow)
- **Who**: First Person: Veteran: Body skill (crossbow)
- **Who**: Presets (bots, the arena, the lent squad): ironclad (active)
- **Verbs**: at 200: area cylinder r 256 h 128 at the feet, taunt, one pulse; at 200: fortify on actor 8000 ms
- **Timing**: cast 200 ms (13/4 t) to the release; fortify at 200 ms (13/4 t); script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 15000 ms (960/300 t); costs 3 ST; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | gun: `shoot`; heavy: `bolt` | a keyed roar: the chest out, the head back, the arms spread (today the crossbow's `shoot` for the Veteran, the left palm's `bolt` for the Ironclad) |
| Effect | a disc of 256 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | a shock ring of air rolling out to 256 u; the Taunted marks on the enemies caught; the Fortify mark on the roarer |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `roar` at the release (200 ms) |
| Sound on hit | `burst` at the area's first sample (its maker in sight) | `taunt_land` on each body taunted |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the blunt colours, the side in the rim's pattern |
| Status visual | Taunted (taunt) on the bodies it catches: flushed red; Hardened (fortify) on the caster: nothing on the body (the own HUD chip with its picture only) | Taunted on the enemies caught (4 s); Hardened on the roarer (8 s) |
| First Person | in First Person (a body skill: the body's in every style): nothing on the view model; the disc on the floor as in third person | a view impulse and the roar; the ring on the floor |

#### 83 `deadeye`: Deadeye

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Veteran: Weapon skill (crossbow)
- **Who**: First Person: Veteran: Weapon skill (crossbow)
- **Who**: Weapons: the Weapon skill of crossbow
- **Verbs**: at 300: bolt 2400 u/s r 2, 14 pierce, on hit expose
- **Timing**: cast 300 ms (20/6 t) to the release; script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 15000 ms (960/300 t); costs 3 ST; moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `shoot` (holding: gun) | keep `shoot`, its raise stretched over the 300 ms and its kick after |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | through the cast: a thin aiming line from the crossbow, steadying; flight: a heavy needle streak; hit: a large puncture star and the Exposed crack |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `pierce_loose_crossbow` pitched 0.8 at the release |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` heavy and `air_tick` for the Expose |
| Telegraph | none: the cast clip is the only sign before the release | the aiming line is the telegraph (the bolt still flies where aimed: no homing) |
| Status visual | Exposed (expose) on the body hit: nothing on the body (the own HUD chip with its picture only) | Exposed on the hit body (8 s) |
| First Person | in First Person (the Weapon skill of a weapon the style holds, and it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the crossbow raised, a kick and a flash |

#### 93 `venom_bolt`: Venom Bolt

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Veteran: Signature (crossbow)
- **Who**: First Person: Veteran: Signature (crossbow)
- **Who**: Weapons: the Signature of crossbow
- **Verbs**: at 200: bolt 1800 u/s r 3, 4 pierce, on hit bleed, on hit slow
- **Timing**: cast 200 ms (13/4 t) to the release; script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 30000 ms (1920/600 t); costs 60% of ST; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `shoot` (holding: gun) | keep `shoot` |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | flight: a needle with a dark green trail; hit: the puncture star and drops |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `pierce_loose_crossbow` |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` and a wet tear |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Bleeding (bleed) on the body hit: nothing on the body (the own HUD chip with its picture only); Slowed (slow) on the body hit: nothing on the body (the own HUD chip with its picture only) | Bleeding and Slowed on the hit body (15 s) |
| First Person | in First Person (the Signature of a weapon the style holds (a Signature is not filtered by the style: `essence_of` in worn.rs)): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the crossbow, a kick and a flash |

### 8. Whelp (spear)

#### 49 `spear`: Spear

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Whelp: Attack (spear)
- **Who**: Weapons: the blow of spear
- **Verbs**: at 0: melee arc 100 u x 24 deg, 6 pierce
- **Timing**: wind-up 220 ms (15/5 t), active 60 ms (4/2 t), recovery 380 ms (25/8 t); script 660 ms (43/14 t); cooldown 900 ms (58/18 t); moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `thrust` (holding: spear) | keep `thrust` |
| Effect | wind-up: the wedge on the floor (100 u x 24 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the pierce thrust line sweeping the arc in its active ticks; hit: the pierce hit shape at `Hit.at`, both bodies held for the authored hit-stop; a long narrow line, 24 degrees, as the wedge |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `pierce_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the pierce colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 13 `dash`: Dash

- **State**: in a starter kit; slot active; stance: dash
- **Who**: Bodies (starter hands, Action and Classic): Whelp: Body skill (spear)
- **Who**: First Person: Whelp: Body skill (musket)
- **Who**: Presets (bots, the arena, the lent squad): musketeer (active)
- **Who**: Creatures: Cutthroat (active; posted in the dungeon), Sentinel (active; posted in no map)
- **Verbs**: at 0: dash 900 u/s for 150 ms, untouchable 150 ms; cuts a recovery
- **Timing**: dash 150 ms (10/3 t); untouchable 150 ms (10/3 t); script 150 ms (10/3 t); cooldown 1000 ms (64/20 t); costs 2 ST

| | Today | Target |
|---|---|---|
| Clip | procedural dash (no clip) (holding: blade, dagger, gun, spear) | a keyed lunge: the body pitched forward, arms back, over the 150 ms (procedural today) |
| Effect | none | afterimages: two or three faint copies of the body's outline left behind as streaks (air core); the 150 ms untouchable as a faint shimmer |
| Sound on use | own: nothing (the own dash is not a cue); another's: `dash` when its stance turns to DASH | the `dash` whoosh for the own dash too (silent today) and for another's |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | none (it applies no status) | by design, none: it applies no status; its untouchable time is shown by the shimmer |
| First Person | in First Person (a body skill: the body's in every style): nothing on the view model; the camera moves with the body | the camera pushes; a short streak at the screen's edges |

#### 29 `war_standard`: War Standard

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Whelp: Weapon skill (spear)
- **Who**: Weapons: the Weapon skill of spear
- **Verbs**: at 200: area cylinder r 256 h 96 at the feet, fortify, one pulse
- **Timing**: cast 200 ms (13/4 t) to the release; script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 25000 ms (1600/500 t); costs 3 ST; moves at 0.8x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: spear) | a keyed plant: the spear's butt driven into the ground (today the left palm's `bolt`) |
| Effect | a disc of 256 u on the floor at the feet, green (0.25, 0.9, 0.45): helpful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | a standard (a pole and a cloth: a few quads in the planter's side colour) stands where it is planted for the Fortify's 12 s; a stone ring spreads to 256 u |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | a thud (`blunt_hit_heavy` pitched 0.8) and `boon_land` for those it fortifies |
| Sound on hit | nothing for the area (a helpful area is silent) | none (no damage) |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the heal colours, the side in the rim's pattern (helpful: heal colours, the side's rim) |
| Status visual | Hardened (fortify) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Hardened on the bodies in it (enemies too: it is an area) |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 90 `tail_wind`: Tail Wind

- **State**: in a starter kit; slot active; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Whelp: Signature (spear)
- **Who**: Weapons: the Signature of spear
- **Verbs**: at 200: area cylinder r 200 h 128 at the feet, haste, one pulse
- **Timing**: cast 200 ms (13/4 t) to the release; script 200 ms (13/4 t) (it ends at the release: no recovery on the server); cooldown 35000 ms (2240/700 t); costs 60% of ST

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: spear) | a keyed rally: the spear swept overhead and pointed forward (today `bolt`) |
| Effect | a disc of 200 u on the floor at the feet, green (0.25, 0.9, 0.45): helpful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | a ring of air streams out to 200 u; the Quickened streaks on every ally in it |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `air_release` and `boon_land` |
| Sound on hit | nothing for the area (a helpful area is silent) | none (no damage) |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the heal colours, the side in the rim's pattern |
| Status visual | Quickened (haste) on the allies it catches: brightened by 1.35 | Quickened on the allies in it (12 s) |
| First Person | not in First Person: the Signature of a weapon the style does not hold | by design, none: the Signature of a weapon the style does not hold |

### 9. The staff's other elements (staff and wand)

#### 6 `ice_shard`: Ice Shard

- **State**: in a starter kit; slot primary; needs Water; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: technique (staff)
- **Who**: First Person: Sorceress: technique (staff)
- **Who**: Weapons: the blow of staff (a body of Water)
- **Who**: Presets (bots, the arena, the lent squad): frostweaver (Attack)
- **Verbs**: at 150: bolt 1500 u/s r 4, 5 water, on hit chill
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 1000 ms (64/20 t); moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row for the staff: `bolt` mirrored with the staff pointed at the target (as `zap` is made for the wand); today the left palm casts and the staff hangs at the side |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.30, 0.55, 1.0), radius 4; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the left hand and the staff's head glow in the water core (two glints growing with the cast); release: a flash at the head; flight: a long ice shard with a short frost mist, for everybody (today another's bolt is amber); impact: the shard shatters into six splinters |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `water_charge` from the cast's first tick; `water_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `water_impact` where it ends, on a body, or quieter on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Chilled (chill) on the body hit: nothing on the body; at three stacks Freeze applies Root, which darkens the body to half for 1 s | Chilled on the hit body: the frost crust, a ring a stack; Freeze at three |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the weapon's head glows in the water core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 78 `chill_wave`: Frost Breath

- **State**: by weapon (in no starter kit); slot secondary; needs Water; stance: cast
- **Who**: Weapons: the second move of staff (a body of Water)
- **Who**: Presets (bots, the arena, the lent squad): frostweaver (Second move)
- **Verbs**: at 150: area cone 200 u x 70 deg at the feet, 3 water, one pulse
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 4000 ms (256/80 t); costs 2 MP; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row: the staff thrust out level in both hands (keyed), the blast from its head; today the left palm's `bolt` |
| Effect | a disc of 200 u (a cone of 70 deg is drawn as a full disc of its length) on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the staff's head glows in the water core (two glints growing with the cast); strike: a fan of frost shards and a hiss of mist filling the true cone (today a full disc of the cone's length round the feet) |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `water_charge` from the cast's first tick; `water_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `water_impact` once at the cone's far edge; per body hit the element's hit |
| Telegraph | none before it lands; then a full disc of the cone's length, not its shape | the true cone on the floor ahead from the cast's first tick, filling as the cast runs (as the melee wedge does), in the water colours, the side in the rim's pattern |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 20 `frost_nova`: Frost Nova

(2026-12-31: 6 water (was 3), for foes alone, a recovery of 400 ms; the look is LOOK.md 13.14's. The table below is of before.)

- **State**: by weapon (in no starter kit); slot active; needs Water; stance: cast
- **Who**: Weapons: the Weapon skill of staff, wand (a body of Water)
- **Who**: Presets (bots, the arena, the lent squad): frostweaver (active)
- **Verbs**: at 300: area sphere r 160 at the feet, 3 water, chill, one pulse
- **Timing**: cast 300 ms (20/6 t) to the release; script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 8000 ms (512/160 t); costs 3 MP; moves at 0.3x while it runs

| | Today | Target |
|---|---|---|
| Clip | staff: `bolt`; wand: `zap` | an own row: the staff's foot struck on the ground, both hands on the shaft (keyed); today the left palm's `bolt` |
| Effect | a disc of 160 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the staff's head glows in the water core (two glints growing with the cast); strike: a flat ring of frost shards racing out to 160 u and a six-fold crown; the caught bodies' frost crusts |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `water_charge` from the cast's first tick; `water_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `water_impact` at the strike; `freeze_shatter` later for each Freeze it caused |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the water colours, the side in the rim's pattern |
| Status visual | Chilled (chill) on the bodies it catches: nothing on the body; at three stacks Freeze applies Root, which darkens the body to half for 1 s | Chilled twice on the bodies caught (two rings of frost; a Freeze if it reaches three) |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 73 `water_blow`: Rime Flick

- **State**: by element choice (the empty hands of a magic body of that element); slot primary; needs Water; stance: cast
- **Who**: nobody
- **Verbs**: at 100: bolt 1800 u/s r 3, 2 water
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 600 ms (39/12 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: empty) | keep `bolt` (an empty hand's palm thrust fits) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.30, 0.55, 1.0), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the right palm glows in the water core (two glints growing with the cast); flight: a frost sliver, small; impact: a few splinters, small |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `water_charge` from the cast's first tick (pitch 1.35, quieter); `water_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `water_impact` where it ends, on a body, or quieter on the world; pitch 1.35, quieter |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset; no prop, so no view model at all | no arms: a small water glow at the lower right of the view through the cast, a flash there at the release |

#### 7 `stone_throw`: Stone Throw

- **State**: in a starter kit; slot primary; needs Ground; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: technique (staff)
- **Who**: First Person: Sorceress: technique (staff)
- **Who**: Weapons: the blow of staff (a body of Ground)
- **Who**: Creatures: The Warden (Second move; posted in the dungeon)
- **Verbs**: at 250: bolt 1100 u/s r 6, 8 ground
- **Timing**: cast 250 ms (16/5 t) to the release; script 250 ms (16/5 t) (it ends at the release: no recovery on the server); cooldown 1800 ms (116/36 t); moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: heavy, staff) | an own row for the staff: `bolt` mirrored with the staff pointed at the target (as `zap` is made for the wand); today the left palm casts and the staff hangs at the side |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.62, 0.50, 0.34), radius 6; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the left hand and the staff's head glow in the ground core (two glints growing with the cast); release: a flash at the head; flight: a tumbling chunky stone (a few dark-edged quads) with a dust trail, dropping, for everybody (today another's bolt is amber); impact: it breaks into debris with a dust ring |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `ground_charge` from the cast's first tick (pitch 0.85); `ground_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `ground_impact` where it ends, on a body, or quieter on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the weapon's head glows in the ground core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 18 `stomp`: Stomp

- **State**: by weapon (in no starter kit); slot secondary; needs Ground; stance: cast
- **Who**: Weapons: the second move of staff (a body of Ground)
- **Who**: Creatures: The Warden (active; posted in the dungeon)
- **Verbs**: at 250: area cylinder r 128 h 96 at the feet, 4 ground, slow, one pulse
- **Timing**: cast 250 ms (16/5 t) to the release; script 250 ms (16/5 t) (it ends at the release: no recovery on the server); cooldown 6000 ms (384/120 t); costs 2 MP; moves at 0.3x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: heavy, staff) | a keyed stamp: a foot raised and stamped (the staff's foot struck with it for a staff); today the left palm's `bolt` |
| Effect | a disc of 128 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the feet (dust lifting) glow in the ground core (two glints growing with the cast); strike: a ring of slabs out to the true circle (128 u) and radial cracks; the debris falls back |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `ground_charge` from the cast's first tick; `ground_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `ground_impact` at the strike; `ground_tick` on each body slowed |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the ground colours, the side in the rim's pattern |
| Status visual | Slowed (slow) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Slowed on the bodies caught |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 19 `fortify`: Harden

- **State**: by weapon (in no starter kit); slot active; needs Ground; stance: cast
- **Who**: Weapons: the Weapon skill of staff, wand (a body of Ground)
- **Who**: Presets (bots, the arena, the lent squad): ironclad (active)
- **Verbs**: at 0: fortify on actor 12000 ms
- **Timing**: at once (no wind-up); script one tick; cooldown 20000 ms (1280/400 t); costs 3 MP; moves at 0.8x while it runs

| | Today | Target |
|---|---|---|
| Clip | heavy, staff: `cast` for one tick only (the script is one tick long): no motion is seen; wand: `zap` for one tick only (the script is one tick long): no motion is seen | a presentation gesture: the arms crossed before the chest, braced (keyed, about 0.4 s after the tick, cut by any stance); today a one-tick `cast` flick |
| Effect | none of its own | a ring of small slabs rising round the body and settling at the waist (the Fortify mark) |
| Sound on use | own: nothing (an `ApplyStatus` makes no action the cues hear); another's: `cast` only if the one-tick CAST happens to be in a snapshot | `boon_land` with `ground_release` under it |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | Hardened (fortify) on the caster: nothing on the body (the own HUD chip with its picture only) | Hardened on the caster: the stone mark |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 76 `ground_blow`: Stone Flick

- **State**: by element choice (the empty hands of a magic body of that element); slot primary; needs Ground; stance: cast
- **Who**: nobody
- **Verbs**: at 100: bolt 1800 u/s r 3, 2 ground
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 600 ms (39/12 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: empty) | keep `bolt` (an empty hand's palm thrust fits) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.62, 0.50, 0.34), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the right palm glows in the ground core (two glints growing with the cast); flight: a grit pellet, small; impact: a small dust ring, small |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `ground_charge` from the cast's first tick (pitch 1.35, quieter); `ground_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `ground_impact` where it ends, on a body, or quieter on the world; pitch 1.35, quieter |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset; no prop, so no view model at all | no arms: a small ground glow at the lower right of the view through the cast, a flash there at the release |

#### 8 `shadow_dart`: Shadow Dart

- **State**: in a starter kit; slot primary; needs Air; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: technique (staff)
- **Who**: First Person: Sorceress: technique (staff)
- **Who**: Weapons: the blow of staff (a body of Air)
- **Verbs**: at 100: bolt 2000 u/s r 2, 4 air
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 800 ms (52/16 t); moves at 0.8x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row for the staff: `bolt` mirrored with the staff pointed at the target (as `zap` is made for the wand); today the left palm casts and the staff hangs at the side |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.85, 0.95, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the left hand and the staff's head glow in the air core (two glints growing with the cast); release: a flash at the head; flight: a thin dark-violet dart with a streaming wisp trail, for everybody (today another's bolt is amber); impact: a small swirl that unravels |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `air_charge` from the cast's first tick (pitch 1.2); `air_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `air_impact` where it ends, on a body, or quieter on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the weapon's head glows in the air core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 61 `gust`: Gust

- **State**: by weapon (in no starter kit); slot secondary; needs Air; stance: cast
- **Who**: Weapons: the second move of staff (a body of Air)
- **Verbs**: at 150: area cone 200 u x 70 deg at the feet, 3 air, one pulse
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 3000 ms (192/60 t); costs 1 MP; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row: the staff thrust out level in both hands (keyed), the blast from its head; today the left palm's `bolt` |
| Effect | a disc of 200 u (a cone of 70 deg is drawn as a full disc of its length) on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the staff's head glows in the air core (two glints growing with the cast); strike: streams of wind lines and curling ribbons filling the true cone (today a full disc of the cone's length round the feet) |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `air_charge` from the cast's first tick; `air_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `air_impact` once at the cone's far edge; per body hit the element's hit |
| Telegraph | none before it lands; then a full disc of the cone's length, not its shape | the true cone on the floor ahead from the cast's first tick, filling as the cast runs (as the melee wedge does), in the air colours, the side in the rim's pattern |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 16 `blink`: Blink

- **State**: by weapon (in no starter kit); slot active; needs Air; stance: blink
- **Who**: Weapons: the Weapon skill of staff, wand (a body of Air)
- **Who**: Presets (bots, the arena, the lent squad): frostweaver (active), shade (active)
- **Verbs**: at 0: blink 256 u along the facing
- **Timing**: blink, at once; script one tick; cooldown 6000 ms (384/120 t); costs 3 MP

| | Today | Target |
|---|---|---|
| Clip | dagger, staff: `cast` for one tick only (the script is one tick long): no motion is seen; wand: `zap` for one tick only (the script is one tick long): no motion is seen | a presentation gesture: a crouch and vanish at the old place, a straightening at the new (the move is instant) |
| Effect | none | a swirl of air ribbons and shadow wisps at the old place, another at the new, a faint streak between them |
| Sound on use | own: nothing; another's: `cast` only if the one-tick CAST is in a snapshot | `blink` (an inhale out, a puff in) |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 77 `air_blow`: Gale Flick

- **State**: by element choice (the empty hands of a magic body of that element); slot primary; needs Air; stance: cast
- **Who**: nobody
- **Verbs**: at 100: bolt 1800 u/s r 3, 2 air
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 600 ms (39/12 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: empty) | keep `bolt` (an empty hand's palm thrust fits) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.85, 0.95, 1.0), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the right palm glows in the air core (two glints growing with the cast); flight: a wisp, small; impact: a small swirl, small |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `air_charge` from the cast's first tick (pitch 1.35, quieter); `air_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `air_impact` where it ends, on a body, or quieter on the world; pitch 1.35, quieter |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset; no prop, so no view model at all | no arms: a small air glow at the lower right of the view through the cast, a flash there at the release |

#### 9 `spark`: Spark

- **State**: in a starter kit; slot primary; needs Electric; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: technique (staff)
- **Who**: First Person: Sorceress: technique (staff)
- **Who**: Weapons: the blow of staff (a body of Electric)
- **Verbs**: at 150: bolt 2400 u/s r 3, 5 electric, on hit shock
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 1200 ms (77/24 t); moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row for the staff: `bolt` mirrored with the staff pointed at the target (as `zap` is made for the wand); today the left palm casts and the staff hangs at the side |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (1.0, 0.90, 0.20), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the left hand and the staff's head glow in the electric core (two glints growing with the cast); release: a flash at the head; flight: a short zigzag that flickers along its way, for everybody (today another's bolt is amber); impact: a jagged star and two forks |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `electric_charge` from the cast's first tick (pitch 1.1); `electric_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `electric_impact` where it ends, on a body, or quieter on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Shocked (shock) on the body hit: nothing (it lasts one tick) | Shocked on the hit body (0.3 s of crawling lightning) |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the weapon's head glows in the electric core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 79 `static`: Static Shock

- **State**: by weapon (in no starter kit); slot secondary; needs Electric; stance: cast
- **Who**: Weapons: the second move of staff (a body of Electric)
- **Verbs**: at 150: area cone 200 u x 70 deg at the feet, 3 electric, one pulse
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 4000 ms (256/80 t); costs 2 MP; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row: the staff thrust out level in both hands (keyed), the blast from its head; today the left palm's `bolt` |
| Effect | a disc of 200 u (a cone of 70 deg is drawn as a full disc of its length) on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the staff's head glows in the electric core (two glints growing with the cast); strike: five or six zigzags forking across the cone filling the true cone (today a full disc of the cone's length round the feet) |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `electric_charge` from the cast's first tick; `electric_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `electric_impact` once at the cone's far edge; per body hit the element's hit |
| Telegraph | none before it lands; then a full disc of the cone's length, not its shape | the true cone on the floor ahead from the cast's first tick, filling as the cast runs (as the melee wedge does), in the electric colours, the side in the rim's pattern |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 22 `thunderclap`: Thunderclap

(2026-12-31: 7 at the middle (was 4), for foes alone, a recovery of 350 ms; the look is LOOK.md 13.14's. The table below is of before.)

- **State**: by weapon (in no starter kit); slot active; needs Electric; stance: cast
- **Who**: Weapons: the Weapon skill of staff, wand (a body of Electric)
- **Verbs**: at 250: area sphere r 140 at the feet, 4 electric, shock, one pulse
- **Timing**: cast 250 ms (16/5 t) to the release; script 250 ms (16/5 t) (it ends at the release: no recovery on the server); cooldown 8000 ms (512/160 t); costs 4 MP; moves at 0.3x while it runs

| | Today | Target |
|---|---|---|
| Clip | staff: `bolt`; wand: `zap` | an own row: the staff's foot struck on the ground with a clap (keyed) |
| Effect | a disc of 140 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the staff's head glows in the electric core (two glints growing with the cast); strike: a ring of zigzags out to 140 u, flickering, and a flash |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `electric_charge` from the cast's first tick; `electric_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `electric_impact` and a thunder roll at the strike |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the electric colours, the side in the rim's pattern |
| Status visual | Shocked (shock) on the bodies it catches: nothing (it lasts one tick) | Shocked on the bodies caught |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 75 `electric_blow`: Storm Flick

- **State**: by element choice (the empty hands of a magic body of that element); slot primary; needs Electric; stance: cast
- **Who**: nobody
- **Verbs**: at 100: bolt 1800 u/s r 3, 2 electric
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 600 ms (39/12 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: empty) | keep `bolt` (an empty hand's palm thrust fits) |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (1.0, 0.90, 0.20), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the right palm glows in the electric core (two glints growing with the cast); flight: a spark, small; impact: a tiny star, small |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `electric_charge` from the cast's first tick (pitch 1.35, quieter); `electric_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `electric_impact` where it ends, on a body, or quieter on the world; pitch 1.35, quieter |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset; no prop, so no view model at all | no arms: a small electric glow at the lower right of the view through the cast, a flash there at the release |

#### 58 `thorn`: Thorn

- **State**: in a starter kit; slot primary; needs Grass; stance: cast
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: technique (staff)
- **Who**: First Person: Sorceress: technique (staff)
- **Who**: Weapons: the blow of staff (a body of Grass)
- **Verbs**: at 150: bolt 1500 u/s r 4, 4 grass, on hit bleed
- **Timing**: cast 150 ms (10/3 t) to the release; script 150 ms (10/3 t) (it ends at the release: no recovery on the server); cooldown 1000 ms (64/20 t); moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row for the staff: `bolt` mirrored with the staff pointed at the target (as `zap` is made for the wand); today the left palm casts and the staff hangs at the side |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.35, 0.80, 0.30), radius 4; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the left hand and the staff's head glow in the grass core (two glints growing with the cast); release: a flash at the head; flight: a thorn: a dark-edged spike with a short leafy trail, for everybody (today another's bolt is amber); impact: thorns burst out of the hit point |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `grass_charge` from the cast's first tick; `grass_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `grass_impact` where it ends, on a body, or quieter on the world |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Bleeding (bleed) on the body hit: nothing on the body (the own HUD chip with its picture only) | Bleeding on the hit body (the drops) |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | the weapon's head glows in the grass core through the cast; a flash and today's kick at the release; the missile as others see it |

#### 60 `briar_burst`: Thorn Ring

- **State**: by weapon (in no starter kit); slot secondary; needs Grass; stance: cast
- **Who**: Weapons: the second move of staff (a body of Grass)
- **Verbs**: at 250: area cylinder r 128 h 96 at the feet, 4 grass, root, one pulse
- **Timing**: cast 250 ms (16/5 t) to the release; script 250 ms (16/5 t) (it ends at the release: no recovery on the server); cooldown 6000 ms (384/120 t); costs 2 MP; moves at 0.3x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | an own row: the staff's foot struck on the ground (keyed); today the left palm's `bolt` |
| Effect | a disc of 128 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the staff's head glows in the grass core (two glints growing with the cast); strike: thorns burst out of the ground round the true circle (128 u), branching |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `grass_charge` from the cast's first tick; `grass_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `grass_impact` at the strike |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the grass colours, the side in the rim's pattern |
| Status visual | Rooted (root) on the bodies it catches: darkened to half | Rooted on the bodies caught (the thorn binding) |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 2 `staff`: Staff

- **State**: in a starter kit; slot primary; stance: blow
- **Who**: Bodies (starter hands, Action and Classic): Sorceress: technique (staff)
- **Who**: Weapons: the blow of staff
- **Who**: Presets (bots, the arena, the lent squad): mender (Attack)
- **Who**: Creatures: Training dummy (Attack; stands still in the town, never acts)
- **Verbs**: at 0: melee arc 64 u x 70 deg, 4 blunt, up to 2 targets
- **Timing**: wind-up 150 ms (10/3 t), active 60 ms (4/2 t), recovery 300 ms (20/6 t); script 510 ms (33/11 t); cooldown 600 ms (39/12 t); moves at 0.7x while it runs
- **Note**: the lent Mender preset swings this blow holding a wand: no blow row for a wand, so a procedural blow today; give the wand hold a blow row (`punch`) or the Mender the staff

| | Today | Target |
|---|---|---|
| Clip | staff: `slash`; wand: procedural blow (no row for this hold) | keep `slash` (the staff swung as a stick from a low coil) |
| Effect | wind-up: the wedge on the floor (64 u x 70 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.15 (a light stick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 62 `staff_sweep`: Sweep

- **State**: by weapon (in no starter kit); slot secondary; stance: blow
- **Who**: Weapons: the second move of staff
- **Verbs**: at 0: melee arc 72 u x 140 deg, 3 blunt, up to 3 targets
- **Timing**: wind-up 150 ms (10/3 t), active 60 ms (4/2 t), recovery 300 ms (20/6 t); script 510 ms (33/11 t); cooldown 2000 ms (128/40 t); costs 1 ST; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: staff) | keep `slash` (the staff's hold) |
| Effect | wind-up: the wedge on the floor (72 u x 140 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt wide arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 71 `force_blow`: Force Bolt

- **State**: by element choice (the empty hands of a magic body of that element); slot primary; stance: cast
- **Who**: nobody
- **Verbs**: at 100: bolt 1800 u/s r 3, 2 blunt
- **Timing**: cast 100 ms (7/2 t) to the release; script 100 ms (7/2 t) (it ends at the release: no recovery on the server); cooldown 600 ms (39/12 t); moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: empty) | keep `bolt` |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 3; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the right palm glows in the blunt core (two glints growing with the cast); flight: a small blunt-white orb; impact: a small shock ring |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `blunt_swing` pitched 1.5 at the release |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` pitched 1.4, quiet |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | in First Person (held: it shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset; no prop, so no view model at all | no arms: a small white glow at the lower right of the view through the cast |

### 10. The creatures and the lent squad (what the journey shows)

#### 30 `maul`: Maul

- **State**: creature only; slot primary; stance: blow
- **Who**: Weapons: the blow of maul
- **Who**: Creatures: The Warden (Attack; posted in the dungeon)
- **Verbs**: at 0: melee arc 125 u x 120 deg, 6 blunt, up to 4 targets
- **Timing**: wind-up 550 ms (36/11 t), active 80 ms (6/2 t), recovery 600 ms (39/12 t); script 1230 ms (79/25 t); cooldown 2000 ms (128/40 t); moves at 0.4x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash_two` (own row) (holding: heavy) | keep `smash_two` (own row) |
| Effect | wind-up: the wedge on the floor (125 u x 120 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt wide arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse; a wide shock ring and dust where the maul lands; the floor's debris jumps |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick), pitched 0.8 (a boss) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy (drawn at his 1.3 scale: the reach already is) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a creature's ability: no player holds it | by design, none: a creature's ability: no player holds it |

#### 31 `quake`: Quake

(2027-01-01: its numbers as they were; the disc on the floor is gone, the edge rises in dust and stones through the delay and the ground bursts as it ends, LOOK.md 13.14; Tremor the same. What is below is of before.)

- **State**: creature only; slot active; needs Ground; stance: cast
- **Who**: Creatures: The Warden (active; posted in the dungeon)
- **Verbs**: at 300: area cylinder r 150 h 96 at the aim point (within 700 u), 7 ground, one pulse, strikes 1300 ms after it is placed
- **Timing**: cast 300 ms (20/6 t) to the release; the area strikes 1300 ms (84/26 t) after its placing; script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 9000 ms (576/180 t); moves at 0.2x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: heavy) | an own row: the maul raised and slammed down (`smash_two` in the cast stance) at 300 ms; today the left palm's `bolt` |
| Effect | a disc of 150 u on the floor at the aim point (within 700 u), orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen from its placing through the 1300 ms delay, then the pulse | the placing: cracks spread out of the marked circle (150 u) and grow through the 1.3 s; dust rises at its edge; the strike: slabs heave up through the circle, debris, a heavy camera impulse |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `blunt_swing_heavy` at the slam; `ground_charge` growing through the delay; `ground_impact` pitched 0.8 at the strike |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `knockdown_thud`-weight `blunt_hit_heavy` on each body caught |
| Telegraph | the disc lies on the floor from its placing for 1300 ms before it strikes (the burst plays at the placing, not at the strike) | the true circle at the aim from the placing through the 1.3 s (it exists as a disc today, but its burst plays at the placing: move the burst to the strike) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a creature's ability: no player holds it | by design, none: a creature's ability: no player holds it |

#### 96 `venom_thorn`: Venom Thorn

- **State**: creature only; slot primary; needs Grass; stance: cast
- **Who**: Weapons: the blow of thorn_staff (a body of Grass)
- **Who**: Creatures: Venomer (Attack; posted in the dungeon)
- **Verbs**: at 300: bolt 1300 u/s r 4, 2 grass, on hit bleed
- **Timing**: cast 300 ms (20/6 t) to the release; script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 1600 ms (103/32 t); moves at 0.7x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: staff) | the staff's pointing row (as the staff's bolts); today the left palm's `bolt` |
| Effect | own: a tracer from the hand, a streak and a glinting head, in its element's ring colour (0.35, 0.80, 0.30), radius 4; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box | from the cast's first tick the thorn staff's head glows in the grass core (two glints growing with the cast); flight: a thorn with a dark green trail; hit: thorns and drops |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `grass_charge` from the cast's first tick (pitch 0.9); `grass_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later) |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `grass_impact` where it ends, on a body, or quieter on the world; a wet tear for the bleed |
| Telegraph | none: the cast clip is the only sign before the release | by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body |
| Status visual | Bleeding (bleed) on the body hit: nothing on the body (the own HUD chip with its picture only) | Bleeding, up to three deep (one more column of drops a stack) |
| First Person | not in First Person: a creature's ability: no player holds it | by design, none: a creature's ability: no player holds it |

#### 95 `drill`: Drill Swing

- **State**: creature only; slot primary; stance: blow
- **Who**: Weapons: the blow of practice_sword
- **Who**: Creatures: Sparring master (Attack; posted in the town)
- **Verbs**: at 0: melee arc 76 u x 90 deg, 1 blunt
- **Timing**: wind-up 700 ms (45/14 t), active 80 ms (6/2 t), recovery 500 ms (32/10 t); script 1280 ms (82/26 t); cooldown 2500 ms (160/50 t); moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash` (own row) (holding: blade) | keep `smash` (own row): its 0.7 s rise reads slow and heavy |
| Effect | wind-up: the wedge on the floor (76 u x 90 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick), and a creak of the practice sword through the long wind-up (the lesson is to read it) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double); the parry window shown on the newcomer's side would teach the parry (a design choice for the Yard) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a creature's ability: no player holds it | by design, none: a creature's ability: no player holds it |

#### 52 `mace`: Mace

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of mace
- **Who**: Creatures: Shield-bearer (Attack; posted in the dungeon)
- **Verbs**: at 0: melee arc 65 u x 75 deg, 6 blunt
- **Timing**: wind-up 180 ms (12/4 t), active 60 ms (4/2 t), recovery 340 ms (22/7 t); script 580 ms (38/12 t); cooldown 750 ms (48/15 t); moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: blade) | an own row: `smash` one-handed (an overhead blow that staggers) |
| Effect | wind-up: the wedge on the floor (65 u x 75 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop; a shock ring at the head |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 43 `greatsword`: Greatsword

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of greatsword
- **Who**: Presets (bots, the arena, the lent squad): ironclad (Attack)
- **Verbs**: at 0: melee arc 96 u x 120 deg, 10 slash, up to 4 targets
- **Timing**: wind-up 320 ms (21/7 t), active 90 ms (6/2 t), recovery 520 ms (34/11 t); script 930 ms (60/19 t); cooldown 1100 ms (71/22 t); moves at 0.45x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash_two` (holding: heavy) | a two-handed horizontal sweep (keyed: `slash` with the left hand on the haft, as `smash_two` is made) in place of the overhead `smash_two` every two-hander shares |
| Effect | wind-up: the wedge on the floor (96 u x 120 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash wide crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

### 11. The other weapons (worn by choice, in no starter kit)

#### 1 `hammer`: Hammer

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of hammer
- **Who**: Presets (bots, the arena, the lent squad): shaman (Attack)
- **Who**: Creatures: Blacksmith (Attack; stands in the town, never fights)
- **Verbs**: at 0: melee arc 76 u x 80 deg, 9 blunt, up to 3 targets
- **Timing**: wind-up 300 ms (20/6 t), active 80 ms (6/2 t), recovery 500 ms (32/10 t); script 880 ms (57/18 t); cooldown 1000 ms (64/20 t); moves at 0.5x while it runs
- **Note**: ignores Hardened (bypass magic shield): its hit ring cracks a Fortify mark

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: blade) | an own row: `smash` (an overhead crush) in place of the blade's `slash`, which sweeps a hammer like a sword |
| Effect | wind-up: the wedge on the floor (76 u x 80 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop; a shock ring on the floor where the head lands |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 65 `hammer_sweep`: Hammer Sweep

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of hammer
- **Verbs**: at 0: melee arc 76 u x 140 deg, 6 blunt, up to 5 targets
- **Timing**: wind-up 300 ms (20/6 t), active 80 ms (6/2 t), recovery 450 ms (29/9 t); script 830 ms (54/17 t); cooldown 1000 ms (64/20 t); moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: blade) | keep `slash` (a wide one-handed sweep) |
| Effect | wind-up: the wedge on the floor (76 u x 140 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt wide arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 45 `slam`: Ground Slam

- **State**: by weapon (in no starter kit); slot secondary; stance: cast
- **Who**: Weapons: the second move of hammer, warhammer, mace
- **Who**: Presets (bots, the arena, the lent squad): shaman (Second move)
- **Verbs**: at 250: area cylinder r 96 h 64 at the feet, 3 blunt, one pulse
- **Timing**: cast 250 ms (16/5 t) to the release; script 250 ms (16/5 t) (it ends at the release: no recovery on the server); cooldown 4000 ms (256/80 t); costs 2 ST; moves at 0.4x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash` (own row) (holding: blade, heavy) | keep `smash` (own row): the hammer brought down on the ground |
| Effect | a disc of 96 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | strike: a blunt shock ring out to the true circle (96 u), dust strokes, a camera impulse |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `blunt_swing_heavy` and `ground_release` at the strike |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on each body |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the blunt colours, the side in the rim's pattern |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 47 `entangle`: Entangle

- **State**: by weapon (in no starter kit); slot active; needs Grass; stance: cast
- **Who**: Weapons: the Weapon skill of hammer, warhammer, mace (a body of Grass)
- **Who**: Presets (bots, the arena, the lent squad): shaman (active)
- **Verbs**: at 300: area cylinder r 112 h 96 at the aim point (within 500 u), 2 grass, root, one pulse
- **Timing**: cast 300 ms (20/6 t) to the release; script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 12000 ms (768/240 t); costs 3 MP; moves at 0.3x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: blade, heavy) | keep `bolt` (the left palm thrust at the place) |
| Effect | a disc of 112 u on the floor at the aim point (within 500 u), orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | from the cast's first tick the left hand glows in the grass core (two glints growing with the cast); strike: vines bursting up through the true circle (112 u) and binding the caught |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `grass_charge` from the cast's first tick; `grass_release` at the release tick, the own and another's alike (today another's cast sounds at its first tick and the area's `burst` when it appears) |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `grass_impact` at the strike |
| Telegraph | none before it lands | the true circle at the aim point from the cast's first tick, filling as the cast runs (as the melee wedge does), in the grass colours, the side in the rim's pattern |
| Status visual | Rooted (root) on the bodies it catches: darkened to half | Rooted on the bodies caught (the binding) |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 89 `earthshaker`: Earthshaker

- **State**: by weapon (in no starter kit); slot active; stance: cast
- **Who**: Weapons: the Signature of hammer, warhammer, mace
- **Verbs**: at 300: area cylinder r 200 h 96 at the feet, 6 blunt, knockdown, slow, one pulse
- **Timing**: cast 300 ms (20/6 t) to the release; script 300 ms (20/6 t) (it ends at the release: no recovery on the server); cooldown 35000 ms (2240/700 t); costs 60% of ST; moves at 0.3x while it runs

| | Today | Target |
|---|---|---|
| Clip | `bolt` (holding: blade, heavy) | an own row: the weapon brought down on the ground, `smash` (one hand) (today the left palm's `bolt`); a two-hander's left hand stays off the haft until rows can be by hold |
| Effect | a disc of 200 u on the floor at the feet, orange (1.0, 0.5, 0.12): harmful, rim and an outward ring; the burst (a wall 30 u high, 0.35 s) when first seen; seen for the 100 ms echo after its one pulse | strike: slabs heaved up round the true circle (200 u), radial cracks, debris falling; a heavy camera impulse |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick) | `ground_release` and `blunt_swing_heavy` at the strike |
| Sound on hit | `burst` at the area's first sample (its maker in sight); `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `ground_impact` once; `knockdown_thud` for each body felled |
| Telegraph | none before it lands | the true circle round the feet from the cast's first tick, filling as the cast runs (as the melee wedge does), in the ground colours, the side in the rim's pattern |
| Status visual | Knocked Down (knockdown) on the bodies it catches: the DOWN stance (a procedural pose on the ground); Slowed (slow) on the bodies it catches: nothing on the body (the own HUD chip with its picture only) | Knocked Down (1.5 s) and Slowed (10 s) on the bodies caught |
| First Person | not in First Person: the Signature of a weapon the style does not hold | by design, none: the Signature of a weapon the style does not hold |

#### 56 `warhammer`: Warhammer

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of warhammer
- **Verbs**: at 0: melee arc 85 u x 100 deg, 10 blunt, up to 2 targets
- **Timing**: wind-up 320 ms (21/7 t), active 90 ms (6/2 t), recovery 520 ms (34/11 t); script 930 ms (60/19 t); cooldown 1200 ms (77/24 t); moves at 0.45x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash_two` (holding: heavy) | keep `smash_two` |
| Effect | wind-up: the wedge on the floor (85 u x 100 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse; a wide shock ring on the floor at the head |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 48 `axe`: Axe

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of axe
- **Verbs**: at 0: melee arc 70 u x 80 deg, 7 slash, up to 2 targets
- **Timing**: wind-up 200 ms (13/4 t), active 60 ms (4/2 t), recovery 350 ms (23/7 t); script 610 ms (40/13 t); cooldown 800 ms (52/16 t); moves at 0.55x while it runs

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: blade) | the library's unused `Sword_Regular_B` (+`_Rec`): a heavier diagonal chop unlike the sword's cut |
| Effect | wind-up: the wedge on the floor (70 u x 80 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash diagonal crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 0.9 |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 53 `katana`: Katana

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of katana
- **Verbs**: at 0: melee arc 72 u x 70 deg, 5 slash
- **Timing**: wind-up 120 ms (8/3 t), active 50 ms (4/1 t), recovery 260 ms (17/6 t); script 430 ms (28/9 t); cooldown 520 ms (34/11 t); moves at 0.75x while it runs

| | Today | Target |
|---|---|---|
| Clip | `slash` (holding: blade) | keep `slash` |
| Effect | wind-up: the wedge on the floor (72 u x 70 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash thin crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.15 |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 63 `pommel`: Pommel Strike

- **State**: by weapon (in no starter kit); slot secondary; stance: blow
- **Who**: Weapons: the second move of sword, katana, axe
- **Verbs**: at 0: melee arc 56 u x 60 deg, 2 blunt
- **Timing**: wind-up 100 ms (7/2 t), active 50 ms (4/1 t), recovery 250 ms (16/5 t); script 400 ms (26/8 t); cooldown 1500 ms (96/30 t); costs 1 ST; moves at 0.6x while it runs

| | Today | Target |
|---|---|---|
| Clip | `punch` (own row) (holding: blade) | keep `punch` (own row): the weapon hand jabs |
| Effect | wind-up: the wedge on the floor (56 u x 60 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the blunt short arc sweeping the arc in its active ticks; hit: the blunt hit shape at `Hit.at`, both bodies held for the authored hit-stop |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `blunt_swing` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick); pitch 1.1 |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `blunt_hit` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the blunt colours, the side shown by the rim (own whole, ally dashed, foe double) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a second move that does not shoot (or of a weapon the style does not hold) | by design, none: a second move that does not shoot (or of a weapon the style does not hold) |

#### 54 `claymore`: Claymore

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of claymore
- **Verbs**: at 0: melee arc 90 u x 110 deg, 8 slash, up to 2 targets
- **Timing**: wind-up 280 ms (18/6 t), active 80 ms (6/2 t), recovery 480 ms (31/10 t); script 840 ms (54/17 t); cooldown 1000 ms (64/20 t); moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash_two` (holding: heavy) | the same two-handed sweep as the greatsword, its reach |
| Effect | wind-up: the wedge on the floor (90 u x 110 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash wide crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 57 `scythe`: Scythe

- **State**: by weapon (in no starter kit); slot primary; stance: blow
- **Who**: Weapons: the blow of scythe
- **Verbs**: at 0: melee arc 85 u x 150 deg, 8 slash, up to 3 targets
- **Timing**: wind-up 300 ms (20/6 t), active 80 ms (6/2 t), recovery 500 ms (32/10 t); script 880 ms (57/18 t); cooldown 1100 ms (71/22 t); moves at 0.5x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash_two` (holding: heavy) | a low reaping sweep in both hands (keyed from `slash`, lowered, the left hand on the haft) |
| Effect | wind-up: the wedge on the floor (85 u x 150 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash wide low crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick) |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) | by design, none: a melee weapon's blow: the style's hands take only what shoots (GEAR.md 5.1) |

#### 82 `whirlwind`: Whirlwind

- **State**: by weapon (in no starter kit); slot active; stance: blow
- **Who**: Weapons: the Weapon skill of claymore, greatsword, scythe
- **Verbs**: at 0: melee arc 96 u x 360 deg, 8 slash, up to 6 targets
- **Timing**: wind-up 250 ms (16/5 t), active 90 ms (6/2 t), recovery 450 ms (29/9 t); script 790 ms (51/16 t); cooldown 10000 ms (640/200 t); costs 4 ST; moves at 0.4x while it runs

| | Today | Target |
|---|---|---|
| Clip | `smash_two` (holding: heavy) | a keyed spin: the body turns a full circle with the blade level in both hands over the active ticks (today the overhead `smash_two`) |
| Effect | wind-up: the wedge on the floor (96 u x 360 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | strike: the slash full-circle crescent sweeping the arc in its active ticks; hit: the slash hit shape at `Hit.at`, both bodies held for the authored hit-stop, a camera impulse; the crescent runs all round |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | `slash_swing_heavy` at the strike tick, the own and another's alike (today the own swing sounds at the wind-up's first tick), drawn out over the spin |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `slash_hit_heavy` on a body; `block_shield` or `block_weapon` on a guard; `parry` on a parry; on a miss the swing alone |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | the wedge as today (true reach and arc, filling through the wind-up), filled in the slash colours, the side shown by the rim (own whole, ally dashed, foe double); a thicker rim: heavy (a full circle) |
| Status visual | none (it applies no status) | by design, none: it applies no status |
| First Person | not in First Person: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) | by design, none: a Weapon skill the style does not take (it does not shoot, or its weapon is not held there) |

#### 88 `will_of_steel`: Will of Steel

- **State**: by weapon (in no starter kit); slot active; stance: cast
- **Who**: Weapons: the Signature of claymore, greatsword, scythe
- **Verbs**: at 0: fortify on actor 12000 ms; at 0: regen on actor 12000 ms
- **Timing**: at once (no wind-up); regen at once; script one tick; cooldown 35000 ms (2240/700 t); costs 60% of ST

| | Today | Target |
|---|---|---|
| Clip | `cast` for one tick only (the script is one tick long): no motion is seen (holding: heavy) | a presentation gesture: the blade planted point down, both hands on the pommel (keyed, 0.5 s) |
| Effect | none of its own | a ring of stone slabs settling round the caster and heal motes |
| Sound on use | own: nothing (an `ApplyStatus` makes no action the cues hear); another's: `cast` only if the one-tick CAST happens to be in a snapshot | `boon_land` with `ground_release` |
| Sound on hit | none (no damage) | none (no damage) |
| Telegraph | none | by design, none: it lands on its user at once and threatens nobody |
| Status visual | Hardened (fortify) on the caster: nothing on the body (the own HUD chip with its picture only); Mending (regen) on the caster: nothing on the body (the own HUD chip with its picture only) | Hardened and Mending on the caster (12 s) |
| First Person | not in First Person: the Signature of a weapon the style does not hold | by design, none: the Signature of a weapon the style does not hold |

#### 41 `pistol`: Pistol

- **State**: by weapon (in no starter kit); slot secondary; stance: cast
- **Who**: Left hand: the second move of a pistol (First Person only)
- **Who**: Presets (bots, the arena, the lent squad): musketeer (Second move)
- **Verbs**: at 0: bolt 20000 u/s r 2, 3 pierce, on hit slow
- **Timing**: at once (no wind-up); script one tick; cycle 180 ms (12/4 t) (its cooldown), reload 1600 ms (103/32 t), magazine 8; moves at 0.9x while it runs

| | Today | Target |
|---|---|---|
| Clip | `shoot` for one tick only (the script is one tick long): no motion is seen (holding: gun) | as the musket: the kick played after the shot |
| Effect | own: a tracer from the hand, a streak and a glinting head, in steel (0.92, 0.94, 1.0), radius 2; another's: the zone's bolt, a streak and head in the default amber (1.0, 0.72, 0.25) at radius 3 and a small pale box; a dark mark where it meets the world (20 s) | a smaller muzzle flash, the tracer, the mark |
| Sound on use | own: `cast` at the release (the predicted `Fire`/`Area`); another's: `cast` when its stance turns to CAST (the wind-up's first tick); `launch` at the bolt's first sample (the own at the listener, a round trip after the release) | `pistol_shot`; `reload` while reloading; `click_empty` |
| Sound on hit | `impact` where the bolt vanished, if it met the world or vanished within 48 u of a body; `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | `pierce_hit` |
| Telegraph | none | by design, none: aimed; the crosshair |
| Status visual | Slowed (slow) on the body hit: nothing on the body (the own HUD chip with its picture only) | Slowed on the hit body |
| First Person | in First Person (a left-hand second move that shoots): the view model kicks at the release (back 3 u, up 14 deg, gone in about a sixth of a second); the own tracer leaves from the weapon's offset | kick and flash as the musket, smaller |

#### 67 `backstab`: Backstab

- **State**: retired; slot primary; stance: blow
- **Who**: Weapons: the blow of dagger
- **Verbs**: at 0: melee arc 56 u x 40 deg, 6 pierce, unparryable
- **Timing**: wind-up 150 ms (10/3 t), active 50 ms (4/1 t), recovery 300 ms (20/6 t); script 500 ms (32/10 t); cooldown 500 ms (32/10 t); moves at 0.7x while it runs
- **Note**: retired; its `stab` row in anims.toml can go with it

| | Today | Target |
|---|---|---|
| Clip | `stab` (own row) (holding: dagger) | by design, none: retired (`retired = true`, offered by no weapon, SKILLS.md 3) |
| Effect | wind-up: the wedge on the floor (56 u x 40 deg, filling as the wind-up runs, in the side's colour: own (1.0, 0.93, 0.72), friend (0.45, 0.72, 1.0), anybody else (1.0, 0.36, 0.20)); swing: the slash band at chest height sweeping the arc, white at its leading edge (at least 0.10 s, gone 0.24 s after) | by design, none: retired |
| Sound on use | own: `swing` when the script starts (the predicted `Action::Swing`, at the wind-up's first tick, not the strike); another's: `swing` when its stance turns to SWING (the strike) | by design, none: retired |
| Sound on hit | `hit` at a body whose health the wire carries (a creature, the party, the own target) when it falls; `hurt` when the own body is hit; `stagger` when it staggers; nothing on a stranger and nothing for a full block | by design, none: retired |
| Telegraph | the wedge on the floor through the wind-up: true reach and arc, filling as the wind-up runs, in the side's colour (the own warm white, a friend blue, anybody else orange-red) | by design, none: retired |
| Status visual | none (it applies no status) | by design, none: retired |
| First Person | not in First Person: retired | by design, none: retired |

