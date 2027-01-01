# The Sorceress's five clips as built (A5, team Abilities, designer seat, 2026-12-24)

What package A5 committed (`25c5b771` on `skills/sorceress-clips`, worktree
`the checkout-abilities-art`, over `origin/main` `7222bbef`), what was
seen on her body in the game's own renderer, what each row became and why, where every anchor
of SORCERESS-KIT.md now is, and what could not be made to hold. The rows of record are
`assets/content/anims.toml` in that commit; `clips.toml` beside this page is brought up to them.

Every number here comes from a script in this folder, run on the committed files:

| Script | What it does | Output |
|---|---|---|
| `a5_fk.py` | her posed skin's points: her model's own pivots (`sorceress.gmm`), the staff's built mesh (`staff.gmm`), the client's `prop_attach` | (printed) |
| `a5_clash.py` | her skinned mesh (all 8,097 vertices, 8,465 triangles) against the staff's own volume, every frame | (printed) |
| `a5_solve.py` | the right arm's keys searched on her skeleton: a target for the staff's head, a forward elbow, small twists, clearance | `~/.cache/gamengine/art-work/A5/solve-*.json` |
| `a5_measure.py` | the anchors, the head and feet, the joints, how each clip meets the idle | `a5_measure.txt` |
| `a5_plans.py`, `a5_shots.py`, `a5_sheets.py`, `a5_build_sheets.py` | the headless captures (one offline run of `gm-client` a moment) and the contact sheets | `captures/A5/` |

## 1. What was looked at, and how

- **Her body, her staff, the game's renderer.** `gm-client --offline --headless --size
  1920x1080` (the release build of the worktree, 11,424,144 bytes, built once), the crowd of
  one member wearing her bundled model (`--crowd-dir` holding `sorceress.gmm` alone), holding
  the staff (`--prop staff`; none for Ember Flick), playing the cast (`--crowd-state cast,0`)
  with each ability's own times and key (`--crowd-act W,0,R,KEY`). The arena, its north half,
  in the sun; GTX 1070 Ti, Vulkan. No window, no sound (`headless::run` opens no mixer).
- **The cameras.** Headless cannot pitch, so each camera is level at its own place:
  - Action: exactly the client's (`third_person_camera` at pitch 0): 110 u behind her eye
    along her look, 24 u right, 12 u up;
  - Classic: the client's (`orbit_camera`, 240, pitch 20) is 225.5 u behind and 196 u over
    her feet, seeing her centre 37 deg from above in a frame pitched 20 deg down; a level frame
    cannot hold her at 37 deg, so these are 200 u behind and 139.4 u up, her centre 30 deg
    under the eye, her whole body in the frame;
  - Front: 110 u before her at her eye's height (46), as another player sees her;
  - and, to judge joints and contacts, four close cameras at 75 u (front, three-quarter,
    her right, behind) and 48 u at the hand; and 10 m and 30 m, before and behind, level.
- **The eye's height** had to be found: the offline start settles only 8 ticks
  (`Sim::advance(.., 2.0)` is capped at `MAX_STEPS_PER_FRAME` = 8), so an eye started in the
  air stays 7.03 u under its start; `a5_shots.py` starts on the floor (eye 46) or in the air
  with that fall counted. Proof: the measured staff head, feet and joints projected onto the
  frames land on the drawn ones (`diag2/check-*.png`).
- **The moments.** The animator's stance clock is one frame ahead of the crowd's
  (`N = 60 t + 59` frames for a stance `t` old); the bench's sway of the camera's yaw,
  22 sin(0.7 N / 60) deg, is taken off the start's yaw. Times: Firebolt and Flame Burst 13
  ticks at 64 Hz (203.1 ms) and 4 at 20 Hz (200 ms); the Fireball and the Seal 26 and 8
  (406.2, 400 ms); Ember Flick 7 and 2 (109.4, 100 ms); Quickening one tick (15.6, 50 ms).
  A projectile's and an area's script ends at its step, so the CAST stance ends at the strike
  and the client fades 0.12 s to the idle: what follows a strike is not seen today. The tails
  are shown as `after` would play them by a stance held to the clip's end (marked "not today").

## 2. The anchors, against SORCERESS-KIT.md (step 4 of the brief)

Her feet frame (+X forward, +Y left, +Z up, units), on her posed skin. The staff's `HEAD` is
the head centre of its built mesh, (22.9, -7.9, 0) in prop space (the kit took the first
agent's (24, -8, 0), 1.1 u off); `SPAWN` is the zone's, (16, -4, 44).

| Anchor (the kit's section) | The kit | As built | Off | For whoever builds the effects |
|---|---|---|---|---|
| Firebolt strike, `HEAD` on `SPAWN` (1.1) | (16.0, -4.0, 44.0) | (15.8, -4.2, 44.0) | 0.3 | holds; the release flash and the bolt start where the glow is |
| Firebolt start, `HEAD` (1.1) | (6.0, -11.9, 52.0) | (2.9, -10.1, 52.8) | 3.7 | the glow begins here, beside her right shoulder |
| Firebolt strike, `PALM_L` (1.1) | (24.8, 5.5, 46.3) | (18.6, 3.6, 46.7) | 6.5 | her arm is shorter than the mannequin's: the free hand's glint here |
| Firebolt 0.46 s, `HEAD` (1.1) | (15.7, -5.4, 42.6) | (12.1, -7.0, 49.0) | 7.5 | the follow-through now rises back to the idle's hold by 1.10 s (seen with `after` only) |
| Flame Burst start, `HEAD` (1.2) | (4.0, -13.0, 61.9) | (4.7, -8.7, 63.1) | 4.5 | high over the right shoulder |
| Flame Burst strike, `HEAD` (1.2) | (23.7, -6.2, 39.1) | (24.0, -2.4, 41.4) | 4.4 | level ahead at chest height, 3.8 u nearer her centre line |
| Flame Burst 0.40 s, `HEAD` (1.2) | (21.0, -4.9, 38.1) | (20.7, -2.8, 41.4) | 3.9 | |
| Fireball and Seal high, `HEAD` at 0.30 s (1.5, 1.6) | (4.6, -12.8, 61.6) | (4.8, -8.3, 62.6) | 4.6 | the gathering is centred here at the top of the raise |
| Fireball and Seal strike, `HEAD` on `SPAWN` (1.5) | (16.0, -4.0, 44.0) | (15.8, -4.3, 44.0) | 0.3 | holds (the bolt's strike) |
| Fireball and Seal strike, `PALM_L` (1.5) | (24.8, 5.5, 46.3) | (18.6, 3.6, 46.7) | 6.5 | as Firebolt's |
| Ember Flick strike, `PALM_R` (1.7) | (24.8, -5.5, 46.3) | (18.6, -3.6, 46.7) | 6.5 | 3.7 u from `SPAWN` (the kit: 9.4) |
| Quickening 0.24 s, `HEAD` (1.4) | (10.6, -15.8, 66.0) | (6.0, -8.4, 71.4) | 10.3 | no effect of the kit is placed by it (the ring and the lines are at her feet) |
| Quickening 0.24 s, `PALM_L` (1.4) | (17.4, 8.2, 55.4) | (8.2, 7.2, 59.6) | 10.2 | the same |
| The fallback when no pose is drawn (0.3): `HEAD` = `SPAWN` | (16.0, -4.0, 44.0) | (15.8, -4.2, 44.0) | 0.3 | holds |
| The fallback (0.3): `PALM_L` | (25.0, 6.0, 46.0) | (18.6, 3.6, 46.7) | 6.8 | take (18.6, 3.6, 46.7) |

Seen through the cameras at the strike (from the final strike shots): from the front the
staff's head is 15.5 u nearer the onlooker than her head, beside her face; **from Action's
camera** it is behind her head and 55 px from its centre (her head 31 px across its half,
the orb 36 px): its inner third is hidden; **from Classic's** it is 13 px from her head's
centre (18 px across its half): behind her head, only the orb's rim shows. This is where
`SPAWN` is, not the clip: any glow or flash on `SPAWN` will, from her own Action and Classic
cameras, show round her head rather than before it (the halo's 6 to 12 u is larger than her
head, so it will show as a rim).

## 3. The rows: what was written, what the pipeline did, what each became and why

**Baked as written first** (18:20, `bake1`): `scripts/art/clips.py` took all five; `gm-tools
content check` refused the play rows' `after = true` ("unknown field `after`", log
`~/.cache/gamengine/logs/A5/check-with-after.log`); `after` was taken off; the bundle built.

**What the rows as written did on her body** (`diag2/`, `before-after-close.png`,
`a5_clash.py`):

- Her skeleton is not the caster mannequin's that `fk_check.py` used: her shoulder is 4.7 u
  off her centre line (the mannequin's 8.1), her arm 16.7 u to `prop_r` (19.6), her hips
  30.4 u (29.1). So on her the strike of `staff_bolt` put the staff's head 4.3 u from `SPAWN`
  (the A4 check: 0.2), and the library's left palm thrust ends 5 u from `SPAWN`, where the
  orb is: **the orb sat in her left forearm and hand** at and after the strikes of
  `staff_bolt` and `staff_cast` (up to 257 of her vertices inside it).
- `staff_cast`'s first key put **the orb in her face and hair** for its first 0.13 s.
- **The staff's foot passed through her right thigh** in both tails (`staff_bolt` 0.40 to
  0.47, `staff_cast` 1.00 to 1.27).
- `quicken` keyed her legs to `ry(0)`, **the bind pose's straight legs**, at every key: her
  idle stance (feet apart, the weight on one leg) snapped to straight legs together at both
  ends; its 1.6 u dip did not read at any distance.
- The wrists held (close views at 48 u, `wrist1/`): the hand is the base mesh's open hand
  without finger bones, the staff across its palm at `prop_r` as in her idle; but the keyed
  twists (`hand_r ry(60)`, `ry(75)`) were three times the library's own (0 to 23 deg), and the
  elbows straight (1 to 3 deg).
- The three staff clips were told apart, and every cast was told from the idle.

**What each row became** (all keys solved on her skeleton by `a5_solve.py`, then checked
frame by frame by `a5_clash.py` and on the captures):

| Clip | Changed | Why |
|---|---|---|
| `staff_bolt` | the three keys re-solved: the strike `rz(4.2) ry(-15.5) rx(73)` / `ry(22) rz(25.8)` / `ry(15) rz(-10.5) rx(-15)`; a key at 0.27 s; `cut` from [0.37, 0.83] to [0.37, 1.47] with return keys at 0.73, 0.93, 1.03 and the idle's own right arm at 1.10 | the head on `SPAWN` on her body (0.3 u), 8.5 u clear of the left palm; the elbow bent 24 to 43 deg, the wrist twist 16 deg (was 60); the tail is the library's lowering, so the clip's end is the idle (every bone within 13 deg) instead of the arm 96 deg out |
| `staff_burst` | the keys re-solved (the same places), the same `cut` and return keys | the elbow bent forward 5 to 11 deg (was 0 to 2), the wrist twist 51 deg (was 75); the end meets the idle |
| `staff_cast` | the first and last keys are the idle's own right arm; a key at 0.12 s takes the staff out to the right and up; the strike is the bolt's; hold keys at 0.67 and 0.77; return keys at 1.10, 1.30, 1.40 | the raise passes outside her head (was through it); the hold clear of the left palm; the return clear of her thigh; no fade jump in or out of the idle |
| `bolt_r` | `cut` to [0.37, 1.47] | its end is the library's lowering, as the staff bolt's |
| `quicken` | every key rebuilt from the idle's own pose: the arms and legs at 0.00 and 0.45 are the idle clip's rotations written out; the dip at 0.10 is leg IK (the hips 4 u down, each ankle and foot where the idle's stand, the knees forward); the spring at 0.24 the idle's legs with the heels up 10 deg and the body 0.7 u up; the right arm out at 0.05 and 0.10 | no snap of her stance; a dip that reads (the head 4.0 u down, the knees bent 63 to 66 deg) where 1.6 u did not; the staff clear of her bent thigh |

**The play rows** (none needs `after`):

| Row | As written | As built | Why |
|---|---|---|---|
| `cast`, `hold = "staff"`: `staff_bolt`, `staff_cast` | with `after` | without it | the field does not exist yet |
| `cast`, `ability = "flame_burst"`: `staff_burst` | the same | and three rows more: `chill_wave`, `static`, `gust` | the brief's table: "Flame Burst and the staff's other cones" |
| `cast`, `hold = "empty"`: `bolt_r` | alone | beside `cast`, `hold = "empty"`: `cast` | a hold's rows replace the rows for any hold, so alone it made every empty-handed long cast a flick played at x0.49 (`after1-content-report.txt`); with `cast` beside it, a long spell keeps the long raise as today |
| `cast`, `ability = "haste"`: `quicken` | with `after` | without it | honoured today: in its one tick it shows the gesture's first frame (the idle's pose) and fades back, where without the row a staff's one-tick cast jumps toward `staff_bolt`'s strike |

`content report` after (`~/.cache/gamengine/logs/A5/after2-content-report.txt`): 81
abilities play a marked clip, none outside x0.33 to x3; with a staff Firebolt plays
`staff_bolt` at x0.98 (64 Hz; x1.00 at 20 Hz), the Fireball and the Seal `staff_cast` at x1.39
(x1.42), Flame Burst `staff_burst` at x0.98 (x1.00), Ember Flick `bolt_r` at x1.83 (x2.00).

## 4. Measured on the committed clips (`a5_measure.txt`)

- **Head and feet.** The four casts keep the head within 0.1 u of her standing idle's and
  the feet within 0.67 to 0.76 u of where they start (the library's own step); Quickening's
  head goes 4.0 u down (its dip) and 0.7 u up (its spring). The lowest foot or toe pivot stays
  0.3 to 0.4 u over the floor; Quickening's right toe pivot goes 0.1 to 0.2 u under it between
  its keys (0.03 s, 0.17 s), where the eased knees do not hold the foot exactly; at the keys
  the feet stand where the idle's do.
- **Joints.** The elbow bends forward in every frame of every staff clip (2 to 48 deg); the
  wrist twists at most 16 deg (`staff_bolt`, `staff_cast`), 51 (`staff_burst`), 34
  (`bolt_r`, the library's own arm mirrored: its forearm twist of 71 deg is the library's
  palm-out thrust); the wrist bends at most 60 deg (Quickening's top, the A4 key kept).
- **Meeting the idle.** Today, every cast ends at its strike and fades 0.12 s to the idle:
  the staff's head travels 11.4 u (Firebolt, Fireball, Seal), 19.5 (Flame Burst). With
  `after`, the clips' last frames: `staff_bolt`, `staff_burst`, `staff_cast` within 13 deg of
  the idle in every bone (the 13 is the idle clip's own inward turn of the upper arms),
  `quicken` within 7; `bolt_r` ends in the library's stance mirrored: the legs 30 and the
  torso 22 deg from the idle's, as `zap` does today.
- **Contacts.** No frame of any clip puts the staff into her beyond what her own idle does
  (the fist resting on her right thigh, the orb touching her hair), and that only in the
  frames where a clip begins or ends on the idle's hold.

## 5. What waits for `after` (the coder's clips package), and what it shows until then

| Moment | With `after` (the row's `after = true`) | Today |
|---|---|---|
| The follow-through of Firebolt, Flame Burst, the Fireball and the Seal | the clip's tail at its own speed: the staff held, then lowered with the library's arms to the idle's hold (0.9 s) | the strike pose, then a 0.12 s fade to the idle: the left arm drops 99 deg and the staff's head travels 11 to 20 u in it |
| Ember Flick's follow-through | the palm held, then lowered (0.9 s) | the same fade from the strike |
| Quickening's gesture after its single tick | the 0.47 s gesture: dip, spring, back | one tick of the gesture's first frame (the idle's own pose) and the fade: nothing seen. The status's brightening and the ring carry it |
| The riposte after a met parry | `slash` from its strike, as SORCERESS-KIT.md 1.3 says | no clip: the riposte's crescent and no motion (no stance carries it, zone.rs 2246-2262) |

Each of the four rows that will take `after = true` is marked in `clips.toml`.

## 6. What could not be made to hold

- **"Told from an idle stance in the first frame it is drawn."** No clip is: the animator
  fades into a stance over 0.12 s (`anim::FADE_SECS`), so the first drawn frame is 95 % the
  idle for every clip of the set. Each cast is told by 0.05 s at 10 m (the arm) and by
  0.10 s at 30 m (the green orb moving), from the front and from behind
  (`far-10m-30m-front-behind.png`). A shorter fade into CAST is animator code.
- **The strike's glow from her own cameras**: behind her head from Classic's, partly behind
  it from Action's (section 2). The clip holds the kit's anchor; moving the anchor off
  `SPAWN` would part the glow from where the bolt leaves.
- **Ember Flick's stance**: the library's mirrored, as `zap`'s (section 4).
- **Quickening's anchors** are 10 u from the kit's (unused by its effects).
- **The Classic camera** was looked at 30 deg from above, not its own 37 (section 1).
- **First Person** draws none of the five: no body, and the staff view model moves only for a
  blow's stances and kicks on a launch (`app/online.rs` 2570-2585). What it shows: Firebolt
  and the Fireball, the staff still through the cast and the launch's kick at the release;
  the Seal, the staff still (an area: no kick); Quickening, nothing; Ember Flick, no view
  model at all (an empty hand draws none); Flame Burst is not in her First Person kit.
- **A test the package needs changed and does not change**: `gm-tools`
  `the_official_set_reads_back_and_the_starters_blows_have_clips`
  (`crates/gm-tools/src/clips.rs`) pins the 35 clips' keys in order and that Firebolt and
  Flame Burst with a staff play `bolt`. It fails on this commit. The patch is
  `A5-gm-tools-test.patch` beside this page (the five keys after `zap`; Firebolt `staff_bolt`,
  Flame Burst `staff_burst`, and six more pins of the new rows); with it, in a copy made by
  `git archive` outside the worktree, all 74 `gm-tools` tests pass.

## 7. To do it again

```
source gamengine-teams/env.sh
cd the checkout-abilities-art
GM_ART_WORK=~/.cache/gamengine/art-work/A5/final-bake-1 python3 scripts/art/clips.py staff_bolt staff_burst staff_cast bolt_r quicken
./target/debug/gm-tools content build
cd docs/abilities/sorceress
python3 -I a5_clash.py ROOT staff_bolt staff_burst staff_cast bolt_r quicken idle
python3 -I a5_measure.py ROOT > a5_measure.txt
python3 -I a5_plans.py sheets PLAN.json; python3 -I a5_shots.py ROOT DIR PLAN.json
python3 -I a5_build_sheets.py ROOT DIR gamengine-teams/captures/A5
```

While tuning a key: `GM_CLIPS_REUSE=1` with the kept work directory (seconds a bake), and
**rebuild the bundle before looking**: the client plays `assets/built/content/clips.gmk`, not
the `.gmk` sources (one round of captures was lost to that).

## 8. For the merge

`origin/main` moved on meanwhile and took content version 55 itself (`d38f0687`, materials'
notes taken out of `items.toml`): on the integration branch this package's version is the next
number (56) and the bundle is rebuilt there; `clips.gmk`, `anims.toml`, the animator, her
model and the staff are not touched by those commits. The gm-tools test patch
(`A5-gm-tools-test.patch`) goes in with it, or the test fails.

## 9. Frost Breath's own clip, `staff_breath` (2026-12-27, package FB-POSE)

The owner, 2026-12-27: "character turns towards target, stands in casting pose (the pose will
be 2 hands forward - in front of char, both hands holding onto weapon, shoulder width apart),
that's wind up, then cast". Until then Frost Breath played `staff_burst`, one hand's sweep;
since 2026-12-28 all six second moves of the staff play `staff_breath`, by rows of the
same form, and `staff_burst` is played by none.

**The row and the clip** (`assets/content/anims.toml`; `clips.toml` beside this page is
brought up to them):

| What | As built | Why |
|---|---|---|
| `staff_breath` | keyed on `ual1:Idle_Loop`, `cut = [0.0, 2.4]`, `strike = 0.40`; 29 keys of the chest, neck, head and both arms; 73 frames, 9,648 bytes | the library has no clip of a staff held out in both hands; what it has no clip for is keyed on its idle (MODELS.md 9.1) |
| the wind-up, 0.00 to 0.40 | from the carry the staff is drawn in across beside the chest (0.13, 0.26), then put out level before the chest (0.40): the arms out, the shoulders squared (the idle's 13 deg turn of the chest taken out), the trunk leaning 25 to 26 deg (the idle's own is 16) | "that's wind up": the pose is reached as the wind-up ends, whatever the row's wind-up is (the animator stretches [0, strike) over it) |
| the release, 0.40 to 0.62 | a push: at 0.48 the staff is about 1 u further out than in the held pose and the trunk at 29 deg; the held pose from 0.62 | the breath leaves at the push |
| the hold, 0.62 to the end | two poses turn about every 0.06 to 0.10 s, 0.1 u apart at the fist, 0.6 u at the staff's head, the trunk 0.4 deg: a tremble; the clip's last frame is the hold | a cast's stance lasts as long as its script and plays on from the strike at the clip's own speed, then stays on the last frame: the hold fits any script (1.8 s of it are keyed) |
| the return | not keyed: when the stance ends the animator lets the pose go into the idle or the stride over 0.26 s (`anim::RETURN_SECS`, new; a stance's common fade is 0.12 s), the second hand leaving the haft within 0.12 s | a cast has no recovery stance; the staff's head travels a quarter turn, which 0.12 s made a snap |
| `[[play]] state = "cast"`, `ability = "chill_wave"`, `clip = "staff_breath"`, `two = "over"` | the row's new field `two`: what the right hand holds is held in both for as long as the row plays; the second hand is brought to the haft on each body's own arms by the grips' solver (`grip::second_hand`), the hands apart as carried (`[hold.staff] second`: `apart = 1.0` of the body's own shoulder breadth, no further than the prop's 15 u), both palms over the haft | "both hands holding onto weapon, shoulder width apart". A staff's `two` list has no `cast` (its other casts are one hand's), so the row says it; with the hold's own `palm = "under"` the left fingers stood up before the haft, so the row says `over` |

The right arm's keys are solved on the Sorceress by the grips' own solver (a stance written
for the pose: the fist 0.86 of an arm's length before the right shoulder and 0.13 under it,
the haft pointing to the body's left, 3.4 deg up). The same rotations lay the staff the same
way on every body; the left arm's keys are where the second hand's solve has it on her, and
are what an empty left hand shows.

**Measured** (the bundle of content version 88, over main `1c7d523a`: the weapon's paths of the blows and the resting pose merged in, every body of it with two arms, both staffs,
standing and at 174 u/s, 60 frames a second; `crates/gm-model/tests/held_in_two.rs` holds
each line):

- **Hands.** The second palm within 3 cm of its point on the haft in every frame from a
  fade's length into the cast; from the strike on the hands a shoulder's breadth apart, both
  palms over the haft, the haft across (its way within 26 deg of the body's left) and level
  (under 18 deg). `gm-tools content grips --count-only`, Frost Breath's rows with a staff on
  the 12 bodies (26 frames each at the row's times of that day): 0 frames in the head, 0 in
  the trunk, 0 right hand off, 0 left hand off; the left palm 0.9 cm from the haft's middle
  at worst (Sorceress 0.6, Brute 0.1, Whelp 0.1). With a wind-up of 0.4 s, 0.5 s after it
  and 0.4 s of the return (78 frames, standing and walking; Sorceress, Brute, Whelp): the
  same zeros. The staff's totals are 0, 0, 0, 0, its ceilings: the count asks for the left
  hand in a `two` row's beat as it does on a path that says so (`World::asked`).
- **Joints.** Both elbows bend forward in every frame (18 to 66 deg the right, 47 to 86
  the left; none inside out); a wrist twists 52 deg at most (the Warden's left; the right
  36) and bends 48 at most.
- **Where it is**, the held pose in the body's frame (forward, left, up; units of 32 to a
  metre; the staff's head points to the body's left):

  | Body | right fist on the haft | left hand on the haft | between the hands | the staff's middle | its head end | its foot |
  |---|---|---|---|---|---|---|
  | Sorceress | 14.6, -4.5, 40.8 | 14.6, 4.9, 41.4 | 14.6, 0.2, 41.1 | 14.6, 5.4, 41.5 | 14.6, 26.0, 42.7 | 14.6, -15.3, 40.2 |
  | Brute | 18.8, -8.4, 43.2 | 18.8, 6.6, 44.1 | 18.8, -0.9, 43.6 | 18.8, 1.5, 43.8 | 18.8, 22.2, 45.1 | 18.8, -19.1, 42.5 |
  | Whelp | 12.5, -5.3, 33.9 | 12.5, 5.3, 34.6 | 12.5, 0.0, 34.2 | 12.5, 4.6, 34.5 | 12.5, 25.3, 35.8 | 12.5, -16.0, 33.2 |

  At the push (0.48) all of it is 1.1 (Sorceress), 1.5 (Brute), 0.9 (Whelp) further
  forward and 0.2 to 0.3 higher. Their shoulders are 44.3, 47.8 and 37.5 up.
- **Times.** `content report`: Frost Breath plays `staff_breath` with its wind-up at x2.56
  at the row's 150 ms of that day (x1.0 at 400 ms; the test's band is x0.33 to x3).
- **The bake** is repeatable: `scripts/art/clips.py staff_breath` in a fresh work directory
  wrote the committed file byte for byte. `scripts/art/clips.py` is unchanged.

**Looked at** in the game's renderer (`gm-client --offline --headless --size 1920x1080`, the
arena; `--crowd-state cast,0 --crowd-act 0.4,0,0.5,chill_wave --crowd-props staff`), the
Sorceress, the Brute and the Whelp from the front, their right side and behind, 0.38 s in
(the wind-up's end) and 0.75 s in (the breath); a strip of the Sorceress through the cast and
one through the return; and the three walking (`--crowd-state cast-walking`, new: a cast at
174 u/s, the pace `move_scale` 0.6 leaves a run). On all three the staff is across and level
before the chest, both hands over it, the arms out, the trunk leaning.

**What plays otherwise, and what does not hold:**

- **The legs.** The clip keys nothing under the chest. Standing, they are the idle's.
  Walking, the stride's legs run under the held upper body (the animator's `walks_under`),
  and the trunk's lean stays the clip's.
- **A wand** (no second point in its grip row): the row's clip with its keyed arms: the
  wand across in the right fist, the left hand open beside it. **Empty hands**: both arms
  out, the palms open and down. Neither was changed.
- **The left fingers drape over the haft more than they wrap it**: the second hand closes
  to the prop row's `radius2 = 1.5` wherever it holds, and the bare shaft measures about
  1.08 u (the Brute's left hand, 15 u up, is on bare shaft; the Sorceress's, 9.4 u up, on
  the collar's rim). The row is the grips' (`grips.toml`), not this package's.
- **First Person** draws no body: nothing of the pose is seen there.
