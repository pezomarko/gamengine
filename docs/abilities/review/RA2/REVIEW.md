# RA2: review of pull request 224 before it is merged (the hold, the flinch, the camera's jolt)

Reviewer seat of team Abilities, 2026-12-25. Checkout:
`the checkout-review-abilities-2`, detached at 9d33cc0c. Range read:
`88a68954..9d33cc0c` (six commits).

Status: FINISHED 2026-12-25 00:57 (started 00:16). The checkout is clean and detached at
9d33cc0c; nothing was committed, fetched or switched. Every patch in `patches/` applies alone
with `git apply` (after a run: `git checkout -- crates`). The candidates in the working log
at the end are the notes of the way here: what became of each is in the findings.

## Judgement

**Fix first.** The three mechanisms are well made where the maker looked: the hold's
arithmetic is right, nothing of the simulation, the prediction or the frames sent reads any
of it, the jolt is whole in the frame that makes it and never moves the camera's place, the
setting is kept. In fair weather every hit holds and flinches once, on its frame.

What is wrong is in what decides *that there was a blow*:

- The client cannot tell a blow's word from a pulse's, and the rule the PR uses instead
  ("its striker is in a blow") is true of most pulses in a melee: a bleeding body twitches
  once a second, and a bleeding player's camera jumps for a status (P1). The PR's contract
  says this is not built, and the architect confirmed it on that word.
- The own striker's hold, and with it a heavy blow's nod of the camera, was measured
  against bodies that never dodge on one link. Against a body that dodges every hold a
  heavy blow gets is for a miss, and on a good link at 100 ms one hold in twelve is false:
  both over the line the architect set for the constant (O1).

Those two change what every player feels by default into something that is sometimes
untrue, and both are cheap to settle before the merge (P1 a rule of a few lines or two bits
on the wire; O1 a decision and at most one constant). The rest can follow: a getting up
that would hide a wind-up the day its clip lands (G1, one line), what many strikers do to a
body's wind-up (G2) and to the own camera (J1), the feel that is dropped in bad weather
(W1).

| | Finding | Mark | Shown by |
|---|---|---|---|
| P1 | a lasting harm's pulse is held, flinched and jolted as a blow | **must fix before it is merged** | `patches/P1-a-pulse-is-taken-for-a-blow.patch`: 1,366 wrong; 86% of a dagger's Bleed's pulses, a camera jolt on 26 to 30% of a Venomer's |
| O1 | the own hold with no hit: 16.7 to 44% against a body that dodges, 8.0% at 100 ms without loss | **must be decided before it is merged** | `patches/O1-own-hold-dodger-and-links.patch` |
| G1 | a blow begun as a knockdown ends is drawn as a getting up | fix soon (one line; dormant until the clip lands) | `patches/G-anim-getup-windup-stride.patch`: fails |
| G2 | holds take a quarter of a struck body's wind-up under four strikers, nine tenths under fifteen | fix soon (a decision) | same patch, a table |
| J1 | the jolt under many blows is a shake: 80% of the time more than a degree off under fifteen | fix soon | `patches/J1-jolt-under-many-blows.patch` |
| W1 | in bad weather a hit shown early holds nobody and makes no flinch | fix soon (with RA1's F4) | `patches/W1-hold-in-bad-weather.patch`: 659 of 4,368 |
| G4 | a held stride drawn without a clip moves | note | `patches/G-anim-getup-windup-stride.patch`: fails |
| N1 to N11 | eleven notes | note | each by its lines |

## Findings

(most costly first; filled as they are shown; the order and the index are made at the end.
Paths are under `` at 9d33cc0c unless
they begin with a slash; `patches/` is
`docs/abilities/review/RA2/patches/`; logs are in
`logs/RA2/`. A patch is applied in the checkout with
`git apply FILE`, run, and taken out with `git checkout -- crates`.)

### P1. A lasting harm's pulse is felt as a blow: the bleeding body is held and flinches, its own camera jolts, and its striker's swing hangs in the air  [MUST fix before it is merged]

- **What.** The wire's `Hit` says who, whom, how much and where; it carries no kind
  (`crates/gm-net/src/control.rs:963`; the zone has one, `HitKind::Melee|Projectile|Area|Dot`,
  `crates/gm-core/src/sim/zone.rs:350-356`, and drops it). So the PR tells a blow's word from
  any other by its striker alone:
  - another's word: its striker is drawn in SWING or RECOVER of an ability that begins
    with a melee arc (`blow_of`, `crates/gm-client/src/app/online.rs:365-377`, used by
    `held_by` 536-578 and `flinch_of` 481-526);
  - a word about the own body, as it comes: its striker's newest record acts such an
    ability, wind-up included (`newest_blow`, online.rs:393-403, used by `own_struck_of`
    440-471 and `jolt_taken` 409-433);
  - the own hand's word: any own blow became active within the last second
    (`OWN_WORD_SECS`, online.rs:169, read in `App::told`, online.rs:2779-2787).
  A Bleed's or a Burn's pulse is a `Hit` of its source's hand on the whole seconds of the
  zone (`pulse_dots`, zone.rs:1329-1331, 2014-2064: attacker `slot.source`, amount over 0,
  nothing absorbed). A body that gave the harm and fights on is drawn in a blow most of the
  time: its pulses pass all three tests. FEEL.md 9 (the flinch, decided 1) says the opposite
  is built: "A blow's word alone makes a body flinch: a bolt's, an area's and a pulse's do
  not (their striker is drawn in no blow, and a burn's flinch every second would read as a
  tic)"; the PR's tests assert it only for a striker drawn winding up, casting or idle
  (`crates/gm-client/src/app/online/strike.rs:1939-1944`: "a striker drawn {stance} (a bolt's, a pulse's) holds nothing"; `2069-2073`).
- **How it shows.** `patches/P1-a-pulse-is-taken-for-a-blow.patch`, test
  `ra2_a_pulse_s_word_is_taken_for_a_blow_s`: the zone's own simulation
  (`gm_core::sim::Zone`) with the test pack, which mirrors the shipped rows; a striker 50
  units from a body that never dies; snapshots and words 40 ms on their way; each frame is
  `App::told`'s (`Told::due`, `held_by`, `flinch_of`), a word about the own body is asked
  as it comes (`own_struck_of`, `jolt_taken`); every word is counted by the kind the zone
  gave it. Two kits that ship: the dagger's essence Shadow Slash (Bleed for 10 s,
  `assets/content/abilities.toml:1618-1636`) followed by the dagger's own chain; and the
  Venomer (`assets/content/creatures.toml:160-170`: `primary = "venom_thorn"`, Bleed for 12 s,
  three at once; `secondary = "kick"`, a shove). Eight fights each, begun an eighth of a
  second apart against the zone's seconds. Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client --locked ra2_a_pulse -- --nocapture`
  Today (log `P1-a-pulse-is-taken-for-a-blow.log`), of the pulses' words:

  | Scene | Pulses | Struck body held and flinching (a third body's client) | Striker's swing held | On the struck body's own client: pose and view model held, flinch | Camera jolted | Would be "its blow's" on the striker's own client |
  |---|---|---|---|---|---|---|
  | 64 Hz, dagger | 74 | 64 (86%) | 24 | 69 of 75 (92%) | 0 | 75 of 75 |
  | 20 Hz, dagger | 74 | 57 (77%) | 22 | 60 of 75 (80%) | 0 | 75 of 75 |
  | 64 Hz, Venomer | 275 | 72 (26%), hard | 24 | 72 (26%), hard | 72 | 160 (58%) |
  | 20 Hz, Venomer | 275 | 77 (28%), hard | 33 | 83 (30%), hard | 83 | 169 (61%) |

  (Every blow's word in the same scenes held and flinched as it should: 160 of 160, 136 of
  136, 56 of 56. The last column is the rule of online.rs:2779-2787 applied to the zone's
  own ticks with a round trip of 80 ms, not a client run.) The assertion fails: "a pulse's
  word held a pose, made a body flinch or jolted the camera: 1366".
- **What a person sees.** Stabbed once with Shadow Slash and then fought with the dagger,
  a body stops dead for two ticks and nods once a second for ten seconds, between the real
  blows, and on a third client the stabber's blade stops in the air for a blow that touched
  nothing. Bleeding from three thorns, a player's own camera jumps up on a quarter of the
  seconds while the Venomer kicks (three words on one tick: three jolts of 0.6 degrees, 1.8
  in one frame, more than a heavy blow's 1.4), his body thrown back by the heavy flinch,
  whether the kick touches him or not. The same for a Burn whose caster has gone on to a
  blow, a bolt's word that comes while its shooter swings (the musket, then the sword), and
  an area's pulse.
- **Cost.** The standard is that a player can tell "without reading a number what was done
  and whether it landed" (FEEL.md, first lines): after this the picture says "struck" where
  nothing struck, in the commonest fight a dagger has, and the camera's jolt, on by default
  for everybody, comes from a status. It is also what the PR's own contract says is not
  built.
- **Smallest cure.** The honest one is the kind on the wire: two bits in `FromZone::Hit`
  (the zone has `HitKind` where it makes the event), read into `Said::Hit`, and
  `held_by`, `flinch_of`, `own_struck_of`, `jolt_taken` return nothing unless it is
  `Melee` (FEEL.md 9's open item 3 for the owner: it is the architect's, the protocol's
  number with it). Without the wire, a rule the client can keep today: a word stamped on
  the zone's pulse tick (the stamp or the tick after it a multiple of
  `rate.hz() / DOT_PULSES_PER_S`: a pulse's word comes just before its tick's snapshot) on a
  body that carries Bleed or Burn is a pulse's and is felt by nobody (it costs a real blow
  that lands on a whole second on such a body its hold: 2 ticks in 64); and the own hand's
  second (`OWN_WORD_SECS`) cut down to the blow's own active ticks plus the round trip.
  Whichever: the patch's scene as the strike test's case, so that the sentence in FEEL.md 9
  is held by something.

### O1. The own striker's hold (and a heavy blow's nod of the camera) comes with no hit far more often than the PR measured: against a body that dodges, and on links that are not 150 ms  [MUST be decided before it is merged: the architect's own rule]

- **What.** The architect's rule (brief AP10): the own striker holds on the client's own
  test of the blow, unless "a hold without a hit comes more than once in twenty blows", in
  which case "heavy blows hold on the word instead and light ones not at all"
  (`OWN_HOLD_ON_TEST`, `crates/gm-client/src/app/online.rs:157`). FEEL.md 9 reports 2 holds
  with no word in 702 blows, "at most 1.2% in a scene", and the test holds the constant to
  that (`strike.rs:1794-1846`). The scenes it measured: one link (75 ms each way, ±10 ms, 3%
  lost), a body that stands and a body that runs about; the own body stands still and is
  never struck. Left out:
  1. **A body that dodges.** The kit's dash makes a body untouchable for 150 ms
     (`assets/content/abilities.toml:215-223`; Space in the Action style). The zone tests a
     blow where the body stood at the press's view tick and then refuses it in
     `apply_damage` (`crates/gm-core/src/sim/zone.rs:2248`, `invulnerable`, at the struck
     body's present); the client's test (`own_test`, online.rs:298-361) is the first half
     only and cannot know the second (the dodge is not drawn yet when the blow is: it began
     at most 150 ms before the strike, and the picture is a render delay and half a round
     trip behind). So every blow dodged by its grace holds the own striker, and a heavy one
     nods the camera too (`own_held`, online.rs:3241-3274): the picture says "it landed" for
     the one miss a fighter makes on purpose. SOLDIER-KIT.md 2.3 knew ("an evasion's grace
     ... gives a hold and no bite: a hold is felt, the miss is heard"); the measurement that
     was to decide it has no such body, and no miss is heard yet (the `whiff` beat is not
     built, FEEL.md 9, AP5's 6).
  2. **Another link.** The zone clamps a rewind at `min(13, half_rtt + 8)` ticks
     (zone.rs:986, 1024; the server sets `half_rtt` from the measured round trip,
     `crates/gm-server/src/zone/step.rs:261`); the client's test takes 13 flat
     (online.rs:325) and reckons the tick its frame comes on from the newest snapshot
     (online.rs:315-324). FEEL.md 9 says of a faster link "(not measured)".
- **How it shows.** `patches/O1-own-hold-dodger-and-links.patch`: the PR's own scene
  (`zone_case`: the zone's own simulation, the client as `App::predict` runs it) given the
  link as a parameter and a third way for the body to move (`Moves::Dodger`: it stands 50
  units in front and presses its dash, sideways, so long after it sees the wind-up begin,
  when the dash is ready); test `ra2_the_own_hold_where_the_pr_did_not_measure_it` (no
  assertion; 49 s). Run:
  `source gamengine-teams/env.sh && cargo test -p gm-client --locked ra2_the_own_hold -- --nocapture`
  Today (log `O1-own-hold-dodger-and-links.log`; 12 runs of 40 s a line for the dodger, 24
  for the sword on a link):

  | Scene (150 ms, 3% lost) | Blows | Held by the own test | Hit by the zone | Held, no word |
  |---|---|---|---|---|
  | 64 Hz, sword, a body that dodges 100 ms into the wind-up | 408 | 408 | 228 | **180 (44.1%)** |
  | 64 Hz, Mighty Strike, dodges 250 ms in (or 300) | 432 | 72 | 0 | **72 (16.7%): every hold it got** |
  | 20 Hz, sword, dodges 100 ms in | 403 | 328 | 330 | 0 |
  | 20 Hz, Mighty Strike, dodges 250 ms in | 420 | 63 | 28 | **35 (8.3%)** |
  | 20 Hz, Mighty Strike, dodges 300 ms in | 420 | 64 | 62 | 2 (0.5%) |

  (The dash is ready for about half of the sword's blows: where it was used the blow was
  held and not hit.) The sword against the body that runs about, by link, 64 Hz (20 Hz: at
  most 2.2% and 2.5%):

  | Round trip | Lost | Blows | Held, no word | A word, no hold |
  |---|---|---|---|---|
  | 20 ms | 0% | 616 | 2 (0.3%) | 2 (0.3%) |
  | 20 ms | 3% | 613 | 12 (2.0%) | **100 (16.3%)** |
  | 60 ms | 0% | 612 | 6 (1.0%) | 14 (2.3%) |
  | 60 ms | 3% | 612 | 17 (2.8%) | 33 (5.4%) |
  | 100 ms | 0% | 613 | **49 (8.0%)** | 2 (0.3%) |
  | 100 ms | 3% | 612 | 1 (0.2%) | 6 (1.0%) |
  | 150 ms | 0% | 614 | 0 | 17 (2.8%) |
  | 150 ms | 3% | 617 | 0 | 22 (3.6%) |
  | 250 ms | 0% | 644 | 9 (1.4%) | 21 (3.3%) |
  | 250 ms | 3% | 641 | 7 (1.1%) | 26 (4.1%) |

  Why the links differ was looked for and not found in one cause:
  `patches/O1-experiment-client-clamp-from-env.patch` lets `RA2_REWIND=N` set the client's
  clamp; with the zone's own bound for the link (9 at 20 ms, 10 at 60 ms, 12 at 100 ms) the
  holds with no word go to 6.2%, 27.1% and 12.4% without loss, and down with it: what the
  test agrees with the zone on hangs on the tick the client reckons its frame comes on
  (`comes`, one tick before it runs), not on the bound alone.
- **Cost.** By the architect's own rule the constant stands the wrong way wherever
  bodies dodge (a duel between players, first of all): 16.7%
  to 44% of blows, and for the heavy blow, whose wind-up is the one a person has time to
  dodge, every hold and every nod the scene saw was for a miss. On a good link without loss
  at 100 ms, one hold in twelve is false with nobody dodging.
- **Smallest cure (the architect's decision, with these numbers).** One of: (a) the rule
  as written: `OWN_HOLD_ON_TEST = false` (a line; heavy blows then hold on the word, 83 to
  133 ms after the strike, light ones not at all: `held_by`, online.rs:563); (b) keep the
  hold on the test and take the camera's nod off it (the nod on the word: `App::told`'s
  line online.rs:2799-2801 is there for it already), since a hold of 31 ms is felt and a
  camera says "landed"; (c) keep both and write into FEEL.md 3.6 that a blow dodged by its
  grace is felt as a blow that landed, until a miss is heard. And for the links: the tick a
  frame comes on and the zone's bound need a measure of their own before the sentence "at
  most 1.2% in a scene" stays in FEEL.md 9; the patch's table can be the strike test's.

### G1. A blow begun on the tick a knockdown ends is drawn as a getting up: its whole wind-up is hidden  [fix soon: one line, before the designer's `get_up` clip is in the set; it can ride with P1's fix]

- **What.** `Animator::advance_motion` begins the getting up on every end of DOWN, whatever
  stance follows (`crates/gm-model/src/anim.rs:936-945`: the first arm, `Some(set) if up`,
  does not look at `state`), and `risen` (anim.rs:872-886) then gives the getting up's pose in
  place of the stance's (anim.rs:986-989) until the next change of stance. MODELS.md 9.1 and
  FEEL.md 9 (the PR's own lines) say "`get_up` is played ... when a knockdown ends into the
  idle or the stride, and cut by any other stance"; SOLDIER-KIT.md 2.4: "cut by any new stance
  but idle and run", because "a body drawn rising ... would be drawn helpless while it
  swings". The zone lets a body act on the tick its knockdown ends, so a player holding the
  key, a bot and a boss go from DOWN straight to WINDUP (no idle sample between): the first
  stance after DOWN is then drawn as the rise, the wind-up never. The same for DOWN to DASH,
  to GUARD, to STAGGER, to DEAD (a body killed on the ground gets up before it falls).
  The PR's test cuts the rise only by `DOWN, 3 frames of IDLE, WINDUP` (anim.rs:1619-1625).
- **How it shows.** `patches/G-anim-getup-windup-stride.patch`, test
  `ra2_a_blow_begun_as_the_knockdown_ends_is_drawn` (the PR's own `flinch_set`, the sword's
  times at 60 frames a second, a body standing against one let go from a knockdown):
  `source gamengine-teams/env.sh && cargo test -p gm-model --locked ra2_ -- --nocapture`
  Today (log `G-anim.log`): in all 9 frames of the wind-up the arm is at clip frame 0.00
  where the standing body draws it back to its strike mark (10.00), and the hips are 27 to
  18 units under standing; the swing's first frame is drawn 13 units under standing with the
  arm a third of the way. The assertion fails: "a blow begun on the tick the knockdown ends
  is not drawn".
- **Cost.** Nothing today: the bundle has no `get_up` clip (`assets/content/anims/`). The
  day the designer's row lands (it is being baked now, as a row, with no code beside it) the
  first blow of every body that was knocked down is a blow without a wind-up in the picture:
  the one thing the game's rules forbid a picture to do (COMMON.md 4; MODELS.md 9's first
  paragraph), and exactly when it matters, against a body one has just put on the ground.
- **Smallest cure.** anim.rs:938: `Some(set) if up && matches!(state, anim::IDLE | anim::RUN) =>`.
  And the patch's case beside the PR's.

### G2. What the holds take of a struck body's own wind-up (a hold stacked on a hold)  [fix soon: a decision for the architect, with the measurement]

- **What.** A hold stops the stance's clock (`self.t += dt` with the hold's share taken,
  anim.rs:961-969), and a wind-up's clip is read at `t / windup` of its way to the strike
  mark (`clip_seconds`, anim.rs:430-434). So what a hold takes of a wind-up is not eaten where
  it falls: the drawn wind-up runs late by it and its end is cut off by the swing's tick. A
  body struck while it winds up shows less of its wind-up; struck by many, hardly any. Holds
  do not add (`Hold::tell` and `eat` take the longer, anim.rs:536-559), so a body is never
  held longer than one hold after the last blow: the stacking is in how often, not how long.
  And each blow restarts its flinch (`Animator::flinch`, anim.rs:674-676).
- **How it shows.** Same patch, `ra2_what_holds_take_of_a_struck_body_s_wind_up` (no
  assertion; the made-up blow; 60 frames a second; the strikers' blows evenly spaced, which is
  the worst case for a given count; 64 phases of the wind-up's start each). How far the drawn
  wind-up has got when its swing begins, average and worst:

  | Wind-up | 1 striker, 2 blows/s, 31 ms | 1 heavy, 1.1/s, 62.5 ms | 4 strikers, 31 ms | 4 heavy, 62.5 ms | 15 strikers, 31 ms | 15 heavy, 62.5 ms |
  |---|---|---|---|---|---|---|
  | the sword's 156 ms | 91%, 76% | 91%, 56% | 75%, 65% | 75%, 56% | 10%, 5% | 20%, 3% |
  | Mighty Strike's 359 ms | 95%, 93% | 94%, 85% | 78%, 76% | 76%, 67% | 10%, 6% | 12%, 3% |
  | the drill's 703 ms | 94%, 91% | 93%, 91% | 75%, 73% | 74%, 71% | 9%, 8% | 9%, 5% |

  (Blows at moments of their own instead of evenly spaced: 15 strikers at 2 a second freeze
  1 - e^-0.94 = 61% of the time, 4 freeze 22%.)
- **Cost.** A boss in the middle of a party of four shows three quarters of every wind-up,
  the last quarter cut; in the middle of fifteen its body all but stands still and nods (the
  flinch restarted thirty times a second), while the zone's blows come on their ticks. The
  wedge on the floor still runs true; the body, which FEEL.md 1.1 says shows the wind-up "from
  its first tick", does not. One striker on one body, the proof's case, costs 5 to 9%.
- **Smallest cure (a decision).** Either a body is not held by a blow it takes while it
  winds up (its flinch says it was struck: `held_by` leaves the struck body out when it is
  drawn in WINDUP, a few lines in `App::told` where the stance is known); or the stance's
  clock runs on under a hold and only the pose stands (then the wind-up is where the zone has
  it when the hold ends, and "a hold eats drawn motion" is true to the letter).

### J1. The camera's jolt under many blows: bounded in size, not in how often  [fix soon: the measurement the brief asked for]

- **What.** `Impulse` (`crates/gm-client/src/app/online.rs:97-150`) sums its jolts and holds
  the sum to 3 degrees (`angles`, 138-149); each jolt is whole in its frame and falls to a
  third in 0.08 to 0.12 s (`step`, 126-134), let go under 0.02 degrees: none lives longer
  than 0.53 s, so the list cannot grow without bound (at most 18 kept in the worst scene
  below). Nothing bounds how many are added: every heavy blow taken adds one as its word
  comes (`own_struck`, online.rs:2221-2224), every own heavy contact one (`own_held`,
  3265-3273), every first frame knocked down one (`own_view`, 3553-3557).
- **How it shows.** `patches/J1-jolt-under-many-blows.patch`, `ra2_the_jolt_under_many_blows`
  (no assertion; the PR's `Impulse` and constants; heavy blows taken from the right and the
  left by turns at moments of their own, an own heavy blow a second; a minute each). Log
  `J1-jolt-under-many-blows.log`:

  | Heavy strikers on the own body | The view travels | Largest step in one frame | Shakes a second | Time more than a degree off |
  |---|---|---|---|---|
  | 1, a blow a second | 5.1 deg/s | 1.74 deg | 1.8 | 6% |
  | 3 | 10.5 deg/s | 1.81 deg | 3.6 | 16% |
  | 8 | 22.3 deg/s | 2.93 deg | 6.9 | 49% |
  | 15, and a knockdown every 10 s | 28.0 deg/s (31.3 at 144 fps) | 3.04 deg (3.26) | 10.6 (14.8) | 80% |
  | 15, a blow every half second each | 20.9 deg/s (24.6) | 2.97 deg | 15.5 (28.5) | 99% |

  (60 frames a second; a step of 3 degrees in one frame is 42 px at 1080 lines without a
  scope, 84 px through the musket's, whose zoom of 2 divides the mouse's turn and not the
  jolt: `view_proj_zoomed`, `crates/gm-client/src/app/frame.rs:757-758`, against frame.rs:264.)
- **What it means.** One to three heavy strikers, which is what a fight of this game has,
  give what the kit drew: a jolt a blow, a degree or two, gone in a tenth of a second. With
  sixteen bodies and the own body in the middle the worst case is a view that is never at
  rest: more than a degree off four fifths of the time, turned ten to fifteen times a second
  by steps of up to 3.3 degrees, 28 to 31 degrees a second in all. That is a shake, not a
  jolt, and it is the default.
- **Smallest cure.** A bound on how often, beside the bound on size: no new jolt of a kind
  within, say, 0.15 s of the last of that kind (or each new one scaled by what is left of the
  3 degrees), in `Impulse::add`; the numbers above again after it.

### W1. In bad weather a hit that is shown early holds nobody and makes no flinch  [fix soon, with RA1's F4]

- **What.** The hold and the flinch are made when the word is shown, by its striker's
  drawn stance: SWING or RECOVER (`blow_of`, `crates/gm-client/src/app/online.rs:365-377`).
  RA1's F4 stands at this tip unchanged: under loss or late snapshots a word is shown before
  its striker's drawn strike (the word's wait runs out, `Told::due`,
  `crates/gm-client/src/fx.rs:726-728`). The striker is then drawn winding up, `blow_of`
  finds no blow, and the word's hold and flinch are not late: they are dropped. The spark,
  the number, the light and the sound are shown; the body struck neither stops nor nods.
- **How it shows.** `patches/W1-hold-in-bad-weather.patch`: RA1's weather harness
  (`docs/abilities/review/RA1/patches/F4-strike-in-bad-weather.patch`,
  which still applies) with `App::told`'s hold and flinch beside the word's other forms.
  `source gamengine-teams/env.sh && cargo test -p gm-client --locked ra1_the_strike_holds_in_bad_weather -- --nocapture`
  Today (log `W1-hold-in-bad-weather.log`), of 546 blows with a hit in each weather:

  | Weather | The hit shown before the drawn strike (F4) | Shown, and nobody held, no flinch |
  |---|---|---|
  | fair | 0 | 0 |
  | each snapshot 0 to 30 ms late | 35 | 35 |
  | one snapshot in five lost | 105 | 126 |
  | the swing's tick's snapshot lost | 76 | 76 |
  | three lost round the swing | 264 (20 Hz near 42 of 42, half 42 of 42) | 285 |
  | every fourth snapshot after the next | 17 | 17 |
  | the word 150 ms late | 0 | 0 (21: the striker's swing held late, on the word's frame, not on its drawn strike) |
  | the snapshots 60 ms later from just before the swing | 120 | 120 |

  In no weather was anything held or made to flinch twice, and no hold came on another
  frame than its spark: 4,368 cases.
- **Cost.** Mostly far bodies, where a hold of two ticks is not seen anyway; but in a 20 Hz
  town a hole of 150 ms takes the hold and the flinch from every blow near by. The feel is
  then missing exactly when the line is bad, with the number still there.
- **Smallest cure.** F4's: let the word look at its striker's track and be due when the
  render tick reaches the sample that ends the wind-up (then `blow_of` finds the blow). Or,
  here alone: `blow_of` takes the ability a striker drawn winding up acts, as
  `newest_blow` does for the own body, for the body struck only.

### G4. A held stride drawn without a clip is not held  [note]

- On a wholly held frame the animator's `dt` is 0, so the frame's speed is 0
  (anim.rs:973) and goes into `AnimInput.speed`; the procedural run takes its size from it
  (`stance`, anim.rs:129: `(speed / FULL_SPEED).clamp(0.25, 1.15)`): during the hold the
  stride shrinks to a quarter and comes back after it. Same patch,
  `ra2_a_held_stride_without_a_clip_stands_still`: the left thigh 23.7 degrees and the chest
  4.2 degrees off the pose the hold found, in each of the three held frames. Only where a run
  has no clip: a client without the bundle's set. Cure: keep the last frame's speed for the
  pose when `dt` is 0.

### Notes (each by its lines; none run unless said)

- **N1. A blow on the own body is felt a render delay before it is shown.** By the
  architect's F2 as FEEL.md 3.6 has it, the own body's hold, its flinch and the camera's jolt
  are made as the word comes (`App::own_struck`, `crates/gm-client/src/app/online.rs:2205-2237`);
  the word's other forms still wait for the striker's drawn strike (`Told::due`,
  `crates/gm-client/src/fx.rs:713-737`, not in this range; FEEL.md 3.5; the strike test's
  cases on the own body). The maker's own stage run shows the order: the jolt, the hold and
  the flinch at frame 127, the master's drawn strike at frame 136
  (`gamengine-teams/captures/AP10/PROOF.md`, "Taken"): nine frames,
  about 95 ms in the 20 Hz town; 67 to 100 ms at 64 Hz by RA1's F2 measurement (not measured
  again here). So a heavy blow taken is: the camera snaps and the body is thrown back; then
  the blade arrives with the spark, the number, the red edge and the `hurt`. Decided, and
  said here so that the architect sees what the decision looks like: the jolt now leads the
  sound of the same blow.
- **N2. The "same bits with holds and jolts and without" assertions cannot fail.** In
  `own_hold_case` and `zone_case` the switch `holds` turns on a call on an `Animator` and an
  `Impulse` that live in the test (`crates/gm-client/src/app/online/strike.rs:847-849,
  1162-1171`); nothing of `App` runs, and nothing in the test reads either of them back into
  the input, so `held.bits != free.bits` (strike.rs:1774) and `bits_held == bits_free`
  (strike.rs:1857) compare a run with itself. The claim is true, and what holds it is the
  code's shape: `own_test` takes `&ClientState` (online.rs:298-304); the PR writes
  `self.sim.yaw` and `self.sim.pitch` nowhere; the frames' aim is made in `App::predict`
  from them (online.rs:2388-2412: the first person the view's own angles, Classic
  `rpg.aim_from`, Action `re_aim` with the camera of the unjolted seat); the jolted angles
  leave `own_view` only into `view_proj_zoomed` (`crates/gm-client/src/app/frame.rs:757-759`).
  FEEL.md 9 and the report call it tested.
- **N3. A Classic click's place does read the jolt**, through the last frame's view
  (`last_vp`, frame.rs:759; `rpg_click`, `rpg_under`, `crates/gm-client/src/app/input.rs:339-369`):
  decided (FEEL.md 9, the jolt's 2: "what is under the pointer is where it lands"), and
  right. But FEEL.md 3.6 ends "Nothing of the simulation, of the prediction or of the frames
  sent reads a hold, a flinch or a jolt": a walk or a placed cast begun by a click during a
  jolt is sent to another place than it would be with the box off (at the bound of 3
  degrees the picture moves 42 px under a still pointer; a body at 30 m is 20 px wide). One
  sentence to amend.
- **N4. A late word about the own body is weighed by the wrong blow.** `newest_blow`
  (online.rs:393-403) reads the striker's newest record when the word comes. A word resent
  on the reliable stream comes a round trip later: the striker of a chain is then winding
  up its next blow, and the Sword's hit is held, flinched and jolted as the Downcut's (or
  the other way round); after his recovery has ended, not at all.
- **N5. What outlives its cause is bounded but not cleared.** The avatars keep a body's
  track 120 frames after it was last drawn (`crates/gm-client/src/avatars.rs:34, 1016-1018`),
  with its hold's remainder, a hold told and not yet begun, and its flinch: a body seen
  again within two seconds goes on with them, and so does another body that takes its id (ids
  begin again in every zone). `take_travel` clears `told` and `own_blow` (online.rs:2325-2327)
  and not `impulse`, `view_hold` or `was_down`. At most one hold (100 ms) and one jolt's tail
  (0.5 s). Cure: three lines beside `o.own_blow = None`.
- **N6. With `OWN_HOLD_ON_TEST` false the code is not what the rule says.** The own
  striker is then held by `held_by` (online.rs:563-565) when the word comes, which is in
  its recovery (the word comes 83 to 133 ms after the strike): the animator holds whatever
  stance the frame has (`Hold::eat`), so "a hold never reaches into a recovery" does not
  hold there; and `App::told` adds a jolt for every word (online.rs:2799-2801): a cleave of
  three bodies jolts three times (3.6 degrees, held to 3). No test runs that side of the
  constant. It matters because O1's cure (a) is that side.
- **N7. A hold told on the frame a stance changes holds the new stance**
  (`crates/gm-model/src/anim.rs:555-559`; the PR's test says so). For a body struck that is the
  first frame of its stagger, its fall or its death: the reaction begins a hold late. It
  reads as meant; FEEL.md 3.6's "a change of stance ends a hold at once" should say "a
  later change".
- **N8. LOOK.md 13.3 is a commit behind its own pull request**: "2 or 3 ticks at 64 Hz, 1 or
  2 in the 20 Hz town" (`docs/LOOK.md:1218`); since 410d636e the two heavy rows hold 4.
- **N9. The settings page under fingers stands a dot closer in every row** to fit the box
  (`crates/gm-client/src/menu/pages.rs:364-367`), and `scripts/check-screens.sh --desktop`
  was run by nobody (it would sound; the report's point 2). The box's own test passes at
  eight sizes; what the page looks like on a phone with one more row has not been seen.
- **N10. The hold at 64 Hz has been seen by nobody.** The stage's zones are 20 Hz; the
  frames at 64 Hz are the strike test's model (PROOF.md says so). At 64 Hz and 30 frames a
  second a light hold shows no whole still frame (the report's 6).
- **N11. Small facts of the report the checkout does not show**: the strike test has 10
  tests at the tip, not 11, and gm-client 395, not 391 (10 run here, 385 filtered).

## What was checked and found sound

- **The PR's own tests, run here at 9d33cc0c.** `cargo test -p gm-client --locked strike::`:
  10 passed in 5.5 s (log `strike-at-tip.log`); FEEL.md 9's table of the own hold comes out
  to the digit (702 blows, 2 held with no word, 7 and 2 words with no hold).
- **The hold's arithmetic** (`Hold`, `crates/gm-model/src/anim.rs:518-562`): begins once
  the frame it is told in is drawn; a frame that ends past it moves by what is left; two
  holds are the longer, never the sum; a change of stance ends it; nonsense (NaN) holds
  nothing; the stride, the fade and the smoothed speed stand with it. In RA1's eight
  weathers (W1's run, 4,368 cases) nothing was held or made to flinch twice and no hold came
  on another frame than its word's spark.
- **Nothing but the picture** (brief point 1), by reading, in all three styles: see N2 for
  the lines. The mover, the prediction, reconciliation and the datagrams are not touched by
  the range (`gm-net` and `gm-core`'s simulation are not in it but for the fixture's two
  numbers); `hit_stop` is read by nothing but `crates/gm-client/src/app/online.rs`
  (searched); the sound's listener and the effects take `seen`, made before the jolt.
  A click in Classic is the one thing that follows the drawn view (N3).
- **The jolt's place in the frame** (RA1's point 6): the jolts of the frames before are let
  go at the frame's start (`online_frame`, online.rs:1050-1053), new ones are added by the
  zone's events, by `told` and by `own_held`, and the angles are read last (`own_view`,
  online.rs:3535-3572): a jolt is whole in the frame it is made in. The maker's stage
  numbers are the formula's (1.200, 0.970, 0.792 ... 0.246 after 127 ms).
- **Angles only, against a wall.** The camera's place is `seen.camera`, made before the
  jolt and not changed by it (`own_body`, online.rs:3667-3671). A turn of 3 degrees moves a
  corner of the near plane (4 units out, 5.46 across, 3.07 up at 16:9) 0.39 units at most,
  0.21 sideways or downward; the third person's lens is swept 8% wider than the frame (0.44
  across, 0.25 up) and kept a unit off what stopped it (`crates/gm-client/src/camera.rs:34,
  158-181`): by arithmetic the frame does not cut a wall open. The scenery's frustum is
  made from the frame's own view (`crates/gm-client/src/scenery.rs:862-866`), so nothing is
  culled at the screen's edge by the unjolted view. Signs: a blow given nods down, a blow
  taken snaps up and away from its side, in the first person as in the other two.
- **The setting.** On to begin with; `jolt = false` is written, read back, kept in the
  native file and in the text a browser stores (`crates/gm-client/src/settings.rs:339-362`
  writes `to_text()` under `gamengine.settings`); a file of before reads as on; nonsense is
  refused; with the box off `own_view` turns nothing (online.rs:3562) and the stage's off
  runs have no jolt line. No browser build was made here.
- **What a frame pays** (brief point 5). `patches/C1-what-a-frame-pays.patch`
  (`cargo test -p gm-model --locked --release ra2_what_a_frame -- --nocapture`, the machine's
  load average 52): a body a frame 76 ns plain, 683 ns with a flinch laid over it (two samples
  of the bundle's `hit`, the play table asked once), 321 ns held: sixteen bodies all
  flinching pay about 10 microseconds a frame. The own blow's test runs once a predicted
  tick and builds the bodies' list only on a blow's active ticks until it finds one; a word
  shown costs two short searches. Nothing found that grows: the jolts die in 0.53 s at most,
  the animator grew by three small fields.
- **The two rows.** `hit_stop_ms` 40 to 60 (Downcut) and 30 to 60 (Mighty Strike), the
  fixture mirrored, the version 61. (The bundle's bytes were not built again here.)

## What was not read, and not run

- **Not run by this seat:** the real client (no stage slot is this seat's: every frame here
  is the tests' model or the maker's recorded run); any browser build, the wasm clippy
  lines, `check-screens.sh`, `check-budgets.sh`, `content check --built`, the sizes; the
  tests of gm-content, gm-core, gm-net; the whole suite. The maker's pictures
  (`captures/AP10/strips/`) were not opened: PROOF.md's text was read.
- **Read in full:** the range's diff of `crates/gm-model/src/anim.rs` (and the animator
  round it, lines 1-130 and 370-1000), `crates/gm-client/src/avatars.rs` (20-220, 420-900),
  `crates/gm-client/src/app/online.rs` (the diff whole; `online_frame`, `predict`, `seen`,
  `told`, `other_body`, `own_stance`, `own_held`, `own_view`, `own_view_model`, `own_body`,
  `on_hit`, `own_struck`, `take_travel`), `app/online/strike.rs` (1-345, 418-547, the range's
  diff whole), `settings.rs` and `menu/pages.rs` (the diffs), the content and document
  diffs, FEEL.md whole; of gm-core `resolve_swings`, `apply_damage`'s start, `queue_input`,
  `pulse_dots`, `History`, `melee_hit_point`; `camera.rs` 1-200; `facing.rs` 55-165.
- **Not read:** `fx.rs` beyond `Told` (it is not in the range); `rpg.rs`; the UI toolkit;
  `gm-tools`; the manifest's bytes; the first owner's merges under the range's base.
- **After the code:** the maker's report with the architect's answers, and PROOF.md. Two
  of the architect's confirmations are what P1 and O1 are about (his 5: "only a blow's word
  makes a body flinch"; his 6: "the constant stands": 2 of 702).

## Working log

- 00:16 started; COMMON.md, the brief RA2, the brief AP10, FEEL.md on the branch (whole),
  SOLDIER-KIT.md 0.1 to 0.5 and 2.3 to 2.5, RA1's REVIEW.md (whole) read. The maker's report
  is NOT read yet (own view first).
- 00:40 read: the six commit messages; the whole diff of `crates/gm-model/src/anim.rs`,
  `crates/gm-client/src/avatars.rs`, `crates/gm-client/src/app/online.rs` (not its tests'
  part in strike.rs yet), the small diffs (content, words, CLIENT/LOOK/MODELS/VOCABULARY).
  The owner's hook said "context critical, stop and ask" at 00:40: not stopped for
  (COMMON.md 1); this log carries the state.
- CANDIDATES to prove or drop (not findings yet; paths under the checkout):
  C1 `get_up` is begun on ANY end of DOWN (DOWN to DEAD, to WINDUP, to STAGGER, to DASH), not
     only "into the idle or the stride": `crates/gm-model/src/anim.rs:936-945` (the match's
     first arm `Some(set) if up` does not look at `state`); `risen` (anim.rs:872-886) then
     replaces the stance's target whatever the stance, DEAD and WINDUP too. MODELS.md 9.1 and
     FEEL.md 9 say "when a knockdown ends into the idle or the stride, and cut by any other
     stance". Dormant while the bundle has no `get_up` clip (check). Show by a gm-model test:
     DOWN then DEAD with a set that has GET_UP: the hips rise; DOWN then WINDUP: the wind-up's
     pose is not drawn for 0.4 s (a hidden wind-up).
  C2 a held RUN drawn procedurally is not held: on a wholly held frame `dt` is 0, so
     `speed = 0` (anim.rs:973) goes into `AnimInput.speed`, and `stance()`'s RUN takes
     `s = (speed / FULL_SPEED).clamp(0.25, 1.15)` (anim.rs:129): the stride's amplitude
     falls to a quarter during the hold and comes back after. Reach: a RUN with no stride
     clip (no set, or a hold with no RUN row). Show by a gm-model test.
  C3 a hold on a body struck in its WIND-UP stops its wind-up's clip (`self.t`, anim.rs:969;
     `clip_seconds` WINDUP = share(t / windup) * strike): the drawn wind-up never reaches its
     strike mark; under many strikers (max, not sum: `Hold::tell`/`eat`) a boss's long
     wind-up loses a share of its drawn motion. Against COMMON.md 4 / FEEL.md 1 "nothing
     here hides, shortens or lengthens a wind-up". Measure: share lost for 1, 3, 5 strikers.
  C4 LOOK.md 13 (the PR's own line): "2 or 3 ticks at 64 Hz, 1 or 2 in the 20 Hz town";
     with commit 410d636e the two heavy rows hold 4 ticks at 64 Hz.
  C5 `Avatars` keeps a track 120 frames unseen (`avatars.rs:34`): a hold's `left`/`told` and
     a flinch wait in it while the body is out of sight and go on when it is seen again; an
     entity id of the next zone can inherit them (tracks are by id). Check `Avatars` on a
     zone change.
  C6 Classic's click and a placed ability's aim go through `self.view.last_vp`
     (`app/frame.rs:758-759`, `app/input.rs:344-366`): the jolted view. Then the frames sent
     DO carry the jolt for a cursor-aimed ability (FEEL.md 3.6's last sentence says nothing
     of the frames sent reads a jolt). Read input.rs and rpg.rs; show with the ray at a jolt
     of 3 degrees.
  C7 HUD marks made in `hud_views(&seen)` before `own_view`: with which camera are they
     projected (names, bars, numbers)? `hud_frame(vp, ..)` takes the jolted vp: check that
     nothing is projected with the unjolted angles.
  C8 the jolt's bound is on the sum (3 degrees), but `Impulse.jolts` is a Vec with no cap on
     its length; sixteen bodies: count the jolts a second and the degrees a second
     (brief point 4: the worst case).
  C9 `own_held` adds JOLT_GIVEN whenever `predicted.own_contact` is set and the blow is
     heavy, though the hold itself is only for `own_anim_of(c) == SWING`... read again:
     the early return on a stance that is not SWING is before both. But the jolt is given
     on the client's own test: a jolt with no hit (2 of 702) and none on a word with no hold.
  C10 `told`: a word of the own hand's heavy blow adds JOLT_GIVEN only when
     `!OWN_HOLD_ON_TEST` (via held_by's own key)... read again when testing.
  C11 (likely the costliest) A WORD THAT IS NO BLOW'S IS TAKEN FOR A BLOW'S. The wire's `Hit`
     has no kind (`gm-net/src/control.rs:963`; the zone's `HitKind::Dot|Projectile|Area` is
     dropped). The PR tells a blow's word by its striker alone: others' by "its striker is
     drawn in SWING or RECOVER of an ability that begins with a melee arc" (`blow_of`,
     online.rs:365-377); the own hand's by "an own blow became active within the last second"
     (`OWN_WORD_SECS`, online.rs:169, 2779-2786); the own body struck by "the striker's newest
     record acts a blow" (`newest_blow`, online.rs:393-403). A Bleed's or a Burn's pulse is a
     `Hit` by its source once a second (`pulse_dots`, gm-core zone.rs:2014-2064, attacker =
     `slot.source`, amount > 0, absorbed 0). Shadow Slash (abilities.toml:1618-1636: a
     dagger's melee blow) gives Bleed for 10 s; the wielder stabs on; every pulse that is
     shown while he is drawn swinging or recovering holds the bleeding body (and his swing)
     and makes it flinch, and on the bleeding player's own client holds his own pose and
     view model, flinches him and, if the stabber is in a heavy blow, jolts his camera.
     FEEL.md 9 (flinch, decided 1) says a pulse's word makes none "(their striker is drawn in
     no blow, and a burn's flinch every second would read as a tic)". To show: with the
     zone's own simulation in the strike test's harness: count pulses that hold or flinch.
     Same for a bolt's word (musket then sword) and an area's.
  C12 the "same bits with holds and jolts and without" assertions cannot fail: in
     `own_hold_case` and `zone_case` (strike.rs) `holds` switches only a call on an `Animator`
     and an `Impulse` local to the test; nothing of `App` runs; `own_test` takes
     `&ClientState`. What holds the claim is the types and the reading (App::predict takes
     `self.sim.yaw/pitch`, the jolt is never written there). Classic's click goes through
     `last_vp`, the jolted view (C6): by the maker's own decision 2, but then FEEL.md 3.6's
     last sentence is not true of a click.
  C13 the measurement that set OWN_HOLD_ON_TEST (FEEL.md 9's table) has no body that DODGES
     (the dash's 150 ms of i-frames, abilities.toml:223; the zone refuses in `apply_damage`,
     zone.rs:2248 `invulnerable`), no body in a shut room (`apart`, zone.rs:2233), no link
     faster than 150 ms (the zone's clamp is `min(13, half_rtt + 8)`, zone.rs:1024, the
     client's is 13 flat, online.rs:325: the maker says "not measured"), and the own body
     stands still and is never reconciled. Patch the harness: a Dodger, RTT 20/60/150/250 ms,
     and count again. By the architect's rule more than 1 in 20 flips the constant.
  C14 a late word (the reliable stream's resend, a round trip later) on the own body is felt
     by the striker's NEWEST record: if he has gone on to his chain's heavy blow, the light
     blow's word is held, flinched and jolted as a heavy one (`newest_blow`).
  C15 in a scope (`view_proj_zoomed`, frame.rs:758; the mouse's turn is divided by the zoom,
     frame.rs:264) the jolt's angles are not divided: at zoom Z the picture moves Z times as
     far (3 degrees held = 42 px at 1080 lines without, 168 px at 4 times). The recoil's
     punch does the same for the own shot (older); a blow taken while scoped is new.
  C16 `own_view`'s `view_hold.eat(frame_dt, own_anim)` takes `own_anim`, the avatars' OWN
     track takes `facing.stance(own_anim, ..)` (online.rs:3695-3711): check they agree.
- 00:38 P1 (C11) shown and written: `patches/P1-a-pulse-is-taken-for-a-blow.patch`.
- 00:47 O1 (C13) measured and written: `patches/O1-own-hold-dodger-and-links.patch`, and the
  experiment with the client's clamp. G1, G2, G4 (C1, C3, C2) written at 00:33.
- 00:55 J1 (C8) measured and written. The owner's hook said "context critical" again at
  00:47 and 00:50: not stopped for. STILL TO DO: the hold in RA1's eight weathers (brief
  point 3); what a frame pays (point 5); C5, C12, C14, C15, C17, C18 and the documents'
  mismatches as notes; then the maker's report and PROOF.md; then the judgement, the index,
  what was sound, what was not read.
  C17 in the first person the OWN track is not pushed (own_view_model pushes no Body):
     `avatars.hold(OWN, ..)` there finds no track or a stale one (kept 120 frames).
- 00:50 (by `date`) W1 (the hold in RA1's eight weathers) run and written; C1 (what a frame
  pays) measured in release at load 52.
- 00:52 the maker's report with the architect's answers and PROOF.md read, after the code.
- 00:56 notes N1 to N11, what was sound, what was not read, the judgement and the index
  written; every cited line read again in the checkout (six corrected). The checkout is
  clean at 9d33cc0c and its `target/` removed; the seven patches apply alone.
  (The times of this log before 00:50 were written by hand and run up to six minutes ahead
  of the machine's clock: the review ran from 00:16 to 00:57 by `date`.)
