# RA3: review of "the first kit is heard" (`skills/first-kit-heard`, 9f4b85e5..a35e4b3c)

Reviewer seat, team Abilities, 2026-12-25 (00:54 to 01:50 CET). Checkout
`the checkout-review-abilities`, detached at a35e4b3c, left clean
(`git status`: nothing to commit). Read cold: the code and the contracts first, the maker's
report after.

**Verdict: fix first.** Three findings must be cured before the merge (M1 to M3), all in
`crates/gm-client/src/sound/cues.rs`: M1 is a few lines (tried), M2 a few lines and a
sentence in three documents, M3 the largest (an area told from the bolt or the cast that
made it). Six more should follow soon (S1 to S6), seven are notes. The stop of a voice,
the cast's first tick, release and cut for the own body, the statuses, the guard's window,
the strike's first frame and the cures of the first review are sound but for what is
listed.

**For the architect.** (1) Answer 2 to the maker's report (the 0.4 s window) was given on a
measurement that was a Burn's pulse read as an area's blow (M2): it is to be decided again.
(2) M3 takes back AP5's decision 4 for areas and their words (the ability "by what its
owner last acted"), which could not be heard when it was made. (3) The kit's table for
Josip's ear says 24 of 45 lines present; three of them are pulses (M2): 21.

## The proofs

`docs/abilities/review/RA3/patches/RA3-proofs.patch`: tests
only, `git apply` on a35e4b3c (a new file `crates/gm-client/src/sound/ra3.rs` with its `mod`
line, a test in `sound/mixer.rs`, a test-only counter in `sound/cues.rs`, a test appended to
`crates/gm-core/src/sim/tests.rs` and one to `crates/gm-model/src/anim.rs`). What each
printed here: `patches/RA3-proofs.out.txt`.

- `cargo test -p gm-client --locked ra3_ -- --nocapture`: thirteen fail, each saying what it
  found (M1 to M3, S1 to S4, N1); the mixer's passes (the stop is sound); one is `--ignored`
  (a measurement).
- `cargo test -p gm-model --locked ra3_`: fails (S6).
- `cargo test -p gm-core --locked ra3_ -- --nocapture`: passes; it states when the zone
  tells a Fireball's blows (M2's ground).
- The tip's own tests beside them: 401 passed, 4 ignored
  (`logs/RA3/gm-client-all.log`); `gm-tools content check
  --built assets/built/content`: "the committed bundle ... is what the sources build"
  (version 61, 18 sound sets).

Line numbers below are a35e4b3c's.

## Must fix before it is merged

### M1. A word that plays nothing takes a body's 0.3 s: a blow on a body she burns, landing within 0.3 s after its pulse, is heard by nothing

- **What.** `Scene::struck` (`cues.rs` 1179-1187) drops a word within `HURT_GAP_SECS` of the
  body's last and writes the new word's time down (`hit_at.insert`, 1187) before it looks for
  the line (1191-1212). Her sets have no `hit` line by design (a Firebolt's hit is its
  `impact_body`; a Burn's pulse is silent until P12), so their words now play nothing and
  still take the gap. Before the branch every word that took the gap was a `hit` heard: the
  pulse's own thud stood for the blow that came within 0.3 s of it.
- **How it shows.** `ra3_k11_a_silent_word_takes_the_gap_of_a_blow_that_would_be_heard`: a
  body burns from her Firebolt (a pulse a second, by her, silent); a swordsman, whose row
  names no set, strikes it on each tick of a second: "a sword's blow on a body burning from
  her Firebolt is not heard to land when it comes [0 .. 19] ticks after the Burn's (silent)
  pulse: 20 of the 64 ticks of a second".
- **What it costs.** It is the brief's first point: a rule of the new sets leaks into a row
  that names none (her row's silent word silences the sword's `hit`). While a Sorceress in
  sight keeps a body alight (a Firebolt's Burn lasts 6 s, its cooldown is 1.2 s: a boss
  burns for the whole fight), three in ten of everybody's blows on it land with no sound of
  a hit within 0.3 s of them, though the spark and the number show; before, each had one.
  The scripted fight cannot see it: its rows are stripped (`Book::unnamed`), so no word in
  it is silent.
- **Smallest cure.** Take the gap only for a word that plays: look the line up first and
  `hit_at.insert` only then; a held word takes it when it is let go as something heard.
  Tried by hand (the insert moved behind `book.line(of, Beat::Hit, ..).is_some()`, kept for
  a `hurt` and a held word; then put back): the test passes, and the scripted fight's pin
  and the kit scene's pin both hold.

### M2. A Fireball's catch is never heard; what the proof heard as its catch was its Burn's pulse

- **What.** `Scene::caught_by` (`cues.rs` 1218-1240) plays nothing for a word of a bursting
  bolt's ability stamped within two ticks of its area's first sample ("the bolt's own hit",
  1223) and plays `caught` for one within `CAUGHT_SECS`, 0.4 s (56, 1226). The comment at 53,
  FEEL.md 9 (2026-12-25, item 4) and the report (1.2, 6) give the measurement the 0.4 s
  stands on: "an area's blows come up to 0.35 s after its first sample (a Fireball's on the
  real client at 20 Hz)". The zone does not do that.
- **How it shows.**
  - The zone makes a bolt's area on the tick the bolt lands and pulses it in the same step
    (`gm-core/src/sim/zone.rs` 1736-1744, `Trigger::Area` to `spawn_area`, delay 0; 1326
    `pulse_areas`). `ra3_a_fireball_s_area_strikes_on_the_tick_its_bolt_lands` (gm-core, a
    real `Zone`, 64 Hz and 20 Hz): `+0 Projectile` on the bolt's body, `+0 Area` on it and on
    a body 32 units off, no blow told to a body 72 units off (linear falloff rounds its share
    to nothing; it burns all the same), then `+16 Dot` on all three (`+3` at 20 Hz): the
    Burn's pulse, on the zone's whole seconds whenever the area landed.
  - `ra3_k10_a_fireball_s_catch_is_silent_and_its_burn_s_pulse_is_the_catch` (the bundle's
    own sets, the words as the zone tells them; another's Fireball and the own): "`caught`
    as the Fireball bursts on bodies [] (the area harmed 4 and 5); a quarter of a second on,
    at its Burn's pulse, on bodies [6] (6 is the one it did not harm)". With the pulse on
    each of the 64 ticks of a second after the landing: "a `caught` as it bursts in 0, at
    the pulse on a body the area harmed in 7, on the body at its edge in 23, any `caught` at
    all in 23".
  - The proof's own trace (`audio/AP6a/sorceress-kit.trace.tsv`): the burst at frame 315,
    then two `word-hit fire_impact` at frame 319 on bodies 5 and 7, which stand at x -288 and
    -96, 96 units either side of the bolt's body 6 at -192: on the edge of a sphere of 96,
    where the area's blow rounds to nothing (the zone test's third body): no blow is told
    there, and the Burn is laid all the same (their `fire_out` at frame 828). What crackled
    was their first pulse.
- **What it costs.** Her designer's `caught` of the Fireball ("each hit's word; the nearest
  three") is silent for every body the burst harms, and in about a third of casts crackles
  up to 0.4 s late on bodies it only set alight. The architect confirmed the window (answer
  2) on a sentence that was a pulse read as a blow. The kit's table for Josip's ear counts
  those pulses as lines present (`audio/AP6a/sorceress-kit.table.md` rows 11 and 13; row 25,
  Flame Burst's "left dummy", is the second crackle of body 6 at frame 1290, body 5 was
  never caught): 21 of its 45 lines are there, not 24. The table pairs a trace row with a
  line by patch and pitch, not by body.
- **Smallest cure.** In `caught_by`: (a) of a bursting bolt's words at its landing drop only
  the bolt's own: the word whose `at` is the bolt's point (`ZoneEvent::Hit::at` is a bolt's
  point on the hull and a body's centre for an area), or the first word on the body the
  bolt ended beside; the rest are the catches; (b) after the area's first sample allow what
  a word can be late by (a far band's interval, as `Told::due`'s hold: 6 ticks at 64 Hz, 2 at
  20 Hz), not 0.4 s. Then line 53's comment, SOUND.md 2.1 and FEEL.md 9 item 4 say what was
  measured, and the table is made again.

### M3. A burst and a catch are heard by what their maker acted last, and her sets differ by ability

- **What.** Another body's area takes its ability from its owner's last `acting` as its
  first sample is read (`cues.rs` 571-578 `thing_of`, 663-672 `area_of`); a word of a hit
  from the striker's last `acting`, or the own hand's last action (1192-1198). AP5 decided
  so when every row was heard by the verbs' sets, where the ability made no difference to
  an area or a hit. With her sets it does: a Fireball flies 900 u/s for up to 3 s, a
  Firebolt is cast in 0.2 s on a cooldown of 1.2 s, and she casts it while the Fireball
  flies.
- **How it shows.**
  - `ra3_k1_another_s_fireball_bursts_as_the_firebolt_cast_while_it_flew`: alone, the burst
    is `(FireImpact, 0.8, 1.0)` and the roar of its flight is stopped; with a Firebolt
    begun while it flew, `([(FireImpact, 1.25, 0.55)], false)`: the Firebolt's small
    `impact` where the Fireball burst, no thump under it, and the Fireball's `travel` voice
    not stopped (`beat` matches `whose` and `of`, 510; the area's `of` is the Firebolt).
  - `ra3_k1_an_area_read_in_the_frame_of_its_maker_s_next_cast`: `read_tracks` (`mod.rs`
    82-128) reads all of one entity's samples up to the render tick, then the next entity's,
    a body before the area it makes. In a frame that reads two ticks (every frame at 30
    frames a second, one in fifteen at 60) a caster who lets a Flame Burst go on one tick
    and begins a Firebolt on the next has her cone heard as `(Impact, FireImpact, 1.25)` for
    `(Release, FireRelease, 0.9)`, its charge not stopped.
  - `ra3_k1_the_own_fireball_s_catch_is_heard_by_the_firebolt_let_go_while_it_flew`: the own
    Fireball's words after an own Firebolt was let go are looked up in the Firebolt's set
    (no `caught`, no `hit`): 3 heard alone, 0 with the Firebolt between. (Its words are
    stamped as a pulse's are, since M2 drops the true ones: this is what silences the own
    catch once M2 is cured. The own burst itself is right: `landed` goes by the shot's tick.)
  - `ra3_k1_the_own_fireball_bursts_twice_after_a_wand_s_bolt`: the Fireball is a spell of
    the wand too, and the wand's own bolt is a row without a set. An own area a bolt made is
    taken for "the own body's last shot's" (`area_of`, 669): a wand's bolt let go while the
    own Fireball flies makes the zone's copy of its area the wand's, so it is "heard as it
    comes" (`own_copy`, 678): `[(OwnBoltEnd, FireImpact), (AreaMade, Burst)]`, the burst
    heard twice, against SOUND.md 3's "not again".
- **Smallest cure.** A bolt keeps its ability from its first sample (`Seen::of`, already).
  When a bursting bolt is removed, remember `(owner, of, tick)`; an area of that owner whose
  first sample is within a band's interval of it takes that `of`, and so stops that bolt's
  `travel`. An area made by a cast takes its owner's `acting` as of the area's own tick (the
  `Seen` can keep the tick `acting` last changed and the one before). Keep the area's `of`
  beside `area_tick`, and play the held words by the area's `of`, not the word's; for the
  own body the area's `of` is the shot's whose drawn flight ended (`landed`), not
  `self.shot`.

## Fix soon

### S1. The 0.4 s window: what it gets wrong, and how often

Any word of that striker within 0.4 s either side of her last area is `caught` while what
she last acted is a catching row (`cues.rs` 1201-1210, 1222-1226). A Burn pulses on the
zone's clock (`zone.rs` 1329), not at a time after its area. By the phase of the zone's
second the area lands on (64 at 64 Hz):

- `ra3_k2_a_burn_s_pulse_near_an_area_s_landing_is_heard_as_a_body_caught`: a body burning
  from an earlier Firebolt, 900 units from her and behind her, nobody in her area: heard as
  `caught` by her Flame Burst in **39 of 64** (its pulse 12 ticks before to 26 after; before
  the landing only while she casts) and by her Seal in **51 of 64**.
- `ra3_k2_a_caught_body_s_own_first_pulse_is_caught_again`: the one body her Flame Burst did
  catch is heard caught twice in **7 of 64** (the proof's trace has it: bodies 6 and 7 at
  frame 1275 and again at 1290).
- With the window at six ticks, M2's cure (b) (tried by hand: `CAUGHT_SECS` 0.094, then put
  back): 13 of 64 for both, and 0 of 64.

The report names the imperfection; the numbers and the cause (the zone's clock) were not in
it.

### S2. Another body's cast cut late is not heard as cut, an Ember Flick's never; a cast whose first sample was lost is heard as cut

- `cues.rs` 733-742: a cut is heard when `s.tick + slack < since + cast`, slack 6 ticks at
  64 Hz and 2 at 20 Hz. `interrupt = "on_damage"`: any blow cuts a Firebolt, a Fireball, a
  Seal, an Ember Flick. `ra3_k3_another_body_s_cast_cut_late_is_not_heard_as_cut`, every
  tick sampled, the cut on each tick of the cast: **39 of 101 cuts not heard**:

  | | cast | a cut is heard when it comes on tick |
  |---|---|---|
  | 64 Hz Firebolt, Flame Burst | 13 ticks | 1 to 6 (6 of 12) |
  | 64 Hz Fireball, Seal | 26 | 1 to 19 (19 of 25) |
  | 64 Hz Ember Flick | 7 | never (0 of 6) |
  | 20 Hz Firebolt, Flame Burst | 4 | 1 (1 of 3) |
  | 20 Hz Fireball, Seal | 8 | 1 to 5 (5 of 7) |
  | 20 Hz Ember Flick | 2 | never (0 of 1) |

- The other way, `ra3_k3_a_cast_that_ran_its_course_is_cut_when_its_first_sample_was_lost`:
  a caster in the far band (beyond 1,536 units; hearing reaches 2,048), the one snapshot
  that first showed her cast lost: a Firebolt that ran its course is heard as cut in **5 of
  6** phases of the band's schedule, a Fireball in **4 of 6** (faint at that distance, and
  her bolt's release follows the snuff).
- Cure: for a row whose cast makes a bolt or an area (all of hers that have a `cut`), a
  cast is cut when its stance leaves the cast and no bolt and no area of that body is made
  within a band's interval: the release is seen as a thing made, so no clock of the cast is
  needed, and neither a late first sample nor a late cut is misread.

### S3. Eight Burns end in one frame and take the frame's eight cues (content: one field)

`sounds.toml`: `status/burn`'s, `status/haste`'s and `status/silence`'s `ends` have no
`most`. An area lays its status on every body on one tick (Fireball and Seal
`max_targets = 8`, Flame Burst 6), so they end on one tick. `ra3_k5_eight_burns_end_in_one_frame`:
"8 `fire_out` start in the one frame the Burns end in, and the blow struck in that frame
is heard 0 times" (a swordsman 800 units off: the nearest eight win, SOUND.md 3). The
proof's trace has it small: three `fire_out` at one sample (frame 828), three `boon_land`
at one sample (frame 1065). Cure: `most = 2` on the three lines, as her designer gave the
Burn's `pulse`. Said because the brief asks what reaches a row without a set: Tail Wind
(`abilities.toml` 1608, no `sound`) lays Haste on up to eight allies; their `ends` is a sound
that row did not make before (by the architect's "whatever laid it"); and a Silenced body
of any element hears her fire's snuff (`status/silence`'s `refused`, `fire_out`) for a cast
its prediction refuses.

### S4. At 20 Hz a row without a set does not sound "as today" on the tick: the gaps in doubles

762edcfd (the first review's N3) moved the scene's times to `tick as f64 * self.dt as f64`
(`cues.rs` 591, 1179) against `HURT_GAP_SECS as f64`, `STEP_GAP_SECS as f64` (1183, 843). `dt`
is still a single: at 20 Hz six ticks are 0.300000004 s against a gap of 0.300000012, three
ticks 0.150000002 against 0.150000006. A second hit on a body exactly 0.3 s after the
first, and a step exactly 150 ms after the last, are now never heard at 20 Hz (the town's
rate); before, they were heard or not by the tick.
`ra3_k7_a_hit_three_tenths_of_a_second_on_is_never_heard_at_20_hz` (the sword's `hit`): "of
2000 ticks at 20 Hz, a second hit 6 ticks (0.3 s) after the first was heard on 914 before
this branch and is heard on 0 now". At 64 Hz nothing moves (a sixty-fourth is exact), which
is why the scripted fight's pin holds. Cure: compare ticks, or make `dt` a double from the
rate; SOUND.md 3's "no oftener than every 0.3 s" hears a hit exactly 0.3 s on.

### S5. In a browser a voice stopped in the frame of its start fades from the chain's last gain, not its own (read, not run)

`web.rs` 292-304: `Stop` calls `move_param(&chain.gain.gain(), now, 0.0, secs)` (92-100),
which cancels what is scheduled at or after `now` and anchors on `p.value()`. The voice's
own gain was scheduled by `play_cue` at this same `now` (347, same task: `current_time` has
not moved), so it is cancelled with the rest, and `p.value()` is what the chain last
rendered: the gain of the voice before it, 0 after a stop, 1.0 on a chain never used. The
voice plays its 8 ms from that. `end_frame` (`mod.rs` 417-428) makes exactly this order for a
voice begun and stopped in one frame: every cast begun and let go while a tab was hidden or
a frame hitched. Natively it is right (below). Cure: anchor the stop's ramp on `chain.loud`.
Not run: no browser run is in this brief.

### S6. A crouch taken during a swing or a recovery is faded by the strike's ease (one line)

`gm-model/src/anim.rs` 750-764: `struck` is set where the stance changes (754) and not
cleared where only the posture does (759-763), so a posture's fade that begins while the
body is still in the swing or the recovery it struck into goes by `ease_out` (787). FEEL.md
9 says "every other fade eases in and out as before".
`ra3_a_crouch_after_a_strike_fades_as_any_crouch` (two bodies in the same recovery for the
same time, one from its wind-up, one from standing, crouching on the same frame): "the
first frame of a crouch (144 frames a second) brings the body down 2.315 units after a
strike and 0.199 units otherwise". Cure: `self.struck = false` in the posture's branch.

## Notes

- **N1. The `parry` set's `hit` line ("the riposte lands") can never play.** The own parry
  sets no `acted` (`cues.rs` 933), another's `PARRY` carries no `acting`: the riposte's word
  is heard by what was acted last. `ra3_k4_the_riposte_s_hit_is_never_the_parry_s`: after a
  Firebolt it plays nothing.
- **N2. What a frame pays: `Book::parry` is asked once a body's sample** (`cues.rs` 754,
  whatever the stance) and scans the pack each time (`sets.rs` 213-219).
  `ra3_what_a_frame_pays_with_sixteen_casting` (`--ignored`; a debug build, two runs on a
  machine at load 19 and 7): sixteen bodies casting her kit at 64 Hz and 60 frames a second
  cost the whole scene 15.7 and 57.5 us a frame, 11.5 and 36.2 us of it `Book::parry`; every
  cue asked was started (3,845 of 3,845: the frame's eight never bit). Microseconds in a
  debug build: the new rules cost a frame nothing that can be seen. The scan kept once in
  `Book::new` takes two thirds of it away.
- **N3. `own_casts` is read before `own`** (`online.rs` 2607-2609): a frame holding the
  release of one cast of a slot and the first tick of its next would mark the new cast let
  go and stop its charge (`cues.rs` 1058). No row can do it today (every cooldown is longer
  than its cast).
- **N4. Nothing tests `App::predict`'s part** (`online.rs` 1971-2001: a script begun,
  stopped, a press refused while Silenced, from the real prediction and its
  reconciliation); the scene's tests feed `OwnCast` by hand. Read, and sound for what I
  walked: a refusal, the zone's stagger, a death, a release already predicted, a replay
  that begins the same script again (same `(slot, started)`: nothing said).
- **N5. A stale `own_areas` entry** (`cues.rs` 954-957): a predicted own area the zone never
  made stays, and silences a later copy of that slot's area that the prediction did not
  cast.
- **N6. A bolt that ends on the own body is no `impact_body`** (`cues.rs` 581-585, 879: the
  own body is not among the samples). As before the branch; her Firebolt's set makes the
  impact "the hit's sound" and has no `hit`, so an enemy's Firebolt on the own body is the
  `hurt` alone. For the next package.
- **N7. What the strike test holds.** Its made-up blow now turns nine degrees a frame of
  its clip (it was three) and "seen" is a degree. By hand, `FPS` set to 90, 165 and 240: all
  pass at 90 and 165; at 240 the clip is a frame after the strike again in 14 of 14 own
  cases and 77 of 182 of another body's (4 ms: nobody sees it; said so that the document's
  "frame for frame" is read with its three rates). No capture of the real client shows the
  blade and the cut on the strike's frame (COMMON.md 4 asks one of a visual change; the
  tester's burst of report T3 section 1 is the one to run again).

## The cures of the first review's findings

Each cure cures what the first review showed. Six have an edge left or a test weaker than
its name, said beside them; none of the edges is a reason to hold the merge. Checked twice:
by this seat (the branch's seven `ra1_` tests pass here, and the first review's own F5 test
from its patch, applied, run and removed, passes: 72, 36 and 18 vertices at chest height in
the frame the slash is made in at 30, 60 and 144 frames a second), and by a second reader
who read each cure against the first review's text and patches without running anything;
what that reader found is taken up below only where I checked it against the lines or ran
it.

| | Cure | Holds? |
|---|---|---|
| R1 | `script/stage.rs` 683: no line runs in a picture's frame | yes: `ra1_a_line_after_a_burst_waits_for_the_burst`, `ra1_a_press_after_a_shot_waits_for_the_shot` (the first review's tests) |
| F5 | `fx.rs` 985 `age: dt`; `anim.rs` 754, 787 `ease_out` | the slash: yes. The clip: at 30 to 165 frames a second for a cut as fast as the test's (N7), and only out of a drawn wind-up (754): a swing entered from another stance (its wind-up's samples lost, a blow without one: SOUND.md 3 hears both as a swing) keeps the old ease while its slash and its sound are on that frame. S6 (the crouch) |
| M1 | `cues.rs` 1298-1325: a line and its layer chosen as one | yes: `ra1_a_layer_is_never_heard_without_its_line`; read: a line that takes the eighth place drops its layer, a layer never stands alone |
| F2 | `fx.rs` 726: a blow on the own body is due as it comes (the architect's) | yes: `ra1_a_blow_on_the_own_body_is_one_moment`, 0 of 546 apart. FEEL.md 8 (173-182) still says the own body's red edge falls on the frame of the drawn strike |
| M3 | `mod.rs` 336-342: beats counted (`b_<beat>`), the gate reads them | the false red: yes. But `b_release` counts another body's dash too (`cues.rs` 786-797, the move's `release`), so the gate's "bolts and areas heard let go" (`check-sound.sh` 140) passes with no bolt heard, where `launches` was the bolt's patch alone; and SOUND.md 7 (523-528) still states `swings` and `launches` |
| F3 | `online.rs` 234-240: a zone's bolt whose way on leaves the eye's PVS went out of sight | yes for the first review's case. Left: a bolt seen in one sample only (`before` is `last`, 234-239: the way on is the place itself, in sight); and the eye is asked again every frame while the track is kept (213-241), so a shooter who steps back into sight of that place while the drawn bolt still flies has it ended and heard there (`fx.rs` 1091-1096). The test stands a closure in for the PVS (`strike.rs`, `End::LeftSight`); the map's own path (`online.rs` 2726-2732) is run by no test |
| F6 | `online.rs` 168-176: a blow the prediction runs is drawn over the zone's `DASH`, `GUARD`, `PARRY` | yes for those three: `ra1_the_own_blow_after_a_dash_is_drawn_as_it_is_heard`, 0 of 252 (its prediction never dashes or guards, so line 168 is always true in it; its slash is counted as made, `strike.rs` 1669). A blow pressed as a reload or an item's use ends is still drawn by the zone's word (`RELOAD`, `USE` are not in 175-179) |
| R2 | BUILDING.md 901, CLIENT.md 1387: `press 1 0`, "not `hold 1 0`" | yes (the documents; `hold` is as it was, as the first review asked). The test added for it asserts what 9f4b85e5 already asserted (`stage.rs` 880-883 there: `press 1 0`, `shots 3 fb` in one frame) |
| R4 | `mod.rs` 872: the check fails without its files; `check-sound.sh` 145-148 runs it on the fight | yes, read; the gate not run here |

## Tests that cannot fail, or do not hold what they say

- No test has a Fireball land with the zone's own timing, and none a maker who acts again
  before her thing lands: M2 and M3 passed through. The pinned kit scene
  (`sound/kit.rs`) has no Fireball that lands at all (the own one is cut, hers is cut by a
  stagger) and stamps its words with the frame's number (224: `tick: frame as u32`), seven
  ticks after its Flame Burst's area: with M2's cure (b) those words fall outside the
  window, so the scene is to stamp them as the zone does (a tick before the area's) and be
  pinned again.
- The scripted fight is pinned with every row's set stripped: it shows that the code heard
  by the verbs' sets alone is unchanged, not that a row without a set is unchanged beside
  rows that have one (M1), nor at 20 Hz (S4).
- **A third of the hit cases cannot see a missing blade.** `blade_drawn` (`strike.rs`
  110-116) asks for any vertex at chest height between 0.7 of the reach and the reach from
  the striker; the dagger's struck body stands in that ring, and its spark, made on the
  same frame, answers for the blade. By hand, the slash made at age 0 again (`fx.rs` 985,
  then put back): `another_body_s_strike_is_one_frame` 546 of 546 wrong;
  `a_hit_is_shown_on_the_drawn_strike_once` on a known body 546 of 1,092, on a stranger 546
  of 1,092, every one of them the sword's and none the dagger's; on the own body 1,092 of
  1,092. (FEEL.md 9's own "546 of 1,092" is this.) The blade is held by the cases that do
  see it; the 1,092 that do not are counted as proof all the same.
- The gate's `b_release >= 1` and the test named for R2 (the table above); N7.

## What was found sound

- **The stop of a voice, natively** (`mixer.rs` 273-280, 312-317; `mod.rs` 417-428), by
  `ra3_a_stop_twice_of_a_stolen_voice_and_in_the_block_of_its_start` (passes): a voice
  stopped twice fades once, to the bit; a stop in the block of its start fades it from its
  first sample and it is over in 8 ms; a stop for a voice already stolen, and for one that
  ran out, changes no sample of anything; a voice stolen while it fades is taken over
  without a step; every block rendered under the allocator that panics, stops in the queue.
  No patch of a line is a loop (`sets.rs` 111), so nothing can sound for ever: left
  unstopped (its body out of sight, its release not seen) a charge ends at its cast's length
  and the longest voice a line can stop, the Fireball's `travel`, in 0.62 s. A zone left or
  entered sends `Quiet` and clears the scene (`online.rs` 454, 906); `set_rate`, which starts
  the voices' names again at 1, only ever follows a `quiet` (906-907).
- **The stop in a browser, by reading** (`web.rs` 292-304, 321-336): a second stop finds no
  chain (`chain.voice = 0`); a stolen or reused chain carries the newer voice's name; a stop
  for a source that ended does nothing to it; `Quiet` leaves no source. One fault: S5.
- **A row without a set** otherwise: `beat` gives it voice 0 and keeps nothing; `own_casts`
  skips it (`cues.rs` 1077); `removed`, `own_copy` and the held words are behind
  `Book::named` (874, 678, 1201). What does reach it: M1, S4, and the statuses' sets by the
  architect's decision (S3).
- **The own cast**: its first tick, its release on the tick the script ends (`mover.rs` 738:
  the script is gone on its release tick, so `predict` says no `Stopped`), its cut a round
  trip after the zone's, by reading (N4).
- **The strike's first frame.** A slash is at most 0.25 s old when made (`fx.rs` 772) and
  lives 0.34 s or more (779): always drawn at least once; everything of it is one frame
  earlier and nothing else of it changed. `Animator::struck` is recomputed at every change
  of stance; the eased weight ends flat. One leak: S6.
- **A parry's whiff**: a window that ran out stays `PARRY` through its recovery (`zone.rs`
  2726), so the 0.25 s rule sees it; a met one is closed at once.
- **The content**: her twelve sets are her designer's file field for field (both parsed and
  compared: `drafts/abilities/sorceress/sounds-as-content.toml` against `sounds.toml`, no
  difference); the bundle reproduces.

## Facts in the maker's report that turned out wrong

- "An area's blows come about 0.35 s after the area's first sample" (1.2, 6): they come on
  the area's tick; what came 0.35 s after was the Burn's pulse (M2).
- "24 of 45 lines are present" (4): 21; three of the 24 are pulses (M2).
- "Flame Burst's catch: three bodies, the middle one heard twice" (the table's note): two
  bodies, 6 and 7, each heard twice (frames 1275 and 1290).
- "every row without a set sounds as before to the bit" (summary): at 64 Hz with every row
  stripped. Beside her rows a blow after her silent pulse has no hit near it (M1); at 20 Hz
  the gaps fall otherwise (S4).

## What was not read, and not run

- Not run: any browser (S5 is read), `scripts/check-sound.sh`, a stage, the sizes, clippy
  and the wasm builds: the brief names none of them for this seat. No capture was made.
- The cures of the first review's nine findings were also read by a second reader (an
  agent of this seat, reading only); its points are in that section where I checked them
  against the lines or ran them, and left out where I did not.
- Not read: the documents' diffs line by line beyond FEEL.md 3, 4, 9 and SOUND.md 2.1, 3, 4,
  5, 6 (CLIENT.md 9.1, BUILDING.md, CONTENT.md, LOOK.md only where a finding led); the
  patches' tables (`gm-model/src/sound.rs`, not in this range); `gm-server`.
- The weathers of the first review were not put through its harness for the new cues. One
  was applied by hand where a new rule has a clock of its own (a lost first sample: S2); the
  words of M1, M2 and S1 are stamped as in fair weather (a tick before their tick's
  sample), which is the case the rules were written for.
