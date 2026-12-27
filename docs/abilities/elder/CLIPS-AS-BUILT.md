# The Elder's clips as built (A9, team Abilities, designer seat, 2026-12-25)

Written while the work ran (2026-12-25 01:38 to 08:05 CET). The package is nine commits on
`skills/elder-clips` in `the checkout-abilities-art`, on `origin/main`
`b3dc4853` (section 8). Every number below comes from a script in this folder, run on the files
the pipeline wrote; the logs are in `logs/A9/`, the work files
(Blender samples, solved keys, captures) in `cache/art-work/A9/`, the
contact sheets in `gamengine-teams/captures/A9/`.

## 0. Working state (for whoever picks this up)

- **The rows' source of truth is `a9_spec.py`** (the clip rows without keys, the play rows, the
  hold) plus the solved keys in `~/.cache/gamengine/art-work/A9/solved/<clip>.json` (the row's
  `turn` and its keys, with the solver's log). `a9_write.py ROOT WORK [--only K,K]` writes them
  into the worktree's `assets/content/anims.toml`, always from the table the package began on
  (`WORK/anims-base.toml`, `git show <base>:assets/content/anims.toml`).
- **Solving**: `a9_keys.py ROOT WORK CLIP...` (the samples in `WORK/samples/ual1.json` and
  `ual1_rm.json`, sampled fresh by Blender at 01:53). `idle_focus` first: every other clip begins
  and ends on its arms. Each task solves the draft's SOLVE places on her skeleton (`a9_solve.py`),
  then an elbow pass (a frame whose eased elbow bends backwards or more than 30 degrees off its
  hinge gets a key of its own) and a clash pass (a frame where a prop meets her gets a key of its
  own), then writes the JSON.
- **Looking**: `a9_look.sh NAME CLIP,CLIP KIND...` writes, bakes from the kept samples
  (`GM_CLIPS_REUSE`, tuning only), builds a scratch bundle and captures with the worktree's release
  client through a scratch root (`../soldier/a7_farm.py`); `a9_plans.py` (the moments), `a9_shots.py`
  (one headless run a moment, three at a time), `a9_sheets.py` and `a9_more_sheets.py` (the sheets;
  `--frames` for every frame of each clip).
- **Checks on the baked files**: `a9_clash.py ROOT KEY... [--margin M] [--model BODY] [--no-wand]`
  (the book and the wand against her skinned mesh and each other, every frame), `a9_measure.py ROOT`
  (the targets reached, the clearances, the joints, the feet; `--anchors` the anchors at each strike;
  its output is `a9_measure.txt`).
- **Committing**: `a9_commit.sh ONLY NEW MSGFILE [PATH...]` writes the rows of the clips so far, the
  pin test and MODELS.md 9.1 (`a9_docs.py`, from `WORK/base-clips.rs` and `WORK/base-MODELS.md`),
  bakes the new clip fresh twice from Blender and compares the bytes, builds the bundle, runs
  `content check --built` and the clip tests, and commits. The nine commits were made that way twice:
  once on `ba794711` (the Soldier's clips merged), then again on `b3dc4853` after `main` moved (the
  hold-and-flinch package merged): the same clips, byte for byte. To bring the branch onto a newer
  `main` again: `git reset --hard origin/main`, save the three bases from it, re-run the nine
  commits with the messages in `a9_msg/1.txt` to `9.txt` (or rebase and rebuild the bundle on the
  conflicts).

## 1. What her body showed before (01:40, `main` 01c8fb99's clips on `ba794711`)

`a9_clash.py` on today's clips with the wand in her right hand and the book in her left (log
`logs/A9/` first runs; the numbers are her skinned vertices inside a prop at margin 0):

- **`idle`** (what a wand holder stands in): in all 76 frames the book's lower corner is in her left
  thigh (13 to 20 vertices, 1.1 u deep, its edges through the thigh's skin) **and the wand's tip is in
  her right thigh** (1 to 6 vertices, its centre line through the skin). The draft knew of the book,
  not of the wand.
- **`zap`** (every cast with a wand): the library's free arm holds the book behind her hip in every
  frame (its centre at x -10, `fk_zap_idle.txt`), and after the strike the wand's butt, 4.25 u of it
  behind the grip and in line with her forearm, grazes her own wrist (1 to 2 vertices at margin 0 at
  0.27 to 0.37 s, 4 to 27 within 0.4 u).
- **`bolt_r`** (Thorn Flick): the book behind her hip, as in `zap`; nothing meets her.
- **The stride** (`walk`, `jog`, `sprint`): neither prop meets her in any frame. So the draft's
  `carry = true` on the wand's idle row is not needed for clearance (section 6).

The draft's rows were not baked as written: every key of theirs is a SOLVE place, which the
pipeline refuses (A7 met the same: "clips: `SOLVE` is not rx(..), ry(..) or rz(..)").

## 2. What was done about it

- **Every arm that holds something is keyed in every clip**, solved on her own skeleton
  (`a9_solve.py`: coordinate descent on a turn of each of the arm's three bones at one frame of
  the row's own bake) for the draft's targets: the wand's tip and its way, the book's centre, its
  cover's normal and the way to its far edge; with the props kept out of her (her skinned vertices
  inside the prop grown by 1 u, the prop's lines crossing her triangles, the arm's own skin, the
  wand in the book), the elbow a forward hinge, the wrist within 50 degrees of twist and 60 of
  bend, and the least change from the start.
- **The carried idle first** (`idle_focus`): a constant `turn` of each upper arm and wrist, so the
  library's breath is kept, found over every fifth frame of the loop: each upper arm hangs 10
  degrees less far in than everybody's `idle` (whose 13 degrees in were the director's), the wrists
  turned 1 to 5 degrees. Every other clip's first and last keys are solved to hold the book and the
  wand where `idle_focus` holds them at its first frame, so the fades in and out move them little.
- **The torso's leans** (`field_plant`, `field_raise`) are the clip's own chest and spine times a
  turn, never a bone set to the bind pose (the draft's `chest = "ry(-4)"` would have been).
- **The legs of the guard** by A5's leg IK (`a9_keys.py` `dip`): the hips 2 u down and 0.5 u back,
  the thighs, shins and feet turned so that each foot stays where the idle puts it (moved under
  0.001 u).
- **After the keys**, every frame is checked: an elbow bent backwards or more than 30 degrees off its
  hinge, or a prop in her, gets a key of its own at that frame, solved to keep the prop where the
  eased path puts it (Purify needed eight such keys, Healing Spring five).
- **The wand's point** (`wand_zap`, `mend_lift`): `point = { on = "across", at = 0.20, to = [1.0,
  0.1, -0.1] }`, the wand a little in and down at the strike, so that its butt clears her wrist; the
  tip at the strike moves 1.5 u from `zap`'s, inside the 3 u the effects' fallback allows.
- **The guard is a guard clip, not a loop**: the animator raises a guard to its `strike` and then
  drifts to and fro inside `[strike, rest)` at half speed; a clip without marks is raised to its end
  and held still. `ward` is 0.63 s with `strike = 0.1333` (the book up) and `rest = 0.6333` (the book
  0.8 u higher): a sway of two seconds a cycle, as the draft asked of its loop.

## 3. The SOLVE places as built (`a9_measure.txt` 1; her feet frame, units)

| Clip, key | The draft's target | As built | Off |
|---|---|---|---|
| `idle_focus` 0.00, BOOK | (3.5, 7.5, 24.5), cover (0.3, 0.95, 0) | (3.3, 8.3, 23.4), cover (0.31, 0.92, 0.24) | 1.4 u |
| `wand_zap` 0.10 / 0.20 / 0.33, BOOK | (6, 8, 27) / (8, 8, 30) / (6, 8, 27) | (5.9, 7.8, 27.1) / (7.6, 7.6, 30.1) / (5.9, 7.9, 27.1) | 0.2 / 0.6 / 0.2 u |
| `wand_zap` 0.20, TIP | `zap`'s (28.5, -4.4, 41.9), within 3 u | (28.5, -3.2, 40.9) | 1.5 u |
| `mend_lift` 0.10 / 0.20, BOOK | (7, 7, 31) / (10, 6, 37), cover (0.95, 0.2, 0.2), far edge up | (7.6, 7.1, 30.4) / (9.2, 5.3, 38.3), cover (0.79, 0.47, -0.38), far edge (0.45, -0.03, 0.89) | 0.9 / 1.6 u; the book 27 deg off upright |
| `purify_wash` 0.07, BOOK / TIP | (6, 5, 31) / (8, -4, 34) | (7.1, 5.1, 30.2) / (8.0, -3.9, 34.4) | 1.4 / 0.4 u |
| `purify_wash` 0.13, BOOK / TIP | (9, 3, 36), cover (1, 0, 0) / (9, 1, 40) at the far edge | (10.6, 2.5, 36.7), far edge 47 deg off upright / (10.5, -0.9, 39.5), 0.6 u from the book | 1.8 / 2.5 u |
| `purify_wash` 0.27, BOOK / TIP | (6, 14, 30), cover down / (12, -20, 26) | (5.5, 13.3, 30.3), cover (-0.05, 0.02, -1.00) / (11.5, -19.9, 26.1) | 0.9 / 0.5 u |
| `field_plant` 0.20 / 0.33 / 0.40, TIP | (2, -12, 58) / (22, -9, 44) / (20, -8, 28), 35 deg under level | (1.9, -12.6, 57.7) / (21.9, -9.0, 44.2) / (20.0, -8.0, 28.1), the wand (0.83, 0.05, -0.55): 33 deg under | 0.6 / 0.2 / 0.1 u |
| `field_raise` 0.13, TIP / BOOK | (10, -8, 50) / (9, 6, 36) | (10.7, -9.0, 49.7) / (9.6, 5.6, 35.8) | 1.3 / 0.7 u |
| `field_raise` 0.27, TIP / BOOK | (14, -6, 58) / (12, 5, 44), cover (1, 0, 0.1) | (14.1, -6.5, 58.4) / (10.0, 4.5, 44.2), cover (0.96, 0.04, -0.29), far edge 18 deg off upright | 0.7 / 2.1 u |
| `field_raise` 0.40, TIP / BOOK | (22, -5, 37) / as 0.27 | (22.2, -5.4, 37.1) / (10.9, 4.7, 44.5) | 0.4 / 1.2 u |
| `ward` 0.13, BOOK / TIP | (12, 4, 38), cover (1, 0, 0), far edge up / (6, -12, 24) | (11.6, 3.7, 38.3), cover (0.97, 0.15, -0.19), far edge 11 deg off upright / (6.2, -12.8, 23.5) | 0.6 / 1.0 u |
| `ward` 0.63 (the sway's top), BOOK | (12, 4, 38.8) | (11.8, 3.9, 39.1) | 0.4 u |
| `ward_jolt` 0.03, BOOK | the held book 3 u back toward her | 3 u back (solved for it from the held pose), the elbow bending 25 deg more | |
| `flick_focus`, every key, BOOK | `idle_focus`'s | within 1 u of it | |

The draft's reach check (A8 `reach_check.txt`) found every target within her arm; on her skeleton
every position was reached within 0.1 to 2.5 u. **What could not be reached is the book stood
straight up facing the front with the forearm across the chest** (Mend, Purify's gathered hands,
the guard): the book stands out of the hand along the fingers, so upright it needs the fingers up,
and with her short forearm before her chest that is a wrist bent back past 60 degrees. The solver's
compromise leans the book's top forward (27 degrees in Mend, 47 in Purify's gathered hands, 18 in
Healing Spring, 11 in the guard); from every camera it still reads as raised and facing out.

## 4. The anchors as built (`a9_measure.txt` 5; for the effects' recipes and their fallback, ELDER-KIT.md 0.4)

Read every frame from the pose (`prop_attach` times the wand's point, `prop_attach_left` times the book's);
these are for the fallback and for checking. The wand's TIP is (11.2, -0.7, 0) in the prop, the book's centre
(0, 2.86, 0), its cover's normal the prop's +Z, its far edge at (0, 6.24, 0).

| Clip | At | TIP | BOOK | BOOK_N (cover) | BOOK_UP (to its far edge) | PALM_R | PALM_L |
|---|---|---|---|---|---|---|---|
| `idle_focus` | first frame 0.00 s | (  5.4,  -6.6,  35.6) | (  3.3,   8.3,  23.4) | ( 0.31,  0.92,  0.24) | ( 0.63, -0.01, -0.77) | ( -1.1,  -8.8,  26.7) | (  1.5,   8.3,  25.6) |
| `wand_zap` | strike 0.20 s | ( 28.5,  -3.2,  40.9) | (  7.6,   7.6,  30.1) | ( 0.50,  0.86,  0.11) | ( 0.69, -0.31, -0.66) | ( 17.5,  -4.8,  42.5) | (  5.6,   8.5,  32.0) |
| `mend_lift` | strike 0.20 s | ( 28.5,  -3.2,  40.9) | (  9.2,   5.3,  38.3) | ( 0.79,  0.47, -0.38) | ( 0.45, -0.03,  0.89) | ( 17.5,  -4.8,  42.5) | (  7.9,   5.4,  35.7) |
| `purify_wash` | strike 0.27 s | ( 11.5, -19.9,  26.1) | (  5.5,  13.3,  30.4) | (-0.05,  0.02, -1.00) | ( 0.69,  0.72, -0.02) | (  2.7, -14.6,  30.5) | (  3.5,  11.3,  30.4) |
| `field_plant` | strike 0.40 s | ( 20.0,  -8.0,  28.1) | (  2.7,   7.9,  24.3) | ( 0.23,  0.93,  0.30) | ( 0.67,  0.07, -0.74) | ( 10.6,  -8.6,  34.2) | (  0.8,   7.7,  26.4) |
| `field_raise` | strike 0.40 s | ( 22.2,  -5.4,  37.1) | ( 10.9,   4.7,  44.5) | ( 0.96,  0.00, -0.29) | ( 0.28,  0.17,  0.95) | ( 12.1,  -8.6,  40.9) | ( 10.1,   4.3,  41.8) |
| `flick_focus` | strike 0.20 s | ( 12.9,   6.2,  43.3) | (  2.6,   7.6,  24.6) | ( 0.21,  0.93,  0.29) | ( 0.63,  0.10, -0.77) | ( 18.5,  -3.5,  42.5) | (  0.8,   7.3,  26.8) |
| `ward` | strike 0.13 s | (  6.2, -12.8,  23.5) | ( 11.6,   3.7,  38.3) | ( 0.97,  0.15, -0.19) | ( 0.20, -0.08,  0.98) | (  1.3, -16.7,  32.8) | ( 11.1,   4.0,  35.5) |
| `ward` | rest 0.63 s | (  6.5, -12.5,  23.6) | ( 11.8,   3.9,  39.1) | ( 0.99,  0.05, -0.12) | ( 0.12,  0.00,  0.99) | (  3.0, -14.1,  34.2) | ( 11.4,   3.9,  36.2) |
| `ward_jolt` | first frame 0.00 s | (  6.7, -12.8,  25.5) | ( 12.1,   3.7,  40.3) | ( 0.97,  0.15, -0.19) | ( 0.20, -0.08,  0.98) | (  1.8, -16.7,  34.8) | ( 11.6,   4.0,  37.5) |

- The kit's fallback (0.4) stands: `TIP` (28.5, -4.4, 41.9) is 1.5 u from `wand_zap`'s and `mend_lift`'s
  (28.5, -3.2, 40.9); `BOOK` (6, 9, 34) is 4 to 12 u from the casts' books (they differ by cast: that is
  the point); `PALM_R` = `TIP` less 11 along her facing gives (17.5, -4.4, 41.9), 1.0 u from the built
  (17.5, -4.8, 42.5).
- Thorn Flick is cast with the wand off: its glow and thorn are at `PALM_R` (18.5, -3.5, 42.5) at the strike.
- Purify's `TIP` at the strike is out by her right knee (11.5, -19.9, 26.1) and its `BOOK` out by her left
  hip (5.5, 13.3, 30.4), the cover facing down: the wash's anchors are her feet (the kit's), not these.
- `ward_jolt`'s own frames stand on the idle's legs, 2 u higher than the guard: it is to be laid over, so
  only its change from its first frame counts (the book 3 u back, the elbow 25 degrees more bent).

## 5. The play rows, and which moments wait for which code

**Written** (today's animator honours them; `content report`: "81 abilities play a marked clip, 0
outside x0.33..x3", log `45-content-report-all.log`):

| Row | Clip | Was | Stretch of the wind-up at 64 Hz / 20 Hz |
|---|---|---|---|
| `idle`, hold `wand` (new) | `idle_focus` | everybody's `idle` | (a loop on the client's clock) |
| `cast`, hold `wand` (changed in place) | `wand_zap` | `zap` | the Wand x1.60 / x1.33; any other cast with a wand and no row of its own by the nearest wind-up |
| `cast`, ability `mend` (new) | `mend_lift` | the wand's `zap` | x1.28 / x1.33 |
| `cast`, ability `purify` (new) | `purify_wash` | `zap` (with the wand) | x1.31 / x1.33 |
| `cast`, ability `briar` (new) | `field_plant` | `zap` | x1.28 / x1.33 |
| `cast`, ability `sanctuary` (new) | `field_raise` | `zap` | x1.28 / x1.33 |
| `cast`, ability `grass_blow` (new) | `flick_focus` | `bolt_r` (empty hands) | x1.83 / x2.00 |
| `guard`, hold `focus` (new, and the hold `focus = ["focus"]`) | `ward` | the procedural shield arm (the book edge on beside her shoulder) | raised at its own speed to 0.13 s, then drifting |

**Not written** (each needs code that is not there; the clip is in the set and judged):

| Moment | Waits for | What it shows until then |
|---|---|---|
| A blow taken on the book | `ward_jolt` laid over the guard's clip on a blocked blow (the Soldier's `shield_jolt`'s mechanism, his kit's #6, her kit's #11) | the book held still while the flash and the flecks say it |
| Each cast's follow-through (`wand_zap`, `mend_lift`, `purify_wash`, `field_plant`, `field_raise`, `flick_focus`) | `after` (AP13, in work on `skills/contact-and-after`): a cast's stance ends at its release | the 0.12 s fade from the strike into the idle, in which the wand arm swings out to her right and down (the fade's, as with `zap` today) |
| The lent Mender at ease out of a fight (a lent companion is sheathed: her hold is `empty`) | an idle chosen by the left hand's prop, or the book on her back when sheathed | everybody's `idle`, the book's corner 1.1 u in her thigh (a player Elder is never sheathed and plays `idle_focus`) |

- **`carry` left off the wand's idle row** (the draft had `carry = true`): in the walk, the jog and the
  sprint neither prop meets her (`a9_clash.py ROOT walk jog sprint --margin 0`: 0 of 41, 29 and 21
  frames), and carried she ran with her arms stiff at her sides (`captures/A9/idlefocus-carried-01h58.png`,
  the first look). The stride's own arms swing the book and the wand clear of her.
- **No `contact` mark**: her clips are casts and a guard; `contact` is a blow's bite (AP13). Her one blow,
  the knife, is everybody's and unchanged.
- **`zap` stays in the set without a row**, as `bash` does since the Soldier's package (15 frames,
  1,980 bytes raw): recommended to go with `bash` in a later package (it is named in LICENSES.md's
  table and HANDOVER.md 2.2, which this package was not given).
- **Who else plays these rows**: `wand_zap` every body that holds a wand (all eight checked: none
  meets the wand in any frame, `a9_clash.py --model BODY --no-book`); `mend_lift` anybody who casts
  Mend (the focus's second move, whatever the right hand holds); `purify_wash` every Elder's Purify
  (her body skill, whatever she holds: with a staff or a sword in hand the keyed right arm would carry
  that instead; not looked at); `flick_focus` every body's Thorn Flick (bare hands: a left hand with
  nothing in it hangs a little off the thigh).

## 6. Judged on the captures (`captures/A9/`, 1920x1080, the release client built on the branch)

Sheets: `<clip>-{action,classic,front,side}.png` (rows 64 Hz and 20 Hz as the game plays the cast: the
idle, the first drawn frame, the cast at quarters, the release framed in red with the wand's tip (red)
and the book's centre (yellow) ringed, the fade into the idle; a third row the follow-through at the
clip's own speed, what `after` will play); `frames-<clip>.png` (every frame of each clip at its own
speed, from the front left and from her right); `ward-*`, `wardjolt-*` (the jolt shown as a guard of
its own through a scratch table, so its first frames are hidden by the fade: section 7),
`idlefocus-*` (the loop and the stride), `strikes-all-*`, `first-frames-10m.png` and `-30m.png`,
`wand-<body>.png` and `wand-every-body.png`. Close-ups of every frame (arms and props at the frames'
own pixels): `~/.cache/gamengine/art-work/A9/final/zoom/`.

What is wrong, plainly, clip by clip:

- **All casts**: the right hand is open, as the library's palm-out cast is, and the wand sticks out
  of the palm: the rig has no fingers to close on it (so with every prop). After the release the
  0.12 s fade into the idle swings the wand arm out to her right and down (the fade's, as with `zap`
  today) until `after` plays the clip's own follow-through. The first drawn frame of a cast is 14 %
  of the way (the fade): at 10 m the casts are told from the idle from their second or third frame,
  the slow ones (Briar Patch, Healing Spring, Purify) by the third.
- **`wand_zap`, `mend_lift`**: during the wind-up the wand hangs down from the raised hand for two
  or three frames before it turns to point (the constant wrist turn of `point`, as in `zap`); the
  right wrist is bent back up to 93 degrees and twisted up to 103 at the strike, the library's palm
  out plus the point (`zap`'s own). Mend's book leans 27 degrees off upright.
- **`purify_wash`**: on the way to the gathered hands the book passes before her waist (frame 2) and
  the wand points straight down at her side for a frame on the way out (frame 6); the gathered book
  leans 47 degrees.
- **`field_plant`**: nothing seen wrong; the book's corner comes within 1.9 u of her thigh.
- **`field_raise`**: from the front and the front left the raised book hides her face for about 0.2 s
  (frames 7 to 10): the kit asked for the book before her face.
- **`flick_focus`**: nothing seen wrong (the wand is off: the sheets show the palm).
- **`ward`**: the wand is held out low at her right side, pointing down, more than "drawn back to her
  hip"; the open right hand again. The sway (0.8 u) is too small to see at 10 m (2 px).
- **`idle_focus`**: the arms hang a little further from her sides than everybody's (10 degrees); the
  wand at ease points up along her forearm (its fit in the hand), not down.
- **Every body with a wand** (`wand-every-body.png`): the empty left hand of a body without a book
  hangs where the book would be, a little forward of the hip; nothing meets anything.

## 7. The checks (`logs/A9/80-*.log`, 07:59 to 08:02 at load 2 to 5, on `6ed143bd` over `b3dc4853`)

| Check | Result |
|---|---|
| `scripts/check-budgets.sh` on main's bundle, then on the branch's | "325 assets, 14 lines of [art], 0 over budget" both; phone characters 5,108,340 -> 5,119,839 of 5,242,880 (123,041 left); desktop 6,234,614 -> 6,246,113 of 8,388,608 |
| `python3 scripts/art/build.py check` / `--self-test` | "art check: OK (20 sources, 20 people with 79 files, 25 props, the licences current)" / "self-test OK (7 faults, each caught)" |
| `cargo run -q -p gm-tools --locked -- content check --built assets/built/content` | "the committed bundle in assets/built/content is what the sources build" (also after each of the nine commits) |
| `gm-tools content report` | "clips.gmk: 65 clips, 119 plays, 10 holds of 25 props, 152626 bytes"; "81 abilities play a marked clip, 0 outside x0.33..x3" |
| `cargo test -p gm-model -p gm-content -p gm-tools --locked` | gm-content 36 passed 1 ignored, shield_block 2, gm-model 106, gm-tools 106: all passed (the clip tests also after each commit: 7 passed) |
| `cargo fmt --all -- --check`, `cargo clippy -p gm-tools --all-targets --locked -- -D warnings -D clippy::ignore_without_reason` | exit 0, exit 0 |
| Each new clip baked twice fresh from Blender | the same sha256 (`WORK/bake/<clip>-{1,2}/sha256.txt`), and the same bytes on `ba794711` and on `b3dc4853` |
| `a9_clash.py` on the committed clips | margin 0: no frame of any of the nine; margin 0.4: `wand_zap` and `mend_lift` 9 frames each (the wand's butt by her own wrist), the rest none (`60-`, `61-clash-committed-*.txt`) |
| `git status` after the checks; `git diff b3dc4853..HEAD` lines with the machine's user | clean; 0 |

Not run: the whole test suite (not asked), any stage or online run, any sound, First Person (read from
the code: the view model moves by stance whatever clip a body plays, so none of these clips shows there).
The jolt laid over the guard needs code; it was seen only as a guard of its own, so its 3 u knock falls
inside the guard's 0.12 s fade and does not show on its sheets.

## 8. The commits (on `b3dc4853`, local, not pushed)

`cc8e28d5` the idle, `8f93bddf` the Wand, `4d3b0074` Mend, `d22e632c` Purify, `491caf4a` Briar Patch,
`c700d9f4` Healing Spring, `a62ca5ed` Thorn Flick, `b0f65649` the guard and the hold, `6ed143bd` the jolt,
FEEL.md 9's entry and MODELS.md 9.1's bytes. Each: the rows, the clip, the bundle, the pin test and
MODELS.md 9.1's row. VERSION stays main's 62 (the orchestrator takes it at the merge).

## 9. Rejected, surprises, hand-over

**Rejected**: `carry` on the wand's idle (no prop meets her in the stride; carried she ran stiff);
the draft's guard loop (a guard clip needs marks); the book stood straight up with the forearm across
the chest (her wrist); a `model = "elder"` idle row for the sheathed idle (a player's look is not
named, so it reaches nobody); removing `zap` (LICENSES.md and HANDOVER.md name it, not this package's).

**Surprises**: the wand's tip in her right thigh at ease (the draft saw only the book); `zap`'s wand
butt against her own wrist; the stride never needed `carry`; the solver's first purify key bent the
elbow backwards between keys (fixed by the elbow pass); the draft's area casts end at their release
like the bolts, so their held follow-throughs are seen only with `after`.

**For the coders**: read `TIP`, `BOOK` and `PALM_R` from the pose every frame; the fallbacks are in
section 4 (`zap`'s `TIP` stands, 1.5 u off). `ward_jolt` is made of changes from its first frame, to
be laid over the guard's clip (not the procedural guard). `after` on the six casts will show their
follow-throughs as the sheets' third rows do. The lent Mender at ease out of a fight still stands the
book in her thigh (section 5).

**For the next body's designer**: measure on the body's own `.gmm` with both props (`a9_clash.py
--model`), check the idle and the stride before anything else, give a guard clip `strike` and `rest`,
key times on frames, and run an elbow pass after solving: two good keys can interpolate through a
backward elbow.
