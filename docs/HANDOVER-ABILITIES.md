# Abilities: clips, effects, feel and sounds. A handover (2026-12-27)

For whoever goes on with the abilities: every ability with a sound of its own, a proper
clip and an effect that shows what it is. The team that worked on this from 2026-12-24
stopped on 2026-12-27 and works on the world from here. This page holds what that team
knows and what cannot be read off the code quickly. The contracts stay where they are
and win over this page: `docs/FEEL.md` (the standard, its rules and its log of decisions
in section 9), `docs/LOOK.md` 13 (the effects; 13.14 the recipes), `docs/SOUND.md` (the
sets and the patches), `docs/MODELS.md` 9 and `docs/CONTENT.md` 7 (the clips),
`docs/CLIENT.md` 9.1 (the reel). The same state as data is `docs/handover-abilities.json`;
the team's working documents are in `docs/abilities/` (section 11).

**State of main on the day.** Everything the team finished and had reviewed is on `main`
with the thirteenth run of 2026-12-27 (pull request RUN13PR). The last piece came with that
run: the effects are content, drawn by recipes (the work of pull request 237). What is
not on `main` is five branches in two lines, all pushed (section 6): the first kit's own
effects, built and never checked; and three packages of the feel (a striker held at the
contact, First Person and Classic, the hand that keeps its weapon), reported and never
reviewed. Nobody of the team has anything open in these files.

**Nobody has played it.** Every judgement below was made from pictures, traces and sound
files by agents. The owner of the order has not yet held a blow in his hand or heard a
kit. The standard says feel is judged by people (`PLAN.md` 11.6): that judgement is still
to come, and it may send finished things back.

---

## 1. What was ordered

The order (2026-12-24, by the admin who ran this team) wants this: when a key is pressed
the body commits, the world answers, and the player can tell without reading a number what
he did and whether it landed. Somebody watching can tell a fire spell from a water one and
a heavy blow from a quick one, and has time to react. The reference for the feeling is how
vanilla World of Warcraft dresses an ability: a spell has five beats, each with a look and
a sound (the hands glow for as long as the cast lasts, a gesture of release, a missile
with a trail, an impact on the target, a mark that stays while an effect holds); a blow has
its own (each kind of weapon swings and sounds differently, a hit sounds unlike a miss, a
parry or a block, and the struck body flinches, harder under a heavy blow). The beats are
taken; every look and sound is made here.

It begins with **an audit table** kept in the repository, one row per ability (clip,
effect, sound on use, sound on hit, telegraph, status visual; today's state and the
target), closed body by body: the eight bodies' kits first, then the staff's elements,
then the creatures. **The standard every ability meets** has six points, and `docs/FEEL.md`
is their contract:

1. **Anticipation that reads.** A wind-up or a cast shows on the body and in the world from
   its first tick, inside the timing the server already has. Areas and cones show their
   true shape and reach before they land.
2. **One strike moment.** The clip's strike, the effect and the sound start on the server's
   strike tick, within one rendered frame of each other, held by a test on scripted
   sample streams.
3. **Confirmation.** A hit answers on its target in the frame the hit is known: flash,
   spark, number, a hit sound by damage kind, the authored hit-stop shown as a hold of the
   pose in the client's picture only, and a small camera impulse for heavy blows given and
   taken, with a setting to turn it off.
4. **Identity.** Each of the six elements and the three physical kinds has a colour, a
   shape language and a timbre, written once and used everywhere. Each of the twenty
   statuses can be seen on a body.
5. **Follow-through.** Recovery reads as recovery. A miss looks and sounds like a miss.
6. **The same in all three control styles**, in the native client and in both browser
   builds. First Person has no arms: the contract says what a blow or a cast shows there.

How it is built: sound and look are content (a row's `sound` key and `fx` key, both
checked by `gm-tools content check`); nothing new on the wire unless a proposal brings the
bytes and the reason; patches are synthesised and pinned by hash, the same bytes in both
builds; effects stay cheap triangles; clips come from the two CC0 libraries or are keyed
on the rig; no timing changes; nothing is bought.

It is done when: the audit table has no empty cell that is not marked "by design,
because"; the sync, loudness and clipping checks pass on a rendered fight of sixteen
bodies; `scripts/check-sound.sh`, `scripts/check-look.sh` and the fast lane are green; the
effects' frame cost has a number in `budgets.toml` and holds it; every ability has a
contact sheet of 1080p frames (wind-up, strike, impact) and a line in a reel script that
plays all of them in order for a person; and the owner has played it.

New abilities were ordered as **a catalogue first, a proposal and not rows**, built only
after a yes. Music was the order's third part: it is on `main` and is not this page's
subject (`docs/MUSIC.md`).

## 2. What is on main, and how to see each thing work

Thirteen pull requests of the abilities and six of the music and the air between
2026-12-24 and 2026-12-27, and the recipes with the thirteenth run. The keys (A1, AP3, ...)
are the packages' names in the working documents and in `docs/FEEL.md` 9.

| Package | Pull request | What it is | See it, prove it |
|---|---|---|---|
| AP3 | 203 | `docs/FEEL.md`, the standard as a contract; one strike moment (its section 3, rules 1 to 4) | `cargo test -p gm-client strike` (the strike test: 546 cases of another body, 42 of the own) |
| AP4 | 204 | a hit is shown on the blow that made it, once (rule 5); the own bolt's impact | the same run: `a_hit_is_shown_on_the_drawn_strike_once` (3,276 cases), `the_own_bolt_is_heard_where_its_drawn_flight_ends` (168) |
| RAF1 | 225 | seven faults of the first review fixed | `the_strike_holds_in_bad_weather` (4,368 cases in eight weathers) |
| AP2 | 205 | the effects' bench and the line `[look] max_fx_draw_ms` | 9.2 |
| AP1 | 208 | the reel: bursts of frames, a trace of every sound, script lines that wait on the game | 9.1 |
| A5, A7, A9 | 202, 229, 304 | the Sorceress's 5 clips, the Soldier's 16, the Elder's 9 | `gm-tools content look KEY --clip NAME --out x.png`; `docs/MODELS.md` 9.1 judges each |
| AP5 | 210 | sound sets are content: `assets/content/sounds.toml`, a row's `sound` key, checked and carried in the manifest | `gm-tools content check --built assets/built/content`; `gm-tools content report` prints every line |
| AP7a | 215 | the first two kits' seventeen patches, synthesised, pinned by hash; patches kept in 16 bits | `cargo test -p gm-client sound` (the patch hashes); `scripts/check-sound.sh` |
| AP6a | 231 | the Sorceress's nine rows sound by their own sets | a reel of her kit with `--sound-dump` and `--sound-trace` (9.1, `docs/abilities/sorceress/reel.ui`) |
| AP6b | 302 | the Soldier's fourteen rows; a block, a miss, a reload and a gunshot heard; a death heard once; a fight keeps a loudness ceiling; a word stamped with the zone's tick | the same with `docs/abilities/soldier/reel.ui`; `docs/SOUND.md` 2.1, 3, 6 |
| AP10 | 224 | a hit is felt: the pose held (the authored `hit_stop_ms`), the struck body flinches, the camera nods; the setting that turns the nod off | `cargo test -p gm-client strike`; the settings page; `docs/FEEL.md` 3.6 |
| AP8 | 237 (open), merged with the thirteenth run | the effects are content: `assets/content/fx.toml`, a row's `fx` key, an interpreter in the client; the six verbs' recipes draw what the code drew | `cargo test -p gm-client fx::` (the pin, 9.3); `docs/LOOK.md` 13.14 |
| M1, M2, M3, MU1 to MU3 | 217, 235, 300, 334, 353, 379 | the music and the air of a place: not this page's subject | `docs/MUSIC.md`, `docs/SOUND.md` |

Three things to know about what is on `main`:

- **The verbs' recipes are the default look.** No row names a recipe of its own yet, so
  the game looks as it did before the recipes; the pin holds that to the bit. A kit goes
  live when its recipes are in `fx.toml` and its rows name them (6.1 does it for one kit).
- **A client that reads no manifest draws no effect of a fight** (the review's M1, 5.1).
- **Four beats are only heard**: `blocked`, `broken`, `miss` and `reload` have sound lines
  and no look's beat (`crates/gm-model/src/fx.rs`, the test
  `the_beats_are_the_sound_s_and_one_more`).

## 3. Where every ability stands

**The audit table** is `docs/abilities/AUDIT.md` (its source `audit.toml`): one row for each
of the 97 abilities of 2026-12-24 with, for clip, effect, sound on use, sound on hit,
telegraph and status visual, what there was and what is aimed at. `docs/FEEL.md` 7 named
it `docs/FEEL_AUDIT.md` until this hand-over; it was never committed under that name. **Its "today" cells are
the state before any of this work**: nobody has made it again since. Making it again from
the tables (`docs/abilities/tools/build_audit.py`, `make_audit_md.py`), so that it is a
generated, checked file, was planned and is open (5.9). The table below is its state
today, by hand.

There are 99 rows in `assets/content/abilities.toml` now (the start phase's campaign
added `tremor` and `hurled_stone` for the Warden's stairs; they are in no audit yet).

| | Done on `main` | Built, on a branch | Designed only | Nothing yet |
|---|---|---|---|---|
| **The standard's machinery** | one strike moment (rule 1 to 5 of `FEEL.md` 3), a hit shown on its drawn blow, the hold, the flinch, the camera's jolt with its setting, sound sets as content, effect recipes as content | a striker held at the clip's contact, a clip played on after its stance, First Person and Classic forms, telegraph shapes and a kit's moments | the status marks; a miss's look | the wire's additions (5.5) |
| **Sorceress** (staff, Fire) | 5 clips of her own; 9 rows sound by their own sets (`staff`, `firebolt`, `flame_burst`, `parry`, `haste`, `fireball`, `seal_of_silence`, `fire_blow`, `kick`) | her 8 effect recipes and telegraphs (6.1); her casts play on, the view model in First Person (6.2) | status marks (Burning, Silenced, Quickened: 10 layers) | contact sheets and a reel judged by a person |
| **Soldier** (sword and shield, Water) | 16 clips; 14 rows sound by their own sets (`sword`, `sword_2`, `sword_3`, `thrust`, `shield_bash`, `shield_wall`, `overhead`, `illusion_slash`, `break_armor`, `fists`, `fists_2`, and in First Person `musket`, `carbine`, `knife`); a block, a miss, a reload, a gunshot heard; a fight's loudness ceiling | his own blades bite, his shots play on (6.2) | his effect recipes: 236 layers, 66 beats of 23 abilities (`docs/abilities/soldier/recipes.toml`, and in the game's format `fx-as-content.toml`) | his recipes in the game; his telegraphs |
| **Elder** (wand and focus, Grass) | 9 clips | | his kit beat by beat, sound sets, patches and recipes (`docs/abilities/ELDER-KIT.md`, `elder/`) | every sound, every effect |
| **Thief, Brute, Huntress, Veteran, Whelp** | the shared clips and the verbs' sets and recipes, as before | | what each cell needs, a line each (`docs/abilities/KITS.md` 2) | a kit specification, clips, sounds, effects |
| **The staff's other elements, the creatures, the other weapons** | as before | | `KITS.md` 3 to 5 | everything |
| **New abilities** | | | the catalogue: 37 rows, a first batch of 13 (`docs/abilities/CATALOGUE.md`): a proposal | not decided, nothing built |

In numbers: a sound of its own 23 of 99 rows (35 sets in `assets/content/sounds.toml`); an
effect recipe of its own 0 on `main` and 8 on a branch (`assets/content/fx.toml` holds the
six verbs' recipes and a base, which draw what the code drew before); 65 clips in
`assets/content/anims.toml` where there were 35; kits finished in every style and both
browser builds: 0 of 8.

The order the kits are closed in, and why the Sorceress came first, is `KITS.md` 6 and 7.

## 4. What is proven, and by what

`docs/FEEL.md` 8 is the full account, test by test. In short:

- **Tests, green on the hand-over's branch (2026-12-27)**: `cargo test -p gm-client` 782,
  `gm-model` 125, `gm-content` 61 and 2, `gm-tools` 164. Among them the strike test and its
  kin in `crates/gm-client/src/app/online/strike.rs` (one strike moment for another body
  and for the own, a hit shown once on its drawn blow, the own bolt heard where its drawn
  flight ends, the same in eight kinds of bad network weather), the effects' pin (9.3), the
  patches' hashes, the sound sets' and the recipes' readers and checks.
- **Gates**: `gm-tools content check --built`, `words check`, `art check`,
  `scripts/check-budgets.sh`, format and the three clippy lines were green on that branch;
  `env SIZES_ONLY=1 scripts/check-web.sh` was red on the WebGL2 packed line alone (8).
  `scripts/check-look.sh` and `scripts/check-sound.sh` were last run green by the packages
  that changed them (2026-12-25); **they were not run on the hand-over's branch**. The
  run that carried the branch to `main` ran the repository's whole check on its merged
  tree.
- **To the bit**: the six verbs' recipes draw what the hand-written code drew. Fifteen
  pinned scenes; seventeen frames at 1920x1080 byte-identical before and after (the
  review RA5); on 2026-12-27 the pin's test alone on that day's `main` gave the same
  numbers as the recipes merged with it (`docs/FEEL.md` 9).
- **Sound**: the first two kits' patches are pinned by hash and are the same bytes natively
  and in a browser; a reel's trace rendered again through the mixer is its dump to the bit;
  after the Soldier's package a fight keeps a ceiling (no momentary loudness over
  -12.2 LUFS and no true peak over -1.8 dBTP in the tester's fights).
- **Cold reviews** (`docs/abilities/review/`): RA1 read the work as merged on 2026-12-24
  (17 findings; seven fixed at once in pull request 225, the rest in the packages after);
  RA2 read the hold and the flinch ("fix first": fixed before 224 merged); RA3 read the
  first kit heard ("fix first": cured in the Soldier's package, 302); RA5 read the recipes
  ("merge", four to fix soon: 5.1). Every review found real faults.

What is **not** proven:

- Nothing of 6.1 and 6.2 has been read by a reviewer; 6.1 has not even its own checks' result.
- No clip has been seen moving by a person: the designers judged stills and contact sheets.
- No patch and no kit has been heard by a person.
- A tester played the first kit in a fight of sixteen before the Soldier's package and
  found it not in time and without a ceiling; the cures have tests, and no tester has run
  that fight again.
- "The same in three control styles and two browser builds" is built for the first kit
  only, in parts, and on a branch. A tester found both browser builds playing the `main`
  of 2026-12-25 as the native client does.
- The long gates (`scripts/check-journey.sh`, `scripts/check-matrix.sh`) were never part
  of this work's checks.

## 5. What is open, in the order to do it

### 5.1 The review's four on the recipes (first: they bite once a kit's table is live)

The review that said "merge" asked for four things soon. None is live with today's table
(six verbs' recipes); all are with the first kit's. Full text, proofs and twelve notes:
`docs/abilities/review/RA5/REVIEW.md`.

- **M1. A client that reads no manifest draws nothing of a fight**: no wedge, slash, bolt,
  area or spark, where the code before drew all of them. Start in
  `crates/gm-client/src/app/online.rs` (the call of `Effects::know`),
  `crates/gm-client/src/fx/recipes.rs` (`Book::new` without a manifest) and
  `crates/gm-client/src/content.rs` (the manifest's fetch, tried once). The cure decided
  has three parts: the manifest fetched under the build's stamp (on `main`:
  `scripts/build-web.sh` puts it into the stamp's hash); a retry of the fetch; the refusal
  said on the screen. The last two are open. Rejected by the recipes' package: a fallback
  in code (a second source of the same look). In tests `Effects::default()` has no recipes
  and draws nothing: use `Effects::shipped()`.
- **B1. Nothing bounds what one beat may draw.** The reader takes 4,096 layers a beat and
  64 copies a layer, the check passes it, and the effects' buffer has no cap
  (`crates/gm-client/src/render.rs`, the buffer labelled "effect vertices"; the check in
  `crates/gm-content/src/fx.rs`). One such recipe drew 1,048,576 triangles a body and ended
  the client in a buffer error. Cure: count a beat's triangles in the check against a line
  in `budgets.toml`, let the book drop layers past it, cap the buffer.
- **G1. The look gate's proof that the fight was drawn is passed by the rings alone.**
  `scripts/check-look.sh` asks for at least 1,000 triangles a frame (the line with
  `fx_tris_avg`); a fight with no recipe read draws 10,776. An unknown `--crowd-fx
  KIND=KEY` is only a warning (`crates/gm-client/src/fx.rs`), so a mistyped recipe would be
  priced as its verb's. Cure: hold the count against the rings' count plus a margin; make
  an unknown key an error.
- **B2. A size by a bolt's speed is checked at 256 and drawn at 900 to 20,000**
  (`ROW_MOST` in `crates/gm-model/src/fx.rs`). Cure: check a speed's term at what is drawn.

### 5.2 The two lines of branches (section 6)

The feel line first (smaller, and the effects' line expects its points), then the first
kit seen. Each needs a merge with `main`, its own checks, and **a cold review before it
merges**: none has had one. With them the Sorceress has her telegraphs, her recipes, her
casts' follow-through and her First Person.

### 5.3 The Sorceress finished

- The status marks she needs (Burning, Silenced, Quickened: ten layers designed in
  `docs/abilities/sorceress/recipes.toml`, not carried into `fx.toml`).
- Her kit's sound file lacks six lines: the Burn's pulse, Quickening, Ember Flick, a parry
  met, a cut Fireball, the staff's blow (the plain staff blow is not reachable in her kit).
- `bolt_r`'s stance is mirrored; a riposte has no clip, and the animator is never told
  that a parry met a blow.
- Then her kit in all three styles and both browser builds, a contact sheet for every
  ability, the reel, and a person playing it.

### 5.4 The Soldier

- His recipes: designed (236 layers) and written in the game's format
  (`docs/abilities/soldier/fx-as-content.toml`, read by
  `GM_FX_CHECK=FILE cargo test -p gm-content --locked -- --ignored a_kit_s_recipes_read`),
  not in `fx.toml`, his rows name none.
- A look for the four beats that are only heard (`blocked`, `broken`, `miss`, `reload`).
- Seven of his clips have no play row and wait for code: `get_up`, `guard_broken`,
  `hit_heavy`, `shield_jolt`, `shot_kick`, the follow-through of `wave_cut`,
  `reload_musket` (the feel line gives `shot_kick` and `wave_cut` their rows).
- The musket's kick played on is never seen: the reload's stance cuts it on the next tick.
  Proposed: lay it over the reload as a flinch is laid over a stagger.
- "The Shield Wall did not block in the live runs" of his sound package: not looked into.
- Thrust and Carbine cannot be reached in his kit as the game stands (the campaign's side).

### 5.5 One package for the wire (a proposal to whoever owns the protocol)

Three needs were accepted, to be built together so that one version is taken: **a hit's
kind** (two bits: today a lasting harm's pulse is told from a blow by its tick and the
struck body's status, which costs a blow that lands on such a tick its bite); **a hit's
word carrying its strike's tick** (then one's own hold can be looked at again); **a
friend's health** (16 bits of whole health in a player's spawn record, riding along for
the own side within 1,536 units: about 340 bytes a second for eight friends at 20 Hz;
without it a healer cannot see whom to heal). The effects' coder added what a client
cannot know today (6.1's account): the ability a bolt, an area and a hit's word are of;
the target of a cast; a parry met, told to those who see it; harm over time told by its
tick. Rejected earlier: a byte for a cast's target alone.

### 5.6 The Elder

Nine clips are on `main`. Everything else is design: nine sets with 32 lines, nine patches
(97,706 bytes), 38 beats with 113 layers (`docs/abilities/ELDER-KIT.md`, `elder/`). His
table was checked by the designer's script only, not by the game's
(`GM_SOUNDS_CHECK=FILE cargo test -p gm-content --locked -- --ignored a_kit_s_table_reads`).
He needs the friend's health (5.5) and the status marks (5.7); `ward_jolt` has no row; six
of his casts wait for the feel line's `after`.

### 5.7 The status marks

Each of the twenty statuses seen on a body: not started. Every kit's specification has its
own marks designed, and a recipe has a `mark` beat for them; nothing makes that beat yet.

### 5.8 The other five bodies, then the staff's elements, then the creatures

`docs/abilities/KITS.md` 2 to 6: one line a cell of what each needs. A kit takes, in this
order: a specification beat by beat (the three written ones are the model), its clips,
its patches and sets, its recipes, its First Person and Classic forms, a review.

### 5.9 What "done" still asks for

- The audit made again from the tables and kept as a generated, checked file (3).
- A contact sheet and a reel line for every ability.
- The tester's fight of sixteen as the sound gate's fight (it needs a preset in
  `assets/content/builds.toml`: a design call nobody made).
- `[look] max_fx_draw_ms` measured again once a kit's recipes and telegraphs are in the
  gate's fight.
- Recipes out of the manifest into a file of their own before a third kit (8).

### 5.10 Small things known and left

- An own bolt seen in one sample only may still be heard to land (the first review's F3).
- Another body's area is drawn when its ring comes, not from its own tick (decided for
  the telegraphs; 6.1 builds the own cast's). Its sound already falls on the ring's frame.
- The Charge's blow (with the Brute's kit); two unplayed clips to remove (`bash`, `zap`).
- `--script fight|walk` is still dropped without a word under `--headless`.
- A hit before its striker's drawn strike in the four worst network weathers: 45 of
  2,184 cases; `docs/FEEL.md` 3 says where the rule gives way.
- The third review's N3, N4 and N6 (`docs/abilities/review/RA3/REVIEW.md`).

### 5.11 New abilities

Only after the owner's yes to the catalogue (7).

## 6. The branches that are not on main

Five branches, two straight lines, all on the remote. Each line's tip carries the whole
line, so two merges bring everything: `skills/wip-fx-first-kit` and
`skills/hand-keeps-its-weapon`. None merges clean. The numbers below are from trial merges
into `main` as it stands after the thirteenth run (2026-12-27); "hunks" are conflict blocks in
hand-written files. Generated files in conflict are never merged by hand: take either
side, then make them again (9.5).

| Branch | Head | Pull request | State |
|---|---|---|---|
| `skills/fx-recipes` | 4586ae1a | 237, open | **On `main`** through the thirteenth run (merge commit a81c0507 holds the resolution). Do not merge it again; the pull request can be closed, which is its owner's to do. |
| `skills/fx-first-kit` | 23ab40e0 | none | The first kit seen. Built, never reported, never reviewed. Superseded by the next line: |
| `skills/wip-fx-first-kit` | cd28b3bf | none | The same plus one commit: its coder's own account in `docs/FEEL.md` 9, which was found uncommitted. **Start from this one.** |
| `skills/contact-and-after` | e0177a6b | 244, open | A striker held at the contact; a cast plays on. Reported, not reviewed. |
| `skills/first-person-first-kit` | 30efc0d0 | 257, open | On top of 244: First Person and Classic. Reported, not reviewed. |
| `skills/hand-keeps-its-weapon` | 09698f36 | none | On top of 257: the hand keeps its weapon; the Soldier's blades bite. Reported, not reviewed. **The feel line's tip.** |

### 6.1 The first kit seen (`skills/wip-fx-first-kit`)

Twelve commits on top of the recipes: a cast's telegraph and the shapes a first kit needs
(`crates/gm-client/src/fx/aim.rs`, new); a kit's moments made from what a client receives
(release, a cut cast, a bolt's impact on a body and on the world, a burst, a body an area
caught, a guard's open, whiff and parried); the first person's form of what stands on the
own pose; the Sorceress's eight recipes in `assets/content/fx.toml` (8 recipes, 129
layers, 8 inks; the manifest grows by about 13 KB) and her rows naming them; the look
gate's fight acting them; three fixes. Its coder's account of what was built, every loss
against the designer's layers, a telegraph measured against what the zone catches, and
what a client cannot know is the dated entry "The first kit is seen" in that branch's
`docs/FEEL.md` 9. Its pictures were looked at by its coder only. **Its tests, its lints
and its sizes are not known**: the agent ended before its report.

What stands between it and `main` (19 hunks in 7 files, and the manifest):

- `assets/content/abilities.toml` (8): this week `main` put the `sound` keys on the same
  rows of hers and of the Soldier's, and added two rows at the table's end (`tremor`,
  `hurled_stone`).
  Keep both keys on a row.
- `crates/gm-client/src/fx.rs` (5): `main` added, in the old hand-written drawing code, the
  own shot that leaves the weapon in First Person (`FromHand`, `launch_from_hand`, thin near
  the eye), the dust of a miss and the standing arrow (`Struck`, `it_sticks`), a homing bolt
  (`it_homes`, `ride`), and the rule that a slash is a frame old as it is made. The merge
  of the recipes (a81c0507) already carried all of that onto the interpreter: take `main`'s
  side for those, then the branch's additions. The branch's own cure of the first frame
  (commit 0a6672ee) is the same rule: `main`'s stays.
- `crates/gm-client/src/fx/pin.rs` (1), `fx/recipes.rs` (1): the pin's numbers. Take
  `main`'s table, run `cargo test -p gm-client fx::pin`, and it prints every line that
  moved, ready to paste. A line may move only for a reason that can be said; `docs/FEEL.md`
  9 (2026-12-27) shows how three were proved.
- `crates/gm-client/src/app/online.rs` (1), `avatars.rs` (2): the branch reads a body's
  points from its last drawn pose (`Avatars::points`, `eye_points`); `main` added the
  resting body (`rest`, `ground`, what it holds on its back while it sits).
- `docs/FEEL.md` (1): two dated entries; keep both.
- The manifest: its format on the branch is 11, on `main` 12 (the same content; 12 stays).

Then: the review's four open items bite on this branch first (5.1), and it has never run
`scripts/check-look.sh` on a tree with today's `main`.

### 6.2 The feel line (`skills/hand-keeps-its-weapon`, with 244 and 257 inside)

Fifteen commits in three packages. A striker is held where its blow bites, read from the
clip's contact; a clip plays on after the stance that chose it (`after` rows in
`assets/content/anims.toml`: the Sorceress's casts, the sword's slash); the reel dumps a
body's health and waits for a status to go. The first person's anchors lie on its view
model, her kit moves the view model, Quickened lands as a pale edge, a placed cast in
Classic is drawn facing its point. A hand keeps its weapon through a move without one (the
Kick); the Soldier's own blades bite and his shots play on. Each package's coder ran its
own checks green on the `main` of 2026-12-25; **no reviewer has read any of the three**
(every earlier package that was reviewed came back with real faults).

What stands between it and `main` (25 hunks in 7 files, and two generated files):

- `crates/gm-client/src/app/online.rs` (8): 65 commits on `main` this week. The ones that
  meet this work: the own shot tested from the eye and one sight for First Person and
  Action; Tab locks the view; a resting body; the rite as a scene the zone plays; doors;
  the blow heard; a word stamped with the zone's tick; the client online on land.
- `crates/gm-client/src/app/online/strike.rs` (6): 12 commits: every hit, block and miss
  heard; an own blow after a dash, a guard, a reload or a use drawn as heard; a blow on the
  own body shown as its word comes; a Classic guard let go; a homing bolt. Since the
  recipes are on `main` the strike tests draw with `Effects::shipped()`.
- `crates/gm-client/src/avatars.rs` (4): the resting body (sits at its ease, what it holds
  on its back), a body at the edge of what a land's zone sends dissolves, who stands before
  the own body is thinned; and the recipes' `posed` field.
- `crates/gm-client/src/script/stage.rs` (4): a script walks to places and says where
  bodies stand, a script's word for a door, the reel's tools corrected.
- `crates/gm-client/src/app/hud_view/tests.rs` (1): 35 commits on `main`; one helper.
- `docs/CLIENT.md` (1), `docs/FEEL.md` (1): dated entries; keep both.
- `assets/built/content/clips.gmk`, `manifest.gmc`: generated. `main` changed
  `assets/content/anims.toml` in nine commits (the Elder's clips, the resting clips); the
  branch adds `after` rows. Merge the table by hand, then make the clips and the bundle
  again (9.5).

The two lines also meet each other in `online.rs`, `avatars.rs` and `docs/FEEL.md` (the
effects' line picked the feel line's `Avatars::eye_points`). Bring the feel line first: it
is the smaller one and the other already expects its points.

## 7. Decisions taken, and decisions still open

The admin who ordered the work handed his decisions to the team's architect on
2026-12-24 ("do per your recommendation"); each is written, dated, with its measurement and
what was rejected, in `docs/FEEL.md` 9 (and `docs/SOUND.md`, `docs/LOOK.md` 13 where they
belong). He has read none of them yet. The ones that shape what comes next:

- **Sound**: a sound of its own means families of patches by kind, each ability with its
  own pitch, gain and layers, not a patch per ability (that would be about 5 MB against a
  2 MiB line). A row without a set is heard by its verb's set. Every word of a hit is
  heard on the body it struck, by the blow's kind. A fight keeps a ceiling.
- **Look**: colour says the element and the rim says whose it is (the own whole, a
  friend's in dashes, a foe's in teeth: colour is never the only sign). An ability whose
  point is a status is drawn in the status's ink. Effects stay triangles. No code per
  ability: a row names a recipe. Recipes stay in the manifest through two kits (8).
- **Feel**: one's own striker holds on the zone's word and only for heavy blows (a hold
  that comes a little late against a hold that can lie about a miss); heavy is the row's
  flag or a wind-up of 250 ms or more; only a blow's word makes a body flinch, never a
  lasting harm's pulse; the camera's nod is 1.2 degrees, on by default, with a box to turn
  it off; a hold is never a pause of the simulation or of prediction.
- **Timing**: a hit, a healing and the own parry's word are stamped with the zone's tick as
  the client reckons it; an area is heard on the frame its ring is drawn.
- **First Person**: the hand keeps the primary's weapon while a move without one is used;
  a placed cast in Classic faces its point (both on the feel line, 6.2).
- **Nothing on the wire for the first kit.** Three needs are accepted for one later
  package (5.5).
- **Caps moved without the owner** (`PLAN.md` 2.6, `docs/WEB.md` 9): the native client 12
  to 14 MiB and the WebGL2 build 4 to 5 MiB raw, 1.25 to 1.5 MiB packed (2026-12-25); the
  WebGL2 packed line again to 1,703,936 (2026-12-27, 8).

Still the owner's, or a person's:

- **The catalogue of new abilities** (`docs/abilities/CATALOGUE.md`): its shape, its three
  rule changes (P1 to P3), its first batch of 13 and the bar the arena gates must pass.
  Nothing of it is built and nothing was answered.
- **What only a hand can judge**: the own heavy blow held when the zone's word comes (in
  its recovery, 83 to 133 ms after the drawn strike on a 40 ms link, later on a slow one);
  the Sword's hold on the frame its blade is farthest out, which from the side reads a
  little late; a hold of one or two ticks in the town at 20 Hz.
- **What only an ear can judge**: every patch (37, none heard), the two kits' sound files,
  the levels.
- **What only an eye can judge**: the palette on the town's sun, the dungeon and dusk;
  whether a dark fill reads as dirt (the Elder's fields); every clip in motion.
- **A healer cannot see a friend's health**: accepted as a wire need (5.5), not built.
- **The Classic cone** aimed level instead of along the view's pitch: decided for a branch
  of its own, only if `scripts/check-matrix.sh` stays green; not built.
- **The music** is on `main` and plays by default at volume 70, with a box "no music"
  that also keeps its bank from being fetched (`docs/MUSIC.md` 10): his to keep or turn.

## 8. Budgets and sizes as they stand

Measured on the hand-over's branch (`main` of 2026-12-27 09:53 with the recipes), by
`env SIZES_ONLY=1 scripts/check-web.sh` and `scripts/check-budgets.sh`:

| Line (`budgets.toml`) | Measured | Cap | Left |
|---|---|---|---|
| WebGPU build, raw | 3,106,388 | 3,145,728 | 39,340 |
| WebGPU build, packed | 1,022,337 | 1,048,576 | 26,239 |
| WebGL2 build, raw | 5,079,209 | 5,242,880 | 163,671 |
| WebGL2 build, packed | 1,582,412 | 1,572,864 on the branch | **9,548 over** |
| the interface's part of the bundle | 1,357,379 | 1,441,792 | 84,413 |
| the manifest | 28,570 (the recipes are 3,295 of it) | in the line above | |
| `[look] max_fx_draw_ms` | 0.84 ms as last measured (2026-12-24) | 1.5 | |

**The WebGL2 packed line was crossed by the recipes** (they cost about 18 KB packed there).
The branch alone is red on that one line. The cap was moved in the run that carried the
branch to `main`, on 2026-12-27, from 1,572,864 to 1,703,936 bytes, by the architect's
standing decision for the owner (a run whose merged tree crosses a packed line with
nothing cheap to cut moves that line by 128 KiB and writes the measurement down):
`docs/WEB.md` 9 has the paragraph. On the run's merged tree the four were 3,112,624,
1,024,266, 5,085,092 and 1,585,677.

**The WebGPU lines are the next to be met**: 39 KB raw and 26 KB packed are left, and the
first kit's effects, the feel line and every kit after them add code. Every package that
changes the client says the bytes it adds to the native client and to both browser
builds (the game's rule); measure the native client from
`cargo build --release -p gm-client --locked` built alone.

A kit's recipes are data in the manifest: the Sorceress's eight are about 13 KB of it
(6.1). The recipes' maker
proposed, before a third kit, to move `inks`, `fx` and `points` out of the manifest into
a packed file of their own with a line of its own (`[content] max_fx_bytes`); eight kits
were estimated at 122 KB raw and 31 KB packed. Not decided, not built.

## 9. Tools, and how pictures and sound are made again

No picture and no sound file of this work is in the repository. Each is made again by a
command; the working documents name the ones they were judged on by the path they had
(`gamengine-teams/captures/...`, `gamengine-teams/audio/...`: kept outside, section 11).

### 9.1 The reel: an ability recorded frame by frame, with every sound it starts

The contract is `docs/CLIENT.md` 9 and 9.1 (every script line) and `docs/FEEL.md` 8 ("The
reel", "The kit's WAV"). A stage is the whole game on a slot of one's own with the real
client driven by a script on a display of its own (`docs/BUILDING.md`, "A stage per slot").

```
scripts/dev/stage.sh up --slot S --fresh
scripts/dev/stage.sh run --slot S --script FILE.ui --out DIR \
    -- --sound-dump DIR/kit.wav --sound-trace DIR/kit.tsv
scripts/dev/stage.sh sheet DIR            # a contact sheet of DIR's pictures
scripts/dev/stage.sh down --slot S
```

- A script's `shots 40 NAME` writes forty consecutive frames and `NAME.frames.tsv`;
  `wait stance`, `wait status`, `wait bolt` follow the game's moment and not a clock;
  `press KEY 0` does not block, so a burst can run through it.
- `--sound-trace FILE` beside `--sound-dump FILE` names every voice the mixer starts: its
  frame, the sample of the WAV it begins at, the rule that made it, its patch.
- The three kits' own scripts are `docs/abilities/sorceress/reel*.ui`, `soldier/reel*.ui`,
  `elder/reel*.ui`; each folder's `reel.conf` says what an operator does before each part
  (which character, placed where). The first kit's effects were looked at with
  `docs/abilities/AP9/ui/*.ui`.
- **Under `--headless` neither a script nor a sound flag works**: since 2026-12-25 the
  client says so and ends with status 2; before that it dropped them without a word. A
  headless run gives pictures only: `gm-client --offline --headless --size 1920x1080
  --bench 2 --map M --start X,Y,Z,YAW --screenshot F.ppm` (`docs/HANDOVER.md` 1.7).
- A stage's client makes no sound on the machine; sound is judged from the dump.
  `scripts/dev/wav-windows.py` reads a dump's loudness and clipping in windows.

### 9.2 The effects' bench

`docs/LOOK.md` 13.6 and `docs/FEEL.md` 8 ("The effects' cost").

```
gm-client --offline --crowd 48 --crowd-fx all  ...      # the crowd fights; `none`: the same bodies, no effects
gm-client ... --crowd-fx all,slash=KEY,bolt=KEY,area=KEY,hit=KEY   # a kind drawn by a named recipe
scripts/check-look.sh --gate-fps                         # holds [look] max_fx_draw_ms (1.5 ms; measured 0.84)
```

The `bench:` line and `--report` count what a frame's effects drew (`fx_tris_*`,
`fx_bytes_*`). A kind may begin at a frame (`area@120`) and the bench says what its first
frame cost. An unknown recipe key is only a warning today (the review's G1, 5.1).

### 9.3 The pin of what every effect draws

`crates/gm-client/src/fx/pin.rs`: fifteen scenes, each a count of vertices and a hash of
their bits. `cargo test -p gm-client fx::pin` prints every line that moved, ready to paste.
A row that names no recipe must draw what it drew: a line moves only with a reason that
`docs/FEEL.md` 9 or `docs/LOOK.md` 13 says.

### 9.4 Clips

The pipeline is `docs/HANDOVER.md` 2.1 and `docs/CONTENT.md` 7; the judgement of each clip
is `docs/MODELS.md` 9.1. The three kits' clips were keyed on the rig as rows of
`assets/content/anims.toml` and baked with `python3 scripts/art/clips.py KEY ...`
(Blender, from the pinned image; each clip baked twice fresh, the same bytes). No pose
tool was added to the repository: the designers keyed with scripts of their own, carried
as the method in `docs/abilities/soldier/` and `elder/` (a clip's specification, the arms
solved against the rig, every frame checked for a weapon passing through its holder, the
rows written into the table). What each clip looked like and what was corrected after
looking is `CLIPS-AS-BUILT.md` in each body's folder; its section 0 has every command.
Look at a pose with `gm-tools content look KEY [--clip NAME] --out x.png`.

### 9.5 Generated files, after any merge or change of content

```
echo N > assets/content/VERSION                     # main's number plus one, when content moved
cargo run -q --release -p gm-tools --locked -- content build
target/release/gm-tools content check --built assets/built/content
```

`content build` writes everything under `assets/built/content/` (the manifest, the clips'
pack, the atlases) from `assets/content/`, the same bytes on every machine. In a conflict
take either side of a built file and build again; never merge one by hand. The bundle
must be built by the `gm-tools` of that very tree. If the manifest's record changes, its
format's number moves (`crates/gm-model/src/manifest.rs`, `MANIFEST_VERSION`: 12 today).
`crates/gm-core/src/sim/test_content.rs` mirrors the shipped abilities field by field:
change both.

### 9.6 The checks a package runs before it says it is ready

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings -D clippy::ignore_without_reason
cargo clippy -p gm-client --target wasm32-unknown-unknown --locked -- -D warnings
cargo clippy -p gm-client --target wasm32-unknown-unknown --features webgl --locked -- -D warnings
cargo machete
cargo test -p gm-model -p gm-content -p gm-tools -p gm-client --locked
target/release/gm-tools content check --built assets/built/content
target/release/gm-tools words check
scripts/check-budgets.sh
env SIZES_ONLY=1 scripts/check-web.sh               # the four browser sizes, two minutes
scripts/check-look.sh ; scripts/check-sound.sh      # when the look or the sound moved
```

In `crates/gm-client/src`, tests included, time is taken from `web_time`, never from
`std::time`: the web check refuses it. A test never asserts on the wall clock.

## 10. Pitfalls paid for

- **Two packages took the same format number.** The recipes and the Soldier's sound lines
  both made the manifest's format 11 on branches of their own; it surfaced only at the
  merge (now 12). The content's `VERSION` collides the same way with every other package
  that moves content: take `main`'s plus one at the merge, never earlier. The clip set's
  format is 3 on `main` and 4 on the feel line.
- **The client's files move fast.** `app/online.rs` took 65 commits in three days from
  the start phase's campaign. A branch a day old conflicts; a merge of `main` every two
  hours is cheap, a merge after a week is the 16 to 25 hunks of section 6. Keep the other
  side's behaviour and put this work on top; where a change cannot be told, ask its author.
- **A look changed in the old code is a pin moved.** Anything that changes what a wedge, a
  slash, a bolt, an area or a spark draws fails `fx::pin`; so will other people's work.
  The proof that a new number is right is the same test on the tree that made the change.
- **A recipe draws nothing in a test without the bundle** (`Effects::shipped()`), and
  nothing in a client without a manifest (5.1).
- **Reviews find real faults in every package.** Four of five came back "fix first". The
  repeating ones: a test that asserts what the code does and not what the rule says; a
  check that passes when its input is missing (a gate run that failed and was swallowed, a
  trace test that compared nothing with its variable unset); a document that says more than
  the code does.
- **The reel.** `hold KEY 0` before `shots` loses the press's frame: use `press KEY 0`. A
  second `shots` straight after another replaces the first: put a `sleep` between. A burst
  keeps at most 120 frames and 1 GiB (72 frames at 2560x1440). The yard's teacher to wait
  on is named "Sparring Master" (an older note's "Sparring Partner" fails the run). The
  dungeon ignores `stage.sh place`. In Classic a burst
  starts at `wait stance me cast`. Start a slot with `--people ""` for a quiet recording.
- **Clips.** The client plays the bundle's `clips.gmk`, not the source files: build the
  bundle before looking. Legs are solved, never turned by hand; every frame is checked for
  a weapon passing through its holder; a mark is a whole frame (0.25 s becomes frame 8,
  0.27 s); rows for a hold replace the any-hold rows entirely; a guard needs its `strike`
  and `rest` marks; `contact` lies between them; `after` names a clip. The headless camera
  cannot pitch: Classic's view is looked at on a stage.
- **Numbers.** On a machine whose locale writes decimals with a comma, `awk` and `printf`
  break the gates' arithmetic: `LC_NUMERIC=C`. Frame times of the effects are worth
  something only as a difference on a quiet machine; whole runs on an integrated GPU come
  out slow at random (0.27 to 1.53 ms on short pairs): take pairs, many.
- **Sound is judged from files.** A test stage is mute by design; `--sound-dump` writes
  what the mixer made. A browser page of a gate must be started muted.
- **What was tried and dropped**, each with its reason in `docs/FEEL.md` 9: a patch per
  ability; code per ability; a telegraph as a beat of its own; an expression language in
  recipes; the cone's footprint by the zone's test under a pitch (585 tests a frame);
  one's own blow held on the client's own test (it can lie about a miss); the hit's word
  shown at its stamp (181 to 233 ms after the slash); a hold of the simulation or the
  camera; a jolt for light blows; drawing the staff only in one's own view; packing the
  whole manifest.

## 11. The working documents

`docs/abilities/` holds the team's working documents as they stood, with the paths of the
machine they were written on taken out; its `README.md` lists every file and says how a
path in them reads now. In the order somebody new should read them:

1. `A1-machinery-study.md`: how the six verbs, the clips, the effects and the cues work,
   and the build plan the packages followed (its section 10.2).
2. `KITS.md` (who has which ability, the order the kits are closed in), `IDENTITY.md`
   (colour, shape and timbre of six elements and three physical kinds), `AUDIT.md`.
3. One kit's specification with its folder: `SORCERESS-KIT.md` and `sorceress/` are the
   model the other two follow. The specification says every beat; the folder has it as
   data a coder carries into `assets/content/fx.toml`, `sounds.toml` and `anims.toml`.
4. `review/RA1`, `RA2`, `RA3`, `RA5`: what a cold reader found. Read one before writing a
   package of the same kind: the faults repeat.
5. `CATALOGUE.md`: the new abilities, proposed.
6. `AP9/`: the scripts the unreported package (6.1) was run and looked at with.

Not carried: the packages' reports and briefs, the orchestrator's log, the pictures and
the sound files. What of them matters is in this page; a picture or a sound is made again
by section 9.
