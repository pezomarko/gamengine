# Identity: how each kind of damage, each event and each status looks and sounds

Draft A2 of team Abilities, 2026-12-24, read against `main` at `01c8fb99`. Proposed, not decided.
It is the vocabulary the targets of `AUDIT.md` are written in: an ability's look and sound are
its damage kind's identity (below), told apart from its family by its verb, its weight and its
own clip. Written once, used everywhere: the effects, the sounds, the HUD's status chips and the
icons should all take their colour, shape and timbre from this page.

## 1. Rules

1. **Colour is never the only sign** (START.md 7.1). Every identity has a shape language and a
   motion of its own, and a timbre; colour is the third of three cues.
2. **Three tones per ink**: a light *core*, the *main* ink, a dark *edge*. A shape is drawn with
   its edge as a thin dark band or a slightly larger dark copy under it, its main fill, and its
   core at the hottest point (a bolt's head, a crescent's leading edge, a burst's centre). It
   then reads on light ground by its edge and on dark ground by its core (checked in 6).
   The effects are alpha-blended, not added (`render.rs` 1419: `BlendState::ALPHA_BLENDING`),
   so a dark edge really darkens what is behind it.
3. **The element (or the physical kind) colours the effect; the side moves to the rim's
   pattern.** Today the fill says whose a blow is (the own warm white, a friend blue, anybody
   else orange-red, `fx.rs` 357) and an area says harm or help (orange or green, `fx.rs` 612),
   which makes every foe's blow and every harmful area read as Fire (6). Target: the wedge, a
   telegraph and an area take the damage kind's colours; the side is the rim, drawn as the rings
   at the feet already are (`fx.rs` 1098): the own one whole line, an ally's dashed, a foe's
   double. A helpful area (no damage, only boons) takes *heal*.
4. **Heavy reads heavy**: `heavy = true`, a wind-up of 300 ms or more, or knockback 220 or more
   makes a blow heavy: a thicker rim, the heavy swing patch, the heavy hit layer, the hit-stop as
   authored and a camera impulse (setting to turn it off: A1's machinery).
5. **Timing is the server's.** Every beat below starts on a tick the zone already has: the
   wind-up's first tick, the strike or release tick, the hit, the status landing and ending. A
   look or a sound never hides or shortens a wind-up. What has no wind-up (a zero-time buff)
   gets a presentation gesture *after* its tick, cut by any new stance.
6. **Cheap**: unlit coloured triangles drawn each frame, no textures, nothing kept between
   frames but ages; patches synthesised at start (22,050 Hz, 32 voices). Section 7 is what this
   costs.

## 2. The nine identities

Colours are sRGB 0-255 (CIELAB L* in brackets for the main ink). "Parts" are `synth.rs` parts:
source, pitch Hz (sweep `->`), envelope attack/hold/decay ms, filter (LP low, BP band, HP high,
cutoff Hz `->` sweep), gain. Marked **(+offset)**: needs a start time per part, which the synth
lacks today (every part starts at 0; one field in `render_part`).

| Kind | Main / core / edge | Shape language | Motion | Timbre (source, envelope, register) |
|---|---|---|---|---|
| **Fire** | 240,105,25 (L 61) / 255,220,140 / 140,30,10 | tongues: narrow triangles apex up, jittered every frame; embers: small diamonds; a burst is a ring of tongues leaning out | rises; flickers at about 10 Hz; flares, then gutters | noise roar BP 300->1800 Hz, attack 20-40, decay 250-400; a whoomph sine 90->45 Hz under release and impact; crackle: HP 3 kHz noise ticks **(+offset)**; 45 Hz to 2 kHz, mostly noise |
| **Water** (frost) | 70,145,250 (L 60) / 215,240,255 / 20,50,140 | shards: long thin diamonds, six-fold; flat rings; a splash crown of spikes | snaps in within one frame, holds, then shatters outward and falls, or melts down; rings spread and slow | glassy: inharmonic sines 1.8-6 kHz, each its own fast decay (60-180); frost hiss HP 4->6 kHz noise; crack = HP 4 kHz click 5 ms + a 3.2 kHz partial 80 ms; 1.5-8 kHz, mostly tone |
| **Grass** | 60,205,115 (L 73) / 200,255,190 / 15,80,40 | branching lines that fork at 30-45 deg; thorns along a line; paired small leaves | grows out of the ground over 120-200 ms, sways at 1 Hz, withers back into it darkening | woody: a creak, saw 70-140 Hz, vibrato 6 Hz depth 0.08, LP 900; a rustle BP 1.5-4 kHz noise, attack 30; snaps: short noise clicks; impact thock sine 300->180 40 ms; 70 Hz to 4 kHz, tone and noise |
| **Electric** | 250,230,60 (L 90) / 255,255,225 / 120,80,220 | zigzags: segments with random kinks, re-rolled every 2-3 frames; forks; a jagged star at the hit | instant: full length in one frame; flickers on and off at 20 Hz; struck and gone in 60-150 ms; re-strikes | buzz: saw 55-110 Hz, vibrato 40 Hz depth 0.15, HP 200; crack: HP 3 kHz noise 8 ms; zap: sine 3000->250 Hz 50 ms; thunder: LP 250 noise, decay 600; 55 Hz to 8 kHz |
| **Ground** | 145,100,45 (L 46) / 235,200,140 / 55,35,15 | slabs: thick angular quads standing out of the floor; radial cracks as dark lines; chunky debris | heavy: up in 50 ms, holds, falls with gravity, settles with a small bounce; never flickers; shakes the camera | thump sine 55->35 Hz decay 400; rumble LP 300 noise decay 500; gravel BP 900 noise decay 120; hard attack, long tail; 35 Hz to 1.5 kHz |
| **Air** | 190,185,245 (L 77) / 245,245,255 / 70,60,130 | curling ribbons that spiral; streams of thin parallel lines along the wind; a swirl at the hit; shadow: dark violet wisps in the edge colour | flows: smooth sinusoidal sway; curls turn; soft in and out, never a hard edge; quick for darts | breath: noise BP sweeping 300->2500 Hz, attack 40-80, decay 200; a whistle sine 1.2-2.4 kHz, vibrato 5 Hz, low; shadow: an inhale, BP 600 noise, attack 150, cut off; 300 Hz to 3 kHz, noise |
| **Slash** | 235,242,250 (L 95) / 255,255,255 / 80,95,125 | crescents: a band thick in the middle and pointed at both ends (today's slash band); at the hit a diagonal cut line with sparks along it | sweeps its arc in the active ticks, the trail thins over 0.24 s | `slash_swing`: BP noise 700->4000 Hz, attack 5, decay 110; `slash_swing_heavy`: 400->2500 Hz, decay 180, a whoom sine 120->70 under it; `slash_hit`: HP 2.5 kHz noise 30 ms + steel partials 2.2 and 3.4 kHz decay 120, low + a thud sine 140->90 60 ms; `slash_hit_heavy`: the same an octave down, decay 250, with gravel |
| **Pierce** | 205,195,180 (L 79) / 255,248,230 / 110,85,60 | lines and points: a straight needle streak; the line of a thrust; a four-ray star at the puncture | straight and fast; stops dead; the struck body shudders once | `pierce_loose_bow`: saw 120->90 Hz decay 150 LP 1.5 kHz + BP 2 kHz whip 40 ms; `pierce_loose_crossbow`: LP 1.2 kHz clack 30 ms + sine 220->150 80 ms; `pierce_swing` (a thrust): BP 1.5->4 kHz 70 ms; `pierce_hit`: HP 1.5 kHz click 4 ms + sine 420->260 45 ms |
| **Blunt** | 158,144,130 (L 61) / 235,228,215 / 60,52,45 | rings and waves: a flat shock ring spreading on the floor or round the hit; short radial dust strokes; a dome flash | instant, then slowing (ease out); dust lingers 0.4 s and settles | swing: LP 600 noise + sine 90->60, 140 ms; hit: sine 110->55 decay 120 + LP 900 noise 60 ms; heavy hit: sine 70->35 decay 250 + gravel crunch; 35 Hz to 1.5 kHz |
| *Heal* (not a damage kind) | 180,250,180 (L 92) / 240,255,240 / 30,110,60 | rising motes: small diamonds drifting up; a soft ring rising from the feet | slow, upward, soft | two sines rising 660->990 Hz, attack 30, decay 400; a shimmer of very low HP noise |

Why these colours and not the obvious ones (all checked in 6): grass is a bluish green (hue
150) rather than leaf green, because leaf green, fire orange and ground ochre collapse into one
olive for a red-green colour-blind eye (CIEDE2000 3.7 to 7.9 today); ground is dark, so that it
is told from fire by lightness; electric is the aspect ring's yellow with the element picture's
violet as its edge (`icons/elem_electric.png` is violet-white, the ring yellow: both are kept);
air is a pale lavender so that it is no longer steel (today an air bolt and a steel bolt are
the same colour, 6). The physical kinds are deliberately one near-white family, told apart by
shape and sound first: a crescent, a needle, a ring.

## 3. Weight and verb inside a family

One identity, many abilities: an ability is told from its family by

- **verb**: bolt (a missile with its trail), blast (a cone or ring from the body), field (a
  lasting patch), strike (an arc), aura (a mark on a body);
- **weight**: size of the shapes (bolt radius and area radius are the row's own numbers), the
  patch pitched down for heavy (0.8) and up for light (1.2, a flick 1.35), the heavy layers;
- **its own clip** where the hold's clip would hide what it is (AUDIT.md's clip column);
- **its own extra**: Fireball's roar in flight, Illusion Slash's crescent in flight, Quake's
  growing cracks.

## 4. Events

| Event | Look | Sound |
|---|---|---|
| **Hit** | the damage kind's hit shape at `Hit.at` in its core colour (a cut line, a puncture star, a shock ring, or the element's burst), the body lit 0.14 s (exists), the number (exists); a hold of both bodies' poses for the arc's `hit_stop_ms` (30-40 ms, authored on every arc and read by nothing today); a flinch laid over (`hit` for light, the library's unused `Hit_Knockback` for heavy); a camera impulse for heavy blows given or taken | the kind's hit patch (heavy layer for heavy), at the strike tick for a blow, at the bolt's arrival for a bolt; for every body the zone tells of (`FromZone::Hit` reaches everyone since protocol v32), not only those whose health the wire carries |
| **Block** | a flash along the guard's arc at the blocker's front (a band of the block's arc, core white with a gold rim) and three or four sparks glancing sideways; the attacker's blade stops (hit-stop on the attacker only) | `block_shield` (a dull clonk: sines 180 and 470 Hz, decay 120, LP 1.2 kHz noise 40 ms) for a shield; `block_weapon` (a ting: sines 1.6 and 2.5 kHz, decay 150, a click) for a weapon or a focus |
| **Parry** | a white star of eight rays at the contact; 60 ms hold of both bodies; the attacker reels | `parry` as it is today (four inharmonic partials and a click): it is good, and it is the parry's alone |
| **Miss** | the blow's trail with no hit shape; a heavy weapon's follow-through plays its whole recovery; a bolt that misses ends in its kind's puff on the wall it meets | the swing patch alone, with a longer tail: a hit is the swing *plus* the hit layer, so the absence is heard; a bolt's world impact in its kind's timbre, quieter than on a body |
| **Heal** | heal motes rising from the feet, a soft ring rising to the chest; the green number (exists) | `heal_land`; a soft shimmer at each Regen pulse, quiet |

## 5. The twenty statuses

What a body shows while the status holds (drawn for every body whose status mask the wire
carries: `EntityState.status`, already on every snapshot), and what is heard when it lands and
when it ends. An end is silent by design where nothing about it changes a choice. Statuses of an
element take the element's identity (GEAR.md 6: fire burns, water chills, electric shocks, grass
weakens, ground slows, air exposes). Today four statuses tint a body (`avatars.rs` 588: stagger
and root darken, taunt flushes red, haste brightens, one at a time); the others show nothing on
the body.

| Status | Seen on the body | Heard when it lands | Heard when it ends |
|---|---|---|---|
| Slow | dark umber clods at the feet, a short heavy dust trail behind a moving body (ground edge colour) | `ground_tick` (gravel) | nothing: the stride coming back says it |
| Haste | today's brightening kept; thin pale streaks trailing a moving body (air core) | `boon_land` pitched up | `boon_end` |
| Root | binding at the feet: grass thorns from a vine, ice shards from a Freeze; the darkening of today is dropped (it is stagger's) | `grass_impact`, soft (a Freeze has its own) | a short snap |
| Bleed | dark red drops (150,15,20) falling from the body at each pulse; a red glint at the wound | a wet tear: BP 1.2 kHz noise 60 ms | nothing |
| Burn | three to five fire tongues licking up at the shoulders and feet; the body's tint warmed | `fire_release`, small | a hiss out (HP noise falling, 200 ms) |
| Chill | a crust of frost shards at the feet, one ring a stack; the body's tint cooled (x0.85, 0.95, 1.1) | `water_tick` | nothing; at three stacks Freeze: an ice prism of six shards round the body for its 1 s (`water_impact`), ending in `freeze_shatter` |
| Shock | lightning crawling over the body for 0.3 s (shown longer than its one tick); a jagged star over the head | `electric_tick` | nothing (one tick) |
| Silence | a broken ring over the head with a stroke through it (60,55,80); a cast attempted under it fizzles at the hands in a grey puff | `silence_land` (a low sine with its top cut, a hand over a bell) | a small chime: the voice back |
| Stagger | the reel (procedural, with `hit` laid over; `Hit_Knockback` for a heavy cause); three sparks circling over the head for its time | `stagger` as today | nothing |
| Fortify | stone: the body's tint toward stone grey, six small slabs circling at the waist (ground shapes, stone colour) | a stony settle: `ground_release`, soft | a crumble: gravel trickle (`ground_tick`) |
| Weaken | wilting thorny tendrils round the wrists and the weapon hand (grass); the body's colours a little drained | a falling creak (`grass_charge` pitched down, short) | nothing |
| Expose | a cracked ring at chest height in air's edge violet (the armour's outline broken), shards falling slowly | a glassy crack (`air_tick`) | a short rising chime: the armour back |
| Regen | heal motes rising from the feet at every pulse | `heal_land` | nothing |
| Stealth | a body cannot be drawn see-through (MODELS.md 9: alpha is a cutout, never a blend): darkened to a shadow (x0.35) with violet wisps round its outline; the own body the same and a violet edge on the screen | `stealth_in` (the shadow inhale) | `stealth_out` and a puff of wisps where it stands |
| Knockdown | lying (a keyed fall, today the procedural DOWN pose), a dust ring where it falls, then a get-up timed to the end (the library's unused `LayToIdle`) | `knockdown_thud` | `get_up` |
| Launched | thrown up (the zone moves it), limbs loose (a keyed pose), a dust ring where it lands | `air_release` (thrown) | `knockdown_thud`, then `get_up` |
| Taunt | today's red flush kept; a red chevron over the head pointing at the taunter, and a thin red line to the taunter for the first 0.5 s | `taunt_land` (a short low horn: saw 90 Hz, vibrato 6 Hz, 200 ms) | nothing |
| Fury | a crimson (200,30,40) jagged aura at the shoulders pulsing at 1.5 Hz; no tint (the red flush is taunt's) | `fury_land` (a heartbeat thump and a low roar) | `boon_end` pitched down |
| Cleanse (instant) | a heal ring sweeping up the body in 0.3 s; the harmful marks pop off | `heal_land` pitched up | (instant) |
| Dispel (instant) | a violet-grey ring falling down the body in 0.3 s; the boons' marks shatter | a falling glassy pop (inharmonic sines sweeping down) | (instant) |

Cleanse and Dispel are never stored and never on the wire (`status.rs` 146): the client sees
them only as the marks that vanish, or by the acting ability of the caster. Shock is stored for
one tick; its mask bit may never reach a snapshot at a town's 20 Hz. Both are A1's to confirm.

## 6. The check

Script: `identity_check.py` beside this page (`python3 -I identity_check.py identity.toml`),
output in `identity_check.txt`. CIEDE2000 between the main inks under normal vision and three
simulated colour-vision deficiencies (Machado, Oliveira and Fernandes 2009, severity 1, in linear
sRGB), and between each ink's three tones and the game's own grounds and skies: the mean colour
of the floor tiles (`assets/textures/src/*.png`, lit x1.15 and shaded x0.55), the worldspawn
skies and fogs of the town, the arena and the title (`assets/maps/src/*.map`), the dungeon's
floor dimmed, the Antechamber's haze (14,30,12) and the Warden's red light.
As a scale: 20 and over is told apart at a glance, 10 to 20 side by side, under 5 is one colour.

| | Normal | Protanopia | Deuteranopia | Tritanopia |
|---|---|---|---|---|
| The six elements, closest pair, proposed | 21.4 fire/ground | 11.7 fire/ground | 12.7 fire/grass | 14.9 water/grass |
| All ten inks, closest pair, proposed | 14.6 grass/heal, pierce/blunt | 11.7 fire/ground | 11.6 pierce/heal | 10.4 electric/pierce |
| Today's inks (ring colours, steel, sides, harm, help, bolt) | 6.0 fire/harm | 0.1 air/steel | 1.5 air/steel | 2.7 fire/foe |
| Today, the six elements alone | 22.9 fire/ground | 10.7 grass/electric | 6.8 fire/grass | 16.4 water/grass |

Against the backgrounds every proposed ink has a tone at least 25.5 from every ground and sky
(weakest: pierce on lit cobbles, by its edge). The main inks alone are weak in four places, which
is what the three tones are for: blunt on the town's earth (3), pierce on the town's fog (9),
water on the town's zenith (13), ground on lit earth (18).
Pairs that fall to 10-13 under a deficiency are told apart by shape and motion: fire's rising
tongues against ground's slabs and cracks, grass's branches against fire's tongues, a crescent,
a needle and a ring.

What the check is not: a screen. Captures of the real client at 1920x1080 under the town's sun,
in the dungeon and at dusk judge it (COMMON.md 4); this page only shows the numbers do not
forbid it.

## 7. What it costs, and what it needs

- **Sound memory**: the patches named here and in AUDIT.md are 56 new ones (listed with their
  lengths in `patch_budget.py`): 13.8 s rendered, 1,219,796 bytes as f32; with today's twenty
  (1,228,060 bytes, SOUND.md 2) 2,447,856 bytes, **117 % of `max_patch_bytes` 2,097,152**. Either
  the cap rises to 3 MiB, or patches render to 16-bit (all of them 1,223,928 bytes), or the list
  is trimmed: A1's study (2.5) estimates a family set of about 35 patches at about 0.61 MB, which
  fits the cap; the status and event sounds here are the first to share patches (one boon chime
  pitched per boon, one bane tick per element). And SOUND.md 1's "twenty patches" principle goes.
  Josip's to decide. Estimated, not measured.
- **Voices**: 32 stay. A cast's charge is a one-shot as long as the longest cast (about 350 ms),
  started at the cast's first tick; a cast cut short leaves its tail unless the mixer learns to
  stop one voice (it has `Cue`, `Loop`, `Master`, `Quiet`: no stop of a voice).
- **Synth**: everything above is today's parts but crackles and rhythmic ticks, which want a
  start time per part.
- **Effects**: per frame a cast glow is 2 glints, a bolt with its trail 20 to 60 triangles, a
  true-shape cone or ring 40 to 100, a status mark 8 to 40 a body. The frame cost is A1's to
  measure on the integrated and the software GPU.
- **Nothing on the wire** for what is drawn and heard of a body: its stance, its acting ability
  while a script runs (not with a dash, a guard or a parry) and its status mask are on every
  snapshot. What is missing (a stranger's hit has no damage kind:
  `FromZone::Hit` carries attacker, target, amount, absorbed and where; another's bolt and area
  carry their owner's kit slot, which a client cannot read for a kit it does not have) can be
  inferred from the attacker's acting ability at the moment, or carried in a byte. A1's to weigh.

## 8. The palette as data

```toml
# identity.toml: [identity.<kind>] main/core/edge, sRGB 0-255 (identity_check.py reads it)
fire     = { main = [240, 105, 25],  core = [255, 220, 140], edge = [140, 30, 10] }
water    = { main = [70, 145, 250],  core = [215, 240, 255], edge = [20, 50, 140] }
grass    = { main = [60, 205, 115],  core = [200, 255, 190], edge = [15, 80, 40] }
electric = { main = [250, 230, 60],  core = [255, 255, 225], edge = [120, 80, 220] }
ground   = { main = [145, 100, 45],  core = [235, 200, 140], edge = [55, 35, 15] }
air      = { main = [190, 185, 245], core = [245, 245, 255], edge = [70, 60, 130] }
slash    = { main = [235, 242, 250], core = [255, 255, 255], edge = [80, 95, 125] }
pierce   = { main = [205, 195, 180], core = [255, 248, 230], edge = [110, 85, 60] }
blunt    = { main = [158, 144, 130], core = [235, 228, 215], edge = [60, 52, 45] }
heal     = { main = [180, 250, 180], core = [240, 255, 240], edge = [30, 110, 60] }
# status colours of no element: blood [150, 15, 20], fury [200, 30, 40], silence and dispel [60, 55, 80]
```
