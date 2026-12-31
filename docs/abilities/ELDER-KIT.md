# The Elder's kit, beat by beat: a specification to build from

Draft A8 of team Abilities (designer seat), 2026-12-25. Read against `main` at `673404b5` (the
checkout `the checkout`, clean: her rows, her model, the wand, the focus,
`anims.toml`, the bundle) and the abilities branch `skills/standard` at `a35e4b3c` (`docs/FEEL.md`,
`assets/content/sounds.toml` with the first kit's sets, `crates/gm-content/src/sounds.rs`,
`crates/gm-model/src/sound.rs` with the 37 patches); what was built since the first two kits is
written for as built: sound sets as content (AP5), the seventeen patches and 16 bits natively
(AP7a), the hold, the flinch and the camera's jolt (AP10, pull request 224), the clips as built
(A5, A7), the reel's `dump` with a body's health and `wait status WHO NAME gone` (AP13, in work).
Nothing in any checkout was changed, built or run: files were read in place or with `git show`.
Proposed, not decided: what needs a decision is in part 6 and in the report.

The kit is the Elder's with her starter wand and focus (the closed spellbook), Grass, Classic first
(KITS.md 2): the Wand, Mend, Block with the focus, Purify, Briar Patch, Healing Spring, and her bare
hands' Thorn Flick; in First Person the wand, Mend, Purify, Healing Spring and the knife. The marks
it leaves: Regen (Mend, Purify, both fields), a status lifted (Purify, Healing Spring), Grass's
hurt each second (Briar Patch). The game's own words make her a woman ("A small old woman. Wards,
healing, long statuses on others.", `bodies.toml`); this page says "she".

**What a player cannot use is not dressed first** (the architect, T4's answers): Mend is
specified on another body (it could not be cast on oneself in any style until 2026-12-31; since
then it is the caster's own with no friend picked, LOOK.md 13.14, "Healing and support"), Purify as Action casts it
(at her feet where she stands), and Dispel (the wand's second move without the focus) is left out.
Part 6 says what each would need if the game's rule changes.

She is the third half of the standard: what the spell (the Sorceress) and the blow (the Soldier)
cannot show, a heal that reads as a heal on the body it lands on, a status seen to be lifted, a
guard with a book, and two fields that stand at the aim for ten seconds and must be seen for as
long as they last.

| Part | What |
|---|---|
| 0 | Conventions: what is kept from the first two kits and which of their two rules is followed where they differ; her body, wand and book; anchors; inks; what reading her clips and rows corrected |
| 1 | Each ability beat by beat, on its time line at 64 Hz and 20 Hz |
| 2 | Her own questions: the heal, a status lifted, a field that lasts, the guard with the focus, Classic's placed field |
| 3 | The new patches, in the synthesiser's own terms, and their bytes |
| 4 | First Person and Classic |
| 5 | The reel: the shot list, the reel's scripts, the kit's sound file |
| 6 | What it needs that does not exist, each with the cheapest way to do without it |
| 7 | The check of this design: colours, triangles and the screen filled (four fields down), what reads at 10, 30 and 60 m, voices, bytes |
| 8 | Hand-over: for the coders, and for the designer who bakes her clips |

Data beside it, in `drafts/abilities/elder/` (every number in this page that is not the rows' own
comes from one of these; each script's docstring gives the command that made its `.txt`):

| File | What it holds |
|---|---|
| `recipes.toml`, `make_recipes.py` / `.txt` | every beat's effect as primitives (anchors, sizes, inks, curves, triangles, the area at its largest), written from one table, and each beat's triangles |
| `sounds.toml`, `sounds_check.py` / `.txt` | her sets in the built form of `assets/content/sounds.toml` (AP5's eighteen beats), and their check against `sounds.rs`'s rules |
| `patches.toml`, `render_patches.py` / `.txt` | her new patches in the synthesiser's terms, rendered by AP7a's `f32_port.py` to the game's own bits into `audio/A8/`, measured |
| `clips.toml` | the `[[clip]]`, `[[play]]` and `[holds]` rows the kit adds to `anims.toml`, the keyed poses with their `SOLVE` places |
| `kit_wav.toml`, `audio/A8/kit-mock.wav` | the kit's sound file, cue by cue, in order, and its mock |
| `reel.ui`, `reel-guard.ui`, `reel-action.ui`, `reel-fps.ui`, `reel.conf` | the reel's scripts (Classic, her own style, at the dummies and at the Sparring Master; Purify in Action in the arena; First Person) and what an operator does before each |
| `identity_kit.toml`, `inks_linear.txt` | the kit's inks, and as a vertex takes them |
| `elder_fk.py`, `fk_overview.txt`, `fk_zap_idle.txt`, `clash_detail.py` / `.txt` | her body, the wand and the book posed as the client poses them (the Soldier's `fkbase.py`), the book against her mesh |
| `reach_check.py` / `.txt` | whether her arms reach every `SOLVE` target of `clips.toml` |
| `timeline.py` / `.txt` | every tick of the kit at 64 and 20 Hz from the rows; the fields' pulses and Regen's heals on their two clocks |
| `field_check.py` / `.txt` | the fields' rims and fills through each camera, from inside and outside, at 10, 30 and 60 m |
| `colour_check.py` / `.txt` | the kit's layers over the grounds, in linear light, four visions |
| `fx_budget.py` / `.txt` | triangles and the screen covered by every recipe; four fields down; a fight of sixteen bodies |
| `voices.py` / `.txt` | the kit's sounds against 32 voices and 8 cues a frame |
| `mock.py`, `mock_levels.txt` | writes `kit_wav.toml` and renders it into `audio/A8/kit-mock.wav` from the game's own renders of the 37 patches and hers; each group's loudness |
| `shotlist.txt` | where each beat of the reel falls in its burst, frame by frame |
| `NOTES.md` | where the work stood, as it went (for whoever picks this up) |

## 0. Conventions

### 0.1 What this is

A coder builds each package of the kit (sound sets, effect recipes, the telegraphs and fields, the
status marks, the guard, the clips) from this page without deciding anything about look, sound or
motion: every size, colour, time, pitch and pose is here or in the data beside it. What a coder
still decides is how to write it, never what it shows. Timing is the server's (FEEL.md 1, START.md
1): every beat starts on a tick the zone already has; nothing here hides, shortens or lengthens a
cast. Combat numbers are the rows', quoted, never changed; no number of any row of hers is
proposed to change.

### 0.2 What is used from the first two kits, unchanged, and which rule where they differ

From SORCERESS-KIT.md and SOLDIER-KIT.md with the architect's answers at the ends of
`reports/2026-12-24-A4-…` and `reports/2026-12-24-A6-…`, used as they are:

- **Inks** are the identity's sRGB, three tones each (C core, M main, E edge), converted once to
  linear light before a vertex (`render.rs` `linear`). Alpha is coverage and is not converted.
- **Friend or foe is a rim's pattern** on a band standing on the shape's outer edge: the own
  whole, an ally's dashed (40 u on, 24 off), a foe's in teeth (16 u wide, 8 tall, one every 16 u);
  the fill and the rim take the ink of what the ability is, whoever uses it.
- **A telegraph's five parts**, drawn in this order: the faint fill, the filled part, the front
  (when it reaches the rim, the spell lands), the rim, the side's pattern.
- **An ability whose point is a status takes the status's ink** (her heals: 0.6 says how).
- **Another body's area is drawn from its own tick**, and its cast's telegraph from its first CAST
  sample naming the ability (`acting`).
- **Distance**: 2.2 px a unit at 10 m (320 u), 0.73 at 30 m, 0.37 at 60 m at 1920x1080 with 75 deg
  of vertical field; beyond 1,200 u no small parts (no teeth, no motes, no leaves, no thorns);
  heard with gain 1/(1 + d/256), 0.44 at 10 m, 0.21 at 30 m, 0.12 at 60 m, nothing beyond 2,048 u;
  late by up to 1 tick at 30 m and 5 ticks at 60 m in a fight zone (64 Hz), 1 tick at 60 m in the
  town (20 Hz).
- **Primitives** (`fx.rs`, 7.5 deg segments; the recipes' package adds the 15 deg step for rings
  of 64 u or more and her `tongue`): `glint` 4 triangles, `streak` 2, `sector` and `band` 2 a
  segment, `line` 2, `wall` 48, `disc` 20. This kit adds one shape made of them, the **leaf** (0.5),
  and needs nothing that is not unlit triangles in the one draw call.
- **Curves** `lin`, `in`, `out`, `flare` (SORCERESS-KIT.md 0.6); "a -> b `out` over T" is a value
  going from a to b by the curve over T seconds; `sway` is new here (0.5).
- **Sound**: a beat names a patch, a pitch (the playback step, 0.25 to 4), a gain (times the
  distance's; at most 1), where it is heard from (`at`: one of `sounds.rs`'s places), how it ends
  (`stop`), a `layer`, `most`; in the built form of `assets/content/sounds.toml` (AP5): beats
  `windup strike recovery | cast release travel impact impact_body | hit caught | mark pulse ends
  | cut refused | open parried whiff`; a status's beats are its set's, `status/<name>`. Families
  before new patches: her kit uses today's twenty and the first kits' seventeen first (3).
- **A hit is heard on every struck body within hearing**, by damage kind, from the zone's word; the
  0.3 s gap between one body's hits stays for harm over time only (the A6 answer 7), so Briar
  Patch's pulse is under it (2.3).
- **The hold of a pose and the camera's jolt** (AP10) belong to blows: of her kit, only the knife
  (First Person, light: no jolt). A struck body flinches only at a blow's word, not at a bolt's or a
  pulse's (AP10, confirmed): her Wand's and Thorn Flick's bolts, and Briar Patch's thorns, light
  the body and float its number without a flinch.
- **The anchors are read from the pose each frame** (the A5 answer); a fallback for an undrawn pose
  is given (0.4).
- **A clip is measured on the body's own model with the props' built meshes**, and an arm that
  holds something the library's mannequin does not is keyed (A7's lesson: the library's free arm
  wrecks every library clip on a body that holds something in the other hand). Key times fall on
  frames. The first drawn frame of a stance is 14 % of the way (the 0.12 s fade).

**Where the two kits differ, which rule this one follows:**

| Rule | Sorceress | Soldier | Here, and why |
|---|---|---|---|
| A telegraph's fill | the ink's M (fire M at 0.10 to 0.34) | the kind's C, light (blunt's M vanishes on the yard's flagstones: 3.7 against 14.8) | **by what the field does**: a helpful field is filled in Grass's C (it lightens the floor), a harmful one in Grass's E (it darkens it). Lightness is the one cue that survives every colour vision, and the two fields are both Grass by the brief's rule (0.6), so their fills must part by more than hue (`colour_check.txt`: side by side on the same ground the two fills differ by 6.4 to 18.4 CIEDE2000 over the eight grounds in four visions, a tint; the harmful rim's dark lower stripe against the helpful rim's light one by 43.7 to 44.8: where a fill is weak the rim carries it) |
| A rim's height | 8 u | 8 u, 12 u for a heavy blow | **8 u**: nothing of hers is heavy (0.5); a field's rim stands 8 u, as the Seal's, for its whole ten seconds (2.3) |
| The guard's ink | parry (her band and star) | parry (the Shield Wall's band, a block's flash) | **parry**, the family that turns a blow; the book's own matter is in its flecks and its sound (2.4) |
| A focus's block sound | (none) | `shield_iron` 1.60, 0.60: "a weapon's or a focus's guard rings in iron alone" | **rejected for the focus**: it is a book of boards and paper (`items.toml`: "KayKit's closed spellbook", ours since 2026-12-24); a knock of board with the pages' flutter (2.4, 3): iron stays the blade's guard |

### 0.3 Her body, her wand, her book (measured on the bundle's own files)

`fk_overview.txt`, from `assets/built/content/avatars/elder.gmm` (her look `elder`: "the woman, white
hair in buns, in dun with a shawl, 7.5% shorter", `avatars.toml`) and `props/wand.gmm`,
`props/focus.gmm`, posed as `gm-model` poses (`elder_fk.py` on the Soldier's `fkbase.py`):

- **Her body**: the caster's frame, a capsule r 13 by 56 tall; the eye 46 u over the feet (the
  hull's, whatever the model); her mesh 52.7 u tall (8,313 vertices, 8,692 triangles); the hips
  27.6 u; the head bone 45.9; the shoulders 4.7 u either side of her centre line; 16.5 u from the
  shoulder to the hand's prop pivot (`prop_r`, `prop_l`, both at z 41.9 in the rest pose). Units:
  32 u = 1 m; her frame +X forward, +Y left, +Z up, the origin on the floor between her feet.
- **The wand** (`items.toml`: `fit = { turn = [90, 0, 0], scale = 0.5 }`, baked into the built
  mesh): in the prop's own space the grip at the origin, the butt at x -4.3, the tip at
  **(11.2, -0.7, 0)**: 11.2 u of wand past the hand (35 cm), 2.6 u thick at most, 150 triangles.
  Points used below: `TIP` (11.2, -0.7, 0), `SHAFT` (5.6, -0.3, 0).
- **The book** (the focus, held by `prop_l` with the left grip; `fit = { move = [0.09, 0, 0], turn
  = [90, 0, 90], scale = 1.0 }`: "carried by its spine, a board out"): a box 8.5 (prop X) by 6.8
  (prop Y) by 2.4 u (prop Z), from y -0.5 to 6.2: it stands out of the hand along the prop's +Y; its
  covers face the prop's ±Z. Points: `BOOK` (0, 2.9, 0), its centre; `BOOK_N`, its outer cover's
  normal, the prop's +Z (at ease it faces out to her left: (0.36, 0.93, 0.03)); `BOOK_TOP` (0, 6.2,
  0), the edge opposite the spine.

**At ease** (`idle`, the wand hold has no idle of its own: it plays everybody's): the wand hangs
in her right hand, its tip at (5.3, -6.0, 34.6), pointing forward and down; the book at her left
hip, its centre (2.4, 4.8, 22.9), its cover out to her left, its far edge pointing forward and
down ((0.58, -0.20, -0.79)) **with its lower corner 1.1 u inside her left thigh** (20 of her
vertices; `clash_detail.txt`). The kit's clips start and end on a carried idle that clears it (1.0,
`clips.toml` `idle_focus`).

**Casting today** (`zap`, every cast of hers with the wand: the library's left-handed quick cast
mirrored, `point = { on = "across", at = 0.20 }`): the wand arm rises and points forward, the tip
at (28.5, -4.4, 41.9) on the strike mark 0.20 s; **the library's free arm swings her book behind
her hip**, its centre at (-10.0, 8.6, 24.7) from the first frame to the last (`fk_zap_idle.txt`):
from Action's camera behind her it is the one thing of her left side that moves, and it moves the
wrong way. Every cast of hers keys the left arm (1.0).

### 0.4 Anchors

Read every frame from the pose the body is drawn in (`prop_attach` for the wand, `prop_attach_left`
for the book, a bone's skinned pivot), as `Avatars::push` has them:

| Anchor | Where | How the client knows it |
|---|---|---|
| `TIP`, `SHAFT`, `GRIP` | the wand's points (0.3) and the grip | `prop_attach` times the prop point |
| `BOOK`, `BOOK_N`, `BOOK_TOP` | the book's centre, its outer cover's normal, its far edge | `prop_attach_left` times the point; the normal is the prop's +Z turned |
| `PALM_R`, `PALM_L` | the `prop_r` / `prop_l` pivot as posed | the skin of the pose |
| `FEET`, `CHEST`, `OVER` | her feet; 32 u up (`fx.rs` `chest_of`); 66 u up | the body (the frame's, not the model's: she is 52.7 u tall, so `OVER` is 13 u over her hair) |
| `EYE` | 46 u over her feet | the body |
| `SPAWN` | where her bolts begin: the eye plus 16 forward, 4 right, 2 down, (16, -4, 44) from her feet (`spawn = { weapon = [16, 4, -2] }` on every bolt of hers) | `resolve_origin`, as `own_launches` does |
| `AIM` | where a field will land (2.3, 2.5) | a client twin of `Zone::aim_point` (under the Classic target within 500 u and in sight; else the first surface or body on her view within 500 u, dropped to the floor) |
| `AREA` | where the zone put an area: its centre on the floor | the area's spawn record (`SpawnInfo::Area`: owner, the kit's index, radius, `harmful`) |
| `IMPACT`, `HIT` | where a bolt ended; where a hit's word says it landed | the drawn bolt's end; `Hit.at` |
| `BODY` | a body that a heal or a cleanse reached: its feet, its chest (32 up) and its head (`OVER` less 14: 52 up) | the body |

When a pose is not drawn (a body beyond the model cache's reach) the anchors fall back to the
cast's strike in her yaw frame: `TIP` (28.5, -4.4, 41.9) (`zap`'s strike; the keyed clips keep it
within 3 u, 1.0), `BOOK` (6, 9, 34) (the book held before her left side, 1.0), `PALM_R` = `TIP`
less 11 along her facing.

### 0.5 Weight, and the leaf

**Weight.** The A6 answer's classes (light: a wind-up of 120 ms or less; heavy: the row's `heavy`
or a wind-up of 250 ms or more). Her one blow is the knife (100 ms: light): its trail is the narrow
one, its hold one tick, no wind-up sound, no jolt (SOLDIER-KIT.md 1.12, as it stands). Her casts are
not blows: none holds, none jolts, none is heavy.

**The leaf** (Grass's "paired small leaves", IDENTITY 2): a shape of two triangles, a diamond whose
long axis is its length `l` and whose width is 0.45 `l`, the base end C and the tip end M, laid
facing the eye about its stem point: it is a `streak` from stem to tip with a half-width 0.22 `l`
at its middle and 0 at both ends, which `streak` cannot taper, so it is drawn as two triangles of
its own (the `tongue`'s kind: one triangle each, stem to the widest points to the tip). **2
triangles.** A pair is two leaves from one stem at ±35 deg off the stem's way: 4.

**`sway`**: an angle or offset factor `sin(2 pi * 1.0 * s + phi)`, s in seconds, phi = 2.4 k + 0.7
key for the leaf's or thorn's index k and the body's key: Grass "sways at 1 Hz" (IDENTITY 2),
never two in step.

### 0.6 Inks, and the heal in Grass's ink

| Ink | C / M / E (sRGB) | Linear (the vertex) | Used for |
|---|---|---|---|
| grass | 200,255,190 / 60,205,115 / 15,80,40 | 0.578,1,0.515 / 0.045,0.611,0.171 / 0.005,0.080,0.021 | Briar Patch and Thorn Flick (their rows' aspect, Grass); **every heal of hers**: Mend's dart and its landing, Regen's mark and pulses, Purify, Healing Spring |
| blunt | 235,228,215 / 158,144,130 / 60,52,45 | 0.831,0.776,0.680 / 0.342,0.279,0.223 / 0.045,0.034,0.026 | the Wand's bolt of force (its row's damage type: blunt, no aspect) |
| slash | 255,255,255 / 235,242,250 / 80,95,125 | 1,1,1 / 0.831,0.888,0.956 / 0.080,0.114,0.205 | the knife (First Person) |
| parry | 255,255,255 / 255,246,220 / 120,96,60 | 1,1,1 / 1,0.922,0.716 / 0.188,0.117,0.045 | the Block: its band, its flash |
| page | 250,242,222 / 214,198,160 / 96,78,52 | 0.956,0.888,0.731 / 0.672,0.565,0.352 / 0.117,0.076,0.034 | the book's flecks when a blow is taken on it (new, no element: paper) |
| a status's | its M (`identity_kit.toml` `[status_ink]`: Burning fire, Chill water, Bleed blood, Slowed ground, Weakened grass, Exposed air, Silenced silence, Shock electric, Root grass, Taunt red) | `inks_linear.txt` | **a status lifted** is thrown off in its own ink (2.2) |

**Her heal is drawn in Grass's ink, and not in the one green every heal has today** (the brief).
Today a heal shows only as the number, in a lime green (`fx.rs` `Blow::Healed`, the vertex [0.45,
1.0, 0.50]) for every heal of every body; IDENTITY 2 proposed a separate pale *heal* ink (180,250,180
/ 240,255,240 / 30,110,60) for every heal, which is the same idea: one green for all. Three of her
four heals have no element in their rows (Mend, Purify and Healing Spring name no `aspect`; only
Briar Patch is Grass), and their point is a status, Regen (and the Cleanse), so by the rule "an
ability whose point is a status takes the status's ink" the ink is Regen's. **Proposed: Regen's
ink is Grass's three tones** (growth is Grass's: "grows out of the ground over 120-200 ms, sways at 1
Hz", IDENTITY 2), and the Cleanse's too. So every heal of hers, and every Regen on any body, is
Grass's; IDENTITY's heal ink is not used (it lies 14.6 CIEDE2000 from grass, the closest pair of the
ten inks: a second green that a watcher would have to learn for nothing). The number stays the
HUD's lime green: it is the HUD's word "healed" (LOOK.md 13.8), drawn over every body alike, and the
A4 answer keeps a colour of today that no recipe replaces.

**Harm and help in one ink.** Briar Patch (harm) and Healing Spring (help) are then both Grass. They
are told apart by more than colour, in this order (2.3): **lightness** (a helpful field is drawn in
Grass's light half, C over M: it lightens the floor; a harmful one in its dark half, E under M: it
darkens it), **shape** (thorns, hard and angular, against motes and rings, soft and round),
**motion** (thorns stand still and jab at a pulse; motes rise without end and a ring rises at a
pulse), and **sound** (a dry crackle of thorns against a rising chime). The rim's pattern says
whose the field is, never what it does.

### 0.7 What reading her clips and rows corrected

1. **Three of her heals have no element.** KITS.md and the brief call her kit Grass; her rows give
   Grass only to Briar Patch (and Thorn Flick, the bare hands'). Mend's dart is a packet of amount
   0 and type blunt; Purify's and Healing Spring's areas carry no damage. So "her heal in Grass's
   ink" is a rule about Regen, not about an element (0.6).
2. **The library's free arm swings her book behind her** in every cast (`zap`: the book's centre
   at x -10, 8.6 u to her left, from the first frame to the last), and at ease the book's lower
   corner is 1.1 u inside her left thigh (0.3). Every clip of hers keys the left arm (1.0).
3. **Her bolts start at her fist, 12.5 u behind the wand's tip.** `SPAWN` (16, -4, 44) is 2.2 u
   from the grip at `zap`'s strike, the tip (28.5, -4.4, 41.9) 12.5 u further on. At 2,000 u/s (the
   Wand) a bolt passes the tip in 6 ms, at 1,600 (Mend) in 8 ms: inside the first frame. So the
   release is drawn at `TIP` and the bolt's streak starts there (its tail never behind `TIP`): the
   eye sees the bolt leave the wand.
4. **Briar Patch's comment is stale**: "a patch of thorns ... for 6 s ... Regen 30/s" over a row of
   10,000 ms and Regen 3. The row is the truth: 10 s, 1 grass a second to everyone in it, Regen 3 for
   1.5 s refreshed each second to her side.
5. **Two clocks in a field.** A field pulses on its spawn tick and every 1,000 ms after (11 pulses,
   0 to 10 s; the zone removes it on its last: `zone.rs` `pulse_areas`); Regen heals on the zone's
   whole seconds (`now % hz == 0`, `pulse_dots`), whoever laid it. So in Briar Patch a body takes
   the thorns on the field's second and the heal on the zone's, up to a second apart: two beats,
   each drawn on its own word (2.1, 2.3).
6. **A heal is told only where health came back.** The zone sends `Healed { source, target, amount
   }` to everyone in the zone at each Regen pulse, and only when health was restored ("healing a
   full body is not healing"). A Mend on a whole body shows its landing and its mark and no pulse.
7. **No body's whole health is known for a player.** Health rides on the wire for the own party,
   creatures and the client's target (`session.rs`), but the HUD draws a bar only where it knows
   the whole (a creature's from the content, a companion's from the zone): no party mate's, no
   teammate's, not a player target's. 2.1 says what the kit needs.
8. **A cleanse is never on the wire** (`Status::Cleanse` is instant, never stored): it is told by
   the cleansable bits that clear on the bodies a cleanse's pulse reached (2.2). Cleanse takes every
   dispellable status that is no boon: Slow, Root, Bleed, Burn, Chill, Shock, Silence, Weaken,
   Expose, Taunt (and Knockdown or Launched where laid dispellable); never a blow's stagger.
9. **Her Block halves a blow in 120 deg** (`brace`: mitigation 0.5, 1 stamina a blow, bolts not
   stopped): half of a 1-point blow is still 1 (T4: "being struck with the guard up looks and sounds
   as being struck without it"). The block is told by look and sound, never by the number (2.4).
10. **The focus has no hold.** `[holds]` names no `focus`, so its hold is `OTHER` and her guard is
    the procedural shield arm (`anim.rs` `GUARD`). The kit adds the hold and its row (`clips.toml`).
11. **An instant area stays 100 ms after its pulse** (`INSTANT_AREA_ECHO_MS`), so Purify's area is
    in one or two snapshots at 20 Hz (two ticks) and seven ticks at 64 Hz: enough to be drawn from
    its tick by another client.

## 1. The kit, ability by ability

Each ability below has its row's numbers, its time line at 64 Hz and at 20 Hz (`timeline.txt`), and
per beat its body, its world, its sound, what the body it lands on shows and keeps, what a miss is,
and what an onlooker gets at 10, 30 and 60 m. The world's layers are drawn in the order listed;
`recipes.toml` holds each with every number, `sounds.toml` each sound, `clips.toml` each clip row.
`S` is the press tick: a cast is in its CAST stance for ticks `S` to `S+n-1` and releases on `S+n`;
`u` is the cast's progress, 0 at its first tick and 1 at its release.

### 1.0 What every cast of hers shares

- **Her keys** (T4, `calibration/c-cal.log`): Classic 1 Wand, 2 Mend, Shift Block, 3 Purify, 4 Briar
  Patch, 5 Healing Spring; Action the left button, the right button, X, 1, 2, 3; First Person 1 Wand,
  2 Mend, 3 the knife, 4 Purify, 5 Healing Spring (no guard, no Briar Patch: KITS.md 2).
- **A cast shows from its first tick** on the body (its clip, 1.0's rows) and in the world (its glow
  at `TIP`, the book's at `BOOK` for the heals, the true circle of an area: 2.3): the own body's from
  the press (its predicted script), another's from its first CAST sample naming the ability
  (`acting`). Today nothing glows and nothing is drawn before an area lands (T4 2).
- **A cast's glow is gone the frame its cast ends**, released or cut. A cut cast (damage: every row
  of hers is `interrupt = "on_damage"`; a stagger; a death) shows a **wilt** at `TIP`: two leaves
  falling from it (l 4, grass E, 0.8 -> 0 over 0.35 s, falling 60 u/s^2; 4 triangles; for the Wand a
  blunt puff instead: a glint r 5, blunt M 0.5 -> 0 in 0.20 s), heard as the set's `cut` line, its
  charge stopped (the stoppable voice, SORCERESS-KIT.md 6). The own body knows the cut when its
  predicted script stops or at the reconciliation; another body by its CAST stance ending before
  its release tick, with one far band's interval of slack (6 ticks at 64 Hz, 2 at 20 Hz).
- **Her clips key the book's arm** in every cast (0.3, 0.7 item 2): the book is never behind her.
  Each clip starts and ends on the carried idle `idle_focus` (the idle's own rotations, the left arm
  moved out until the book clears her thigh by 1 u: `clips.toml`). The stretch of each clip (its
  strike over the cast's time) is within x1/3 to x3: the Wand x1.60 at 64 Hz and x1.33 at 20 Hz, Mend
  x1.28 and x1.33, Purify x1.31 and x1.33, the two fields x1.28 and x1.33, Thorn Flick x1.83 and x2.00.
- **A bolt's release is drawn at `TIP`** and its streak never reaches behind it (0.7 item 3).
- **Nothing of hers holds a pose or jolts the camera**; a body her bolts strike is lit and its number
  floats, and it does not flinch (a bolt's word: AP10).
- **The Classic walk** (MODES.md 5.3): out of range or unseen, she walks to the target or the placed
  point; the glow, the charge and the circle begin at the press of the script, never while she walks.
  The placed field's circle is drawn before that, from the key (2.5).

### 1.1 Wand (`wand`)

**The row.** A bolt at 120 ms from `SPAWN`: 2,000 u/s, radius 3, gravity 0.05, 3 s of life (6,000 u),
spread 0.3 deg; 4 blunt, knockback 50, stagger 8. Cooldown 0.7 s; cut by damage; she moves at 0.8x
while it runs. No aspect: a bolt of force, the same for any build that holds a wand.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+7 (8 ticks, 125 ms) | S to S+2 (3 ticks, 150 ms) | `wand_zap` to its strike | a pale glow at `TIP` | today's `cast`, pitched to the cast (2.40 / 2.00), gain 0.22 |
| Release | S+8 | S+3 | the strike: the wand points at the aim; the book held before her waist | a flash and a ring at `TIP` | `blunt_swing` 1.85, 0.55 + `launch` 1.40, 0.20 |
| Travel | from S+8: 140 u in 70 ms (4.5 ticks) | 1.4 ticks | | a white orb with a short streak | none |
| Impact | where its drawn flight ends | the same | | blunt's ring at `HIT`; on the world a smaller ring and dust | `blunt_hit` 1.25, 0.75 (the world 1.45, 0.45) |

**Body.** `wand_zap` (`clips.toml`): today's `zap` (the library's quick cast mirrored into the right
hand, `point = { on = "across", at = 0.20 }`: the wrist turned so that the wand points at what it is
cast at), with the left arm keyed: from `idle_focus`'s arm at 0.00 to the book held before her left
hip at the strike (0.20 s: `BOOK` at (8, 8, 30), its cover turned out to the front-left, normal
about (0.6, 0.8, 0)), back to `idle_focus` by 0.47 s. The right arm is the library's: the tip at
(28.5, -4.4, 41.9) on the strike, 12.5 u past `SPAWN`. **SOLVE** (the clip designer, on `elder.gmm`):
the left arm's keys at 0.00, 0.10, 0.20, 0.33, 0.47 for those places, no vertex of hers inside the
book (`clash_detail.py`), the elbow a hinge.

**World.**

**cast** (CAST: 8 ticks at 64 Hz, 3 at 20 Hz):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| halo | glint | TIP | 1 | r 4 -> 8 in | blunt.M | 0.30 -> 0.50 | grows with u | 4 |
| core | glint | TIP | 1 | r 1.5 -> 3 in | blunt.C | 1.0 | grows with u | 4 |
| | | | | | | | at its largest | **8** |

**release** (0.10 s from the release tick):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| flash | glint | TIP | 1 | r 10 | blunt.C | 0.9 -> 0 out over 0.08 s |  | 4 |
| ring | streak | round TIP, facing the eye | 8 | r 3 -> 10 out over 0.10 s, length 3, half-width 0.8 | blunt.C | 0.8 -> 0 | spreading | 16 |
| | | | | | | | at its largest | **20** |

**travel** (the bolt's flight (2,000 u/s)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| halo | glint | the bolt | 1 | r 15 (radius x 5) | blunt.M | 0.30 |  | 4 |
| head | glint | the bolt | 1 | r 7.2 (x 2.4) | blunt.C | 1.0 |  | 4 |
| streak | streak | back along its way, never behind TIP | 1 | length min(64, flown), half-width 3 | blunt.M at 0 -> blunt.C at 0.85 |  | today's bolt() with blunt's inks | 2 |
| | | | | | | | at its largest | **10** |

**impact, a body** (0.20 s from the drawn end):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| ring | streak | a ring facing the eye about HIT | 12 | r 4 -> 18 out over 0.15 s | blunt.C | 0.85 -> 0 lin |  | 24 |
| dome | glint | HIT | 1 | r 10 | blunt.C | 0.8 -> 0 over 0.08 s |  | 4 |
| | | | | | | | at its largest | **28** |

**impact, the world** (0.40 s):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| ring | streak | a ring facing the eye about IMPACT | 8 | r 3 -> 12 out over 0.12 s | blunt.C | 0.7 -> 0 |  | 16 |
| dust | streak | IMPACT, radial | 4 | 3 -> 10 out, length 4 | blunt.M | 0.6 -> 0 over 0.40 s |  | 8 |
| flash | glint | IMPACT | 1 | r 8 | blunt.C | 0.7 -> 0 over 0.08 s |  | 4 |
| | | | | | | | at its largest | **28** |

**Sound.** A short bright chirp from the press (today's rising `cast` tone at 2.4 times its speed:
125 ms, ending on the release), stopped at the release; the release a soft thump of force, with
today's launch under it; the impact by its damage kind, blunt (the staff's `blunt_hit` a little
higher: the wand's is the lighter blow of the two). On a body the impact is the hit's sound: the
zone's word adds none. `sounds.toml` `wand`.

**Struck.** At its drawn impact the body is lit (0.14 s), its number floats (gold for the own
hand's, small and pale for another's), blunt's ring stands round the point. No mark.

**A miss.** No ring on a body, no number: the bolt flies on (spread 0.3 deg) and ends on what it
meets in the world's smaller ring and dust and the quieter impact; a bolt that meets nothing is out
of sight (and hearing) long before its 6,000 u.

**Onlookers.**

| | 10 m (320 u) | 30 m (960 u) | 60 m (1,920 u) |
|---|---|---|---|
| The cast glow | halo r 18 px | r 6 px | r 3 px |
| The orb | halo r 33 px, streak up to 141 px | r 11, 47 px | r 6, 24 px |
| The impact on a body | ring r 40 px | r 13 px | r 7 px |
| Heard (gain x distance) | chirp 0.10, release 0.24, impact 0.33 (at its place) | 0.05, 0.12, 0.16 | 0.03, 0.07, 0.09 |
| Late by (64 Hz / 20 Hz) | 0 / 0 | up to 1 tick (16 ms) / 0 | up to 5 ticks (78 ms) / 1 tick (50 ms) |

### 1.2 Mend (`mend`), on another body

**The row.** A dart at 150 ms from `SPAWN`: 1,600 u/s, radius 6, gravity 0.1, 3 s of life, spread 0.3
deg; a packet of amount 0 (not an attack); on a hit, **Regen for 8 s, 5 a pulse** (refreshed, one
stack) on whatever it hits. Cooldown 2 s; 1 focus; cut by damage; 0.7x while it runs. Her second
move (2 in Classic, the right button in Action, 2 in First Person). Specified on another body: it
cannot be cast on herself (T4 3, on the first owner's list), and it heals foes too (on the list).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+9 (10 ticks, 156 ms) | S to S+2 (3 ticks, 150 ms) | `mend_lift` to its strike: the book comes up | the green glow at `TIP`, a leaf pair unfurling, the book's glow | today's `cast` pitched to the cast (1.92 / 2.00), gain 0.28 |
| Release | S+10 | S+3 | the strike: the wand at the friend, the book held up before her chest | a flash and three leaves at `TIP` | `boon_land` 1.45, 0.50 |
| Travel | from S+10: 140 u in 88 ms (5.6 ticks), 320 u in 200 ms | 1.8 and 4.0 ticks | | the dart: a seed of light, two leaves round it, motes rising behind | none |
| Impact on a body | where its drawn flight ends | the same | | **the bloom** (2.1): leaves opening at `HIT`, a ring rising up the body, motes | `heal_rise` 1.00, 0.85 |
| Mark | Regen, 512 ticks (8 s) | 160 ticks | | Regen's motes rising (2.1) | each pulse: `heal_rise` 1.30, 0.28 |

**Body.** `mend_lift` (`clips.toml`): `wand_zap`'s right arm; the left arm brings the book up before
her chest as the wand points: at the strike (0.20 s) `BOOK` at (10, 6, 37), its cover toward the one
she mends (normal about (0.95, 0.2, 0.2)) and its far edge up (`BOOK_TOP` over `BOOK`); held to 0.30 s;
back to `idle_focus` by 0.47 s. A healer's gesture before the dart leaves: the book raised is what
tells Mend from the Wand on her body at 10 m (the book's centre moves 14 u up and forward, 31 px at
10 m) and from behind, where the wand's tip is hidden by her. **SOLVE**: the left arm's keys at
0.00, 0.10, 0.20, 0.30, 0.47.

**World.**

**cast** (CAST: 10 ticks at 64 Hz, 3 at 20 Hz):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| halo | glint | TIP | 1 | r 4 -> 9 in | grass.M | 0.35 -> 0.55 | grows with u | 4 |
| core | glint | TIP | 1 | r 1.5 -> 3 in | grass.C | 1.0 | grows with u | 4 |
| a leaf pair unfurling | leaf pair | TIP, the stem along the wand | 1 | l 2 -> 5 out | grass.M -> grass.C | 0.9 | opens with u, sway 5 deg | 4 |
| the book's glow | glint | BOOK | 1 | r 4 -> 7 in | grass.C | 0.30 -> 0.45 | grows with u | 4 |
| | | | | | | | at its largest | **16** |

**release** (0.12 s):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| flash | glint | TIP | 1 | r 8 | grass.C | 0.85 -> 0 out over 0.10 s |  | 4 |
| leaves | leaf | TIP, flung forward at -25, 0, +25 deg | 3 | l 4, 60 u/s | grass.M -> grass.C | 0.9 -> 0 |  | 6 |
| | | | | | | | at its largest | **10** |

**travel** (the dart's flight (1,600 u/s)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| halo | glint | the dart | 1 | r 18 (radius 6 x 3) | grass.M | 0.35 |  | 4 |
| head | glint | the dart | 1 | r 8 | grass.C | 1.0 |  | 4 |
| streak | streak | back along its way, never behind TIP | 1 | length min(80, flown), half-width 4 | grass.M at 0 -> grass.C at 0.8 |  |  | 2 |
| leaves | leaf | orbiting the head at r 7, a turn in 0.25 s, opposite | 2 | l 5 | grass.M -> grass.C | 0.9 |  | 4 |
| motes | glint | its places 0.04, 0.08, 0.12 s ago, risen 10 u/s since | 3 | r 1.5 | grass.C | 0.8 -> 0 with age |  | 12 |
| | | | | | | | at its largest | **26** |

**impact, a body: the bloom** (0.50 s from the drawn end (2.1)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| flash | glint | HIT | 1 | r 12 | grass.C | 0.8 -> 0 out over 0.10 s |  | 4 |
| leaves opening | leaf | stems at HIT, facing the eye, every 72 deg | 5 | tips r 3 -> 12 out over 0.25 s, l 3 -> 9 | grass.M -> grass.C | 1 -> 0 over the last 0.15 s |  | 10 |
| the rising ring | wall | BODY: its feet | 1 | r its radius + 2 (15 for her, 16 for a striker), 4 tall; its foot z 0 -> 40 out over 0.40 s | grass.C | 0.55 at its foot -> 0 at its top; out over the last 0.10 s | rises | 48 |
| motes | glint | round BODY at r 10, every 60 deg | 6 | r 1.6; z 0 -> 36 out over 0.50 s | grass.C | 0.9 -> 0 | rise | 24 |
| | | | | | | | at its largest | **86** |

**impact, the world (a miss)** (0.40 s):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| leaves | leaf | IMPACT, flung 40 u/s, falling 120 u/s^2 | 4 | l 4 | grass.M | 0.9 -> 0 | tumbling | 8 |
| puff | glint | IMPACT | 1 | r 8 | grass.C | 0.6 -> 0 over 0.15 s |  | 4 |
| | | | | | | | at its largest | **12** |

Regen's mark and its pulse, which Mend lays, are in 2.1 (`status/regen`).

**Sound.** The charge from the press (today's tone: every spell of hers but the Grass ones charges on
it, a rising tone, so a heal is heard as a spell, not a weapon), stopped at the release; the release
her kit's rising chime (`boon_land`) quick and high; the dart is silent in flight; its landing on a
body is **the heal's own sound** (`heal_rise`: two sines rising a fifth with a soft shimmer, the
heal family: 3), heard at the healed body; on the world the same, high and quiet.

**On the body it lands on** (a friend, or whatever it meets): the bloom at once (2.1), not lit, no
number (Mend takes nothing; a heal's number comes with each pulse); Regen's mark from the frame its
bit appears; then **at each Regen pulse the zone sends `Healed`**, and the body shows the pulse ring,
the leaf pair and its green number, heard as the pulse (2.1). A body already whole shows the bloom
and the mark and no pulse: the zone says nothing where nothing was healed.

**A miss.** The dart meets the world: four leaves scatter and fall where it struck, a puff, the
quiet chime there; nothing on any body. That a heal missed is seen where it fell.

**Onlookers.**

| | 10 m | 30 m | 60 m |
|---|---|---|---|
| The cast | glow r 20 px; the book's centre moves 31 px; its glow r 15 px | r 7; 10 px; r 5 | r 3; 5 px; r 3 |
| The dart | halo r 40 px, streak up to 176 px | r 13, 59 px | r 7, 30 px |
| The bloom | the ring r 35 px rising 88 px; leaves to r 26 px | r 12 rising 29; r 9 | r 6 rising 15; no leaves (beyond 1,200 u) |
| Heard | charge 0.12, release 0.22, landing 0.37 (at the healed body) | 0.06, 0.11, 0.18 | 0.03, 0.06, 0.10 |

### 1.3 Block with the focus (`brace`)

**The row.** A guard while held: 120 deg about her facing (+-60), half of a blow taken there
(mitigation 0.5), 1 stamina a blow blocked, bolts not stopped (`stops_projectiles = false`), her
move at 0.7x. Shift in Classic, X in Action; none in First Person.

| Beat | When | Body | World | Sound |
|---|---|---|---|---|
| Raised | the GUARD stance's first frame | `ward`: the book raised before her chest, its cover to the front | the guard band at her feet over +-60 deg, its two end posts | `page_flutter` 1.00, 0.30 (the `open` beat) |
| Held | while the key is down | `ward`'s held loop | the band | none |
| A blow blocked | the zone's word of a hit with `absorbed` over 0 | `ward_jolt` laid over the guard: the book knocked 3 u back | the guard's flash about the blow's bearing, a glint at the book, page flecks fluttering off it | `book_block` by the blow's kind (2.4); no bite |
| The guard broken | stamina out, or a stagger while guarding | the stance's stagger | the band shatters; more flecks | `book_block` 0.70, 1.00 + `blunt_hit` 0.60, 0.90; the zone's `stagger` |
| Lowered | the stance's end | back to the idle | the band sinks over 0.10 s | none |

**Body.** `ward` (`clips.toml`, a loop of 2.0 s, played for `state = "guard"` when the left hand
holds the focus: the new hold `focus = ["focus"]`; today the focus's hold is `OTHER` and her guard
is the procedural shield arm, 0.7 item 10): from `idle_focus` the left forearm comes across her
chest and the book stands upright before it by 0.12 s, `BOOK` at (12, 4, 38), its cover facing
forward (normal (1, 0, 0)), its far edge up; the wand arm drawn back to her right hip, the tip low
at (6, -12, 24); the hips 2 u down, the knees bent 15 deg, her weight on the back foot; then held,
the book swaying 0.8 u at 0.5 Hz. The book covers her from z 34.6 to 41.4 (its 6.8 u stood up), her
face over it: a small book held up as a shield, which is what she does. `ward_jolt` (laid over, as
the Soldier's `shield_jolt`): the book 3 u back toward her and the left forearm 12 deg more bent by
0.05 s, back by 0.15 s. **SOLVE**: `ward`'s keys (both arms, the legs by IK as `quicken`'s were) and
`ward_jolt`'s deltas from its first frame.

**World.**

**guard held** (GUARD: rises over 0.06 s from its first frame, sinks over 0.10 s at its end):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the guard band | band | FEET, her drawn yaw +-60 deg | 1 | r 24, z 0 -> 7 (16 segments) | parry.E at its foot -> parry.M at its top | 0.75 -> 0.60 | the side's pattern on it: own whole, an ally's dashed, a foe's teeth 8 wide 5 tall | 32 |
| its ends | straight band | at +-60 deg | 2 | 3 u wide, z 0 -> 12 | parry.C | 0.85 |  | 4 |
| | | | | | | | at its largest | **36** |

**a blow blocked** (0.40 s from the word shown (absorbed over 0)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the guard's flash | band | the band over 30 deg about the blow's bearing | 1 | 1.5 x its height | parry.C | 0.95 -> 0 over 0.15 s |  | 8 |
| at the book | glint | BOOK | 1 | r 10 | parry.C | 1 -> 0 over 0.08 s |  | 4 |
| page flecks | streak | BOOK_TOP, +-50 deg off the blow's way, 70 u/s slowing, falling 40 u/s^2 | 4 | length 2.5, half-width 0.8, turning (sway +-25 deg at 4 Hz) | page.C -> page.M | 1 -> 0 over 0.40 s | flutter down | 8 |
| | | | | | | | at its largest | **20** |

**the guard broken** (0.35 s):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the band shatters | band | its 16 segments | 16 | flung outward 60 u/s, tumbling | parry.M | 0.8 -> 0 over 0.35 s |  | 32 |
| page flecks | streak | BOOK_TOP, all round | 8 | as a block's | page.C -> page.M | 1 -> 0 over 0.45 s |  | 16 |
| | | | | | | | at its largest | **48** |

**Sound.** Raising the book riffles its pages (`page_flutter`, soft); a blow taken on it is the knock
of its boards with the pages' flutter (`book_block`), never the bite of the blow's kind: a block is
told from a hit by ear as by eye. 2.4 has the pitches by the blow's kind, and what goes through.

**The body that blocks** (her): not lit unless part of the blow came through (with mitigation 0.5
part always does: lit at 0.4, the Soldier's rule), its number the HUD's grey (`Blow::Blocked`, which
exists), no flinch: `ward_jolt` in its place. **The striker** holds alone (its blade stopped: AP10's
striker hold on the client's own test, as for any block).

**Onlookers.** The band 15 px tall and its posts 26 px at 10 m, 5 and 9 px at 30 m, 3 and 4 px at 60
m (the Soldier's band at the same height: SOLDIER-KIT.md 2.6); the book raised 16 u from its idle
place, 36 px at 10 m. Heard: the flutter 0.13, 0.06, 0.04; a block 0.37, 0.18, 0.10.

### 1.4 Purify (`purify`), as Action casts it

**The row.** An area at 200 ms at her own feet: a cylinder r 160, 96 tall; **one pulse**: a Cleanse to
her side, and Regen for 6 s, 2 a pulse, on her side; up to 8 bodies, in her sight, herself among
them (`exclude_actor = false`). Cooldown 10 s; 3 focus; cut by damage; 0.7x. Her body skill (3 in
Classic, 1 in Action, 4 in First Person). Specified as Action casts it, where she stands (T4: in
Classic, with a target chosen, it walks to the target first, and with a foe that runs about as its
target it does nothing: on the first owner's list).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+12 (13 ticks, 203 ms) | S to S+3 (4 ticks, 200 ms) | `purify_wash` to its strike: the book before her chest, the wand's tip to its edge | the book's glow; **the true circle at her feet**, its front running out from her to the rim | today's `cast` pitched to the cast (1.48 / 1.50), gain 0.28, at the book |
| Release | S+13 | S+4 | the strike: both arms swept out and down | the wash: a ring spreading to the rim, the walls rising | `cleanse_lift` 0.80, 0.85 + `heal_rise` 0.80, 0.50 |
| Each body reached | the same tick | | | the wash on the body; each status lifted thrown off in its own ink (2.2) | each lift: `cleanse_lift` 1.00, 0.70, the nearest three |
| Mark | Regen, 384 ticks (6 s) | 120 ticks | | Regen's motes | each pulse: Regen's |

**Body.** `purify_wash` (`clips.toml`, keyed on `wand_zap`'s sources, 0.70 s, strike 0.27): from
`idle_focus` both hands come together before her chest by 0.15 s (`BOOK` at (9, 3, 36), its cover
forward; the wand's tip touching the book's far edge, `TIP` at (9, 1, 40)); at the strike both arms
are swept outward and down (`BOOK` at (6, 14, 30), `TIP` at (12, -20, 26), the palms down): the wash
leaving her; held to 0.45 s; back to `idle_focus` by 0.70 s (its tail after the release needs
`after`, AP13; until then the 0.12 s fade). **SOLVE**: both arms' keys at 0.00, 0.08, 0.15, 0.27,
0.45, 0.70; the legs the idle's.

**World.**

**cast** (CAST: 13 ticks at 64 Hz, 4 at 20 Hz):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the book's glow | glint | BOOK | 1 | r 6 -> 12 in | grass.C | 0.45 -> 0.65 | grows with u | 4 |
| its core | glint | BOOK | 1 | r 2 -> 4 in | grass.C | 1.0 |  | 4 |
| the tip | glint | TIP | 1 | r 3 | grass.C | 0.6 |  | 4 |
| | | | | | | | at its largest | **12** |

**cast: the circle at her feet** (CAST (her feet as drawn: it follows her)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| faint fill | sector | FEET | 1 | a disc r 160, 0.6 u over the floor, step 15 | grass.C | 0.10 | whole from the first tick | 48 |
| filled part | sector | FEET | 1 | the disc out to u x 160 | grass.C | 0.20 | with u | 48 |
| the front | sector | FEET | 1 | a ring 4 u wide at u x 160 (running out from her feet) | grass.C | 0.85 | reaches its end on the release | 48 |
| rim, own | band | FEET | 1 | a band on r 160, z 0 -> 8, step 15 | grass.M at its foot -> grass.C at its top | 0.80 -> 0.90 | whole from the first tick | 48 |
| rim, a foe's | band + teeth | FEET | 1 | the lower stripe z 0 -> 4 and 62 teeth 16 wide, 8 tall | grass.M at its foot -> grass.C at its top | 0.80 -> 0.90 | in place of the own rim | 110 |
| rim, an ally's | band | FEET | 1 | the own rim in 15 dashes, 40 u on, 24 off | grass.M at its foot -> grass.C at its top | 0.80 -> 0.90 | in place of the own rim | 90 |
| | | | | | | | at its largest | **192** |

**release: the wash spreads** (0.35 s from the release tick):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| ring wave | sector | FEET | 1 | a ring 6 u wide, r 0 -> 160 out over 0.20 s, step 15 | grass.C | 0.85 -> 0.30 |  | 48 |
| the walls rising | wall | FEET | 1 | r 160, its top z 0 -> 96 out over 0.30 s | grass.C | 0.45 at its foot -> 0 at its top; out over the last 0.05 s | the cylinder the zone tests, shown once | 48 |
| the fills | (the circle's) | FEET | 0 |  |  | out over 0.10 s |  | 0 |
| | | | | | | | at its largest | **96** |

The wash on each body reached and a status lifted are in 2.2 (`status/cleanse`).

**Sound.** The charge at the book (today's tone), stopped at the release; the release is the wash:
the cleanse's bright rising sweep low and wide under the heal's chime, from her feet; every body
whose status the wash lifts sounds the lift (the nearest three); the Regen it lays is heard at its
pulses (2.1).

**On each body it reaches** (2.2): the wash sweeps up the body in 0.30 s; each status lifted is
thrown off in its own ink, its mark gone at once; Regen's motes from the frame its bit appears.
**A Purify that lifts nothing** is still seen and heard (the circle, the wash, the walls and the
release on every body reached): it did reach them.

**Onlookers.** The circle r 352 px at 10 m, 117 at 30 m, 59 at 60 m; its rim 18, 6 and 3 px tall
from the side, and round a body standing in it 19 to 33 px whatever the distance from her (as the
Seal's, `field_check.txt`); the walls 211, 70, 35 px tall. Heard: the release 0.37, 0.18, 0.10.

### 1.5 Briar Patch (`briar`)

**The row.** An area at 300 ms where she aims, within 500 u: a cylinder r 140, 96 tall, for **10 s,
pulsing each 1,000 ms** (11 pulses, the first on the release tick, the last at 10 s, when it is
removed); each pulse **1 grass to every body in it** (her own side and herself too:
`exclude_actor = false`; the thorns hurt everyone a little; since 2026-12-29 foes alone, `hurts = "foes"`), **and Regen 3 for 1.5 s to her side** in
it (refreshed at each pulse while one stays); up to 8 bodies; no sight needed. Cooldown 15 s; 4
focus; cut by damage; 0.5x. Grass. Her weapon skill (4 in Classic, 2 in Action; not in First Person).
In Classic under her target when it is within 500 u and in sight, else placed by a click (2.5).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+19 (20 ticks, 312 ms) | S to S+5 (6 ticks, 300 ms) | `field_plant` to its strike: the wand raised over her right shoulder | a dark glow and three thorns at `TIP`; **the true circle at the aim**, dark, its front running out from the centre (2.3) | `grass_charge` pitched to the cast (1.09 / 1.13), gain 0.55 |
| Strike | S+20 | S+6 | the wand brought down to point at the ground | the thorns burst up; the walls come down; a ring runs out | `thorn_burst` 1.00, 0.95 |
| Pulse | release + 64 k ticks, k 0 to 10 | + 20 k | | the thorns jab, the fill darkens | `grass_hit` 0.80, 0.30 |
| Caught, each pulse | the same tick | | | each body pricked from below; lit, its number | `grass_hit` 1.15, 0.50, the nearest three |
| Her side's Regen | the zone's whole seconds while it holds | | | Regen's mark and pulses (2.1) | Regen's pulse |
| The end coming | the last 2 s (the 9th pulse to the removal) | | | the rim sinks to 3 u, the fill to half | none |
| The end | the removal (the 11th pulse) | | | the thorns wither into the ground | `grass_wither` 1.00, 0.50 |

**Body.** `field_plant` (`clips.toml`, keyed on `wand_zap`'s sources, 0.80 s, strike 0.40): from
`idle_focus` the wand rises over her right shoulder by 0.20 s (`TIP` at (2, -12, 58)) while the book
stays at her hip; at the strike it is brought down to point at the ground ahead (`TIP` at (20, -8,
28), the wand 35 deg under level), her chest leaning 8 deg forward; held to 0.60 s; back by 0.80 s.
It plants: the ground she points at is where the thorns will be. **SOLVE**: the right arm's keys at
0.00, 0.20, 0.32, 0.40, 0.60, 0.80, the spine's lean, the left arm `idle_focus`'s.

**World.**

**cast** (CAST: 20 ticks at 64 Hz, 6 at 20 Hz):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| halo | glint | TIP | 1 | r 4 -> 10 in | grass.E | 0.55 -> 0.75 | grows with u (a dark glow) | 4 |
| core | glint | TIP | 1 | r 1.5 -> 3.5 in | grass.M | 1.0 |  | 4 |
| thorns | thorn | TIP, pointing out every 120 deg facing the eye | 3 | length 3 -> 7 in, half-width 0.9 at the base | grass.E at the base -> grass.M at the tip | 1.0 | grow with u | 3 |
| | | | | | | | at its largest | **11** |

**cast: the circle at the aim** (CAST):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| faint fill | sector | AIM | 1 | a disc r 140, 0.6 u over the floor, step 15 | grass.E | 0.22 | whole from the first tick | 48 |
| filled part | sector | AIM | 1 | the disc out to u x 140 | grass.E | 0.36 | with u | 48 |
| the front | sector | AIM | 1 | a ring 4 u wide at u x 140 (running out from the centre) | grass.M | 0.85 | reaches its end on the release | 48 |
| rim, own | band | AIM | 1 | a band on r 140, z 0 -> 8, step 15, in two stripes: z 0 -> 4 and z 4 -> 8 | z 0 -> 4 grass.E -> grass.M; z 4 -> 8 grass.M -> grass.C | 0.85 -> 0.90 | whole from the first tick | 96 |
| rim, a foe's | band + teeth | AIM | 1 | the lower stripe z 0 -> 4 and 54 teeth 16 wide, 8 tall | z 0 -> 4 grass.E -> grass.M; z 4 -> 8 grass.M -> grass.C | 0.85 -> 0.90 | in place of the own rim | 102 |
| rim, an ally's | band | AIM | 1 | the own rim in 13 dashes, 40 u on, 24 off | z 0 -> 4 grass.E -> grass.M; z 4 -> 8 grass.M -> grass.C | 0.85 -> 0.90 | in place of the own rim | 78 |
| | | | | | | | at its largest | **240** |

**strike: the thorns burst** (0.30 s from the release tick (another's: the area's tick)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| thorns | thorn + its light edge | 16 clusters of 3 inside the circle: r = 140 sqrt((k + 0.5) / 16), bearing 137.5 k deg | 48 | height 0 -> 6..10 (by cluster) out over 0.12 s, half-width 1.4 at the base, leaning out 15 +- 10 deg | grass.E at the base -> grass.M at the tip; the edge grass.C | 1.0; the edge 0.5 -> 0.7 | burst up | 96 |
| the walls come down | wall | AIM | 1 | r 140, height 96 -> 0 in over 0.25 s | grass.E | 0.55 at its foot -> 0 at its top | the cylinder the zone tests, shown once, falling | 48 |
| ring wave | sector | AIM | 1 | a ring 6 u wide, r 0 -> 140 out over 0.15 s | grass.M | 0.8 -> 0 |  | 48 |
| | | | | | | | at its largest | **192** |

**the field, 10 s** (from the strike to the removal):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| fill | sector | AIM | 1 | a disc r 140, step 15 | grass.E | 0.18 | darkens the floor | 48 |
| rim | band | AIM | 1 | r 140, two stripes z 0 -> 4 and 4 -> 8 (the side's pattern on it, as the cast's) | z 0 -> 4 grass.E -> grass.M; z 4 -> 8 grass.M -> grass.C | 0.80 -> 0.90 | its dark lower stripe says harm | 96 |
| thorns | thorn + its light edge | the strike's 48 | 48 | height 6..10, sway +-3 deg | as the strike's | 1.0 | still; jab at a pulse | 96 |
| | | | | | | | at its largest | **240** |

**pulse (each of 11)** (0.30 s from the pulse's tick):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the thorns jab | (the field's) | AIM | 0 | height x 1.6 over 0.06 s, back out over 0.20 s |  |  |  | 0 |
| the fill darkens | (the field's) | AIM | 0 |  | grass.E | 0.18 -> 0.34 -> 0.18 flare over 0.25 s |  | 0 |
| | | | | | | | at its largest | **0** |

**a body hurt at a pulse** (0.25 s from the word shown):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| pricks | streak | under HIT, at its feet, pointing up into its shins | 3 | length 4 -> 10 out over 0.10 s, half-width 0.8 | grass.E -> grass.M | 1 -> 0 |  | 6 |
| a dark glint | glint | HIT | 1 | r 6 | grass.E | 0.7 -> 0 over 0.15 s |  | 4 |
| | | | | | | | at its largest | **10** |

**the end coming, and the end** (the last 2 s (from the 9th pulse), then 0.40 s from the removal):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the rim sinks | (the field's) | AIM | 0 | height 8 -> 3 lin over the last 2 s; -> 0 over 0.25 s at the removal |  |  |  | 0 |
| the fill fades | (the field's) | AIM | 0 |  |  | x (1 -> 0.5) lin over the last 2 s; -> 0 over 0.40 s |  | 0 |
| the thorns wither | (the field's) | AIM | 0 | sway at 0.5 Hz over the last 2 s; height -> 0 in over 0.40 s | the tips M -> E | 1 -> 0 over the last 0.15 s | into the ground | 0 |
| | | | | | | | at its largest | **0** |

**Sound.** A woody creak swelling from the press (`grass_charge`, Grass's charge: a triangle wave
rising with a rustle), stopped at the strike; the strike a crack of thorns bursting from the ground
with a rustle (`thorn_burst`); each pulse a dry crackle at the field (quiet); each body pricked a
small snap by Grass's hit (the nearest three); the end a falling creak as the thorns go back into the
ground. A body of her side is healed between the pricks at the zone's seconds, heard as Regen's pulse.

**Caught.** Every body in it at a pulse, whoever's: pricked from below (three thorns up into its
shins, a dark glint), lit, its number ("Weak!" where Grass is strong against it; T4: Grass on a
Ground dummy and on Water); no flinch (a pulse is not a blow). Her side also carries Regen while in
it and 1.5 s after (two heals more at 20 Hz: `timeline.txt`), shown and heard as 2.1.

**A miss** has no meaning: it lands where she aims. An empty field is drawn and heard the same.

**Onlookers.** The circle r 308 px at 10 m, 103 at 30 m, 51 at 60 m; the rim and the bodies in it as
Purify's; the walls coming down 211, 70, 35 px; the thorns 13 to 22 px tall at 10 m, 4 to 7 px at 30
m, none beyond 37.5 m (the fill and the rim stay). Heard: the strike 0.42, 0.20, 0.11 from the
circle's centre; a pulse 0.13, 0.06, 0.04.

### 1.6 Healing Spring (`sanctuary`)

**The row.** An area at 300 ms where she aims, within 500 u: a cylinder r 160, 96 tall, for **10 s,
pulsing each 1,000 ms** (11 pulses); each pulse **Regen 4 for 1.5 s and a Cleanse to her side** in it;
up to 8 bodies; no sight needed; foes in it take nothing. Cooldown 40 s; 60 % of her focus; cut by
damage; 0.5x. Her signature, the Essence of the wand (5 in Classic, 3 in Action, 5 in First Person).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+19 (20 ticks, 312 ms) | S to S+5 (6 ticks, 300 ms) | `field_raise` to its strike: the book and the wand raised high | the glow and motes at `TIP`, the book's glow; **the true circle at the aim**, light, its front closing on the centre (2.3) | today's `cast` pitched to the cast (0.96 / 1.00), gain 0.32 |
| Strike | S+20 | S+6 | the wand's tip lowered toward the aim, the book still high | the spring wells up: a fountain of motes, a ring out, the walls rising | `heal_rise` 0.75, 0.95 + `spring_bubble` 0.90, 0.55 |
| Pulse | release + 64 k ticks, k 0 to 10 | + 20 k | | a ripple to the rim; the centre flares | `spring_bubble` 1.00, 0.30 |
| Her side, each pulse | the same tick | | | Regen refreshed (its mark; its heals on the zone's seconds); a status lifted where one is (2.2) | Regen's pulse; each lift's |
| The end coming | the last 2 s | | | the rim sinks to 3 u, the fill to half, the motes slow | none |
| The end | the removal | | | a last ripple inward | `boon_end` 0.90, 0.45 |

**Body.** `field_raise` (`clips.toml`, keyed on `wand_zap`'s sources, 0.90 s, strike 0.40): from
`idle_focus` both arms rise by 0.25 s, the book before her face and a little to her left (`BOOK` at
(12, 5, 44), its cover forward), the wand over it pointing up and forward (`TIP` at (14, -6, 58)); at
the strike the wand's tip comes down toward the aim (`TIP` at (22, -5, 37)) while the book stays
high: the spring poured from the book; held to 0.65 s; back by 0.90 s. The book high is what tells
her Spring from her Briar Patch on her body (the book 21 u from its idle place, 47 px at 10 m),
before either lands. **SOLVE**: both arms' keys at 0.00, 0.12, 0.25, 0.40, 0.65, 0.90.

**World.**

**cast** (CAST: 20 ticks at 64 Hz, 6 at 20 Hz):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| halo | glint | TIP | 1 | r 4 -> 10 in | grass.M | 0.40 -> 0.60 | grows with u | 4 |
| core | glint | TIP | 1 | r 1.5 -> 3.5 in | grass.C | 1.0 |  | 4 |
| motes | glint | rising from TIP, 0 -> 10 u on 0.30 s loops, a third apart | 3 | r 1.2 | grass.C | 0.9 -> 0 | rise | 12 |
| the book's glow | glint | BOOK | 1 | r 4 -> 8 in | grass.C | 0.35 |  | 4 |
| | | | | | | | at its largest | **24** |

**cast: the circle at the aim** (CAST):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| faint fill | sector | AIM | 1 | a disc r 160, 0.6 u over the floor, step 15 | grass.C | 0.10 | whole from the first tick | 48 |
| filled part | sector | AIM | 1 | the ring outside the front, (1 - u) x 160 to 160 | grass.C | 0.22 | with u | 48 |
| the front | sector | AIM | 1 | a ring 4 u wide at (1 - u) x 160 (closing on the centre) | grass.C | 0.85 | reaches its end on the release | 48 |
| rim, own | band | AIM | 1 | a band on r 160, z 0 -> 8, step 15 | grass.M at its foot -> grass.C at its top | 0.80 -> 0.90 | whole from the first tick | 48 |
| rim, a foe's | band + teeth | AIM | 1 | the lower stripe z 0 -> 4 and 62 teeth 16 wide, 8 tall | grass.M at its foot -> grass.C at its top | 0.80 -> 0.90 | in place of the own rim | 110 |
| rim, an ally's | band | AIM | 1 | the own rim in 15 dashes, 40 u on, 24 off | grass.M at its foot -> grass.C at its top | 0.80 -> 0.90 | in place of the own rim | 90 |
| | | | | | | | at its largest | **192** |

**strike: the spring wells up** (0.80 s from the release tick (another's: the area's tick)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the well | glint | AIM, flung up 120 u/s and out 40 u/s every 30 deg, falling 120 u/s^2 | 12 | r 2 | grass.C | 1 -> 0 over 0.8 s | a fountain | 48 |
| ring wave | sector | AIM | 1 | a ring 6 u wide, r 0 -> 160 out over 0.30 s | grass.C | 0.85 -> 0.30 |  | 48 |
| the walls rising | wall | AIM | 1 | r 160, its top z 0 -> 96 out over 0.30 s, then out over 0.20 s | grass.C | 0.45 at its foot -> 0 at its top | the cylinder, shown once, rising | 48 |
| | | | | | | | at its largest | **144** |

**the field, 10 s** (from the strike to the removal):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| fill | sector | AIM | 1 | a disc r 160, step 15 | grass.C | 0.12 | lightens the floor | 48 |
| rim | band | AIM | 1 | r 160, z 0 -> 8 (the side's pattern on it) | grass.M -> grass.C | 0.80 |  | 48 |
| motes | glint | 12 places: r = 160 sqrt((k + 0.5) / 12), bearing 137.5 k deg | 12 | r 1.6; z 0 -> 30 lin on 1.6 s loops, k x 0.13 s apart | grass.C | 0 -> 0.8 -> 0 | rise without end | 48 |
| the centre | glint | AIM, 2 u up | 1 | r 12 | grass.C | 0.35 |  | 4 |
| | | | | | | | at its largest | **148** |

**pulse (each of 11)** (0.60 s from the pulse's tick):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| a ripple | sector | AIM | 1 | a ring 4 u wide, r 8 -> 160 out over 0.60 s | grass.C | 0.70 -> 0.15 | spreads to the rim | 48 |
| the centre flares | (the field's) | AIM | 0 |  | grass.C | 0.35 -> 0.8 -> 0.35 flare over 0.30 s |  | 0 |
| | | | | | | | at its largest | **48** |

**the end coming, and the end** (the last 2 s, then 0.40 s from the removal):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the rim sinks, the fill fades | (the field's) | AIM | 0 | as Briar Patch's |  |  |  | 0 |
| the motes slow | (the field's) | AIM | 0 | their rise x 0.5 over the last 2 s; at the removal none begins |  |  |  | 0 |
| the last ripple, inward | sector | AIM | 1 | a ring 4 u wide, r 160 -> 0 in over 0.40 s | grass.C | 0.6 -> 0 | gathers in | 48 |
| | | | | | | | at its largest | **48** |

**Sound.** The charge from the press (today's rising tone, a little louder than her other charges:
it is her greatest), stopped at the strike; the strike the heal's chime low and full with bubbling
under it, from the circle's centre; each pulse a soft bubble there; the end the falling chime. Its
heals and lifts are heard on the bodies (2.1, 2.2). Today it is silent from first to last (T4 7).

**Her side in it**: Regen while in it and 1.5 s after, shown and heard as 2.1; a status lifted at any
pulse, shown and heard as 2.2 (only where a bit clears: a wash every second on every friend would
say nothing). **Foes in it**: nothing (the field draws on the floor under them, with its pattern).

**A miss** has no meaning: it lands where she aims.

**Onlookers.** The circle r 352 px at 10 m, 117 at 30 m, 59 at 60 m; the motes 3.5 px and rising 66
px at 10 m, 1.2 and 22 px at 30 m, none beyond 37.5 m; the ripple a ring 9 px wide at 10 m. Heard: the
strike 0.42, 0.20, 0.11; a pulse 0.13, 0.06, 0.04.

### 1.7 Thorn Flick (`grass_blow`), her bare hands

**The row.** A bolt at 100 ms from `SPAWN`: 1,800 u/s, radius 3, gravity 0.05, 3 s of life; 2 grass,
knockback 30, stagger 5. Cooldown 0.6 s; 0.9x. Grass. Every Grass body's bare hands (`gun_melee`);
hers with the wand taken off (the book stays in her left hand).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+6 (7 ticks, 109 ms) | S to S+1 (2 ticks, 100 ms) | `flick_focus` to its strike: the right palm out | a green glow and a thorn at `PALM_R` | `grass_charge` pitched to the cast (3.11 / 3.40), gain 0.30 |
| Release | S+7 | S+2 | the strike | a flash at the palm | `grass_hit` 1.70, 0.40 |
| Travel | 140 u in 78 ms | 1.6 ticks | | a thorn with a green glow and a short streak | none |
| Impact | where its drawn flight ends | the same | | shards and a dark puff at `HIT` | `grass_hit` 1.00, 0.80 (the world 1.35, 0.40) |

**Body.** `flick_focus` (`clips.toml`): A5's `bolt_r` (the library's palm cast mirrored into the right
hand) with the left arm keyed to `idle_focus`'s at every key (0.00, 0.20, 0.47, 0.80, 1.47): the book
stays at her hip. **SOLVE**: the left arm's keys.

**World.**

**cast** (CAST: 7 ticks at 64 Hz, 2 at 20 Hz):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| glow | glint | PALM_R | 1 | r 2 -> 4 in | grass.M | 0.5 | grows with u | 4 |
| core | glint | PALM_R | 1 | r 1 -> 2 in | grass.C | 1.0 |  | 4 |
| a thorn | thorn | PALM_R, pointing along her facing | 1 | length 2 -> 5 in | grass.E -> grass.M | 1.0 |  | 1 |
| | | | | | | | at its largest | **9** |

**release** (0.08 s):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| flash | glint | PALM_R | 1 | r 6 | grass.C | 0.8 -> 0 out over 0.06 s |  | 4 |
| | | | | | | | at its largest | **4** |

**travel** (the bolt's flight (1,800 u/s)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the thorn | thorn + its light edge | the bolt, pointing along its flight | 1 | length 7, half-width 1.6 at its base | grass.E at the base -> grass.M at the point; the edge grass.C | 1.0 |  | 2 |
| glow | glint | the bolt | 1 | r 4 | grass.C | 0.7 |  | 4 |
| streak | streak | back along its way | 1 | length min(48, flown), half-width 1.5 | grass.M at 0 -> grass.C at 0.8 |  |  | 2 |
| | | | | | | | at its largest | **8** |

**impact, a body** (0.25 s):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| shards | streak | HIT, flung out 80 u/s | 4 | length 3 -> 8, half-width 0.8 | grass.M -> grass.C | 1 -> 0 |  | 8 |
| dark puff | glint | HIT | 1 | r 6 | grass.E | 0.6 -> 0 over 0.15 s |  | 4 |
| flash | glint | HIT | 1 | r 6 | grass.C | 0.8 -> 0 over 0.06 s |  | 4 |
| | | | | | | | at its largest | **16** |

**impact, the world** (0.30 s):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| shards | streak | IMPACT | 3 | length 3 -> 6 | grass.M | 0.9 -> 0 |  | 6 |
| puff | glint | IMPACT | 1 | r 5 | grass.E | 0.5 -> 0 |  | 4 |
| | | | | | | | at its largest | **10** |

**Struck.** Lit, its number ("Weak!" where Grass is strong), the shards. No mark. **A miss**: the
world's shards and puff where it meets something.

**Onlookers.** The thorn 15 px long at 10 m, 5 at 30 m, 3 at 60 m with its glow; the impact r 13 px at
10 m. Heard: the impact 0.35, 0.17, 0.10.

### 1.8 The knife (`knife`), First Person

Everybody's knife, unchanged from SOLDIER-KIT.md 1.12 (its set, its trail in slash, its hold of one
tick, no jolt): wind-up 7 ticks at 64 Hz (109 ms) and 2 at 20 Hz, active 3 and 1, recovery 13 and 4;
reach 56, arc 70; 4 slash. In her First Person the knife is the third key, drawn with the dagger's
view model as today.

### 1.9 What stays on a body: Regen, and a status lifted

| | Seen on the body | When it lands | While it holds | When it ends |
|---|---|---|---|---|
| **Regen** (any body whose mask carries its bit; the own body from its predicted statuses) | three motes rising from the feet to the chest on 1.2 s loops, Grass's C; beyond 1,200 u one glint at the chest (2.1). 12 triangles | the bloom (Mend), the field's strike or the wash (Purify): nothing of its own is heard | **a pulse at each `Healed` word for the body**: the ring rising to the hips, a leaf pair at the chest, the motes brightening, its green number; `heal_rise` 1.30, 0.28, the nearest two | the motes end their loops; nothing heard |
| **A status lifted** (a Cleanse's pulse took it: 2.2) | the wash up the body, the status's mark thrown off in its own ink | — | — | (instant) `cleanse_lift` 1.00, 0.70, the nearest three |
| **Weakened, Rooted** (Grass's other two statuses, for telling them from Regen; not of her kit) | (SOLDIER-KIT.md 1.15: wilting tendrils at the wrists; IDENTITY 5: thorns binding the feet) | | | |

Regen is drawn in Grass's light half, rising; Weakened in Grass's tendrils drooping at the wrists;
Root in thorns at the feet that do not move: three Grass marks, told by where they are and which way
they move (7.1).

## 2. Her own questions

### 2.1 The heal: what the healed body shows and sounds, at once and at each pulse

**What the client knows** (0.7 items 5 to 7): a dart's end on a body (its own drawn flight, or the
zone's bolt's last place); the body's Regen bit from the frame its sample carries it (every body,
every snapshot); and at each Regen pulse, if health came back, the zone's `Healed { source, target,
amount }`, sent to everyone in the zone since protocol v32. That is enough for every beat below; no
byte is added.

**The three beats of a heal on a body**, each on its own word, in Grass's light half:

| Beat | When (the word) | Seen | Heard | Says |
|---|---|---|---|---|
| **It lands** (Mend) | the dart's drawn end on a body | the bloom: five leaves opening from `HIT`, a flash, **a ring rising up the body from its feet to 40 u**, six motes rising round it (1.2, 86 triangles at its largest, 0.5 s) | `heal_rise` 1.00, 0.85 at the body | "she has mended him" |
| **It holds** (Regen) | the bit, from appearing to going | three motes rising from the feet to the chest on 1.2 s loops (12 triangles) | none | "he is being mended" |
| **A pulse** | each `Healed` for the body | the pulse ring rising to the hips (0.30 s), a leaf pair opening at the chest, the motes brighter, **the green number** (exists) | `heal_rise` 1.30, 0.28 at the body, the nearest two | "health came back, so much" |

**mark, while it holds** (from the bit appearing to its going):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| motes | glint | BODY at r 9, bearings k x 120 + 15 x sway | 3 | r 2.4; z 2 -> 34 lin on a 1.2 s loop each, a third apart | grass.C | 0 -> 0.85 over the loop's first 0.2 s, -> 0 over its last 0.3 s | rise without end | 12 |
| far (beyond 1,200 u): in place of the motes | glint | CHEST | 1 | r 6 | grass.M | 0.5 + 0.1 x sway |  | 4 |
| | | | | | | | at its largest | **12** |

**pulse: the zone's word Healed** (0.30 s from the word shown):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the pulse ring | wall | BODY: its feet | 1 | r its radius + 3, 3 tall; its foot z 0 -> 20 out over 0.30 s | grass.C | 0.5 -> 0 | rises to the hips | 48 |
| a leaf pair | leaf pair | CHEST, 6 u toward the eye | 1 | l 2 -> 6 out over 0.20 s | grass.M -> grass.C | 0.9 -> 0 | opens | 4 |
| the motes brighten | (the mark's) | BODY | 0 | r x 1.3 over 0.15 s | grass.C | x 1.8, at most 1 |  | 0 |
| | | | | | | | at its largest | **52** |

Why these: a heal **rises** (IDENTITY 2: "slow, upward, soft"), a hit strikes inward; the bloom
**opens** outward from where the dart touched, as a hit's shape does, so the landing is read where it
landed; the ring climbs the body so that the healed body is the one marked, whoever stands near it;
the motes stay as long as the status does, small and slow, so that a friend under Regen is told from
one without at a glance (r 2.4: 5.3 px at 10 m, 1.8 at 30 m, 1.4 at 37.5 m; beyond it one glint at the chest). Over a body's colours
the motes stand 12.1 to 49.0 CIEDE2000 from what is behind them in the worst of four visions
(`colour_check.txt` 5).

**At each pulse of Regen, and only then**: a whole body is not healed and the zone says nothing, so a
pulse is shown only where health came back, with its number. A healer reads "Mend landed on a whole
body" as the bloom and the motes with no pulse and no number.

**Today's one green is kept only in the number**: the HUD's lime green says "healed" over every body
(0.6); the bloom, the motes and the rings are Grass's bluish green (hue 150), which is hers. Her heal
is seen as hers by its shapes (leaves, rising) and its ink, and a bandage's (the zone's `Healed` with
the body as its own source) keeps today's number alone.

**Mend between bodies.** The dart (1.2) is a seed of light with two leaves turning round it and motes
rising behind it, Grass C and M, 26 triangles: told from the Wand's white orb (blunt C) by its colour
(43.7 or more between Grass M and blunt's tones), its leaves, its size (halo r 18 against 15) and its
slower flight (1,600 u/s against 2,000).

**What the healer sees of whom she can heal.** Today: nothing of a friend's health anywhere (0.7 item
7). A teammate's health is not on the wire; a party mate's and her target's are, but the HUD draws no
bar without the body's whole health, which the client knows only for creatures and companions.

- **What the kit needs of the HUD** (part 6, #1 to #3, for the architect): (1) a player body's whole
  health on the wire once, in its spawn record (`SpawnInfo::Player`: 16 bits a body when it enters
  sight; it changes only when the build or the gear does); (2) health riding along for the own side's
  bodies within the near band (1,536 u), not only the party's (one condition in `session.rs`; 17 bits
  a friend a snapshot when the band schedules it: eight friends at 20 Hz are 340 bytes a second); (3)
  then the HUD draws what it already can: the thin rule under a friend's name, the target frame's bar
  and numbers for a friend, the party rows' bars. Not in this kit's packages; it is the HUD's.
- **What the kit does without it**: the kit shows **who is being hurt** (the zone's word of every hit
  reaches everyone: the body lit and the small pale number, today's, kept), **who is being mended**
  (Regen's motes: whose Regen runs out, she sees go), and **what each heal gave** (the pulse and its
  number). A healer picks the friend who was struck last and carries no motes. That is a healer
  reading the fight, not a bar; it is less, and it is what the client knows.

**Mend at a foe** heals it (on the first owner's list); the kit draws what the zone does: the bloom
and the motes on the foe.

### 2.2 A status lifted: what Purify shows on the body it cleans, and a cleanse told from a heal

**What the client knows**: a Cleanse is never stored and never on the wire. It is known as **the
cleansable bits that clear on a body** (Slow, Root, Bleed, Burn, Chill, Shock, Silence, Weaken,
Expose, Taunt, and Knockdown or Launched where laid dispellable) **on the tick of a cleanse's pulse
that reached it**. The rule the client keeps (no byte added):

- a cleanse's pulse is **Purify's release** (the own body: its predicted area's tick; another's: the
  area's tick, the area at its owner's feet: `SpawnInfo::Area` with its owner, the radius 160, not
  harmful, the ability inferred from the owner's last `acting` as the sound does) or **each of Healing
  Spring's pulses** (the area's tick, then every 1,000 ms by the row);
- it **reached** a body whose feet stand within the area's radius plus the body's own radius of its
  centre and that is of the caster's side (the side test of the plates); Purify's also asks for sight
  (`requires_los`): the client's twin traces the caster's eye to the body's chest against the map;
- a cleansable bit that clears on a reached body **within one band's interval of the pulse's tick**
  (2 ticks at 20 Hz, 6 at 64 Hz: the slack for a far body's late sample) **was lifted**; any other
  clearing is the status's own end.

**What is shown**, on each body a cleanse reached:

| | Purify (one pulse) | Healing Spring (each pulse) |
|---|---|---|
| **the wash**: a ring sweeping up the body from its feet over its head in 0.30 s, Grass C 0.85, and a crown flash over the head | every body it reached, lifted or not: it is how she sees whom her Purify reached | only a body that had a bit lifted: a wash every second on every friend in the field would be noise |
| **each status lifted**: its mark thrown off as eight flakes in the status's own ink, out and up from the chest over 0.45 s; the mark ends at once, without its own end look or sound | yes | yes |
| heard | each lift `cleanse_lift` 1.00, 0.70 at the body, the nearest three; Purify's release under it | each lift the same |

**the wash on a body a cleanse reached** (0.30 s from the pulse's tick (2.2)):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| the wash | wall | BODY: its feet | 1 | r its radius + 2, 5 tall; its foot z 0 -> 56 in over 0.30 s | grass.C | 0.85 at its foot -> 0.20 at its top | sweeps up the body and off | 48 |
| the crown | glint | BODY, z 54 | 1 | r 10, from 0.25 s | grass.C | 0.9 -> 0 out over 0.12 s |  | 4 |
| | | | | | | | at its largest | **52** |

**a status lifted (each)** (0.45 s, with the wash):

| Layer | Primitive | Anchor | n | Size (u) | Ink | Alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|---|
| flakes | streak | CHEST, flung out 70 u/s and up 60 u/s, slowing (out) | 8 | length 3, half-width 1 | the status's M (identity_kit.toml [status_ink]) | 1 -> 0 over 0.45 s | thrown off | 16 |
| its mark | (the status's own) | BODY | 0 | ends at once, without its own end look or sound |  |  |  | 0 |
| | | | | | | | at its largest | **16** |

**A cleanse told from a heal** (by a watcher, of the same body):

| | A heal (a Regen pulse) | A cleanse (a status lifted) |
|---|---|---|
| Motion | a ring rising slowly to the hips (0.30 s, 20 u), motes drifting up over 1.2 s | a ring sweeping the whole body and off over its head (0.30 s, 56 u), a flash over the head |
| Colour | Grass alone | the status's own colour flung away from the body: frost blue, fire orange, blood red, ground brown, silence violet (22 to 46 CIEDE2000 from the wash; the grass statuses Root and Weaken 11.0, told by being flung darker, M against the wash's C; Shock 16.3, Expose 15.9: `colour_check.txt` 4) |
| Number | the green number | none (a cleanse gives no health) |
| Sound | a soft high chime (`heal_rise` 1.30, quiet) | a bright rising sweep with a glassy pop (`cleanse_lift`) |
| What stays | the motes while Regen holds | the status's mark is gone |

**What tells the lift today**: only the own HUD's chip row (T4 4: "Chilled 3 s" replaced by "Mending
4 s" on the disc's first frame), seen by the purified body's own player alone. With the kit every
watcher sees it on the body.

### 2.3 A field that lasts: Briar Patch and Healing Spring, from the first tick to the end

**From the first tick of the cast, the true circle at the aim** (today nothing is drawn until two or
three ticks after the release: T4 2, 137 to 152 ms in the town). Where the zone will put it at the
release (`zone.rs` `aim_point`: under her Classic target within 500 u and in sight; else the first
surface or body on her view within 500 u, dropped to the floor), the client draws the circle from the
press (the own body: its predicted script; another's: its first CAST sample naming the ability, at
its tick) with the same rule (a twin of `aim_point` against the map and the drawn capsules), and moves
it with her aim each frame until the release; the field is then drawn on the area the zone spawned,
at its tick (another's area from its own tick: the A4 answer 6). Drawn at the row's radius: a body is
caught when its feet stand within the radius plus its own radius, so "the ring at its feet touches
the rim" is caught, as for the Seal (SORCERESS-KIT.md 2.3). A cut cast takes the circle away at once,
with the wilt (1.0).

**The two fronts move opposite ways**, so that the two casts are told apart by motion before either
lands: Briar Patch's front **runs out from the centre** to the rim (thorns spreading), the filled part
inside it darkening the floor; Healing Spring's front **closes from the rim on the centre** (water
gathering to a spring), the filled part outside it lightening the floor. At the release both fronts
are where the field begins: Briar's at the rim, the Spring's at the centre, where it wells up.

**The edge for its ten seconds**: a band 8 u tall standing on the true radius, the side's pattern on
it (own whole, an ally's dashed, a foe's in teeth), for the whole ten seconds (`field_check.txt`):

| Who sees it, from where | Briar Patch (r 140): the band | Healing Spring (r 160) | The pattern |
|---|---|---|---|
| she, Action, the field 200 to 500 u ahead | 7.5 to 31.0 px | 7.3 to 34.7 px | reads everywhere (teeth 4.4 px at the side at 500 u) |
| she, Classic, 200 to 400 u ahead | 7.0 to 14.4 px | 8.7 to 15.0 | reads |
| she, First Person, 300 u ahead | 12.8 to 33.1 px | (the same) | reads |
| an onlooker at 10 m | 7.9 to 12.9 px | | reads |
| an onlooker at 30 m | 4.2 to 5.2 px | | reads but where the rim is seen end on |
| an onlooker at 60 m | 2.4 to 2.8 px: a smudge | | the fill and the band's ink say "Grass, here" |
| **a body standing in it**, at its centre or 30 u inside the rim, looking out or in | **15.2 to 36.1 px** | 19.9 to 27.7 | reads: a foe's field under one's feet is unmistakable |

**It does not hide what stands in it**: the fill lies on the floor (0.6 u up) and covers no body; the
band covers 8 u of a body standing just behind it (14 % of 56 u: the feet and ankles) at 0.80; the
thorns stand 6 to 10 u, the motes are r 1.6: nothing over a knee for the ten seconds. The walls of 96 u
stand once, at the strike, for 0.25 to 0.30 s, at 0.45 at their foot and nothing at their top.

**Harm told from help by more than colour** (0.6), in this order:

| | Briar Patch (harm) | Healing Spring (help) |
|---|---|---|
| Lightness | the fill **darkens** the floor (Grass E at 0.18: 3.8 to 10.2 CIEDE2000 in normal vision; on the dark dungeon floor 0.2 for a deuteranope: there the rim carries it); the rim's **lower stripe dark** (E -> M), its upper light (M -> C) | the fill **lightens** it (Grass C at 0.12: 7.2 to 24.4); the rim light from foot to top (M -> C) |
| Rims side by side | the lower stripes, Grass E against M: 43.7 to 44.8 in every vision | |
| Shape | thorns: 48 hard triangles standing in 16 clusters | motes: 12 soft glints, and rings |
| Motion | still; at each pulse the thorns jab up (x1.6 in 0.06 s) and the fill flares dark | motes rising without end; at each pulse a ripple spreads to the rim and the centre flares |
| The strike | the walls **come down** (96 -> 0): harm falls | the walls **rise** (0 -> 96) and a fountain wells up: help rises |
| Sound | a crack of thorns; each second a dry crackle, a snap on each body pricked | a full chime with bubbling; each second a soft bubble |
| On a body in it | pricked from below, lit, its number; her side also Regen's motes | her side: Regen's motes and pulses; a lift where a status clears |

On the same ground the two fills alone differ by 6.4 to 18.4 CIEDE2000 (a tint, side by side);
`colour_check.txt` 2. Drawn today in one green at one alpha they would differ by nothing.

**Its pulses.** Eleven, on the field's own clock (the release tick and every 1,000 ms after); its
Regen heals on the zone's whole seconds, up to a second apart from the pulse (0.7 item 5; `timeline.txt`:
at 20 Hz a field released on tick 1173 pulses on 1173, 1193 ... and heals on 1180, 1200 ...). Each is
drawn on its own word: the field's pulse (the thorns' jab, the ripple) on the pulse's tick; the hurt
on the zone's word of each hit; the heal on each `Healed`. Briar's thorns hurt everyone in it, herself
too (`exclude_actor = false`; since 2026-12-29 foes alone): its first pulse lands on the release tick, which the circle has
counted down since the press, so for the first time there is something to step out of (T4 12 item 8:
"the first pulse lands on the frame the field is first drawn, so there is nothing to step out of").

**Its end.** The client knows when it ends: the own field from its predicted release plus 10 s;
another's from its first sample's tick plus the row's duration (the ability inferred as for its
sound); the zone's removal ends it on the frame it comes. **The end coming**: over the last 2 s (from
the 9th pulse) the band sinks from 8 to 3 u and the fill fades to half (8.1 px of change at 10 m, 3.3 at
30 m, 1.7 at 60 m: `field_check.txt`); the Spring's motes rise at half speed, Briar's thorns sway at
half rate. **The end**: Briar's thorns wither into the ground over 0.40 s, heard as a falling creak;
the Spring gathers in a last ripple to its centre, heard as the falling chime. Today nothing marks the
end coming and nothing is heard (T4 7).

**What four fields down cost a frame** (`fx_budget.txt`): at most 240 triangles for one of Briar's
(the fill 48, the two-stripe rim 96, the thorns 96; a foe's rim 55 teeth more) and 148 for a Spring's,
against today's 288 a field (three full sectors at 7.5 deg: fill, rim ring, wave); four fields of
hers (two of each, the worst) are 776 triangles against today's 1,152. The fill is today's one disc a
field, the same radius; the bands add 7,037 u^2 (Briar) and 8,042 u^2 (the Spring) of standing area:
0.7 % and 0.9 % of the frame from her Action camera with the field 300 u ahead, 1.5 % and 1.9 % at 200 u.
Four fields down before her (at 200 to 500 u) fill 8.3 % of the frame with one layer each, as today's
four discs do, and their bands 3.5 % more (`fx_budget.txt` 4): no more fill than today but the bands,
and a third fewer vertices. 7.2 has the fight of sixteen bodies.

### 2.4 The guard with the focus: held, struck, and against being hit

**Held.** `ward` (1.3): the book stood up before her chest, its cover to the front; on the floor the
guard band over her 120 deg (+-60), r 24, 7 u tall, in the parry ink, its two end posts 12 u tall at the
open sides, rising in 0.06 s and sinking in 0.10 s; the pages riffle as she raises it. An attacker
sees where she is shut (the band) and where open (the 240 deg behind and to the sides, past the posts);
at 10 m the band is 15 px tall and the posts 26 px, at 30 m 5 and 9, at 60 m 3 and 4.

**The four outcomes of a blow on her** (the Soldier's table, SOLDIER-KIT.md 2.6, with her book):

| | Hit (no guard, or outside its 120 deg) | Blocked (the word's `absorbed` over 0) | Guard broken (a blow cost more stamina than she had, 11 at most; or a stagger while guarding) |
|---|---|---|---|
| on her | lit 0.14 s; the blow's kind's hit shape; her number red; the flinch (AP10) | lit at 0.4 (half comes through); her number in the block's grey; **the guard's flash** over 30 deg about the blow's bearing; a glint at the book; four page flecks fluttering off its edge; **`ward_jolt`** (the book knocked 3 u back) in place of the flinch | the band shatters, eight flecks; the stagger (the reel) |
| on the striker | its hold (AP10) | its hold alone (its blow stopped) | its hold |
| heard | the bite by kind (`slash_hit`, `pierce_hit`, `blunt_hit`, an element's impact) | **the book's knock by the blow's kind**, no bite: `book_block` slash 1.10, pierce 1.25, blunt 0.90, gain 0.85 at the book; a heavy blow (any kind) with `blunt_hit` 0.60, 0.50 under it; an element's blow with the element's impact at its world gain | `book_block` 0.70, 1.00 + `blunt_hit` 0.60, 0.90; the zone's `stagger` |

**A block is told from a hit when the number does not change** (her Block against the Sparring
Master's 1-point Drill: half of 1 is 1, T4 5): by the flash at the book, the book's jolt where the
flinch would be, the grey number, and the knock with the pages instead of the bite. Each blow taken on
it costs a point of stamina, and the yellow bar says it as today.

**What goes through**: a bolt (her `brace` stops none: `stops_projectiles = false`): it lands as a hit,
the band shows nothing; and as for any guard in the zone today, a blow blocked still lays its
statuses and builds stagger (SOLDIER-KIT.md 2.6; on the first owner's list).

**The book's sound.** Rejected: the Soldier's "a focus's guard rings in iron" (`shield_iron` 1.60): a
book of boards and paper does not ring. `book_block` (3): the knock of a board (a sine 240 to 170 Hz,
50 ms, over low noise) and three flutters of the pages after it (band noise round 3 kHz at 20, 45 and
80 ms). Its pitch by the blow's kind is the Soldier's family's spread.

### 2.5 Classic, her first style: where a placed field will land, before the click

In Classic a key with no target is **a cast waiting for a click** (MODES.md 5.3): the cursor becomes
the cast's, and the next left click says where; on a body, it is targeted and the cast asked at it; on
the ground, the cast is placed there and she walks until it is within range (95 % of 500 u), then
presses.

In Classic the key is a press, not a hold: nothing waits on its being let go, so "before the key is let
go" is, in her style, until the click that places the field (or the press that casts it under a target).

**From the key's press to the click**, for Briar Patch and Healing Spring:

- **the true circle follows the pointer on the floor**, where the click would place it (the pointer's
  ray from the camera to the first surface, as the click's ground point is found), at the row's
  radius, in its five parts at the cast's alpha but with no front (nothing counts down yet) and its
  rim dashed in time, 0.5 s a cycle (the own rim whole but marching): a circle that waits;
- **over a body** (one the click would target), the circle stands **under that body** instead (the
  field goes under a target within 500 u and in sight) and the body is lit as the target to be, as
  today (its ring red, its frame at the top);
- **beyond 500 u of her** the circle is drawn where the click would place it: she will walk there
  first; a thin line on the floor (2 u wide, the circle's M at 0.35) from her feet to the circle's
  centre says that she will walk;
- **Esc, a movement key or another key** lets the waiting cast go: the circle goes with it.

**After the click**: the circle stays on the placed point while she walks there and through her cast,
and its front begins at the press of the script (the cast's first tick), never while she walks.

**With a target already chosen**, the key casts under it at once (within 500 u and in sight), and the
circle is drawn there from the cast's first tick (2.3), as in Action.

**Purify in Classic** is not dressed here (T4: it walks to a still target and does nothing with a
foe that runs about as her target; on the first owner's list). Cast as Action casts it, at her feet,
its circle is drawn at her feet from the first tick.

What Classic shows today: nothing on the ground while a key waits, nothing under the pointer (T4 7).

## 3. The new patches

Her kit makes three families' worth of new sound and uses the rest from today's twenty (`cast`,
`launch`, `hurt`, `swing`) and the first two kits' seventeen (`blunt_swing`, `blunt_hit`, `boon_land`,
`boon_end`):

| Family | Patches | What it is for |
|---|---|---|
| **Grass** (IDENTITY 2: "woody: a creak ... a rustle ... snaps ... impact thock") | `grass_charge`, `grass_hit`, `grass_wither`, `thorn_burst` | Briar Patch and Thorn Flick, and later every Grass ability of the other bodies (Root's snap, Weakened's falling creak: IDENTITY 5) |
| **the heal** (IDENTITY 2: "two sines rising ... a shimmer") | `heal_rise`, `spring_bubble`, `cleanse_lift` | every heal (Mend's landing, Regen's pulse on any body, the Spring), every lift, Purify's wash |
| **the book** | `book_block`, `page_flutter` | the Block with the focus, and any focus's guard later |

### 3.1 In the synthesiser's own terms

`patches.toml` has every part (sources sine, triangle and noise only: AP7a's port, which renders to
the game's own bits, does not emulate the saw, so the creak IDENTITY gives as a saw is a triangle
here, under the same low-pass), in short:

| Patch | Parts (start ms: source, Hz, envelope a/h/d ms, filter) | Length |
|---|---|---|
| `grass_charge` | a triangle 85 -> 150 Hz with a 6 Hz vibrato (depth 0.08), 260/40/40, low-pass 700 -> 1,100; a rustle (band noise 1.5 -> 3.6 kHz) swelling 200/60/80; two creak clicks at 120 and 230 ms (high noise 3 kHz, 0.5/2/12) | 340 ms: pitched to a cast as `fire_charge` (also 340 ms) |
| `grass_hit` | a thock, sine 300 -> 180, 0.5/4/40; a snap (high noise 2.5 kHz, 0.3/1.5/8) and a second at 18 ms; a rustle (band 2 -> 3.5 kHz) 2/6/50 | 58 ms |
| `grass_wither` | a falling creak, triangle 140 -> 70 Hz, vibrato 5 Hz 0.10, 20/80/300, low-pass 900 -> 500; a rustle dying 10/40/250; snaps at 60 and 150 ms | 400 ms |
| `thorn_burst` | a crack (high noise 2 kHz, 0.5/3/25); a thump, sine 120 -> 65, 1/10/160; a creak, triangle 160 -> 95, 10/60/220; a burst of rustle (band 1.5 -> 3.6 kHz) 8/40/300; snaps at 40, 85, 130 ms | 348 ms |
| `heal_rise` | sine 660 -> 990, 30/40/360; its fifth, sine 990 -> 1,485 from 25 ms, 40/30/320; a soft low sine 330 -> 495, 30/20/250; a shimmer of high noise (3.5 -> 3.6 kHz) 60/60/260 at 0.10 | 430 ms |
| `spring_bubble` | three bubbles, sines 420 -> 900, 520 -> 1,100 (at 70 ms), 380 -> 820 (at 150 ms), 2/6/30; a wet low noise (low-pass 900 -> 500) 5/20/120 | 188 ms |
| `cleanse_lift` | a sweep up, sine 700 -> 2,600, 15/60/150; a shimmer (high noise 3 -> 3.6 kHz) 20/60/160; a glassy pop at its top, sines 2,900 (at 170 ms) and 4,100 (at 172 ms), 0.5/3/70 and 0.5/2/50 | 244 ms |
| `book_block` | the board's knock, sine 240 -> 170, 0.5/6/50, over low noise (low-pass 1,000 -> 600) 0.5/4/40; the pages, three bursts of band noise round 3 kHz at 20, 45 and 80 ms, 1/4/14, falling 0.40, 0.32, 0.24 | 99 ms |
| `page_flutter` | the pages riffled, four bursts of band noise 2.5 -> 3.6 kHz at 0, 30, 55 and 85 ms, 1/5/18, falling 0.50 to 0.30; a leather brush (low-pass noise 700 Hz) 10/20/60 at 0.20 | 109 ms |

### 3.2 What they measure, rendered to the game's own bits

`render_patches.py` renders each with AP7a's `f32_port.py` (the game's sound computed in f32,
operation by operation: the architect's AP7a answer 4) into
`gamengine-teams/audio/A8/float/NAME.wav` and, held as the native mixer holds
them, `gamengine-teams/audio/A8/16bit/NAME.wav` (`render_patches.txt`):

| Patch | Samples | Bytes, 16 bits | As floats | RMS (dBFS) | Peak | 16-bit change under its RMS |
|---|---|---|---|---|---|---|
| `grass_charge` | 7,497 | 14,994 | 29,988 | -19.0 | 0.44 | 82.1 dB |
| `grass_hit` | 1,279 | 2,558 | 5,116 | -22.0 | 0.64 | 78.9 dB |
| `grass_wither` | 8,820 | 17,640 | 35,280 | -20.9 | 0.40 | 80.2 dB |
| `thorn_burst` | 7,673 | 15,346 | 30,692 | -23.0 | 0.68 | 78.1 dB |
| `heal_rise` | 9,482 | 18,964 | 37,928 | -20.9 | 0.48 | 80.3 dB |
| `spring_bubble` | 4,146 | 8,292 | 16,584 | -20.7 | 0.40 | 80.5 dB |
| `cleanse_lift` | 5,370 | 10,740 | 21,480 | -18.9 | 0.52 | 82.2 dB |
| `book_block` | 2,183 | 4,366 | 8,732 | -17.3 | 0.64 | 84.5 dB |
| `page_flutter` | 2,403 | 4,806 | 9,612 | -25.4 | 0.40 | 75.8 dB |

Every one keeps its 16-bit change at least 70 dB under its own RMS (AP7a's floor; the closest is
`page_flutter`, 75.8). Nobody has heard them: the files are for Josip's ear.

### 3.3 Their bytes, and the running total against the cap

- Her nine: **97,706 bytes in 16 bits** (195,412 as floats).
- Natively, with today's twenty and the first two kits' seventeen (758,626, AP7a): **856,332 bytes,
  40.8 % of the 2 MiB**; with the land's air in 16 bits as well (475,948: C3's 951,896 as floats)
  1,332,280, 63.5 %, leaving 764,872 for five bodies more.
- In a browser, which keeps floats: 1,712,664 with hers (81.7 % of 2 MiB); **with the land's air
  2,664,560, 127 %**: the air alone takes a browser's patches past 2 MiB before her kit (2,469,148,
  118 %). Whether the browser's floats are held to the same line is not this kit's question; it is
  named in part 6 (#14) because the next kits will meet it.

### 3.4 The sets in the table's own form (`sounds.toml`)

Nine sets, 32 lines, in the built form (AP5's beats and fields): `wand`, `mend`, `brace`, `purify`,
`briar`, `sanctuary`, `grass_blow`, and the statuses' `status/regen` (its `pulse`, at most two in a
frame) and `status/cleanse` (its `mark`: a status lifted, at most three). Each of her seven rows gets
`sound = "<its key>"`. `sounds_check.txt`: no problem against `sounds.rs`'s rules, no key that the
table already has (its eighteen on `skills/standard`), every charge's step inside the mixer's 0.25 to
4 (the Wand's 2.40 at 64 Hz, Thorn Flick's 3.40 at 20 Hz the highest); eight of her nine patches are
named (the ninth, `book_block`, waits for the "blocked" beat). The real check
(`GM_SOUNDS_CHECK=FILE cargo test -p gm-content --locked -- --ignored a_kit_s_table_reads`) refuses
the table until her patches exist, as it did the first two kits'; it was not run here.

**Three rules the sets need that the table cannot say yet** (part 6):

1. **A field's first pulse is its strike**: the `pulse` line is not heard on the release tick (the
   strike is), only on the ten after it: one event, one sound (`kit_wav.toml` follows it).
2. **The own body's hurt from a field's pulse at 0.45**, not today's 1.00: her own Briar Patch pricks
   her each second she stands in it (and a foe's field any body in it); at 1.00 a 1-point prick every
   second is the loudest thing she hears (the mock with it at 1.00: Briar Patch's loudest 50 ms -11.4 dB
   and its strike frame 0.82 at peak, past the mixer's soft clip at 0.7; at 0.45, -15.2 dB and 0.71).
   It is the own body's `hurt` rule, not a line of a set.
3. **A blocked blow by its kind**, `blocked` and `broken`: the beats the A6 answer 8 gives the new cues
   (her lines are written as comments in `sounds.toml`).

### 3.5 What they sound like in her kit (the mock)

`gamengine-teams/audio/A8/kit-mock.wav` (27.4 s, 66 cues: `kit_wav.toml`
rendered from the game's own renders of the 37 and hers, at the distances of the reel, the reel's gaps
shortened and each field's pulses cut to three; `mock_levels.txt`): the Wand the quietest of her
spells that strike (-24.2 dB in its loudest 50 ms), Mend and its heals -17.8, Briar Patch -15.2 with
the soft clip touched by 0.01 on its strike frame (the strike, three pricks and her own hurt), the
Spring -16.5, Thorn Flick -27.1, the Block and the cut Mend -14.0, Purify on Chill -12.6, First Person
-19.1. A Regen pulse (gain 0.28) is a third of the dart's landing (0.85) at the same body: the
landing says "mended", the pulses only "still mending".

## 4. First Person and Classic

### 4.1 First Person: the wand's tip, with no arms

Her First Person keys (KITS.md 2, T4 9): 1 the Wand, 2 Mend, 3 the knife, 4 Purify, 5 Healing Spring; no
guard (First Person has none), no Briar Patch (a weapon skill that does not shoot). The body is not
drawn; the wand's view model is, at the lower right, and it moves only for a blow's stances and kicks on
a launch (A5 6: `app/online.rs` 2570-2585). So:

- **Every glow of a cast is drawn at the view model's tip** (its `TIP`, the wand's prop point through the
  view model's transform), as the Sorceress's staff head is (SORCERESS-KIT.md 4.1): the Wand's, Mend's,
  Purify's (in First Person the book is not drawn: Purify's glow moves from `BOOK` to the tip) and the
  Spring's. **No glint at the view model is larger than 60 px in radius** at 1920x1080: a glint's radius
  there is the recipe's times min(1, d / 320), d its distance from the eye in units (the tip is about 24
  u from the eye: the recipes' r 8 flash becomes r 0.6 u, 18 px). Today Mend's release flash covers most
  of the view (T4 9): this is the rule that ends it.
- **The bolts leave from the view model's tip**: the drawn bolt's first 0.05 s is drawn from the tip to
  its true line (the zone's bolt starts at `SPAWN`, under the eye: the drawn one joins it within 100 u,
  80 ms at the Wand's speed), as the Soldier's musket's tracer leaves the drawn muzzle
  (SOLDIER-KIT.md 4.1).
- **Purify and Healing Spring are cast with whatever hand was chosen last** (T4 9: the knife, with no
  gesture; on the first owner's list). Specified for the wand in hand. With the knife in hand the glow
  is drawn at the dagger's view model's tip instead, at the same size: the cast is seen, from the hand
  that holds something.
- **The circles**: Purify's at her feet is seen as its far rim ahead of her (at 160 u, 8 u tall: 35 px
  at the view's pitch of 10 deg down) and its front running out to it; the Spring's at the aim as from
  Action (`field_check.txt`: 12.8 to 33.1 px at 300 u).
- **Her own body's marks** (no body to draw them on): Regen's motes rise at the frame's left and right
  edges (two glints r 6 px each side, 120 px apart, rising 200 px over 1.2 s, Grass C at 0.6), not at the
  frame's foot, where the hurt edge lives; **the wash on her** is a pale band rising from the frame's
  foot to its top in 0.30 s at both sides (Grass C, 0.35, 40 px wide); **a status lifted off her** is
  its ink's flakes rising past the frame's lower corners (eight, in its M). These are drawn in the
  frame's space, as the Sorceress's Quickening's pale edge is (SORCERESS-KIT.md 4.3).
- **The knife**: SOLDIER-KIT.md 4.1, unchanged.

### 4.2 Classic: what her aimed abilities show

Classic is her style (KITS.md 2: "Classic first"). A key with a target asks for the action at it
(MODES.md 5.3); a key without one waits for a click.

- **The Wand and Mend** are aimed by the zone at the target and led; the own tracer leads it too, and her
  yaw is turned to it for the script, so the wand points at it. Mend at a friend: the friend is chosen
  by a click on its body (Tab chooses the next enemy, MODES.md 5.5); the target's glow at its feet is
  the friend's blue (`BodySide::glow`), so she sees whom the dart will reach before it leaves. A Mend
  with no target waits for a click; clicked on the ground it is thrown there (T4 6; Mend cannot be cast
  on herself: on the list).
- **Briar Patch and Healing Spring**: under the target within 500 u and in sight, the circle there from
  the cast's first tick; with no target, the circle follows the pointer until the click (2.5).
- **Purify**: specified as Action casts it (at her feet where she stands); in Classic it is on the first
  owner's list (it walks to a still target, does nothing with a moving foe as its target).
- **The Block** (Shift held): the band and the book as in Action; from the Classic camera (240 u behind
  and above) the band at r 24 is 13.6 to 14.0 px tall and its posts 23.5 to 24.2 px (from her own
  Action camera the band's front is 33.7 px), and seen from above its arc reads whole: where she is shut
  and where open.

The Classic camera sees the floor from above: the fields' fills are seen nearer face on than from
Action's low camera (`fx_budget.txt` 3: a field 300 u ahead covers 1.8 % to 2.4 % of the frame from
Classic, 1.7 % to 2.4 % from Action), their rims smaller (7.0 to 15.0 px against 7.3 to 34.7).

### 4.3 What differs between the three styles

| | Action | Classic | First Person |
|---|---|---|---|
| Aim | the crosshair, re-aimed from the camera to the eye | the zone at the target; a placed point | the crosshair from the eye |
| The Wand, Mend | as 1.1, 1.2 | led at the target; Mend at a friend clicked | the glow at the view model's tip, capped at 60 px; the bolt from the tip |
| The Block | X | Shift | none |
| Purify | at her feet, where she stands (1.4) | (on the first owner's list) | at her feet; the glow at the tip; her own wash at the frame's sides |
| Briar Patch | at the aim point of her view within 500 u | under the target, or the pointer until the click (2.5) | not held |
| Healing Spring | at the aim point | under the target, or the pointer | the circle ahead; the glow at the tip |
| Thorn Flick | the left button, the wand off | 1, the wand off | (her First Person keeps the wand) |
| Her own marks | on her body | on her body | at the frame's sides |
| What the camera sees of her | her back from 110 u, 24 right | her from above and behind, 240 u | the wand in the lower right |

The beats, the recipes, the sounds and the clips are the same in all three; only where the glows are
anchored (the view model in First Person), how the aim is made, and where her own marks are drawn differ.

## 5. The reel

The reel is recorded by the reel tool (CLIENT.md 9.1; T4 used every line of it on her: bursts of
consecutive frames, `press` that does not block, `wait stance`, `wait status`, `repeat`, `dump`, the
sound trace beside the dump) with the two lines AP13 adds for a healer's kit: **`dump` prints each
body's health where the client knows it** (a party's, a creature's, the target's), and **`wait status
WHO NAME gone [SECS]`** waits until a status's bit clears (the frame of a lift). Four scripts, one a
place (`reel.conf`), each run on a stage slot the tester is given, muted, with the sound dumped and
traced: `scripts/dev/stage.sh run --slot S --script SCRIPT --out DIR --name NAME -- --sound-dump
DIR/NAME.wav --sound-trace DIR/NAME.trace.tsv`. None was run here.

### 5.1 Where, and in what light

| Part | Script | Style | Where | Who | Why there |
|---|---|---|---|---|---|
| 10 | `reel.ui` | Classic, hers | the town's practice ground (20 Hz), 140 u south of the middle dummy, facing it (-192,-1452,40, 90) | the three dummies; Mirko (a bot of her side, T4's, the blade preset, behaviour hold) 80 u south of her | T4's own spot (`journey.conf` part 30): the dummies and Mirko in one frame from `look 0 30`; the yard's flagstones in sun (131, 112, 96), on which the fills were measured (7.1) |
| 20 | `reel-guard.ui` | Classic | the yard, 92 u east of the Sparring Master's post, facing him (-420,-1344,40, 180) | the master (his Drill: 700 ms wind-up, 1 blunt every 2.5 s) | the open yard behind her: T4 5 found that with her back to the west wall the camera comes in close and she is not in the picture |
| 30 | `reel-action.ui` | Action | the arena (64 Hz) | Vesna (T4's frostweaver bot, a duelist): Chill within 15 s | the only status the stage can lay on her (T4 4: the dungeon puts an arrival at its entrance) |
| 40 | `reel-fps.ui` | First Person | as part 10 | the dummies | 4.1 |

### 5.2 The shot list: her kit's contact sheets

A sheet a beat group, three frames an ability in a row (T2's `montage.py`): the cast, the release or
strike, what lands. The frames are where each beat falls in its burst at about 85 frames a second
(T4's stage at load 20: `shotlist.txt`); a burst begins on the press's frame.

| Sheet | Burst | Camera, facing | Cast (frame) | Release / strike (frame) | Lands (frame) | What a person judges |
|---|---|---|---|---|---|---|
| Wand | `10-wand` | `look 0 30`, from her west; the dummy on her left | the tip's glow (1 to 13) | the flash and ring at the tip (14) | blunt's ring on the dummy (20) | the white orb, not Mend's green seed |
| Mend | `12-mend` | the same; Mirko below her | the book rising before her chest (1 to 13) | the leaves at the tip (14) | the bloom and the rising ring on Mirko (18 to 43); `12-mend-pulse-*` his pulses and numbers | a heal read on the body it lands on (2.1) |
| Briar Patch | `20-briar`, `20-briar-t*`, `20-briar-end` | the same | the dark circle with its front running out (1 to 26) | the thorns, the walls coming down (27) | the pricks on the dummies and on her (27, 111 ...); the band sinking (from frame 707); the wither | harm: dark, still, sharp, falling (2.3) |
| Healing Spring | `30-spring`, `-t*`, `-end` | the same | the light circle closing on the centre (1 to 26) | the fountain and the walls rising (27 to 95) | the ripples; Mirko's heals with their numbers | help: light, rising, round (2.3) |
| The placed field | `40-place-*` | the same | the circle under the pointer (three stills), under Mirko (one) | after the click: her walk, the cast (`40-place-cast`) | | the circle before the click (2.5) |
| Thorn Flick | `50-flick` | the same | the palm's glow (1 to 8) | the flash (9) | the shards on the dummy (16) | the book kept at her hip |
| Block | `60-block-1`, `-2` | `look 0 30`; the master before her | the book raised, the band at her feet (before the burst) | his strike: the flash at the book, the flecks, the book's jolt (61) | the grey number; the flecks falling (95) | a block told from a hit (2.4) |
| A cut Mend | `70-mend-cut` | the same | the book rising (1 to 8: the press is 0.6 s into his wind-up) | his strike 0.1 s later, inside her 150 ms cast: the wilt at the tip, the charge stopped (9) | | a cut cast (1.0) |
| Purify | `80-purify`, `80-purify-lifted` | `look 90 4`, over her right shoulder (Action) | the book's glow, the circle at her feet (1 to 17) | the wash out to the rim; Chill's frost flakes thrown off her (18); the frame `wait status me chill gone` catches | her Regen's pulse (`80-purify-regen`) | a status seen lifted (2.2) |
| First Person | `91-wand` to `95-spring` | `look 90 3` | the glow at the view model's tip, capped at 60 px | the bolts from the tip | the bloom on the dummy; the circle ahead; her wash at the frame's sides | 4.1 |

What the reel cannot show: the edge of a field from a foe's side (it needs a second Elder on the other
team: the patterns are the first kits', checked in `field_check.txt`), and the four outcomes of her
Block against a heavy or a slashing blow (the yard's master strikes 1 blunt only).

### 5.3 The reel's scripts

`reel.ui` (163 lines, Classic) plays, in an order in which no cooldown is waited on and her focus (13)
lasts until the placed field: the Wand at the dummy; Mirko hurt by two bolts and then mended, with
three bursts on his pulses and a `dump` after each (his health from the dump: AP13); Briar Patch
under the dummies (she stands on its rim: seen from inside), a short burst on every second and the
end; Healing Spring under Mirko, hurt again first; the placed field (she sits for focus, no target,
the circle under the pointer at three places and over Mirko, then a click on the ground); Thorn Flick
with the wand taken off and put back. `reel-guard.ui` holds the Block for 6 s (`press Shift 6`, a press
that does not block the script) through two of the master's blows, then presses Mend 0.6 s into his
wind-up so that his strike cuts it. `reel-action.ui` waits for Chill (`wait status me chill 30`),
presses Purify and catches the frame the bit clears (`wait status me chill gone 1`). `reel-fps.ui`
plays the First Person kit at the dummy. `reel.conf` is what the operator does before each: the
places, Mirko and Vesna up and down with T4's bot scripts.

### 5.4 The kit's sound file

What the game's dumps of the reel (`--sound-dump`) must contain, run by run, in order, is
`kit_wav.toml`: 66 cues in eight groups (the Wand; Mend on Mirko and his heals; Briar Patch; Healing
Spring; Thorn Flick; the Block and the cut Mend; Purify on Chill; First Person), each with its patch,
pitch, gain, distance and its onset after its key press (`after`), which a dump shows quantised to a
frame. The tester reads each dump against it with the cue trace, as T4 read today's (`beats.py`).

`gamengine-teams/audio/A8/kit-mock.wav` (27.4 s) is the same list rendered
from the game's own renders of the 37 patches and hers (3.5), each field's pulses cut to three: a
preview of the families in the order of the reel, to judge before a line of code exists. Its loudness
by group is in `mock_levels.txt` (3.5).

Against today (T4 10, `audio/elder-before/classic-sequence.wav`): today every cast of hers is the one
`cast` at the release, a heal and a Cleanse and a Block and Healing Spring are silent from first to
last, and a field's end is silent. With the kit: a charge from the press of every cast (the heals on
today's rising tone, the Grass ones on Grass's creak), a landing for every heal, a pulse for every
heal that gave health, a lift for every status taken, a knock and a flutter for every blow on the
book, and an end for every field.

## 6. What it needs that does not exist

One line each for the architect; "shared" where a first kit's part 6 already has it.

| # | What | Whose package | The cheapest way without it |
|---|---|---|---|
| 1 | **A player body's whole health on the wire**: 16 bits in `SpawnInfo::Player`, sent when a body enters sight (it changes only with the build or the gear) | the protocol and the HUD (a byte on the wire: the architect's) | the kit shows who is hurt (the numbers every client already gets), who is mended (Regen's motes), what each heal gave (the pulse and its number): 2.1 |
| 2 | **Health riding along for the own side within the near band** (1,536 u), not only the party's: one condition in `session.rs` (lines 499 to 503); 17 bits a friend a scheduled snapshot, 340 bytes a second for eight friends at 20 Hz | the server's | as #1 |
| 3 | **A friend's health drawn**: the rule under a friend's name, the target frame's bar and numbers for a friend, the party rows' bars (all exist for creatures and companions; they wait for #1) | the HUD's | as #1 |
| 4 | **The client's rule for a status lifted** (2.2): a cleansable bit clearing on a body a cleanse's pulse reached, within one band's interval of the pulse's tick; Purify's pulse and Healing Spring's eleven from the area's first sample and the row's interval, the ability inferred from the owner's last `acting` (as AP5's sound does) | the status marks (AP12) | the lifted status is drawn by its own end, without the flakes or the lift's sound; the wash on Purify's bodies stays |
| 5 | **The cues of two status sets**: `status/regen`'s `pulse` on each `Healed` for a body, and `status/cleanse`'s `mark` on each lift (both beats exist among the eighteen) | the new cues (P6) | Regen's number alone, silent, as today |
| 6 | **A field's own clock in the client**: its eleven pulses (first sample's tick plus the row's interval) and its end (plus the row's duration), for the own field from the prediction and another's by the inferred ability | the telegraphs (AP9) | the field drawn without its pulses' looks, its end on the zone's `AreaRemoved` with no warning |
| 7 | **The true circle at the aim from the cast's first tick**: a client twin of `Zone::aim_point` against the map and the drawn capsules | shared: the Sorceress's Seal (her 2.3) | nothing before the release, as today (two or three ticks late) |
| 8 | **The circle under the pointer while a Classic cast waits for its click** (`Hover::Cast`), in its waiting form (no front, the rim marching), and the line to a placed point beyond 500 u | shared: her Seal (4.2) | the circle from the click on, on the placed point |
| 9 | **Two sound rules**: a field's `pulse` line not heard on its release tick (the strike is its first pulse); the own body's hurt from an area's pulse at 0.45, not 1.00 (3.4) | the new cues (P6) | both heard: the strike frame of a Briar Patch she stands in reaches 0.82, past the soft clip |
| 10 | **The beats `blocked` and `broken` by the blow's kind** (the A6 answer 8: accepted for the new cues); her lines are in `sounds.toml` as comments | the new cues | a blow on her book heard as a hit, as today |
| 11 | **`ward_jolt` laid over the guard's clip on a blocked blow** | shared: the Soldier's `shield_jolt` (his #6) | the book held still while the flash and the flecks say it |
| 12 | **The `leaf`**: two triangles of their own, stem to tip (0.5) | the recipes (with her `tongue`) | two `tongue`s base to base |
| 13 | **First Person's own marks in the frame's space** (Regen's motes at the frame's sides, the wash, a lift's flakes) and **a cap of 60 px on a glint at the view model** | the recipes (with the Sorceress's Quickening edge, her 4.3) | the own marks not drawn in First Person (the HUD's chips say them); the flash at the view model drawn at a third of its size |
| 14 | **The browser's patches as floats** pass 2 MiB with the land's air (2,469,148 bytes before her kit, 2,664,560 with it: 3.3) | the sound's (a line for the architect) | natively nothing changes (16 bits: 63.5 % with the air); in a browser hold the air's loops at half their rate, or count the browser's floats against a line of their own |
| 15 | **`after`** for her casts' follow-through (`wand_zap`, `mend_lift`, `purify_wash`, `field_plant`, `field_raise`, `flick_focus`) | AP13 (in work) | the 0.12 s fade from the strike, as today |
| 16 | **Nine keyed clips** (`clips.toml`, with their `SOLVE` places) and the hold `focus` | the clips (an art package) | today's `zap` with the book behind her; the procedural shield arm for the guard |
| 17 | **A bolt's drawn tail never behind `TIP`** (her bolts start 12.5 u behind the wand's tip: 0.7 item 3) | the recipes | the bolt drawn from `SPAWN`, inside her fist, for its first 6 to 8 ms |

**If the game's rules change** (T4's three, on the first owner's list; not dressed now):

| # | The rule | What the kit would need |
|---|---|---|
| 18 | **Mend on herself** (a self target: a click on her own body in Classic, a key held in Action) | the zone accepting the caster as the target and laying Regen at the release (no dart): the bloom drawn at her `CHEST` on the release tick, the ring rising on her; nothing new in sound (the landing's line at `at = "body"`) |
| 19 | **Purify in Classic at her feet** without a walk to the target or a wait for a click | nothing more: it is drawn at her feet from the first tick already (1.4) |
| 20 | **Dispel on a key she can reach with the focus worn** | the "boon taken" look (IDENTITY 5: a violet-grey ring falling down the body, the boons' marks shattering) as the lift reversed, in dispel's ink (60,55,80); a falling glassy pop (a new patch, about 10 KB in 16 bits); the client's rule "a boon bit clearing on the body the dart reached at its drawn end"; the dart as Mend's in dispel's ink |
| 21 | **Healing Spring's lesson** ("Aim it at a foe": T4 8) | words only (`en.toml`): "Aim it at your friends" |

## 7. The check of this design

Every number here comes from a script beside this page, run on this machine on 2026-12-25 between
01:00 and 01:35 (load average 2.1 to 12; only short Python runs of mine; nothing of the game was built
or run), against `main` 673404b5 and `skills/standard` a35e4b3c.

### 7.1 Colours, against the grounds the client draws, and four visions

`colour_check.py` (the Soldier's method and measured grounds: an ink blended in linear light over a
ground as drawn, Machado 2009 for the three deficiencies at severity 1, CIEDE2000; 20 and over reads at
a glance, 10 to 20 side by side, under 5 is one colour):

| What | Against | Normal vision | The worst of four visions |
|---|---|---|---|
| Healing Spring's fill, Grass C at 0.12 | the bare floor, eight grounds | 7.2 to 24.4 | 2.6 (the rings' lit sand, a deuteranope) |
| Briar Patch's fill, Grass E at 0.18 | the same | 3.8 to 10.2 | 0.2 (the dungeon's dark floor, a deuteranope) |
| the two fills side by side | each other on one ground | 8.1 to 17.9 | 6.4 (the rings' sand) |
| the rims' tops (Grass C at 0.90) | the floor behind | 29.7 to 71.9 | 14.6 |
| the harmful rim's foot (Grass E at 0.85) | the floor | 22.3 to 34.7 | 0.8 (the dungeon floor) |
| the rims' lower stripes, help (Grass M) against harm (Grass E) | each other | 44.8 | 43.7 |
| a lifted status's flakes (its M) | the wash they leave (Grass C at 0.85 over a body) | | 11.0 (Root, Weakened: grass on grass) to 46.0 (Bleed); Shock 16.3, Expose 15.9, Burn 22.5, Chill 23.1 |
| Regen's motes (Grass C at 0.85) | a body's colours and the floor behind it | | 12.1 (a pale shirt) to 49.0 |

So: **the fills are tints** (as the Sorceress's fire on sand and the Soldier's blunt on stone were); a
dark fill on a dark floor is not seen at all by a deuteranope (0.2), so **a field is read from its rim
and its things** (the thorns, the motes), never from its fill alone: the rims' light tops read on every
ground in every vision (14.6 at the least), and the harmful rim's dark lower stripe stands 43.7 from
the helpful one's in every vision. That is why Briar Patch's rim has two stripes (2.3). Help against
harm by the fills alone is "side by side" (6.4 to 18.4): the rest of 2.3's table carries it. A lifted
Root or Weakened is thrown off in Grass's M over the wash's C (11.0: side by side); every other lift
reads at a glance or near it.

### 7.2 Triangles, the screen filled, and what reads at 10, 30 and 60 m

`fx_budget.txt`, `field_check.txt`:

- **A field for its ten seconds**: Briar Patch 240 triangles (its foe's rim 54 teeth more), Healing
  Spring 148, against today's field of 288 (three full sectors at 7.5 deg). **Four fields down**, two of
  each: 776 against today's 1,152. The fills are today's one disc a field at the same radius (four
  fields 200 to 500 u before her cover 8.3 % of the frame, as today's would); the standing bands add
  3.5 %.
- **Her kit at its busiest in a fight of sixteen bodies with four Elders** (two of each field down,
  twelve bodies under Regen, eight healed on one zone second, two darts and two blooms, a Purify with
  four washes and four lifts, a field being cast, four wand orbs, a Block struck): **2,275 triangles,
  6,825 vertices, 191,100 bytes**. The Soldier's busiest fight was 6,428 triangles in all (his kit
  1,872); hers in place of his gives about 6,830, inside the effects' buffer as the Soldier grew it
  (49,152 vertices). Not measured on a GPU: the bench (`check-look.sh --gate-fps`, the line 1.5 ms a
  frame) is the effects coder's, with the recipes live.
- **What reads where** (part 1's tables, 2.3): every cast's glow, every bolt, every bloom, wash and
  ring reads at 10 m (15 to 40 px); at 30 m the glows and bolts are 5 to 15 px, the bloom's ring 12 px,
  a field's rim 4.2 to 5.2 px with its pattern; at 60 m the fields are smudges with their ink (rims
  2.4 to 2.8 px), the bolts 6 to 7 px, and no small part is drawn beyond 37.5 m (motes, leaves, thorns,
  flakes, teeth). Regen's motes are 5.3 px at 10 m, 1.8 at 30 m and 1.4 at 37.5 m, then one glint at
  the chest. **A body standing in a field** sees its rim at 15 to 36 px whatever the distance from her.

### 7.3 Sounds, against 32 voices and 8 cues a frame

`voices.txt` (200 runs of 60 s, four Elders in a fight of sixteen, each at her cooldowns, Regen on eight
bodies healed every zone second): her kit's voices **mean 4.7, 99th percentile 12, most 22; no frame over
32; 0.1 cue a run dropped by the 8-a-frame cap**. With the first two kits' (both kits mean 12.0, 99th
23.1, most 39, the Soldier's `voices.txt`) the means sum to 16.7 of 32. The `most` lines that keep it
there: Regen's pulse at most two a frame (every Regen pulses on the same zone tick), Briar Patch's
pricks three, a lift three. The mock's loudest frame (`mock_levels.txt`) is Briar Patch's strike with
her standing in it, 0.71 at peak with the own hurt at 0.45 (0.82 at 1.00: 3.4).

### 7.4 Bytes

`render_patches.txt`: her nine patches **97,706 bytes in 16 bits** (195,412 as floats); natively with
the 37 of today 856,332 bytes (40.8 % of 2 MiB), with the land's air too 1,332,280 (63.5 %), leaving
764,872. Every patch's 16-bit change is 75.8 to 84.5 dB under its own RMS (AP7a's floor is 70). In a
browser, as floats, the land's air already passes 2 MiB before her kit (part 6 #14).

The effects: her recipes as content add 38 beats to the effects' table (`recipes.toml`); the recipes'
package measures the table's bytes against the bundle's line (AP8's brief: about 19 KB left on `main`,
"the recipes may not fit"), so her kit's share is its count of layers: 113 layers in 38 beats, against
the Soldier's 236 in 66.

### 7.5 What was not checked

- Nothing was seen or heard in the game: the looks are numbers and the patches are files nobody has
  listened to (`audio/A8/16bit/*.wav`, `audio/A8/kit-mock.wav`).
- The clips are key tables with `SOLVE` places, not solved on her skeleton; the book's box was checked
  against her mesh only for today's `idle` and `zap` (`clash_detail.txt`). Each target was checked for
  reach only (`reach_check.txt`: 24 targets, every one within her arm and the prop's offset, three at
  full stretch: the hanging arm of `idle_focus` (and `wand_zap`'s first key, which is it) and Purify's flung wand; three of the first draft were
  out of reach and were moved: Purify's book at the strike, both fields' wand tips at theirs).
- The client twin of `aim_point`, the rule for a lift, and a field's clock are specified, not written:
  how often the twin's circle and the zone's area differ (another body between her and her target; a
  target above or below her line: SORCERESS-KIT.md 2.5) is not measured.
- `sounds.toml` was checked by a Python copy of `sounds.rs`'s rules; the real check refuses it until
  her nine patches exist (3.4).
- The frame cost on the integrated GPU; the triangles are counted, not timed.
- The reel scripts were not run (the brief: no game is run here); their pointer positions for Mirko are
  T4's at `look 0 30` (1185, 690) and may move a few pixels with the kit's bodies.

## 8. Hand-over

### 8.1 For the coders

- **The data files hold every number; this page says why.** `recipes.toml` (38 beats, written by
  `make_recipes.py` from one table: change the table, not the file), `sounds.toml` (her nine sets in the
  built form), `patches.toml` (nine patches: their game renders are `audio/A8/float/`, by AP7a's port),
  `clips.toml` (nine clips, eight play rows, the hold `focus`), `kit_wav.toml` (what the dumps must
  hold), `identity_kit.toml` (her inks).
- **The order that shows something soonest**, by package:
  1. **The patches and the sets** (the sound's coder): add the nine patches after `Crack` (AP7a's
     hand-over: a `Cue` variant, `Cue::ALL`, `PATCHES`, `CUES` to 46, a pin), then `sounds.toml`'s nine
     sets into `assets/content/sounds.toml` and `sound = "<key>"` on her seven rows; the check refuses
     the sets until the patches exist. Then the cues of `status/regen` (a `Healed` for the body) and
     `status/cleanse` (a lift), and the two rules of 3.4. Today she is heard as one `cast` at every
     release: this is the largest change a player hears.
  2. **The heal's look** (the status marks' package): Regen's mark and pulse (2.1), the bloom (Mend's
     `impact_body` beat), the wash and the lift with its rule (2.2). It needs no telegraph and no clip.
  3. **The fields** (the telegraphs' package): the true circle from the first tick at the twin of
     `aim_point` (shared with the Seal), the two fronts, the rims with Briar's two stripes, the fields'
     ten seconds, their pulses, the end coming and the end (2.3), Classic's circle under the pointer
     (2.5).
  4. **The casts' glows and bolts** (the recipes): at `TIP` and `BOOK` read from the pose; the bolt's
     tail never behind `TIP`; First Person's cap of 60 px.
  5. **The guard**: the band and its outcomes (2.4), with the `blocked` beat when it comes.
  6. **The clips** (8.2), then `after` on them (AP13).
- **Traps.**
  - Mend's dart is a packet of amount 0: no hit word comes from it. Its landing on a body is the
    drawn end of the dart (the own) or the zone's bolt's last place (another's), and that is where the
    bloom and `heal_rise` are made; do not wait for a `Hit`.
  - `Healed` comes only when health came back, and only on the zone's whole seconds: a pulse look on a
    whole body would be a lie. The own body's pulse comes from its own health rising (`fx.rs` today),
    not from a `Healed` for it.
  - A field's pulses are on its own clock, the heals on the zone's: two beats a second, up to 950 ms
    apart (2.3). Briar's pricks are the zone's words of grass hits on a pulse tick: a pulse is not a
    blow, so nothing flinches.
  - A Cleanse is not on the wire. The lift is a bit clearing on a body the pulse reached; a bit that
    clears at another time is the status's own end. Purify needs sight (`requires_los`); the Spring
    does not.
  - Briar Patch's first pulse is its release tick, and it hurts her where she stands in it
    (`exclude_actor = false`): the circle counts down to it; do not "fix" it by excluding her (it is the
    row's intent: "the thorns hurt everyone a little"). Not so since 2026-12-29: the thorns are for
    foes alone (`hurts = "foes"`), and she stands in it and is only fed.
  - The focus has no hold today (`OTHER`): her guard is the procedural shield arm until
    `[holds] focus = ["focus"]` and the `ward` row are in.
  - `wand_zap` replaces `zap`'s row for the wand hold: a wand without the focus (Dispel's build) plays it
    too, with an empty left hand held where the book would be: harmless.
- **Run the reels** on a stage slot with `--sound-dump` and `--sound-trace`, muted, never with sound
  playing (COMMON.md 1); a headless run gives pictures and no sound.

### 8.2 For the designer who bakes her clips

- **Measure on her own model with her props' built meshes**: `avatars/elder.gmm` (8,313 vertices; her
  arm is 16.5 u to the hand, her shoulders 4.7 u off her centre line), `props/wand.gmm` (its tip 11.2 u
  past the grip, along the prop's +X) and `props/focus.gmm` (a box 8.5 by 6.8 by 2.4 u standing out of
  the hand along the prop's +Y, its covers on ±Z). `elder_fk.py` poses her as the client does (the
  Soldier's `fkbase.py`); `clash_detail.py ROOT KEY:T ...` counts her vertices inside the book by bone
  and their depth. Today: the book's corner 1.1 u into her left thigh at ease; behind her hip in every
  cast.
- **Key the left arm in every clip** (A7's lesson: the library's free arm wrecks every library clip on
  a body that holds something in the other hand). Begin with `idle_focus` (the idle's own rotations and
  its inward turn, the left arm out 4 to 6 deg), because every other clip starts and ends on it.
- **The `SOLVE` places** in `clips.toml` give each key's anchor target in her feet frame (`TIP`,
  `BOOK`, `BOOK_N`); solve them on her skeleton (A5's `a5_solve.py` is the model: a target for the
  anchor, a forward elbow, small twists, clearance), then check every frame against her mesh and the
  book's and the wand's volumes. Legs by IK where they move (`ward`'s crouch), as `quicken`'s were.
- **Key times on frames** (four decimals where two are not exact: A7). The strike marks are `wand_zap`
  and `mend_lift` 0.20, `purify_wash` 0.2667, `field_plant` and `field_raise` 0.40, `flick_focus` 0.20:
  each stretch stays within x1/3 to x3 (1.0). Where the bolt leaves (the strike of `wand_zap` and
  `mend_lift`), keep `TIP` within 3 u of `zap`'s (28.5, -4.4, 41.9): the effects' fallback stands on it.
- **What tells her casts apart on her body** is the book: lowered (the Wand, Thorn Flick, Briar Patch),
  raised to the chest (Mend), both hands together and then flung out (Purify), raised before the face
  (Healing Spring), stood up before her (the Block). Judge it on her body in the renderer from Action's
  camera behind her, where the wand's tip is hidden by her, and at 10 and 30 m.
- **Rows that wait for code**: `ward_jolt` (laid over the guard on a block: the Soldier's
  `shield_jolt`'s mechanism), and the tails after each release (`after`, AP13). After baking: the
  content's version plus one and the bundle rebuilt; `gm-tools`' clip test pins the clips' keys in
  order (A5 found it fails on new clips: its patch is the model).
