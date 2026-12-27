# RA1: review of the abilities' work as merged (main 673404b5)

Reviewer seat of team Abilities, 2026-12-24. Checkout:
`the checkout-review-abilities`, detached at 673404b5. Range read:
`cd0c1f6f..673404b5`, restricted to pull requests 203, 204, 205, 208, 210.

Status: FINISHED 2026-12-24 23:24. The checkout is clean and detached at 673404b5; nothing
was committed, fetched or switched. Every patch in `patches/` applies alone with `git apply`
(a patch adds tests named `ra1_*`; after a run: `git checkout -- . && git clean -fdq -e target crates`).
Logs of the runs: `logs/RA1/`. The forks' own write-ups:
`parts/B.md`, `parts/M.md`, `parts/R.md`. The forks' scratch copies of the tree are removed; the small
sources their write-ups name there are kept in `patches/` (`B-kinds-eight.rs`,
`B-splice-estimate.rs`, `M-manifest-format9.gmc`: the committed manifest of `2022c381^1`, for
`GM_MANIFEST_9=`).

## Judgement

The foundation holds where it was meant to. In a wire without loss every strike, of another
body and of one's own, is one moment in the code's own terms and every word of the zone is
shown once; this review's weather tests found the same with snapshots lost, late and out of
order and with the word late (4,368 cases: never two slashes, two strike sounds or two sparks,
never a slash without its sound) and with the own blow refused or staggered at every tick
between press and strike (966 cases: struck once, or never). `gm-net`'s change is one line;
prediction and reconciliation are untouched. No queue was found that grows without bound.

What is wrong lies at the seams the strike test does not model: the own body, which lives in
the present while the words about it wait for the past (F2, F6); the first frame of a
strike's picture, which the test counts instead of drawing (F5); the tick handed on as a
single (F1, R3); what leaves sight (F3) and what weather does to the hold (F4). And in the
tools the next coders will prove their work with: a reel that can put two keys down in one
frame and lose a burst (R1), a trace check and a look gate that pass on nothing (R4, B1), a
bench that will not see a recipe (B2).

Nothing found is a reason to back any of the five pull requests out. One thing needs the
architect before hit-stop and the camera are built (F2). Four belong in the first commits of
the packages that are starting: R1 before any reel, F5 and M1 in AP6a, B2 in the recipes'
package; F1 is cheapest there too, and M2 at the manifest's next format.

## Findings

Most costly first. The first five must be fixed (or, F2, decided) before more is built on
them; the next ten should be fixed soon; the rest are notes. `F` and `N` are the main seat's
(PR 203 and 204, gm-net, the cue path), `B` part B's (PR 205), `M` part M's (PR 210), `R`
part R's (PR 208): three forks of this seat read those three pull requests in scratch copies
of the tree, and what each returned was run or read again here before it was written in.
Paths are under `` at 673404b5 unless
they begin with a slash; `patches/` is
`docs/abilities/review/RA1/patches/`.

| | Finding | Mark | Shown by |
|---|---|---|---|
| F2 | a blow on the own body is shown at two moments, 67 to 200 ms apart | must (a decision) | `patches/F2-own-body-two-moments.patch`: 546 of 546 |
| R1 | a line after a picture's line runs in the picture's frame; a second burst replaces the first | must | `patches/R-chained-after-picture.patch`: 2 tests fail |
| F5 | the slash's blade and the clip's cut are a frame behind the strike's sound; the strike test counts what is made, not what is drawn | must (AP6a's part 0) | `patches/F5-slash-drawn-a-frame-late.patch`: 0 vertices, then 72 |
| M1 | a layer is heard without its line at the frame's cut of eight | must (in AP6a) | `patches/M-client-sets.patch` |
| B2 | nothing a recipe draws will be in the bench that holds `max_fx_draw_ms` | must (in the recipes' package) | by the lines |
| F1 | the whole tick goes to the sound and the words as a single: wrong from 2^24 ticks | fix soon | `patches/F1-a-zone-days-old.patch`: 129 and 150 of 546, then 348 and 369 |
| F6 | an own blow pressed as a dash, a guard or a parry ends is heard and not drawn | fix soon | `patches/F6-own-blow-after-a-dash.patch`: 84 of 252 |
| M2 | a manifest of another format is "not a manifest", and then no ability is heard | fix soon (at format 11) | `patches/M-manifest-bad-input.patch` |
| B1 | the look gate passes on failed bench runs | fix soon | `patches/B-gate-harness.sh`: `-1.809 within 1.5`, exit 0 |
| F3 | an own bolt that flies out of sight is heard to land | fix soon | by the lines |
| F4 | "never before its striker's drawn strike" holds in fair weather only | fix soon (the rule or the sentence) | `patches/F4-strike-in-bad-weather.patch`: 617 of 4,368 |
| R3 | the burst's table has lost the render tick's fraction | fix soon | by the lines |
| R4 | the trace's own check is held by nothing and passes on nothing | fix soon | a run |
| M3 | the sound report and gate count patches, not beats | fix soon (in AP6a) | by the lines |
| R2 | `hold K 0` then `shots` loses the press's frame; two documents teach it | fix soon (two sentences) | `patches/R-hold-then-burst.patch` |
| N1-N10, B3-B5, M4-M7, R5-R10 | 23 notes | note | each by its lines |

### F2. A blow on the own body is shown at two moments, a render delay apart  [MUST: to be decided before hit-stop and the camera impulse are built]

- **What.** Since PR 204 the zone's word of a blow on the own body waits for the picture:
  its spark, the number lost, the red edge and the `hurt` come on the striker's drawn strike
  (`Told::due`, `crates/gm-client/src/fx.rs:723-730`; `show_hit`, `crates/gm-client/src/app/online.rs:219-222`).
  What the same blow does to the own body does not wait: its stagger is drawn from the
  zone's word as the snapshot comes (`own_anim_of`, online.rs:119-128: "Dead, staggered ...:
  the zone's word"), its `stagger` and its `death` are heard then (`Scene::own`,
  `crates/gm-client/src/sound/cues.rs:687-696`, from `ClientState::own_anims`), its knock-back
  is reconciled then, and the HUD's health bar reads `c.own_health`, the newest snapshot's
  (`crates/gm-client/src/app/hud_view/facts.rs:409`). Before PR 204 all of it came together,
  as the snapshot came. Now the body staggers, thumps and loses its health, and a render delay
  later the blow that did it is drawn and the number, the red edge and the `hurt` come. A blow
  that kills: the body is dead and its death heard before the killing blow is drawn.
  FEEL.md 3.5 and 9 (AP4's entry) do not say so, and the strike test cannot see it: its own
  record stays `IDLE` at 100 health in the snapshots (`strike.rs:239-258`, `record(OWN_ID, 1, 0.0, anim::IDLE, 0)`).
- **How it shows.** `patches/F2-own-body-two-moments.patch` lets the strike test's blow on the
  own body stagger it (the zone's word on its stance and health in the same snapshots, for
  `STAGGER_MS`) and marks the frame the own body is drawn staggered, its `stagger` is heard
  and `own_health` is down, beside the frames the test marks already. Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client ra1_a_blow_on_the_own_body -- --nocapture`
  Today (log `logs/RA1/F2-own-body-two-moments.log`): 546 of 546
  blows at two moments. The own body's own moment comes before the word's forms by 66.7 to
  100.0 ms at 64 Hz with the striker in the near band (where a blade's striker is), to 133.3 ms
  in the half band and 200.0 ms in the far one; 97.2 to 104.2 ms at 20 Hz, to 166.7 ms far.
- **Cost.** What the player feels of being hit is split: a thump and a flinch, then the blow.
  And what is coming hangs on "the hit's moment": FEEL.md 1.3 wants the hit-stop's hold of the
  pose and the camera impulse "for heavy blows given and taken" in the frame the hit is known
  to have landed. For a blow taken there are now two such frames, and the package that builds
  the hold will pick one without knowing there are two.
- **Smallest cure.** A decision, written into FEEL.md 3.5 with these numbers, then a few
  lines either way: (a) the own body's blow is shown as its word comes, as the own hand's is
  (`Said::Hit { on, .. } if on == me` beside `w.by == me` in `Told::due`): one moment, in the
  present, a render delay before the striker's drawn strike, which is what every form did
  before PR 204 and what the own stagger, bar and death still do; or (b) the own body's
  stagger, its sound and the bar's fall are held to the word's frame too (the knock-back cannot
  be: it is the prediction's). Whichever: the strike test's own record must carry the stance and
  the health the zone says (the patch does), so the test holds the choice.

### R1. A `press`, a `release` or a `shots` written after a picture's line runs in the picture's frame; a second burst silently replaces the first  [MUST fix before the next reel is written]

(Part R, PR 208; found by this seat's fork; its two tests run again here in the checkout,
same output. Full text: `parts/R.md`.)

- **What.** `chained(ended)` (`crates/gm-client/src/script/stage.rs:662-681`, used by the loop
  of `run`, stage.rs:633-640) is true whenever the next line is a burst, a press or a release,
  whatever line just ended. When the line that ended is itself a picture (`shot`, `shots`)
  the next line must wait for it (CLIENT.md 9.1: "The script's next line runs once every file
  is whole"; "no line after a `shot` runs before its file is whole"), and `busy` is read
  before `run` (`crates/gm-client/src/app/screens.rs:863`), so a picture asked for inside this
  `run` is not seen. Once a `press` has run, every line after it chains on, a `quit` too. In
  the app two `Burst` events of one frame are applied one after the other and the second
  replaces the first (`screens.rs:922-927, 968`): the first burst is never taken, never
  written and never reported.
- **How it shows.** `patches/R-chained-after-picture.patch`, two tests. Run:
  `cd the checkout-review-abilities && git apply docs/abilities/review/RA1/patches/R-chained-after-picture.patch && source gamengine-teams/env.sh && cargo test -p gm-client --locked ra1_ ; git checkout -- crates/gm-client/src`
  Today both fail: `shots 3 a` / `press 1 0` / `shots 2 b` gives in one frame
  `[Burst(3, "a"), Hold(Key(Digit1), true), Burst(2, "b")]`; `shot before` / `press 1 0` /
  `quit` gives in one frame `[Shot("before"), Hold(Key(Digit1), true), Quit]`.
- **Cost.** A kit's reel is "press, burst, press, burst". Written so, both keys go down in the
  first frame, the first burst is lost without a word and the second shows two abilities
  pressed at once. The maker's own proof escaped it only because a `step` line stands between
  its `shot` and its `press`. Three coders are about to prove their packages with this tool.
- **Smallest cure.** In `chained`, return false when the line that ended is a `shot` or a
  `shots` (two lines), and refuse a burst in `ask_burst` while one is being kept. Until then:
  a `step NAME` or `wait frames 1` after every `shot` and `shots`.

### F5. The strike's picture is a frame behind its sound by construction, and the strike test cannot see it  [MUST fix before more is built on it: it is AP6a's part 0; this says which lines, and why the test is blind]

- **What.** The tester found it on the real client (report T3, section 3: "in all 16 blows
  measured the slash band and the clip's cut appear one frame (11-13 ms) after the strike
  sound"), and brief AP6a's part 0 says "find which is a frame off". Both pictures are, each by
  its own line, and the sound is right:
  1. *The slash.* `Effects::fighter` makes the slash with `age: 0.0` on the strike's frame
     (`crates/gm-client/src/fx.rs:975-983`); `Effects::draw`, later in the same frame
     (`App::marks`), sweeps the blade over `lead = s.age / sweep` of its arc (fx.rs:1166-1170):
     nothing of an arc at age 0, and `sector_with` and `band_with` return on an empty angle
     (fx.rs:124). Only the floor's wedge is lit in that frame; the blade's band and its light
     at chest height come with the next `begin`, a frame on.
  2. *The clip.* `Animator::advance_motion` starts a cross-fade from the pose before on
     every change of stance (`crates/gm-model/src/anim.rs:740-746`), over `fade_secs(SWING)` =
     0.05 s with an eased weight (anim.rs:23-32, 81-84, 772-776): the swing's first frame is
     5 % of the way to the swing's pose at 144 frames a second, 12 % at 90, 26 % at 60.
  The strike test passes because of what it asks: for the slash, the counter of slashes made
  (`effects.slashed > 0`, `crates/gm-client/src/app/online/strike.rs:477`), not anything
  drawn; for the clip, "the first frame whose drawn pose has moved at all" (`past_strike`,
  strike.rs:97-99: any turn over 1e-5), which a fade of any weight passes. As written, neither
  moment can come a frame late whatever the picture shows: FEEL.md 8's "fall in the same
  frame" is held for the bookkeeping, not for the frame.
- **How it shows.** `patches/F5-slash-drawn-a-frame-late.patch` (a test beside fx.rs's own
  `a_swing_leaves_one_slash_that_sweeps_and_fades`, whose comment says "at chest height
  something is drawn" and whose assertion is only that more is drawn later). Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client ra1_the_slash_is_drawn -- --nocapture`
  Today: `at 30 fps: vertices at chest height in the frame the slash is made in: 0, in the
  next: 72`, then the assertion fails ("nothing of the blade is drawn in the frame its slash
  is made and heard in"). The clip's part is by the lines above (not run).
- **Cost.** Every proof of "one strike moment" on a reel shows what the tester saw, and the
  test that is meant to hold it says all is well; the first kit's reel will be judged on it.
- **Smallest cure.** The slash: a slash made this frame is drawn as one frame old (sweep
  `(s.age + dt) / sweep`, or push it with the frame's `dt`), so its first frame shows the
  blade leaving. The clip: decide what "the clip's strike" is when a fade is running (the
  stance's fade could start at the weight one frame gives, or the strike's frame could be the
  first whose pose has turned by more than a threshold a viewer sees), and write it into
  FEEL.md 3.2. The test: mark the slash by the blade's vertices in the frame's mesh, and the
  clip by a turn of a degree or more, so that both can fail.

### M1. A layer is heard without its line when the frame's cut of eight falls between them  [MUST fix before AP6a's first layer is live]

(Part M, PR 210; found by this seat's fork; its tests run again here in the checkout, same
output. Full text: `parts/M.md`.)

- **What.** `Scene::beat` pushes a line and then its layer as two cues
  (`crates/gm-client/src/sound/cues.rs:361-390`); `Scene::take` keeps the nearest eight by a
  selection that swaps (cues.rs:843-854). The pair is equally far, each swap past it turns
  its order, and the eighth place can take the layer and drop the line. SOUND.md 3 says a
  layer is "a cue of its own, beside its line"; this is the layer instead of its line.
- **How it shows.** `patches/M-client-sets.patch` (applies with `git apply`), test
  `ra1_a_layer_is_heard_without_its_line`: a swordsman at 800 units whose set's strike is
  `parry` with a `blip` layer, seven nearer hammers read after him in the same frame. Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client --locked ra1_ -- --nocapture --test-threads 1`
  Today: `heard: [(Swing, false) x7, (Blip, true)]`.
- **Cost.** Nothing today (no shipped line has a layer). The Sorceress's Flame Burst release
  has one in `drafts/abilities/sorceress/sounds-as-content.toml`; in a crowded frame the
  cone's rush will play without its release, and a one-body kit WAV cannot show it.
- **Smallest cure.** In `take`, select among lines only and carry a kept line's layer with
  it; at the least drop a layer whose line was not kept.

### B2. Nothing a recipe draws will be in the bench that holds the effects' line  [MUST be in the recipes' package, and said in its brief]

- **What.** The fight `max_fx_draw_ms` is measured on is direct calls with literals
  (`crates/gm-client/src/fx.rs:1681-1744`, `CrowdFight::step`: `seen_hit`, `side_ring`,
  `aspect_ring`, `fighter` with the sword's `SWING`, `projectile` with radius 3, `area` with
  radius 128; the kinds at fx.rs:1444-1494, the round's constants at 1577-1595;
  `budgets.toml:171`). `fx.rs` reads nothing of the pack or the manifest, and none of these
  entry points carries an ability or a damage kind. An interpreter of recipes needs new entry
  points, after which `--crowd-fx all` keeps drawing today's seven kinds: the gate keeps
  reading 0.8 ms and the 1.5 line cannot go red for any recipe. The maker's hand-over says so
  in one sentence (report AP2, 8); no brief carries it.
- **A trap beside it.** `Kinds.set` is a `u8` and `all()` is `(1 << Kind::EVERY.len()) - 1`:
  an eighth kind gives `set = 0` in release (an `all` that is `none`) and a panic in debug
  (shown by the fork with a standalone copy of those lines on the pinned rustc,
  `patches/B-kinds-eight.rs`; not run again here).
- **Smallest cure.** No change to 205. The recipes' package makes `CrowdFight::step` draw
  through the interpreter with a first-kit ability (`--crowd-act ...,KEY` already names one,
  and the offline client has the bundle), widens `Kinds`, and takes the line again from that
  measurement.

### F1. In a zone up for three days the sound and the words go before the picture: the whole tick is handed on as a single  [fix soon: cheapest now, before more takes `Seen::t`]

- **What.** `App::seen` hands the frame's render tick on twice: `Seen::at`, a double, to the
  picture (`others_at`), and `Seen::t = t.floor() as f32` to the words and the sound
  (`crates/gm-client/src/app/online.rs:2053-2054`; `App::told` passes `seen.t` to
  `Told::due`, online.rs:2190; `App::hear` passes it to `Sound::feed`, online.rs:2487).
  `Told::due` compares `t >= w.stamp as f32` and `t < w.stamp.saturating_add(hold) as f32`
  (`crates/gm-client/src/fx.rs:726-728`), `read_tracks` compares `tick as f32 > render_tick`
  and `render_tick >= at as f32` (`crates/gm-client/src/sound/mod.rs:81, 87`). A single holds
  every whole number only to 2^24 = 16,777,216. A zone's ticks count from its start
  (PROTOCOL.md 7.1): past 72.8 hours at 64 Hz (9.7 days in a 20 Hz town) only every second
  tick is a single, past 2^25 every fourth. So the sound reads a sample, and a word is due,
  one tick (then two, three) before the picture takes that sample: FEEL.md 3.1, 3.2 and 3.5
  are broken by a clock that nobody sees going wrong.
- **How it shows.** `patches/F1-a-zone-days-old.patch` gives the strike test's cases of
  another body a base tick and draws each frame as `App::seen` does (the picture at the
  double, the words and the sound at the floored single). Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client ra1_a_zone_days_old -- --nocapture`
  Today (log: `logs/RA1/F1-a-zone-days-old.log`):
  a new zone 0 of 546 strikes and 0 of 546 hits wrong; at 2^24 ticks 129 and 150 of 546
  (`... dagger, 60 fps ...: reached at frame 54, clip 54, slash 54, cue 53`); at 2^25 ticks
  348 and 369 of 546 (`... sword, 30 fps, phase 5: reached at frame 27, clip 27, slash 27,
  cue 25`: the swing heard 67 ms before it is drawn). In a town a tick is 50 ms.
- **Cost.** Nothing in a zone younger than three days. After that the one clock is two, and
  every proof made on a fresh stage (the reel, the strike test) says it is one. Hit-stop, the
  camera impulse and the recipes' beats are about to be hung on the same `Seen::t`.
- **Smallest cure.** Hand the whole tick on as a `u32` (`seen.at.floor() as u32`) and compare
  ticks as integers in `Told::due` and `read_tracks` (they compare with `u32` stamps and
  sample ticks already); keep the patch's test as the strike test's fourth axis. (The scene's
  own times, `s.tick as f32 * self.dt` in `cues.rs:415` and `:791`, lose their milliseconds at
  the same age: 31 ms steps at 2^24 ticks of 64 Hz. They gate 150 to 300 ms gaps, so they
  degrade more slowly; a `f64`, or ticks, cures them too.)

### F6. An own blow pressed as a dash, a guard or a parry ends is heard at its strike and drawn late or never  [fix soon]

- **What.** Rule 2 and 3 for one's own body (PR 203): the strike's sound is made by the
  prediction alone, on the first frame whose predicted tick has reached the blow's first
  active tick (`Scene::predicted`, `crates/gm-client/src/sound/cues.rs:736-751`). The stance
  the own body is drawn in is not the prediction's alone: `own_anim_of` returns the zone's
  word, whatever script the prediction runs, while that word is none of a script's stances,
  `IDLE`, `RUN` or `AIR` (`crates/gm-client/src/app/online.rs:124-128`: "Dead, staggered,
  commanding, dashing, guarding: the zone's word"). The zone's word on the own body is a
  round trip old. So for a round trip after a dash, a guard or a parry has ended in the
  prediction the body is still drawn dashing or guarding, and a blow pressed in that time has
  its wind-up drawn only from where the zone's word turns: when the round trip is longer
  than the wind-up, the swing's first frame is drawn late (the slash after its sound) or the
  body goes from the dash straight to its recovery (no slash at all: the unseen swing's rule
  needs a drawn wind-up, `crates/gm-client/src/fx.rs:942-943`). The maker saw it (report AP3,
  7: "a quick blow started within a round trip of letting go of a guard can strike without
  its swing being drawn, while it is still heard. Already so on main; not changed"); no
  document, brief or open item carries it, and the strike test's own body never dashes.
- **How it shows.** `patches/F6-own-blow-after-a-dash.patch`: the strike test's own blow, the
  zone's word on the own stance a round trip old and saying `DASH` up to the press. Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client ra1_the_own_blow_after_a_dash -- --nocapture`
  Today (log `logs/RA1/F6-own-blow-after-a-dash.log`), the
  sword (wind-up 156 ms at 64 Hz, 150 ms at 20 Hz), 21 blows a line, every one heard once on
  the frame its tick is reached: with a round trip of 47 to 156 ms the slash is on that frame
  in all; at 203 ms (64 Hz) it is a frame or more late in 18 (up to 50 ms) and never made in
  3; at 200 ms (20 Hz) late in 21 (up to 67 ms); at 250 ms never made in 21 of 21 at both
  rates. By the same arithmetic the blows with a wind-up of 80 to 100 ms (`dagger`,
  `dagger_2`, `fists`, `fists_2`, `knife`: `assets/content/abilities.toml`; 6 ticks at 64 Hz, 2 at 20 Hz)
  lose their slash from a round trip of 7 or 8 ticks at 64 Hz (110 to 125 ms) and of 3 ticks
  in a 20 Hz town (150 ms): an ordinary line of 40 to 50 ms each way.
- **Cost.** Dodge and strike, block and strike, parry and strike are what a fight is made
  of, and they are the blows the one strike moment does not hold for. It will show in the
  first reel that records a chain after a dodge.
- **Smallest cure.** In `own_anim_of`, a script the prediction runs is drawn before the
  zone's `DASH`, `GUARD` or `PARRY` (a script the zone stopped is gone from the prediction by
  the same snapshot that says so: `reconcile` clears it on a cleared `SCRIPT` flag,
  `crates/gm-net/src/client.rs:657-659`); the zone's word stays for `STAGGER`, `DEAD`, `DOWN`
  and the command stance. And the patch's case in the strike test.

### M2. A manifest of another format is "not a manifest", and without one no ability is heard  [fix soon: the number first, at format 11, which the recipes take]

- **What.** `Manifest::decode` decodes the whole record as format 10 before it looks at the
  number (`crates/gm-model/src/manifest.rs:282-286`), and bitcode is positional: a file of
  another format fails as `Decode`, and `ManifestError::Version` (manifest.rs:271-272) is
  reachable only by a file of format 10's exact shape with another number, which nothing
  writes. Since PR 210 every ability's beat needs the manifest
  (`crates/gm-client/src/sound/sets.rs:86-90`; decided, FEEL.md 9 AP5 5), so a client that
  holds the other format's file (a stage whose binary and assets are a merge apart, a fetch
  that failed once at start and is not asked again, `crates/gm-client/src/content.rs:214-231`,
  a browser's cached copy on a server that does not say `no-cache`) plays a fight of steps,
  staggers and deaths and its log says "not a manifest". CONTENT.md 5.2 and 6 promise that a
  bundle older or newer "resolves what it can": that holds inside one format only.
- **How it shows.** `patches/M-manifest-bad-input.patch`, test `another_format_is_not_a_manifest`
  (`GM_MANIFEST_9=FILE cargo test -p gm-model --test ra1_manifest_bad_input --locked another_format -- --nocapture`
  with the manifest of `2022c381^1`): `Err(Decode)` for a synthetic format 9, a format 11 with
  one more table and the real 15,651-byte file (the fork's run; the decode's order read again
  here). `M-client-sets.patch`, `ra1_without_a_manifest_a_fight_is_a_stagger` (run again
  here): `without a manifest: [Stagger]`, `with the committed manifest: [Dash, Stagger, Cast,
  Swing]`.
- **Cost.** The format moves with each table that is coming (the recipes next); each time a
  tester's "before" or "after" from a mismatched stage has no ability's sound, and soon no
  effect, and no sentence that says why.
- **Smallest cure.** At format 11, write the number as four bytes before the record and read
  it before the decode; until then word the error "not a manifest of format 10 (another
  format, or damaged)". Fetch the manifest with `cache: "no-cache"`.

### B1. The look gate swallows a failed bench run and can pass on it  [fix soon]

(Part B, PR 205; found by this seat's fork, checked here by running its harness. Full text:
`parts/B.md`.)

- **What.** `scripts/check-look.sh:154-164`: `bench` is always called inside `$(...)`. When the
  client fails, its `FAIL:` line and the log's tail go into the variable and `status=1` is
  lost in the subshell; the variable is not empty, so the guard (`[[ -n "$calm" && -n "$fight" ]]`,
  line 198, and 173 for the props) never fires, and `awk` reads the missing number as 0. The
  effects' pairs (lines 188-214, commit 7fe0d0f4) lean on it. One or two failed runs of five are
  absorbed by the median; three failed fight runs with the last one good give a negative
  median and the gate passes on no data.
- **How it shows.** `bash docs/abilities/review/RA1/patches/B-gate-harness.sh the checkout-review-abilities`
  runs the gate's own lines 1-80 and 145-214 with a stub client in a temporary directory. Run
  again here, today: `S2 three of five fight runs fail ...: fx_cost_ms=-1.809 (the middle of:
  -1.809 -1.809 -1.809 0.787 0.787) ... OK: milliseconds a frame the effects of 48 bodies in a
  fight add -1.809 within 1.5 ... exit status: 0`; `S6 one fight run of five fails`: OK, exit 0,
  nothing said; `S1 every fight run fails`: exit 1 with no line about the effects. (The long
  gate itself was not run.)
- **Cost.** This gate is the only thing that holds `max_fx_draw_ms`, and the recipe coders
  are about to change the code its fight run executes.
- **Smallest cure.** `bench` writes its failure to stderr and returns 1; each call gets
  `|| { fail ...; break; }`; as many costs as `PAIRS` are required; `fx="$(drawn fight || true)"`.

### F3. An own bolt that flies out of sight is heard to land where it was last seen  [fix soon]

- **What.** Since PR 204 the drawn own bolt's end is its impact when "the zone's bolt stopped
  short of its time": `heard_own_bolts` takes a zone's bolt for gone as soon as the newest
  snapshot does not have it (`crates/gm-client/src/app/online.rs:167-170`,
  `track.removed_at.is_some() || track.seen != c.newest_tick`), and `Effects::heard` then ends
  the drawn bolt there and marks it as having met something whenever that is half a tick
  before its lifetime (`crates/gm-client/src/fx.rs:1083-1089`, `t.met |= stopped < t.shot.life - more * 0.5`);
  `Tracer::fly` hands the place to `Sound::landed` (fx.rs:525-527, online.rs:2625-2627), which
  plays the shot's `impact`, or `impact_body` if a body stands within 48 units
  (`crates/gm-client/src/sound/cues.rs:756-772`). But a zone's bolt also goes from the client's
  snapshots when it leaves what the client's eye can see: the zone sends a bolt only while its
  leaf is in the PVS of the client's eye leaf, the own bolts too
  (`crates/gm-server/src/session.rs:514-518`, `if !visible { continue; }`). The wire does not say
  which of the two it was, and the code takes both for a meeting. So a bolt let go down a street
  (every bolt lives 3 s: 2,700 to 7,200 units) whose shooter then steps behind a corner is
  heard to land in the air where it was last seen, while it flies on.
  FEEL.md 9 (rule 4's second half) lists "the copy gone from sight" among the ends that make
  no impact ("Rejected: ... an impact for an end the zone set within its time (an end of time,
  or the copy gone from sight)"): the code does not keep that. The cue's rule before PR 204 did
  (a bolt gone is heard only if its way on meets the world or it vanished beside a body:
  `Scene::removed`, cues.rs:609-611, still what another body's bolt is heard by).
- **How it shows.** By the lines above; and the strike test's own case of it is the same wire
  with the other reading: `own_bolt_case(.., End::Unseen)` (`crates/gm-client/src/app/online/strike.rs:900`,
  the zone's bolt gone at x = 500 with nothing there in the client's picture) asserts one
  impact. A bolt that left sight at x = 500 sends exactly those snapshots. (Not run as a
  second test: it would be that test with the opposite assertion.)
- **Cost.** A wrong sound, at a distance, when a player shoots and takes cover: rare, but it
  is the Sorceress's Firebolt and Fireball the next package makes audible, each with a louder
  set of its own; and where the first kit's `impact_body` silences the hit's word, the false
  end beside a body would be the only sound of a hit that did not happen.
- **Smallest cure.** In `heard` (or where `heard_own_bolts` computes `gone`), take an end short
  of the bolt's time for a meeting only when the client's own map says the bolt's next step
  would still have been in sight: the place a step on from its last sample is in the PVS of
  the own eye's leaf (the client has the same `Bsp::leaf_in_pvs` the zone asks). Else the
  drawn bolt ends silently, as a flight that ran out of time does.

### F4. "Never before its striker's drawn strike" holds in fair weather only  [fix soon: the rule or the sentence]

- **What.** FEEL.md 3.5: "A blow of another's hand is never shown before its striker's drawn
  strike", and 9 (AP4, 7): "When the snapshots are late instead, the stamp is early: the hold
  keeps a blow's word off the frames before its drawn strike". The hold is `Told::due`'s
  `winding` (`crates/gm-client/src/fx.rs:726-728`): the word waits while its striker is drawn
  in `WINDUP`, at most `hold` ticks past its stamp, and `App::told` gives it the far band's
  interval (`crates/gm-client/src/app/online.rs:2185`: 6 ticks at 64 Hz, 2 at 20 Hz). That
  is exactly what a wire without loss needs and nothing more. One snapshot lost or late that
  carried a far body's strike, or a hole of 150 ms in a 20 Hz town, and the hold runs out
  before the strike's sample is drawn: the spark, the number and the hit's sound come first.
- **How it shows.** `patches/F4-strike-in-bad-weather.patch` adds two tests to the strike
  test. `ra1_the_strike_holds_in_bad_weather` runs the 546 cases of another body's blow with
  its hit, drawn as `App::seen` draws (through `Shown`), in eight weathers. Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client strike::ra1 -- --nocapture`
  Today (log `logs/RA1/F4-strike-in-bad-weather.log`), "the hit
  shown before the drawn strike":

  | Weather | Wrong of 546 | Where, and by how much at most |
  |---|---|---|
  | fair | 0 | |
  | each snapshot 0 to 30 ms late (so some come after the next and are dropped) | 35 | 64 Hz far band 35 of 252, 33 ms |
  | one snapshot in five lost | 105 | 64 Hz far 84 of 252, 104 ms; 20 Hz far 21 of 84, 67 ms |
  | the swing's tick's snapshot lost | 76 | 64 Hz far 34 of 252, 33 ms; 20 Hz far 42 of 84, 67 ms |
  | three lost round the swing | 264 | 20 Hz near 42 of 42 and half 42 of 42, 100 ms; 20 Hz far 63 of 84, 167 ms; 64 Hz far 117 of 252, 67 ms |
  | every fourth snapshot after the next | 17 | 64 Hz far 17 of 252, 33 ms |
  | the word 150 ms late | 0 | (shown late, as FEEL.md 9 says) |
  | the snapshots 60 ms later from just before the swing | 120 | 64 Hz far 78 of 252, 133 ms; 20 Hz far 42 of 84, 167 ms |

  (The test's wire is full snapshots; a tick the band does not list, and a lost one, carry
  the last listed record that came, as a baseline would.)
- **Cost.** Small where it is today: a far body's blow (beyond 1,536 units) on a lossy line,
  and any blow in a town through a 150 ms hole. But the sentence is in the contract, and the
  packages to come (a hit's beat by damage kind, the hold of the pose, the camera impulse)
  all hang on "the word is on the drawn blow".
- **Smallest cure.** Either say in FEEL.md 3.5 what holds ("in a wire without loss; under
  loss by at most the far band's interval"), or let the word look at its striker's track
  instead of counting ticks: while the striker is drawn winding up and its track holds a
  later sample that ends the wind-up, the word is due when the render tick reaches that
  sample; the count stays for a wind-up whose end has not come (so a word can never wait for
  ever). Keep the weather test as the strike test's fifth axis.

### R3. The burst's table has lost the render tick's fraction, and holds it in a single  [fix soon]

- **What.** `script_seen` hands the table `render_tick: Some(seen.t)`
  (`crates/gm-client/src/app/online.rs:636`), and since the first owner's 53634d52 (merged
  after PR 208) `Seen::t` is the whole tick as a single (online.rs:2054); the shown tick is
  `Seen::at`. The table prints `5131.000` for every frame of a tick (`crates/gm-client/src/shot.rs:156, 222`),
  where the proof's own table had 5131.181, 5131.366, 5131.574. CLIENT.md 9.1 calls the
  column "the render tick the other bodies were drawn at": they are drawn at `seen.at`
  (online.rs:2040). By the lines (it needs a zone to run).
- **Cost.** Where between two samples a frame was drawn cannot be read off the table: five
  frames of a town share one value. Whoever proves a held pose or a camera impulse by this
  column reads whole ticks. (And it is F1's single.)
- **Smallest cure.** `render_tick: Some(seen.at)`, an `f64` in `stage::Game` and `shot::Row`.

### R4. `the_trace_renders_its_dump_again` is held by nothing and passes on nothing  [fix soon]

- **What.** The test is `#[ignore]` and returns when `GM_TRACE_CHECK` is unset
  (`crates/gm-client/src/sound/mod.rs:775-780`); no script or lane passes `--sound-trace` or
  runs it. `cargo test -p gm-client --locked -- --ignored the_trace_renders_its_dump_again`
  prints `ok` with no file named (the fork's run; the tester's report T3, 1.2, says the same).
  With the proof's own files it still holds at 673404b5 (`trace check: 8 voices, 1 quiet,
  119895 samples, 0 differ`).
- **Cost.** "The trace is the dump, to the bit" is the instrument's claim (CLIENT.md 9.1,
  FEEL.md 8, SOUND.md 7.6); a voice that stops and a music bus are about to change the mixer,
  and the claim can rot with every gate green.
- **Smallest cure.** `scripts/check-sound.sh` passes `--sound-trace` on the fight it already
  renders and runs the check on its two files; the test fails when the variable names no file.

### M3. The sound report and the sound gate count patches, which are no longer events  [fix soon: with the first row that names a set]

- **What.** `Sound::report` counts by patch (`crates/gm-client/src/sound/mod.rs:315, 494-516`);
  `scripts/check-sound.sh:137-139, 199` require `swings >= 1`, `staggers + hits + hurts >= 1`,
  `launches >= 1` (SOUND.md 7.3, 7.4). A row's set now chooses the patch, and a layer's patch
  is counted as an event of its own. By the lines; not run (it needs a row that names a set).
- **Cost.** A false red of a long gate in AP6a; or a bound of 1 that stays green on another
  body's default set while a kit's own beats are silent.
- **Smallest cure.** Count by beat beside by patch (the beat is known at cues.rs:361) and let
  the gate read those.

### R2. `hold K 0` then `shots N` does not keep the press's frame, though BUILDING.md and CLIENT.md say it does  [fix soon: two sentences; AP6a's part 0 has it]

- **What.** `docs/BUILDING.md:898-899` and `docs/CLIENT.md:1377-1378` teach `hold 1 0` then
  `shots`. A `hold` ends when its key goes up, which since "no key up unread" is the frame
  after the one whose tick read the key (`crates/gm-client/src/script/stage.rs:534-549`): the
  burst begins a frame after the frame that drew the ability's first tick. `press K 0` then
  `shots` keeps it. The tester found the same (report T3, 1.1).
- **How it shows.** `patches/R-hold-then-burst.patch` (fails today): `the burst begins with
  frame Some(3): the frame that drew the first tick of the press (frame 2) is not in it`.

### Notes of the main seat (PR 203, 204; each by its lines, none run unless said)

- **N1. A far body's pose now lags the zone where it led, and its bolt does not.** With rule
  1 a change of stance is drawn at the tick of the first sample that carries it
  (`crates/gm-net/src/client.rs:938-939`), which the band lists up to an interval after the
  change: against the zone's own tick 0 to 1 tick late in the half band at 64 Hz (0 to 16 ms),
  0 to 5 in the far band (0 to 78 ms, 39 on average), 0 to 1 in a town's far band (0 to
  50 ms); before PR 203 it was the nearer sample, so 1 early to 0, 3 early to 2 late, 1 early
  to 0. FEEL.md 9 gives "later than before" (half an interval) and not this. A bolt is sent
  every tick whatever the band (`crates/gm-server/src/session.rs:514-518`; PROTOCOL.md 5) and
  drawn from its own first tick, so a far caster's bolt is in the air up to 78 ms before the
  caster is drawn letting go, and its `release` is heard that much before the `cast`'s
  stance ends. AP6a hears a cast "from its first tick" with a charge that ends on the
  release: for a far caster the first tick it knows is up to 5 ticks late and the release is
  not.
- **N2. The area is still drawn a render delay before it is heard** (FEEL.md 9, "Open, for
  the architect, after AP3", 2; `client.rs:948-957`, the `(None, Some)` arm, against
  `crates/gm-client/src/sound/mod.rs:87`). Report AP4 says the architect decided it at 17:40
  ("an area is drawn from its own tick, as a bolt is ... built with the telegraphs"); FEEL.md
  at 673404b5 still lists it as open, with no date and no package. For the own Fireball the
  burst is drawn when the area's snapshot comes, while the drawn bolt is still on its way
  there (the zone's bolt is ahead of the drawn one by the forward step, PROTOCOL.md 7.4), and
  both sounds wait: the first kit's reel will show a burst with nothing in it yet.
- **N3. A hit within 0.3 s of the last on one body is silent, and the 0.3 s is measured in
  singles of seconds since the zone began** (`crates/gm-client/src/sound/cues.rs:791-799`,
  `tick as f32 * self.dt`). The tester has it (report T3: a 6-tick gap is under 0.3 s for 64 %
  of tick values); it is the same root as F1 and grows with the zone's age (steps of 31 ms at
  2^24 ticks of 64 Hz). `Scene::sample`'s `at` (cues.rs:415) feeds the step gap, the parry's
  0.25 s and the landing's 0.15 s the same way.
- **N4. The words of the own hand wait for any own bolt on its way to their place**
  (`crates/gm-client/src/fx.rs:724`, `Said::Hit { at, .. } if w.by == me => !inbound(at)`;
  `Tracer::until`, fx.rs:503-507): a Burn's pulse on a body a Firebolt is flying at is shown
  with the bolt's arrival, counter and sound too. So it was for the spark and the number
  before PR 204 (`age: -wait`); now it is every form. The word cannot be told from the
  bolt's own without the ability on the wire (FEEL.md 9, owner's 3).
- **N5. `Effects` is not cleared when the zone changes** (`App::take_travel`,
  `crates/gm-client/src/app/online.rs:1738-1775`, clears the words and the sound; `leave_zone`
  likewise): what was in the air (sparks, slashes, numbers, the red edge, flashes by entity
  id, the stances of the last frame by entity id) stands still while no frame runs `begin`
  and plays on in the next zone, whose entity ids start again; a body of the same id drawn in
  its recovery after one last drawn winding up gets a slash (fx.rs:942-943). Older than these
  pull requests for the sparks and numbers; the unseen swing's rule is PR 204's.
- **N6. A bullet's mark is not a word** (`FromZone::Impact`, online.rs:1069-1073): shown as
  it comes, a render delay before another's drawn shot. Not in rule 5's list; said so that
  the recipes' package knows it is outside the clock.
- **N7. What the cue path pays a frame** (nothing new in it since cd0c1f6f but the sets'
  lookup, part M): `read_tracks` walks every kept sample of every track up to the render tick
  on every frame, a hash lookup and a dequantize each, though all but the newest were read
  (`crates/gm-client/src/sound/mod.rs:86-125`; 64 samples a track: some 3,000 a frame for 48
  bodies on the move); `Scene::take` hands its buffer away each frame, so the next cue
  allocates (cues.rs:818); `App::hear` collects the frame's actions into a new `Vec`
  (online.rs:2498-2503); `Told::due` asks the drawn stance of each kept word's striker by a
  linear search of the frame's bodies (online.rs:2187). Microseconds today; not measured.
- **N8. The eight cues a frame are the nearest eight whatever they are**, and a line's layer
  is a cue of its own (cues.rs:843-854): a layered beat at the eighth place loses its layer, or
  its line (M1). The own body's cues are at distance 0 and never cut. With the first kit's
  layers a burst on several bodies in one frame will be cut by this before `most` is asked.
- **N9. The strike test draws with the stepped render tick** (`c.render_tick(..)`,
  `crates/gm-client/src/app/online/strike.rs:440, 753, 984`), not through `Shown` as
  `App::seen` has since PR 190 (online.rs:1983-1985); FEEL.md 8 says "each frame is drawn as
  `online_frame` draws it: the render tick from the time since the newest snapshot". The
  weather test of F4 draws through `Shown` and holds in fair weather, so the difference costs
  nothing today; the sentence is out of date.

- **N10. The Charge's blow is outside the one strike moment, and no package has it.** A
  script whose first step is no melee arc is in the cast's stance from end to end
  (`script_anim`, `crates/gm-core/src/sim/zone.rs:2668-2685`); `charge` is the one row
  (`move_self`, then a `melee_arc` at 400 ms). Another body's Charge is heard as a `cast` when
  it begins and has no strike's sound and no slash; the own one is heard to strike at its
  arc's tick (`Action::Swing`, `Scene::predicted`) and draws no swing and no slash. The study
  has it (A1 9, place 7; plan P3b), brief AP3 left it to "the next packages", and none took
  it; the strike test's blows are the sword and the dagger.

### B3 to B5 (notes; `parts/B.md` has each in full)

- **B3. Only a hand holds the line.** `max_fx_draw_ms` is read only under `--gate-fps`
  (`scripts/check-look.sh:210`), which no lane passes (`.github/workflows/gates.yml:101-102`);
  the gate's `look:` line names neither the adapter nor the load, and on this machine the
  client without `WGPU_POWER_PREF=low` takes the GTX 1070 Ti, which pays 0.49 ms where the
  iGPU the line is written for pays 0.79 (LOOK.md 13.6).
- **B4. "128 (the commonest size)" is not** (FEEL.md 386-387, fx.rs:1595): of the 23 shapes in
  `abilities.toml` radius 160 occurs four times, 128, 96 and 200 three times each; as drawn
  (a cone as a disc of its length) 200 is the commonest. The first kit's own areas are 96 and
  128, so its gate is not misled; the sentence is.
- **B5. What the online frame pays that no bench sees** (older than 205): the shadows are
  built into a new `Vec` every frame and spliced in front of the effects' vertices
  (`crates/gm-client/src/app/frame.rs:751-753`; the bench appends, `headless.rs:253-255`);
  `aspect_ring` allocates a `Vec` a body a frame (fx.rs:1377-1380); bullets' marks, fires, the
  shut rooms' edges and the numbers are in no bench.

### M4 to M7 (notes; `parts/M.md` has each in full)

- **M4. A line's numbers are believed as the manifest has them.** `Book::new` takes `pitch`,
  `vary`, `gain` and the layer's numbers raw (sets.rs:100-114); the clamps at
  `sound/mod.rs:318-323` and `mixer.rs:174` pass a NaN: natively the voice's cursor is NaN and
  every sample the mixer renders is no number until a zone is left
  (`ra1_a_pitch_that_is_no_number_is_played`, run again here: `after a minute: 1 voice(s)
  playing; of the next second's 44100 samples 44100 are no number`). Of 129,312 single-bit
  turns of the committed manifest 117,000 still read as a manifest (no checksum) and 608 give
  a number the check would refuse. Small by itself; the recipes will carry sizes and counts
  into vertex buffers the same way: the reader should hold the check's ranges from its first
  day.
- **M5. The sets are charged to the skin's cap, 19,321 bytes left**
  (`crates/gm-tools/src/budget/art.rs:112-120, 230`; `budgets.toml:154`): a kit's sets weigh
  about 1,610 bytes, two fit, eight only if the skin stops growing, and the recipes will not.
  The architect knows the cap (answer 6 to AP5); the comment with the bytes left was lost in
  merge 06b84224.
- **M6. What the content check lets through**: a set no row names (a kit row that forgot
  `sound` is heard by its verbs' sets and nothing says so), `pitch = "charge"` on a beat that
  is no cast, a `verb/` set with no line, `stop` naming its own beat, `most = 32` against a
  frame of 8 (`patches/M-sounds-check-lets-through.patch`).
- **M7. Small things**: the "bound before anything is allocated" runs after the decode and
  `SoundLine.stop` has no bound (a million beats, 141 KB, reads `Ok` and allocates 25 MB);
  the patches' code is in gm-model and their twenty pins in gm-client, so `cargo test -p
  gm-model` is green with a patch changed; a row's own set with a line of an unknown patch is
  silent on that beat and does not fall back to the verb's; the manifest's format is not in
  COMMON.md 2's list of numbers the orchestrator takes (two branches that each take 11 merge
  cleanly into a third shape).
- **Seen by the fork in the main seat's files** (and so here): a bolt's or an area's ability
  is "what its owner last acted" (cues.rs:395-403, 470-479): with kits' own sets a Fireball in
  flight whose caster has swung since is heard by the sword's set.

### R5 to R10 (notes; `parts/R.md` has each in full)

- **R5. Every native online frame builds the script's view of the game, script or no script**
  (`crates/gm-client/src/app/online.rs:579-580`, `598-650`: a `Vec`, a name for every body by
  `name_of`, which formats a `String` and searches the words, a sort; dropped again every
  frame, `app/frame.rs:125`): some forty allocations a frame for sixteen bodies on every
  desktop client. Not measured. Cure: return at the top of `script_seen` when no UI script
  runs. (Read again here: the call is unconditional.)
- **R6. `--sound-trace`, `--sound-dump` and `--ui-script` do nothing under `--headless`,
  without a word** (`crates/gm-client/src/main.rs:686-687`, `headless.rs`): the run exits 0 and
  writes the picture alone. COMMON.md 1's "headless/offline runs with `--sound-dump FILE.wav`,
  which play nothing" names a recipe that renders no sound at all: a reel and a trace need a
  window on an Xvfb stage.
- **R7. More than 64 commands waiting at one render: the trace names a sample a block early**
  (`crates/gm-client/src/sound/mixer.rs:63-83`; `patches/R-trace-64-commands.patch`, run again
  here: fails with `the WAV sounds again from this sample: Some(353)`). Nothing today; it is
  the one case where "with a dump the place is exact" is not true.
- **R8. A key pressed again before a tick has read its earlier press is refused, by the frame
  rate** (`script/stage.rs:586-588, 645-658`): a reel written on the software GPU at one tick
  a frame fails at 144 frames a second in a town.
- **R9. The trace swallows its own I/O errors** (`sound/mod.rs:388, 598, 619, 632`): a run
  whose trace could not be written ends `ui-script: ok` with a short file.
- **R10. What the trace and the reel cannot carry yet**: a stopped voice has no id and no
  line, and a stolen voice is cut without a line; a dump has no air and both trace proofs lean
  on that, so a music bus must be off in a dump or be in the trace; a burst cannot hold the
  frame that met its `wait` (the line after a wait runs a frame later); two bursts cannot be
  joined (the second waits for the first to be written).

### For what is coming (point 6; the main seat's files)

- **A voice that must be stopped.** The mixer's commands are `Cue`, `Loop`, `Master`, `Quiet`
  (`crates/gm-client/src/sound/mixer.rs:22-41`); a voice has no name, and `Sound::start`
  keeps none (`crates/gm-client/src/sound/mod.rs:305-332`). AP6a's stop needs an id in
  `Command::Cue`, a `Stop` beside it, and the scene's memory of which voice a body's beat
  started. Two things it will meet: a voice is stolen by gain alone (`left + right`,
  mixer.rs:183-199), so a `travel` or a charge still running can be taken by a nearer step,
  and its later `Stop` must not stop the thief; and the queue is taken at most 64 commands a
  block (mixer.rs:63-83), stops included.
- **A second bus for music, with ducking.** There is one pool of 32 voices, one master gain
  and one soft clip (mixer.rs:124-135, 278-279). A sequencer's notes in that pool are stolen by
  a fight (the quietest voice goes, never a loop) and stopped by every `Quiet`, which a zone's
  welcome sends (`on_welcome`, online.rs:817). Music needs voices of its own (or a bus field
  on a voice that the thief respects), a gain of its own, and `Quiet` to leave it alone; the
  trace's "renders its dump again to the bit" proof then needs the bus in each line.
- **A beat chosen by damage kind.** `Hit` names no ability and no kind (PROTOCOL.md 8;
  `on_hit`, online.rs:1651-1688). The hit's set is its striker's last acting
  (`Scene::struck`, cues.rs:803-811): a Burn's pulse is heard by whatever its caster did last.
  A `hit` by kind needs the kind on the wire (FEEL.md 9, owner's 3) or a table of the
  striker's ability's damage kind, which is wrong for every lasting harm.
- **A pose held without the simulation noticing.** `hit_stop` is read from the rows and used
  by nobody (`crates/gm-core/src/vocab.rs:420`). The animator's clock is its own (`self.t +=
  dt`, `crates/gm-model/src/anim.rs:755`) but a stance's end is the zone's: a hold of 30 ms in
  a swing of 60 is cut off by the recovery's change of stance, which starts a new clock and a
  fade (anim.rs:740-746; the study's 6.2 plans it so), so the held half of the swing is never drawn. The effects age by
  the frame's one `dt` (`Effects::begin`, fx.rs:769-800) and a slash does not know whose it is
  (fx.rs:413-420): a held body's slash sweeps on. And for a blow taken, which frame the hold
  begins on is F2.
- **A camera impulse.** The frame's camera is made in `App::seen` (online.rs:565, 2042-2048)
  before `App::told` shows the frame's words (online.rs:568): an impulse started by a shown
  word moves the camera a frame after the spark unless the camera is made after the words or
  the impulse is added where `own_view` returns it (online.rs:581).

## What was checked and found sound

- **The one clock in bad weather (PR 203, 204; FEEL.md 3.1 to 3.3, 3.5's "once").** The same
  patch's weather test: in all eight weathers, 4,368 cases, every blow made one slash and one
  strike's sound, in one frame with the clip's strike, or neither; every hit was shown once
  and heard once; the shown tick (`gm_net::client::Shown`) never went back. A snapshot that
  comes after a newer one is dropped by `ClientState::on_snapshot` (client.rs:438-441), the
  sound reads each sample once by its tick (`Scene::sample`, cues.rs:450), the effects go by
  the frame before (`Effects::fighter`, fx.rs:937-943), and the words are taken out as they
  are shown (`Told::due`'s `retain`).
- **The own blow refused or staggered between press and strike (FEEL.md 3.3).**
  `ra1_the_own_blow_stopped_before_its_strike_never_struck` (same patch): the zone's word
  that no script runs, or that the body is staggered, at every tick from 2 after the press to
  past the strike, both rates, three frame rates, seven phases: 966 cases, 0 wrong; 488 struck
  before the word came (one slash, one sound, one frame), 478 never struck (none of either).
- **`gm-net` for everybody (PR 203).** Its change to the crate is one line of
  `ClientState::others_at` (`crates/gm-net/src/client.rs:938-939`: the state of a pair of
  samples is the earlier one's) and a test that can fail (`a_sample_s_state_takes_effect_at_its_own_tick`).
  The mover, the ring, `reconcile`, `latest_boxes`, `latest_nearby` and `solids` read the
  newest sample and are not touched: prediction and reconciliation are the same bits. A bot
  reads at whole render ticks (`crates/gm-bot/src/bot.rs:495-496`, `aim.rs:100-102`): in the
  full-rate band, with a rest sample a tick before every change, both rules give the same
  state, so a guard raised at a wind-up within `SPAR_SIGHT` is raised on the same tick; a
  body in the half band is read 1 tick later than before, in the far band 3 (1 in a town).
  Under loss the nearer sample was a tick early where the rest sample is two back; now it is
  on the sample's tick. The replay viewer turns at a frame's tick (`crates/gm-replay/src/play.rs:43-47`,
  with a test that can fail). The server's tests read others' places, and in one file
  the party's health, at the render tick: nothing of a stance. Run here: `cargo test -p gm-net
  -p gm-replay` (46 + 1 and 1 + 11 passed). Not run: gm-bot's and gm-server's tests.
- **The words' queue (PR 204).** `Told` is bounded at 256 (`crates/gm-client/src/fx.rs:678-686`),
  cleared at a travel (`online.rs:1754`) and dropped with the connection (`hang_up`); a word is
  taken out when shown; a healing whose body is not in the frame is dropped the same frame
  (`online.rs:2822`); `Effects`' maps by entity id are pruned every frame (`fx.rs:1228-1233`)
  and the flashes run out. Nothing found that grows without bound. (A frame that does not run
  `told`, a map on its way, lets the queue fill to 256 and drops the oldest; the next frame
  shows what is due at once, as it did before the queue.)
- **The own bolt, heard once (PR 203, 204).** `Tracer::landed` answers once (`fx.rs:486-490`);
  the zone's copy of a predicted shot is silent coming and going (`Scene::sample`, cues.rs:417-419,
  `removed`, cues.rs:606); a shot the prediction did not make is heard when its copy comes.
  The strike test's 168 cases pass. (What is not sound in it: F3.)
- **Desktop only (PR 208; part R).** Every addition to `script.rs`, `screens.rs`,
  `frame.rs`, `online.rs`, `app/mod.rs`, `start.rs`, `main.rs`, `sound/mod.rs` is under
  `cfg(not(target_arch = "wasm32"))`; the browser's `run_script` is the old path (726c2263).
  The fork built both browser targets (`cargo build -p gm-client --locked --target
  wasm32-unknown-unknown --profile web`, plain and `--features webgl`; 0 warnings from `cargo
  check` on each) and neither `.wasm` holds any of thirty words of the reel. Dead in a
  browser and not gated: `cues::Rule` with its two tables of names and `Effects::bolts_drawn`.
  The sizes "to the byte" were not measured again.
- **The reel as built (part R, by reading and by its own tests: 12 passed, 1 ignored).** The
  burst's first frame and its numbers; names and paths (`/`, a leading `.`, spaces refused);
  `repeat` (N to 10,000, a nest's product checked before it is multiplied, a missing or stray
  `end` refused); no key up unread; the trace's sample exact up to 64 commands a block, for a
  layer, a stolen voice and `quiet`.
- **The effects' bench (PR 205; part B).** The fight is the frame number's alone; `none` and
  `all` differ by the effects alone (two 1920x1080 captures of frame 99,
  `captures/RA1/B-crowd-fx-{none,all}-frame99.png`); without the flag the crowd is what it was;
  LOOK.md 13.6's triangle tables are the code's to the digit
  (`patches/B-sound-the-documents-numbers.patch`); bad input to `--crowd-fx` is refused in a
  sentence; the gate's arithmetic is right when its runs are good.
- **The sound sets (PR 210; part M).** The scripted fight's "to the byte" is true and its pin
  derived (the fight ported to 72e8c9b1 renders the pinned hash: `patches/M-fight-on-72e8c9b1.diff`);
  the twenty patch pins equal cd0c1f6f's; damage cannot make the manifest's decode panic or
  allocate without bound (peak 47,634 bytes against the 16,164-byte file); the manifest is
  read before any zone's pack in both builds; nothing indexes with a manifest's or the wire's
  number without a `get`; a set's lookup is two indexed reads; inside one format a newer or
  older table degrades as CONTENT.md promises; the check's refusals are complete against
  SOUND.md 2.1 and CONTENT.md 5.1.

## What was not read

- **The main seat (PR 203, 204, the cue path).** Read in full: `crates/gm-net/src/client.rs`
  without its tests; `crates/gm-client/src/app/online/strike.rs`; `crates/gm-client/src/sound/cues.rs`
  1-880; `sound/mod.rs` 1-475; `sound/mixer.rs` 1-330; `crates/gm-replay/src/play.rs`;
  `crates/gm-client/src/net/native.rs`; of `app/online.rs` the frame's steps (lines 1-700,
  762-1081, 1640-2100, 2100-2530, 2576-2870); of `fx.rs` lines 345-1240 and the tests' helper
  and slash test. Not read: the rest of `online.rs` (the screens', the market's and the
  party's handlers, `own_view`, `own_body`); `fx.rs`'s mesh primitives, shadows, rings and its
  other tests; `cues.rs`'s tests; `sound/device.rs` and `sound/web.rs`; `avatars.rs` (how the
  client drives a body's animator: F5's part on the clip is by `gm-model/src/anim.rs`'s lines
  and the tester's frames, not by a run); `gm-net`'s other files (`bands.rs`, `snapshot.rs`,
  `control.rs`, `link.rs`), which these pull requests did not change; `app/hud_view/state.rs`
  beyond `hud_hit`; commit 2753a960's counter beyond `combo_counted` and its use in `told`.
- **The first owner's pull requests in the range** (190 `Shown`, 199 the control stream, and
  the rest) were read only where the abilities' code leans on them.
- **Documents.** Read: FEEL.md whole; SOUND.md 1 to 3, 6, 7 to 9; CONTENT.md 1 to 3 (the look
  fields), 5, 6; PROTOCOL.md 5, 7, 8; CLIENT.md 9, 9.1; the briefs AP3, AP4, AP6a; the reports
  AP3, AP4 (after the code) and T3's first sections; the study A1's 6, 9, 10. Not read by the
  main seat: LOOK.md, MODELS.md, SOUND.md 4 and 5, A1's 3 (the forks read what their parts
  name).
- **Not run by anybody of this seat:** the real client (no stage slot is this seat's: every
  finding about a frame is from the tests' model of it or from the tester's recorded frames),
  `scripts/check-sound.sh`, `scripts/check-look.sh`, `check-web.sh`, the tests of gm-server and
  gm-bot, the whole suite, any release build.
- **Parts B, M and R** say what they did not read in `parts/B.md`, `parts/M.md`, `parts/R.md`.

## Working log

- 22:42 started; read COMMON.md and the brief. (The times of this log were written by hand and run up to ten minutes ahead of the machine's clock: the review ran from 22:42 to 23:24 by `date`.)
- 22:50 contracts read (FEEL.md whole, SOUND.md 1-3 and 7, CONTENT.md 3 and 5, PROTOCOL.md
  5, 7, 8, CLIENT.md 9 and 9.1), briefs AP3 and AP4.
- 22:48 three parts handed to forks of this seat, each in a scratch copy of the tree
  (`scratch/RA1/tree-{M,R,B}`),
  each writing `drafts/review/RA1/parts/{M,R,B}.md` as it goes:
  M = PR 210 (manifest format 10, sound sets, content check); R = PR 208 (the reel, desktop
  only); B = PR 205 (the effects' bench, fx.rs frame cost). The main seat reads PR 203 and 204
  (gm-net, online.rs, fx.rs Told/Tracer, cues.rs, strike.rs, gm-replay) itself. What the forks
  return is verified here before it is merged into the findings.
- 22:55 read by the main seat so far: gm-net/src/client.rs (whole, non-test), online.rs
  (online_frame, zone_events, on_hit, on_killed, take_travel, predict, seen, told, other_body,
  hear, own_stance, own_bolts, own_launches, marks), fx.rs 345-1240 (Told, Effects), sound/cues.rs
  1-880, sound/mod.rs 1-475, strike.rs whole, net/native.rs. Test build of gm-net and gm-client
  is done in the checkout (`target/`, 45 s with sccache).
- CANDIDATES to prove or drop (not findings yet):
  C1 f32 ticks: `Seen.t = t.floor() as f32` (online.rs:2054) feeds `Told::due(t: f32)`
     (fx.rs:713-737, `w.stamp as f32`) and `read_tracks(render_tick: f32)` (sound/mod.rs:71-126,
     `tick as f32 > render_tick`); the picture takes the f64 (`others_at(seen.at)`). Past 2^24
     ticks (72.8 h at 64 Hz, 9.7 days at 20 Hz) a whole tick is not a single any more: the sound
     and the words go a tick (later 2, 4) before the picture. Show with the strike test at a
     base tick of 2^24 and 2^25.
  C2 a blow on the own body is now at two moments: the own stagger (pose, `stagger` cue), the
     own health bar, the knock-back and the own death come as the snapshot comes
     (`own_anim_of`, `Scene::own` anims, `c.own_health`), the word's spark, number, red edge and
     `hurt` a render delay later on the striker's drawn strike. Not in the strike test (own
     record stays IDLE). Matters for hit-stop and the camera impulse "for blows taken".
  C3 `Shown` (PR 190, first owner) is what online_frame draws through; strike.rs draws with
     `render_tick` (stepped). FEEL.md 8 says "as online_frame draws it". With the stepped tick
     a growing delay (a gap) steps the render tick back: a second slash for one blow?
  C4 `read_tracks` walks every sample of every track every frame (up to 64 a track): a hash
     lookup and a dequantize each; measure for 100 tracks.
  C5 a hit by a far body whose wind-up was not sampled (loss) or that has none (charge, a cast's
     release) is shown before its drawn strike: the hold only knows WINDUP.
  C6 words of the own hand wait for ANY own bolt inbound to their place (a Burn's pulse on the
     body a Firebolt flies at): pre-existing for spark and number (`age: -wait`), now the sound
     and the counter too. Note only.
  C7 `FromZone::Impact` (a bullet's mark) is shown as it comes, not stamped. Note only.
  C8 `Effects` is not reset on a zone change (`take_travel` clears `told` only): `seen` of the
     last frame of the old zone meets the new zone's ids (ids start again in every zone).
  C9 a short-lived bolt of another body whose removal is never listed (PROTOCOL.md 7.3) keeps
     its track for ever and its end is never heard (`removed_at` is the only trigger).

- 22:58 F1 (single ticks) and F2 (own body, two moments) proven with patches and written above.
- 23:10 F3 (own bolt out of sight heard as landed) written. gm-net 46+1 and gm-replay 1+11 tests pass at 673404b5; the six strike tests pass (5.05 s).
- 23:10 F4 (the hold in bad weather) written, with what the weather tests found sound. Fork B (PR 205) is back: its findings are in parts/B.md, to be verified and merged.
- 23:14 Part B merged (B1 run again here and seen; B2 to B5 as the fork showed them).
- 23:12 F5 (the slash and the clip a frame behind; the strike test blind to both) written. Read brief AP6a and report T3 (the tester's): T3 already knows the frame, and that a hit within 0.3 s of the last is unheard with the cut-off on float rounding (`cues.rs` 791-795: the same singles as F1).
- 23:15 F6 (own blow after a dash) written. Reports AP3 and AP4 read after the code: AP4's was written by the orchestrator (the coder was cut off at 16:54); the architect decided at 17:40 that an area is drawn from its own tick (FEEL.md 9 still lists it as open: to note).
- 23:22 Notes N1 to N9 and the main seat's part of point 6 written. Waiting for forks M and R.
- 23:22 Part M merged (M1, M2's silence and M4 run again in the checkout: same output; M2's decode order read).
- 23:24 N10 (the Charge), "what was not read" written. Fork R still running (load average 43 at 23:18: no build started here meanwhile).
- 23:27 Part R merged (R1's two tests and R7's run again in the checkout: same failures; R3 and R5 read again). All three forks are in.
- 23:35 The findings sorted by cost, the index and the judgement written. The scratch copies and the checkout's `target/` removed; the checkout is clean at 673404b5.
