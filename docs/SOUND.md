# Sound (v1)

Phase 13 (PLAN.md 11.8). Until now the game was silent. This is the contract for what is
heard, how a sound is made, where it is mixed, what it costs, and how it is proved on a
machine that has no sound device.

Code follows this document; a change to either goes in one commit.

## 1. Principles

1. **Measured in kilobytes.** The browser build has 71,334 bytes of its megabyte left
   (WEB.md 15). `kira`, which PLAN.md 11.2 named for audio, was measured on 2026-10-03 with
   no sound made yet (`default-features = false, features = ["cpal"]`; `cpal` with
   `wasm-bindgen` for the browser): **+62,142 bytes of wasm** (+21,547 packed), +8,999 of
   JavaScript, and +155,880 bytes of the native client. It would leave 9,192 bytes for the
   sounds themselves and for everything after this phase. It is not used. What is used
   instead is the browser's own mixer (Web Audio: nodes the page creates, the browser
   mixes) and, natively, a mixer of a few hundred lines over `cpal` (the one crate added;
   the device is the only thing a crate is needed for).
2. **No asset bytes, but for the abilities' recorded sounds** (since 2027-01-02: 2.3). Every
   other sound is **synthesized at start** from a patch written in code (an oscillator or a
   noise, an envelope, a filter, a sweep: 2): nothing is downloaded, nothing is licensed, the
   two builds make the same samples, and a test can hash them. Until that day it was every
   sound. The director, on the sounds generated for the skills: "doesn't need to sound like
   90s, it just needs to be as fast as it was there, we dont want to introduce lag or
   something". So the rule for a recorded sound is speed, and 4's principle is its gate: it
   is decoded before it may be played, off the frame's thread and off the device's, and a
   patch stands in until then.
3. **Nothing on the wire.** Everything a sound needs the client already knows: every body's
   animation state and whether it stands on the ground (PROTOCOL.md 5), the health the
   wire carries for some bodies, projectiles and areas appearing and vanishing, its own
   health and its own predicted actions. A sound is a thing the client *infers* from what
   it would draw anyway; the zone sends nothing for it and never will (a sound is not a
   rule: PLAN.md 6).
4. **Never in the way of a frame or a tick.** The native device's thread renders from
   fixed arrays and allocates nothing; the frame thread hands it short commands and never
   waits for it. In the browser the frame thread only creates source nodes. A sound that
   cannot be started (no device, the browser's audio not yet allowed, every voice busy) is
   dropped or steals a quieter one: the game plays the same without it.
5. **Old-school, for what is synthesized.** (The recorded sounds are at 48,000 Hz: 22,050
   "does sound worse", he said of the two beside each other, 2027-01-02.) 22,050 Hz (a half or a quarter of it for the air's patches that have
   nothing above, since 2026-12-25: 2.2), a few dozen patches (twenty in v1, thirty-seven
   since 2026-12-24, forty-seven since 2026-12-25: 2), thirty-two voices: what a 1998 engine
   did, done on purpose. Nothing
   here is a music system. Which patch an ability's beat plays, at what pitch and gain, is
   content since 2026-12-24 (2.1); the patches stay code.

## 2. How a sound is made

`gm-model/src/sound.rs` (in the client's `sound/synth.rs` until 2026-12-24, when it moved
unchanged so that `gm-tools content check` knows the patches' names: FEEL.md 4; the client
re-exports it, and its tests there pin the patches). A **patch** is a short program of a few
**parts**, each rendered and summed into a mono buffer of `f32` samples at **22,050 Hz**
(or, since 2026-12-25, at the patch's own rate, a half or a quarter of it: 2.2), once at
start:

- a source: `Sine`, `Triangle`, `Saw` (band-limited: a wavetable whose harmonics stop under
  6 kHz), `Noise` (a 32-bit xorshift seeded by the patch's name and the part's index: the
  same every time);
- a pitch: a frequency, with an optional **sweep** to another frequency over the part's
  length (exponential: a multiply a sample), and an optional vibrato (rate, depth);
- an envelope: attack, hold, decay to −60 dB, in milliseconds, from the part's **start**
  (since 2026-12-24, FEEL.md 9's AP7a: when the part begins after the patch does, in
  milliseconds, 0 when a part does not say; a fire's crackle is short bursts laid over its
  roar). Everything of a part runs on its own clock from its start, its sweeps, vibrato and
  filter too, so a part with a start is the same part moved, sample for sample (a test holds
  it). A one-shot is as long as its latest part's start and envelope, each a whole number
  of samples; a loop's parts begin with it. Rejected: a patch format of its own for bursts
  (a start on a part says it in one field);
- a filter: a two-pole state-variable low-, band- or high-pass with a resonance and a
  cutoff that may sweep too;
- a gain per part; the sum is normalised to a peak of **0.8 times the patch's level**
  (the mix between patches: a step is quieter than a death).

**The two builds make the same bytes.** The arithmetic is IEEE basics only: `sin`, `exp`,
`ln` and `pow` are the model crate's own series (`gm_model::det`), not the platform's libm, whose
last bits differ between the desktop and the browser. A test pins every patch by a hash of
its samples (whoever changes a sound changes the hash on purpose) and the browser's
report carries the hash of all of them.

The patches of v1 (3 says when each is heard). None is longer than 600 ms except the
loops. Until 2026-12-25 the three loops were rendered 4 s long and made seamless by
folding their last tenth over their first with an equal-power crossfade (3.6 s remained),
then shaped by two slow waves over the whole loop (a gust, a swell) with whole numbers of
periods so that they joined: their level swung 10 to 16 dB on a wave that came round every
1.2 s. Since then the three are the air's, made anew under the same names, rates and lengths
of their own and no movement baked in (2.2):

| Patch | Level | Made of | Length |
|---|---|---|---|
| `step_a`, `step_b` | 0.4 | noise, low-passed 1,100 → 700 Hz (`b` 900 → 600), decay 50 ms | 60 ms |
| `land` | 0.6 | a sine 140 → 40 Hz, decay 110 ms; noise low-passed 1,800 → 500 Hz over it | 120 ms |
| `dash` | 0.5 | noise through a band sweeping 500 → 2,500 Hz | 250 ms |
| `swing` | 0.5 | noise through a band sweeping 800 → 3,000 Hz, short | 160 ms |
| `hit` | 0.8 | a thump (sine 110 → 70 Hz) and a noise burst low-passed 2,500 → 800 Hz | 111 ms |
| `stagger` | 1.0 | a deeper thump (90 → 50 Hz, decay 160 ms) and a longer burst | 181 ms |
| `parry` | 0.7 | four inharmonic sine partials (1,320, 1,980, 3,564, 5,412 Hz) each with its own fast decay, and a click of high-passed noise | 183 ms |
| `cast` | 0.5 | a sine rising 330 → 1,320 Hz with a 9 Hz vibrato | 300 ms |
| `launch` | 0.4 | a sine sweeping 600 → 2,400 Hz, decay 80 ms | 100 ms |
| `impact` | 0.8 | noise low-passed 3,500 → 1,200 Hz and a sine sweeping 1,000 → 100 Hz | 129 ms |
| `burst` | 1.0 | a 60 Hz sine with a slow decay and noise low-passed 300 → 150 Hz | 395 ms |
| `hurt` | 0.7 | a saw at 110 Hz with a 14 Hz vibrato, low-passed | 150 ms |
| `death` | 1.0 | a saw sweeping 220 → 55 Hz over 600 ms with noise under it | 600 ms |
| `click` | 0.2 | a tick of high-passed noise, decay 12 ms | 15 ms |
| `blip` | 0.25 | a triangle at 880 Hz, decay 40 ms | 50 ms |
| `chime` | 0.4 | two sines, 660 then 990 Hz | 260 ms |
| `wind` (loop) | 0.5 | noise low-passed at 500 Hz (since 2026-12-25: 2.2) | 3.07 s |
| `murmur` (loop) | 0.4 | a crowd (since 2026-12-25: 2.2) | 3.23 s |
| `drone` (loop) | 0.5 | three saws at 55, 55.5 and 110 Hz, low-passed at 200 Hz (since 2026-12-25: 2.2) | 2.0 s |

The first two kits' seventeen (2026-12-24, FEEL.md 9's AP7a) are families a sound set names
by kind (fire, a blunt blow, a blade, a point, a shield, a gun, armour broken, a boon and a
bane lifting), written part for part, field for field, from their designers' tables (the
team's `SORCERESS-KIT.md` 3 and `SOLDIER-KIT.md` 3). The Sorceress's sets name hers (since
AP6a), the Soldier's his (since AP6b, with the blow's cues). A kit's sets come
with the cues that play them.

| Patch | Level | Made of | Length |
|---|---|---|---|
| `fire_charge` | 0.6 | a cast gathering: noise band-passed 420 → 1,500 Hz and low-passed 260 → 520 Hz, swelling over 300 ms, a sine 70 → 110 Hz under them, and five crackles of high-passed noise, 9 ms each, at 35, 95, 150, 225 and 290 ms | 340 ms |
| `fire_release` | 0.8 | a bolt let go, a cone bursting: a sine 150 → 60 Hz, noise band-passed 1,800 → 450 Hz and low-passed 1,200 → 300 Hz, a click, crackles at 60 and 120 ms | 218 ms |
| `fire_impact` | 0.9 | fire landing: a sine 160 → 45 Hz, noise low-passed 2,400 → 450 Hz and band-passed 900 → 300 Hz, a hiss rising 2,000 → 2,800 Hz, crackles at 25, 70, 130 and 200 ms | 287 ms |
| `fire_out` | 0.5 | fire put out: noise high-passed 1,800 → 700 Hz and band-passed 1,000 → 350 Hz | 197 ms |
| `blunt_swing` | 0.45 | a stick through the air: noise band-passed 380 → 1,300 Hz, a sine 92 → 62 Hz | 135 ms |
| `blunt_hit` | 0.85 | a blunt blow landing: a sine 165 → 70 Hz, noise low-passed 1,400 → 450 Hz, a short band of noise at 1,100 Hz, a triangle 480 → 320 Hz (wood's knock) | 107 ms |
| `boon_land` | 0.45 | a boon lands (pitched up, a bane lifts): a triangle 520 → 1,040 Hz with a 7 Hz vibrato, a sine 1,040 → 2,080 Hz, a breath of high noise | 315 ms |
| `boon_end` | 0.35 | a boon ends: a triangle 1,040 → 620 Hz, a sine 2,080 → 1,240 Hz | 233 ms |
| `silence_land` | 0.7 | a bell with a hand over it: sines at 233, 597 and 1,071 Hz low-passed 2,400 → 260 Hz, a sine 150 → 75 Hz, noise low-passed 700 → 200 Hz | 264 ms |
| `slash_swing` | 0.5 | a blade through the air: noise band-passed 700 → 4,000 Hz (at the filter's top, 3,675 Hz, for its last 6 ms), a sine 2,200 → 1,400 Hz, a hiss as it starts | 130 ms |
| `slash_hit` | 0.85 | a blade into a body: a bite of high noise, sines at 2,200 and 3,400 Hz, a sine 140 → 90 Hz, noise low-passed 1,800 → 500 Hz | 122.5 ms |
| `pierce_hit` | 0.8 | a point into a body: a click, a sine 420 → 260 Hz, noise band-passed 900 → 400 Hz, a sine 120 → 80 Hz | 48.5 ms |
| `shield_wood` | 0.8 | a shield's planks struck: a triangle 180 → 150 Hz, a sine 410 → 380 Hz, noise band-passed 900 → 500 Hz and low-passed 400 → 300 Hz | 114.5 ms |
| `shield_iron` | 0.6 | a shield's boss and rim: sines at 920, 1,475 and 2,290 Hz low-passed 3,000 → 1,200 Hz, a click | 142.5 ms |
| `gunshot` | 1.0 | the musket: a crack of high-passed noise, noise low-passed 1,200 → 200 Hz, a sine 75 → 38 Hz, noise band-passed 600 → 250 Hz | 396 ms |
| `ram` | 0.5 | a stroke of the ramrod: noise band-passed 2,500 → 1,800 Hz, and from 125 ms a tap of high noise and a sine 1,300 → 1,100 Hz | 167.5 ms |
| `crack` | 0.55 | armour broken: a snap of high noise, sines at 3,150, 4,470 and 5,800 Hz, a sine 2,400 → 900 Hz | 61.3 ms |

Rendered, the twenty of v1 took **1,228,060 bytes** of memory as floats (the three loops
952,560 of it), the thirty-seven **1,517,252** (the seventeen 289,192), and since 2026-12-25
the forty-seven take **1,516,588** (the air's thirteen 951,896 of it, in place of the old
three loops' 952,560); a budget of 2 MiB is set (8). A test renders every patch and checks
its length, that its peak is 0.8 of its level, that it is finite and not silent, that a
loop's join is no larger a step than any inside it, and the pinned hashes.

**Held in 16 bits natively** (since 2026-12-24, FEEL.md 9's AP7a, decided by the architect:
it is what lets eight bodies' sounds and the land's air fit the 2 MiB). Rendering stays in
floats and the pins hash the float render, the same in every build. What the native mixer
holds is each sample rounded to the nearest of 65,535 steps (−32,767 to 32,767 for −1 to
1), clipped at the ends, and converted back as it is mixed (`mixer::hold`, `sample_of`):
**758,626 bytes** for the thirty-seven, half the floats, and **758,294** for the forty-seven
(since 2026-12-25). A browser keeps its floats, which
are its own audio memory (5). The 16 bits change a sample by at most half a step; under
each patch's own level the change is (the RMS of the change against the patch's RMS and its
peak; a test holds every patch 70 dB or more under its RMS, and every sample within half a
step):

| Patch | Bytes held (16 bits) | RMS (dBFS) | 16 bits under its RMS | under its peak |
|---|---|---|---|---|
| `step_a` | 2,646 | −25.6 | 75.5 dB | 91.2 dB |
| `step_b` | 2,646 | −26.0 | 74.9 dB | 91.0 dB |
| `land` | 5,292 | −18.8 | 82.3 dB | 94.7 dB |
| `dash` | 11,026 | −23.8 | 77.3 dB | 93.2 dB |
| `swing` | 7,056 | −23.9 | 77.2 dB | 93.1 dB |
| `hit` | 4,896 | −17.6 | 83.7 dB | 97.3 dB |
| `stagger` | 7,982 | −16.7 | 84.4 dB | 99.2 dB |
| `parry` | 8,048 | −26.6 | 74.4 dB | 96.0 dB |
| `cast` | 13,230 | −14.9 | 86.3 dB | 93.2 dB |
| `launch` | 4,410 | −19.0 | 82.0 dB | 91.1 dB |
| `impact` | 5,688 | −20.4 | 80.8 dB | 97.3 dB |
| `burst` | 17,420 | −12.1 | 89.1 dB | 99.2 dB |
| `hurt` | 6,616 | −18.7 | 82.5 dB | 96.1 dB |
| `death` | 26,460 | −16.2 | 85.0 dB | 99.2 dB |
| `click` | 662 | −28.3 | 72.9 dB | 85.3 dB |
| `blip` | 2,206 | −25.1 | 75.8 dB | 86.9 dB |
| `chime` | 11,466 | −18.3 | 82.9 dB | 91.3 dB |
| `wind` (2.2) | 33,846 | −18.9 | 82.2 dB | 93.1 dB |
| `murmur` (2.2) | 71,222 | −23.8 | 77.4 dB | 91.2 dB |
| `drone` (2.2) | 22,050 | −16.4 | 84.7 dB | 93.1 dB |
| `fire_charge` | 14,994 | −21.3 | 79.8 dB | 94.7 dB |
| `fire_release` | 9,614 | −22.3 | 78.9 dB | 97.3 dB |
| `fire_impact` | 12,656 | −23.0 | 78.1 dB | 98.3 dB |
| `fire_out` | 8,688 | −22.9 | 78.1 dB | 93.1 dB |
| `blunt_swing` | 5,954 | −23.4 | 77.6 dB | 92.2 dB |
| `blunt_hit` | 4,718 | −20.2 | 80.8 dB | 97.7 dB |
| `boon_land` | 13,892 | −22.3 | 78.8 dB | 92.2 dB |
| `boon_end` | 10,276 | −25.0 | 76.1 dB | 90.0 dB |
| `silence_land` | 11,642 | −21.6 | 79.5 dB | 96.1 dB |
| `slash_swing` | 5,734 | −25.2 | 75.8 dB | 93.0 dB |
| `slash_hit` | 5,402 | −24.8 | 76.5 dB | 97.9 dB |
| `pierce_hit` | 2,138 | −21.0 | 80.1 dB | 97.2 dB |
| `shield_wood` | 5,050 | −23.2 | 77.8 dB | 97.2 dB |
| `shield_iron` | 6,284 | −26.6 | 74.6 dB | 94.9 dB |
| `gunshot` | 17,464 | −23.9 | 77.2 dB | 99.2 dB |
| `ram` | 7,386 | −28.8 | 72.4 dB | 93.2 dB |
| `crack` | 2,704 | −28.7 | 72.8 dB | 94.3 dB |
| `leaves` (2.2) | 119,512 | −26.8 | 74.4 dB | 88.7 dB |
| `water` (2.2) | 127,800 | −26.5 | 74.7 dB | 91.2 dB |
| `howl` (2.2) | 28,554 | −22.0 | 79.2 dB | 91.3 dB |
| `bell` (2.2) | 28,642 | −23.7 | 77.4 dB | 97.3 dB |
| `anvil` (2.2) | 16,472 | −25.5 | 75.7 dB | 99.2 dB |
| `slosh` (2.2) | 6,174 | −23.2 | 77.8 dB | 93.1 dB |
| `creak` (2.2) | 8,380 | −27.3 | 73.7 dB | 89.9 dB |
| `chirp` (2.2) | 3,440 | −20.1 | 81.1 dB | 88.8 dB |
| `pipe` (2.2) | 8,820 | −20.7 | 80.3 dB | 88.6 dB |
| `ember` (2.2) | 1,036 | −19.6 | 81.5 dB | 99.2 dB |

The change is a noise of a step's size: its RMS is −101 dBFS whatever the patch, so a
quieter patch has it nearer (`ram`, `crack` and `click`, the quietest, 72.4 to 72.9 dB
under). The designers measured it at 93 to 99 dB under the peak for the Soldier's eight
(here 93.0 to 99.2) and the land's air at 74 to 85 dB under its own patches. Rejected
(the architect's): rendering and pinning at 16 bits (the pins would differ between the
builds that hold floats and those that do not); raising the 2 MiB line (the land's air and
six more kits are still to come).

### 2.1 Sound sets: which patch a beat plays (2026-12-24, FEEL.md 4)

Which patch an ability's beat plays, at what pitch and gain, is content:
`assets/content/sounds.toml` (CONTENT.md 3), a **sound set** to a key and a **line** to each
**beat** the set is heard by. An ability's row names its set with `sound`. A row without one
is heard by the sets of its verbs, `verb/melee_arc`, `verb/projectile`, `verb/area_effect`,
`verb/apply_status`, `verb/move_self`, `verb/guard`: each beat by the set of the verb that
makes it (a blow's strike by the melee arc's, a bolt's release and impact by the
projectile's, an area's by the area's, a dash by the move's, a parry by the guard's; another
body's cast and the zone's word of a hit by the row's first verb's; the own body's cast, heard
as it is let go, by its bolt's or its area's). Those six sets are what every
ability sounded like before the table: today's cues are their data, not a case in the code.
A set's lines are its whole sound: a beat it has no line for is silent, and a status's beats
are its own set's, `status/<name>`. Patches stay code (2): new ones are few and shared, a
family by kind, and a set makes an ability's own sound out of them (FEEL.md 9, the owner's
first question: 5.1 MB for a patch an ability against the 2 MiB line).

The beats (`gm_model::sound::Beat`; FEEL.md 2's, and what the first kit adds), and whether
the client hears them yet (3 says from what):

| Beat | What | Heard |
|---|---|---|
| `windup`, `strike`, `recovery` | a blow's wind-up begins; it strikes (the swing's first tick); its recovery | the wind-up (since 2026-12-25) and the strike |
| `cast`, `release` | a spell's cast begins; it is let go (a bolt leaves, an area lands, a move goes) | both |
| `travel` | a bolt in flight: started as it is let go, from where it left (a voice does not follow its source), stopped by its line's `stop` | yes |
| `impact`, `impact_body` | a bolt or an area met the world (or ended where what it met is not known); a bolt met a body, heard where it ended | both |
| `hit`, `caught` | the zone's word that a blow took health, on the drawn blow; each body an area caught, from its word (a row that names a set, whose first step is an area or a bolt that bursts into one): a word told on the area's own tick (the zone tells an area's blows on the tick it is made; a far band's interval of slack either way), on a body within its reach, once; of a bolt that bursts, its own hit (the word nearest where it burst) is its impact; a Burn's pulse is never a catch (since 2026-12-25, review RA3: the window was 0.4 s) | both |
| `mark`, `pulse`, `ends` | a status lands; a lasting status's pulse (a Burn's); it ends: by the status's bit, whatever laid it (another body's mask in its samples, the own body's prediction), its own set's (`status/<name>`) | the mark and the end |
| `cut`, `refused` | a cast cut off before its release; a press refused (the own body only: an elemental cast its prediction refused while Silenced, `status/silence`'s) | both |
| `open`, `parried`, `whiff` | a guard's window opens (another body's `PARRY` stance's first sample, the own prediction's `ParryOpened`); it turned a blow; it closed on nothing (still `PARRY` 0.25 s on: another's by its samples, the own by the zone's word) | all three |
| `blocked`, `broken` | a guard took a blow or part of it (the zone's word of the hit with `absorbed`), its lines chosen by the blow's kind; a guard broken (the guarding body staggered out of it) | both (since 2026-12-25, 3) |
| `miss` | a blow that struck nothing when its window closed | yes (since 2026-12-25, 3) |
| `reload` | a firearm's reload begins (the `RELOAD` stance's first tick): its timed lines | yes (since 2026-12-25, 3) |

A beat no cue makes yet is read, checked and kept in the manifest, and plays nothing:
`recovery` and `pulse` (a Burn's, told by its tick: P12). Another body's `PARRY` is heard by the pack's one parry (no `acting`
comes with the stance, and only a parry's guard is drawn so), else by the guard's set.

A line (`<beat> = { patch = "...", ... }`):

| Field | Means | Default | Takes effect |
|---|---|---|---|
| `patch` | one of the patches of 2, never a loop | (required) | now |
| `pitch` | the playback step, 0.25 to 4; or `"charge"`, the patch's length over the cast's (a charge that ends on the release whatever the cast's time: the ability's script length at the zone's rate); every step is played within the mixer's 0.25 to 4, in both builds | 1 | now |
| `vary` | plus or minus this share of the pitch by whose it is and how many have started (3.1's spread; today's blows and hits vary by 0.08) | 0 | now |
| `gain` | over 0 to 1, times the distance's (3.1) | 1 | now |
| `at` | where it is heard from: `body`, a point of the pose (`head`, `tip`, `palm_l`, `palm_r`, `spawn`, `feet`, `chest`, `over`), `aim`, `impact`, `hit`, `contact`, `listener` | its beat's place | read and kept; each beat is heard where its rule puts it (3) until the effects hand the pose's points to the sound (P8); a voice that follows its source is later still |
| `stop` | the beats that stop it, with a short fade (8 ms, 4 and 5), each of the same body's same ability (the scene remembers which voice a body's beat started) | none: it runs out | now (since 2026-12-24, AP6a) |
| `most` | at most this many of it start in one frame, the nearest | the frame's 8 | now |
| `layer` | a second patch started with it from its place: `{ patch, pitch, gain }` | none | now |
| `after_ms` | it starts this long after its beat, 0 to 10,000 ms, by the frames' clock (on the first frame that far on): a sound of the beat that comes later than it (Mighty Strike's front meeting the floor 0.10 s after its strike; a fall's thud 0.26 s after the knockdown) | 0 | since 2026-12-25, AP6b |
| `reach` | `{ half, far }`: the units at which it is at half its gain and the farthest it is heard, `half` over 0 and no more than `far`, `far` to 8,192 (the musket's shot `{ half = 768, far = 4096 }`, a reload's `{ half = 128, far = 400 }`) | every sound's, 256 and 2,048 (3.1) | since 2026-12-25 |
| `kind` | the kind of blow it is for: `slash`, `pierce`, `blunt` (a blow's damage), `bolt` (a bolt of no element: a bullet, an arrow), `element` (a blow or a bolt of an element), `heavy` (the row's `heavy` flag, or a wind-up of 250 ms or more at the zone's rate, whatever its kind); a beat's lines of the blow's kinds play, and those without one | every blow | since 2026-12-25 |
| `vary_by` | what `vary` spreads by: `count` (whose it is and how many cues have started, 3.1) or `body` (whose it is alone: a body's line always at the same step, so that a chain's stages keep their intervals) | `count` | since 2026-12-25 |
| `sample` | the recorded sound it plays in place of its patch and its layer: `{ name, pitch, gain }`, a key of `samples.toml` and a pitch and a gain of its own (1 each when not said); the line's other fields are both's (2.3) | none | since 2027-01-02 |

**A beat may be a list of lines** (since 2026-12-25, AP6b: `reload = [ { ... }, { ... } ]`): every
line of the list that is for the blow's kind plays, each after its own delay, each with its own
layer, as if each were the beat's one line (a reload's seven sounds; a guard's blocked lines,
one a kind, with the heavy one under a heavy blow's). The manifest carries each as an entry of
its own (format 11, CONTENT.md 5.2).

`gm-tools content check` refuses a set a row names that the table lacks, a beat, a field, a
patch or a place it does not know, a number out of the ranges above, a `verb/` or `status/`
set of no verb or status, and a table without the six verbs' sets, each in a sentence that
names its row (CONTENT.md 5.1), and (since 2026-12-25) a delay, a reach, a kind or a spread it
does not know, an empty list of lines, a list's line that is no table. The manifest carries the
sets by name (format 10, CONTENT.md 5.2; format 11 since 2026-12-25): 513 bytes for the six
verbs' sets. A client resolves the zone's pack to them once the pack comes, and a client
without a manifest hears no ability's beat (CONTENT.md 1.4: it plays what it knows). Since
2027-01-02 (format 14) the lines are numbers in it and not names: with 42 sets more the
manifest, which is fetched before the first screen, is 2,075 bytes smaller (11).

### 2.2 The air's patches (2026-12-25, the composer's AIR.md 7 and 8)

The air of a place (3.3) is made of thirteen patches: six loops and seven one-shots,
designed by the composer (package C3, `AIR.md`, kept outside the repository; its two data
files `patches.toml` and `air.toml` are copied into `gm-model/src/sound/air.rs` row for row).
Three take the places and names of the three loops of v1 (`wind`, `murmur`, `drone`: their
`Cue` stays, their samples change), ten are added after the kits' seventeen. For them the
synthesiser learnt five things, each a field, and with none used a patch renders as before
(the thirty-four other pins did not move):

- **A rate of its own**, `div`: a patch is rendered at 22,050 / `div` Hz (1, 2 or 4).
  Wherever a part reads the rate it reads its patch's: the phase's step, the vibrato's time,
  the envelope's lengths, the filter's coefficient and its clamp (a sixth of the rate), and a
  saw's harmonics stop under 6 kHz or 0.45 of the rate, whichever is lower. The mixer steps a
  patch's samples as many times slower (4); a browser makes the buffer at the patch's rate,
  one of 5,512.5 Hz at 11,025 played at half speed (a browser makes no buffer under 8,000
  Hz: 5). The wind, the drone, the howl and the bell have nothing an ear needs above 2.7 kHz
  (the composer measured 18 to 81 dB under each whole above the quarter rate's half).
- **A loop's own length**, `loop_len` samples at its rate. It is rendered a ninth longer and
  that ninth is folded over its beginning, as v1's were (88,200 rendered, 8,820 folded).
- **A straight fold** (`Fold::Line`): the two weights add up to one, for a loop whose parts
  all hold whole numbers of periods in it (the drone: 2 s hold 110, 111 and 220 periods), which
  the equal-power fold made 3 to 4 dB louder over its first 0.36 s.
- **No movement baked into a loop**: the mixer moves the air (3.3, 4). v1's two slow waves
  are gone with v1's loops.
- **A grain**: in a loop, a part with a start (the Sorceress kit's field, 2) begins there,
  has its envelope and is over after it, cut at the render's end; a part without one sounds
  through the whole loop with no envelope, as before. A grain that should begin on the loop's
  first sample says a start under a twentieth of a millisecond. (`leaves`, `water` and
  `murmur` are their grains: without them a hiss, today's band of noise and no water at all.)

One-shots of the air may be 3 s long (the bell's stroke rings 2.6 s; the rest are under 0.6).

**Rendered at start, with the others** (measured 2026-12-25: 11.9 to 12.3 ms for all
forty-seven in a release build, 11): the composer reckoned 72 ms for the air's and proposed
rendering them a patch a frame after the first frame (AIR.md 12.5, decided so by the
architect); measured, the whole set costs what the thirty-seven did under load, so they are
rendered at start as every patch is, and the deferral is put back to the architect (no
machinery is built for it).

| Patch | Made of | Rate | Length | Parts | Held (16 bits) | As floats |
|---|---|---|---|---|---|---|
| `wind` (loop) | v1's wind, kept still: noise low-passed at 500 Hz | 5,512.5 | 3.070 s | 1 | 33,846 | 67,692 |
| `leaves` (loop) | two steady hisses and 60 grains: 26 long ones through bands of 1,700 to 2,900 Hz that slide (boughs), 34 short ones high-passed at 2,600 to 3,675 Hz (leaves touching) | 22,050 | 2.710 s | 62 | 119,512 | 239,024 |
| `water` (loop) | a band of hiss at 2,100 Hz, noise low-passed at 420, 64 bubbles (sines of 420 to 2,400 Hz rising as they die in 25 to 75 ms) and 16 splashes | 22,050 | 2.898 s | 82 | 127,800 | 255,600 |
| `murmur` (loop) | two low bands of noise and 60 grains through a sharp band sliding where a mouth's first two resonances lie: speech's pace, no pitch, no word | 11,025 | 3.230 s | 62 | 71,222 | 142,444 |
| `drone` (loop) | v1's three saws at 55, 55.5 and 110 Hz under a low-pass at 200 Hz; two seconds that join by themselves (`Fold::Line`) | 5,512.5 | 2.000 s | 3 | 22,050 | 44,100 |
| `howl` (loop) | noise through two sharp bands a fifth apart (392, 587 Hz): wind in a gap | 5,512.5 | 2.590 s | 3 | 28,554 | 57,108 |
| `bell` | eleven sines on D (146.83 Hz and up, the lowest two each a pair that beats) and a strike of noise | 5,512.5 | 2.598 s | 12 | 28,642 | 57,284 |
| `anvil` | a ringing sine at 2,480 Hz, two above it that die fast, a thud 230 → 150 Hz, a click | 22,050 | 0.374 s | 6 | 16,472 | 32,944 |
| `slosh` | a mill wheel's paddle: noise low-passed 950 → 480 Hz and a band falling 1,500 → 750 | 11,025 | 0.280 s | 2 | 6,174 | 12,348 |
| `creak` | its axle: saws at 86 and 172 Hz rising and shaking, each through a sharp band | 11,025 | 0.380 s | 2 | 8,380 | 16,760 |
| `chirp` | a small bird's note: a sine rising 3,100 → 4,300 Hz with a fast shake | 22,050 | 0.078 s | 1 | 3,440 | 6,880 |
| `pipe` | a whistle of open ground: a sine falling 2,350 → 1,750 Hz and a trace of its octave | 22,050 | 0.200 s | 2 | 8,820 | 17,640 |
| `ember` | a fire's pop: a tick of high-passed noise and a knock through a band at 900 Hz | 22,050 | 0.023 s | 2 | 1,036 | 2,072 |
| **all thirteen** | | | | 240 | **475,948** | **951,896** |

**The same samples as the composer's**: every one of the thirteen renders to the hash of
its floats and, held, to the hash of its 16 bits that the composer's tables give (his model
of this code, `AIR.md` 8, rendered them; a test pins both, `synth`'s). So the order of the
rows of `patches.toml` was kept, and is part of the sound: a part's noise is seeded by its
patch's name and its place among the parts. Every loop's join is smaller than the largest
step inside it (the test of 2 holds it for all six).

Rejected (the composer's, AIR.md 13, confirmed by the architect): a set of loops a zone (nine
times the memory); the gust in the loop (v1's pumping); the anvil as the parry's patch pitched
down (the parry's clang is the parry's alone); a rate of 8,000 Hz or a third rate. Decided
by the architect: two bytes a sample for every patch natively (2, since 2026-12-24); the
longer loops of `patches-long.toml` stay in reserve until an ear asks for them.

### 2.3 The recorded sounds (2027-01-02)

Recordings for the abilities' beats, at 48,000 Hz, several **takes** of a sound so that it does
not repeat. The first hundred takes, of 37 sounds, were generated for this game (MOSS-SoundEffect
v2.0, Apache-2.0: LICENSES.md) and picked by their measured score; the director's own choices
replace them.

- **The table** is `assets/content/samples.toml`: a sound to a key, and the takes it turns
  between by the recordings' names (`fire_hit-t2`), or the other sounds whose takes it turns
  between (`of`: a sword's blow is a cut or a clang). A line of `sounds.toml` names one
  (`sample`, 2.1).
- **The bank** is `assets/samples/samples.gsb` (`GSB1`, `gm-model/src/sound/bank.rs`), built by
  `gm-tools samples bank` from the table and the recordings, and committed, for the recordings
  are not in the repository; `bank.toml` beside it pins its hash and each recording's, and a
  test holds the two to the table (`gm-tools samples check`). Each take is an Ogg Vorbis
  stream of one channel at the encoder's quality 5 (82 kbit/s); all begin with the same 3.9 KB
  of the codec's tables, which the bank holds once.
- **No take comes late.** The tool finds where a take is loud (its level over 20 ms first
  within 10 dB of its greatest) and cuts off what is more than `rise_ms` before that (40 ms
  when the row does not say), with a short fade where it cut. A swing's recording that took
  120 ms to be heard, a spell's gathering that took a second where the cast is 150 ms long,
  come as a patch does. A cast's takes are kept 1.2 s (`secs`): its release stops it sooner.
- **When it is played.** Nothing of a take is read, decoded or allocated when its beat comes.
  Natively a thread of its own reads and decodes the whole bank as the program starts (held in
  16 bits a sample, as the patches are), and the frame that finds it done tells the mixer where
  it is; in a browser it is fetched behind a session's first files and the browser decodes it
  on its own thread (5). From that frame on a line with a `sample` the bank has plays it: one
  voice, in place of the patch and its layer, by the same rules of distance, side, spread,
  `stop`, `most`, `after_ms` and stealing. **Before it, and without a bank, the line plays its
  patch**, so a line always names one. Where a line of a beat plays a recording, the beat's
  lines that have none are silent: they are the other parts of the patches' sound (the musket's
  reload is seven timed clicks, or one recording; a reload cut short stops that one).
- **Which take**: another than the last one played of that sound, whoever played it, by a hash
  of the cues' count, so that three takes are no fixed round (`bank::next_take`).

**To add a sound**, or to change which takes play:

1. Put the finished recordings (`KEY-tN.wav`: one channel, 48,000 Hz, 16 bits, levelled) in a
   directory, and their licence in `assets/content/LICENSES.md` and
   `assets/samples/sources.toml`.
2. Name the takes in `samples.toml`: by hand, or `scripts/samples/pick.py --takes takes.json`
   (the best three by score with no fault noted), with `--choices FILE` for the text the
   listening page copies ("Keep: ... Bad: ..."), which goes before any score.
3. `gm-tools samples bank --masters DIR` (several `--masters`, searched in order: every take
   the table names must be found). It needs ffmpeg with libvorbis.
4. Name the sound in the line of `sounds.toml` whose beat plays it, with a gain that sets it
   among the others; raise the content's `VERSION`; `gm-tools content build`.

Rejected: raw samples as the music's bank has them (19 MB to download and to keep in the
repository, for 2); ADPCM in our own code (5 MB, decoded on the page's own thread, and its
noise under the quiet ends); MP3 (its encoder puts some 25 ms of silence before a sound);
decoding a take when it is first played (the hitch the director rules out); 22,050 Hz for
half the memory (his ear).

## 3. What is heard, and when

`gm-client/src/sound/cues.rs`. The zone sends every entity as a stream of samples (one
per snapshot: position, animation state, flags, for some bodies a health). The client
keeps them to interpolate between; the sound reads **every sample of every entity once,
in tick order, up to the render tick** (`Sound::feed`, from `ClientState`'s tracks), and
an entity's **removal** once the render tick has passed it. A cue is a **change between
two consecutive samples of one entity**, so that a body standing in a state makes no
sound, a frame drawn twice makes none twice, two snapshots that arrived between two
frames both sound, and nothing depends on the frame rate or the render time's jitter.
The first sample of an entity reads no transition: nothing is inferred about what was
not seen (a body that came into sight mid-swing does not swing). Since 2026-12-24 the
picture takes a sample's state at the same tick (FEEL.md 3.1; it took the nearer of two
samples, half a band's interval earlier): a body's swing is drawn, its slash made and its
clip at its strike on the frame its `swing` starts, and a blow whose wind-up goes straight
to its recovery between two frames is a swing for the effects as it is here.

**An ability's cue is a beat** (2.1, since 2026-12-24): the line its sound set has for the
beat, of the ability the body is acting, plays; a body's own sounds (steps, landings,
staggers, death, hurt) and the screens' are the patches the tables name. Below, a beat is
written with what it plays by the verbs' sets, which every row without `sound` has (all of
them today): the same patch, pitch and gain as before the sets, to the byte (FEEL.md 9).
Which ability a beat is of:

- a body's stance: its sample's `acting` (the pack's id, on the wire with a script's
  stance: PROTOCOL.md 5), exact; a dash and a parry carry none, and are heard by the move's
  and the guard's sets;
- another body's bolt: what its owner acted on the bolt's first tick (the cast it came
  from), when it is seen let go from its owner's hand, and that is learnt for the slot of its
  owner's kit the bolt names (`def`); one first seen in flight (come into sight: its owner may
  be casting anew) its slot's learnt ability, else what its owner acted on its tick (since
  2026-12-25, review T5's M3: by its owner's last `acting` a Fireball seen late was the
  Firebolt cast after it); another body's area (since 2026-12-25, review RA3's M3, AP5's
  decision 4 taken back for areas by the architect): the ability of its maker's bolt that
  bursts and went within two far bands' intervals of it, else of its maker's bolt that bursts
  and is not read gone yet, its last place within the area's extent and 64 units (T5's M3:
  the zone lists a thing gone only against the snapshot the client acked last, and again on
  each snapshot until a newer one is acked, so a bolt's end is read up to a round trip after
  the area it made; that bolt's end adds nothing then), else what its maker acted on the
  area's own tick (a body keeps its last two acted abilities with the ticks they began); the
  own body's: its kit's slot (`def`), and an area a bolt made (`def` 0) the ability
  of the own drawn bolt that ended where it is made (within 160 units), else the own body's
  last shot's;
- the own body's actions: their kit's slot, exact; its drawn bolt's end, its own shot's,
  exact (`Effects::fly` hands each end with the client tick that let its bolt go; until
  2026-12-24, AP7a, it was the last shot's, wrong when two bolts of two abilities were in
  the air); its parry's word, its kit's guard;
- the zone's word of a hit: the striker's, the own hand's last action or another's last
  `acting` (`Hit` names no ability: A1 3.3's W1, not taken); a riposte (a hit of a parrier's
  within its parry's window and its riposte's swing after the parry opened, a far band's
  interval of slack) its parry's, when the parry's row names a set (since 2026-12-25, review
  RA3's N1: the `parry` set's `hit` could never play); a word an area caught is its
  area's ability (since 2026-12-25), held for it while its maker's bolt of a row that names a
  set and bursts flies (the own shot's, until its area comes).

An area is a spell's `release` where it lands, and the `impact` of the bolt that made it
when its ability's first step is a bolt (the Fireball's). It is heard as it comes, on the
frame its ring is drawn (since 2026-12-25, review T5, the architect's answer 5): the client
draws an entity from its first sample on, before the render tick reaches it
(`ClientState::others_at`), so an area's first sample is read as soon as its snapshot has
come (its tick no later than the newest snapshot's), its others at the render tick as any
(it was heard a render delay after its ring: 4 frames, 110 ms, in the tester's fight).

**A row that names a set of its own is heard by the rules of the beats** (since 2026-12-24,
AP6a; FEEL.md 9): the own body's cast from its first tick (its `cast`: the tick its
prediction began the script, `App::predict`), let go by its `release` at the release tick,
and cut by its `cut` when its script stops before it was let go (the zone's stagger, a
refusal, a death); another body's cast cut likewise when its stance leaves the cast before
it could have let it go (its first `CAST` sample's tick and the cast's ticks) and, for a row
whose cast is let go as a bolt or an area (its first step), no bolt or area of that body and
that ability has come since the cast began, which the frame's end decides (the zone lists a
thing every tick from its first and a body by its band, so a release's thing is read by
then; since 2026-12-25, review RA3's S2: by the clock alone, with a far band's interval of
slack, 39 of 101 cuts late in a cast went unheard, every Ember Flick's, and a cast whose
first sample was lost was heard as cut when it was let go in 5 of 6 phases of the far
band); another row's by the clock alone, with that slack (6 ticks at 64 Hz, 2 at 20 Hz). A
bolt or an area the zone does not list for this client (out of its sight) leaves its cast
heard as cut when its stance left early. A thing of it is heard once:
another body's bolt that bursts into an area by its area's `impact` and not where the bolt
went; the zone's copy of an own area the prediction cast, or of an own bolt's area whose
drawn flight ended, not again. **A row heard by the verbs' sets keeps the rules those sets
are the sound of**: its own cast is heard as it is let go (its `cast` beat at its release),
its bolt that bursts at its end and at its area, its own area's copy when it comes; so the
sound of every row without a set is today's, to the bit (the scripted fight's hash). A set
without a line for a beat hears nothing of it (the verbs' sets have no `cut`).

**A record carried forward is not the body** (since 2026-12-25, review T5's F1): a body's
sample that says, word for word (its place, stance, acting, statuses and footing), what one
of its four records before its newest said, from more than 32 units across the ground from
where its newest put it, is not read (`Seen::carried_back`; the report's `carried=`). The
client's netcode keeps a far body's carried record when its own band schedule "lists" it,
judged by the carried record's own place (`gm-net` `ClientState::on_snapshot`): a body that
died near and came back at a far spawn had its death read again at each such record, its cut
cast and its statuses too, on a slow client dozens of times (the tester's fight of sixteen:
41 deaths over 3.5 s for one). So a death is keyed by the record it died in, heard once
whatever the samples say after, and so is every beat of a body's stance.

| Change in a body's samples | Cue |
|---|---|
| `WINDUP` → `SWING` (or → `RECOVER`, when the blow was too short to be sampled) | the acted ability's `strike` (`swing`, varied as 3.1) |
| → `STAGGER` | `stagger` |
| → `CAST` | the acted ability's `cast` (`cast`) |
| → `DASH` | `release` of the move's set (`dash`) |
| → `DEAD` | `death` |
| `PARRY` ended **within 0.25 s** of opening (the zone closes a window that met a blow at once; one that ran its course was an attempt, and is silent) | `parried` of the guard's set (`parry`) |

**The blow's cues** (since 2026-12-25, AP6b, the Soldier's kit): beats a verb's set has no
line for, so that a row heard by those sets sounds as before (the scripted fight's hash).

| Change in a body's samples | Cue |
|---|---|
| its first `WINDUP` sample | the acted ability's `windup` (a heavy blow heard coming); its line's `stop` stops it at the `strike` or the `cut` |
| `WINDUP` → anything but `SWING` or `RECOVER` (a stagger: the blow was cut) | its `cut` (no line in his sets: it stops the wind-up) |
| its swing's window closed (`SWING` → anything, or the unsampled swing's `WINDUP` → `RECOVER`) with no word of a hit of its hand shown since its strike, stamped no earlier than the strike's tick less a far band's interval and a tick (a word comes before its tick's snapshot and is shown no later than its striker's drawn strike) | its `miss` |
| → `GUARD` | its block's `open`: the block of the pack whose row holds what its off hand holds (a shield: the Shield Wall; nothing: a weapon's block), as its look says (`Scene::off_hands`) |
| `GUARD` → `STAGGER` (a blow that cost more than its stamina, or its stagger filled: the guard broken) | its block's `broken`, then `stagger` |
| → `RELOAD` | the `reload` of the gun it last acted: its timed lines; a reload that ends before them (a stagger, a death) is silent from there |
| → `CAST` of a firearm whose row names a set | its `release` (its shot; its bullet's first sample is not heard again, and may never come) |
| in the air, then on the ground, after a fall of **48 units** or **0.15 s** in the air (a tick off a kerb is nothing), not dead | `land` |
| on the ground in any state but `DEAD`, `AIR`, `DASH`: every **64 units** of ground travelled, no oftener than every **150 ms**, alternating | `step_a` / `step_b` |

A jump of more than **200 units** between two samples is a placement (a respawn, a
correction), not travel.

| Projectiles and areas | Cue |
|---|---|
| a projectile's first sample with its owner's body **behind it on its line of flight** (the bolt's direction is on the wire; the body within **96 units** of the line and no more than **1,500** back): it was launched here. A bolt's first sample is its shooter's lag ahead of the muzzle (PROTOCOL.md 7.4's forward step: hundreds of units), so no distance from the body would do | its `release` (`launch`), at the owner's body |
| the own body's projectile's first sample (the own body is not among the samples, and is always here), of a shot its prediction did not make; one it made was heard as it was let go (`cast`, below) and its copy from the zone is not heard again (FEEL.md 3.4, since 2026-12-24): the two are told apart by the client tick that fired it, as the drawing tells them apart | its `release` (`launch`), at the listener |
| a projectile gone, whose way on (twice its last step) hits the world, or that vanished within **48 units** of a body: it landed; not the zone's copy of a shot the own prediction made, whose impact is its drawn flight's (below; since 2026-12-24, FEEL.md 3.4) | its `impact_body` beside a body, else its `impact` (`impact` both), where it was last |
| a projectile gone otherwise (it went out of sight), or first seen with no owner in sight behind it (it came into sight) | nothing |
| a harmful area's first sample while its owner is in sight (the own body, or a body in the samples) | its `release`, or its `impact` when a bolt made it (`burst` both) |

**The own body** is the predicted one, read once a frame (`Sound::own`, and
`Sound::predicted` with the frame's predicted tick and the script the mover runs):

| The own body | Cue |
|---|---|
| a predicted `Action::Swing`, on the first frame whose predicted tick has reached its `active_from`, while its script still runs (at most one a frame): its strike, the frame its swing is drawn (FEEL.md 3.2, 3.3; it was heard as its arc step began, a wind-up early, until 2026-12-24) | its `strike` (`swing`) |
| a predicted `Action::Fire` or `Action::Area`, as it is let go | its `cast` (`cast`) |
| its bolt, drawn from the hand, ended on the world or on a body in the picture, or where the zone's bolt stopped short of its time: on the frame it is last drawn (`Effects::fly`, FEEL.md 3.4; the zone's copy's removal was heard until 2026-12-24) | its `impact_body` within **48 units** of a body, else its `impact` (`impact` both), where it ended |
| the zone's word on it became `STAGGER` / `DEAD` (`ClientState::own_anims`: every snapshot's state since the last frame, so that none between two snapshots of one frame is missed) | `stagger` / `death` |
| a predicted `Action::Swing`, on the frame of its press (since 2026-12-25) | its `windup`, stopped at its `strike`, or at its `cut` when its script stops before its strike |
| its blow's window the zone has run (the newest own tick it has run, `last_acked_input`, past the window's last) with no word of a hit of the own hand since its strike: a round trip after the window closed (since 2026-12-25) | its `miss` |
| its block raised (the prediction's `GuardState::Block`); the zone's word on it `GUARD` → `STAGGER` (since 2026-12-25) | the kit's guard's `open`; its `broken` |
| its firearm's reload begun (`Mover::reloading`), of its last shot's gun; ended before its lines, silent from there (since 2026-12-25) | its `reload` |
| a script of a move (a dash) of a row that names a set, at its first tick (since 2026-12-25) | its `release` |
| landing and steps as for the bodies, from the mover's own ticks: the travel of each tick predicted this frame, measured across that tick alone (a reconciliation snaps the body between ticks and replays into a sink of its own: neither is travel, and nothing is heard twice) | `land`, `step_a` / `step_b` |

Its swings and casts come from its own actions because the zone's word on them is a
round trip late; its staggers and death come from the zone because only the zone knows,
and so do its hurts and parries, from the zone's words of the blows (below). A predicted
swing the zone refuses is heard when the refusal comes after its
strike (the player saw it strike), and not when it comes before: the script stops, no
strike is drawn and none is heard; so for a swing whose script a stagger or a death
stops first.
Offline (`--offline`), the own body's steps and landings come from the local mover.

**The zone's words of a blow** (`Hit`, and `Moment::Parried` to the parrier) are heard when
they are shown, on the drawn blow (FEEL.md 3.5: kept with the zone's tick as reckoned at
their arrival until the render tick reaches it, another's blow no sooner than its
striker's drawn strike, the own hand's as it comes), with the spark, the light and the
number they show (`Scene::struck`):

| The zone's word | Cue |
|---|---|
| a guard whose row names a set took a blow or part of it (the word's `absorbed`: the own body's kit's guard, another's block by its off hand), since 2026-12-25 | that guard's `blocked`, its lines chosen by the blow's kind (and `heavy` under a heavy blow's), where it landed; no hit, no hurt |
| a blow of a row that names a set took health from any body (a stranger's too), not its death blow: every word but a lasting harm's pulse (FEEL.md 3.6's `a_pulse`: a word on the zone's pulse tick or the one before it about a body that carries Bleed or Burn), which keeps the gap (since 2026-12-25, the architect's answer 7 to the Soldier's kit: the gap swallowed every Hook and two Backcuts in three) | the striker's ability's `hit`, where it landed |
| a blow of a row heard by the verbs' sets took health from a body whose health the wire carries (the own party, creatures, the target), not its death blow (that is the `death`), no oftener than every **0.3 s** a body by the words' stamps (a bleed is told four times a second; a hit exactly 0.3 s on is heard, and a step exactly 150 ms on: the zone's clock in doubles of its rate, since 2026-12-25, review RA3's S4) | the striker's ability's `hit` (`hit`, varied as 3.1), where it landed |
| a blow took health from the own body, not its death blow, as often | `hurt` |
| the own parry turned a blow | its `parried` (`parry`) |

Until 2026-12-24 the `hit` was the health the wire carries falling in a body's samples, the
own `hurt` the own health falling and the own `parry` its window closing, all read as the
snapshot came: a render delay before the drawn blow for the own body, and for another body
up to a band's interval apart from its strike.

| At the listener | Cue |
|---|---|
| a button pressed on any screen | `click` |
| a chat line shown (not the own, not an ignored name's, not the own whisper going out) | `blip` |
| an invitation or a request to trade shown (not from an ignored name) | `chime` |

- **A stagger beside a hit** (since 2026-12-25, the architect's answer 7): a body's `stagger`
  heard in the frame of a `hit`, a `caught` or a `blocked` of a row's own set on the same body
  is at gain 0.6 (a heavy bite, its thump and the stagger stacked past the soft clip, 0.81 to
  0.90, in the designer's mock); beside a verb's set's hit, or alone, at 1 as before.
- **At most 8 cues** start in one frame: the nearest to the listener (a crowd of twenty
  bodies landing at once is a few thuds, not twenty); a set's line with `most` first keeps
  that many of it, the nearest, and a layer is a cue of its own, beside its line, chosen
  with its line and never heard without it (a line that takes the eighth place keeps it
  without its layer; since 2026-12-24, review RA1's M1). A screen's sound started in the
  frame takes one of the eight (it made a ninth); what the cap cuts is counted, the report's
  `capped=` and a `cut` line of the trace each (since 2026-12-25, review T5: the cap was
  reached in 89 frames of the tester's fight, 79 of them over 100 ms long, and counted
  nowhere).
- **The air** (3.3): the kinds of air of the place, made into one bed moved by a gust, and
  the things that sound from where they stand, in sixteen air voices of the mixer's own; their
  one-shots are cues that yield. Until 2026-12-25 it was a loop or two per map in two loop
  slots, faded over a second at a change.
- **A zone left** (`Sound::quiet`): every voice stops, the air stops, nothing is read
  across it; the next zone's first samples read no transition. The voices and the air go
  out over a stop's 8 ms, natively and in a browser (since 2026-12-26, review RV3's F9:
  cut at once, the sum stepped from where it stood to nothing, 1,556 of 32,767 on a kept
  run, a click at every travel; rejected: the air's own 0.1 s line for the air, since a
  stop's time is already the cues' and one time serves all that a zone left cuts); the
  music fades over its second (MUSIC.md 7.7).

### 3.1 Where it is heard from

The listener is **the own body** (its eye) **facing the camera's way** (`Listener`):
distances are the body's, as the player hears them whatever the view; left and right are
the screen's, in the third-person view as in the first. A cue at a place
has

- a **gain** by distance: `1 / (1 + d / 256)` for `d` in units, nothing beyond **2,048**
  units, the own body's cues and the listener's at 1; a line of a reach of its own (2.1's
  `reach`, since 2026-12-25) at `1 / (1 + d / half)` and nothing beyond its `far`;
- a **pan** by direction: constant power from the sine of the angle between the camera's
  forward and the direction to the source, so that what is behind sounds as loud as what
  is in front (there is no rear in stereo);
- a **pitch** of its own: steps, hits, staggers, swings and landings vary by ±8% from a
  hash of the entity and the cue count, so that a crowd is not one sound repeated (since
  2026-12-24 a set's line says its own spread, `vary`, and its pitch and gain: 2.1; the
  verbs' sets vary today's swing and hit by the same 8%).

### 3.2 Settings

`volume` (0–100, default 70; the master gain is `(volume / 100)²`) and `mute` (the "no
sound" box), on the settings page as a slider and a box, applied at once, saved as the
other settings are (CLIENT.md 8). A muted game still counts its cues (the report of 7
says what *would* be heard).

`ambience` (since 2027-01-02; 0–100, default 60; its gain `(ambience / 100)²`, so 0.36 or
-8.9 dB to begin with) is the air's own volume under the master: over the bed, the things'
loops and their one-shots (3.3: a fire's pops, a forge's blows, a bell), not over the cues of
bodies and blows and not over the music, which has its own (MUSIC.md 10.2). On the settings
page beside the volume, by the same steps; applied at once (a loop goes to it over its
voice's 0.1 s line), saved and read the same in a browser. At 0 the air is silent: no loop is
told, no one-shot started, and its voices are free; the things' clocks run on, so turning it
up rings no bell that was due meanwhile. Why: the director, playing (2027-01-02), heard "a
constant white noise kind of sound in town", and had nothing to turn down but the whole game.
The default and the curve are the lead's numbers, for an ear to say last. Rejected: the kinds'
own numbers lowered (they are the composer's balance, place against place; the volume keeps
it).

### 3.3 The air of a place (2026-12-25, the composer's AIR.md 9)

`gm-client/src/sound/air.rs`, on the numbers of `gm-model/src/sound/air.rs`. Nothing of it is
on the wire: the place is the map's, the gust is the client's clock, the things are the map's
flames and forges and, since 2026-12-27, its `gm_sound`s (a land's running water among them),
and a bell rings by the world's clock.

- **A kind of air** is a row of numbers: for each of the five bed loops (`wind`, `leaves`,
  `murmur`, `drone`, `howl`: 2.2) that it uses, a gain (each ear's), a pitch and how deep the
  gust moves it, in dB. There are eighteen (AIR.md 2): today's three names, `wind` (-28.4 LUFS
  before the master, as v1's wind loop was), `murmur` (-30.4) and `drone` (-27.8), at the
  levels of v1's loops; and `vale`, `plain`, `moor`, `stone`, `wood`, `marsh`, `coast`, `town`,
  `market`, `orchard`, `court`, `hall`, `gorge`, `pit` and `pass`, from -42.2 LUFS (`hall`) to
  -28.4 (`pass`), every one 2 dB or more under the music at its default volume (-26.2:
  MUSIC.md 10) and none ever ducked by a fight's sound. A map names one, `none`, or several
  with commas, each whole (`murmur,wind`: -26.3 LUFS, as v1's two loops measured). **On
  land** (since 2026-12-26; WORLD.md 2.4) the zone the body stands in names it the same way,
  its `gm_ambience` read as a map's word from the frame the body is in the zone
  (`Sound::air_named`, in a browser too since 2026-12-27, which until then heard the map
  name's air on all of a land: the Town's air, then `murmur,wind`, in the open valley; the log says each
  one named): the valley's `vale` is that kind, `wind` and `murmur,wind` the kinds
  of those names, as on a map. Only the kinds change at a zone's edge (over the voices' 0.1 s
  line); the land's places are read as a map's (its map of nothing: their boxes, the pieces'
  flames and, since 2026-12-27, the `gm_sound`s and the running water).
- **Offline sounds as online does** (2026-12-27): an `--offline` client places the air of its
  map or land itself (no zone welcomes it): a map's kinds by its word or name, its boxes and
  things, and on a land the kinds of the zone the body stands in as it walks. Until then an
  offline run had no air at all. A dump still leaves the air out unless `GM_DUMP_AIR=1` (7).
- **No air until the body is in** (2026-12-26, review RV3's F4): a frame with no body in
  the zone (a join's, a travel's, the front screens') hands the air no listener
  (`Sound::end_frame_out`), and the air then wants nothing: no bed, no thing, no one-shot,
  and what was held goes out over its line. Until then such a frame handed it a listener
  at the map's origin, and the town's forge, 803 units from there, rang through the
  join's screens. Rejected: the bed alone behind the screens (the map's kinds without the
  boxes that hold the body: the air of a hall would begin as wind and step when the body
  came in). The music and the screens' own cues go on in such a frame.
- **An arrival starts nothing** (2027-01-02, the director: "when I first enter town I hear
  weird sounds, especially when I travel to town, all sounds play at the same time first, but
  later then is ok"). Two sounds were begun by the arrival itself, both older than the town's
  new air (a build of 2026-12-27 has them). The zone puts a body 16 units over the ground, and
  where that drop lasts the 0.15 s that make a landing (3) the own landing was heard at the
  listener, full in both ears, 0.2 s in: on 10 of 10 travels to the town (20 Hz) and 3 of 10
  to the dungeon (64 Hz), two release clients traced; in a browser -24 dB, where the air and
  the music stood at -45. It is silent now unless it is a fall of 48 units (`Scene::placed`,
  said where the zone places the body; the body has come down when it has stood for 0.1 s). And
  the forge began its bout within 1.7 s of all 18 arrivals traced in the town, wherever the
  body stood: arrived beside (nobody listened the frame before, or more than 16 m off), a
  forge's next bout is now anywhere in 0.2 to 14 s; walked up to, it strikes soon, as it did.
  Every loop was at its distance's gain from its first frame, and no thing out of its hearing
  was begun.
- **The bed**, once a frame, from the kinds and weights where the listener stands: for each
  bed loop over the kinds `k` that use it with weight `w` and row `[g, p, s]`, its power
  `P = sum w g^2`, its gain `sqrt(P)`, its pitch `exp(sum w g^2 ln p / P)` and its swing
  `sum w g^2 s / P` (squares, so that a loop two kinds share holds its level through a crossing
  and a loop only one has comes and goes by equal power). It plays in the voices its row lists
  (`wind` and `howl` two, one mostly in each ear; `leaves` and `murmur` three, one in each ear
  and one in the middle, 3 % apart in speed; `drone` one), each beginning its loop at its own
  place.
- **The gust**: one value `G(t)` between -1 and 1 for all the air, `t` the client's clock (the
  frames' seconds since it started): for each of two waves (7.0 s at 0.65, 2.6 s at 0.35) a
  value at every whole multiple of its period, FNV-1a over the multiple's number and the
  wave's, eased from one to the next by half a cosine. It never comes round (six hours of it:
  mean 0.000, spread 0.37, beyond 0.8 either way 1.5 % of the time; a test holds it). A bed
  loop's gain is multiplied by `10^(s G(t - lag) / 20)` and its pitch by `2^(bend s G(t - lag))`:
  the wind rises in pitch as it rises in level, the leaves answer 0.4 s after it, a crowd swells
  3 s behind. v1's loops pumped instead, 10 to 16 dB on a wave that came round every 1.2 s.
- **Things that sound from where they stand** (AIR.md 6): every `gm_flame` of size 1.5 or more
  is a **fire** (its flutter, `leaves` at half speed, in an air voice; pops of `ember`, six a
  second at random, pitched 0.6 to 1.5), every `gm_forge` a **forge** (`anvil` blows in bouts:
  3 to 6 blows 0.55 to 0.8 s apart, then 4 to 14 s of nothing, each pitched within 3 %). A
  thing's gain at `d` metres (3D, from the listener) is `reach / (reach + d)`, faded to nothing
  over the last quarter of `8 reach` (a fire's reach 3 m, a forge's 10), and it lies between
  the ears as a cue does (3.1). The loudest things take air voices while the bed leaves some
  (one that holds voices counts 3 dB louder, so that two do not swap back and forth); a thing
  that loses its voice goes out over the voice's line.
- **A place's `gm_sound`** (since 2026-12-27; AIR.md 6 and 10): a point that names a thing of
  the table (`gm_model::sound::air::THINGS`: `falls`, `wheel`, `bell`, and `fire`, `forge` and
  `stream`) sounds as that thing from its origin, with the `reach` (metres), `gain` (0 to 1) and
  `pitch` it says in place of the thing's, by the same falloff: half its gain at its reach,
  nothing beyond eight times it. A name no thing has is silent and logged. `falls` is three
  loops (the roar, `wind` at 2.3, and `water` at 0.8 and 0.825; -24.9 LUFS at it, reach 16 m);
  `wheel` is one-shots (a paddle's `slosh` every 0.62 s give or take 4 %, pitched within 6 %, and
  its axle's `creak` 0.12 s after the first paddle of every turn of eight; -30 LUFS a paddle,
  reach 12 m); `bell` is a peal of `bell` strokes (-20 LUFS a stroke, reach 300 m) by the rule
  below. The valley names five: the bell at the tower (heard to 2.4 km), the mill's wheel (to
  96 m) and its weir (`falls`, reach 8 m at 0.7: to 64 m), the Spring's fall (reach 24 m: to
  192 m) and the Narrows' fall (8 m at 0.7). No patch is added: the forty-seven and their
  758,294 bytes stand (2.2 already had the composer's `slosh`, `creak`, `bell` and `water`).
- **Running water along its banks** (since 2026-12-27; AIR.md 6.1): a `gm_sound` with a `line`
  (its corners, `x y x y ...` in units, at its origin's height) sounds along that closed outline;
  all the lines of one thing are one source, heard from their loudest point (each stretch's own
  gain by its distance) and panned from there. A land writes one for each body of running water
  (one that flows, LOOK.md 15.9) into the map of nothing that stands for it (WORLD.md 2.5): the
  `stream` thing (two `water` voices 3 % apart, reach 12 m: heard to 96 m) at the body's level,
  its gain by how fast it runs, `sqrt(speed / 2 m/s)` held to 0.4 to 1: the Spring's channel
  (about 2 m/s) in full, -30.1 LUFS at its bank, the reach by the mill (0.8 m/s) 4 dB under.
  Still water (the ponds, the lake) writes none and is silent. A frame looks only at the
  stretches in the nine square bins about the listener, each as wide as the thing's hearing,
  and only once it has moved a quarter of a metre; a test holds that this finds the point a
  search of every stretch finds. The reach is twice the composer's 6 m (AIR.md 6.1), measured
  on the Spring's reach in the game's own dumps: with 6 m the water stood 3.0 dB over the
  valley's bed in its 2 kHz octave 10 m from the bank (5.1 at 5 m, 6.3 at 3 m), with 12 m
  4.2 (7.1 at 5 m), where W6 asked it heard within about 30 m; the bank's own level is the
  composer's. Decided by the orchestrator (2026-12-27): 12 m stands; a stream is accepted
  at 6 dB or more over the plain air's 2 kHz octave 5 m from its bank, 3 dB or more at 10 m,
  and adds nothing beyond its hearing; rejected 6 m (from a bank path 10 m off it is 3.0 dB
  over the bed, silent from most of its paths) and 24 m (water over most of the valley's
  floor). How loud a stream should be is an ear's to say last. Rejected: the
  nearest point by distance alone (a slow reach
  nearer than a fast one would win though quieter); a source a body (two reaches side by side
  would take four voices for one stream); a patch of their own for a fall or a stream (the
  composer's rows are layers of today's `water` and `wind`).
- **When a bell rings** (since 2026-12-27; AIR.md 6.7 and one rule added): a peal of three
  strokes 2.8 s apart, each a cue of the 32 that yields, at the bell's place with the gain of
  that moment,
  - at every whole ten minutes of the world's clock (UTC, seconds since 1970: in the frame in
    which `floor(now / 600)` has grown), wherever the bell is heard: every client whose clock
    is set hears it at the same moment, to a second, with nothing on the wire (a client whose
    clock is wrong rings it at its own moment, alone);
  - and a second after the listener comes within its reach (300 m: the precinct and the ground
    about it) having been outside it, and the bell silent, for five minutes or more, or for the
    first time since the place was placed: the client's own, so two players who walk in
    together each hear their own.
  A stroke due while the bell is not heard, or while fewer than eight voices are free, is not
  heard (a fight drowns it). `--sound-trace` says each peal begun (`air-peal`: its patch,
  strokes, spacing, and `clock` or `coming`). Rejected: the composer's clock alone (a body that
  crosses the precinct between two peals never hears it: a silent bell is a fault); a peal at
  every coming in (a body on the edge of its reach would ring it again and again); the
  client's own clock since it started (no two players would hear one peal); the peal on the
  wire (principle 3); seven strokes when the own character is bound (W6's wish: the rite's
  own sound, not this, and left open).
- **One-shots that yield** (AIR.md 9.5): a thing's one-shot is a cue of the 32, marked as the
  air's: started only while 8 voices are free (the mixer's count after its last block; a
  browser's free chains), at most 2 in a frame and after the game's own cues; one due while
  two have started waits for the next frame, one due while fewer than 8 are free is not heard.
  The mixer takes the quietest air one-shot before any other voice, and an air one-shot never
  takes a voice. A fight of sixteen bodies wants 21 voices at its 99th percentile (the
  Sorceress kit's count), so the air's cues stop exactly when a fight is loud.
- **A change of place** comes over the air voices' own line (0.1 s): at a welcome the map's
  kinds come in, a zone left takes every air voice out over 8 ms (`Quiet`, 3), a voice let go
  or left is taken again only once it has gone quiet.
- **Muting the game mutes the air** (it is under the master). Its own volume is `ambience`
  (3.2, since 2027-01-02; until then it had none): every level named here is the air's at
  `ambience = 100`, and a dump that keeps the air (`GM_DUMP_AIR=1`) has it at the setting.

**What a place names** (`gm-bsp/src/air.rs`; BUILDING.md's vocabulary):

| Where | Key | Values |
|---|---|---|
| a map's worldspawn | `gm_ambience` | a kind, `none`, or kinds with commas, each whole; a map that says nothing goes by its name (`town` is `town`, `dungeon` `drone`, any other `wind`: v1's rule) |
| a `gm_area` | `ambience`, `ambience_band` | the kind inside its box; the units of depth inside it over which it comes in (512, 16 m, when left out) |
| a `gm_flame` of `size` 1.5 or more | (none) | sounds as a fire (a torch's is 1) |
| a `gm_forge` | (none) | sounds as a forge |
| a `gm_sound` (since 2026-12-27) | `sound`, `reach`, `gain`, `pitch`, `line` | a thing of the table (`falls`, `wheel`, `bell`, `fire`, `forge`, `stream`) from its origin; its reach in metres, gain 0 to 1 and pitch in place of the thing's; along a closed outline when it has a `line` (a land writes one for each body of running water) |

**A place's air changes with the place, not at a line** (AIR.md 5): the map's kinds, each
whole; then each `gm_area` that holds the listener and names an air, the larger box first:
with weight `w = clamp(depth inside the box / its band, 0, 1)`, its depth the distance to the
nearest of its four sides (its floor and ceiling bound it and do not fade it), everything
under it is multiplied by `1 - w` and its own kind added at `w`. Because the weights come from
where the body stands, a body that stops on a line hears the mixture hold. The kinds and
weights make one bed, so a loop two kinds share never stops and starts: its gain and pitch
slide. **Today's three maps** name their kinds: the dungeon `drone` and the
arena `wind` (2026-12-25: v1's levels without the pumping), and the town `town` since
2027-01-02 (-33.2 LUFS: the wind kept off, people somewhere near). Until then the town said
`murmur,wind`, v1's two loops whole: at -26.3 LUFS the loudest air of any map, both of them
filtered noise, and heard as a constant hiss; rejected: the two kept and turned down (the
composer had already drawn a town's air). Measured in the client's own
dumps at the spawn (offline, `GM_DUMP_AIR=1`, 28 s, master in full): -27.3 LUFS before, -34.4
as `town`, -43.3 at the `ambience` of 60 a player begins with. The test room says nothing and
is `wind` by its name. No area of them
names an air yet (the composer's design names places of the land: AIR.md 4). A kind's name no
row has is silent and logged (a map check that refuses it is proposed, not built). **The
kinds are a table in code** (`gm_model::sound::air::KIND`, eighteen rows), not content: moving
them to content would want a section of the manifest (CONTENT.md 5.2) for the kinds, the beds
and the things with their numbers, its format number taken, `gm-tools content check` refusing
a kind's loop that is no loop patch and a gain or pitch out of range, and the client reading
the kinds from the manifest it already resolves the sound sets from (2.1).

Rejected (the composer's, AIR.md 13): a filter a voice (a pitch does what was needed); one
voice a loop in each ear (each ear would hear one voice alone, 0.95 to 1.00 like itself); a
gust of three slow sines (its longest wave came round every 11.3 s); the surf, a fire or a
wheel as loops (a wave wants 8 s of loop; a fire's pops on a loop are a rhythm an ear learns in
three turns). Not yet (AIR.md 10, the second half): a land's zones and their bands, still
water along its outline (a lake's lapping) and the sea, the City's great bell, the birds.

## 4. The native mixer

`gm-client/src/sound/mixer.rs` and `device.rs`. `cpal` opens the default output device
at its own rate and format (`f32` or `i16`; anything else plays silently), asking for a
**512-frame buffer** (11.6 ms at 44.1 kHz) and taking the device's own when refused;
the callback renders exactly the frames it is handed, in blocks of a fixed scratch of
8,192, as stereo spread over the device's channels (the rest get nothing); its meter
scales what it measured to 512 frames. **A device of one channel gets both ears** (since
2026-12-27, review RV3's F8): the two ears' sum at 0.707, so that a sound in the middle is
what it was told, through the soft clip again, so that two ears at the ceiling stay under
it. Until then it got the left ear alone: on a headset in call mode or a speakerphone what
was to the right was 16 dB down (the wind's second voice) or silent (a hit hard right).
Rejected: the two ears' mean (a sound in the middle 3 dB down, one hard to a side 6); the
sum at 0.707 with no clip (two ears at the ceiling, 0.86 each, are 1.22 as one channel).
It renders from:

- **32 voices**, a fixed array: a patch or a recorded take (2.3), a cursor (fractional samples), a step (the
  patch's rate over the device's, times the pitch, clamped to 0.25–4), a gain for each
  ear. Linear interpolation between samples. A voice ends when its patch does. A take is
  read as a patch is, its rate 48,000 Hz: on a device of that rate, at its own pitch, it is
  played sample for sample; its cursor counts from where the block began (a single holds a
  256th of a sample only under 65,536 of them, and a take has up to 288,000). Since
  2027-01-02 the voices are mixed one at a time over the block, and not every voice at every
  sample: the same sum in the same order, to the bit (the kits' pinned scenes hold it), in
  two thirds of the time (11).
- **A number that is none never enters** (2026-12-26, review RV3's F6): a command whose
  pitch or gain is not finite (a cue's, an air voice's, the master's) is dropped where
  the mixer takes it, and where a browser's graph does (`Command::finite`). `clamp` let
  one through: such a cue never ended and every sample was no number from then on. No
  source of one is known (the content check refuses a line that is not finite).
- **Stealing**: a cue that finds no free voice takes the quietest, whose output at that
  instant the new voice carries on and lets die with a 0.5 ms time constant (every patch
  begins at nothing: the step would be a click).
- **Air voices** (since 2026-12-25, in place of v1's two loop slots: 3.3): sixteen, a fixed
  array beside the 32 and never taken by a cue (`air.rs`). A voice holds a loop, a cursor, and
  three values that move, its pitch and a gain for each ear; told a patch it does not hold, it
  puts it there with its cursor at the told phase of its length, its gains at nothing and its
  pitch at once; each value then moves to what was told in a straight line that arrives 0.1 s
  later (a step a sample), a later word starting a new line from where it is; told nothing,
  its gains go to nothing and it is empty. It reads its loop as the voices read patches: a step
  of its patch's rate over the device's times its pitch (0.25 to 4), the straight line between
  two neighbours, the last joined to the first. Its cursor is a double (since 2026-12-27,
  review RV3's F7; a single until then, which past 32,768 samples into a loop holds a 256th
  of a sample: every step was rounded to that, and at 48,000 Hz a loop ran up to 5.9 cents
  off its pitch, 23 at a pitch of a half, where a browser and the music's voices read by
  doubles; a test holds each loop to a thousandth of a sample after ten seconds, where the
  single was 244 samples off). The frame tells a voice only what changed:
  its first word and its word to go out at once; a voice that holds its loop only when a gain
  or its pitch has moved by more than a thousandth of itself, and no sooner than 20 ms after
  its last word (`TELL_SECS`, `HAIR` in `air.rs`; since 2026-12-26, review RV3). Until then
  every bed voice was told every frame (the gust moves each a little, and the floats were
  compared for equality): 7 words a frame in the town beside a fire, 1.0 now at 250 frames a
  second, at most fifty a voice a second at any frame rate.
  The air is summed with the music and the cues before the one master and the one soft clip
  (7's ceiling holds for all of it; a change of the master is ramped while an air voice or
  the music sounds, as while a cue does: 2026-12-26).
- **The master**: the sum times the master gain, then a **soft clip**: as it is up to a
  knee of 0.7, past the knee bent toward 1 and never over it (a lone sound is not bent at
  all; a sum of thirty-two is not cut).
- **A voice can be stopped** (since 2026-12-24, AP6a): a `Cue` carries the voice's name
  when a later beat may stop it (its line's `stop`, 2.1), and `Stop` fades that voice to
  nothing over 8 ms, a step an output sample, and ends it (a voice never stopped is mixed as
  before, to the bit); a stop of a name no voice has touches nothing (a test holds both).
- **Commands** (`Cue`, `Take`, `Stop`, `Air`, `AirCue`, `Master`, `Quiet`, `Music`, and once
  `Bank`, where the recorded takes are) travel from the frame thread in a
  `Mutex<VecDeque>` the callback takes with `try_lock` into a fixed array of 64, again until
  none waits (at most the queue's 1,024 a block, the lock let go of between): if the
  frame thread holds the lock at that instant, the commands wait one block (never the
  callback). A queue nobody drains (no device) drops its oldest past 1,024. (Until
  2026-12-26 the callback took one 64 a block: review RV3 measured, with the air's words at
  250 frames a second on a device block of 2,048 frames at 48 kHz, a cue up to 585 ms late,
  3 of 19 lost and 4,041 commands dropped in 20 s; with both cures a cue waits about a block
  at most on every device tried, up to 4,096 frames, and nothing is dropped: the test
  `the_air_s_words_never_outrun_the_device_s_callback`.) The callback
  allocates nothing: a test renders ten thousand blocks under an allocator that panics on
  an allocation (`assert_no_alloc`, a dev-dependency).
- **The music** (MUSIC.md 15, since 2026-12-25): its own 32 voices and gain, a player the mixer
  renders into the block first (`music.rs`), the cues and the loops added to it, then the master
  and the soft clip; its orders are one more command (`Music`), and `Quiet` fades it over a
  second. The callback allocates nothing with it playing (its test renders the whole valley with
  its choir and the round, a sting and every game voice busy under the same allocator).
- **No device** (CI, a server, a headless run): the mixer exists and is rendered by nobody;
  cues are counted all the same, and `--sound-dump FILE` (7) renders it from the frame
  clock at 22,050 Hz into a WAV instead (at full gain, without the air: what the gate
  measures; with `GM_DUMP_AIR=1` in its environment the air is in it too, for the ear).
  The music is in a dump wherever a place names a piece, unless the settings say
  `no_music = true`, as the gate's do (said here since 2026-12-26, review RV3's F5: the
  sentence was "the cues alone"). A trace with `music`, `air` or `air-at` lines is not
  the cues' alone, and the two checks by hand say so in words where they panicked in an
  `unwrap`: `the_trace_renders_its_dump_again` refuses it with the line's rule and what
  to run instead, `the_fight_s_ceiling_by_hand` leaves those lines out and says with its
  result how many, and that the ceiling it gives is the cues' and not the run's.

The callback measures itself (`Meter`: microseconds per block, the largest, the frames)
and the report of 7 gives microseconds per 512 frames; the budget is in 8.

## 5. The browser

`gm-client/src/sound/web.rs`. The browser mixes: the page creates one `AudioContext`,
turns every patch into an `AudioBuffer` once (the patches are then let go; a buffer is made
at its patch's rate, and one of 5,512.5 Hz at 11,025 Hz and played at half speed, since a
browser makes no buffer under 8,000 Hz: 2.2), and makes a
**pool of 32 chains** once, each a `GainNode` into a `StereoPannerNode` into the master
`GainNode`, which feeds the soft clip (below), an `AnalyserNode` and the destination. A cue is an
`AudioBufferSourceNode` (the one node the API will not let a page reuse) with its
`playbackRate` for the pitch, connected into a free chain whose gain and pan are set for
it, and started. A chain is free when its latest source has **ended** (the source's own
`ended` event, which fires on a stop as well, through a closure that frees itself after
firing: `Closure::once_into_js`, nothing leaked per cue; the handler first takes itself off
its source, `web::on_ended`, the same for a cue's source, an air voice's and a music voice's,
since 2026-12-26, review RV3: Chrome fires `ended` twice when a scheduled stop falls beside
the end of the source's buffer, 119 of 600 sources stopped within 3 ms of their end in the
reviewer's page, and the closure's second call threw "closure invoked recursively or after
being dropped", an EXCEPTION line that fails a browser gate; a `Stop` 8 ms on at a charge's
own end meets it; rejected: a listener with `once`, which cured it as well and needs one
more type of the browser's bindings); the chain remembers which start
its source was, so that an older source's late `ended` cannot free the chain under a
newer one. No free chain: the quietest is **stolen** (its source stopped). A `Stop` ramps
the chain whose source plays that voice to nothing over 8 ms from the gain its start set
(`ramp_from`, since 2026-12-25, review RA3's S5: anchored on the parameter's present value,
a voice begun and stopped in one frame faded from the gain of the voice before it, 0 after
a stop, 1 on a chain never used, its own start's setting cancelled with the rest) and stops
the source there (`stop_with_when`); its `ended` frees the chain (since 2026-12-24). The air's
one-shots are cues into the same chains, started only while eight are free (3.3). An **air
voice** (since 2026-12-25, in place of v1's two looping sources; `air_web.rs`) is a source
that loops, into a gain, into a panner, into the master: the pair of ears it is told is one
gain, `hypot(left, right)`, and one pan, `(4 / pi) atan2(right, left) - 1` (exact for one
voice), each moved over the native voice's 0.1 s line with `move_param`, the pitch its
`playbackRate` ramped the same way (of the three only what moved by more than a hair since
it was last moved: since 2026-12-26), its phase the offset it is started at; a voice told
another loop lets its nodes go out over the line and makes new ones; told before the graph
exists, a voice plays when it is made. The voices given out are the frame's, as natively;
nothing of the mixer of 4 is compiled into the browser build. The music (since 2026-12-25,
MUSIC.md 15) has nodes of its own into the same master: a gain a bus (a piece's layer, the
sting), and a source, a gain and a panner a voice (`music_web.rs`), apart from the 32 chains.

- **The recorded sounds** (`samples_web.rs`, since 2027-01-02; 2.3) are `AudioBuffer`s too,
  played by the same chains. Their bank is fetched as the music's is (WEB.md 4.3): behind a
  session's first files, from the first frame in a zone. Each take is handed to
  `decodeAudioData`, which decodes on a thread of the browser's, one after another; the sounds
  are told of when all of them are there. The page's thread, which draws the frames, parses
  the bank's table and copies each take's bytes to the browser, and no more. A browser that
  cannot decode Vorbis in Ogg (a Safari of before 2025; no Safari was tried) says so in the
  log and plays the patches.
- **Both builds sound the same and both hold the ceiling** (2026-12-26, review RV3's F2).
  A cue's pair of ears is one gain and one pan as an air voice's is (`mixer::gain_pan`:
  `hypot(left, right)` and `(4 / pi) atan2(right, left) - 1`), which the browser's panner
  turns back into exactly the two gains the native mixer plays. Until then the gain was
  the louder ear's and the pan `(right - left) / (right + left)`, the equal-power law said
  twice: a cue at the listener or straight ahead was 3.01 dB quieter in a browser, one
  half right 0.69 dB. And the master is followed by the mixer's soft clip (4): a
  `GainNode` of 1/8 into a `WaveShaperNode` whose curve is `soft` at 8,193 points over
  sums of -8 to 8 (`mixer::soft_curve`; the node reads -1 to 1, not oversampled, a
  straight line between points: within 0.00001 of the mixer's clip; a sum past 8 is held
  at 8's point, 0.857). Until then a browser cut a sum at full scale and stayed under it
  only by the 3 dB its ears took off. A test holds each against the mixer's own
  arithmetic; a browser's run is the gate's `--browser`. Rejected: a `DynamicsCompressorNode`
  (another curve than the mixer's, and it looks ahead); the clip in a worklet (the
  mixer's code in the page: 5's "nothing of the mixer of 4 is compiled into the browser
  build" was chosen for size).
- **Autoplay.** A browser lets a page make sound only after a gesture of the person's.
  The first `pointerdown` or `keydown` on the page is remembered (the click that takes
  the pointer, WEB.md 3.4, usually) and the graph is made at the next frame; a context
  found suspended is resumed every frame; cues before the context runs are counted and
  dropped (`dropped=` in the report).
- **Ramps are anchored.** `linearRampToValueAtTime` ramps from a parameter's previous
  event, which may be long past: every change first cancels what was scheduled and sets
  the present value at `now` (`move_param`), then ramps (a fade) or sets (a cue's gain
  and pan, the master).
- The `AnalyserNode` on the master is read once a second for the loudest RMS seen, for
  the report of 7 and for nothing else.

The web-sys features this adds (`AudioContext`, `BaseAudioContext`, `AudioContextState`,
`AudioBuffer`, `AudioBufferSourceNode`, `AudioScheduledSourceNode`, `AudioNode`,
`AudioParam`, `AudioDestinationNode`, `GainNode`, `StereoPannerNode`, `AnalyserNode`,
`EventTarget`) are bindings; the bytes they cost are in 11.

## 6. Deliberately absent

- Voice. Positional reverb, occlusion by walls (a sound through a wall is as loud as in the
  open), Doppler, HRTF, more than two channels. (Music is no longer absent: since
  2026-12-24 it is MUSIC.md's, a sequencer of its own on a bank of recorded notes, with
  voices, a volume and a budget line of its own.)
- Sound for abilities by name (every cast sounds alike; every swing; every hit): since
  2026-12-24 a row may name a sound set (2.1); the first kit's nine rows (the Sorceress's:
  Firebolt, Flame Burst, the Parry, Quickening, the Fireball, the Seal of Silence, Ember
  Flick, the staff's blow, the Kick) name theirs since AP6a, the second kit's fourteen (the
  Soldier's: the Sword's chain, the Thrust, the Shield Bash and the Shield Wall, Mighty
  Strike, Illusion Slash, Break Armor, the Fists and the Hook, the knife, the musket, the
  Carbine) theirs since AP6b, and every other row is heard alike by its verbs' sets as
  before.
- Blocks, for a guard whose row names no set: a hit that lands on a raised guard is heard as
  the hit it is, a blow all blocked not at all. A parry is. Since 2026-12-25 (AP6b) the zone's
  word says what a guard took (`absorbed`), and a guard whose row names a set (the Shield
  Wall) is heard by its `blocked` (3). A hit by a row heard by the verbs' sets on a body whose
  health the wire does not carry (a stranger, an enemy) is heard only as the stagger it
  causes; a row that names a set is heard on every body it strikes (3).
- Footsteps by surface, by armour, by speed; sounds of companions' orders; the stall, the
  tavern, coin; a sound for a block, a heal, a status landing.
- A replay plays silently in v1 (the viewer reads bodies the same way, and could; not
  done).
- Until 2027-01-02, sound files, a budget, a loader: the recorded sounds have them (2.3). Still
  absent: a recorded sound streamed or decoded while it plays, one of two channels, and
  recordings for what is no ability's (steps, landings, deaths, the screens).

## 7. Acceptance (`scripts/check-sound.sh`)

1. **The patches and the mixer, as tests**: every patch within bounds and pinned by hash;
   the mixer renders a cue at the right ear and ends it, plays a pitch faster, steals the
   quietest voice and never a loop, fades a loop in and out, clips softly, stops on
   `Quiet`, allocates nothing in ten thousand blocks, and prints its microseconds per
   block.
2. **The cues, as tests**: scripted streams of samples produce exactly the cues of 3
   (one swing per swing whatever the frames, a parry only when it met a blow, steps by
   stride in any walking state and never faster than one per 150 ms, a landing after a
   fall and not off a kerb, a hit per fall of health and not per pulse of a bleed, a
   projectile's launch and impact only when made and landed here, the own body's cues
   from its own actions and the zone's word, a crowd cut to the nearest eight, nothing
   across a clear).
3. **A session rendered to a file** (`--sound-dump FILE`, the frame clock driving the
   mixer at 22,050 Hz, no device needed; the client windowed on an Xvfb of the gate's own,
   on the software GPU): an offline walk (`--offline --script walk` from a
   start the gate names, on a line of the town a test holds clear: a second standing,
   five seconds running, a second standing, counted on the WAV's own clock since
   2026-12-23) whose WAV the gate reads in 100 ms windows
   (`scripts/dev/wav-windows.py`): standing (0.4–1.0 s, after the spawn's landing, and
   6.3–7.0 s) at least **60 dB under full scale**, the loudest window while running (1–6 s)
   no more than **35 dB under**, and the report line `sound: cues=N … steps=N` with steps
   ≥ 20, nothing dropped, the block cost within 8; then the arena with fifteen duelists
   (`--script fight`, 20 s, as the web gate does): by beat, since a row's set chooses the
   patch (review RA1's M3), strikes ≥ 1 (`b_strike`), staggers + hits + caught + hurts ≥ 1,
   bolts and areas let go ≥ 1 (`let_go`: a bolt or an area made or let go, by the rules that
   make them; a dash's `release` is not one, review RA3), nothing dropped, the loudest
   window no more than 35 dB under, and **the ceiling**: at full gain no momentary loudness
   over **-10 LUFS** and no true peak over **-1 dBTP** (ITU-R BS.1770-4, its K-weighting
   in libebur128's form at 22,050 Hz, 400 ms windows every 100 ms, four times oversampled
   for the peak: `sound::loudness`, the dump read by `the_dump_holds_the_ceiling`; since
   2026-12-25, review T5 and the architect's answer 2: the tester's fight of sixteen read
   -4.5 LUFS and +0.4 dBTP before the cures, and -9.5 and -0.9 on the cured first kit, the
   soft clip driven 3.6 times over, its loudest voices a death, the own hurt and `burst`).
   It is kept by levels and the soft clip, measured on the tester's fights rendered again
   from their traces (`the_fight_s_ceiling_by_hand`) and on the gate's own: a death and the
   own hurt at 0.7, today's `cast` at 0.8 and `burst` at 0.7 (the verbs' sets), the master at
   full volume 0.8 before the soft clip (`FULL`; the volume's square times it below), and the
   soft clip bending a sum toward 0.86 of full scale, -1.3 dBFS, never reached (`CLIP`, where
   it was 1). The tester's six fights (A and B on the first tip, on the cured tip, on `main`)
   read no momentary loudness over -12.2 LUFS and no true peak over -1.8 dBTP; the gate's own
   fight, two runs, -12.7 and -14.2 LUFS, -1.5 and -2.7 dBTP (before the clip's ceiling the
   gate's fight read -0.67 dBTP once, a stack of staggers: its fifteen duelists are presets,
   random, and louder than the tester's at the listener, its client's own `cast` and `burst`
   at full gain). Rejected: the master alone (0.85: -10.6 LUFS and -1.1 dBTP on the tester's
   fights, not the gate's); levels alone without the clip's ceiling (the gate's fight failed
   the true peak in two of four runs).
4. **Both browser builds** in headless Chromium: the same fight with a click on the canvas
   three seconds in (which both takes the pointer and allows the sound), the page's
   `GM-DONE` line carrying `sound: …`: `context=running`, `started ≥ 1`, strikes ≥ 1, no
   more than half the cues stolen, and `patches=` equal to the native run's hash.
5. **The sizes**: what the phase added to the WebGPU wasm and to the native client, against
   8 (the client built alone, as the size baseline is).
6. **Which sound is which, and when** (2026-12-24, FEEL.md 8): `--sound-trace FILE` beside
   `--sound-dump` names every voice the mixer starts, the rule that made it, its patch,
   pitch, gain, whose it is and where, at the frame that made it and at the sample of the
   WAV it begins on (CLIENT.md 9.1); a burst's table gives each picture's frame and sample,
   so a sound is traced to the frame that shows it without reading the WAV for onsets. The
   gate traces its own fight and renders the trace again through the mixer: it must be the
   dump to the bit (`the_trace_renders_its_dump_again`, since 2026-12-24: review RA1, R4). A
   recorded take is named by its sound and its number in the bank, `fire_hit#12` (since
   2027-01-02), and a dump's run decodes the bank before its first frame, so that what it
   holds does not hang on the machine's load. Since
   2026-12-25 the air has two lines of its own (3.3): `air`, a thing's one-shot (its patch,
   pitch and gains, the thing, where it stands), and four times a second `air-at`, where the
   listener stands (the kinds and their weights there in the patch's column, the yaw in the
   pitch's, the air voices in use in the id's); a dump without the air (the gate's) has none,
   and the trace of one that keeps it (`GM_DUMP_AIR=1`) is not rendered again (the air's
   voices are not in it). Nor is the music's: since 2026-12-26 the gate runs its walk and its
   fight with a settings file of its own that says `no_music = true`, because the own body's
   death plays the music's sting (MUSIC.md 9) and a run in which the gate's body died (at
   18.9 s of its 20) failed the check on the sting's `music` lines; the check now says so
   when it meets a `music` or an air's line. So the gate's ceiling is the cues' alone: what a
   fight peaks at with the music and the air in the sum is under the same soft clip, and not
   measured by the gate.
   The report line has `air_cues=` (one-shots started), `air_held_back=` (not started for want
   of free voices) and `air_voices_most=`.

## 8. Budgets (budgets.toml `[sound]`)

| Budget | Value | Why |
|---|---|---|
| bytes of WebGPU wasm this phase adds | 40 KiB | of the 71,334 left (1); the measured delta is in 11 |
| bytes of the native binary this phase adds | 300 KiB | `cpal` with ALSA, and the mixer |
| rendered patches a native client holds, 16 bits a sample (since 2026-12-24; a browser holds the floats, twice it: 1,516,588 bytes since 2026-12-25, beside the line) | 2 MiB | 2 (758,294 bytes since 2026-12-25, the air's thirteen 475,948 of it) |
| the bank of recorded sounds (2.3; since 2027-01-02) | 4 MiB | 1,951,590 bytes; about twice its 37 sounds is all the abilities' beats |
| the same decoded, as a native client holds it, 16 bits a sample (a browser holds floats, twice it) | 40 MiB | 18,357,120 bytes |
| microseconds per 512-frame block, 32 voices, release | 200 | a block is 11.6 ms at 44.1 kHz; the callback must be a small part of it on the integrated machine |
| cues started in one frame | 8 | 3 |
| voices | 32 | 4 and 5 |
| air voices, beside the 32 (since 2026-12-25) | 16 | 3.3, 4: the bed at most 11, things the rest |

## 9. Proposed numbers and open decisions

Proposed (the director confirms): 22,050 Hz; the patches of 2, their lengths, pitches and
levels; 64 units a step, 150 ms between steps; 48 units or 0.15 s for a landing; 0.25 s
for a parry that landed; 0.3 s between hits of one body; 96 units off the line and 1,500
behind for a launch, 48 of a body for an impact; 256 units of reference distance and 2,048 of hearing; eight cues
a frame; 32 voices; volume 70 by default; the loops per map.

Decided (2026-12-24, FEEL.md 4 and 9): **sounds become content as sound sets** (2.1), an
ability's row naming its set and a row without one heard by its verbs' sets; the patches
stay code, few and shared, a family by kind. Rejected: a patch of its own for every ability
(5.1 MB against the 2 MiB line, FEEL.md 9's owner question 1); sound as files (principle 2);
the set chosen in code by an ability's key (it is what the table is for). A creature's own
set (a Warden's maul) is a row's `sound` like any ability's.

Decided (2027-01-02, the director: "doesn't need to sound like 90s, it just needs to be as
fast as it was there"): **the abilities may have recorded sounds** (2.3), which lifts the
"sound as files" rejected above for them. Proposed with it, for his ear: which takes play
(`samples.toml`), and every `sample`'s gain and pitch in `sounds.toml`, set so that a beat is
about as loud as the patch in its place.

Decided (2026-12-24, the architect under the director's delegation): **music** is a
different thing with a different budget, and has its own contract, MUSIC.md: a sequencer
playing streams of notes on a bank of recorded single notes, its own 32 voices, its own
volume, its own budget line (`[sound] max_music_bank_bytes`). It is mixed into this
mixer's sum before the master and the soft clip (MUSIC.md 10).

Open: **footsteps by surface** (the map knows its
textures); **whether a replay should sound**; **whether a stranger's hit should be heard** (it would need the zone
to say so: a flag on the snapshot, bytes on the wire for a sound, against principle 3);
**the callback's priority** (it runs at the priority `cpal`'s thread has; one underrun
in seven seconds was seen on the loaded development machine with the callback costing
39 µs of a 21 ms period (11): a realtime priority needs `rtkit` over D-Bus or an
`RLIMIT_RTPRIO`, and v1 asks for neither).

## 10. Review log

### 10.1 Design review by an independent agent (2026-10-03, before the code)

25 findings (3 High, 12 Medium, 10 Low); the list itself was not kept. The three High
ones, all accepted and built: cues are read from **each entity's sample stream**, once
per sample in tick order (the draft read the frame's picture, which misses a state
between two snapshots of one frame and reads a frame drawn twice twice); a **hit is a
fall of a health the wire carries** and a stagger is its own cue (the draft called every
`STAGGER` a hit); the **own body's swings and casts come from its predicted actions**
(the zone's word is a round trip late), its staggers, death and hurt from the zone. Of
the rest, acted on: the listener is the own body, not the camera (3.1); no blip or chime
for an ignored name's line or asking; the gate's thresholds come from a measured dump
(the walk's steps are at −26 to −28 dB per 100 ms window, standing is digital silence);
the `[sound]` budgets (8).

### 10.2 Design review by Gemini 3.1 Pro (2026-10-03, over this document as built)

8 findings.

1. High, *a reconciliation's replay would re-count steps and landings*: **as designed**.
   The own travel is measured across `local_tick` alone (one new tick each); a
   reconciliation's replay (`ClientState::replay_from`) writes its actions into a sink of
   its own, never into `actions`. The wording of 3 says so now.
2. High, *the `AudioContext` must be made or resumed on the gesture's own call stack
   (Safari), not at the next frame*: **accepted**. The `pointerdown`/`keydown` handler
   makes and resumes the context; the frame builds the graph on it (5).
3. Medium, *LLVM fuses `a * b + c` into an FMA natively and not on wasm32, so the
   hashes differ*: **rejected, with a check**. Rust does not contract floating-point
   operations (an FMA is only ever `mul_add`, written out), and wasm32 has no FMA. The
   claim is measured rather than argued: the gate compares the browser's hash of every
   patch with the native build's (7.4), and they agree (11).
4. Medium, *a lost `WINDUP` snapshot silences the swing*: **accepted**. A swing is heard
   as anything becomes `SWING`, and as `WINDUP` becomes `RECOVER` (3).
5. Medium, *`AudioParam.value` mid-ramp is the base value, so the anchor pops; use
   `cancelAndHoldAtTime`*: **rejected**. The getter returns the computed value, automation
   included, in the current specification and in Chromium, Firefox and Safari;
   `cancelAndHoldAtTime` has no binding in web-sys 0.3.106; and the only ramps are the
   air's one-second fades at a change of map.
6. Medium, *stealing a voice mid-wave clicks*: **accepted**. The stolen voice's last
   output is carried on by the new voice and dies away with a 0.5 ms time constant
   (`Voice::declick`); a test steals at a tone's peak and finds no step (4).
7. Low, *the own body's projectile may be further than 160 units from its predicted
   body*: **accepted, and it went deeper**. The own body is not among the samples at all,
   so its bolts were never heard; and PROTOCOL.md 7.4's forward step puts every bolt's
   first sample its shooter's lag ahead of the muzzle (hundreds of units), so the first
   gate run heard 2 launches of 89 bolts. The rule is now the line of flight (3): the
   own body's bolts are the listener's; another's bolt was launched here when its owner's
   body is behind it on its line, within 96 units of the line and 1,500 back. 76 of 95
   bolts after (the rest came into sight without their owners).
8. Low, *a device that gives 480 frames must get 480, and the meter must scale*: **as
   designed** (the callback renders exactly the frames given, in blocks of its scratch;
   `Meter::per_512` scales); the wording of 4 says so.

Correct as designed, by the reviewer: the `try_lock` queue (a block's delay at worst),
linear interpolation (the aesthetic is the point).

### 10.3 Code review by Gemini 3.1 Pro (2026-10-03, over the module, the diff and the gate)

5 findings.

1. High, *a map's `gm_ambience` is never read when the zone's map is the one already
   loaded* (`switch_map` is not called then): **accepted**. The welcome reads the loaded
   map's worldspawn after setting the air by name (`ambience_of`); a map switched to says
   it as it is switched to, as before. (The reviewer also thought the welcome's `air()`
   overrode `switch_map`'s `air_named`: it does not; the switch runs the next frame.) No
   map carries the key yet.
2. Medium, *the own body's parry is timed by the frame, so a window whose words arrive
   together after a stall sounds as if it had landed*: **accepted**. `ClientState::
   own_anims` carries each word's server tick; the scene times by `tick × dt` (3). A test
   feeds twenty ticks of parrying in one frame and hears nothing.
3. Medium, *the `ended` closure is made before `start`, so a source that fails to start
   leaks its closure*: **accepted**; the closure is set after a start that succeeded
   (`ended` is an event, never fired inside `start`).
4. Low, *two buttons pressed in one frame click once*: **rejected**. One click a frame is
   the design (two at once would be one louder click); a person presses one button.
5. Low, *`Quiet` lets a loop still fading out finish its second*: **accepted**; the
   graph remembers its fading loops until they have stopped and `Quiet` stops them too.

### 10.4 Found by running it

- The gate's first fight heard **no impact** and leaked: `ClientState::prune` dropped a
  projectile's track in the same frame its removal became readable, before the sound read
  it; the sound now reads before the prune, and treats a track that vanished unread as
  removed (`Sound::feed`).
- `--headless` is the offline bench (120 frames, no scripts, no connection), not the
  loop: the gate runs the client windowed on an Xvfb of its own (as the screens gate
  does), on the software GPU.
- A kept gate directory held the previous run's `cert.der`; the bots read it before the
  new zone wrote its own and failed their handshake ("BadSignature") while the client,
  started later, got in. The gate clears what it keeps.

## 11. What was measured

**The first kit heard** (2026-12-25, AP6a: the stop of a voice, the cast's beats, the kit's
other beats, her sets; FEEL.md 9): the client built alone on main c957f651 and on the
package's tip, the machine loaded (load average 10 to 14, other agents' builds): the native
client **+26,848 bytes** (11,880,944), the WebGPU wasm **+13,163** raw (2,083,665; +3,694
packed, 695,062), the WebGL wasm **+12,854** raw (4,063,002; +3,850 packed, 1,260,438: 50,282
left under its 1,310,720). The manifest grows 1,690 bytes (17,999) with her twelve sets.

2026-10-03, the development machine (AMD Ryzen 7 4800U, Renoir iGPU, Arch Linux; other
sessions loading it), release builds, nothing estimated.

**Size.** WebGPU wasm **1,009,465 bytes** (345,287 packed): **+32,223** for the phase
(977,242 before); the megabyte has **39,111** left. WebGL2 wasm 3,003,328 (918,847 packed),
+30,829. The wasm-bindgen glue grew 6,267 bytes (110,616 for WebGPU). Native client
**9,611,600 bytes**, **+128,560** (`cpal` with ALSA, the mixer, the dump, the synthesis; the
baseline is updated; built together with the servers it is 9,593,624, their features
unified: the gate builds the client alone first). `kira`, measured before any of this, would have been +62,142 of wasm
and +155,880 native with no sound made (1). Of the phase's own wasm, two things were found
and removed with `twiggy`: a stable sort to pick the eight nearest cues (≈7.5 KB of sort
machinery, now a selection) and a second hash map of fed ticks (the scene keeps them).

**Synthesis.** 20 patches, **1,228,060 bytes** rendered in **32.2 ms** at start (release;
198 ms in a debug build). The browser's hash of all of them equals the native build's
(`0x66439a25e3d99f73`), in every gate run.

**The mixer.** 512-frame stereo block, 44.1 kHz, 31 voices and two loops: **91.5 µs**
(release, under the allocation assertion). In the client: the dump path at 22,050 Hz
**40–45 µs** per 512 frames in the walk, **68–91** in the fight with every voice busy; the
real device **24.8 µs mean / 119 max** (software GPU) and **39.1 / 110** (real GPU) per 512
frames at 48 kHz. Budget 200.

**The device.** ALSA through `cpal`: the analogue codec (card 1) opens at **48,000 Hz, f32,
2 channels**; it refuses 512 frames (dmix's period here is 1,024) and runs at its own.
Underruns: 5 in the first three seconds on the software GPU (the world's load on all 16
cores), **1 in 7 s on the real GPU** (a scheduling gap of more than 21 ms; the callback
itself costs 39 µs of it): the callback runs at a normal thread priority (9). ALSA's
`default` on this machine is the HDMI codec and fails to open (BUILDING.md): `ALSA_CARD=1`.

**What is heard.** The offline walk: **25 steps** in 5 s of running, the spawn's landing at
0.1–0.3 s, standing **digital silence** (0.4–1.0 s and 6.3–7.0 s), the loudest 100 ms
window while running at **−27 dB** (gate: −35). The arena with fifteen duelists, 20 s, by
script: 1,028–1,209 cues (steps 499–697, swings 15–44, casts 189–268, launches 74–98 of
87–123 bolts seen, impacts 70–108, deaths 20–30, lands 15–32, dashes 16–56, hurts 5–14,
staggers 0–3, parries 0–6), the loudest window at −8 to −19 dB, nothing dropped (the dump
has every voice). In the browser the same fight starts **836–1,324 cues** per build (those
before the gate's click at 3 s are counted and dropped: 114–190), steals a chain for 41–148
of them, and the context is `running`; the analyser's loudest RMS 0.076–0.156.

**Tests.** 88 in the client (23 of them the sound's).

**2026-12-24, the first two kits' patches** (FEEL.md 9's AP7a; another machine: AMD Ryzen 9
9950X, 32 threads, GTX 1070 Ti, other teams' jobs on it, the load beside each number). **37
patches, 758,626 bytes** held natively in 16 bits (1,517,252 as floats, what a browser
holds), rendered in 9.6 to 11.0 ms (five runs of the memory test, which builds `gm_model` at
opt-level 2; load 11) and 11.3 ms (release, load 27 to 33). Their hash, `0xe22d1cdc4c14eeba`,
is the native build's and both browser builds' (`check-sound.sh --browser`, load 17 to 12):
WebGPU started 661 cues and WebGL 749, none stolen; the native fight's block 22.0 µs mean a
512 frames, the walk's 13.3. Sizes, the native client built alone and the browser builds raw
and packed (brotli 11): from 681b6f0c (11,697,136; 1,968,201 and 656,436; 3,948,458 and
1,222,217) the package adds 5,168 bytes natively, 4,051 (2,114 packed) to WebGPU and 4,053
(2,620 packed) to WebGL; the seventeen's tables are 3,858 and 3,851 of it.

**2026-12-25, the air of a place** (package M3; the same machine, the load beside each
number). The forty-seven patches: **758,294 bytes** held natively (1,516,588 as floats),
rendered in 11.9 to 12.3 ms at start (release, three runs, load 1.8); the air's thirteen are
the composer's to the hash of their floats and of their 16 bits, and their loops' joins are
his to five digits (the package's log). **The block** (release, 44.1 kHz, 512 frames, every
one of the 32 game voices busy, load 1.6 to 2.5): 39.3 µs alone, 53.7 with 11 air voices,
60.2 with 16; with the music's valley, its choir and its round (up to 23 of its voices) 55.2,
69.9 with 11 air voices and 76.2 with 16: about 1.3 µs an air voice, against the 200 of 8.
**Heard by the game itself** (stage slot 34, muted, `--sound-dump` with `GM_DUMP_AIR=1`, "No
music" ticked so that the air is measured alone, load 15 to 70): the town's Square 60.8 s,
-25.9 LUFS (the forge 11 m off in it), the composer's model of the same place and walk -26.0,
their 100 ms level curves alike (r = 0.90); at the forge -25.5, by the Dungeon Road's
braziers -26.7; the dungeon's threshold 61.6 s, -27.6 against the model's -27.6 (r = 0.99);
the arena 64.7 s, -28.1 against -28.0 (r = 0.99). v1's three loops (the composer's model of
them, exact to their hashes) came round with their wave: the 100 ms level's strongest return
0.88 at 3.6 s and 0.79 at 1.13 s; the town's and the arena's air now have none, and the
dungeon's 0.94 at 2.0 s is the drone's own beat of 0.5 Hz, as v1's had under its wave. Every
file is outside the repository with its table.
