# What the free clip libraries lack for the abilities, and how to fill each

Draft A2 of team Abilities, 2026-12-24. Sources: HANDOVER.md 2.2 and MODELS.md 9.1 ("Still
procedural"), `assets/content/anims.toml`, and the two libraries' own clip lists, read from the
glTF JSON of `UAL1_Standard.glb` and `UAL2_Standard.glb` in the art cache (43 clips each, names
and lengths below; read only, nothing built). Ordered by how much each lack is missed: how many
rows of `abilities.toml` need it, weighted by whether a starter kit or the journey shows it.

The ways to fill, none bought:

- **row**: a clip the libraries have and `anims.toml` does not use yet, given a `[[clip]]` and a
  `[[play]]` row (MODELS.md 9.1: `scripts/art/clips.py`, then the bundle);
- **made**: a clip derived from one in the table with the existing fields (`mirror`, `cut`,
  `point`, `left_hand`, `turn`), as `zap` is made from `bolt` and `smash_two` from `smash`;
- **keyed**: keys on the rig with `pose` (as `kick`, `draw` and the armed idles are keyed on the
  idle), checked by `gm-tools content look KEY --clip KEY`;
- **effect**: the read carried by triangles and sound (IDENTITY.md) where no motion is worth it.

Every clip stays inside the rule that times it: its parts are stretched to the ability's ticks
and none may play slower than a third or faster than three times its own speed (MODELS.md 9.1,
the test of `gm-tools content report`). A zero-time ability has no ticks to stretch to, so its
motion is presentation after its tick, cut by any new stance.

## The lacks, most missed first

| # | What is missing | Missed by | How to fill it |
|---|---|---|---|
| 1 | **A gesture for a skill that acts at once** (a buff, a vanish, a blink, a shot): today such a script is one tick long and its cast clip is chosen and gone | 11 rows: Quickening, Fade, Stealth, Primal Rage (starter cells), Harden, Will of Steel, Blink, the leap's take-off, the musket's, pistol's and carbine's shot | **keyed**, four upper-body gestures on the idle, 0.3-0.5 s, played after the tick and cut by any stance: a brace (Harden, Will of Steel), a quick upward sweep (Quickening), a crouch and cloak (Stealth, Fade, Blink), fists to the chest (Primal Rage); for a shot, the `shoot` clip's kick played after it |
| 2 | **Casting with the weapon in the right hand**: the library casts with the left hand, so a staff hangs at the side through every staff cast | 16 rows: the six staff bolts, Fireball, Seal of Silence, the staff's blasts and rings, Frost Nova, Thunderclap, Briar Patch, the Venomer's thorn | **made**: a staff row from `bolt` mirrored with `point` across the staff, as `zap` is for the wand (the bolts, Fireball, Seal); **keyed**: the staff pushed out level in both hands (the cones: Flame Burst, Frost Breath, Static Shock, Gust) and the staff's foot struck on the ground (the rings: Stomp, Thorn Ring, Frost Nova, Thunderclap) |
| 3 | **A fall, lying, and getting up** (HANDOVER 2.2: "a knockdown and getting up") | 5 rows put a body down: Downcut, Rising Stab (thrown up first), Bull Rush, Shadow Slash (starter cells), Earthshaker | **row**: the library's unused `LayToIdle` (UAL2, 1.53 s) for the get-up, timed to the status's end; **made**: the fall from `death` (`Death01`) cut before it lies still; Launched: the fall preceded by a keyed lift |
| 4 | **A roar** (the library's call leans on a rail: tried and not shipped, MODELS.md 9.1) | 3 rows: Bellow (the Veteran's body skill, the lent Ironclad's), Tiger Roar (the Brute's Weapon skill), Primal Rage | **keyed**: chest out, head back, arms spread; the shock ring and `roar` carry the rest |
| 5 | **A guard with a bow, a gun or a focus** (MODELS.md 9.1: "the block is a weapon's"); today the procedural shield arm | 3 starter guards: the Huntress's and the Veteran's Parry, the Elder's Block | **keyed**: the bow raised across the body; the crossbow held up crosswise in both hands; the book held up before the chest |
| 6 | **A dash, a lunge, a shoulder charge** (the library's roll, slide and dive are not these, MODELS.md 9.1) | 2 starter body skills (Dash, Bull Rush), the cutthroats' Dash in the Hall, the Ironclad's charge | **keyed** on the stride's legs: the body pitched forward, arms back (150 ms); a shoulder down, arms tucked (400 ms) ending in `bash`; **effect**: afterimages and a dust trail carry speed better than a pose at 900 u/s |
| 7 | **Two-handed sweeps, a reap, a spin**: every two-hander shares the one overhead `smash_two` | the lent Ironclad's Greatsword, the claymore, the scythe, Whirlwind, Hammer Sweep | **made**: `slash` (or `Sword_Regular_B`) with `left_hand` on the haft, as `smash_two` is made; lowered for the scythe's reap; **keyed**: the whirlwind's full turn of the hips and spine over its active ticks |
| 8 | **A rising stab and a lunge-stab** | 2 Thief cells: Rising Stab, Shadow Slash | **made**: `stab` with `point` turned up and the hips rising (Rising Stab); **keyed**: a low crouching lunge (Shadow Slash) |
| 9 | **A stamp, a plant, a rally, a wash, a high draw** | Stomp (and the Warden's), War Standard, Tail Wind, Purify, Arrow Rain (four starter cells) | **keyed**: a foot raised and stamped (from `kick`, the leg brought down); the spear's butt driven down; the spear swept overhead and pointed; both arms raised and lowered; `draw` aimed 45 degrees up |
| 10 | **Strafes and backward steps** (HANDOVER 2.2) | every body moving in a fight: a blow or a cast while side-stepping strides forward | not fillable well without the paid tier (HANDOVER 2.5, "Universal Animation Library, Pro"); today a running body is turned toward its way of travel within 100 degrees (LOOK.md 13.9), which is the fallback to keep |
| 11 | **A musket's reload** (HANDOVER 2.2: "a reload") | the four bodies that are musketeers in First Person, as others see them | **keyed** on the aim idle: the musket dipped, rammed, raised; the pistol: the library's unused `Pistol_Reload` (UAL1, 1.67 s) as a **row**; in First Person the view model's reload exists |
| 12 | **A distinct stroke for each one-hander** (the axe, the mace and the hammer swing the sword's `slash`) | Axe, Mace, Hammer, Break Armor | **row**: the library's unused `Sword_Regular_B` and `Sword_Regular_C` (with their `_Rec`); `smash` one-handed for the hammer and the mace |
| 13 | **A heavier flinch** (the `hit` clip is a nod of the head over the reel) | every heavy blow taken | **row**: the library's unused `Hit_Knockback` (UAL2, 0.83 s), laid over like `hit` |
| 14 | **A second punch** (the Hook plays `punch` again) | the bare hands of the four melee bodies | **row**: the library's unused `Melee_Hook` and `Melee_Hook_Rec` (UAL2) |
| 15 | **A take-off and a landing** | Leap (the Huntress's body skill), every jump | **row**: the library's unused `Jump_Start` and `Jump_Land` (UAL1), or `NinjaJump_Start` and `NinjaJump_Land` (UAL2) |
| 16 | **A guard broken** | Shield Wall, Block (a guard breaks when a blocked hit costs more stamina than is left, MATRIX.md 7) | **row**: the library's unused `Idle_Shield_Break` (UAL2, 1.07 s) |
| 17 | **Fingers** | every grip (a fist for every prop), a bowstring drawn | none: the rig has none (MODELS.md 9.1); a rigid bow and a fist stay |

Not abilities, and so not ordered here, but on HANDOVER 2.2's list: a hammer blow at an anvil,
hands on a counter, a seat on a bench, a lean on a wall, more than one "talking". The library has
a seated man (`Sitting_Enter`, `Sitting_Idle_Loop`, `Sitting_Exit`) and a lean on a rail; the
rest would be keyed.

## What the libraries hold that the table does not use yet

| Library | Unused clips (length in s) |
|---|---|
| UAL1 (Universal Animation Library, Standard 3.0) | `Crouch_Fwd_Loop` 2.0, `Crouch_Idle_Loop` 2.93, `Hit_Head` 0.43, `Idle_Torch_Loop` 1.27, `Interact` 2.0, `Jump_Land` 1.27, `Jump_Start` 1.33, `PickUp_Table` 0.83, `Pistol_Aim_Down` 0.17, `Pistol_Aim_Up` 0.17, `Pistol_Reload` 1.67, `Push_Loop` 2.67, `Roll` 1.47, `Sitting_Enter` 1.3, `Sitting_Exit` 1.03, `Sitting_Idle_Loop` 1.67, `Sitting_Talking_Loop` 2.93, `Spell_Simple_Idle_Loop` 2.1, `Sword_Idle` 1.67, `Walk_Formal_Loop` 1.33, and four of no use here (`Dance_Loop`, `Driving_Loop`, `Fixing_Kneeling`, the swims) |
| UAL2 (Universal Animation Library 2, Standard) | `Hit_Knockback` 0.83, `Idle_Shield_Break` 1.07, `LayToIdle` 1.53, `Melee_Hook` 0.47, `Melee_Hook_Rec` 0.6, `NinjaJump_Start` 0.97, `NinjaJump_Idle_Loop` 2.0, `NinjaJump_Land` 1.27, `Shield_Dash` 1.1 (tried for the charge: a dive), `Slide_Start` 0.83, `Slide_Loop` 2.0, `Slide_Exit` 0.5, `Sword_Dash` 1.57 (tried for the spear: a passing cut), `Sword_Regular_B` 0.53, `Sword_Regular_B_Rec` 1.03, `Sword_Regular_C` 2.0, `Sword_Regular_Combo` 3.0, `Idle_Rail_Call` 2.5 (tried for the bellow: leant on a rail), `Idle_Rail_Loop` 2.5, `Yes` 2.5, `Idle_No_Loop` 2.5, `Chest_Open` 1.37, `ClimbUp_1m` 0.67, `Walk_Carry_Loop` 2.0, and farm, lantern, phone and zombie clips |

`Spell_Simple_Idle_Loop` is worth a note: it is the library's held cast, the one clip that could
show the hands busy for as long as a long cast lasts. No cast is longer than 400 ms today, so it
is not needed yet.

## Machinery notes for the coder (A1)

- An ability's own row is chosen whatever is held (`clips.rs` 410: the acted ability's rows, any
  hold): one ability cannot have one clip for a one-hander and another for a two-hander. Rows by
  ability *and* hold would let Earthshaker be `smash` with a hammer and `smash_two` with a
  warhammer.
- The presentation gesture of lack 1 and the follow-through of a cast after its release both need
  the animator to keep playing a clip past the stance that chose it, until a new stance fades it
  out; today a cast's clip is cut at its release (MODELS.md 9.1: "a shot's clip is its raise, and
  the kick of a crossbow is not seen").
