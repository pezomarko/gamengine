# The Soldier's clips as built (A7, team Abilities, designer seat, 2026-12-24)

Written section by section while the work ran (2026-12-24 22:20 to 2026-12-25 00:55 CET). The
package is committed as `d7f6c101` (section 8). The worktree is `the checkout-abilities-art` on
`skills/soldier-clips`, made from `origin/main` `14ea2ff7` (content version 58 there; this package
takes 59). Every number below comes from a script in this folder, run on the files the pipeline
wrote; the logs are in `logs/A7/`, the work files (Blender samples,
solved keys, captures) in `cache/art-work/A7/`.

## 0. Working state (for whoever picks this up if the session dies)

- **The rows' source of truth is `a7_spec.py`** (this folder) plus the solved arm keys in
  `~/.cache/gamengine/art-work/A7/solved/<clip>-<side>.json` (side `l` the shield arm, `r` the
  sword arm). `a7_write.py ROOT WORK` writes them into the worktree's `assets/content/anims.toml`,
  always starting from main's table (`WORK/anims-main.toml`, = `git show HEAD:assets/content/anims.toml`).
- **Tuning bake**: `cd ROOT && GM_ART_WORK=WORK/samples GM_CLIPS_REUSE=1 python3 scripts/art/clips.py KEY...`
  (the samples folder holds every library clip the rows use). The committed bake is made fresh,
  twice, without REUSE (section 9).
- **Looking**: `a7_look.sh NAME SPEC.json sheets CLIP...` writes, bakes, builds a scratch bundle
  (`WORK/built-look`, the committed bundle is not touched), captures with the release client
  (`target/release/gm-client`, built 22:29, 11,843,968 bytes) through the scratch root
  `WORK/farm-look/root`; `a7_view.py` makes grids to look at; `a7_build_sheets.py` the sheets.
- **Checks on the baked files**: `a7_clash.py ROOT KEY...` (props against his skinned mesh and
  each other, every frame), `a7_ends.py ROOT CLIP:ABILITY...` (how a blow meets the idle).
- **Arm passes**: `a7_pass.py ROOT WORK/samples KEY l OUT.json --ref carry --step 0.1 [--start none] --end idle_blade`
  for the shield arm; `... KEY r OUT.json --dense` for the sword arm (a key every frame where
  the blade meets him, the rest dropped where the eased path holds within 0.5 u). Run `l` then
  `r` (the dense pass merges the solved `l`), then write and bake, then `a7_clash.py`.

### Where the work stands (00:25) and what is left, in order

1. Wait for `a7_capture_all.sh` (log `logs/A7/60-capture-all.log`; shots in `art-work/A7/final/`;
   sheets into `captures/A7/`). Then re-capture `lunge`, `bash_drawn`, `backcut` (changed after
   that run's bundle): `a7_look.sh final2 SPEC sheets` with a spec of those three, then
   `a7_build_sheets.py ROOT art-work/A7/final2 captures/A7`; then
   `a7_strike_sheets.py ROOT art-work/A7/final/blows art-work/A7/final/far captures/A7`.
2. `echo 59 > assets/content/VERSION`, then `a7_checks.sh` (bundle, checks, tests; logs `80-*.log`).
3. Fill `@FRAMES@` / `@BYTES@` in `docs/MODELS.md` 9.1 from `content report` (clips.gmk).
4. `git add` the rows, the 17 `.gmk`, `assets/built/content`, VERSION, MODELS.md, the pin test;
   commit (subject `feat(content): the Soldier strikes with sword and shield in sixteen clips`).
5. Finish sections 7 to 9 here; the report.

## 1. Baked as written (22:30, load 6.8)

`python3 scripts/art/clips.py` on the draft's 14 rows (`drafts/abilities/soldier/clips.toml` as
A6 left it), one Blender run sampling all 15 sources in 8 s (log `10-bake-as-written-all.log`):

- **The seven library rows baked**: `backcut` 48 frames (1.57 s), `round_cut` 54 (1.77 s),
  `wave_cut` 43 (1.40 s), `guard_broken` 33 (1.07 s), `hook` 33 (1.07 s), `fall` 24 (0.77 s),
  `get_up` 35 (1.13 s) (`11-bake-as-written-library.log`).
- **The seven keyed rows refused**, each at its first SOLVE place: "clips: \`SOLVE\` is not
  rx(..), ry(..) or rz(..)" (`lunge`, `bash_drawn`, `punch_drawn`) or "\`SOLVE:\` ..."
  (`shield_jolt`, `hit_heavy`, `shot_kick`, `reload_musket`) (`12-bake-as-written-keyed-refusals.log`).
- **The content check of the draft's play rows** (`13-check-as-written.log`): the seven missing
  clips and the five play rows that name them refused ("no such hold or clip"); the `down` row
  (`fall`) and the `stagger` / `hold = "shield"` row (`guard_broken`) accepted (the second is
  never chosen: a stagger goes by the right hand's hold, which is never a shield).
- **The bundle with what bakes** (the library rows and their rows, scratch, `14-build-library-only.log`):
  47 clips, 127,936 bytes `clips.gmk`; `content report`: 81 abilities play a marked clip, none
  outside x0.33 to x3 (`15-report-library-only.log`).
- **What the pipeline changed without saying**: `wave_cut`'s strike 0.25 is not on a frame
  (7.5); the tool rounds it to frame 8, 0.27 s. And **`reload_musket` asks for
  `cut = [0.0, 2.80]` of `Pistol_Idle_Loop`, which is 1.67 s long**: the pipeline silently made
  a 51-frame clip of 1.67 s (`16-bake-round1.log`).
- `slash` and `cut` baked again from the same rows are the same bytes as committed (git sees no
  change): the pipeline reproduces.

## 2. What his body showed (22:45 to 23:30)

First captures (`WORK/look1`, the library clips as baked; grids `look1/v-*.png`) and the clash
test (`20-clash-baseline.txt`, sword and shield in hand):

- **The library's mannequin holds nothing in its left hand.** On him that hand holds the heater
  shield, so wherever the library swings its free arm the shield goes: in Mighty Strike's
  `smash` it lies flat across his chin and through his neck and clavicles (0.00 to 0.20 s) and
  in his left thigh through the recovery (0.90 to 1.43 s); in the Downcut's `cut` it is raised
  flat like a tray beside his head; in the Backcut it comes up before his chest where his sword
  arm crosses to the left hip (through his right forearm, upper arm and neck, 0.03 to 0.23 s);
  in Break Armor flat out at his side and into his shoulder; in the Hook over his face, then
  through his left shin at the strike (168 vertices); in the Sword's own `slash` his right
  forearm passes through it in the recovery (0.30 to 0.50 s).
- **The sword through him**: the Backcut's backhand lays the 31 u blade through his left
  shoulder and chest in its wind-up (0.10 to 0.20 s); Break Armor's crouched recovery puts it
  in his left shin (0.97 to 1.07 s); the guard broken (`Idle_Shield_Break`) through his head
  (0.20 to 0.37 s); getting up (`LayToIdle`) through his hips, spine, thighs, then head, neck
  and chest (0.00 to 0.93 s).
- **Break Armor's `Sword_Regular_C` is a full spin with a hop**: his back is to the target from
  about 0.25 to 0.50 of its wind-up (the draft read it from numbers as a circle over his head).
- **The Backcut ends crouched**: the library's recovery holds the follow-through low from 0.33
  to 0.87 s and stands only by 1.47 s, while the recovery shows [0.30, 0.86] at 64 Hz: the
  0.12 s fade then lifts his head 18.5 u (154 u/s) and swings the tip 54 u (452 u/s)
  (`a7_ends.py`).

## 3. What was done about it

- **His shield arm is keyed in every sword clip** (`a7_arms.py`, `a7_pass.py`): keys every
  0.1 s, each from the library's own shield guard (`Idle_Shield_Loop`'s left arm, the clip
  `shield_up`) as the carry, moved by a search only as far as it must: the shield out of his
  skin and of the blade (his skinned vertices inside its volume, its rim crossing his
  triangles), his arm out of the blade, the shield not flat (its face's normal within 55 deg of
  level), not before his face, not over his head, the elbow a hinge, the wrist in a wrist's
  range; the first and last frames the armed idle's own arm where the clip begins or ends
  standing; every frame checked afterwards and keys added where needed.
- **His sword arm is keyed where the library's blade goes through him** (the Backcut's wind-up,
  Break Armor's recovery): a key at every frame from the library's own arm, the frames that meet
  him solved and the change eased over two frames either side, then every key the eased path
  can do without (the tip within 0.5 u) left out, and the clip checked again.
- **Three clips of his own where the shared ones fail on him**: `sword_cut` for the Sword (the
  shared `slash` plays every blade's and staff's blow, most without a shield), `mighty` for
  Mighty Strike (the shared `smash` is also the drill's and the hammers' slam), and `cut` keyed
  in place (after this package only the Downcut plays it: the Backcut moves to `backcut`).
- **The Backcut's recovery at twice the library's speed** from 0.40 s (every other frame kept,
  by `cut` spans), so that the shown recovery reaches his standing pose: 30 frames, 0.97 s.
- **Key times on frames**: a key solved for a frame is written at that frame's time (four
  decimals where two are not exact); two-decimal times had put keys a tenth of a frame early.
- Result at 23:55 (`a7_clash.py` on the baked files): `sword_cut`, `cut`, `backcut`,
  `round_cut`, `wave_cut`, `mighty`: **no frame where a prop meets him or the other prop**.


## 3b. The fall and the getting up (00:20)

- **The draft's `get_up` did not begin where the fall ends.** With `cut = [0.40, 1.53]` its first
  frame is 0.40 s into `LayToIdle`, already propped up: against `fall`'s last frame the pelvis is
  1.1 u off but the head 16.4 u, the chest 66 deg, the shins 88 to 97 deg. `LayToIdle`'s own
  first frame is the fall's end (head 0.9 u, hips 0.5 u, feet 2.6 to 3.0 u apart; only the arms
  differ, up to 57 deg). So `get_up` is cut from 0.00 (47 frames, 1.53 s; played at 2.5 times
  its speed, as the kit says, 0.61 s; at 3.4 times, 0.45 s), and its first frame's arms are
  the fall's last frame's.

## 4. The keyed clips: what the SOLVE places became (00:00 to 00:30)

`a7_keys.py` (log `41-keys.log` to `52-keys-bash.log`): every key is the base clip's own rotation
times the turn it adds, or an arm searched on his skeleton for targets (the grip and the blade's
line, the shield's centre and face, a fist, the musket's muzzle), with the same clearances as the
arm passes. The torso turns are keyed through the whole clip (at the draft's moments and back to
the library's own), so no key sets a bone to the bind pose (the draft's `rz(0)` and `rx(0)` would
have).

- `lunge` (the Thrust): drawn back by 0.07 s (the draft's 0.12; earlier, so that the first drawn
  frames show it) and held: the grip at (-5, -13, 36), the blade level ahead, the chest turned
  9 + 9 deg to his right; at the strike the tip at (39.9, -2.2, 45.3) (the kit's (36, -6, 43));
  at the rest (50.7, -0.3, 39.1) (the kit's 0.27: (52, -6, 43)); back to the armed idle by 1.0 s.
  **Left out: the draft's offsets** (the hips 3 u down, a step 4 to 6 u forward): without leg IK
  they slide both feet; the cross punch's own hips carry the drive.
- `bash_drawn` (the Shield Bash): cocked by 0.07 s and held to 0.10 (the shield's centre at
  (-1, 14, 42), its face (0.55, 0.83, 0)), at the strike (3.1, 10.2, 41.3) (the kit's (2, 10, 41)),
  driven at 0.20 to (16, -2, 40) within 1.1 u, its face within 8 deg of straight ahead, the rest
  (11.1, -7.8, 41.4) (the kit's (13, -8, 40)); the chest turned 12 deg to his left cocked, 5 to
  his right driven; the library's own bash from the rest mark on. Offsets left out (as the lunge).
- `punch_drawn` (the Fists): the fist drawn 5 u back and 2.5 up toward his chin at 0.13, the chest
  6 deg to his right; the library's cross from the strike (the fist at (14.4, -7.1, 44.0), the
  kit's (14, -7, 44)).
- `hit_heavy`: spine 6, chest 8, head 14 deg back, both upper arms 25 deg out and up, the body
  1 u down, from 0.07 to 0.13 s, the idle's own at both ends. **Left out: the 3 u step back**
  (it slides the feet; the zone's knockback moves the body).
- `shield_jolt`: the shield 2.7 u nearer his chest (the forearm turned 7 deg at the elbow) and
  tipped 8 deg back, the chest 3 deg back, at 0.03 s; the guard's own at 0.00 and 0.20.
- `shot_kick`: the muzzle tipped up 8 deg and the head back 2 deg at 0.03 s; the grip goes back
  only about 0.5 u of the 3 asked (with the muzzle's turn the arm cannot); **the left hand stays
  on the barrel** (moved with the grip, the shield on that forearm went into the right hand).
- `reload_musket`: **two loops of `Pistol_Idle_Loop`** (one is 1.67 s); **the draft's design does
  not fit his reach**: with the muzzle up 50 deg and the butt at his right hip the barrel lies
  out to his right, 26 u from his left shoulder (his arm reaches 17.9). So the musket is held
  upright before his middle (the butt at his belly, the muzzle 70 deg up) and the left hand goes
  to the belt (6, 9, 30) and makes its three strokes on the barrel between 25 % and 50 % of the
  way from the grip to the muzzle (reached within 1.2 u at the lower point, 3.5 to 4 u at the
  upper), levelled again by 2.6 s, the aim at 2.8. With the shield on that forearm, the shield
  stands before his face while the hand works the barrel (as the shared `aim` already does).

## 5. The anchors as built (`a7_measure.txt` section 1; his feet frame, units)

At the strike mark and the rest mark, on his posed skin with sword and shield; the sweep is
where the tip is inside the row's arc (bearing about his chest, + to his left).

| Ability (clip) | The kit (SOLDIER-KIT.md 0.3, 1, 2.2) | As built at the strike | At the rest | The sweep through the arc |
|---|---|---|---|---|
| Sword (`sword_cut`) | tip (-22, -30, 27) at the strike; in at -45 deg at 14 u, +25 at 46 u, ends high (64) | tip (-21.7, -30.2, 27.1) | tip (22.3, 4.9, 64.0) | right to left, rising: in at -31 to -47 deg low (0.23 to 0.27), out at +33 deg 66 u high |
| Backcut (`backcut`) | tip (-13, -13, 29) behind his right hip; low, from his left to his right (16, 18, 28 to 38 u) | tip (-9.4, -6.6, 41.4): 14 u higher (its wind-up's sword arm keyed off his left shoulder) | tip (9.8, -50.3, 42.0), out to his right | left to right, through his front at about 31 u between 0.23 and 0.27 (fast: one frame inside the arc) |
| Downcut (`cut`) | in at -28 deg 62 u, across at 37, out +34 at 21, floor +63 at 9 u | tip (25.5, -18.7, 65.1): bearing -34, 65 u | tip (22.0, 44.6, 9.3): bearing +63, 9 u | right to left, falling: matches |
| Thrust (`lunge`) | tip (36, -6, 43) at the strike, (52, -6, 43) at 0.27 | tip (39.9, -2.2, 45.3) | tip (50.7, -0.3, 39.1) | straight out along his facing, bearing -12 to 0 |
| Shield Bash (`bash_drawn`) | shield (-2, 14, 42) cocked, (2, 10, 41) at the strike, (16, -2, 40) driven, (13, -8, 40) at the rest | shield (3.1, 10.2, 41.3), its face (0.8, 0.6, 0) | shield (11.1, -7.8, 41.4) | (no blade) |
| Mighty Strike (`mighty`) | down the middle: 55 u at +16 deg, 15 u at +5, resting 11 u | tip (9.8, 7.4, 64.1) over his head | tip (52.3, 0.4, 11.2): resting 11 u | down the middle from bearing +30 to +17 |
| Illusion Slash (`wave_cut`) | release as the blade crosses his front: 43 u out, bearing 0, 25 u | tip (41.5, 15.6, 40.1): bearing +24, 40 u (the crossing is between frames 7 and 8; the mark is frame 8) | (a cast: no rest) | right to left, rising (the Sword's) |
| Break Armor (`round_cut`) | in at -24 deg 31 u, across 22, out +28 at 14 u | tip (-18.2, 21.6, 43.2) mid-turn behind his left | tip (50.7, -1.3, 18.3) | right to left, falling: in at -30 deg 37 u, across at +6 deg 18 u |
| Fists (`punch_drawn`) | fist (2, -6, 46) drawn back at 0.12; (14, -7, 44) at the strike | fist (14.4, -7.1, 44.0) | fist (23.6, -2.9, 43.4) | (no blade) |
| Hook (`hook`) | fist (7, -17, 38) at the strike; (44, 0, 22) at 0.27 | fist (10.0, -17.1, 38.0) | fist (44.4, 5.0, 20.9) | (no blade) |

The shield's boss is the centre's 2.4 u further along its face's normal (prop (0, 0, 4.5)); its
place at each strike is in `a7_measure.txt` beside the tip. Whoever builds the trail, the crescent
and the bash's wave reads the tip and the shield from the pose each frame (SOLDIER-KIT.md 0.4);
these numbers are for the fallbacks and for checking.

## 6. The play rows, and which moments wait for which code

**Written** (today's animator honours them; `content report` holds each to x1/3 to x3):

| Row | Clip | Was | Stretch at 64 Hz / 20 Hz (wind-up, active) |
|---|---|---|---|
| `blow`, `ability = "sword"` (new) | `sword_cut` | the blade hold's `slash` | x1.28, x2.13 / x1.33, x1.33 |
| `blow`, `sword_2` | `backcut` | `cut` | x1.60, x1.60 / x1.33, x1.00 |
| `blow`, `sword_3` | `cut` | `smash` | x1.00, x1.28 / x0.89, x1.00 |
| `blow`, `overhead` | `mighty` | `smash` | x1.30, x1.60 / x1.33, x1.00 |
| `blow`, `break_armor` (new) | `round_cut` | the blade hold's `slash` | x1.81, x1.60 / x1.83, x1.00 |
| `blow`, `thrust` | `lunge` | `stab` | x0.98, x1.60 / x1.00, x1.00 |
| `blow`, `shield_bash` | `bash_drawn` | `bash` | x0.85, x2.13 / x0.89, x2.67 |
| `blow`, `fists` | `punch_drawn` | `punch` | x2.13, x2.13 / x2.00, x2.00 |
| `blow`, `fists_2` | `hook` | `punch` | x2.49, x1.42 / x2.33, x1.33 |
| `cast`, `illusion_slash` (new) | `wave_cut` | the left palm's `bolt` | x1.71 / x1.78 |
| `down` (new) | `fall` | the procedural DOWN (on the back at once, the fall the 90 ms fade) | played once at its own speed, held lying |

**Not written** (each needs code that is not there; the clip is in the set and judged):

| Moment | Waits for | What it shows until then |
|---|---|---|
| Getting up after a knockdown | an exit clip of DOWN (SOLDIER-KIT.md 6 #12) | the 0.12 s fade from lying to the next stance |
| A guard broken | a stagger row that goes by the left hand's hold, or by the stance before (6 #11) | the procedural stagger with `hit` laid over |
| The heavy flinch | a flinch laid over any stance by the blow's weight (6 #11, #13) | nothing unless staggered (then `hit` over the reel) |
| A blow blocked on the Shield Wall | the jolt laid over the guard's clip on a block (6 #6) | the guard held still |
| The musket's and the Carbine's kick | `after`: a clip played on past the shot's one tick (her kit's #5) | the gun hold's `shoot` jumped to its strike for one tick |
| The musket's reload | the RELOAD stance's clip stretched to the gun's reload time, and a row for the musket alone (a `reload` row by the hold `gun` would play it for the crossbow and the pistol) | the procedural reload (the weapon low, the off hand at 7 Hz) |
| Illusion Slash's follow-through | `after` | the 0.12 s fade from the release |

The draft's `stagger` / `hold = "shield"` row for `guard_broken` was left out: the tool accepts it
but the animator never chooses it (a stagger goes by the right hand's hold).

## 7. Judged against the brief's list (captures in `captures/A7/`, 1920x1080, the release client)

Sheets: `<clip>-{action,classic,front}.png` (rows 64 Hz and 20 Hz: the idle, the first drawn
frame, the wind-up at quarters, the strike framed in red with the tip's place ringed, the active
part, the recovery at thirds and its end, the idle's fade after it), for the ten blows;
`<clip>-{action,classic,front}.png` at their own speed for the seven clips without a row
(`fall`, `getup`, `guardbroken`, `hitheavy` laid over the stagger, `shieldjolt` as the shield's
guard, `shotkick`, `reload`; played through a scratch table's rows, never committed);
`chain-strikes-{camera}.png`; `strikes-all-{camera}.png`; `first-frames-10m.png` and
`first-frames-30m.png` (the idle and the wind-up's first, second, third and fifth frames, from
the front and from behind, level). The cameras are A5's (headless cannot pitch: Classic is 200 u
behind and 139.4 u up, level, his centre 30 deg under the eye, where the client's sees him from
37 deg).

- **Shoulder, elbow, wrist** (`a7_measure.txt` 4): his keyed left arm bends forward 31 to 144 deg,
  its forearm twists at most 90 deg and its wrist at most 10 deg and bends at most 38 deg; the
  right arms keep the library's own where unkeyed (the sword's forearm twist 103 to 130 deg in
  the library's slash, Sword_Attack and the smash: the library's, as the shared clips have it).
  Getting up keeps the most (wrist bends 62 and 77 deg): it pushes off the floor.
- **The sword and the shield through no part of him** (`a7_clash.py`, every frame, margin 0.4 u,
  log `46-clash-all.txt` and after): none in fifteen of the seventeen; `bash_drawn` 0.63 s and
  `guard_broken` 0.30 s, one frame each with 1 or 2 of his vertices within the 0.4 u margin of the
  prop (the library's own recovery arms); `get_up` four frames (the blade's edge crossing his
  chest at 0.40, 0.43 and 0.90 s, two upper-arm vertices in the shield at 0.60 s): not made to hold.
- **Feet on the ground, head in its band** (`a7_measure.txt` 3): every clip keeps a foot or toe
  pivot within 0.5 u of the floor but the Break Armor's hop (4.8 u) and the fall (both feet off it,
  to 20.5 u: it is put on the gm-tools test's list of clips that leave the floor, beside `death` and
  `hit`); the library's blows step (a foot moves 20 to 32 u), the keyed ones stand (under 5 u); the
  blows pass low (the head to 24 to 34 u: a blow is not a stance one stays in); the stances one
  stays in are unchanged.
- **A wind-up told from idle in the first frame it is drawn** (`a7_measure.txt` 5,
  `first-frames-*.png`): the 0.07 s fade into WINDUP lets the first frame move 14 % of the way, so
  at 10 m the first frame moves the tip, the shield or a fist 7 to 36 px for seven of the ten
  blows (Mighty Strike 36, Break Armor 23, the Fists 17, the Backcut 14, the Hook 13, the Downcut 8,
  the Sword 7) and 2 to 5 px for the Thrust, the Bash and the Illusion Slash; at 30 m, 4 to 12 px
  for five of them and under 3 for the rest. **Every one is told by its second frame** at 10 m
  (7 to 116 px) and by its third at 30 m (6 to 52 px). Not made to hold for the first frame: that
  is the fade's (animator code; the architect kept the casts' 0.12 s fade for her kit).
- **The chain's three told apart, a heavy blow from a quick one** (`chain-strikes-*.png`): the
  Sword coils low behind the shield and rises across his front to his high left; the Backcut
  cocks the blade over his left shoulder in a crouch and sweeps low out to his right; the Downcut
  lifts it high on his right and falls across to his low left. Heavy: the Downcut's and Mighty
  Strike's long lifts (the blade over his head for 0.27 and 0.36 s); quick: the Sword's and the
  Backcut's low coils (0.13 to 0.16 s).
- **The tip at the strike where the sweep says** (section 5): within 1 to 4 u for the Sword, the
  Downcut, the Fists, the Hook, the Bash; the Thrust's 6 u ahead and 2 u high; the Backcut's 14 u
  higher (its wind-up's sword arm keyed off his shoulder) and its backhand through his front at
  31 u where the kit wrote 18; the Illusion Slash's release a frame past the crossing.
- **The fall's last frame is the getting up's first**: within 1 u at the pelvis and the head, 3 u
  at the feet; the arms differ by up to 57 deg (the library's own; the fall's arms there put the
  shield into his thigh) and one leg bone by 33 deg: the coder's exit clip fades over it.
- **A clip's end meets idle without a snap** (`a7_ends.py`): after the recovery the fade to the
  armed idle moves the head at most 6 u (the Downcut, whose library clip ends crouched) and the
  tip 15 to 31 u (the library's ready stance is not his armed idle's); the Backcut, which ended
  18.5 u under, now stands at the end of the recovery shown.
- **No stretch outside x1/3 to x3**: x0.85 to x2.67 (section 6), at 64 and 20 Hz.
- **First Person** (read from the code, `avatars.rs` `view_model`, A1 5.6): no clip shows there:
  the sword's blows move the held prop's view model by the stance (drawn back to the right in the
  wind-up, across to the left in the swing, half back in the recovery), whichever clip a body
  plays; his First Person kit is the musket, the Kick, the knife and Mighty Strike, none of which
  this package changes in view (the kick of a shot is the view model's own).

## 8. The commit and the checks (00:41 to 00:55, load 18 to 50: other agents' builds)

`d7f6c101` on `skills/soldier-clips` (one commit over `origin/main` `14ea2ff7`, local, not pushed):
"feat(content): the Soldier strikes with sword and shield in 16 clips", 23 files, +565 / -20:
the rows (`anims.toml`), 16 new `.gmk` and `cut.gmk` again, the bundle (`clips.gmk`,
`manifest.gmc`), `VERSION` 58 -> 59, `docs/MODELS.md` 9.1, the pin test (`crates/gm-tools/src/clips.rs`).

| Check | Result (log in `~/.cache/gamengine/logs/A7/`) |
|---|---|
| `python3 scripts/art/build.py check` | "art check: OK (13 sources, 20 people with 79 files, 25 props, the licences current)" (`80-build-py-check.log`) |
| `... check --self-test` | "art check: self-test OK (7 faults, each caught)" (`80-build-py-self-test.log`) |
| `cargo run -q -p gm-tools --locked -- content check --built assets/built/content` | "the committed bundle in assets/built/content is what the sources build" (`80-content-check-built.log`) |
| `scripts/check-budgets.sh` | "324 assets, 12 lines of [art], 0 over budget"; phone characters 5,053,878 -> 5,095,024 of 5,242,880 (147,856 left); desktop 6,180,145 -> 6,221,291 of 8,388,608 (`03-budget-before.log`, `80-budgets.log`) |
| `content report` | "56 clips, 112 plays, ... 141127 bytes"; "81 abilities play a marked clip, 0 outside x0.33..x3" (`80-content-report.log`) |
| `cargo test -p gm-model -p gm-content -p gm-tools --locked` | first run: gm-model 78 passed, gm-content 28 + 2 passed, **gm-tools 92 passed, 1 failed** ("Colossus round_cut frame 7: feet at 8.643979", `80-tests.log`); after `round_cut` joined the floor test's list (its hop): **gm-tools 93 passed** (`81-tests-gm-tools.log`) |
| `cargo fmt --all -- --check` | exit 0 (`80-fmt.log`) |
| `cargo clippy -p gm-tools --all-targets --locked -- -D warnings -D clippy::ignore_without_reason` | exit 0 (`80-clippy.log`) |
| The clips built twice | two fresh Blender bakes (`final-bake-1`, `-2`): the same sha256 for all 17, and the same as the tuning bakes (`72-sha-final-bake-{1,2}.txt`) |
| `git status` after the commit | clean |
| Contacts on the committed clips | 13 of 17 none; `bash_drawn`, `guard_broken`, `reload_musket` one marginal frame each; `get_up` four (`90-clash-committed.txt`) |

Not run: the whole test suite (not allowed by the brief), a stage or online run, any sound.
The client is the worktree's release build of 22:29 (11,843,968 bytes); no code changed, so the
native client and both browser builds gain 0 bytes (not measured: no build of them was needed).

## 9. Rejected, surprises, hand-over

**Rejected**: the draft's keyed offsets (a step with no leg IK slides both feet); keying the
shared `slash` and `smash` (they play every blade's blow, the drill and the hammers' slam, most
without a shield: his own copies instead); `get_up`'s first frame with the fall's arms (it put the
shield into his thigh); a `reload` row by the hold `gun` (it would play the musket's reload for the
crossbow and the pistol); the draft's `stagger` / `shield` row (never chosen); the muzzle-high
reload (out of his reach).

**Surprises**: the library's free left arm is what wrecks every library blow on a shield bearer;
Break Armor's clip is a spin with a hop; the Backcut's recovery holds its crouch for half a second;
the draft's `get_up` began half risen; the `reload_musket` source is 1.67 s and the pipeline shortens
a cut silently; key times with two decimals land a tenth of a frame early; the clash test's ends
need the meshes' true extents.

**For the coders** (the hold, the flinch, the trail): read the tip and the shield from the pose each
frame (section 5's numbers are fallbacks); the Backcut's backhand crosses the arc in about one
frame (the ribbon's earlier samples carry it); `hit_heavy` and `shield_jolt` are made of deltas
from their first frames (for `over`); `shield_jolt` must be laid over the guard's clip, not the
procedural guard (today's `over`); `get_up` meets the fall within 1 u at the hips and head but its
arms differ (fade over it); `shot_kick` and `wave_cut` need `after`; `reload_musket` needs the stretch
to the reload and a musket-only selection.

**For whoever specifies the next body's clips**: measure on the body's own `.gmm` with the props'
built meshes (`a7_fk.py`, `a7_clash.py`); a library blow keeps the library's free arm, so a body that
holds something in its other hand needs that arm keyed (`a7_pass.py`); key times on frames; a
keyed bone is the keys' in every frame, so key it from the clip's own rotations; look at the
clip's tail against the recovery the ability shows (`a7_ends.py`); and the first drawn frame of a
wind-up is 14 % of the way (the fade), whatever the clip.
