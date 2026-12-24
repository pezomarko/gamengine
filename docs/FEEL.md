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
   for a far body at 64 Hz.)
2. **The strike is the swing's first tick.** For another body it is the tick of the
   sample that turns its stance to the swing, or, for a blow shorter than its band's
   interval, whose wind-up's next sample is its recovery's, the tick of that sample. For
   one's own body it is the predicted tick on which the blow becomes active. The clip's
   strike mark, the slash and the strike's sound are made on the first frame whose tick
   has reached it: the render tick for another body, for one's own the predicted tick the
   frame shows it at. A blow whose swing no frame drew (it was shorter than a frame)
   struck between two frames: the frame that draws its recovery makes its slash, as its
   clip passes the strike and its sound starts there (a wind-up straight to a recovery is
   a swing, as SOUND.md 3 hears it).
3. **The own body is heard when it strikes, not when it begins.** A wind-up may have a
   sound of its own; the strike's sound is at the strike. A blow whose script stops
   running before its strike (the zone's stagger, a refusal, a death) never struck: it is
   neither drawn nor heard.
4. **A thing is heard once.** One's own bolt sounds at its predicted release and not again
   when the zone's copy arrives; its impact sounds when its drawn flight ends.
5. **A message is shown when the picture reaches it.** What the zone says on its reliable
   stream about a blow (a hit, a heal, a parry, a broken guard) is stamped on arrival
   with the newest snapshot tick and shown, in every form it takes (spark, flash, number,
   sound), when the render tick reaches that stamp: on the drawn blow, once.

## 4. Where a look and a sound come from

Sound and look are content. An ability's row names a **sound set** (its `sound` key: which
patch, pitch, gain and layer each beat plays) and an **effect recipe** (its `fx` key: what
each beat draws from the row's own shape, reach and element); `gm-tools content check`
refuses a name it does not know. Patches stay code, synthesised at start, pinned by hash,
the same bytes in the native and the browser build (docs/SOUND.md 1.2). Effects stay unlit
triangles (docs/LOOK.md 13) unless this document argues for more with a frame cost. Clips
come from the two CC0 libraries or are keyed on the rig (docs/MODELS.md 9). The ability in
use is already known to every client while it is wound up, swung, recovered or cast, so
none of this needs the wire; what would is in section 9.

## 5. Identity

(Comes with the designer's package: a colour, a shape language and a timbre for each
element and physical kind; what is seen and heard for each status, a hit, a block, a
parry, a miss and a heal.)

## 6. First Person and Classic

(Comes with the first kit: what a first-person blow and cast show without arms; what
Classic shows of another body's targeted area.)

## 7. The audit table

`docs/FEEL_AUDIT.md` has one row for every ability: who has it, its verbs and times, and
for each of clip, effect, sound on use, sound on hit, telegraph and status visual what
there is and what is aimed at. It is closed body by body: the kits of the eight bodies
first, then the staff's elements, then the creatures. It is finished when no cell is empty
that is not marked "by design, because".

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
  tick from the time since the newest snapshot, the drawn state of
  `ClientState::others_at`, the effects of `Effects::fighter` (told the stance
  `struck_stance` gives it, which makes rule 2's last sentence), an `Animator` over a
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
- **The reel**: for every ability a contact sheet of 1920x1080 frames (wind-up, strike,
  impact) and a line in a script that plays all of them in order for a person.
- **The kit's WAV**: one sound file per body's kit, rendered by the game
  (`--sound-dump`), with its onsets traced to the frames that show them.
- **The effects' cost**: a bench that draws a crowd with its effects on and off, on an
  integrated GPU and on the software GPU, against a line in `budgets.toml`.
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
- Open, for the architect, after AP3:
  1. rule 4's second half, the own bolt's impact heard when its drawn flight ends, is not
     done: the drawn flight is `fx::Tracer`, in `crates/gm-client/src/fx.rs`, which tells
     nobody when or where it ends, and the package was not given that file. The impact is
     still heard at the zone's removal at render time, as before. What it takes: the
     effects report the own bolts whose drawn flight ended on the world or a body this
     frame, and where; `online.rs` hands them to the sound as impacts; the zone's
     removal of a predicted shot's copy is then silent (the shot tick tells it, as
     above);
  2. an area is drawn from the snapshot that brings it (`others_at` shows an entity from
     its first sample before the render tick reaches it), a render delay (94 to 250 ms)
     before its burst is heard; drawing it from its tick, as a bolt is drawn since
     2026-12-24, keeps rule 1 for areas and shows every area that much later, its
     telegraph included;
  3. the replay viewer keeps the nearer sample (`crates/gm-replay/src/play.rs:22`); it is
     silent and draws no slash, so nothing disagrees with it, and its stances turn half a
     tick early.
- Open, for the owner:
  1. what "a sound of its own" means: families of patches by kind with each ability its
     own pitch, gain and layers (fits the 2 MiB of patches) or a patch an ability (about
     5 MB, does not);
  2. a budget line for the effects' frame cost, with the number the bench measures;
  3. bytes on the wire, each optional: the ability on a hit, the ability on a bolt or an
     area, the ability with a dash (docs/SOUND.md 1.3 says the zone sends nothing for a
     sound);
  4. one's own melee hit shown at the drawn strike by the client's own test, or on the
     zone's word a round trip later;
  5. the camera impulse on or off by default.
