# The Sorceress's kit, beat by beat: a specification to build from

Draft A4 of team Abilities (designer seat), 2026-12-24, written by the second agent on the
package after the machine went down at 16:54; the first agent's data files and checks were
rerun, checked against the code and kept where they hold (0.2). Read against the abilities
worktree `the checkout-abilities` on `skills/standard` at `f6ceeed1`
(seven commits over `origin/main` `7222bbef`; its contract `docs/FEEL.md` v0) and `main` at
`01c8fb99`. Nothing in either checkout was changed, built or run. Proposed, not decided:
what needs a decision is listed in part 6 and in the report.

The kit is the Sorceress's with her starter staff and Fire (KITS.md 2): Firebolt, Flame Burst,
Parry, Quickening, Fireball, Seal of Silence, Ember Flick (her empty hands) and the staff's
plain blow, with the three statuses they leave: Burning, Silenced, Quickened.

| Part | What |
|---|---|
| 0 | Conventions: space, time, anchors, inks, primitives, distance, sound; what applying the identity corrected |
| 1 | Each ability beat by beat, on its time line at 64 Hz and 20 Hz |
| 2 | The telegraphs: the cone, the Fireball's footprint, the Seal's circle; own, ally and foe |
| 3 | The new patches, in the synthesiser's own terms, and their bytes |
| 4 | First Person and Classic |
| 5 | The reel: the shot list, the reel's script, the kit's sound file |
| 6 | What it needs that does not exist, each with the cheapest way to do without it |
| 7 | The check of this design: colours, triangles, voices |

Data beside it, in `drafts/abilities/sorceress/` (every number in this page that is not the
rows' own comes from one of these, and each check says the command that made its `.txt`):

| File | What it holds |
|---|---|
| `recipes.toml` | every beat's effect as primitives: anchors, sizes, inks, curves, triangles |
| `sound_sets.toml` | every beat's sound: patch, pitch, gain, layer, start and stop |
| `patches.toml` | the nine new patches in the synthesiser's terms (the first agent's, kept) |
| `clips.toml` | the `[[clip]]` and `[[play]]` rows the kit adds to `anims.toml` |
| `kit_wav.toml` | the kit's sound file, cue by cue, in order |
| `reel.ui`, `reel-action.ui`, `reel-fps.ui`, `reel.conf` | the reel's scripts (Classic, then what differs in Action and First Person) and what an operator does before each |
| `identity_kit.toml`, `inks_linear.txt` | the kit's inks, the measured grounds, the inks as a vertex takes them |
| `timeline.py` / `.txt` | every tick of the kit at 64 and 20 Hz, from `abilities.toml` itself |
| `staff_points.py` / `.txt` | where the staff's head, tip and foot are, from its `.glb` and its `fit` |
| `fk_check.py` / `.txt` | the clips' poses by forward kinematics (the first agent's, rerun) |
| `pose_seal.py` / `.txt` | the search for a Seal gesture of its own (not taken: 1.6) |
| `cone_check.py` / `.txt` | where Flame Burst truly catches a body, at each pitch |
| `grounds.py` / `.txt` | the grounds and skies measured on captures of the real client |
| `colour_check2.py` / `.txt` | the kit's layers over those grounds, in linear light, four visions |
| `telegraph_check2.py` / `.txt` | whether the rims' patterns read, through each camera, at 10, 30, 60 m |
| `synth_check.py` / `.txt` | the new patches rendered by a port of the synthesiser, measured, and the mock sound file |
| `patch_budget2.py` / `.txt` | today's twenty patches sized from `synth.rs` itself, and the kit's nine |
| `crackle_fallback.txt` | the fire patches without their late parts (a synthesiser without `start`) |
| `mock_levels.py` / `.txt` | the loudness of each beat in the mock sound file |
| `fp_check.py` / `.txt` | where First Person draws the staff's head and where her bolt begins |
| `kit_pairs.txt` | the kit's inks against each other, in four visions |
| `fx_budget2.py` / `.txt` | triangles of every recipe, and of a fight of sixteen bodies |
| `voices2.py` / `.txt` | the kit's sounds against 32 voices and 8 cues a frame |

The first agent's `colour_check.py`, `telegraph_check.py`, `fx_budget.py` and `voices.py` are
left as they were, with their outputs: 0.2 says why each was replaced.

## 0. Conventions

### 0.1 What this is

A coder builds each package of the kit (sound sets, effect recipes, telegraphs, hit-stop,
status marks, clips) from this page without deciding anything about look, sound or motion:
every size, colour, time, pitch and pose is here or in the data beside it. What a coder still
decides is how to write it (the interpreter, the types), never what it shows.

Timing is the server's (FEEL.md 1, START.md 1): every beat starts on a tick the zone already
has; nothing here hides, shortens or lengthens a cast or a wind-up. Combat numbers are the
rows' (`assets/content/abilities.toml`), quoted, never changed.

### 0.2 What was kept from the first agent, and what was changed

Every check it left was rerun on this machine (`python3 -I <check>.py ... > <out>`, outputs
diffed against its saved `.txt`): all seven reproduce (the synth check's output differs only
in the folder it names), and its fourteen WAVs are the same bytes. Then each was checked
against the code:

- **Kept as they are**: `patches.toml` (nine patches), `synth_check.py` (its port follows
  `synth.rs` `render` and `render_part` line by line; the one addition, a part's `start`, is a
  change the synthesiser needs, 6), `fk_check.py` (the rest pivots match `gm-model`
  `rig::rest_pivots`, the pose notation and easing match `scripts/art/clips.py`), its five clip
  rows (1, `clips.toml`), its staff anchors (verified from the `.glb`: `staff_points.txt`; the
  head 1.1 u from the first agent's, inside the 6.5 u head), the silence and parry inks.
- **Kept as models, redone with this design's numbers**: `telegraph_check.py` (its cameras
  match `third_person_camera` and `orbit_camera`; its finding that a 2 u floor line is under
  a pixel at the far edge holds and is why the rims stand: 0.9, 2.4), `fx_budget.py` (its counts
  were of the first design; `fx_budget2.py` counts this one, and drops its assumption of a
  15-degree segment, which `fx.rs` does not have), `voices.py` (`voices2.py`).
- **Replaced**: `colour_check.py` blended in encoded sRGB against texture means. The frame is
  an sRGB surface, so effects blend in linear light, and the vertex colour is linear (0.4);
  `colour_check2.py` blends in linear light over grounds measured on captures (`grounds.txt`).
  Its "yard" was sand (227, 194, 163, a texture estimate); the yard under the dummies is
  flagstones drawn (131, 112, 96), where the cone's filled part reads 14.4 (normal vision); the
  trouble is the warm sands of the rings and the arena (7.1).
- **Corrected in the drafts**: the staff's script is 34 ticks at 64 Hz, not 33 (AUDIT.md
  summed the milliseconds; the code sums the ticks: `timeline.txt`).

### 0.3 Space, time and anchors

Units: 32 u = 1 m. A body's frame: +X forward, +Y left, +Z up, origin on the floor between the
feet (MODELS.md 2). Her capsule is the caster's, 13 u by 56 u; her eye is 46 u over her feet.

Ticks: 64 Hz in a fight zone (the arena, the dungeon), 20 Hz in the town, where the practice
ground is. Milliseconds round up to ticks. `S` is the press tick: a cast is in its CAST stance
for ticks `S` to `S+n-1` and releases on `S+n`, the tick its script ends (`timeline.txt`). A
beat's look and sound start on the frame whose tick reaches the beat's tick (FEEL.md 3: the
render tick for another body, the predicted tick for one's own). Within a beat, progress is
time since its tick in seconds; `u` is the cast's progress, 0 at its first tick and 1 at its
release.

Anchors, where an effect is placed (each read every frame from the pose the body is drawn in):

| Anchor | Where | How the client knows it |
|---|---|---|
| `HEAD` | the staff's head, (24, −8, 0) in the prop's space: 24 u past the grip along the staff | `prop_attach` (avatars.rs 656-664) times that point; `staff_points.txt` |
| `TIP` | the staff's far end, (28.7, −10.5, 0) in the prop's space | the same |
| `PALM_L`, `PALM_R` | a palm: the `prop_l` / `prop_r` pivot as posed | the skin of the pose (fk_check.py `points`) |
| `SPAWN` | where her bolts begin: the eye plus 16 forward, 4 right, 2 down in her yaw frame, (16, −4, 44) from her feet | `resolve_origin` (zone.rs 2526), as `own_launches` does |
| `FEET`, `CHEST`, `OVER` | her feet; 32 u up (fx.rs `chest_of`); 66 u up (over the head) | the body |
| `AIM` | where an aimed area will land: the Seal (2.3), the Fireball's footprint (2.2) | a client twin of `Zone::aim_point`; the bolt's line traced |
| `IMPACT` | where a bolt ended | the drawn bolt's end (own), the zone's bolt's last place (others) |
| `HIT` | where a blow landed | `Hit.at` of the zone's word |

A pose that is not drawn (a body out of the model cache's reach) falls back to the anchors at
the strike moment in the body's yaw frame: `HEAD` = `SPAWN` = (16, −4, 44), `PALM_L` =
(25, 6, 46).

### 0.4 Inks, and the one rule for writing them

Every colour in this page is the identity's (IDENTITY.md 2, 8), in sRGB 0-255, in three
tones: **C** the core (light, the hottest point), **M** the main ink, **E** the edge (dark).
Alpha is coverage, 0 to 1, and is not converted.

**The rule: convert an ink to linear once, before it is written to a vertex.** The frame is
an sRGB surface (the client asks for an `is_srgb()` format, `app/window.rs` 125; T2's trial
log: `surface 1920x1080 Bgra8UnormSrgb`), so the effects' shader writes linear light and the
blend happens in linear light. Today's colours in `fx.rs` and `ASPECT_COLOURS` are written as
if they were sRGB, and are drawn paler: the own Firebolt's head vertex is (1.0, 0.71, 0.55)
and draws (254, 218, 194) in T2's frame `captures/sorceress-before/trial/t-04.png`, which is
that vertex taken as linear (255, 219, 196); as sRGB it would have been (243, 174, 136). That
is why today's fire bolt is a pale peach streak. `render.rs` has the conversion (`linear`).

| Ink | Tone | sRGB | Linear (the vertex) | Used for |
|---|---|---|---|---|
| fire | C / M / E | 255,220,140 / 240,105,25 / 140,30,10 | 1.0,0.716,0.262 / 0.871,0.141,0.010 / 0.262,0.013,0.003 | every fire beat, Burning |
| blunt | C / M / E | 235,228,215 / 158,144,130 / 60,52,45 | 0.831,0.776,0.680 / 0.342,0.279,0.223 / 0.045,0.034,0.026 | the staff's blow, the Seal's damage |
| silence | C / M / E | 215,205,245 / 125,110,170 / 45,40,65 | 0.680,0.611,0.913 / 0.205,0.156,0.402 / 0.026,0.021,0.053 | the Seal, Silenced |
| parry | C / M / E | 255,255,255 / 255,246,220 / 120,96,60 | 1,1,1 / 1.0,0.922,0.716 / 0.188,0.117,0.045 | the guard band, the star |
| air | C / M / E | 245,245,255 / 190,185,245 / 70,60,130 | 0.913,0.913,1.0 / 0.515,0.485,0.913 / 0.061,0.045,0.223 | Quickening, Quickened |
| slash | C / M / E | 255,255,255 / 235,242,250 / 80,95,125 | 1,1,1 / 0.831,0.888,0.956 / 0.080,0.114,0.205 | the riposte |
| scorch | M | 50,20,10 | 0.032,0.007,0.003 | a mark where fire landed |
| smoke | C | 160,155,150 | 0.352,0.328,0.305 | a fire put out |

(`inks_linear.txt` has every tone to four places.) The silence and parry inks are the first
agent's: the Seal does 5 blunt damage only as a token, and its point is Silence, so it takes
the status's ink, not its damage kind's (0.9).

### 0.5 Primitives

What `fx.rs` has (`FxMesh`), and the triangles each costs; segments are `SEGMENT_DEG` = 7.5°:

| Primitive | Shape | Triangles |
|---|---|---|
| `glint(at, r, colour)` | a diamond facing the eye, the colour at its centre fading to nothing at its points: a soft glow | 4 |
| `streak(tail, head, half_width, tail_colour, head_colour)` | a ribbon facing the eye | 2 |
| `sector(centre, angles, radii, inner, outer)` | a flat piece of ring on the floor | 2 a segment |
| `band_with(centre, angles, r, (z0, z1), ink)` | a band standing on an arc | 2 a segment |
| `line(a, b, width, colour)` | a strip on the floor | 2 |
| `wall(centre, r, height, bottom, top)` | a cylinder's wall, 24 segments | 48 |
| `disc(at, normal, r, colour)` | a mark on a surface, two-sided | 20 |

New, needed by fire (6): **`tongue(base, tip, half_width, eye, base_colour, tip_colour)`**: one
triangle whose base (two points `half_width` either side of `base`, across the line from the
eye) is `base_colour` and whose apex at `tip` is `tip_colour`: a flame. A tongue is drawn
twice: first its **dark copy** (the same triangle 1.25 times as large about its base's middle,
in E at the stated alpha), then itself (base C, tip M with the tip's alpha): **2 triangles**. A
recipe's triangles are drawn in its stated order (one draw call, no sorting: what is drawn
later lies over what was drawn before).

A **straight standing band** (the cone's sides) is one quad a stripe: 2 triangles. A
**billboard ring** (the Silenced mark) is `n` streaks round a centre in the plane facing the
eye: 2n.

### 0.6 Curves

| Name | Value over its span, t from 0 to 1 |
|---|---|
| `lin` | t |
| `in` | t² (slow, then fast) |
| `out` | 1 − (1 − t)² (fast, then slow) |
| `flare` | rises `out` over the first 0.25 of the span, falls `in` over the rest |
| `flicker` | a height or alpha factor 0.80 + 0.20·sin(2π·10·s + φ), s in seconds, φ = 2.4·k + 0.7·key for the tongue's index k and the body's key: ten times a second, never two tongues in step |
| `gutter` | a tongue's height falls `in` to 0 over its span while its alpha falls `lin` |

"Grows r 6 → 12 `in`" means its radius is 6 + 6·`in`(t) over the beat. Embers and other
falling bits are kept by nothing: each is computed from its effect's age (a past place on the
bolt's line, fallen ½·g·t² with g = 120 u/s²), as LOOK.md 13.1 asks.

### 0.7 Distance: what is drawn far, and what an onlooker gets

At 1920×1080 with 75° of vertical field, a thing of `s` units at `d` units from the eye is
about 704·s/d pixels: **2.2 px a unit at 10 m (320 u), 0.73 at 30 m (960 u), 0.37 at 60 m
(1,920 u)**. The detail level, for every recipe below:

- **Beyond 1,200 u (37.5 m)** from the eye a recipe draws no tongues, no embers and no teeth
  (a 9 u tongue is 5 px there); glints, streaks, sectors, bands and walls stay, and a status
  mark becomes one glint at the chest (8 u, its ink's M, flickering): Burning orange,
  Silenced violet, Quickened nothing.
- **Heard**: a cue at `d` units has gain 1/(1 + d/256) (SOUND.md 3.1): **0.44 at 10 m, 0.21 at
  30 m, 0.12 at 60 m**; nothing beyond 2,048 u (64 m).
- **Late**: a body's samples come every tick within 512 u, every second tick to 1,536 u and
  every sixth beyond at 64 Hz; every tick to 1,536 u and every second beyond at 20 Hz
  (PROTOCOL.md 5). So a beat of a body at 30 m may begin up to 1 tick late (16 ms) in a fight
  zone, at 60 m up to 5 ticks (78 ms), or 1 tick (50 ms) in the town.

### 0.8 Sound

A beat names a **patch** (3: nine new, and today's `cast`, `dash`, `parry`, `burst`, `swing`
and `hit`), a **pitch** (the playback step: 2 is an octave up and half as long; the mixer
clamps it to 0.25-4), a **gain** (times the distance's; at most 1), where it is heard from (the
anchor; the own body's cues at the listener), and how it ends. A **layer** is a second cue
started on the same frame. **Stop** ends a voice with an 8 ms fade (a thing the mixer lacks:
6). A cast's charge is pitched to its cast: pitch = 0.340 s (the patch's length) ÷ the cast's
seconds, so that it peaks on the release. An area's bodies "caught" are heard at most three
times, the nearest three. Nothing new is heard from a stranger's hit beyond what is heard today
(FEEL.md 9 owner item 3).

### 0.9 What applying the identity corrected

IDENTITY.md was written before any ability was built from it. Applied to this kit it is too
general in four places and wrong in two; this page is exact for the kit, and FEEL.md 5 should
take these when it is written:

1. **The side's pattern is drawn on a band standing on the rim, not on lines on the floor.**
   "The own one whole line, an ally's dashed, a foe's double" (IDENTITY 1.3) drawn as lines on
   the floor is under a pixel at the far edge of the own cone from her own camera
   (`telegraph_check.txt`: 0.8 px). On a band 8 u tall the band, the teeth and the dashes read
   in all three styles and for an onlooker to 30 m (`telegraph_check2.txt`), so: own, the band
   whole; an ally's, the band dashed; a foe's, teeth on the band (a "double" band is two
   stripes 2 to 3 px apart at 30 m: it does not read; teeth do). 2.4.
2. **Inks are linear in a vertex** (0.4). The identity's sRGB numbers are right; written as
   they stand they draw pale.
3. **An ability whose point is a status takes the status's ink.** The Seal's damage is 5 blunt;
   drawn blunt it would be a pale grey disc (blunt's main ink at 0.30 over the yard floor is
   4.2 CIEDE2000 from it: one colour). It takes silence's.
4. **Blunt's fill does not show on stone.** The staff's wedge is filled in blunt's C (it
   lightens the floor: 12 to 13 on the yard's stone, 5 on sand), and read by its outline in E
   and C side by side (27.7 at the least, 7).
5. **Fire's fill does not show on warm sand.** Any fire-coloured fill over the rings' sand or
   the arena's is a tint you see only beside the bare floor (3.8 to 9.1 at the fills' alphas;
   1.7 to 4.7 for a red-green eye). There the shape is read from the rim (25 at the least) and the filling front (10.7).
   This is a fact of the grounds, and no ink of fire changes it (`colour_check2.txt`, and the
   variants tried in 7.1).
6. **Fire flickers at ten a second, the map's fires at one.** The map's fires (`Online::fires`)
   are glints whose sizes swing at 0.8 to 1.5 Hz. A spell's fire flickers faster on purpose:
   it is being made. The colours are one family (the map's glints are the linear vertex
   (1.0, 0.55 to 0.80, 0.12), drawn (255, 196 to 231, 98): near fire's C, more yellow), so a
   Firebolt and a torch read as one element.

## 1. The kit, ability by ability

Each ability below has its row's numbers, its time line at 64 Hz and at 20 Hz (from
`timeline.txt`), and per beat its body, its world, its sound, what the struck body shows and
keeps, what a miss is, and what an onlooker gets at 10, 30 and 60 m. The world's layers are
drawn in the order listed; `recipes.toml` holds each with every number, `sound_sets.toml`
each sound, `clips.toml` each clip row. Fire's tones throughout: **C** 255,220,140, **M**
240,105,25, **E** 140,30,10 (linear in 0.4). A tongue's inks are always "base C at 0.95, tip M
at 0, its dark copy E at 0.50" and are not repeated.

What every beat shares, so that it is said once:

- **A cast's glow is gone the frame its cast ends**, released or cut. A cut cast (the zone's
  stagger, damage for `on_damage` rows, a death) shows a **snuff**: a smoke glint at `HEAD`
  (r 6, smoke C 160,155,150 at 0.5 → 0, rising 8 u over 0.30 s; 4 triangles) and is heard as
  `fire_out` (pitch 1.30, gain 0.50; the Seal's: `silence_land` at 1.60, 0.25), its charge
  stopped. The own body knows the cut when its predicted script stops, or at the
  reconciliation the zone's stagger causes; another body by its CAST stance ending before its
  release tick (its first CAST sample's tick plus the cast's ticks, from the pack by
  `acting`), with one far band's interval of slack (6 ticks at 64 Hz, 2 at 20 Hz) before a
  late sample is called a cut.
- **A struck body** is lit for 0.14 s and its number floats (both exist, FEEL.md 3.5) on the
  frame its blow is drawn; the kind's own hit look replaces today's white spark for her kit's
  blows (fire's burst, blunt's ring). The flinch, `hit` laid over any stance (A1 10.2 P10),
  plays for every blow that took health; the training dummy is a thing and does not move.
- **Hit-stop** belongs to melee arcs only: of her kit, the staff's blow (1.8). No ability of
  hers is heavy (`heavy`, a 300 ms wind-up, 220 knockback: none), so none gives the camera an
  impulse, given or taken.

### 1.1 Firebolt (`firebolt`)

**The row.** A bolt at 200 ms from `SPAWN`: 1,400 u/s, radius 4, gravity 0.1, 3 s of life,
spread 0.3°; 6 fire, knockback 60, stagger 10; on a hit, Burning for 6 s (refreshed, one
stack). Cooldown 1.2 s; cut by damage; she moves at 0.7× while it runs. Her primary (key 1 in
Classic, the left button in Action and First Person).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+12 (13 ticks, 203 ms) | S to S+3 (4 ticks, 200 ms) | `staff_bolt` from its start to its strike | the cast glow at `HEAD`; the free hand's glint | `fire_charge` at 1.674 (1.700), gain 0.70 |
| Release | S+13 | S+4 | the strike: the head on `SPAWN`; then 0.27 s of follow-through | flash and flare at `SPAWN` | `fire_release` 1.15, 0.80 |
| Travel | from S+13: 208 u in 149 ms (9.5 ticks) | from S+4 (3.0 ticks) | | the bolt: head, halo, streak, four trailing tongues, embers | none |
| Impact | where its drawn flight ends | the same | the target lit, its number | a fire burst at `HIT`; on the world a smaller burst and a scorch | `fire_impact` 1.10, 0.85 (the world 1.25, 0.55) |
| Mark | Burning, 384 ticks (6 s) | 120 ticks | | 1.9 | pulses, its end |

**Body.** `staff_bolt` (made from the library's quick bolt, the right arm keyed: `clips.toml`).
The library's left palm thrusts forward as today (to (24.8, 5.5, 46.3) at the strike); the
right arm pushes the staff from upright beside her right shoulder (its head at (6.0, −11.9,
52.0), the staff 76° over level) to point forward and up, its head on `SPAWN` at the strike
mark 0.20 s (head (16.2, −3.9, 44.0), 0.2 u from `SPAWN`, the staff 43° over level), and lets
it ease back to (15.7, −5.4, 42.6) by 0.46 s. The mark is stretched over the cast's 203 ms
(200 ms): the clip at its own speed. After the release the clip's last 0.27 s is its
follow-through, played on the client's clock (`after`, 6); today it is cut by the 0.12 s fade.
`fk_check.txt` has the pose of every third frame; nothing passes through the body.

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Cast | halo | glint | `HEAD` | r 6 → 12 `in` | M, 0.35 → 0.55 | grows with u | 4 |
| | core | glint | `HEAD` | r 2.5 → 4.5 `in` | C, 1.0 | grows with u | 4 |
| | tongues ×3 | tongue | 2 u over `HEAD`, 3 u apart | height 4 → 9 `in`, half-width 1.5 | tongue | `flicker`; lean ±10° | 6 |
| | embers ×2 | streak | `HEAD` | length 3, rise 0 → 12 on a 0.30 s loop | M → C, head 0.9 | the second half a loop later | 4 |
| | the free hand | glint | `PALM_L` | r 3 → 5 `in` | M, 0.5 | grows with u | 4 |
| Release (0.12 s) | flash | glint | `SPAWN` | r 14 | C, 0.9 → 0 `out` in 0.10 s | | 4 |
| | flare ×5 | tongue | a circle r 4 at `SPAWN`, every 72° | height 7 → 0 `gutter`, half-width 2 | tongue | leaning out | 10 |
| Travel | halo | glint | the bolt | r 20 (radius × 5) | M, 0.35 | | 4 |
| | head | glint | the bolt | r 9.6 (× 2.4) | C, 1.0 | | 4 |
| | streak | streak | back along its way | length min(96, flown), half-width 4.8 | M at 0 → C at 0.9 | today's `bolt()` with fire's inks | 2 |
| | trail ×4 | tongue | lying back: bases 6, 14, 24, 36 behind | lengths 10, 9, 7, 6, half-widths 3 to 1.5 | tongue | `flicker` on length | 8 |
| | embers ×3 | streak | its places 0.05, 0.10, 0.15 s ago, fallen 60·t² | length 2.5 | C, 0.8 → 0 with age | | 6 |
| Impact, a body (0.30 s) | flash | glint | `HIT` | r 16 | C, 0.9 → 0 `out` in 0.12 s | | 4 |
| | burst ×6 | tongue | a circle facing the eye about `HIT`, every 60° | r 6 → 14 `out` in 0.25 s; height 12 → 4 `flare`, half-width 2.5 | tongue | leaning out, guttering in the last 0.1 s | 12 |
| | embers ×3 | streak | flung from `HIT`: 60 u/s out, 80 u/s up, g 120 | length 3 | C, 1 → 0 in 0.4 s | | 6 |
| Impact, the world | flash | glint | `IMPACT` | r 12 | C, 0.8 → 0 in 0.10 s | | 4 |
| | burst ×4 | tongue | `IMPACT` | r 4 → 10; height 9 → 3 | tongue | | 8 |
| | scorch | disc | `IMPACT`, on the surface | r 6 | scorch 50,20,10 at 0.55 | 3 s, fading over its last 1 s | 20 |

At its largest: the cast 22 triangles, the release 14, the bolt 24, the impact 22 (32 on the
world) (`fx_budget2.txt`).

**Sound.** The charge from the cast's first tick (the own body's at the press, as predicted;
another's at its first CAST sample), pitched to end on the release, stopped at the release.
The release at the release tick: the own body's from its predicted `Fire` (it replaces today's
`cast` there), another's when its bolt's first sample is read, heard at its owner's body as
`launch` is today. The impact once, on the frame the drawn bolt ends (FEEL.md 3.4): on a body
it is the hit's sound, and the zone's word of the hit adds none; on the world it is smaller
and quieter. `sound_sets.toml` has each line.

**Struck.** At its drawn impact the body is lit, its number floats (gold for the own hand's,
small and pale for another's), the fire burst stands on it, and it flinches. Burning lands
with the hit (1.9): the burst says it, nothing more is heard.

**Mark.** Burning, 6 s: 1.9.

**A miss.** No burst on the target, no number. The bolt flies on its line (spread 0.3°) and
bursts on what it meets: the world's smaller burst, its scorch and the quieter impact, where
that is. A bolt that meets nothing is out of sight (and of hearing) long before its 3 s
(4,200 u); its head shrinks to nothing over its last 0.15 s, if it is still drawn.

**Onlookers.**

| | 10 m (320 u) | 30 m (960 u) | 60 m (1,920 u) |
|---|---|---|---|
| The cast glow | halo r 26 px, tongues 20 px tall | halo r 9 px, tongues 7 px | halo r 4 px; no tongues (0.7) |
| The bolt | halo r 44 px, streak up to 211 px | halo r 15 px, streak 70 px | halo r 7 px, streak 35 px |
| The impact | flash r 35 px | flash r 12 px | flash r 6 px; no tongues |
| Heard (gain × distance) | charge 0.31, release 0.36, impact 0.38 (at its own place) | 0.15, 0.17, 0.18 | 0.08, 0.09, 0.10 |
| Late by (64 Hz / 20 Hz) | 0 / 0 | up to 1 tick (16 ms) / 0 | up to 5 ticks (78 ms) / 1 tick (50 ms) |

### 1.2 Flame Burst (`flame_burst`)

**Since 2026-12-28** (content 90) the row, the body and the world below are no longer what is
played: an area at 400 ms, 8 fire, Burning 6 s, the pose held 500 ms after; the clip is
`staff_breath`, the staff in both hands; nothing on the floor, a cone of flame from between the
hands (LOOK.md 13.14). The sounds are as below, made for the 200 ms wind-up.

**The row.** An area at 200 ms: a cone 220 u long, 30° each side of her view, from her feet;
6 fire, knockback 80, stagger 15, no falloff; Burning 5 s; up to 6 bodies, in her sight, not
herself; one pulse. Cooldown 2.5 s; 2 focus; cut by a stagger only; she moves at 0.5×. Her
second move (key 2 in Classic, the right button in Action); not in First Person (it does not
shoot).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+12 (203 ms) | S to S+3 (200 ms) | `staff_burst` to its strike | the cast glow; **the cone on the floor** (2.1) filling | `fire_charge` 1.45, 0.65 |
| Release | S+13 | S+4 | the strike: the staff level, ahead | the blast: the cone lit, three rows of tongues rolling out | `fire_release` 0.90, 1.00 + `dash` 0.80, 0.45 |
| Caught | the same tick (one pulse) | | each body lit, its number | a small burst on each | `fire_impact` 1.20, 0.60, the nearest three |
| Mark | Burning, 320 ticks (5 s) | 100 ticks | | 1.9 | |

**Body.** `staff_burst` (`clips.toml`): the staff swept from high over her right shoulder (its
head at (4.0, −13.0, 61.9), the staff 70° over level) down to point ahead at chest height at
the strike 0.20 s (head (23.7, −6.2, 39.1), the staff 15° over level), easing up to (21.0,
−4.9, 38.1) by 0.40 s; the left palm thrusts as in the quick bolt. The follow-through as
Firebolt's.

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Cast | the cast glow | as Firebolt's with 4 tongues | `HEAD`, `PALM_L` | as Firebolt's | as Firebolt's | | 24 |
| Cast | **the cone**, own | 2.1: faint fill, filled part, front, two-stripe rim | `FEET`, along her view | the true footprint at her pitch | 2.1 | the front reaches the rim on the release | 88 (a foe's 104, an ally's 92) |
| Release (0.35 s) | floor flash | sector | `FEET` | the footprint | C, 0.50 → 0 `out` in 0.15 s | | 16 |
| | the fan, row 1 ×5 | tongue | standing on the floor 60 out, bearings −24 to +24 every 12° | height 24, half-width 5 | tongue | from the release: `flare` 0.06 s, `gutter` 0.25 s, leaning 25° away from her | 10 |
| | row 2 ×7 | tongue | 130 out, −27 to +27 every 9° | height 32, half-width 6 | tongue | the same from 0.04 s | 14 |
| | row 3 ×9 | tongue | 200 out, −28 to +28 every 7° | height 40, half-width 7 | tongue | the same from 0.08 s | 18 |
| | the rim, going | the telegraph's rim | | | × (1 − t/0.10) | | 40 |
| Caught, each (0.30 s) | flash | glint | `HIT` | r 12 | C, 0.9 → 0 in 0.10 s | | 4 |
| | burst ×4 | tongue | about `HIT` | r 4 → 10; height 10 → 3 `flare` | tongue | | 8 |

The rows go out at 0.04 s apart: a wave rolling from her feet to the rim, as fast as the eye
can follow and done before the next frame of a slow machine's reel (9 to 12 frames a second:
the reel's frames will catch one or two rows lit at once). On the release the cone's fills
vanish and its rim fades in 0.10 s.

**Sound.** The charge at 1.45 is lower than Firebolt's for the same 200 ms cast, a heavier
breath: its loudest moment (290 ms into the patch, 200 ms at this pitch) falls on the release,
which stops its last 32 ms (Firebolt's, at 1.674, peaks 30 ms before its release and has died
away by it). The release is lower than the bolt's (0.90), with today's `dash` under it as the
cone's rush. Each body caught is heard from its word, the nearest three.

**Struck, marked.** Each caught body: lit, its number, a small burst, Burning for 5 s.

**A miss.** The blast rolls over empty ground: the flash, the fan and the release are the same;
no burst, no number, no caught sound. The cone was on the floor through the cast, so whoever
stood outside it saw that it would miss them.

**Onlookers.** The cone's rim is 25 px tall at 10 m pointing at the onlooker, 5 to 7 px at
30 m, 3 px at 60 m (`telegraph_check2.txt`); its teeth (a foe's) read to 30 m. The fan's
tongues are 53 to 88 px at 10 m, 18 to 29 px at 30 m, not drawn at 60 m (where the blast is the
floor flash and the fading rim). Heard: release 0.44, 0.21, 0.12 of 1.00; the charge 0.29,
0.14, 0.08.

### 1.3 Parry (`parry`)

**The row.** The bare hands' guard (the staff leaves her left hand empty, KITS.md 1): a parry
of a 90° arc before her; the window 150 ms; a whiff locks 400 ms; a parry that meets a blow
staggers the attacker 800 ms and strikes back: a riposte arc 72 u × 90°, 4 slash, knockback
120, active 45 ms from the parry's tick, no wind-up, no stance. Cooldown 1 s; 1 stamina.
Shift in Classic, X in Action; none in First Person.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| The window | 10 ticks (156 ms) | 3 ticks (150 ms) | `block_two` raised at 3× its speed (up in 57 ms) | the guard band before her, fading | `blunt_swing` 1.60, 0.30 |
| Met a blow | the tick the blow lands | | held 60 ms, then the riposte: `slash` from its strike | the star at the contact; the riposte's crescent | `parry` 1.00 + `swing` 1.20, 0.60 |
| The riposte | active 3 ticks from the parry | 1 tick | | | its hit: `hit` 1.00, 0.80 |
| The attacker | STAGGER 52 ticks (0.8 s) | 16 ticks | the procedural reel with `hit` laid over (exists) | | `stagger` (today's) |
| Whiff | the window ran out; the lock 26 ticks (406 ms) | 8 ticks (400 ms) | the guard let down at the clip's speed | the band, spent, sinking grey | `blunt_swing` 0.80, 0.25 |

**Body.** `block_two` (exists: the library's block from the spine up, on the idle's legs, the
left hand on the haft); a parry raises it at three times the clip's speed to its strike 0.17 s,
and holds it in [0.17, 0.67). On a met parry both bodies hold their poses 60 ms (the
identity's hold, presentation only, as the hit-stop is), then she plays the riposte: `slash`
from its strike mark 0.20 to its rest 0.33 over the riposte's 45 ms, then its recovery at its
own speed to her idle, cut by any stance. No stance carries the riposte today (the zone pushes
a `Swing` for the parrier and nothing else, zone.rs 2246-2262), so this is the client's
presentation on the zone's `Moment::Parried` (for her) and on the window closing within
0.25 s (for others, SOUND.md 3), as the gesture of 6 is.

**World.** Parry's inks: C 255,255,255, M 255,246,220, E 120,96,60; the riposte's slash's C
255,255,255, M 235,242,250.

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| The window | the guard band | band | `FEET`, her yaw ±45° | r 26, z 30 → 44 | parry M at 0.55 (bottom) → C at 0.60 (top) | fading `lin` to 0 over the window | 24 |
| Met (0.30 s) | star ×8 | streak | the contact: `FEET` + 26 toward the attacker, 36 up | rays every 45° from 22.5°, length 6 → 22 `out` in 0.15 s, half-width 1.6 | C at 1.0 → M at 0 | | 16 |
| | flash | glint | the contact | r 14 | C, 1.0 → 0 `out` in 0.10 s | | 4 |
| | the riposte | today's slash | `FEET`, toward the attacker | the arc's own: 72 u × 90° | slash M, its leading edge C | today's: swept in 0.10 s, gone 0.24 s after | 148 |
| Whiff (0.40 s) | the band, spent | band | as the window's | sinking 6 u | smoke C, 0.35 → 0 | | 24 |

**Sound.** A short dull swish as the window opens (her guard coming up); today's `parry` clang
when it met a blow, with the riposte's swish on the same frame; the riposte's hit from its
word. The riposte is slash damage (the row's), so it takes the slash family's sounds when the
Soldier's package makes them; until then today's `swing` and `hit` stand in (no new bytes). A
whiff: the duller swish of a guard that met nothing.

**Struck.** The attacker reels (STAGGER, 0.8 s: the procedural reel with the library's `hit`
over it, exists; it darkens to half, `avatars.rs` 589) and is struck by the riposte: lit, its
number, today's spark until the slash family's hit look exists.

**A miss** is the whiff: the band turns grey and sinks; the lock of 0.4 s is shown by nothing
else (she moves at half speed, which her stride shows).

**Onlookers.** The band is 31 px tall at 10 m, 10 px at 30 m, 5 px at 60 m; the star's rays
48, 16 and 8 px. Heard: `parry` 0.44, 0.21, 0.12 of 1.00.

### 1.4 Quickening (`haste`)

**The row.** At once: Quickened on herself for 10 s (+25 % move speed). Cooldown 20 s; 3 focus.
Its script is one tick: the CAST stance for tick S only, then whatever she was doing. Her body
skill (key 3 in Classic, 1 in Action, 4 in First Person).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| The gesture | S, then 0.45 s on the client's clock | the same | `quicken`, after the tick | the rising ring and the wind lines | `boon_land` 1.20, 0.80 + `dash` 1.35, 0.35 |
| Mark | Quickened, 640 ticks (10 s) | 200 ticks | today's brightening ×1.35 kept | streaks behind her while she moves | |
| End | the bit cleared | | | | `boon_end` 1.20, 0.50 |

**Body.** `quicken` (keyed on the idle, 0.47 s, `clips.toml`): by 0.10 s a dip (thighs 20°
forward, shins 40° back, the hips 1.6 u down); by 0.24 s the staff swept up over her right
shoulder (its head at (10.6, −15.8, 66.0)) and the left palm up to (17.4, 8.2, 55.4), the knees
straight and the hips up 0.3 u: a spring; by 0.45 s back to the idle. It plays from S on the
client's clock (nothing on the wire carries it after its one tick: `after`, 6), cut by any
stance but idle and run; in a run the stride takes the legs. It is presentation after the
tick, never before: the status is on her from S.

**World.** Air's inks: C 245,245,255, M 190,185,245, E 70,60,130.

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| The gesture (0.45 s) | rising ring | wall | `FEET` | r 20, 6 tall, its foot rising z 0 → 56 `out` in 0.30 s | air C, 0.60 at the bottom → 0 at the top | all fading over the last 0.10 s | 48 |
| | wind lines ×6 | streak | round her at r 16, every 60° | rising z 4 → 50 `out` in 0.30 s, length 12, half-width 1 | air C, 0 → 0.7 | | 12 |
| Mark | streaks ×3 | streak | from her shoulder (z 44), hip (28), knee (12) back along her travel | length speed × 0.08 s (30 u at 375 u/s), half-width 1 | air C, 0 → 0.55 | only while faster than 100 u/s | 6 |

**Sound.** A rising chime with an upward rush, from S (the own body at the press; another's
on its one-tick CAST if a sample holds it, else when its Quickened bit appears in its mask:
A1 found the one-tick CAST may never reach a snapshot at 20 Hz). Its end: the chime falling.

**Mark, end.** Quickened: today's brightening kept (the tint ×1.35, `avatars.rs` 594, one tint
at a time) and the streaks while she runs; at its end the streaks stop and `boon_end` plays.

**A miss** has no meaning: it lands on her at once.

**Onlookers.** The ring is r 44 px and 13 px tall at 10 m, r 15 and 4 px at 30 m, r 7 and 2 px
at 60 m; the streaks 66, 22 and 11 px long at a run. Heard: the chime 0.36, 0.17, 0.09.

### 1.5 Fireball (`fireball`)

**The row.** A bolt at 400 ms from `SPAWN`: 900 u/s, radius 6, no gravity, 3 s of life, no
spread; 2 fire, knockback 40, stagger 10. On a hit of a body or the world, an area at the
impact: a sphere r 96; 3 fire, knockback 120, stagger 15, linear falloff; up to 8 bodies in
its sight, **herself included**; Burning 8 s. Cooldown 8 s; 4 focus; cut by damage; she moves
at 0.5×. Her weapon skill (key 4 in Classic, 2 in Action, 5 in First Person).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+25 (26 ticks, 406 ms) | S to S+7 (8 ticks, 400 ms) | `staff_cast` to its strike | the large cast glow, the gathering; **the predicted footprint** (2.2) | `fire_charge` 0.837 (0.850), 0.90 |
| Release | S+26 | S+8 | the strike: the head on `SPAWN`; 0.9 s of follow-through | the big flash and flare | `fire_release` 0.75, 1.00 + `fire_impact` 1.60, 0.30 |
| Travel | from S+26: 208 u in 231 ms (14.8 ticks) | (4.6 ticks) | | the flame head, its long trail | the roar: `fire_charge` 0.55, 0.45, stopped at the burst |
| Burst | on what it meets | | each body lit, its number | the burst filling the footprint; a scorch | `fire_impact` 0.80, 1.00 + `burst` 1.00, 0.60; caught 1.25, 0.50 |
| Mark | Burning, 512 ticks (8 s) | 160 ticks | | 1.9 | |

**Body.** `staff_cast` (`clips.toml`): the library's long cast with its left palm, the right arm
keyed so that the staff rises high over her right shoulder (its head to (4.6, −12.8, 61.6) at
0.30 s of the clip), comes down to point forward and up with its head on `SPAWN` at the strike
0.57 s, is held to 0.75 s, relaxes by 1.10 s and is back by 1.47 s. [0, 0.57) is stretched over
406 ms (400 ms): 1.40 times the clip's speed. The follow-through after the release is the clip's
last 0.9 s (`after`).

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Cast | halo | glint | `HEAD` | r 8 → 16 `in` | M, 0.35 → 0.60 | | 4 |
| | core | glint | `HEAD` | r 3 → 6 `in` | C, 1.0 | | 4 |
| | tongues ×5 | tongue | `HEAD` | height 5 → 12 `in`, half-width 2 | tongue | `flicker` | 10 |
| | embers ×4 | streak | `HEAD` | rising 16 on 0.30 s loops a quarter apart, length 4 | M → C, 0.9 | | 8 |
| | gathering ×6 | streak | each from r 24 to `HEAD` on a 0.20 s loop, turning 90° | length 6, half-width 1.2 | M → C, head 0.8 × u | stronger as the cast runs | 12 |
| | the free hand | glint | `PALM_L` | r 3 → 6 `in` | M, 0.5 | | 4 |
| Cast | **the footprint** | 2.2 | where the bolt would end now | r 96 | 2.2 | follows her aim; held at the release | 192 (step 15) |
| Release (0.15 s) | flash | glint | `SPAWN` | r 20 | C, 1.0 → 0 `out` in 0.12 s | | 4 |
| | flare ×8 | tongue | r 6 at `SPAWN`, every 45° | height 10 → 0 `gutter`, half-width 2.5 | tongue | leaning out | 16 |
| Travel | halo | glint | the bolt | r 30 | M, 0.35 | | 4 |
| | head | glint | the bolt | r 14.4 | C, 1.0 | | 4 |
| | streak | streak | back along its way | length min(63, flown), half-width 7.2 | M at 0 → C at 0.9 | | 2 |
| | trail ×6 | tongue | bases 8, 18, 30, 44, 60, 78 behind | lengths 18 to 8, half-widths 5 to 2 | tongue | `flicker` | 12 |
| | embers ×5 | streak | its places 0.04 to 0.20 s ago, fallen | length 3 | C, 0.8 → 0 | | 10 |
| Burst (0.40 s) | flash | glint | `IMPACT` | r 40 | C, 1.0 → 0 `out` in 0.10 s | | 4 |
| | floor fill | sector | under `IMPACT`, on the floor | r 0 → 96 `out` in 0.12 s | C at 0.60 inside → M at 0.40 at the edge | to 0 `lin` by 0.35 s | 96 |
| | ring of tongues ×16 | tongue | standing on the floor at the front, every 22.5° | r 10 → 96 `out` in 0.20 s; height 30 → 10 `flare`, half-width 6 | tongue | leaning 30° out; `gutter` in the last 0.15 s | 32 |
| | column ×4 | tongue | `IMPACT` | height 40 → 0 `gutter` in 0.40 s, half-width 6 | tongue | | 8 |
| | embers ×8 | streak | flung: 120 u/s out, 150 up, g 120 | length 4 | C, 1 → 0 in 0.6 s | | 16 |
| | scorch | disc | under `IMPACT`, on the floor | r 30 | scorch at 0.50 | 4 s, fading over the last 1.5 s | 20 |
| Caught, each | as Flame Burst's | | `HIT` | | | | 12 |

At its largest: the cast 42 (with its footprint 234), the release 20, the bolt 32, the burst
176.

**Sound.** The charge at 0.837 is the kit's deepest: a roar that peaks on the release. The
release is heavier than the bolt's (0.75), with a crackle over it. In flight the roar (the
charge at 0.55, 0.62 s long) is heard from where the bolt left (a voice cannot follow its
source today: 6), stopped on the burst; the burst is the fire impact at 0.80 with today's
`burst` thump under it (the sound areas have today). Each body caught from its word, the
nearest three.

**Struck, marked.** Every body in the sphere (feet within 105 to 114 u of the burst,
`cone_check.txt`), herself too: lit, its number, a small burst, Burning for 8 s. The direct
hit's 2 fire comes on the same frame as the area's 3 on the body it struck.

**A miss.** There is none in the plain sense: it bursts wherever it meets the world, on the
footprint the cast showed (2.2). Bodies outside it are untouched; a bolt that meets nothing in
its 2,700 u is gone out of sight.

**Onlookers.** The cast glow r 35, 12, 6 px at 10, 30, 60 m; the bolt's halo r 66, 22, 11 px;
the burst r 211, 70, 35 px with its tongues 66, 22 px (none at 60 m). The footprint's rim:
2.4. Heard: the charge 0.40, 0.19, 0.11; the burst 0.44, 0.21, 0.12 of 1.00 at its own place.

### 1.6 Seal of Silence (`seal_of_silence`)

**The row.** An area at 400 ms where she aims, within 500 u: a cylinder r 128, 96 tall (in
Classic under her target when it is within 500 u and in sight, zone.rs 1709-1723); 5 blunt,
stagger 10; Silenced 8 s; up to 8 bodies in sight, not herself; one pulse. Cooldown 35 s; 60 %
of her focus; cut by damage; she moves at 0.4×. Not elemental (no aspect), so it can be cast
while she is Silenced. Her Signature (key 5 in Classic, 3 in Action, 6 in First Person).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+25 (406 ms) | S to S+7 (400 ms) | `staff_cast` to its strike | the violet glow; **the circle at the aim** (2.3), its sweep closing | `cast` (today's) 0.739 (0.750), 0.35 |
| Strike | S+26 | S+8 | the strike | the dark flash, the ring closing in, the walls coming down | `silence_land` 1.00, 1.00 |
| Caught | the same tick | | each body lit, its number | blunt's ring on each | `blunt_hit` 0.80, 0.50, the nearest three |
| Mark | Silenced, 512 ticks (8 s) | 160 ticks | | the broken ring over the head | its end: `boon_land` 1.50, 0.45 |

**Body.** `staff_cast`, as the Fireball's. A gesture of its own, the staff pointed down at the
ground it seals, was searched (`pose_seal.txt`) and not taken: this staff's fit stands it 20°
up from the forearm, so to point it 19° under level the wrist must bend 80°, and both poses the
search found lean on three or four joints at their limits. Her Seal is told from her Fireball
by its violet glow, its tone and its circle; a pose of its own is listed in 6.

**World.** Silence's inks: C 215,205,245, M 125,110,170, E 45,40,65; blunt's C 235,228,215.

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Cast | halo | glint | `HEAD` | r 6 → 12 `in` | silence M, 0.45 → 0.60 | | 4 |
| | core | glint | `HEAD` | r 2.5 → 4.5 `in` | silence C, 1.0 | | 4 |
| | orbit ×4 | glint | circling `HEAD` at r 8, a turn in 0.40 s | r 1.5 | silence C, 0.9 | | 16 |
| | the free hand | glint | `PALM_L` | r 3 → 5 | silence M, 0.5 | | 4 |
| Cast | **the circle** | 2.3: faint fill, swept part, the hand, one-stripe rim | `AIM` | r 128 | 2.3 | the sweep closes on the release | 146 (step 15; 290 without) |
| Strike (0.35 s) | dark flash | sector | `AIM` | r 128 | silence E, 0.60 → 0 `out` in 0.30 s | | 48 |
| | ring wave | sector | `AIM` | a ring 6 wide closing r 128 → 0 `in` in 0.20 s | silence C, 0.85 | | 48 |
| | the walls come down | wall | `AIM` | r 128, height 96 → 0 `in` in 0.25 s | silence C, 0.70 at the bottom → 0 | | 48 |
| | the seal's centre | glint | `AIM`, 4 up | r 24 | silence C, 0.9 → 0 `out` in 0.15 s | | 4 |
| Caught, each (0.20 s) | ring ×12 | streak | a ring facing the eye about `HIT` | r 4 → 18 `out` in 0.15 s | blunt C, 0.85 → 0 | | 24 |
| | dome | glint | `HIT` | r 10 | blunt C, 0.8 → 0 in 0.08 s | | 4 |

The walls come down from the cylinder's own height (96 u): the shape the zone tests, shown
once, as it closes.

**Sound.** Today's `cast` tone, pitched to the cast: a rising tone, not fire's roar, kept low
(0.35: at 0.60 the pure tone at her ear was louder than the strike's bell 208 u away,
`mock_levels.txt`). The strike is the new `silence_land`: a bell with a hand over it. Each body caught: blunt's hit (the
Seal's 5 blunt), the nearest three. Silenced lands with the strike: nothing more is heard.

**Struck, marked.** Each caught body: lit, its number, blunt's ring, Silenced for 8 s (1.9).

**A miss.** The seal strikes empty ground: the dark flash, the closing ring, the walls and the
bell are the same; no ring on a body, no number.

**Onlookers.** The circle is r 281 px at 10 m, 94 at 30 m, 47 at 60 m; its rim 14 to 35 px
tall at 10 m, 8 to 12 at 30 m, 5 to 6 at 60 m, and 19 to 33 px when he stands in it, at any
distance from her (`telegraph_check2.txt`); the walls 211, 70, 35 px. Heard: the bell 0.44,
0.21, 0.12 of 1.00 from the circle's centre.

### 1.7 Ember Flick (`fire_blow`)

**The row.** A bolt at 100 ms from `SPAWN`: 1,800 u/s, radius 3, gravity 0.05, spread 0.3°;
2 fire, knockback 30, stagger 5; no status. Cooldown 0.6 s; cut by damage; she moves at 0.9×.
Her empty hands' primary (the magic bodies' bare hands of Fire): on her bar with no weapon in
her hand.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+6 (7 ticks, 109 ms) | S to S+1 (2 ticks, 100 ms) | `bolt_r` to its strike | a small glow at the right palm | `fire_charge` 3.109 (3.400), 0.35 |
| Release | S+7 | S+2 | the strike | a small flash | `fire_release` 1.50, 0.45 |
| Travel | 208 u in 116 ms (7.4 ticks) | (2.3 ticks) | | an ember | none |
| Impact | | | lit, its number | a puff | `fire_impact` 1.60, 0.45 (the world 1.75, 0.30) |

**Body.** `bolt_r`: the library's quick bolt mirrored, so that her right palm thrusts (to
(24.8, −5.5, 46.3) at the strike, 9.4 u from `SPAWN`; the left palm of `bolt` would be 13 u
from it, on the other side of her eye). Every empty hand's cast plays it (`clips.toml`).

**World.** At its largest: the cast 12 triangles (a halo r 3 → 7 in M at 0.40, a core r 1.5 → 3
in C, two tongues 2 → 5 tall at `PALM_R`), the release 10 (a flash r 8, three tongues), the
bolt 18 (halo r 15, head r 7.2, streak, two trailing tongues, two embers), the impact 12 on a
body (a flash r 10, four tongues r 4 → 10) and 32 on the world (with a scorch r 4).
`recipes.toml` has every number.

**Sound.** The charge at 3.1 to 3.4 is a short hiss; the release and impact are fire's, small and
high. It is the weak cousin of Firebolt by ear as by eye.

**Struck.** Lit, its number, the puff. No mark. **A miss**: the world's puff and scorch, quieter.

**Onlookers.** The glow r 15 px at 10 m, 5 px at 30 m, 2.6 px at 60 m (a spark of colour); the
ember's halo r 33, 11, 5.5 px. Heard: the release 0.20, 0.09, 0.05.

### 1.8 The staff's plain blow (`staff`)

**The row.** A melee arc 64 u × 70°, 40 u half height; wind-up 150 ms, active 60, recovery 300;
4 blunt, knockback 120, stagger 15; up to 2 bodies (the second at 0.6); parryable; hit-stop
30 ms. Cooldown 0.6 s; cut by a stagger; she moves at 0.7×. A technique of the staff (KITS.md
2: on her bar only where techniques can be reached, which KITS.md 1 leaves open); not in First
Person.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | S to S+9 (10 ticks, 156 ms) | S to S+2 (3 ticks, 150 ms) | `slash` to its strike: the staff coiled low | the wedge on the floor, filling | none |
| Strike | S+10 to S+13 (4 ticks, 62.5 ms) | S+3 to S+4 (2 ticks, 100 ms) | `slash` from its strike to its rest | the blunt arc sweeping | `blunt_swing` 1.15, 0.70 |
| Hit | on the drawn strike | | both bodies held 2 ticks (31 ms) / 1 tick (50 ms); the struck body flinches | blunt's ring, dust, a dome | `blunt_hit` 1.10, 0.90 |
| Recovery | S+14 to S+33 (20 ticks, 312.5 ms) | S+5 to S+10 (6 ticks) | `slash`'s recovery at twice its speed | | |

**Body.** `slash` (exists: the staff swung as a stick from a low coil, MODELS.md 9.1): [0,
0.20) over the wind-up, [0.20, 0.33) over the active ticks, then the recovery at the clip's
speed up to twice (its 1.07 s tail over 312.5 ms is clamped to twice, so its last part is cut
by the next stance's fade).

**World.** Blunt's inks: C 235,228,215, M 158,144,130, E 60,52,45.

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | faint fill | sector | `FEET`, her yaw ±35° | 64 | blunt C, 0.05 → 0.12 (today's alphas) | | 20 |
| | filled part | sector | the same | out to (time ÷ wind-up) × 64 | blunt C, 0.08 → 0.22 | | 20 |
| | outline, dark | sector and lines | the far edge (1.9 wide) and both sides, as today | | blunt E, 0.80 | | 24 |
| | outline, light | sector and lines | 1.9 u inside the dark one | | blunt C, 0.80 | | 24 |
| | the side's band | band | on the far edge | z 0 → 4; a foe's: teeth 8 wide, 4 tall; an ally's: dashed | blunt E → C, 0.85 | | 20 |
| Strike | the arc | today's slash | `FEET` | 64 u × 70°, bands 6 u tall | blunt M, its leading edge blunt C (no white) | swept in max(active, 0.10 s); gone 0.16 s after (not 0.24) | 124 |
| Hit (0.20 s) | ring ×12 | streak | a ring facing the eye about `HIT` | r 4 → 18 `out` in 0.15 s | blunt C, 0.85 → 0 | | 24 |
| | dust ×6 | streak | radial from `HIT`, every 60° | 4 → 14 out, length 5 | blunt M, 0.6 → 0 in 0.4 s | | 12 |
| | dome | glint | `HIT` | r 10 | blunt C, 0.8 → 0 in 0.08 s | | 4 |

The wedge is today's (`wedge_on_the_floor`), filled in blunt's light tone because its main ink
does not show on stone (0.9), and outlined in its dark and light tones side by side. The arc is
today's slash geometry, duller and shorter: no white leading glint (that is the blade's), a
blunt light tone, a shorter linger.

**Sound.** The stick's swish at the strike (AP3 made the own swing heard there), pitched up
(1.15: a light stick); the blunt thump at the hit from its word, where the wire carries the
struck body's health (as today).

**Struck.** Held 2 ticks with her (31 ms; 1 tick, 50 ms, in the town: the hit-stop as a hold of
both poses, presentation only, A1 6.2), lit, its number, blunt's ring and dust, the flinch; its
stagger builds by 15.

**A miss.** The swish alone, the arc sweeping empty air, the whole recovery played: a hit is the
swish **and** the thump, so the miss is heard as the thump's absence.

**Onlookers.** The wedge's reach is 141 px at 10 m, 47 at 30 m, 23 at 60 m; the hit ring r 40,
13, 7 px. Heard: the swish 0.31, 0.15, 0.08; the thump 0.40, 0.19, 0.11.

### 1.9 What stays on a body: Burning, Silenced, Quickened

A mark is drawn for every body whose status mask carries the bit (`EntityState.status`, on
every snapshot), the own body from its predicted statuses; it begins on the frame the bit
appears (its sample's tick, FEEL.md 3.1) and ends on the frame it goes.

| Status | Seen on the body | When it lands | While it holds | When it ends |
|---|---|---|---|---|
| **Burning** (Burn, fire) | four tongues: at both shoulders (z 44, 10 u either side across the eye line), the hip (z 28) and a foot (z 4), height 6 to 10 `flicker`, half-width 2; two embers rising 20 u from the shoulders on 0.5 s loops. 12 triangles. No tint (one tint at a time, and stagger, root, taunt and haste have it) | the burst of the blow that brought it; nothing heard of its own. A refresh flares the tongues ×1.6 for 0.10 s, silently | **a pulse each whole second of the zone's clock**: the tongues ×1.6 for 0.10 s and a glint r 8 (C, 0.8 → 0 in 0.12 s) at the body's centre, its number (1), heard as `fire_impact` 1.70, 0.25 where the wire carries the body's health, at most two pulses in one frame (every Burning body pulses on the same tick: the nearest two are heard, `voices2.txt`). A pulse is told by the zone as a `Hit` like any blow; the client knows it from a blow because it lands on a Burning body on a pulse tick (a tick that is a multiple of the zone's rate, or the one before it, where the word's stamp falls) at the body's centre (zone.rs 1268, 1953-2003) | the tongues gutter over 0.30 s; a smoke glint rises 10 u from the chest in 0.40 s (smoke C, 0.5 → 0); `fire_out` 1.20, 0.40 |
| **Silenced** (Silence) | a broken ring over the head (`OVER`, 66 u up): r 9, facing the eye, eight arcs of 45° with the one at the upper right left out, a dark line (silence E at 0.90, half-width 1.6) under a light one (silence C at 0.95, half-width 1.0); a stroke through it from the gap to the opposite side, dark then light. 32 triangles | the Seal's strike says it; nothing more | — . A cast the own body presses while Silenced (an elemental one: the prediction refuses it, mover.rs 1284) fizzles: the snuff at `HEAD` (smoke) and `fire_out` 1.30, 0.50 | the ring fades in 0.20 s; `boon_land` 1.50, 0.45: the voice back |
| **Quickened** (Haste) | today's brightening (×1.35) kept; three streaks behind her while she moves faster than 100 u/s (1.4). 6 triangles | Quickening's gesture | — | the streaks stop; `boon_end` 1.20, 0.50 |

Beyond 1,200 u a Burning or Silenced body shows one glint at its chest instead (0.7).

## 2. The telegraphs

Three of her abilities land on an area: Flame Burst (a cone from her feet), the Fireball (a
sphere where it bursts) and the Seal (a cylinder where she aims). Each is drawn on the floor in
its true shape and reach, from the rows' own numbers, from the cast's first tick: for the own
body from the press (its predicted script), for another body from its first CAST sample naming
the ability (`acting`, at that sample's tick). Today none is drawn before it lands, and the
cone is drawn after it lands as a full disc of its length round her feet (A1 1).

All three are built from the same five parts, drawn in this order:

1. **the faint fill**: the whole shape, flat on the floor (0.6 u up, as `fx.rs` lifts its
   floor marks), the ink's M at low alpha;
2. **the filled part** (the cone, the Seal): the part the cast has covered so far, M at more;
3. **the front**: the edge of the filled part, a ring 4 u wide in C at 0.75: when the front
   reaches the rim, the spell lands. This is the anticipation that reads (FEEL.md 1.1): it
   counts the cast down on the floor, where whoever is about to be caught is looking;
4. **the rim**: a band 8 u tall standing on the shape's outer edge, in the ink's tones (2.4);
5. **the side's pattern** on the rim: whole, dashed or toothed (2.4).

### 2.1 Flame Burst's cone

**Its true shape.** The zone tests a cone from her feet along her view, pitch included, against
each body's capsule centre (zone.rs `shape_overlap`, Shape::Cone): caught when the distance to
the centre less the body's radius is within 220 and the angle off the view less the body's own
angular width is within 30° (`cone_check.py` runs that test over the floor). So the floor it
catches on depends on where she looks:

| Her pitch (down positive) | When | Caught, for a striker-sized body (r 14, 56 tall): off her facing by → from (the near edge, growing with the bearing) out to (feet to feet) |
|---|---|---|
| 0° | Classic with a target (the frame's pitch is level, app/online.rs 1704-1707); Action aimed level | up to 30°: from 21 to 33 u out to 232 u (the row's sector, plus the body's radius); at 35°: 56 to 90 u |
| −10° (up) | Action aimed up | up to 30°: from 12 to 16 u out to 232 u; 35°: 18 to 175 u; 40°: 22 to 77 u |
| +10° | Classic, placed on a point 261 u ahead | up to 25°: from 36 to 65 u out to 232 u; none at 30° |
| +15° | Classic, placed 172 u ahead | up to 20°: from 51 to 81 u out to 232 u; 25°: 178 to 232 u |
| +20° | Classic, placed 126 u ahead | up to 15°: from 79 to 115 u out to 232 u; 20°: 220 to 232 u |
| +25° | Classic, placed 99 u ahead | up to 5°: from 160 to 172 u out to 232 u; 10°: 225 to 232 u |

(`cone_check.txt` has every frame and bearing.) Level, the row's own sector is the truth: 220 u
by 30° each side, and a body is caught when the ring at its feet (16 to 19.6 u across,
`fx.rs` `side_ring`) touches it. Looked down at a point near her, the cone dips into the
floor and catches little: in Classic, Flame Burst placed on the ground 126 u ahead catches
only bodies 79 to 232 u out within 15° of the line. That is the zone's rule and is shown as it
is; whether Classic should aim a cone from the feet level is a decision (6, and the report).
**Decided and built 2026-12-27** (MODES.md 5.3, "A cone before the body"): in Classic the cone is
level whatever the frame's pitch, so the row of 0° above is the only one, placed or at a target;
the other rows are Action's. Its range is its length: 220 u, and she turns to a target in it.

**What is drawn.** The region `cone_check.py` computes, for a striker (r 14, 56 tall): at nine
bearings, every 7.5° from −30° to +30° of her facing, the nearest and furthest floor distance
at which such a body is caught (sampling every 4 u from 0 to 260 is enough: 585 tests a frame),
as a fan of eight segments: inner edge, outer edge, two sides. When her pitch is within 3° of
level it is exactly the row's sector (0 to 220 u, ±30°): the outline then stands on the row's
numbers. It is anchored at her drawn feet, along her drawn yaw and pitch (the own body's from
its prediction; another's from its snapshot: yaw 12 bits, pitch 11 bits, A1 3.2). In Classic
with a target the mover turns her to it at the press (mover.rs 1366-1373), so the cone points
at the target from its first frame.

| Part | Ink, alpha | Over the cast | Tris |
|---|---|---|---|
| faint fill | fire M, 0.10 at the apex → 0.14 at the outer edge | whole from the first tick | 16 |
| filled part | fire M, 0.20 → 0.34 | out to u × the outer edge at each bearing | 16 |
| the front | fire C, 0.75, 4 u wide | at u × the outer edge; on the rim at the release | 16 |
| rim, own | two stripes on the outer edge and both sides: z 0 → 4 fire E → M at 0.85, z 4 → 8 M → C at 0.85 → 0.90 | whole from the first tick | 40 |
| rim, a foe's | the lower stripe, and teeth: a triangle 16 u wide and 8 tall (M → C) on it every 16 u of edge, 36 in all | | 20 + 36 |
| rim, an ally's | the own rim in dashes: 40 u of band, 24 u of gap along the edge | | 44 |

On the release the fills vanish, the blast is drawn (1.2) and the rim fades in 0.10 s. A cut
cast takes all of it away at once, with the snuff.

### 2.2 The Fireball's footprint

**Its true shape.** Where the bolt meets a body or the world, a sphere of 96 u: a body is caught
when its feet stand within 96 u plus its own radius of the burst, 105 to 114 u for the four
frames whether the burst is on the floor or at a body's chest (`cone_check.txt`). Drawn at the
row's 96 u, the ring at a body's feet touching it means caught.

**Where.** The bolt flies straight (no gravity, no spread) at 900 u/s for 3 s, so where it will
burst is known while she aims: the first body or surface on its line within 2,700 u. The
footprint is drawn there **from the cast's first tick**: the line from `SPAWN` along the shot
she would make now (the own body: the prediction's own shot, as `own_launches` aims it, led at
a Classic target by `aim::lead`; another body: from its `SPAWN` along its snapshot yaw and
pitch), traced against the map and the drawn capsules, the point dropped to the floor as the
zone drops an aim point (from 8 u over a body's feet, or 4 u short of a surface, a trace down
1,024 u). It follows her aim every frame through the cast; at the release it is held on the
shot's line (the own body: the predicted shot; another: its bolt's first sample) until the
burst replaces it. Aimed at the sky, where the line meets nothing, none is drawn.

This is a promise the bolt may not keep: a body that steps into its line takes the burst
sooner, and the footprint jumps to the burst. It is drawn anyway because it is the one area of
her kit that travels, and the reference's "the damage area is guesswork" (LOOK.md 13) is worst
there: the defender sees where it will land while she is still casting.

| Part | Ink, alpha | Over the cast | Tris (step 15 / 7.5) |
|---|---|---|---|
| faint fill | fire M, 0.14 | whole | 48 / 96 |
| the front | fire C, 0.75, 4 u wide | at u × 96: full on the release, and held full in flight | 48 / 96 |
| rim, own | the cone's two stripes, on the circle | | 96 / 192 |
| rim, a foe's | the lower stripe and 38 teeth (one every 16 u of its 603 u of edge) | | 48 + 38 / 96 + 38 |
| rim, an ally's | dashes, 40 / 24 u | | 60 / 120 |

(There is no filled part: the burst does not wait for the cast's end to cover its ground.)

### 2.3 The Seal's circle

**Its true shape.** A cylinder r 128, 96 tall, standing on the aim point: a body is caught when
its feet stand within 128 u plus its own radius (140 to 146 u) and it is in her sight. Drawn at
128 u.

**Where.** Where the zone will put it at the release (zone.rs 1709-1723): under her target when
it is within 500 u and in her sight (Classic's target-action); else the aim point, the first
surface or body on her view within 500 u, dropped to the floor (`Zone::aim_point`, zone.rs
1812-1834). The client draws it there from the first tick with the same rule (a twin of
`aim_point` against the map and the drawn capsules; the target from the own `Rpg::target`) and
moves it with her aim each frame until the release; the strike is then drawn on the area the
zone spawned, at its tick. In Classic, while a key waits for its click (no target, MODES.md
5.3), the circle follows the pointer on the floor, where the click would place it, and stays on
the placed point while she walks to it and casts.

| Part | Ink, alpha | Over the cast | Tris (step 15 / 7.5) |
|---|---|---|---|
| faint fill | silence M, 0.16 | whole | 48 / 96 |
| the swept part | silence M, 0.36 | from the bearing pointing back at her, anticlockwise through 360·u degrees: a clock's hand going round | 48 / 96 |
| the hand | silence C, 0.85, a line 3 u wide from the centre to the rim at the sweep's bearing | | 2 |
| rim, own | one stripe z 0 → 8, silence E → C at 0.85 → 0.90 (silence's middle in linear light is a light violet-grey, so one stripe carries its three tones) | whole | 48 / 96 |
| rim, a foe's | a lower stripe z 0 → 4 (E → M) and teeth 16 × 8 (M → C) every 16 u: 50 | | 48 + 50 / 96 + 50 |
| rim, an ally's | the own stripe in dashes: 18° of band, 10.8° of gap | | 30 / 60 |

The Seal's front is a sweep and not a ring growing out from the centre, so that it is told from
fire's cone and footprint by its motion as well as its colour, and so that it reads from any
side: when the hand comes round to where it began, the seal strikes.

### 2.4 Own, ally and foe

The fill and the rim take the ink of what the spell is (fire, silence), whoever casts it; the
side is the rim's pattern only (IDENTITY 1.3, on a band: 0.9):

| Whose | The rim | Test |
|---|---|---|
| own | the band whole | the caster is the viewer |
| an ally's | the band in dashes (40 u on, 24 off) | the caster is of the viewer's side: the same test as the blue plate and the dashed ring at the feet (LOOK.md 13.4) |
| a foe's | teeth on the band (16 u wide, 8 tall, one every 16 u) | anybody else: another team, a creature, everyone in the wild |

**Does it read?** `telegraph_check2.txt` projects these rims through each style's camera at
1920×1080 (a pattern reads when its feature is 4 px or more):

- **In her own views** every rim reads in all three styles: the cone's far edge is a band 17 px
  tall from Action (11 px from Classic's camera behind her), teeth 23 to 42 px wide; the Seal at
  208 to 500 u: bands 6 to 59 px, teeth and dashes readable at every point but where the circle
  is seen edge on at its sides beyond 500 u.
- **For an onlooker** her cone and her Seal read at 10 m (bands 10 to 35 px) and at 30 m (5 to
  12 px; the teeth 4 to 24 px wide), except a stretch of rim seen end on. At 60 m a cone across
  his view is a 3 px smudge: the pattern no longer reads, and the band's ink and the fill still
  say "fire, here".
- **For whoever stands in it**, at any distance from her, the rim around him is 19 to 33 px
  tall with teeth 41 to 49 px wide: a foe's Seal under one's feet is unmistakable.

A "double line" for a foe, as the identity has it for the rings at the feet, is two stripes 2
to 3 px apart at 30 m: it does not read on a telegraph, which is why teeth replace it there.
The rings at the feet keep their double line (they are seen near).

### 2.5 What another body's telegraph cannot know

A Classic body's chosen target is on no snapshot (A1 3.2). Her yaw is (the mover turns her to
her target for the script), her pitch is level, and so the twin of `aim_point` traced along her
facing meets her target when it stands within 500 u in her line, which the turn makes the
usual case: the Seal's circle and the Fireball's footprint are drawn under it, as the zone puts
them. They are drawn wrong when another body stands between her and her target (the twin
stops at the nearer body) or the target is high above or below her line. The exact fix is the
target's id in the cast's record, a uvar on the wire; it is not recommended for a case this
rare (6).

### 2.6 When another's area is drawn

FEEL.md 9 leaves open (for the architect, item 2) whether another body's area is drawn from
the snapshot that brings it, a render delay before its tick (as today), or from its tick (rule
1). **Recommended: from its tick.** The telegraph now gives the anticipation the early drawing
gave, and drawing the blast a render delay early would show the cone's blast and the Seal's
strike while her cast glow and her front still run on her body: the impact before the release.

## 3. The new patches

Her kit is heard through **families** (the brief, A1 2.5): four patches of fire, two of a
blunt blow, three of events, each ability its own pitch, gain and layers of them
(`sound_sets.toml`). Six of today's patches serve it too, at no cost: `cast` (the Seal's
charge), `dash` (the cone's rush, Quickening's lift), `parry` (the clang: IDENTITY 4 keeps
it, "it is good, and it is the parry's alone"), `burst` (the Fireball's thump), `swing` and
`hit` (the riposte, until the slash family).

### 3.1 In the synthesiser's own terms

A patch is a name, a level and parts (`synth.rs`): each part a source (sine, triangle,
band-limited saw, seeded noise) at a frequency that may sweep (exponential) and shake
(vibrato: rate, depth), an envelope (attack, hold, decay to −60 dB, in ms), a gain, and an
optional two-pole filter (low, band or high pass, a cutoff that may sweep, a resonance q: 0.3
sharp, 1.4 none; the cutoff is clamped to 20 to 3,675 Hz, a sixth of the rate). Rendered once at
start to mono f32 at 22,050 Hz, normalised to a peak of 0.8 × the level. **One field is new**:
a part's `start` in ms (when it begins; today every part begins at 0), for the crackle's ticks
(6). The nine, as `patches.toml` has them (the first agent's recipes, kept: 0.2):

| Patch | Level | Parts | Length |
|---|---|---|---|
| `fire_charge` (a cast gathering) | 0.6 | noise, band 420 → 1,500 Hz q 0.55, env 300/20/20; noise, low 260 → 520 q 0.8, 240/60/40, gain 0.7; sine 70 → 110 Hz, 280/30/30, 0.35; five crackles: noise, high 2,600 q 0.7, 0.5/0.5/8, starting at 35, 95, 150, 225, 290 ms, gains 0.45, 0.35, 0.50, 0.40, 0.55 | 340 ms |
| `fire_release` (a bolt let go, a cone bursting) | 0.8 | sine 150 → 60 Hz, 3/18/150, 0.55; noise, band 1,800 → 450 q 0.5, 3/25/190, 2.6; noise, low 1,200 → 300 q 0.8, 2/10/120, 1.0; a click: noise, high 3,000 q 0.8, 0.5/1/10, 0.4; crackles at 60 and 120 ms (high 2,400, 0.5/0.5/9, 0.35 and 0.25) | 218 ms |
| `fire_impact` (fire landing) | 0.9 | sine 160 → 45 Hz, 2/25/260, 0.6; noise, low 2,400 → 450 q 0.7, 1/20/260, 1.6; noise, band 900 → 300 q 0.6, 2/15/200, 1.4; noise, high 2,000 → 2,800 q 1.0, 30/0/230, 0.18; crackles at 25, 70, 130, 200 ms (high 2,800, 0.5/0.5/8; 0.45 → 0.22) | 287 ms |
| `fire_out` (fire put out: a Burning ends, a cast is snuffed) | 0.5 | noise, high 1,800 → 700 q 0.9, 12/25/160, 1.0; noise, band 1,000 → 350 q 0.6, 6/10/110, 1.1 | 197 ms |
| `blunt_swing` (a stick through the air) | 0.45 | noise, band 380 → 1,300 q 0.5, 18/22/95, 1.0; sine 92 → 62 Hz, 12/18/85, 0.3 | 135 ms |
| `blunt_hit` (a blunt blow landing) | 0.85 | sine 165 → 70 Hz, 1/6/100, 0.6; noise, low 1,400 → 450 q 0.8, 1/4/60, 1.3; noise, band 1,100 q 0.35, 0.5/1/18, 1.4; triangle 480 → 320 Hz, 0.5/2/45, 0.45 (the knock of wood) | 107 ms |
| `boon_land` (a boon lands; pitched up, a bane lifts) | 0.45 | triangle 520 → 1,040 Hz vibrato 7 Hz 0.015, 25/60/230, 1.0; sine 1,040 → 2,080, 40/40/200, 0.4; noise, high 3,500 q 1.0, 60/0/220, 0.12 | 315 ms |
| `boon_end` (a boon ends) | 0.35 | triangle 1,040 → 620 Hz, 8/25/200, 1.0; sine 2,080 → 1,240, 8/15/150, 0.3 | 233 ms |
| `silence_land` (a bell with a hand over it) | 0.7 | sines 233, 597 and 1,071 Hz (a bell's partials), 1/3/260, 1/3/170, 1/2/110, gains 1.0, 0.6, 0.45, each low-passed 2,400 → 260 Hz q 1.0; sine 150 → 75 Hz, 1/6/100, 0.6; noise, low 700 → 200 q 0.9, 20/30/150, 0.25 | 264 ms |

### 3.2 What they measure

Rendered by the first agent's port of the synthesiser (`synth_check.py`, rerun: the same bytes)
into `audio/A4/*.wav`; energy by band and the spectral centroid (`synth_check.txt`):

| Patch | Loudest at | < 250 Hz | 250 Hz-1 kHz | 1-3 kHz | > 3 kHz | Centroid | Against the identity's timbre |
|---|---|---|---|---|---|---|---|
| `fire_charge` | 290 ms (it peaks on its end) | 0.35 | 0.16 | 0.37 | 0.12 | 1,409 Hz | fire: a band-passed roar 300 to 1,800 Hz, crackle over it |
| `fire_release` | 10 ms | 0.10 | 0.05 | 0.62 | 0.22 | 2,414 Hz | a whoomph (the sine) under a falling rush |
| `fire_impact` | 10 ms | 0.29 | 0.16 | 0.39 | 0.16 | 1,652 Hz | a thump and a roar falling, crackling |
| `fire_out` | 10 ms | 0.00 | 0.02 | 0.19 | 0.79 | 5,885 Hz | a hiss out (IDENTITY 5's Burn end) |
| `blunt_swing` | 30 ms | 0.37 | 0.54 | 0.06 | 0.03 | 601 Hz | blunt: low noise and a falling sine, 140 ms |
| `blunt_hit` | 0 ms | 0.64 | 0.15 | 0.19 | 0.02 | 604 Hz | a falling thump and a knock |
| `boon_land` | 40 ms | 0.00 | 0.81 | 0.17 | 0.03 | 895 Hz | a rising chime |
| `boon_end` | 10 ms | 0.00 | 0.68 | 0.32 | 0.01 | 1,090 Hz | the same falling |
| `silence_land` | 0 ms | 0.71 | 0.23 | 0.06 | 0.00 | 333 Hz | "a low sine with its top cut" |

Fire sits between 1.4 and 2.4 kHz by its centroid, blunt at 600 Hz, the bell at 333 Hz, the
chimes near 1 kHz: four families told apart by their register before a word is said of their
shape. The first agent's log records why the release and the impact are where they are: its
first release was all whoomph (80 % of its energy under 250 Hz, centroid 826 Hz); retuned, it
put white noise through filters starting near the 3,675 Hz clamp and was too bright (the
release's centroid 3,420 Hz, the impact's 2,663 Hz); the bands were then lowered toward the
identity's "45 Hz to 2 kHz, mostly noise". Nobody has listened to them (7.4).

### 3.3 Their bytes

From `synth.rs` itself (`patch_budget2.py`, parsing its twenty patches: their sum is the
1,228,060 bytes SOUND.md 2 states, so 869,092 are free under `max_patch_bytes`, 2,097,152):

| Patch | ms | Samples | Bytes (× 4) |
|---|---|---|---|
| `fire_charge` | 340 | 7,497 | 29,988 |
| `fire_release` | 218 | 4,807 | 19,228 |
| `fire_impact` | 287 | 6,328 | 25,312 |
| `fire_out` | 197 | 4,344 | 17,376 |
| `blunt_swing` | 135 | 2,977 | 11,908 |
| `blunt_hit` | 107 | 2,359 | 9,436 |
| `boon_land` | 315 | 6,946 | 27,784 |
| `boon_end` | 233 | 5,138 | 20,552 |
| `silence_land` | 264 | 5,821 | 23,284 |
| **the kit** | | 46,217 | **184,868: 21.3 % of the 869,092 free; 684,224 left** |

The patches then take 1,412,928 bytes of 2,097,152 (67.4 %). Every new one-shot is under the
600 ms bound of `synth.rs`'s test, and each will be pinned by its hash in that test when it is
added (the port's samples differ from the game's in their last bits, so the hashes are the
game's to read off a first run).

### 3.4 Without a part's `start`

The crackles are the only parts that begin late. Without the new field they are left out:
`crackle_fallback.txt` renders the three fire patches without them: the charge's share above
3 kHz falls from 12 % to 8 % (its centroid from 1,409 to 1,189 Hz), the release and the impact
hardly change, and no length or byte changes. The patches keep their body and lose the ticks
that tell fire from wind.

## 4. First Person and Classic

### 4.1 First Person: the staff's head, not the frame's foot

First Person draws no body: the held prop is the view model, in the lower right of the frame
(`Avatars::view_model`), moved today by a blow's stance, a launch's kick, the stride's bob and
a reload, and by nothing for a cast (A1 5.6). Her First Person kit holds the staff (it shoots):
Firebolt, the Kick on key 2 (the staff's cone does not shoot), Quickening, Fireball, the Seal,
the knife on key 3 (KITS.md 2).

**Decided: a first-person cast glows on the staff's head in the view model; the frame's foot
carries nothing.** Why (`fp_check.txt`, from the view model's own transform): the staff lies
along the look, its 6.5 u head drawn at (1175, 655) on a 1920×1080 frame, 244 px from the
crosshair and 90 px across its radius; her bolt begins at `SPAWN`, which the frame shows at
(1136, 628), **48 px from the drawn head**. The glow is where the bolt leaves, and the eye on
the crosshair sees it without looking away. A warm tint at the frame's foot would say nothing
about where the bolt leaves, and would be read as the red edge of being hurt
(`hud_view/world.rs`), which lives there.

| Beat | In First Person (view space: sizes in units at the view model) |
|---|---|
| A cast (Firebolt, Fireball, the Seal) | the cast glow of 1.1, 1.5 and 1.6 at the view model's head, at a third of its sizes: halo r 2 → 4 u (28 → 55 px), core r 0.8 → 1.5, tongues 1.5 → 3 u tall; the Fireball's gathering streaks as they are; the view model lifted 2 u and tipped up 6° × u through the cast (the staff raised at the target) |
| The release | the flash at the head (r 5 u, 69 px, 0.10 s); today's kick (back 4 u, tipped up 14°, gone in a sixth of a second): the head is then at (1202, 580); the bolt from `SPAWN` as today |
| The Fireball's footprint, the Seal's circle | on the floor ahead, as in third person: their rims are 9 to 59 px tall at 208 to 500 u (`telegraph_check2.txt`) |
| Quickening | no body to see: a pale edge at both sides of the frame (6 % of its width each, air C at 0.25 → 0 over 0.40 s), drawn by the HUD as the hurt edge is (`hud_hurt`, whose red bands are 0.8 to 4 % of the frame's height on all four edges), and the sound |
| Ember Flick (empty hands: no view model) | the glow drawn in view space where a right hand would be, at the eye + 20 forward, 9 right, 9 down ((1277, 857) px): halo r 1 → 2 u (35 → 70 px), core r 0.5 → 1; its flash there; the bolt from `SPAWN` |
| The Kick (key 2) | a blow of the legs, which the view cannot show: the view model dips 4 u through the wind-up instead of swinging across the view (today's view model swings as if the staff struck), the camera nods 1.5° down at the strike and back in 0.15 s (an angle in the picture only, as the recoil's punch is), the wedge on the floor and blunt's ring at the hit, `blunt_swing` 0.95 and `blunt_hit` 0.95 |
| Burning, Silenced, Quickened on herself | her marks are not seen on her: the HUD's chips (exist) say them; Silenced's refused press fizzles at the view model's head |

The Parry, Flame Burst and the staff's blow are not in her First Person kit (no guard in First
Person, MODES.md 3.7; a melee weapon's blow and a second move that does not shoot are not
held, GEAR.md 5.1).

### 4.2 Classic: what her aimed spells show

Classic is her style (START.md 4). A key with a target asks for the action at it (MODES.md 5.3):

- **Out of range or unseen**, she walks along the nav grid until it is within range, then casts.
  The glow, the charge and the telegraph begin at the press, when the script starts, never
  while she walks.
- **Firebolt and Fireball** are aimed by the zone at the target and led (the own tracer leads
  it too, `own_launches`): the bolt flies at the target whatever the camera looks at, and her
  yaw is turned to it for the script (mover.rs 1366-1373), so the staff points at it. The
  Fireball's footprint is drawn under the target (2.2).
- **The Seal** goes under the target when it is within 500 u and in sight; the circle is drawn
  there from the first tick (2.3).
- **Flame Burst** faces the target, level (the frame's pitch in Classic is 0 unless a cast is
  placed: app/online.rs 1704-1707): its true footprint is the row's sector (2.1).
- **Without a target** a key waits for a click (the cell cursor). Over the floor, the Seal's
  circle and the Fireball's footprint follow the pointer, where a click would place the cast;
  over a body, they are drawn under it. A placed cast holds the frame's aim on the line from her
  eye to the point (`Rpg::aim_from`): the bolt goes there, the Seal lands there, and Flame
  Burst's cone dips toward it and catches less (2.1: placed 126 u ahead it catches bodies 79 to
  232 u out within 15°); its telegraph shows exactly that. (Since 2026-12-27 a placed cone is
  level: 2.1.)

The Classic camera (240 u behind, 90 up, looking 20° down by default, 5° to 80°) sees the floor
from above: the fills and fronts are seen nearer face on than from Action's low camera, the
rims a little smaller (the cone's far edge 11 px tall against 17 px from Action,
`telegraph_check2.txt`).

### 4.3 What differs between the three styles

| | Action | Classic | First Person |
|---|---|---|---|
| Aim | the crosshair, re-aimed from the camera to the eye (`re_aim`) | the zone at the target; a placed point | the crosshair from the eye |
| Firebolt, Ember Flick | as 1.1, 1.7 | led at the target | the glow at the view model's head (the flick's at the hand's place): 4.1 |
| Flame Burst | the cone at her view's pitch | toward the target, level, or dipping toward a placed point | not held: key 2 is the Kick |
| Parry | X | Shift | none |
| Quickening | the gesture, the ring | the same | the pale edge at the frame's sides |
| Fireball | the footprint where her line meets something | under the target, or the pointer | the glow at the head; the footprint ahead |
| Seal of Silence | at the aim point of her view, within 500 u | under the target, or the pointer | the circle ahead |
| The staff's blow | the wedge and the arc | the same | not held |
| What the camera sees of her | her back from 110 u, 24 right | her from above and behind, 240 u | the staff in the lower right |

The beats, the recipes, the sounds and the clips are the same in all three; only where the
glows are anchored (the view model in First Person) and how the aim is made differ.

## 5. The reel

The first proof to Josip is her kit finished to the standard, shown as a reel of 1920×1080
frames and one sound file (the brief; FEEL.md 8). This part is what the tester's and the
coders' packages shoot and judge once the kit is built; nothing of it has been run.

### 5.1 Where, and in what light

**The town's practice ground** (20 Hz), the `gm_area` `yard` (x −704 to 704, y −1728 to −1216,
`practice "1"`): every cell of her kit is open there (START.md 3.3) and it has what the kit
needs to be shown on.

- **Three dummies** in a row at (−288, −1312), (−192, −1312) and (−96, −1312), facing south:
  the colossus frame (r 18, 60 tall), a thing (they do not move when struck), Ground, 500
  health, never staggered. Fire is neither weak nor strong against them, so her numbers are
  her rows'.
- **The sparring partner** (encounter `spar`) at (−512, −1344), facing east: a striker, 30
  health, his Drill (wind-up 700 ms, a practice sword's blunt blow) and a kick; he comes at
  whoever steps within 220 u.
- **Stations** (`reel.conf`): **A** (−192, −1520) facing north, the middle dummy 208 u ahead and
  the side ones 229 u away, 25° off; **B** (−192, −1490), 30 u nearer, all three inside Flame
  Burst's cone; **C** about (−490, −1520), walked to from A looking west, inside the partner's
  sight.
- **The light**: the town's sun (`_sunlight` 230 from yaw 20°, 38° up, (255, 236, 200)), its
  sky (58, 112, 190 at the zenith, 232, 200, 160 at the horizon), its fog (196, 172, 142). The
  ground under the dummies as the client draws it: flagstones in sun (131, 112, 96), the wall's
  shadow just east of them (51, 46, 43), the rings' sand to the north (197, 165, 134), orange
  roof tiles high behind (175, 89, 55) (`grounds.txt`). The dummies stand on the sunlit
  flagstones; the shots are framed so, and the colour check is against these.

### 5.2 The shot list: her kit's contact sheets

Each beat is a burst of consecutive frames after its key (`shot` takes the next frame
presented: 9 to 12 a second on the stage's software GPU, BUILDING.md, so 83 to 111 ms apart);
the contact sheet takes one frame each for the cast or wind-up, the strike or release, and the
impact. The frame numbers below are where each beat falls at that rate; pick by what the frame
shows, using the stamped log beside it.

| Sheet row | Ability | Style, station, facing | Camera | Target | Cast / release / impact frames | What each frame must show |
|---|---|---|---|---|---|---|
| 11 | Firebolt | Classic, A, north | Classic's own: 240 u behind her, 90 up, 20° down | the middle dummy (Tab) | 1-2 / 2-3 / 4-5 | the staff pushing up and forward, its head glowing orange (not peach), the left palm lit; the flash at the head; the bolt's head, halo and trailing tongues; the burst of tongues on the dummy, its number, then Burning's tongues on it |
| 12 | Fireball | Classic, A, north | the same | the middle dummy | 2-4 / 4-5 / 6-7 | the staff high, the large glow and the gathering streaks, **the footprint under the dummy** filling; the big flash; the flame head and its long trail; the burst filling the footprint over all three dummies, three numbers, three Burnings, a scorch |
| 13 | Seal of Silence | Classic, A, north | the same | the middle dummy | 2-4 / 4-5 / 5-6 | the violet glow, **the circle under the dummy** with its hand sweeping round; the dark flash, the ring closing, the walls coming down; the three dummies' broken rings over their heads |
| 14 | Quickening | Classic, A | the same | — | 1-2 / 3 / — | the dip and the spring of the gesture, the ring rising; then running (a frame after `hold W`): the streaks behind her |
| 15 | Flame Burst | Classic, B, north | the same | the middle dummy | 1-2 / 2-3 / 3 | **the cone on the floor, its front running out**, the staff swept down; the rows of tongues rolling out; three small bursts, three numbers |
| 16 | Ember Flick | Classic, A, empty hands | the same | a dummy | 1 / 1-2 / 2-3 | the right palm's small glow; the small flash; the ember; the puff |
| 17 | the marks end | Classic | the same | — | the frames around each end | Burning's tongues guttering and the smoke; Silenced's ring fading |
| 18 | Parry | Classic, C, west | the same | the partner | the window / met or whiff | `block_two` up and the guard band; met: the star, the riposte's crescent, the partner reeling; a whiff: the band grey and sinking |
| 19 | a Fireball cut short | Classic, C | the same | the partner | the cast / the cut | the glow; at the blow, the glow gone and the snuff |
| 21-22 | Flame Burst | Action, B, north, level and 12° down | 110 u behind her eye, 24 right, 12 up | — | 1-2 / 2-3 / 3 | the cone from behind her shoulder: its rim a band 16 to 27 px tall (`telegraph_check2.txt`), its front; aimed down, the footprint narrower |
| 23 | Firebolt | Action, B, the crosshair on the dummy | the same | — | 1-2 / 2-3 / 3-4 | as 11, from the shoulder |
| 24 | Parry | Action, C | the same | the partner | as 18 | on X |
| 31 | Firebolt | First Person, A | the eye, 2° down | — | 1-2 / 2 / 3-4 | **the staff's head glowing in the view model** at about (1175, 655); the flash there and the kick; the bolt leaving 48 px from it |
| 32-33 | Fireball, Seal | First Person, A, 8° down | the eye | — | 2-4 / 4-5 / 6-7 | the glow at the head; the footprint and the circle on the floor ahead |
| 34 | Quickening | First Person | the eye | — | 1-3 | the pale edge at both sides of the frame |
| 35 | the Kick | First Person, near the dummy | the eye | — | 1-2 / 2-3 / 3 | the view model dipping (not swinging), the nod, blunt's ring at the hit |

The staff's plain blow is shot only if her bar holds it (a technique: KITS.md 1 leaves open
whether a player can reach it); if not, its beats are judged on a crowd capture
(`gm-client --offline --headless --crowd 8 --crowd-state blow,... --prop staff`, MODELS.md 9.1),
which draws its clip but no effect (the offline client draws no effects, A1 4.5).

### 5.3 The reel's script

`reel.ui` plays her kit in order in Classic, her own style, for a person to watch: Firebolt,
the Fireball, the Seal, Quickening, Flame Burst, Ember Flick (the staff taken off in the
inventory and put back), the marks ending, the Parry met and missed, a Fireball cut short.
The order is chosen so that no cooldown is waited on (the Seal's 35 s and Quickening's 20 s are
pressed once), so that the dummies carry their marks when the next spell lands, and so that
the cut comes last (it needs the partner's blow). `reel-action.ui` and `reel-fps.ui` play what
differs in the other two styles (4.3). `reel.conf` is what the operator does between them:
one place per style. A run, on a slot the tester is given (COMMON.md 1):

```
scripts/dev/stage.sh run --slot S --script reel.ui --out DIR --name reel -- --sound-dump DIR/reel.wav
```

A person watches it as the contact sheets (T2's `montage.py`: three frames an ability in a row,
cast, release, impact) and as the bursts in order, with the WAV beside them. What the reel
cannot do: wait for another body's stance (the parry's window is 150 ms; the script parries
three times at fixed delays after the partner closes in and keeps what each met, 6); show the
strike moment frame by frame (at 9 to 12 frames a second a 200 ms cast is two frames: the one
strike moment is proved by FEEL.md 8's strike test, not by the reel).

### 5.4 The kit's sound file

What the game's dump of the reel (`--sound-dump`) must contain, in order, is `kit_wav.toml`:
45 cues in eleven groups (Firebolt, the Fireball, the Seal, Quickening, Flame Burst, Ember
Flick, the marks' ends, the Parry met, the Parry too early, the cut Fireball, the staff's blow),
each with its patch, pitch, gain, distance and its onset after its key press (`after`), which
the dump shows quantised to a frame. The tester reads the dump against it with the cue trace.

`audio/A4/kit-mock.wav` is the same list rendered by the port of the synthesiser (21.3 s, the
reel's gaps shortened), mixed as the mixer mixes (a voice at its pitch's step, the distance's
gain, a stop's 8 ms fade, the soft clip past 0.7) but without the pan and the voice limit: a
preview of the families in the order of the reel, to judge before a line of code exists. Its
loudness by beat is in `mock_levels.txt`: the Fireball's burst the loudest of her spells
(−13.9 dB in its loudest 50 ms), Flame Burst's release with three caught next (−15.0), every
charge under its own release (Firebolt −21.2 under −19.0, the Fireball −17.8 under −15.6,
Flame Burst −22.0 under −15.0, the flick −28.2 under −25.0), the Seal's tone under its bell
(−20.1 under −16.4), a Burning pulse far under all of it (−35.2), a staff blow's hit 4.5 dB over
its miss.

Changed from the first agent's list: Flame Burst's charge pitched 1.45, not 1.70 (its own
pitch, cut by its release); no sound of its own when Burning lands (the impact that brings it
is heard); the Fireball's burst with today's `burst` under it and three bodies caught; the
Seal's tone at 0.35, not 0.60, and three caught; the riposte heard as slash (the row's damage
kind) through today's `swing` and `hit`, not as blunt; the blow that cuts the Fireball heard;
the marks' ends where the reel has them.

## 6. What it needs that does not exist

One line each for the architect, with the package of A1's plan it falls in (A1 10.2) and the
cheapest way to do without it. **No byte on the wire is needed for her kit**; two optional
ones are named for what they would make exact.

| # | What | Kind | Package | Without it |
|---|---|---|---|---|
| 1 | **Inks written in linear light**: the identity's sRGB converted once (render.rs `linear`) before a vertex; today's colour constants in `fx.rs` and `ASPECT_COLOURS` are drawn paler than written (0.4) | a correction, 0 bytes | P8 | every fire effect stays the pale peach of today's bolt |
| 2 | **`tongue`**: one triangle, a base colour and a tip colour, facing the eye (0.5) | a primitive the effects lack | P8 | a streak whose head fades to nothing (2 triangles): a flame of even width, a ribbon more than a tongue |
| 3 | **A segment step for `sector` and `band_with`**: 15° for rings of 64 u or more | a primitive's argument | P8, P9 | 7.5° everywhere: the circles cost twice; the busiest frame is 6,274 triangles, not 5,890 (`fx_budget2.txt`) |
| 4 | **Anchors from the pose**: the staff's head (`prop_attach` × (24, −8, 0)) and the palms, computed where `Avatars::push` already has the skin, handed to the effects each frame | a thing the client knows but does not pass | P8 | the strike moment's places in the body's yaw frame (0.3): the glow sits where the head ends, not where it is during the cast |
| 5 | **`after`**: a clip played on past the stance that chose it, on the client's clock, to its end, cut by any new stance but idle and run (a `[[play]]` field and the animator keeping that clip's time) | animator | P13 | no follow-through after a release (today's 0.12 s fade); Quickening shows its ring and no motion; the riposte its crescent and no motion |
| 6 | **A voice that can be stopped**: `Command::Stop` by a handle the `Cue` gets, an 8 ms fade natively; `AudioBufferSourceNode.stop` in the browser | mixer | P6 | a cut cast's charge runs to its end (up to 0.40 s after it began), against the brief; the Fireball's roar is left out |
| 7 | **A part's `start` in the synthesiser** (`Part.start_ms`, added to `millis()`, offsetting `render_part`'s samples: a few lines) | synthesiser | P7a | the crackles are left out: the patches keep their body (3.4) |
| 8 | **The own cast heard from its first tick**: a cue from the predicted script's start (no `Action` marks a cast's start; the own body hears a cast only at its release) | cues | P6 | the own charge is not heard; others' are, from their CAST sample |
| 9 | **Another body's cast cut, told from its release**: its CAST ending before its first sample's tick plus the cast's ticks, with a far band's slack (1) | cues, effects | P6, P8 | a cut cast is stopped as if released: no snuff, no `fire_out` |
| 10 | **Everybody's bolts in their element**: a projectile classified at its first sample by its owner's acted ability (the owner's CAST sample's `acting`) | inference, no byte | P8 | others' bolts stay amber. Exact: the pack's ability id in the spawn record, +1 byte a record (A1 W2) |
| 11 | **The telegraphs** (2): the cone's footprint by the zone's own test, a client twin of `Zone::aim_point`, the footprint's trace, the rims' patterns | effects | P9 | nothing on the floor before a spell lands, and the cone drawn as a disc after it |
| 12 | **The status marks** (1.9), the Burn's pulse told by its tick | effects | P12 | the HUD's chips for the own body; nothing on anybody else |
| 13 | **Sound sets and effect recipes as content**, the `sound` and `fx` keys on her rows (`sound_sets.toml`, `recipes.toml` are their first rows) | content | P5b, P8 | the kit's looks and sounds written into the client by ability key |
| 14 | **Another's area drawn from its tick** (FEEL.md 9, the architect's item 2; recommended, 2.6) | a rule | P9 | the blast drawn a render delay before it is heard and before her release ends |
| 15 | **The five clips baked**: `staff_bolt`, `staff_burst`, `staff_cast`, `bolt_r`, `quicken` (`clips.toml`), by `scripts/art/clips.py` (Blender in Docker) | clips to bake | P13 | today's `bolt` and `cast`: the left palm casts and the staff hangs at her side |
| 16 | **A Seal gesture of its own**, the staff pointed at the ground it seals, keyed and judged on a capture (`pose_seal.txt`: this staff's fit needs the wrist at 80°) | a clip to key | P13 | `staff_cast`, the Fireball's: the Seal is told by its ink, its tone and its circle |
| 17 | **The view model dipping for a blow of the legs** (the Kick in First Person) instead of swinging, and the 1.5° nod (4.1) | view model | P10 | the staff swings across the view when she kicks |
| 18 | **A UI script line that waits for another body's stance** (`wait stance <name> windup`) | the reel's tools | P1 | the reel parries three times at fixed delays and keeps what met (5.3) |
| 19 | **The slash family's patches and hit look** (the Soldier's package) | sound, effects | P7 (Soldier) | the riposte heard as today's `swing` and `hit`, and seen with today's spark |
| 20 | **A voice that follows its source** | mixer | later | the Fireball's roar heard from where it left (so designed) |
| 21 | **The cast's target in the cast's record** (a uvar) | a byte on the wire | not recommended | others' Classic Seal or Fireball drawn under the first body on her line, not her target, when one stands between (2.5) |

And one decision that is no feature: **Classic aims a cone from the feet at the floor when it
is placed on a point** (the frame's pitch is the line from her eye to the point, `Rpg::aim_from`),
so Flame Burst placed 126 u ahead catches only bodies 79 to 232 u out within 15° (2.1, 4.2).
Aiming it level toward the placed point (pitch 0, as a target-action already does) would catch
what a player sees as "in front of her". That changes what a press does in Classic (MODES.md
5.3), not a number; the telegraph shows the truth either way.

## 7. The check of this design

### 7.1 Colours, against the grounds and skies the client draws, and four visions

`colour_check2.py identity_kit.toml > colour_check2.txt`: every layer of every recipe at its
named alpha, blended in linear light over the grounds measured on captures (`grounds.txt`:
the yard's flagstones in sun and shade, the rings' cobbles and sand, the town's wall, roofs and
sky, the dungeon's floor and wall, the arena's boards, sand and sky, her own robe), under
normal vision and protanopia, deuteranopia and tritanopia (Machado 2009). The weakest case of
each layer over the four visions (CIEDE2000; 20 and over at a glance, 10 to 20 side by side,
under 5 one colour):

| Layer | Weakest | Where | Reading |
|---|---|---|---|
| the fire rim, as its two tones (the better on each ground) | 25.1 | tritan, the town's wall | **reads everywhere**: it carries the shape |
| the Seal's rim, as its two tones | 26.2 | protan, the arena's sky | reads everywhere |
| the staff wedge's outline, as its two tones | 27.7 | deutan, the rings' cobbles | reads everywhere |
| the fire front (C 0.75) | 10.7 | tritan, the rings' sand | side by side on sand, at a glance elsewhere |
| the Seal's sweep (C 0.85) | 17.5 | tritan, the rings' sand | reads |
| the cast glow's core (C 1.0) | 12.6 | tritan, the rings' sand | reads; its halo (M 0.55) blends into the roof tiles (9.5 normal) and the arena's sand (6.4 protan), as an orange glow over orange ground must |
| a tongue, as its dark copy and its core base | 13.1 | tritan, the rings' sand | reads; its dark copy alone is weak on the roof tiles (7.1 normal) and the dungeon's wall (3.6 protan) |
| the fire fills (M 0.14, 0.34) | 1.7, 4.0 | protan, the arena's sand | **a tint only on warm sand** (on the yard's flagstones 8.3 and 14.4 normal); no ink of fire fixes it (the variants tried: main at 0.45, the dark edge at 0.30, the edge under the main: all 3.1 to 9.9 there), so the rim and the front carry the shape (0.9) |
| the Seal's fills (M 0.16, 0.36) | 2.0, 4.6 | tritan, the rings' cobbles | a tint; the sweep and the rim carry it |
| the staff wedge's fill (blunt C 0.22) | 4.7 | deutan, the rings' sand | a tint; blunt's M at 0.30 would be 2.4 (0.9) |
| Silenced's light line (silence C 0.95) | 13.7 | tritan, the town's sky | reads; its dark line vanishes on her own dark robe (2.0 to 4.5) and on dark floors, as a dark line must, and the light one carries the ring |
| Quickened's streak, the rising ring (air C) | 13.7, 14.6 | protan, the town's sky | read |
| the parry band, the star, the riposte | 16.3, 22.8, 17.0 | tritan, the town's sky | read |
| the scorch, the smoke | 4.0, 3.4 | protan the yard's shade; tritan the arena's sky | hints, not signs: a scorch on a dark floor and grey smoke on a grey sky are faint as they are in the world; neither carries a beat alone |

The kit's inks against each other: the identity's own check on the kit's palette
(`python3 -I ../identity_check.py identity_kit.toml > identity_kit_check.txt`, the first
agent's run, reproduced) puts the six elements' closest pair at fire and ground for a protanope
(11.7) and fire and grass for a deuteranope (12.7), and the closest pair of all at heal and
parry for a deuteranope (6.7), two inks never drawn in the same role. The pairs that meet in her
kit (`kit_pairs.txt`, main against main): fire stands 20.8 or more from silence, blunt, parry,
air and slash in all four visions (the least, fire and blunt for a protanope); silence and air
22.8; silence and blunt 15.8 for a tritanope; the parry's star and the riposte's slash, drawn in
the same beat, 11.6 for a tritanope, told apart by their shapes (eight rays, a crescent). Each
kit ink, opaque, has a tone 25.9 or more from every measured ground in normal vision (parry on
the rings' sand, by its edge).

What this check is not: a screen. It says the numbers do not forbid the design; the reel's
1920×1080 frames judge it (COMMON.md 4).

### 7.2 Triangles, in a fight of sixteen bodies

`fx_budget2.py recipes.toml > fx_budget2.txt` counts every recipe (1 and 2) and builds the
busiest frame a fight of sixteen bodies could give this kit, four of them Sorceresses: two
Fireballs cast with their footprints (the own and a foe's), a foe's Seal and its circle, a foe's
Flame Burst and its cone, three bolts in flight, a Fireball's burst and a Firebolt's impact, a
blast with three caught, eight bodies Burning (one pulsing), four Silenced, four Quickened and
running, two staff blows, a parry met with its riposte:

| | With the 15° step | Without it |
|---|---|---|
| today's drawing of the sixteen bodies (aspect rings, shadows, side rings) | 3,960 | 3,960 |
| the kit's effects | 1,930 | 2,314 |
| **the frame** | **5,890 triangles, 17,670 vertices, 494,760 bytes uploaded** | 6,274 triangles, 18,822 vertices, 527,016 bytes |
| the effects buffer (6,144 vertices at start, doubled when outgrown, render.rs 1426-1432) | 24,576 vertices | 24,576 |

The kit adds a third to a frame whose bulk is today's rings at the feet (A1 4.1 found the same).
Beyond 1,200 u (no tongues, embers or teeth, a mark one glint) the same frame is about 5,556.
The largest single effects are the Fireball's burst (176), its footprint (192; 384 without the
step), the Seal's circle (146 own, 196 a foe's) and the parry's riposte (168, today's slash).
**Not measured**: what any of it costs a frame on a GPU. That is the effects bench's (A1 P2:
`--crowd-fx`, pairs in `check-look.sh`, a `[look]` line), on the software GPU (where large
blended areas near the camera cost fill, not vertices: the Seal's walls and the burst's floor
fill are the ones to watch) and on the integrated one.

### 7.3 Sounds, against 32 voices and 8 cues a frame

`voices2.py > voices2.txt` models twenty seconds of sixteen bodies within hearing, four of
them Sorceresses casting her kit with these sound sets, twelve others fighting with today's
patches, everybody's steps, and the pulses of the Burning bodies whose health the listener's
wire carries, 200 runs:

| | |
|---|---|
| cues started a second | 82 |
| voices playing at once | mean 10.6, 99th percentile 21.2, the most in any run 37 |
| time with more than 32 voices wanted (a quieter one stolen) | 0.00 % (the worst run 0.46 %) |
| cues wanted in one frame | at most 15; the cap of 8 drops 2.1 a run (worst 10), the farthest |

Every Burning body pulses on the same zone tick, so at first the pulses crowded the cap (17 in
a frame, 2.9 dropped a run): the sound set hears at most two pulses in one frame, the nearest
(1.9). The memory is in 3.3 (184,868 bytes, 21.3 % of what is free). The loudness of each beat
against the others is in 5.4 (`mock_levels.txt`).

### 7.4 What was not checked

- **Nothing was built, run, seen or heard in the game.** The clips were simulated by forward
  kinematics (`fk_check.txt`), never looked at on a model; the patches were rendered by a port,
  never listened to (sound is judged from files, and nobody has judged these); the effects
  exist as recipes only; the telegraphs' readings are projections, not captures.
- The frame cost of the effects on any GPU (7.2).
- Whether the techniques can be reached (the staff's blow on her bar: KITS.md 1).
- The reel's script: written against CLIENT.md 9 and the journey's scripts, not run; the
  parry's met beat depends on timing it cannot wait for (5.3).
- The view model's numbers are computed from `avatars.rs` (`fp_check.txt`), not captured.
- Whether a one-tick CAST (Quickening) reaches a snapshot at 20 Hz (A1 left it open); the
  gesture is heard and drawn from the status bit when it does not.
