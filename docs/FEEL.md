# How an ability feels (v0: the standard, and how it is proved)

When a key is pressed the body commits, the world answers, and the player can tell without
reading a number what was done and whether it landed. Somebody watching can tell a fire
spell from a water one and a heavy blow from a quick one, and has time to react. This is
the contract for that: the standard every ability meets, the one clock its picture and its
sound keep, where its look and its sound come from, and how any of it is proved to a
person, since feel is judged by people and never merged on metrics alone (PLAN.md 11.6).

**Status (2026-12-24).** v0, written before the code from a study of the client at `main`
01c8fb99. Sections 1 to 3 are the owner's order. What changes a rule written elsewhere
(docs/SOUND.md 1.3 and 6, a budget line, a byte on the wire) is listed in section 9 and
waits for him. The contracts this one leans on keep their own detail: docs/SOUND.md (how a
sound is made and mixed), docs/LOOK.md 13 (effects), docs/MODELS.md 9 (clips),
docs/VOCABULARY.md (verbs), docs/MATRIX.md 8 (statuses).

Code follows this document; a change to either goes in one commit.

## 1. The standard

Every ability, in all three control styles (Action, Classic, First Person), in the native
client and in both browser builds:

1. **Anticipation that reads.** A wind-up or a cast shows on the body and in the world
   from its first tick, inside the timing the server already has. An area and a cone show
   their true shape and reach before they land.
2. **One strike moment.** The clip's strike, the effect and the sound start on the
   server's strike tick, within one rendered frame of each other (section 3).
3. **Confirmation.** A hit answers on its target in the frame the hit is known to have
   landed: a flash, a spark, the number, a hit sound by damage kind, the authored hit-stop
   shown as a hold of the pose, and a small camera impulse for heavy blows given and
   taken, with a setting to turn it off.
4. **Identity.** Each of the six elements (fire, water, grass, electric, ground, air) and
   the three physical kinds (slash, pierce, blunt) has a colour, a shape language and a
   timbre of its own, written down once (section 5) and used everywhere. Each lasting
   status can be seen on a body.
5. **Follow-through.** Recovery reads as recovery. A miss looks and sounds like a miss.
6. **The same everywhere.** First Person has no arms: section 6 says what a first-person
   blow or cast shows.

Timing is the server's and combat numbers are frozen (docs/START.md 1): a clip is
stretched to the ability's ticks, and nothing here hides, shortens or lengthens a wind-up.

## 2. The beats

What is dressed, in the order it happens. Each beat has a look and a sound.

- **A spell**: the cast (the hands glow in the element's colour for as long as the cast
  lasts); the release (a gesture); the travel (a missile with a trail, or an area filling
  its true shape); the impact (on what was struck); the mark (what stays on a body while
  an effect holds).
- **A blow**: the wind-up; the strike (each kind of weapon swings and sounds differently);
  the impact (a hit unlike a miss, a parry or a block; the struck body flinches, harder
  under a heavy blow); the recovery.

## 3. One clock

A picture and a sound belong together when they are made from the same moment. The rules:

1. **A sample's state takes effect at its own tick.** A body's discrete state in a
   snapshot (its stance, the ability it acts, the flags that switch its look, its
   statuses, the health the wire carries for it) takes effect when the render tick
   reaches that sample's tick: for the drawn pose, for the effects and for the sound
   alike. Its place and its angles still glide between the two samples around the render
   tick (PROTOCOL.md 7.3). (Before this contract the picture took the nearer of two
   samples, half an interval early, and the sound waited for the tick: up to 47 ms apart
   for a far body at 64 Hz.) The clock is one however long the zone has been up: the
   render tick is handed on as a double, and the whole tick it has reached, which the
   words and the sound compare with a sample's tick and a word's stamp, as a whole number
   (a single holds every whole tick only to 2^24, 72.8 hours of a zone at 64 Hz; 9).
2. **The strike is the swing's first tick.** For another body it is the tick of the
   sample that turns its stance to the swing, or, for a blow shorter than its band's
   interval, whose wind-up's next sample is its recovery's, the tick of that sample. For
   one's own body it is the predicted tick on which the blow becomes active. The clip's
   strike mark, the slash and the strike's sound are made on the first frame whose tick
   has reached it: the render tick for another body, for one's own the predicted tick the
   frame shows it at. A blow whose swing no frame drew (it was shorter than a frame)
   struck between two frames: the frame that draws its recovery makes its slash, as its
   clip passes the strike and its sound starts there (a wind-up straight to a recovery is
   a swing, as SOUND.md 3 hears it). Made is drawn (2026-12-24): that frame shows the blade
   and the cut, not only their bookkeeping. A slash is a frame old as it is made, so its
   first frame draws the blade leaving; the drawn pose's fade out of a wind-up (into the
   swing, or straight into the recovery) starts at its fastest and settles (it eases out,
   where other stances' fades ease in and out), so the strike's frame shows the arm turned
   toward the swing.
3. **The own body is heard when it strikes, not when it begins.** A wind-up may have a
   sound of its own; the strike's sound is at the strike. A blow whose script stops
   running before its strike (the zone's stagger, a refusal, a death) never struck: it is
   neither drawn nor heard.
4. **A thing is heard once.** One's own bolt sounds at its predicted release and not again
   when the zone's copy arrives; its impact sounds when its drawn flight ends: on the
   frame the bolt drawn from the hand meets the world or a body in the picture, or comes
   to where the zone's bolt stopped short of its time, there; and not again when the
   zone's copy goes (the client tick that fired the shot tells them apart).
5. **A message is shown when the picture reaches it.** What the zone says on its reliable
   stream about a blow (a hit, a heal, a parry, a broken guard) is stamped on arrival
   with the zone's tick as the client reckons it then, the newest snapshot's tick and the
   whole ticks from the frame's poll that took that snapshot to the poll before the word's
   (since 2026-12-25, 9: never past the word's own tick; the newest snapshot's tick alone
   was early by however far the snapshots lagged), and shown, in every form it
   takes (spark, flash, number, sound), when the render tick reaches that stamp: on the
   drawn blow, once. A blow of
   another's hand is not shown before its striker's drawn strike. Its word waits for a
   strike of its striker's that is still to be drawn: for as long as the striker's track
   holds, ahead of the render tick, a sample that turns it to the swing or ends its
   wind-up. While the striker winds up (drawn so, or in a sample ahead) and the wind-up's
   end has not come, the word waits at most a far band's interval past its stamp (6
   ticks at 64 Hz, 2 at 20 Hz: without loss the strike's sample comes that much after
   the swing's tick at most). So the rule holds in a wire without loss, and with
   snapshots lost, late and out of order as the strike test's eight weathers have them
   (8). It gives way only where the client has no sign of the strike when the word is
   due: as the render tick reaches the stamp the striker neither winds up nor has a
   strike ahead, or the count runs out and the wind-up's end has still not come. As
   measured (9), that takes a hole just before the swing (two snapshots in a town, five
   for a far body at 64 Hz), snapshots that fall 80 ms or more behind the zone's stream
   just before it (120 ms when they are behind for good), or seven in a row lost from
   the swing's on for a far body at 64 Hz. The hit is then shown before the drawn strike
   for as long as the strike's sample is still on its way: 133 to 250 ms at most in the
   strike test's four worse weathers (8). The word's forms are the only ones: a fall of
   the health the wire carries shows nothing of its own, since every loss of health is
   told as a `Hit`. Every body
   the blow took health from is lit; its sound is heard where the wire carries the
   body's health, as before. One's own hand's word is shown as it comes (9, 2026-12-24),
   a bolt's when the drawn bolt gets there. So is a word of a blow on one's own body (9,
   2026-12-24, the architect's on review RA1's F2): its stagger, the health the bar reads
   and its knock-back come with the snapshot and cannot wait, and the spark, the number
   lost, the red edge and the `hurt` come with them, not on the striker's drawn strike.
6. **A hit is felt in the picture alone** (2026-12-24, AP10). When a word of a hit is
   shown, the poses of the body struck and of another body's striker drawn in its swing are
   held for the blow's `hit_stop` (the row's, in whole ticks of the zone's rate;
   VOCABULARY.md 5.1): the animator is advanced by nothing from the end of the word's frame
   for that long, and a change of stance ends a hold at once, so the next stance begins on
   its own tick (a hold eats drawn motion, never timing; a swing's hold never reaches into
   its recovery). A body is held at most 100 ms in any half second (RA2's G2: holds that
   would take more are cut). A blow a guard took part of holds its striker alone; the own parry holds
   the parrier and the striker it turned, 60 ms. **One's own striker holds on the zone's
   word** (the architect's decision on RA2's O1, 2026-12-25, `OWN_HOLD_ON_TEST` false): a
   heavy blow of one's own is held, once, when its word is shown, while the own body is drawn
   in that blow's swing or its recovery (the word comes a round trip after the strike, so its
   hold falls in the recovery), and the camera's nod comes with it; a light one does not hold.
   (The client's own test of the blow, which is the zone's geometric test, held with no hit
   in 8% of the blows on a link of 100 ms and 44% against a body that dodges: the zone refuses
   a dodged blow after its test.) Everything else that says the blow landed (the number, the
   spark, the sound, the struck body's hold) waits for the word, as before. In
   the first person the view model is held with the own body. A heavy blow (the row's
   `heavy`, or a wind-up of 250 ms or more in the zone's ticks) and a shove (a knockback of
   200 or more) are told apart by their numbers alone. The body struck **flinches** after its
   hold: a clip laid over whatever it is doing, for the clip's own length (the set's `hit`;
   `hit_heavy`, when the set has it, under a heavy blow or a shove from in front of it), not
   under a blow a guard took part of, nor on a thing, a body on the ground or a stagger,
   whose own row lays the flinch. What the zone says of a blow on the own body (a hit of
   another's hand, the own parry) is felt **as it comes** (the architect's F2, 2026-12-24:
   the own stagger, the bar and the knock-back come with the snapshot already): the own
   body's hold, its flinch and the camera's jolt are made then, by the striker's newest
   record; the striker's hold still waits for its drawn strike. **The camera jolts** for a
   heavy blow given and taken: angles only, added to the view's yaw and pitch after the
   camera's place is made, in all three styles (SOLDIER-KIT.md 2.5: the own heavy blow nods
   the view 1.2 degrees down as it lands, with its hold; a heavy blow taken snaps it 1.4 up
   and 0.8 away from the side it came from; a shove taken, 0.6 up; a knockdown, 2.5 up on its
   first frame drawn; each falls to a third in 0.08 to 0.12 s, summed while they last and held
   to 1.5 degrees, one taken in a quarter of a second at most: the architect's bounds of
   2026-12-25, RA2's J1). On by default, small, with a box on the settings page to turn it off
   (CLIENT.md 8, `jolt`). **A pulse is no blow** (2026-12-25, RA2 P1): the wire's word of a
   hit carries no kind, and a lasting harm's pulse is a word of its giver's hand, so a word
   stamped on the zone's pulse tick or the tick before it (its whole seconds) about a body
   that carries Bleed or Burn is taken for a pulse's and is felt by nobody: no hold, no
   flinch, no jolt (`a_pulse`), until the wire carries the kind. Nothing of the simulation or
   of the prediction reads a hold, a flinch or a jolt, and the frames carry the aim made
   before the jolt; but a Classic click is read through the view as drawn (RA2's N3: what is
   under the pointer is where it lands), so a walk or a placed cast begun by a click during a
   jolt goes where the jolted picture showed it, up to 1.5 degrees off where it would go with
   the jolt turned off.

## 4. Where a look and a sound come from

Sound and look are content. An ability's row names a **sound set** (its `sound` key: which
patch, pitch, gain and layer each beat plays) and an **effect recipe** (its `fx` key: what
each beat draws from the row's own shape, reach and element); `gm-tools content check`
refuses a name it does not know. Patches stay code, synthesised at start, pinned by hash,
the same bytes in the native and the browser build (docs/SOUND.md 1.2). The sound sets are
built (2026-12-24, AP5): `assets/content/sounds.toml`, a line a beat (SOUND.md 2.1); a row
without `sound` is heard by its verbs' sets, which are the sound of before the table, and the
client's cues of today (SOUND.md 3) are those sets' beats. The effect recipes are built the
same way (2026-12-24, AP8): `assets/content/fx.toml`, a sub-table a beat and a line a layer
(LOOK.md 13.14); a row without `fx` is drawn by its verbs' recipes, which are the look of before
the table, to the bit. Effects stay unlit
triangles (docs/LOOK.md 13) unless this document argues for more with a frame cost. Clips
come from the two CC0 libraries or are keyed on the rig (docs/MODELS.md 9). The ability in
use is already known to every client while it is wound up, swung, recovered or cast, so
none of this needs the wire; what would is in section 9.

## 5. Identity

(Comes with the designer's package: a colour, a shape language and a timbre for each
element and physical kind; what is seen and heard for each status, a hit, a block, a
parry, a miss and a heal.)

Three rules of it are decided and built into the recipes' format (2026-12-24, the architect's
answers to the first two kits; LOOK.md 13.14):

1. **An ink is three tones, written in sRGB and converted once to linear light before a
   vertex.** The frame is an sRGB surface and the effects blend in linear light; written as
   they stood, the colours of before the identity drew pale. A colour of before that a recipe
   replaces goes with it; one that no recipe replaces yet keeps what it is drawn in today
   (the table writes those `light = "linear"`).
2. **An ability whose point is a status is drawn in the status's ink**, not its damage's.
3. **Whose a thing is (one's own, an ally's, a foe's) is the pattern of a rim** (whole,
   dashed, in teeth), never its colour: a layer says the sides it is drawn `for`. The fill and
   the rim take the ink of what the ability is, whoever uses it.

## 6. First Person and Classic

(Comes with the first kit: what a first-person blow and cast show without arms; what
Classic shows of another body's targeted area.)

## 7. The audit table

`docs/abilities/AUDIT.md` (its source `audit.toml` beside it; named `docs/FEEL_AUDIT.md`
here until 2026-12-27, a file that was never committed) has one row for every ability as
they stood on 2026-12-24, before this work: who has it, its verbs and times, and
for each of clip, effect, sound on use, sound on hit, telegraph and status visual what
there is and what is aimed at. It is closed body by body: the kits of the eight bodies
first, then the staff's elements, then the creatures. It is finished when no cell is empty
that is not marked "by design, because". Where each kit stands today, by hand, and what
making the table again from the game's tables takes: `docs/HANDOVER-ABILITIES.md` 3.

## 8. How it is proved

- **The strike test** (`gm-client`, `app/online/strike.rs`): one scripted body (idle, a
  wind-up, a swing, a recovery, idle) sampled as the wire samples it in every update band,
  at 64 Hz and at 20 Hz, drawn at 30, 60 and 144 frames a second. On every frame the drawn
  state, the effects and the sound are asked what they do. The clip's strike, the slash
  and the strike's sound fall in the same frame, and that frame is the first whose render
  tick has reached the swing's tick. The same for one's own predicted body, and for a hit
  that arrives before its blow is drawn.

  As built (2026-12-24), `another_body_s_strike_is_one_frame`: the sword's and the
  dagger's ticks of the test pack (swings of 4 and 3 ticks at 64 Hz, 2 and 1 at 20 Hz);
  every band at both rates and every phase of each band's schedule, with the rest sample,
  each snapshot 40 ms on its way; seven offsets of the first snapshot within a frame at
  each frame rate: 546 cases. Each frame is drawn as `online_frame` draws it: the render
  tick from the time since the newest snapshot, taken through `Shown` and handed on as
  `App::seen` does (the picture at the tick, the words and the sound at the whole tick it
  has reached; so since 2026-12-25, 9), the drawn state of
  `ClientState::others_at`, the effects of `Effects::fighter` (which keeps rule 2's last
  sentence itself since 2026-12-24; `struck_stance` did, before it), an `Animator` over a
  made-up blow that stands still to its strike mark and moves after it (the first frame
  whose pose has moved is the frame the clip passed its strike, whatever the fades), and
  the same samples read into a sound scene (`read_tracks`, which `Sound::feed` is). It
  sits beside `online.rs` because it draws with what lives there; `check-sound.sh`'s test
  lines do not run it, the fast lane does. On the branch before rules 1 and 2 were kept,
  504 of its cases failed (9). `the_own_strike_is_one_frame`: the test kit's primary (the
  sword) pressed and predicted tick by tick as `App::predict` runs the ticks of a frame,
  at both rates, each frame rate and seven offsets of the clock within a tick: 42 cases.
  The own body is drawn by `own_anim_of`, its effects by `Effects::fighter`, its clip by
  the same made-up blow, and it is heard by `Scene::own` and `Scene::predicted`, against
  the first frame whose predicted tick has reached the blow's `active_from`. Before rule 3
  was kept all 42 failed (9).

  `a_hit_is_shown_on_the_drawn_strike_once` (2026-12-24): every case of another body's
  strike, its blow landing on the swing's tick on a body beside it whose health the wire
  carries, on a stranger, or on the own body, and the zone's word of it arriving with that
  tick's snapshot, just before it (as the zone sends them: the outcomes, then the
  snapshots) or just after: 3,276 cases. Each frame shows what is due as `App::told`
  does (`Told::due`, `show_hit`) before the bodies are drawn; the spark (counted where it
  is made), the light on the struck body (`Effects::flash`), the number and the sound
  (`Scene::struck`) all fall on the frame of the drawn strike, one spark, the sound once
  where the wire carries the struck body's health and never on a stranger (by the verbs'
  sets; a row that names a set is heard on a stranger too, 9); a blow on the own body, its
  spark, number, red edge and `hurt`, as its word comes (rule 5, since review RA1's F2), its
  striker held on the frame its slash is made (3.6); the strike's own moments hold as
  before. All 3,276 failed before rule 5 was kept (9). `the_own_hit_is_shown_as_its_word_comes`: the own sword pressed as above at a
  body in front of it whose health the wire carries; the zone a clock of its own, which
  runs the blow's first active tick once that client tick's input has come (40 ms on its
  way), says the hit then, and staggers the body and lowers its health from that tick:
  42 cases, every form on the frame the word comes, once, after the drawn strike and
  before the struck body's drawn reaction. All 42 failed before (9).
  `the_own_bolt_is_heard_where_its_drawn_flight_ends`: an own bolt drawn from the hand
  (`Effects::launch`, `heard_own_bolts`, `Effects::fly`, as `App::own_bolts`), the zone's
  copy spawned when the input comes and stepped forward by the shooter's lag (PROTOCOL.md
  7.4), ending on a wall in both pictures, on a body in both (with the zone's word of the
  hit), where the zone's bolt met something this client does not draw, or in the air with
  its time up; both rates, every frame rate and offset: 168 cases. The impact falls on
  the last frame the bolt is drawn, once (the air: never), and the hit on a body on that
  frame too. 118 failed before (9).

  `the_strike_holds_in_bad_weather` (2026-12-24, the first review's F4): the 546 cases
  of another body's blow and its hit on a body whose health the wire carries, drawn as
  `App::seen` draws (through `Shown`), in eight weathers: fair; each snapshot 0 to 30 ms
  late, so that some come after the next and are dropped; one snapshot in five lost; the
  snapshot of the swing's tick lost; three lost round the swing; every fourth snapshot
  25 ms late, after the next; the word 150 ms late; the snapshots 60 ms later from just
  before the swing: 4,368 cases. (The test's wire is full snapshots; a tick the band
  does not list, and a lost one, carry the last listed record that came, as a baseline
  would.) In every case: one slash and one strike's sound at most, both or neither, in
  one frame with the clip's strike; the hit shown once and heard once at most; the
  render tick never back; and the hit not shown before its striker's drawn strike.
  While the hold only counted ticks, 617 failed the last (9).
  `the_strike_is_one_moment_in_worse_weather`: four weathers in which rule 5 gives way
  (the snapshots 120 ms later from just before the swing; every snapshot 120 ms late;
  every snapshot of the wind-up lost; nine lost from the swing's on): 2,184 cases. All
  the rest holds in them, and the test says how often and by how much a hit comes before
  its drawn strike (349 cases today; 9). `the_own_blow_stopped_before_its_strike_never_struck`
  (rule 3): the own sword's blow, and the zone's word that no script runs, or that the
  body is staggered, at every tick from 2 after the press to past the strike; both
  rates, each frame rate, seven offsets: 966 cases, each struck once (one slash, one
  sound, one frame with the clip's strike) or never.

  `a_zone_days_old_strikes_in_one_frame` (2026-12-24, the first review's F1): the 546
  cases of another body's strike, and the 546 of its hit on a body whose health the wire
  carries (the word before its tick's snapshot), in a zone that has been up for 0, 2^24
  and 2^25 ticks when the blow begins (the case's ticks are counted from there, the
  bands' schedule with them): 3,276 cases. The picture is drawn at the render tick as a
  double, the words and the sound at the whole tick it has reached, as `App::seen` hands
  them on. While that whole tick was a single, 279 of the 1,092 cases at 2^24 ticks
  failed and 717 of those at 2^25 (9).
- **The reel**: for every ability a contact sheet of 1920x1080 frames (wind-up, strike,
  impact) and a line in a script that plays all of them in order for a person.

  As built (2026-12-24, package AP1; CLIENT.md 9.1): a desktop client's UI script keeps a
  burst (`shots N NAME`: N frames presented in a row, the first the one in which the line
  before took effect, and a table of each frame's number, time, render tick, own predicted
  tick and WAV sample beside them), presses a key without blocking (`press`, `release`),
  waits on the game (`wait stance|status|bolt`), repeats lines (`repeat N` ... `end`), and
  `dump` says every body drawn. The proof: Firebolt from a Sorceress in Classic at a training
  dummy 200 u away (stage slot 31, the software GPU at 1920×1080, load average 2; the
  pictures, the WAV and the trace in the team's `captures/AP1/` and `audio/AP1/`, with
  `PROOF.md`). The press's frame and the 39 after it came 10.6 ms apart. The first tick read
  the press 40.9 ms (4 frames) after it. The release's frame, 241.7 ms after the press, is
  the frame the cast's sound starts in, and it draws the bolt at the hand (the frame before
  it has the glow and no bolt). 13 frames (138.6 ms) later one frame draws the bolt at its end
  on the dummy with its number, and starts the impact's sound and the hit's at one sample:
  the zone's word of the hit is shown on the drawn bolt's end, as the strike test says, also
  with the control stream read beside the snapshots (main, 2026-12-24). The HUD's combo
  counter ("2 hits") was drawn 3 frames (32 ms) before that frame: the HUD kept the word as it
  came (9, AP4); since AP5 it counts on the frame the word is shown (9).
- **The kit's WAV**: one sound file per body's kit, rendered by the game
  (`--sound-dump`), with its onsets traced to the frames that show them.

  As built (2026-12-24, AP1): `--sound-trace FILE` beside `--sound-dump` names every voice the
  mixer starts: its frame, the sample of the WAV it begins at, the rule that made it, its
  patch, pitch and gains, whose it is and where, and `quiet` where every voice stops
  (CLIENT.md 9.1). A test finds every traced patch in a rendered dump to the sample; on the
  proof's own files the trace rendered again through the mixer is the dump to the bit (8
  voices, 1 quiet, 119,895 samples), a voice that begins under another's tail too.
- **The effects' cost**: a bench that draws a crowd with its effects on and off, on an
  integrated GPU and on the software GPU, against a line in `budgets.toml`.

  As built (2026-12-24, LOOK.md 13.6): `gm-client --crowd N --crowd-fx KINDS` makes the
  offline crowd fight through the online frame's own effects, each member on a round of two
  seconds that is a function of the frame's number and its index (a blow, a cast and its
  bolt, an area, a blow landing on it), drawing the kinds asked for (`rings`, `shadow`,
  `wedge`, `slash`, `bolt`, `area`, `hit`, `all`, `none`) over the same bodies; the
  `bench:` line and `--report` count what a frame's effects drew and uploaded (`fx_tris_*`,
  `fx_bytes_*`). Its tests: the fight draws the same vertices for the same frame number
  twice, begun at any frame (a round of it behind every frame), and a frame drawn again,
  every round what the one before drew from the first; each kind alone, all of them the sum;
  without the flag the crowd plays what it played; an online frame draws through `fx.rs`
  the vertices it drew before (`the_online_frame_draws_what_it_drew`). The line:
  `[look] max_fx_draw_ms` 1.5 for 48 bodies in a fight at 1920×1080 on the reference iGPU,
  held by `check-look.sh --gate-fps` (today 0.84 ms; LOOK.md 8 and 13.6). A kind may begin at
  a frame (`area@120`), and the bench says what its first frame cost.
- `scripts/check-sound.sh`, `scripts/check-look.sh` and the fast lane stay green.

## 9. Decisions and review log

- 2026-12-24. v0. Decided by the architect: a new document (the standard spans sound,
  look and clips, and each of those contracts would have held a third of it); rule 3.1 as
  "at its own tick" (rejected: keep the midpoint and make the sound follow it, which puts
  the strike off the server's tick); sound sets and effect recipes as content tables with
  the patches kept as code (rejected: patches as data, a change of docs/SOUND.md 1.2 for
  no gain yet).
- 2026-12-24. Rules 1 and 2 kept for other bodies (package AP3, coder seat). The drawn
  state takes the sample the render tick has reached (`ClientState::others_at`); nothing
  else read the nearer sample but the replay viewer (below). What is drawn later than
  before: every change of another body's stance, acted ability, flags, statuses and
  health, by half its band's interval, which is when it was already heard: 7.8 ms to 512
  units, 15.6 ms to 1,536 and 46.9 ms beyond at 64 Hz; 25 ms to 1,536 units and 50 ms
  beyond at 20 Hz. Bots read at whole render ticks, where within the full-rate band both
  rules give the same state (the rest sample puts a change a tick after its last sample),
  so their guard and their sparring, which look within 420 units, are unchanged; a far
  body's change reaches them one tick later (the half band at 64 Hz, the far band at
  20 Hz) or three (the far band at 64 Hz). Measured by the strike test on the branch
  before: 504 of its 546 cases of another body wrong, the slash and the clip 1 to 8
  frames (7 to 67 ms) before the sound, and 127 with no slash at all; after: none.
  Decided by the coder, for the architect to confirm: a blow whose swing no frame drew
  (126 of those cases had no sample of the swing in the far bands; one had a 2-tick
  swing between two frames at 30 fps) is told to the effects as its swing on
  the frame that draws its recovery, by the sound's own rule (`struck_stance`). Rejected:
  leaving it without a slash; the same rule inside `fx.rs`, a file this package was not
  given (it would read better there, and does the same).
- 2026-12-24. Rules 2 and 3 kept for one's own body (AP3). Its swing was heard on the
  tick its arc step began, at the start of its wind-up; it is heard on the first frame
  whose predicted tick has reached the blow's `active_from`, the tick its stance turns to
  the swing (`script_anim`) and its slash and clip strike: later by its wind-up, 93.8 ms
  (`dagger_2`, `fists`, `fists_2`) to 703.1 ms (`drill`) at 64 Hz, 156.2 ms for the
  sword; 100 to 700 ms at 20 Hz. The charge, with no wind-up, is heard as before.
  Measured by the strike test before: all 42 of its own cases wrong, the swing heard 4 to
  23 frames (133 to 167 ms) before its slash and its clip; after: none. Decided by the
  coder: the sound waits on the predicted tick of the strike, and a blow whose script
  stops running first is dropped (rejected: hearing it from the drawn own stance, which
  would lose the charge's blow, a cast until its own package; and a sound that waits and
  plays whatever became of its script, which sounds a strike nobody saw).
- 2026-12-24. Rule 4's first half (AP3): one's own bolt is heard at its predicted release
  (`cast`) and its copy from the zone, which came a round trip and a render delay later
  as a `launch`, is silent, when the prediction made that shot; the two are told apart by
  the client tick that fired it (`input_tick`), as the drawing tells them apart.
  A shot the prediction did not make is still heard when its copy comes. Others' bolts
  are unchanged. Rejected: silencing every own bolt's copy, which would leave a shot the
  prediction missed unheard though drawn.
- 2026-12-24. Rule 5 kept (package AP4, coder seat). A `Hit`, a `Healed` and the
  parrier's `Moment::Parried` are kept from their arrival with the newest snapshot tick
  (`fx::Told`) and shown by the first frame whose render tick has reached it, before the
  bodies are drawn so that a struck body is lit in that frame (`App::told`, `show_hit`):
  a hit's spark where it landed, the struck body lit, its number, its sound; a healing's
  number over the head; the own parry's sound. What moved, by the strike test before the
  change: another's blow showed its spark and number 67 to 200 ms (64 Hz) and 97 to 167 ms
  (20 Hz) before its drawn strike; on a body whose health the wire carries a second
  spark, the light and the hit's sound came with the health's fall, on the strike's frame
  in the near band and up to 67 ms either side of it in the far one; a stranger was never
  lit; a blow on the own body showed and sounded all of it (the spark, the light, the
  number lost, the red edge, the hurt) as its snapshot came, as early. After: all of it on
  the frame of the drawn strike, once, in all 3,276 cases. Decided by the coder, for the
  architect to confirm:
  1. One's own hand's word is shown as it comes, the architect's leaning (brief AP4,
     item 2): the own swing is drawn in the present, and the word is the earliest moment
     the hit is true. Measured by the own hit's cases with 40 ms each way: the word comes
     83 to 100 ms after the own drawn strike at 64 Hz, 90 to 133 ms at 20 Hz; the struck
     body's stagger and its fall of health come with its samples, 83 to 100 ms (64 Hz) and
     97 to 100 ms (20 Hz) after the word. A player sees the own slash and hears the swing,
     then the spark, the number, the body lit and the thump together, then the body
     stagger. Rejected: the own hand's word at its stamp, the spark with the stagger, 181
     to 200 ms (64 Hz) and 188 to 233 ms (20 Hz) after the slash, a render delay after the
     answer was known. Whether the
     client may show the own melee hit by its own test before the word is the owner's
     (below, owner item 4), and is not built.
  2. The health's fall shows nothing of its own: every loss of health is told as a `Hit`
     to every client (the simulation's one damage path, `Zone`'s `t.health -= amount`,
     pushes `ZoneEvent::Hit`; `happened_hit` sends it to every session), a burn's pulse
     too, so nothing shown becomes hidden; the one fall without a word is a respawn's
     clamp into a build of less health, which is no blow. Rejected: keeping the fall and
     matching it to its word, which comes a tick or a band interval before or after it.
  3. Every body a blow took health from is lit, a stranger too; a blow all blocked lights
     nothing, as before; the sound is heard only where the wire carries the struck body's
     health, as before (a stranger's hit heard is the owner's question of SOUND.md 9).
  4. The hold: a word of another's blow waits while its striker is drawn winding up, at
     most a far band's interval past its stamp. The word comes just before its tick's
     snapshot, so its stamp is a tick early, and the strike's sample comes up to a band
     interval after the swing's tick. Without the hold 794 of each 1,092 cases fail. A
     striker drawn winding up its next blow when an earlier word of its is due (a bolt
     landing while it winds up) holds that word as long, at most 94 ms (64 Hz), 100 ms
     (20 Hz).
  5. The own parry's sound is the zone's word that it turned a blow, heard on that drawn
     blow; it was heard as the own window closed within 0.25 s, a render delay before
     the blow was drawn (and also when a stagger closed it). A parry of the own blow is
     heard from the parrier's drawn parry, as before. The other moments (a guard broken,
     a stagger) have no look or sound of their own yet and are not kept.
  6. Not in view: a word due while its struck body is not in the frame still shows its
     spark and number where it landed, as before, lights nothing and is not heard (no
     health on the wire to say so); a healing's number is dropped, as before. A word whose
     striker is not in the frame is not held.
  7. A late stream: a word is stamped by the snapshots that came before it, so a word late
     on its stream is shown as late (a render delay after it comes), never early. When
     the snapshots are late instead, the stamp is early: the hold keeps a blow's word off
     the frames before its drawn strike; a bolt's, an area's or a pulse's, with no
     wind-up to wait on, show that much early. The words are dropped when the zone is
     left or changed, and no more than 256 are kept.
- 2026-12-24. Rule 4's second half kept (AP4). The drawn bolt (`fx::Tracer`) says where
  its flight ended on something, once, on the last frame it is drawn (`Effects::fly`): a
  wall or a body in this client's picture, or the place the zone's bolt stopped short of
  its time (an end the zone's word set at least half a tick before the bolt's life: the
  zone spends the forward step out of the lifetime, so a bolt whose time ran out ends
  within a millisecond of it); `App::own_bolts`, now run before the words and the sound of
  the frame, hands those to the sound as impacts; the zone's copy of a shot the
  prediction made goes silently, told apart by the client tick that fired it. What
  moved, by the strike test before: the impact was the copy's removal at render time, 1
  to 3 frames (7 to 33 ms) after the drawn end on a wall at 64 Hz and 1 to 6 (33 to 67
  ms) at 20 Hz; on a body 1 or 2 frames (14 to 33 ms) after it, or never (the copy's last
  sample further than 48 units from the body): 13 of 21 cases wrong at 64 Hz, 4 of them
  never, and all 21 at 20 Hz, 19 never; and never where only the zone's bolt met
  something: 118 of 168 cases wrong; after, none.
  The forward step makes the copy's removal come near the drawn end, which is why it was
  this close. A flight whose end the zone's word sets after the drawn bolt has passed it
  is heard on the frame it is no longer drawn, where it was last drawn (not in the cases:
  the copy is ahead of the drawn bolt by the forward step). Rejected: hearing the copy's
  removal by the cue's own rule and dropping only a doubled one (two clocks for one
  impact); an impact for an end the zone set within its time (an end of time, or the
  copy gone from sight).
- 2026-12-24. Two things AP3 left (AP4). The rule that tells the effects of a blow whose
  swing no frame drew is the effects' own: `Effects::fighter` keeps each body's stance of
  the frame before, and a wind-up then and a recovery now makes the slash, as the sound
  hears it; `struck_stance` and the client's map of drawn stances are gone. The same rule
  and the same 546 cases; without it 126 of them fail. The replay viewer takes a frame's
  state at its own tick as the client does (`gm-replay`'s `render`): its stances, flags,
  statuses and health turned at the nearer frame, half a tick early, and its new test
  failed at half a tick (it showed the later frame's swing, crouch and health).
- 2026-12-24. The effects' bench (package AP2, coder seat; LOOK.md 13.6). Decided by the
  coder, for the architect to confirm:
  1. The crowd fights by the frame's number, a sixtieth of a second a frame, never by the
     clock, so that a bench's frames are the same in every run and a frame drawn again (a
     bench's first, while its crowd's models load) is the same frame. A run at 60 frames a
     second shows it at its pace; an uncapped one, faster.
  2. With the flag the bodies take the fight's stances whichever kinds are drawn, so that
     `none` and any kind differ by the effects alone; without it the crowd's round by the
     clock is what it was, and the pair the gate runs is `none` against `all`, not the
     flagless crowd (whose shadows are effects too).
  3. One round for everybody, two seconds long, that every kind keeps to its share of: a
     blow, a cast and its bolt, an area under the body, a blow landing on it. At any moment
     one body in thirteen winds up, one in six has a slash in the air, one in five a bolt,
     three in ten stand in an area (one in six in its burst), one in nine is struck: in a
     crowd of sixteen, 1.2 wedges, 2.7 slashes, 3.2 bolts, 4.8 areas, 2.8 bursts and 1.7
     sparks, about the busiest fight the designer of the first kit counted for sixteen
     bodies (a draft nobody has reviewed: 2 blows, 3 bolts, 5 shapes on the floor, 2
     impacts). The sword's blow and times, an area of radius 128 (the commonest size in
     `abilities.toml`), bolts across the crowd and never at the camera it faces.
  4. What is counted is the whole of the effects' one draw (the shadows, the rings, the
     own body's and the fires in a windowed run), where it goes to the renderer, once a
     frame number; the bytes are the vertices uploaded (28 each), not the buffer, which
     only grows.
  5. The gate's offline runs go through `headless.rs`'s own loop, not `app/frame.rs`, and
     every `bench:` line is printed by `stats.rs`: the windowed frame's call is made there
     too, and the line printed there, though neither file was this package's to change.

  Rejected: the crowd's stances by the clock with the effects by the frame (the bodies of
  `none` and `all` would differ by the clock's drift between runs); a round of the worst
  moment for every body at once (a stress no fight reaches, which would set the line
  where nothing holds it); a member's kinds at once, every body casting while it swings
  (the shares above are a fight's); the number over a struck body (the HUD's, gated by
  `max_hud_ms`, and no bench draws the HUD); counting in the renderer (`render.rs`, not this
  package's), which would also count the paperdoll's shadows.
- 2026-12-24. The effects' line, measured (AP2; LOOK.md 13.6). For 48 bodies in a fight at
  1920×1080 in the town the effects cost 0.84 ms a frame on the reference iGPU (ten pairs of
  6,000 frames), 0.49 on the GTX 1070 Ti, 3.7 on the software GPU; on every GPU the GPU's
  part is fill (the same triangles far off cost a fifth of it, the software GPU a
  twenty-fourth), and on the GPUs 0.21 to 0.32 ms of it is the processor building the
  vertices. Proposed by the coder for the architect: `[look] max_fx_draw_ms` 1.5 on the
  reference iGPU, today's cost and the first kit's recipes by its designer's count (some 60 %
  more on the floor, 40 % more triangles in small pieces: about 1.2 ms), the gate's noise
  between. Rejected: 1.0, which the first kit would not fit; 2.0, two kits' worth; a cap of
  triangles. The gate's effects' pairs take 1,200 frames on a GPU (240 on the software GPU):
  at 240 a GPU frame of 2 ms leaves the median of five pairs too unsteady to hold a line.
  First frames (the tester's 150 to 220 ms when an area first appeared on a stage): in the
  bench an area's, a slash's or a bolt's first frame costs nothing over the frames after it
  once any effect has been drawn; the first draw with the effects' pipeline costs the
  software GPU 23 ms with Mesa's shader cache empty and 3 ms with it warm (llvmpipe compiles
  a pipeline's shader at its first draw), the buffer's growth past 6,144 vertices 0.1 ms on
  the 1070 Ti. The stage's frames were not reproduced; nothing was changed for them.
- 2026-12-24. The reel's tools (package AP1, coder seat; CLIENT.md 9.1). Decided by the
  coder, confirmed by the architect the same day:
  1. No rest around the game's own lines: `press`, `release` and `shots` run in the frame
     in which the line before them ended, and the line after `press`, `release` or a wait on
     the game runs in the frame that one ended in; every older line rests two frames as
     before.
  2. No key up before a step of the game has read it (a tick of the zone's prediction, a step
     of the offline walk), or 30 s past its time when nothing reads keys. Every journey hold
     is 0.12 s or more, which a 20 Hz tick always reads.
  3. A burst of 1 to 120 frames and at most 1 GiB kept on the GPU (a 1080p frame keeps
     8,294,400 bytes), not waiting for models (its table counts what was still loading),
     read back once and written on a thread when it is over; no `.seen.tsv` beside it.
  4. `front` is the target chosen in Classic, else the nearest body within 30 degrees of the
     view and 2,000 units; a name is a body's as a player reads it, the nearest of it.
  5. `wait bolt` reads the effects' own count of the bolts drawn (`Effects::bolts_drawn`).

  Rejected: writing the pictures during a burst (it would slow the frames it keeps) or on the
  frame thread after it (seconds of a frozen game after every burst); the trace's place from
  the WAV's time in seconds (a float; the dump's count of rendered samples is exact); the
  counter of `repeat` filled in as the lines run (a nonsense line would fail late, not when
  the script is read). Found by the proof run: two clicks sent before the dump rendered were
  stopped by the zone's entry and never sounded, so the trace says `quiet` where every voice
  stops. Not built, for a later package (A1 10.3): a camera free of the body, a click on a
  point of the world or on a body by name, a fixed clock for a frame-by-frame reel of an
  online fight.
- 2026-12-24. The combo counter is a form of the word (package AP5, coder seat; decided by
  the architect on AP1's proof, rule 5's "in every form it takes"). The HUD's counter of the
  own hand's blows (MODES.md 4.6) counts a `Hit` of the own hand on another body on the frame
  `App::told` shows it (`combo_counted`), with its spark, its number and its sound; it counted
  as the word came (`App::on_hit`). What moved, by the strike test: the own bolt's word comes
  2 to 12 frames (66.7 to 100 ms) before the drawn bolt ends on its body, in all 42 cases of a
  bolt on a body, so the counter said "2 hits" that much early, the bolt still in the air
  (AP1's proof on the real client: 3 frames, 32 ms); the own blade's word is shown as it comes
  (above), so its counter does not move. The test holds it: in the own bolt's 168 cases the
  counter counts once, on the frame the drawn bolt ends on the body, and not at all where no
  hit is told (a wall, the air, an end this client does not draw); in the own hand's 42 on the
  frame its word comes; in another body's 3,276 never. Rejected: the counter at the word's
  coming (it is drawn over a bolt in flight).
- 2026-12-24. Sound sets as content (package AP5, coder seat; 4, SOUND.md 2.1 and 3,
  CONTENT.md 3 and 5). The patches moved to `gm_model::sound` unchanged (the twenty hashes
  pinned as before); `sounds.toml` holds the six verbs' sets, today's sound as data; a row's
  `sound` is read and checked; the manifest carries the sets (format 10, 513 bytes); the
  client's cues of today play their beat's line of the acted ability's set. Measured: a
  scripted fight of every rule of SOUND.md 3 (`sound/fight.rs`, 39 voices) renders to the
  same WAV on 72e8c9b1 and with the sets, to the byte (882,044 bytes, FNV-1a
  0xf1bccacd0551a88c; its test pins it). Decided by the coder, for the architect to confirm:
  1. The beats are eighteen names: `windup`, `strike`, `recovery`; `cast`, `release`,
     `travel`, `impact`, `impact_body`; `hit`, `caught`; `mark`, `pulse`, `ends`; `cut`,
     `refused`; `open`, `parried`, `whiff` (a guard's three, which the first kit's Parry
     needs and the brief's list did not name). `impact_body` is the first kit's "impact on a
     body": a bolt's end beside a body, which the client already tells from the world's (48
     units), so that a bolt's hit can be its impact and the zone's word of it silent.
  2. Today's rules are these beats: a stance's swing the `strike`, a stance's cast the
     `cast`, a bolt's first sample its `release`, its end its `impact` or `impact_body`, an
     area's first sample a spell's `release` or, made by a bolt, that bolt's `impact`, a dash
     the move's `release`, the word of a hit its `hit`, a parry's `parried`; the own body's
     Fire and Area its `cast`, heard as it is let go, as today (nothing marks the own cast's
     first tick: SORCERESS-KIT.md 6 #8, P6). Rejected: the own Fire as the `release` with a
     line of its own for the own body (a field for whose a line is, and the area's copy from
     the zone heard twice in a kit's set).
  3. A row without `sound` is heard by the set of the verb that makes each beat, not by its
     first verb's: the Fireball (a bolt that bursts) makes today's `impact` and `burst`
     both, and one set of one verb cannot give a bolt's end and its area two patches for one
     beat. A cast and a word of a hit take the row's first verb's set.
  4. The ability of a cue, where the wire names none: another's bolt and area by what its
     owner last acted; the own drawn bolt's end by the own body's last shot (`Effects::fly`
     does not say which bolt ended: one line in `fx.rs`, not this package's file, would make
     it exact); a word of a hit by its striker's last acting; a dash and a parry by the
     move's and the guard's sets (no `acting` with them; A1 3.3's W3).
  5. No code stands in for a missing table: a client without a manifest hears no ability's
     beat, as it draws no prop (CONTENT.md 1.4). Its body's own sounds stay code.
  6. What a line says that has no machinery yet is read, checked and kept, and plays nothing
     different: `at` (each beat is heard where its rule puts it; the pose's points with P8),
     `stop` (with a voice the mixer can stop, P6). The beats no cue makes yet (`windup`,
     `recovery`, `travel`, `caught`, `mark`, `pulse`, `ends`, `cut`, `refused`, `open`,
     `whiff`) wait for P6's cues.
- 2026-12-24. AP5's proof on the real client (stage slot 31 with nobody else in it, the
  software GPU, muted; `--sound-dump` with `--sound-trace`, the team's `audio/AP5/`): the
  Sorceress casts Firebolt, Fireball, the Seal and Firebolt at the middle dummy, twice on
  72e8c9b1 and twice with the sets: 44 and 44 cues before, 44 and 48 after, casts 4, impacts
  3 and bursts 2 in every run, and the same all-patches hash (0x66439a25e3d99f73). The 13
  voices that are no word of a hit (the clicks, the landing, three casts let go, three bolts'
  ends, the two areas' bursts, the area's cast) are the same patch, pitch and gain in the
  same order in every run, but the own landing's pitch, which is keyed by the entity id the
  zone gives the body at each entry. The words of the dummies' Burning pulses come on the
  zone's whole seconds and the presses on the client's clock, so how many fall in the run
  and where they fall between the presses differ from run to run, on one build as on two
  (hits 32 in three runs, 36 in one; as multisets of rule, patch and gains, the two runs
  before alike in 45 of 45, the first before and the first after in 44 of 45, the two after
  in 43 of 45 and 49). The WAVs differ by their onsets. The byte-for-byte proof is the
  scripted fight's.
- 2026-12-24. The first two kits' patches (package AP7a, coder seat; SOUND.md 2, 3, 8, 11).
  1. The own drawn bolt's end is heard by its own shot (AP5's item 4 above, made exact):
     `Effects::fly` hands each end with the client tick that let its bolt go (`Shot::tick`),
     the sound keeps its last 32 own shots with their kit's slots and plays the end by that
     slot's set; by the last shot's, as before, only when the tick is no longer kept. The
     test `an_own_bolt_s_end_is_heard_by_its_own_shot`: two own bolts of two abilities in the
     air, flown by the effects as `App::own_bolts` flies them, the first let go ending while
     the second flies. By the last shot's rule the first end played the second's set; now
     each plays its own. Nothing of today's sound changes (no row names a set; the scripted
     fight's hash holds). `App::own_bolts` and the strike test hand the pair on unchanged.
  2. A part may start later than its patch (`Part::start_ms`, SOUND.md 2): it runs its own
     clock from its start, so it is the same part moved, to the bit (gm-model's
     `a_part_with_a_start_renders_as_the_same_part_moved`, every source, starts of 0.5 to
     290 ms; `a_late_part_is_laid_over_the_others`); a one-shot is as long as its latest
     part's start and envelope, each rounded to a whole sample, which for today's twenty
     (every start 0) is the length they had: their pinned hashes hold. Decided by the coder:
     a loop's parts begin with the loop (no loop has a start; a test holds it); the length is
     the sum of the two rounded lengths, not the rounded sum the designers' port takes (it can
     cut a part's last sample and change its sweep's step): for the seventeen it is the same
     length (5 below).
  3. The seventeen patches (SOUND.md 2): the Sorceress's nine and the Soldier's eight as their
     designers' tables give them, field for field: the code was generated from the two
     `patches.toml` and compared with them token for token (17 patches, 72 parts, 13 of them
     late). Every one could be written as given: no field the synthesiser lacks, no value it
     would not take; one sweep passes the filter's top (`slash_swing`'s band to 4,000 Hz is
     held at 3,675 Hz for its last 6 ms, in the designer's port as here). Each is pinned by
     its hash; the twenty's hold; the hash of all of them is `0xe22d1cdc4c14eeba` (it was
     `0x66439a25e3d99f73`). No set names them. Two tests outside this package's files used
     `fire_charge` as a patch that does not exist (gm-content's refusal of an unknown patch,
     gm-tools' refused build): they name `not_a_patch` now.
  4. The native mixer holds its patches in 16 bits (SOUND.md 2 and 8, the architect's
     decision): the float render is hashed and pinned as before, then rounded to the nearest
     of 65,535 steps (`mixer::hold`) and the floats let go; a voice converts back as it mixes;
     a browser keeps its floats. The thirty-seven are 758,626 bytes held natively (1,517,252
     as floats) against the 2 MiB, which the memory test now counts so. Measured for every
     patch (SOUND.md 2's table): the change is −101 dBFS RMS whatever the patch, 72.4 dB
     (`ram`) to 89.1 dB (`burst`) under the patch's RMS, 85.3 to 99.2 dB under its peak; a
     test holds every patch at 70 dB or more under its RMS and every sample within half a
     step. The scripted fight's file changes with it (its hash taken again, 0xc68e8ce76d04594f
     for 0xf1bccacd0551a88c): 51,295 of its 441,000 samples moved, each by one step of the
     file's 16 bits (−90.3 dBFS), the moves' RMS −99.7 dBFS, 77.3 dB under the fight's RMS and
     the largest 88.6 dB under its peak; its trace is the same, voice for voice.
  5. The proofs (the team's `audio/AP7a/`, its scripts in `drafts/abilities/AP7a/`):
     - Every patch rendered by the game's own code (`every_patch_is_written`, by hand) as
       float and 16-bit WAVs with a table (`patches/`). Against the designers' tables: every
       length is theirs (46,217 and 26,081 samples), and the code's own table of parts, read
       back, is theirs field for field (737 fields, 0 differ). Against their port, rerun in
       double precision: fifteen renders differ by 59 to 109 dB under the patch's RMS,
       `fire_charge` and `boon_land` by 43 and 44 dB; by the designers' own measures (their
       energy in four bands and the centroid) the game's renders are the port's to three
       decimals and one hertz. The cause, shown: the game computes in f32, the port in f64.
       An emulation of the game's arithmetic step by step (`f32_port.py`) renders all
       seventeen to the bit (72,298 samples, 0 differ). Most of the distance is the long
       sweeps' per-sample ratio, rounded to f32 and multiplied in thousands of times (with the
       game's ratios the f64 port comes within 84 to 117 dB of the game for every patch but
       `fire_charge`, 56): their phase drifts by a fraction of a cycle and every sweep ends
       within 0.74 cent of its target, far under what an ear tells. Rejected: sweeping in f64
       (today's twenty pinned bits would move, for no sound).
     - The kits' draft tables read by the real check (`GM_SOUNDS_CHECK`, gm-content's
       `a_kit_s_table_reads`): the Sorceress's `sounds-as-content.toml` and the Soldier's
       `sounds.toml`, no problem left in either (her 37 refusals were all her patches).
     - The scripted fight (4) and `scripts/check-sound.sh --browser` at 4c3de415 with the
       muted Chrome, exit 0 in 2 min 54 s (load 16.8 before, 11.6 after): the walk's 25 steps
       and silences, the arena's 955 cues with nothing dropped, the block 13.3 µs (walk) and
       22.0 µs (fight) a 512 frames; WebGPU 661 cues and WebGL 749 started, none stolen, and
       both report the native build's all-patches hash, `0xe22d1cdc4c14eeba`.
     - Sizes (SOUND.md 11): the package adds 5,168 bytes to the native client, 4,051 raw
       (2,114 packed) to the WebGPU build and 4,053 raw (2,620 packed) to the WebGL build,
       whose packed line has 85,883 bytes left (88,503 on 681b6f0c); the seventeen patches'
       tables are most of it (3,851 raw).
- 2026-12-24. The strike's picture on the strike's frame (package AP6a, part 0; found by the
  tester on the real client, report T3 3: in 16 of 16 blows the slash's band and the clip's
  cut came one frame, 11 to 13 ms, after the strike's sound; the lines by review RA1, F5).
  The sound was right; both pictures were a frame late, each by its own line, and the strike
  test could not see it: it asked for the slashes made (`Effects::slashed`) and for any turn
  of the drawn arm (over 1e-5 of a quaternion), not for what is drawn. Now:
  1. A slash is made a frame old (`Slash::age` the frame's `dt`, not 0): its sweep is its age
     over its sweep's time, so at age 0 its first frame drew no blade (the reviewer's test,
     now in the strike test: 0 vertices at chest height in that frame, 72 the next, at 30
     frames a second; now 72, 36 and 18 at 30, 60 and 144). Its timings stand in its age;
     it goes a frame sooner (the online frame's pin of `fx.rs`, 229,620 vertices, is 229,182).
  2. The fade of the drawn pose into the swing (0.05 s), from its wind-up or from whatever came
     before it when the wind-up's samples were lost, or out of a wind-up straight into the
     recovery (0.16 s, the unseen swing), eases out (`ease_out`, `Animator::struck`; the swing
     from any stance since review RA3's edge of F5, on 2026-12-25: with the first review's
     weathers, where a fade from idle left the arm under a degree on the strike's frame at 144
     frames a second in 14 and 140 cases): on the
     strike's frame the pose has come 25.8 % of the way to the swing's at 144 frames a second
     (5.3 % before), 39.5 % at 90 (12.6 %), 55.6 % at 60 (25.9 %); into the recovery 8.5 %
     at 144 (0.5 %). Every other fade eases in and out as before.
  3. The strike test asks what is drawn: the slash by the blade's vertices in the frame's
     mesh (at chest height at its reach), the clip by a turn of the arm of a degree or more,
     the made-up blow turning nine degrees a frame of its clip after its strike (a cut's
     speed once stretched over the sword's active ticks: 1,440 degrees a second at 64 Hz,
     900 at 20 Hz). Before 1: every case wrong (the own body 42 of 42, another body's 546 of
     546, the hit's cases 546 of 1,092 on a known body and on a stranger, 1,092 of 1,092 on
     the own body); before 2: the 144 frames a second third (14 of 42, 182 of 546, 364 of each
     1,092); now none (the package's log).
  Rejected: no fade into a swing (a swing entered from a run or a dash, its wind-up's samples
  lost, would jump a body's pose in one frame); a fade that starts a frame on (a frame's worth
  of an ease that starts flat is still 19 % at 144); the sound a frame later (the tick is the
  sound's moment, and the picture is the one that was late).
- 2026-12-24. A blow on the own body is one moment (package AP6a, part 0; review RA1, F2,
  decided by the architect as the reviewer recommended). Since AP4 its word waited for the
  striker's drawn strike, while what the same blow does to the own body came with the
  snapshot: the reviewer's test (`ra1_a_blow_on_the_own_body_is_one_moment`, the strike
  test's blow on the own body staggering it, the zone's word on its stance and health in the
  same snapshots) found the own body drawn staggered, its `stagger` heard and its bar down
  66.7 to 100.0 ms before the spark, the number, the red edge and the `hurt` at 64 Hz with
  the striker near (to 133.3 ms in the half band, 200.0 far), 97.2 to 104.2 ms at 20 Hz (to
  166.7 far), in 546 of 546 blows. The word of a blow on the own body is now due as it comes
  (`Told::due`, one line), as the own hand's is: 0 of 546 apart. `a_hit_is_shown_on_the_
  drawn_strike_once` holds the own body's forms on the frame the word comes, another
  body's on its striker's drawn strike, as before. Rejected (the architect's): holding the
  stagger, its sound and the bar to the word's frame (the knock-back cannot be held, so the
  body would move before it is seen to be struck).
- 2026-12-24. An own bolt gone from sight is not heard to land (package AP6a, part 0; review
  RA1, F3). Rule 4's second half rejected "an impact for an end the zone set within its
  time (an end of time, or the copy gone from sight)", but the code took every zone's bolt
  missing from the newest snapshot for a meeting, and the zone sends a bolt only while its
  leaf is in the PVS of the client's eye: a bolt let go down a street whose shooter stepped
  behind a corner was heard to land in the air where it was last seen. Now a zone's bolt
  whose way on from its last sample (one step more) is out of the own eye's PVS went out of
  sight (`heard_own_bolts`, the client's own `Bsp::leaf_in_pvs`): its drawn bolt flies on by
  the client's picture and is heard only where that ends on something. The strike test's
  own bolt has the case (`End::LeftSight`, the wire of `End::Unseen` with the way on out of
  sight): 210 cases, 0 wrong; heard as a meeting, its 42 were wrong. Not kept: a bolt seen
  by a squad member's eye only (the zone sends those too), which this client would take for
  gone from sight; a party's eyes are not the client's to know.
- 2026-12-24. An own blow pressed as a dash, a guard or a parry ends is drawn as it is
  heard (package AP6a, part 0; review RA1, F6; report AP3 7 had seen it). The own body was
  drawn by the zone's word while that said `DASH`, `GUARD` or `PARRY`, a round trip old,
  whatever the prediction ran, and its strike was heard by the prediction alone: with a
  round trip longer than the wind-up the slash came late or never (the reviewer's test, the
  sword, 21 blows a line: at 203 ms at 64 Hz 18 late by up to 50 ms and 3 never; at 200 ms
  at 20 Hz 21 late by up to 67 ms; at 250 ms 21 of 21 never at both rates; 84 of 252). Now a
  script the prediction runs, once its own dash and guard are over (`Mover::dash`,
  `Mover::guard`), is drawn over the zone's `DASH`, `GUARD` and `PARRY` (`own_anim_of`); a
  dash's or a guard's own script is not, and `STAGGER`, `DEAD`, `DOWN` and the command
  stance stay the zone's (a script the zone stopped leaves the prediction by the same
  snapshot). 0 of 252 now (`ra1_the_own_blow_after_a_dash_is_drawn_as_it_is_heard`). Since
  2026-12-25 (review RA3's edge of this cure, package AP6b) a reload's and an item's use's as
  well: once the prediction's own reload and use are over (`Mover::reloading`,
  `Mover::using_item`), drawn over the zone's `RELOAD` and `USE`; the same test with the
  zone's word saying `RELOAD` or `USE` until the press: 168 of 504 wrong before, 0 now.
- 2026-12-25. The first kit heard (package AP6a, coder seat; SOUND.md 2.1, 3, 4, 5). The
  architect's decisions as built, and what the coder decided, for the architect to confirm:
  1. **A voice can be stopped**: natively `Command::Stop` fades that voice over 8 ms, a step
     an output sample, and ends it; in a browser the chain's gain ramps to nothing over 8 ms
     and its source is stopped there. The scene remembers which voice a body's beat started
     (its line's `stop`) and a later beat of that body's same ability stops it, whether or
     not it plays a line. A voice never stopped is mixed as before, to the bit.
  2. **The rules of the beats are a named set's** (the coder's, against the brief's "the six
     verb sets get whatever lines keep that true"): a row that names a set of its own is
     heard by the new rules (the own cast from the tick its prediction began the script, its
     `release` at the release tick, its `cut`; a bolt that bursts heard once by its area; the
     zone's copy of an own area not heard again; an area's catch); a row heard by the verbs'
     sets keeps today's rules, which those sets are the sound of. No line of a verb's set can
     say the own body's cast apart from another's (a `cast` heard at another body's first
     tick and at the own body's release) without a field for whose a line is, which AP5's
     decision 2 rejected; and the zone's copy of the own area, heard today, is a moment no
     line can keep and silence at once. So the verbs' sets get no line, and every row without
     a set sounds as today to the bit (the scripted fight, rows stripped: `Book::unnamed`).
  3. **Another body's cast is cut** when its stance leaves the cast before its first sample's
     tick and its cast's ticks, less a far band's interval (6 ticks at 64 Hz, 2 at 20 Hz).
  4. **A body an area caught** is a word of a catching row's hit (its first step an area, or
     a bolt that bursts) held until its area's first sample is read, told on the area's own
     tick (within a far band's interval either way: 6 ticks at 64 Hz, 2 at 20 Hz), on a body
     within the area's reach (its largest extent and 64 units), each body once; later it is a
     `hit`, and a Burn's pulse is silent in her sets until P12. Of a bolt that bursts, its own
     hit on the body it met (told on the same tick) is the word nearest where it burst, heard
     as its impact, none of its own. (Corrected 2026-12-25, review RA3, M2 and S1, decided by
     the architect: it was "within 0.4 s of the area's first sample", on a measurement that was
     a Burn's pulse read as an area's blow. The zone tells an area's blows on the tick it is
     made, a Fireball's on the tick its bolt lands; a Burn pulses on the zone's whole seconds.
     With the 0.4 s no Fireball's catch was heard, and a burning body anywhere was heard caught
     in 39 and 51 of the 64 phases of the zone's second by her Flame Burst and her Seal; a
     lasting harm's pulse is never a catch now. The kit's pinned scene stamps its words as the
     zone tells them and is pinned again.)
  5. **A status is heard by its bit** (another body's mask, the own prediction's), by its set
     `status/<name>`; **a guard's window** opens (another's `PARRY`, the own `ParryOpened`) and
     closes on nothing when still `PARRY` 0.25 s on (another's by its samples, the own by the
     zone's word, so a met parry is never a whiff); another body's `PARRY` is the pack's one
     parry's; **a refusal** is an elemental cast the own prediction refused while Silenced
     (`status/silence`'s `refused`).
  6. Her twelve sets live in `sounds.toml` and her nine rows name them (the Parry, the staff's
     blow and the Kick are shared rows); content version 61; the manifest 16,309 to 17,999
     bytes. A second scripted scene of her kit is pinned (`sound/kit.rs`: 970,244 bytes, 35
     voices, 6 stopped, FNV-1a 0x044845207591ceeb; its trace renders it again, 0 apart).
  7. The proof for the ear (stage slot 31, muted, the town at 20 Hz, SorProof in Classic 200 u
     from the middle dummy): `audio/AP6a/sorceress-kit.wav` (36.0 s) and its trace, 37
     voices, 5 stopped, rendered again to the bit; its peak 4.7 dB under full scale, no sample
     past the soft clip's knee; every line of `kit_wav.toml` against it in
     `audio/AP6a/sorceress-kit.table.md`: 24 of 45 present at their patch and pitch, the
     rest named (a Burn's pulse: P12; Quickening: her focus spent by the Fireball and the
     Seal, no focus back in a fight; Ember Flick, the Parry met, the cut Fireball, the
     staff's blow: what the town cannot give, heard in the scripted scene where they can be).
  8. Sizes (the client built alone, main c957f651 against the tip): the native client
     +26,848 bytes (11,880,944), the WebGPU wasm +13,163 raw (+3,694 packed, 695,062), the
     WebGL wasm +12,854 raw (+3,850 packed, 1,260,438: 50,282 left under 1,310,720).
- 2026-12-25. The third review's cures (review RA3 of the first kit heard, "fix first"; the
  architect's answers the same day). Each with the reviewer's failing test made to pass
  (`sound/ra3.rs`, its patch applied as given):
  1. **M1**: a word that plays nothing takes no body's 0.3 s gap (her Burn's silent pulse
     silenced a sword's hit on the body she burns in 20 of 64 ticks).
  2. **M2 with S1**, the window decided again: a `caught` is a blow told on its area's own
     tick (item 4 above, corrected), a lasting harm's pulse never.
  3. **M3**, AP5's decision 4 taken back for areas: an area is the bursting bolt of its maker
     gone near its tick, else what its maker acted on its own tick (the own: the drawn bolt
     that ended where it is made); the words it caught are heard by its ability.
  4. **S3**: a status's `ends` keeps two a frame; **S4**: the scene's tick a double from the
     zone's rate, a gap compared as its decimal: a hit exactly 0.3 s on and a step 150 ms
     on are heard at 20 Hz (the base, by the rounding of singles, on 914 ticks of 2,000);
     **S6**: a crouch taken in a swing fades as any crouch; and the review's edge of F5: a
     swing entered from any stance eases out (the first review's weathers on `main` need it).
  5. The kit's pinned scene stamps its words as the zone tells them and is pinned again
     (0x0182ae7c1eb97c68); "every row without a set sounds as before" is held by a test from
     now on: the fight's rows without a set, alone and beside a Sorceress whose rows name
     theirs (`every_row_without_a_set_sounds_as_before_beside_rows_with_sets`).
  6. Wrong in the first kit's report, as the review found: an area's blows come on its own
     tick, not 0.35 s after it; the kit's file for the owner's ear had 21 of its 45 lines, not
     24 (three were pulses); it is made again. In the sound's next package: S2 (another body's
     cast cut late; a cast heard as cut when its first sample was lost), S5 (a browser's voice
     stopped in the frame it starts), the notes N1 to N7, and the other edges of the first
     review's cures.
- 2026-12-24. Rule 6's hold (package AP10, coder seat; decided by the architect on A6's
  report: the own striker held on its own test, everything that says "it landed" on the
  word; heavy and shove as rule 6 has them). Built: `gm_model::anim::Hold` and
  `Animator::hold` (the stance's clock, its fade and the stride eat a frame's share of the
  hold; a new stance ends it), `Avatars::hold`, the words' holds (`held_by`), the own blow's
  test (`own_test`, `OwnBlow`) run after every predicted tick, the first person's view model
  held. The strike test holds it: the own striker's pose stands still from its drawn strike
  for every frame that ends inside the row's ticks and moves after them, its recovery drawn
  on the frame its tick is (42 cases; without the hold 40 of them fail); every case of a hit
  of 3,276 holds its striker (unless its swing was never drawn) and the body struck from the
  word's frame (without the striker's hold 640 of each 1,092 fail, without the struck
  body's 840); and a scene with the zone's own simulation runs and sends the same bits, the
  zone's every player every tick the same, with holds and without. Measured, the
  architect's question (how often the own client holds and the zone's word never comes, and
  how often the word comes with no hold): the strike test's scenes on the game's network
  (150 ms round trip, ±10 ms each way, 3% of datagrams lost each way), against the zone's
  own simulation (`gm_core::sim::Zone`), a body standing 50 u in front and one fighting on
  its feet (running round the striker at full speed one way and the other, closing and
  backing off), the sword and the overhead (350 ms), presses when the body is drawn in
  reach, at both rates; 702 blows:

  | Rate, blow, body | Blows | Held | Hit by the zone | Held, no word | A word, no hold |
  |---|---|---|---|---|---|
  | 64 Hz, sword, standing | 19 | 19 | 19 | 0 | 0 |
  | 64 Hz, sword, fighting | 155 | 131 | 138 | 0 | 7 (4.5%) |
  | 64 Hz, overhead, fighting | 171 | 32 | 32 | 0 | 0 |
  | 20 Hz, sword, standing | 19 | 19 | 19 | 0 | 0 |
  | 20 Hz, sword, fighting | 165 | 126 | 126 | 2 (1.2%) | 2 (1.2%) |
  | 20 Hz, overhead, fighting | 173 | 10 | 10 | 0 | 0 |

  A hold with no hit came in 2 of 702 blows (0.3%), at most 1.2% in a scene, under the one
  in twenty that would put the own hold on the word: `OWN_HOLD_ON_TEST` stays `true`, and
  the test holds the constant to the measurement scene by scene. What made it so: the
  client's test first rewound the bodies to its view tick alone, and at 64 Hz it held with
  no word in 10.9% of the fighter's sword blows and missed 28.2% of the zone's hits (the
  overhead 11.9%): at 150 ms the zone's rewind is clamped (a client's lag is the round trip,
  its render delay of 6 ticks or more and a tick in the queue, 17 to 20 ticks, where
  `max_rewind` is 13), so the zone tests the bodies 4 to 7 ticks (63 to 109 ms) later than
  they were drawn; and a wind-up of 18 ticks or more (281 ms at 64 Hz) outlives the zone's
  32 ticks of history, whose oldest tick it tests then. Both are the zone's rules
  (PROTOCOL.md 7.4; gm-core), not
  this package's: the client's test follows them. Decided by the coder, for the architect
  to confirm:
  1. The zone's tick a press runs on is the newest snapshot's tick and the own frames since
     the last it ran (one a tick, the one before it waiting); the clamp is
     `MAX_REWIND_TICKS` (13), the zone's bound at the game's standard of 150 ms, where its
     `half_rtt + 8` is 13 at 64 Hz; on a faster link the bound is smaller and a client
     drawing 7 ticks late is clamped a tick or two more than it thinks (not measured).
  2. What is left (7 of 155 at 64 Hz, words with no hold) is the magnet's: the zone turns a
     swing toward where a body is when the press runs and tests it where it was, the client
     toward its newest snapshot (`Company` is the zone's present, the rewind its past).
  3. Heavy by the drawn wind-up: a row's milliseconds are compiled to whole ticks before the
     client has them, so the spear's 220 ms thrust (5 ticks of 50 ms in the town) is heavy at
     20 Hz and light at 64 Hz (15 ticks, 234 ms); the rule says what a watcher sees coming.
  4. A word whose striker is drawn neither in its swing nor its recovery (a bolt's, a
     pulse's, a striker out of sight) holds nobody; a swing no frame drew holds the body
     struck and not the striker's recovery.
  Rejected: a hold of the simulation or of the prediction; a hold of the camera; testing the
  bodies at the drawn strike (the zone tests them where they stood at the press's view tick,
  `Swing::view_tick`; at the strike they had moved by the wind-up).
- 2026-12-24. Rule 6's camera jolt and its setting (AP10; the architect's decisions on A1 and
  A6: angles only, in the picture only, on by default with a box to turn it off; the owner's
  item 5 below so decided). `Impulse` in the zone's connection (`Online`): each jolt is whole
  in the frame it is made in and falls to a third in its own time (`PUNCH_DECAY_SECS`'s
  form). The order of a frame (the reviewer's point 6, RA1): the camera's place is made in
  `seen`, before the frame's words are shown, but its angles are turned at the frame's end,
  in `own_view`, after the jolts of the frame are made (a word about the own body as it comes,
  in the zone's events at the frame's start; a word shown, in `told`; the own contact, in
  `own_held`), and the jolts of the frames before are let go at the frame's start: a jolt
  begun in a frame is whole in that frame's camera. Tested: a jolt's size, return and
  bound; the jolt taken by weight and side; the setting kept natively and in the text a
  browser stores; the settings page shows the box at all eight sizes, under a mouse and
  under fingers, ticked while on; a scene with the zone's own simulation and a heavy blow
  (jolts of more than a degree) runs and sends the same bits with jolts and without. Decided
  by the coder, for the architect to confirm:
  1. One jolt for every heavy blow given, Mighty Strike's (1.2 degrees down, none sideways):
     the kit gives the Downcut 0.9 down and 0.5 to the left, and no row says which way a
     blow's blade falls; a field of the effect recipe (`fx.toml`, the effects' track) can give
     a blow its own.
  2. A click of the Classic style during a jolt is read through the view as drawn (what is
     under the pointer is where it lands); the aim of every style is the mouse's, as sent.
  3. No jolt for a blow a guard took part of, given or taken.
- 2026-12-24. Rule 6's flinch (AP10). `Animator::flinch` lays the clip's motion since its
  first frame over the pose the stance gives (a clip's or the procedural one), bone by bone,
  whole for 60% of the clip and let go over the rest, so that it ends where it began (the
  library's hit ends with the chest 19 degrees and the hips 10 degrees off its first frame);
  its clock is the stance's, so a hold holds it and it begins when the hold ends. The clips
  are found by their keys (`FLINCH`, `FLINCH_HEAVY`, `GET_UP`, MODELS.md 9.1): no stance
  chooses them, and the play table names stances only. Tested on the bundle's own `hit`
  over fourteen stances (the head nods 15 degrees and more, the pose is the stance's again
  by the clip's end), a made-up heavy clip, the light one where the set has no heavy one,
  none on the ground, in the stagger or on a thing, none during a hold; the fall as a `down`
  row whose clip ends lying (the bundle's `death` standing in: held at its last frame, the
  hips 0.93 of their height down) and the getting up when the knockdown ends (`get_up` at 2.5
  times, cut by a wind-up). The rows that will make the Soldier's heavy flinch, fall and
  getting up are the designer's (SOLDIER-KIT.md 8.2, `clips.toml`): `[[clip]]` rows keyed
  `hit_heavy`, `fall` and `get_up`, and `[[play]] state = "down", clip = "fall"`; no field of
  the table is added (the draft's `exit = "get_up"` is not needed). Decided by the coder,
  for the architect to confirm:
  1. A blow's word alone makes a body flinch: a bolt's, an area's and a pulse's do not (their
     striker is drawn in no blow, and a burn's flinch every second would read as a tic);
     the spells' kit says what their impact does to a body.
  2. The own body struck is held and flinches as the word comes (F2), by the striker's
     newest record (its wind-up or its swing names the ability), where the striker is held
     on its drawn strike as before.
  3. The stagger keeps its row's `hit` over the reel; a heavy blow that staggers flinches
     with it too, not with `hit_heavy` (the row does not know the blow), until a row can.
- 2026-12-24. Two rows' holds (AP10; the architect's answer 3 on A6's report, SOLDIER-KIT.md
  2.3): the Downcut (`sword_3`) 40 to 60 ms and Mighty Strike (`overhead`) 30 to 60 ms of
  `hit_stop_ms`. At 20 ticks a second a hold is whole ticks: every blow of the town held one
  tick (50 ms) whatever its row said; these two now hold two (100 ms), and at 64 Hz four
  (62.5 ms) where the Downcut held three and Mighty Strike, the heaviest, two. Nothing in the
  simulation reads the field (VOCABULARY.md 5.1). Content version 61, the bundle rebuilt;
  the fixture pack (`gm_core::sim::test_content`) keeps mirroring the shipped rows, which
  `gm-content`'s test holds.
- 2026-12-25. A pulse is no blow (RA2's P1, the reviewer's interim rule as the architect
  decided it; the kind of a hit on the wire is the owner's, with the protocol). Before, a
  Bleed's pulse on a body fought with the dagger held it and made it flinch in 86% of the
  pulses at 64 Hz and 77% at 20 Hz, and a Venomer's thorns jolted the bleeding player's own
  camera on a quarter of its pulses (the reviewer's scene, now the strike test's
  `a_pulse_s_word_is_felt_by_nobody`, with the zone's own statuses on the records as the
  zone sends them): now none. The cost, measured there: of the blows' own words on a
  bleeding body, 5 of 160 at 64 Hz and 15 of 136 (dagger) and 6 of 56 (Venomer) at 20 Hz
  land on such a tick and lose their hold and flinch (2 ticks in 64, and in 20).
- 2026-12-25. RA2's G1 and G4: a knockdown that ends into a blow, a dash, a guard, a
  stagger or a death is drawn as that stance, not as a getting up (the rise begins only into
  the idle or the stride, as MODELS.md 9.1 says; gm-model's
  `a_blow_begun_as_the_knockdown_ends_is_drawn`: before, every frame of the wind-up showed
  the rise); and a stride drawn without a clip stands still under a hold that takes a whole
  frame (the frame keeps the speed the frame before drew).
- 2026-12-25. The bounds of RA2's G2 and J1, the architect's: a body is held at most 100 ms
  in any half second (`gm_model::anim::HOLD_MOST`, `HOLD_WINDOW`; the reviewer measured four
  strikers taking a quarter of a struck body's wind-up and fifteen nine tenths), and the
  camera takes at most one jolt in a quarter of a second and is never more than 1.5 degrees
  off its aim (`JOLT_EVERY`, `JOLT_MOST`; under fifteen heavy strikers it was more than a
  degree off four fifths of the time). The reviewer's scene of one to fifteen strikers is the
  strike test's `the_jolt_under_many_blows_is_bounded`; gm-model's
  `a_body_is_held_at_most_a_tenth_of_any_half_second` holds the first. The kit's knockdown
  jolt (2.5 up) and a heavy blow taken (1.4 up, 0.8 aside) are held to 1.5 by it.
- 2026-12-25. One's own striker holds on the zone's word (RA2's O1, decided by the architect
  by the rule set before the measurement): a heavy blow of one's own holds on its word, once,
  while the own body is drawn in its swing or recovery, with the camera's nod; a light one
  does not. The reviewer's scenes (a body that dodges, five links with and without loss) are
  the strike test's `the_own_hold_comes_only_with_the_word`, which asserts no hold without a
  word in every scene (log of the run: 0 in all); `the_own_hold_and_the_zone_s_word` holds the
  same on the scenes of before. The other side of the constant (the reviewer's N6) is made
  right: the own hold and nod come once a blow (a cleave's three words nod once) and only while
  the own body is drawn in that blow. Rejected by the architect: keeping the hold on the
  client's test with the nod on the word; an exemption in this contract.
- 2026-12-24. One clock in a zone days old (package RAF1, a coder seat; the first
  review's F1; rule 1). The frame handed its render tick on twice: to the picture as a
  double, and the whole tick it has reached to the words and the sound as a single
  (`Seen::t`), which holds every whole number only to 2^24: 72.8 hours of a zone at
  64 Hz, 9.7 days of a town at 20 Hz (a zone's ticks count from its start, PROTOCOL.md
  7.1). From there the sound read a sample, and a word was due, a tick before the
  picture took that sample; from 2^25, up to three. Measured by the strike test's cases
  of another body in a zone of that age (8), before: in a new zone 0 of 546 strikes and
  0 of 546 hits wrong; at 2^24 ticks 129 and 150, the strike's sound and the hit's forms
  a tick before the slash and the clip; at 2^25 ticks 348 and 369, up to three ticks
  (the sword at 30 frames a second: heard two frames, 67 ms, before it is drawn). After:
  none at any of the three ages. The whole tick is
  handed on as a `u32` and compared with the samples' ticks and the words' stamps as
  whole numbers (`Told::due`, `read_tracks`, `Sound::feed`); a render tick before the
  zone's first tick is tick 0, which no sample and no stamp has. Rejected: handing the
  double to the words and the sound too and comparing doubles (the same frames; a whole
  number says what is compared, and a single cannot be handed to it without a cast that
  shows). Not in this package: the scene's own times, seconds since the zone began as
  singles (`sound/cues.rs`: the gap between steps, the parry's 0.25 s, the landing's
  0.15 s, a hit's 0.3 s), lose their milliseconds at the same age (steps of 31 ms at
  2^24 ticks of 64 Hz; the review's N3); they are the sound's files.
- 2026-12-24. The hold looks at the striker's track (package RAF1; the first review's
  F4; rule 5). "Never before its striker's drawn strike" held only in a wire without
  loss: the hold counted ticks, a far band's interval past the stamp, which is exactly
  what such a wire needs and nothing more. Measured by the strike test in eight weathers
  (8), the hit shown before its striker's drawn strike in 617 of 4,368 cases: each
  snapshot 0 to 30 ms late 35 (the far band at 64 Hz, 33 ms at most); one in five lost
  105 (the far bands, 104 ms); the swing's snapshot lost 76 (the far bands, 67 ms);
  three lost round the swing 264 (every band at 20 Hz, 100 ms, its far band 167 ms; the
  far band at 64 Hz, 67 ms); every fourth after the next 17 (33 ms); the snapshots 60 ms
  later from just before the swing 120 (the far bands, 133 ms at 64 Hz, 167 ms at
  20 Hz); none in fair weather, none with the word 150 ms late. Now a word asks what the
  frame knows of a blow to come from its striker (`coming_of`, `fx::Coming`), by the
  samples of the striker's track the render tick has not reached: a strike still to be
  drawn (one of them turns the striker to the swing, or ends its wind-up) holds the
  word until it is drawn, without a count; a wind-up, drawn or in a sample ahead, whose
  end has not come holds it for the count, as before. After: none of the 4,368. A word
  cannot wait for ever: a sample in the track is reached as long as snapshots come (the
  render tick stands still only while the picture does), a striker gone from the frame
  holds nothing, and the words are dropped with the zone. Decided by the coder, for the
  architect to confirm:
  1. What the look ahead costs. A word that is not the coming blow's (a bolt landing, a
     burn's pulse, while its striker winds up or is about to strike) waits for that
     strike when its sample is in hand: the count and the render delay together at
     most (12 ticks, 188 ms, at 64 Hz; 4 ticks, 200 ms, at 20 Hz; the delay grows under
     loss, PROTOCOL.md 7.3). Before, it waited the count alone (94 and 100 ms).
  2. Rejected: the review's cure as written (a drawn wind-up whose end is in the track,
     else the count): 80 of the 4,368 stay wrong, 42 where the wind-up's own samples
     were lost and the striker is drawn from rest straight to the swing, 38 where the
     stamp is early and the striker is not drawn winding up yet. Rejected: a longer
     count, which holds every other word of a striker in a long wind-up that much
     longer and still gives way to a hole longer than itself.
  3. Where the rule gives way (rule 5), by the four worse weathers (8; 2,184 cases; with
     the hold that counted, 1,592 of them showed the hit early): the snapshots 120 ms
     later from just before the swing, 155 (79 of 84 in the far band at 20 Hz, 250 ms at
     most; 18 of 42 in each nearer band, 200 ms; 40 of 252 in the far band at 64 Hz,
     167 ms); every snapshot 120 ms late, 36 (the far band at 64 Hz, 133 ms); every
     snapshot of the wind-up lost, 153 (96 of 252 far and 33 of 84 half at 64 Hz, 200
     and 167 ms; 22 of 84 far at 20 Hz, 233 ms; one case in each nearer band there); nine
     lost from the swing's on, 5 (the far band at 64 Hz, 133 ms). Where it begins, by
     probes run in the same harness and not kept (546 cases each): lost in a row from
     the swing's on, none wrong up to six, 2 at seven, 6 at eight, 10 at twelve (the far
     band at 64 Hz alone); lost in a row just before the swing, 3 at two and 24 at three
     (a town's alone), 71 at five (47 of them a far body's at 64 Hz), 94 at seven; the
     snapshots later from just before the swing, none at 60 ms, 3 at 80 ms, 82 at
     100 ms; every snapshot late for good, none to 100 ms; none with each snapshot up to
     60 ms late, with one in three lost, or with five lost round the swing.
  4. For the architect, not built: the stamp. All but the last of those have one root:
     the stamp is the newest snapshot's tick as the word comes, and it is early by as
     much as the snapshots are behind the stream at that moment. A stamp that is the
     zone's tick as the client reckons it then (the newest snapshot's tick and the
     whole ticks since it came: the same number in a wire without loss) was tried in
     the test alone, with twelve harder weathers (6,552 cases): 525 early with today's
     stamp, 44 with that one (left: nine and thirteen snapshots lost in a row round the
     swing, 8 cases; every snapshot 120 ms late for good, 36). It changes rule 5's first
     sentence and the tick the hit's sound is spaced by (`Struck`), which the sound's
     package is working in.
- 2026-12-25. The strike test draws as the frame does (RAF1; the first review's N9). Since
  the frame takes its render tick through `Shown` (the first owner's change, merged
  2026-12-24) the strike test did not: it drew with the stepped tick, and 8 said "as
  `online_frame` draws it". Its three frame loops (another body, the own hand's hit, the
  own bolt) now take the tick through `Shown` and hand it on as `App::seen` does, as the
  weather cases did from the start. Every case as before: none wrong, and the own hand's
  and the own bolt's measured times (above) to the tenth of a millisecond. The own cases
  are given their first snapshot before their clock starts, and a shown tick begun there
  is half a second catching up, as after a join (within it the own bolt's word came 28
  to 67 ms before its drawn end, not 67 to 100): theirs begins with the first snapshot
  that comes in the flow. Rejected: changing the sentence and leaving the test on a tick
  no frame is drawn at.
- 2026-12-25. RA2's W1 again, on the first review's F4 (a word waits for its striker's
  coming strike): the weather harness now takes the holds of `App::told` with the words'
  other forms (`the_strike_holds_in_bad_weather`). In its eight weathers (4,368 cases) every
  hit shown while its striker's blow is drawn holds the body struck, which the test holds;
  42 hits are shown with nobody held, every one of a blow no frame drew (the far band's
  dagger, its swing's and its recovery's samples lost). In the four worse weathers (2,184
  cases, counted, not held to it) 643 are shown with nobody held: 294 of a blow never drawn,
  and 349 shown before the striker's drawn strike, where F4's rule gives way (rule 5).
  What is left: a hold for the body struck by a blow its striker was never drawn in, and the
  early ones; the reviewer's cure for both is the striker's wind-up read as its blow for
  the body struck alone (`blow_of`), not built.
- 2026-12-25. Rule 5's stamp (package AP6b, the sound's coder seat; review RA1's F4 follow-up
  from RAF1, decided by the architect). A word of the zone's (a hit, a healing, the own
  parry's) is stamped as it comes with the zone's tick as the client reckons it: the newest
  snapshot's tick and the whole ticks from the poll of the frame that took that snapshot to
  the poll of the frame before the word's (`stamp_of`, `reckoned_tick`), kept apart from the
  render tick's own clock, which a stale snapshot also restarts (`newest_came`, `polls`). The
  client sees what came only at a frame's poll: the word came after the poll before (else
  that poll had brought it) and the snapshot before the poll that took it, so the ticks
  between those two polls are never more than the zone ran, and the stamp is never past the
  word's own tick. Rejected: the ticks to the word's own frame (up to a frame late: two ticks
  at 30 frames a second at 64 Hz; 12 of the strike test's cases at 30 frames a second were
  wrong). The newest snapshot's tick alone was early by however far the snapshots
  lagged the reliable stream. Measured, with the strike test's harness stamping as the
  client does (`word_at`): in its four worse weathers (2,184 cases) 45 hits are shown before
  the striker's drawn strike (4, 36, 0 and 5), against 349 with the newest snapshot's tick
  (RA2's W1, above); in the model of the test
  `a_word_is_stamped_with_the_zone_s_tick_as_reckoned_when_it_comes` (one to seven snapshots
  lost before a word, or every snapshot from three ticks before it on 50 to 200 ms late, at
  30, 60 and 144 frames a second, 64 and 20 Hz) 13,440 words are early by 59,797 ticks in
  all the old way and 18,913 this way, never past their own tick; with every snapshot late
  alike nothing tells the client, and both are as early. It moves the tick a hit's sound is
  spaced by (SOUND.md 3).
- 2026-12-25. The blow heard (package AP6b, the sound's coder seat; SOUND.md 2.1, 3, 3.1, 6).
  The architect's decisions as built, and what the coder decided, for the architect to confirm:
  1. **The table grows** (SOUND.md 2.1): a beat may be a list of lines, each played when it is
     for the blow's kind and after its own delay; a line's `after_ms`, `reach`, `kind`
     (slash, pierce, blunt, bolt, element, heavy) and `vary_by`; four beats, `blocked`,
     `broken`, `miss`, `reload`. The manifest's record grows: format 11.
  2. **Every word of a hit of a row that names a set is heard**, on every body it struck (a
     stranger's too: the zone tells every client every hit since v32, so it needs no byte),
     every word but a lasting harm's pulse, which keeps the 0.3 s gap a body. A row heard by
     the verbs' sets keeps today's rule. Decided by the coder: a pulse as the hold and the
     flinch tell one (3.6's `a_pulse`, RA2's P1 as decided: a word on the zone's pulse tick
     or the tick before it about a body that carries Bleed or Burn; the zone's kind of a hit
     is not on the wire), so that a word felt by nobody is not heard as a blow's bite either.
     Its cost: a blow that lands on such a tick on such a body keeps the gap (2 of a second's
     64 ticks at 64 Hz, 2 of 20 at 20 Hz; a pulse comes once a second). Rejected: the
     striker's drawn stance (a pulse told while its striker strikes again is heard without
     the gap, a blow whose striker the picture shows done is not); a count of strikes (a word
     is shown in its frame before the samples are read, so the strike of that frame is not
     counted yet).
  3. **A stagger beside a hit**: at 0.6 when a `hit`, `caught` or `blocked` of a row's own set
     on the same body is heard in the same frame.
  4. **A guard of a row that names a set** is heard by its set on both bodies: raised (`open`),
     a blow on it (`blocked`, by the blow's kind, the `heavy` line under a heavy blow's, and no
     bite or hurt), broken (`GUARD` to `STAGGER`, then the stagger). Decided by the coder:
     another body's block is the pack's block whose row holds what its off hand holds (its
     look's `off`: a shield is the Shield Wall, nothing a weapon's block), since no ability
     goes with a guard on the wire.
  5. **A blow's wind-up** from its first tick (another's first `WINDUP` sample, the own press),
     stopped at its strike or at its `cut` (another's wind-up gone to anything but the blow,
     the own script stopped before its strike); **a miss** when its window closed with no word
     of its hand's hit: another body's at its window's close (its words are shown no later
     than its drawn strike), the own body's when the zone has run the window (its
     `last_acked_input`), a round trip later, since nothing else tells this client in time
     (the own blow's contact test is the hold's package's, not on this branch).
  6. **A firearm's shot of a row that names a set** is its shooter's one-tick cast (its
     `release`), its bullet's first sample not heard again; **a reload** is its gun's timed
     lines from the `RELOAD` stance (another's: its last acted gun; the own: the prediction's
     reload, of its last shot's gun), silent from where it is cut short; **the own dash** of a
     row that names a set is its `release` at its first tick.
  7. Measured: the scripted fight (rows stripped) and the first kit's scene keep their hashes
     through the blow's cues and his sets (they move later, by the architect's answers to the
     tester's fight: an area heard as it comes, the ceiling's levels; the next entry); one test
     a rule (`sound::sets`): every word heard, the stagger beside a hit, the wind-up, the miss,
     the guard, the knockdown, the gun's shot and reload, the own dash.
  8. **His sets live**: seventeen sets (fourteen rows', three statuses') from his designer's
     table, every line of it carried but the empty press's click (no cue makes it), a guard's
     element bolt's own impact (heard where the drawn bolt ends, by the bolt's set) and the
     riposte's slash family (the Parry's set is the Sorceress's, shared); the chain's three
     stages spread by the body (`vary_by`, the coder's: so that a whole tone stays one);
     Mighty Strike's and the Downcut's wind-ups stopped at their `cut` too (the brief's "stopped
     if the blow is cut"); the Kick keeps her set. No content version is taken here (the
     orchestrator takes one at the merge); the manifest 18,481 to 21,635 bytes.
  9. **Proved for the ear** on a stage of its own, muted: his kit's file of three runs joined
     (in Action at the middle dummy, at the Sparring Master, in First Person), 73 of the 94
     lines of his designer's list heard at their patch and pitch, its trace rendering it again
     to the bit; missing: the Shield Wall's blocks in the live run (the Master's Drills struck
     as hurts with the guard raised, twice: not diagnosed; blocked and broken are heard in the
     second pinned scene), the own musket (not in hand in the First Person run) and the Kick.
     The second pinned scene (`sound/soldier.rs`) hears every beat of his kit by his sets.
- 2026-12-25. The third review's rest and the tester's fight of sixteen (package AP6b, the
  sound's coder seat; review RA3's S2, S5, N1 to N7 and the edges of the first review's cures,
  as the architect put them in this package; report T5 and the architect's answers 1 to 7).
  Each one's fate:
  1. **Cured**: S2 (another body's cast is cut when nothing of it is made, the frame's end
     deciding: 101 of 101 cuts heard, the far band's cast with its bolt never cut); S5 (a
     browser's stop fades from the gain its voice's start set); N1 (a riposte is heard by its
     parry's set); N2 (the pack's parry found once: a frame of sixteen casters 18.2 to 7.3 us);
     N5 (an own area the zone never made is forgotten after 2 s); the edges of M3 (the gate
     counts bolts and areas let go, `let_go`, not a dash's release; SOUND.md 7 names the beats),
     F6 (an own blow after a reload or an item's use is drawn as heard: 168 of 504 blows wrong
     before) and F2 (FEEL.md 8's sentence on the own body).
  2. **Not changed, for their owners**: N3 (the own casts read before the own actions: no row
     can make it, every cooldown is longer than its cast; a cure reads the frame's casts and
     actions as one stream by tick); N4 (`App::predict`'s hand-over of casts has no test of
     its own: one needs the real prediction's casts and their reconciliation, the strike
     harness's client with a cast pressed); N6 (a bolt that ends on the own body is no
     `impact_body`: the own body's blow is one moment, its word's, F2, and the bolt's end is
     drawn a render delay after it; for the architect: whether the own body hears another's
     bolt's impact with its hurt); N7 (the strike test at 240 frames a second and a capture of
     the real client's strike: the tester's); the edge of F3 (a bolt seen in one sample only,
     the eye asked every frame: the effects', `heard_own_bolts`); R2 (its test asserts what
     the base asserted: a document's line, nothing to cure in code).
  3. **The tester's fight (T5)**, each with a test: a death is heard once (F1: a record the
     netcode carried forward is not read; the netcode's part proved through the real client
     for its first owner, not changed); a Fireball's burst is the Fireball's while its maker
     casts a Firebolt (M3, finished: its bolt found in flight, its slot learnt); an area is
     heard on the frame its ring is drawn (the open item 2 below, closed); the ceiling (-10
     LUFS momentary, -1 dBTP, SOUND.md 7: a death and the own hurt at 0.7, the master at full
     volume 0.9); the cap's cuts counted and a screen's click one of the eight; a change of the
     volume or the mute ramped over 5 ms. For the designer: a Firebolt's miss and a catch
     measure the same sound. Not done: the tester's fight as the sound gate's fight (the
     architect's answer 8): the gate's zone fields presets alone, and her kit has none; a
     preset of it (`builds.toml`) would let the gate field her bots without a hub.
- 2026-12-25. The Elder's clips (package A9, designer seat; MODELS.md 9.1; her kit's
  specification of 2026-12-25, kept outside the repository). Decided by the architect with
  the kit: her casts are told apart on her body by where the book is, so her left arm is
  keyed in every clip; `wand_zap` takes `zap`'s place for everybody who holds a wand; the
  content gains the hold `focus` and its guard `ward`. Measured on her skinned mesh with the
  wand and the book as built, every frame of the nine clips: neither prop meets her. Before
  them both did at ease in every frame (the book's corner 1.1 u in her left thigh, the
  wand's tip in her right), the library's free arm put the book behind her hip in every
  cast, and the wand's butt grazed her wrist after `zap`'s strike. Every strike stays on
  the server's tick: a clip's wind-up is stretched to its ability's cast, x1.28 to x2.00
  at 64 and 20 Hz; a cast's stance ends at its release, so what follows a strike is seen
  only through the fade until a clip plays on past its stance. Decided by the designer,
  for the architect to confirm: the wand's idle row carries nothing on the move (in the
  walk, the jog and the sprint neither prop meets her, and carried she ran with stiff
  arms); at the strike the wand points a little in and down, its tip 1.5 u from `zap`'s,
  so that its butt clears her wrist; the guard is raised to its strike and drifts to its
  rest (the draft's two-second loop, a clip without marks, would have been raised to its
  end and held still). Rejected: the draft's book stood straight up facing the front in
  Mend and in Purify's gathered hands; her wrist cannot, and it stands 27 and 47 degrees
  off upright there (11 in the guard, 18 in Healing Spring).
- 2026-12-27. The effect recipes brought onto the `main` of that day (the hand-over's
  package; 4, LOOK.md 13.14, HANDOVER-ABILITIES.md). What holds now:
  1. **The manifest's format is 12.** The recipes were made as format 11; the Soldier's
     sound lines took 11 on `main` first, so the record with both is 12.
  2. **The pin was taken again in three of its fifteen cases**, and is still the old code's:
     the pin's test alone on that `main` (its hand-written effects, a week's changes in
     them) gives 27,072 vertices for the slash, 105,720 for the slash in every shape and
     2,874 for the bolt from the hand (27,756, 109,836 and 2,550 before: a slash is a frame
     old as it is made, 3.2; a homing bolt is seen from the hand), and the other twelve as
     they stood. The recipes give the same fifteen, to the bit.
  3. **What `main` added to the effects stays as code beside the recipes**: the own shot
     that leaves the weapon in the First Person (thin near the eye), the dust of a miss and
     the standing arrow. The shot is drawn by its row's recipe, moved and thinned as before.
  4. **Four beats are only heard**: `blocked`, `broken`, `miss`, `reload` are the sound's
     since its format 11 and no look's beat yet (`the_beats_are_the_sound_s_and_one_more`
     names them). A look for them is open.
  5. The tests of the strike and of the First Person's shot draw with the shipped recipes
     (`Effects::shipped()`): with none (`Effects::default()`) nothing is drawn, which is
     the review's M1 and stays open.
  Rejected: carrying the recipes under the number 11 (a client of the Soldier's format
  would read them as its own and refuse them as "not a manifest").
- 2026-12-24. Effect recipes as content (package AP8, coder seat; 4, LOOK.md 13.14,
  CONTENT.md 3 and 5). `fx.toml` holds the inks and the recipes; a row's `fx` is read and
  checked; the manifest carries them (format 11, 3,295 bytes for today's look); the client's
  effects are drawn by an interpreter over the shapes of `fx.rs`, and the verbs' recipes draw
  what the code drew, to the bit (the pin of 854,502 vertices, committed before the code was
  touched, and the crowd's captures on the commit before and after: the same bytes). Decided
  by the coder, for the architect to confirm:
  1. The beats are the sound's eighteen and one more, `stands`: an area on the floor while it
     is there. A telegraph has no beat: it is the floor's layers of `windup` and `cast`. A
     wind-up, a recovery, a cast, a flight, a mark, a guard and `stands` last as long as what
     they dress; the others are moments with a time of their own (`lasts`). Rejected: a
     `telegraph` beat (two names for one span); the area's standing as its `travel` (a row
     that is a bolt and its area, the Fireball, would have one beat for two things).
  2. A term is the kits' own notation, with the arithmetic fixed to the order the code had,
     so that today's look is data to the bit; three of its words exist for that alone (`C +`,
     `least`, `limit`). Rejected: an expression language (nothing to check a range against,
     and slower); ramps as `from + (to − from) · p` (it is not the code's `k · (1 − p)` to the
     bit).
  3. One reader, in `gm-model`, for the check and for the client; the manifest carries a
     layer as its fields in text. Rejected: records of numbers (larger in the manifest and in
     both browser builds, and a client could not skip what it does not know).
  4. A beat a recipe has no layers for draws nothing, as a set's beat without a line is
     silent; `like` names the recipe whose beats it has where it names none.
  5. Where the wire names no ability: another's bolt and area by what its owner was last
     told to act, **and only where that row names a recipe of its own**; a row that names none
     keeps the amber bolt at 3 units for everybody but its shooter, as before, so that nothing
     changes its look by this package. The word of a hit by what its striker last acted.
  6. No code stands in for a missing table: a client without a manifest draws no ability's
     beat. The rings, the shadows, the light on a struck body, the numbers and a bullet's
     mark stay code.
  7. The inks of before the identity are written as a vertex takes them (`light = "linear"`),
     so that they stay what they were; `side`, `intent` and `aspect` choose among them, and go
     when no recipe names them. The identity's inks are written in sRGB (5).
  8. The crowd's fight draws by the recipes (review RA1, B2), and a kind may name one.
  9. A `release` is an area landing at its place or a bolt leaving a body: its layers may
     stand on either (found by writing the two kits' pages in the format). Nothing makes a
     body's release yet, nor a bolt's `impact`, a `caught`, a mark's beats, `cut`, `refused`,
     `open`, `parried` or `whiff`: the format writes them and the check reads them; the
     moments are the next package's, with the kits' recipes going live (LOOK.md 13.14).
  Files beyond the brief's list: `crates/gm-model/src/fx.rs` (new) and one line of its
  `lib.rs`; `crates/gm-client/src/fx/` (new: `recipes.rs`, `pin.rs`); one directory line of
  CONTENT.md 2; one literal of a test in `crates/gm-client/src/sound/sets.rs` (a `Shot`'s
  ink is what it is drawn by, not a colour); `scripts/check-look.sh` (review RA1, B1: a
  failed bench run fails the gate).
- Open, for the architect, after AP3:
  1. (rule 4's second half: kept, above);
  2. (an area drawn from the snapshot that brings it, a render delay before its burst was
     heard: closed 2026-12-25 by the sound, the architect's answer 5 to report T5, which
     measured 4 frames, 110 ms, in a fight of sixteen: an area's first sample is heard as it
     comes, on the frame its ring is drawn, SOUND.md 3; the picture is as it was);
  3. (the replay viewer's nearer sample: gone, above).
- Open, for the owner:
  1. what "a sound of its own" means: families of patches by kind with each ability its
     own pitch, gain and layers (fits the 2 MiB of patches) or a patch an ability (about
     5 MB, does not);
  2. a budget line for the effects' frame cost, with the number the bench measures
     (proposed 2026-12-24: `[look] max_fx_draw_ms` 1.5 on the reference iGPU, above);
  3. bytes on the wire, each optional: the ability on a hit, the ability on a bolt or an
     area, the ability with a dash (docs/SOUND.md 1.3 says the zone sends nothing for a
     sound);
  4. one's own melee hit shown at the drawn strike by the client's own test, or on the
     zone's word a round trip later;
  5. (the camera impulse on or off by default: on, the architect for the owner, 2026-12-24;
     the box turns it off, above).
