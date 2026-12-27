# The Soldier's kit, beat by beat: a specification to build from

Draft A6 of team Abilities (designer seat), 2026-12-24. Read against the abilities worktree
`the checkout-abilities` on `skills/standard` at `1886264e` (its contract
`docs/FEEL.md` v0 with AP1 to AP4 kept) and `main` at `01c8fb99`; `abilities.toml`, `anims.toml`,
`items.toml` and the bundle's models and clips are the same in both. Two commits landed on the
branch while this was written and were read for what they change here: `4ae12894` (the patches moved
unchanged from the client's `sound/synth.rs` to `gm-model/src/sound.rs`; "synth.rs" below means
that code) and `8b7e400e` (sound sets as content: `assets/content/sounds.toml`, SOUND.md 2.1; the
kit's sets in that form are `soldier/sounds.toml`, 3.5). Nothing in either checkout was changed,
built or run: the branch's files were read with `git show` and `git archive` into a scratch folder.
Proposed, not decided: what needs a decision is in part 6 and in the report.

The kit is the Soldier's with his starter sword and shield, Water, Action first (KITS.md 2): the
sword's chain (Sword, Backcut, Downcut) and its Thrust, Shield Bash, Shield Wall, Mighty Strike,
Illusion Slash, Break Armor, his empty hands (Fists and Hook); in First Person the musket with its
Carbine and its reload, the Kick, Mighty Strike and the knife. The marks it leaves: Exposed and
Weakened (Break Armor), Knocked Down (Downcut), Slowed (the musket, the Carbine), Staggered (any
blow that fills a body's stagger). Water is his element and nothing of his kit is Water: it is
seen in his aspect ring at the feet only, as it is drawn today.

He is the blow half of the standard, as the Sorceress is its spell half. What her kit settled for
every body is used here and not redefined (0.2); what blows need that spells did not is made exact
here (parts 1 and 2).

| Part | What |
|---|---|
| 0 | Conventions: what is kept from her kit, his body and his weapons, anchors, weights, inks; what reading his clips and rows corrected |
| 1 | Each ability beat by beat, on its time line at 64 Hz and 20 Hz |
| 2 | The blow's own questions: the arc on the floor, the trail, the hit-stop, the flinch and the knockdown, the camera impulse, the block |
| 3 | The new patches, in the synthesiser's own terms, and their bytes |
| 4 | First Person and Classic |
| 5 | The reel: the shot list, the reel's script, the kit's sound file |
| 6 | What it needs that does not exist, each with the cheapest way to do without it |
| 7 | The check of this design: colours, triangles and the screen filled, what reads at 10, 30 and 60 m, voices, bytes |
| 8 | Hand-over: for the coders, and for the designer who bakes his clips |

Data beside it, in `drafts/abilities/soldier/` (every number in this page that is not the rows'
own comes from one of these; each check's docstring gives the command that made its `.txt`):

| File | What it holds |
|---|---|
| `recipes.toml` | every beat's effect as primitives: anchors, sizes, inks, curves, triangles, the screen at 10 m |
| `make_recipes.py` / `.txt` | the generator of `recipes.toml` and each beat's triangles |
| `sound_sets.toml` | every beat's sound: patch, pitch, gain, layer, start and stop |
| `sounds.toml`, `sounds_check.py` / `.txt` | the same sets in the form of `assets/content/sounds.toml` (8b7e400e), as far as it holds them, and their check |
| `patches.toml` | the eight new patches in the synthesiser's terms |
| `clips.toml` | the `[[clip]]` and `[[play]]` rows the kit adds to or changes in `anims.toml` |
| `kit_wav.toml` | the kit's sound file, cue by cue, in order |
| `reel.ui`, `reel-classic.ui`, `reel-fps.ui`, `reel.conf` | the reel's scripts (Action, his own style, then what differs in Classic and First Person) and what an operator does before each |
| `identity_kit.toml`, `inks_linear.txt` | the kit's inks, the measured grounds, the inks as a vertex takes them |
| `fkbase.py` | the client's forward kinematics in Python (A5's, with the left grip for the shield): used by the checks below |
| `timeline.py` / `.txt` | every tick of the kit at 64 and 20 Hz, from `abilities.toml` itself; the chain; the guns' rhythm; "heavy" by two rules over every blow of the game |
| `blade_fk.py` / `.txt` | his sword, shield, fists and foot through every blow clip of his kit, posed on his own skeleton; each ability's stretch of its clip |
| `library_clips.py` / `.txt` | the free libraries' unused clips timed on their own skeleton: hands, foot, head, pelvis every 1/30 s |
| `library_tip.py` / `.txt` | the sword's tip through unbaked library clips, from the library's hand and his own T-pose offsets (checked against `blade_fk.txt`: within about 2 u) |
| `sweep_check.py` / `.txt` | where each blow's blade passes through its own arc: bearing, height, reach, in and out |
| `arc_check.py` / `.txt` | whether the wedge drawn at a row's reach and arc is what the zone catches |
| `telegraph_check.py` / `.txt` | whether the wedges' rims and fronts read, through each camera, at 10, 30 and 60 m |
| `colour_check.py` / `.txt` | the kit's layers over the grounds, in linear light, four visions |
| `fx_budget.py` / `.txt` | triangles and the screen covered at 10 m by every recipe, and a fight of sixteen bodies |
| `synth_check.py` / `.txt` | the new patches rendered by the port of the synthesiser, measured; the mock sound file |
| `patch_budget.py` / `.txt` | the bytes in 16 bits and as floats, and the running total against the cap |
| `voices.py` / `.txt` | the kit's sounds against 32 voices and 8 cues a frame |
| `fp_check.py` / `.txt` | where First Person draws the musket's muzzle, the knife and the falling front |
| `shotlist.py` / `.txt` | where each beat of the reel falls in its burst, frame by frame |
| `mock_levels.txt` | the mock sound file's groups: their cues, their loudest 50 ms and their peak (`synth_check.py` with `kit_wav.toml`) |

## 0. Conventions

### 0.1 What this is

A coder builds each package of the kit (sound sets, effect recipes, the wedges, the hit-stop, the
flinch, the camera impulse, the status marks, the clips) from this page without deciding anything
about look, sound or motion: every size, colour, time, pitch and pose is here or in the data beside
it. What a coder still decides is how to write it, never what it shows. Timing is the server's
(FEEL.md 1, START.md 1): every beat starts on a tick the zone already has; nothing here hides,
shortens or lengthens a wind-up. Combat numbers are the rows', quoted, never changed; the one kind
of row number this page proposes to change is `hit_stop_ms`, which nothing in the simulation reads
(2.3).

### 0.2 What is used from her kit, unchanged

SORCERESS-KIT.md and the architect's eight answers (reports/2026-12-24-A4, at its end) settled these
for every body; this kit uses them as they are and says so where it does:

- **Inks** are the identity's sRGB, three tones each (C core, M main, E edge), converted once to
  linear light before a vertex (`render.rs` `linear`). Alpha is coverage and is not converted.
- **Friend or foe is a rim's pattern** on a band 8 u tall standing on the shape's outer edge: the
  own whole, an ally's dashed (40 u on, 24 off), a foe's in teeth (16 u wide, 8 tall, one every
  16 u); the fill and the rim take the ink of what the ability is, whoever uses it.
- **A telegraph's five parts**, drawn in this order: the faint fill (the whole true shape, flat
  0.6 u over the floor), the filled part (what the wind-up has covered), the front (a ring 4 u wide
  in C at 0.75: when it reaches the rim, the blow lands), the rim, the side's pattern.
- **An ability whose point is a status takes the status's ink** (none of his: 1.9 says why Break
  Armor is not one).
- **Distance**: 2.2 px a unit at 10 m (320 u), 0.73 at 30 m, 0.37 at 60 m at 1920x1080 with 75 deg
  of vertical field; beyond 1,200 u no small parts (no teeth, no sparks, no ribbons); heard with
  gain 1/(1 + d/256), 0.44 at 10 m, 0.21 at 30 m, 0.12 at 60 m, nothing beyond 2,048 u; late by up
  to 1 tick at 30 m and 5 ticks at 60 m in a fight zone (64 Hz), 1 tick at 60 m in the town.
- **Primitives** (`fx.rs`, 7.5 deg segments): `glint` 4 triangles, `streak` 2, `sector` and
  `band_with` 2 a segment, `line` 2, `wall` 48, `disc` 20; and her `tongue` (fire's; none here)
  and the 15 deg segment step for rings of 64 u or more.
- **Curves** `lin`, `in`, `out`, `flare` as SORCERESS-KIT.md 0.6 has them; "a -> b `out` over T"
  means a value going from a to b by the curve over T seconds.
- **Sound**: a beat names a patch, a pitch (the playback step: 2 is an octave up and half as long;
  clamped 0.25 to 4), a gain (times the distance's; at most 1), where it is heard from, how it
  ends; a layer is a second cue on the same frame; Stop is the 8 ms fade of the accepted stoppable
  voice. Families: what her kit made (`blunt_swing`, `blunt_hit`, `boon_land`, `boon_end`) and
  today's twenty serve here with other pitches, gains and layers before anything new is made.
- **A hit is heard on every struck body within hearing**, by damage kind, from the zone's word,
  shown on the drawn blow (FEEL.md 3.5); the own hand's word is shown as it comes (FEEL.md 9).
- **The hit-stop is a hold of the pose in the client's presentation; the camera impulse is on by
  default, small, with a setting to turn it off.** Another body's area is drawn from its tick.
- **The anchors are read from the pose each frame**, as the staff's head is (A5's answer).

### 0.3 His body, his sword, his shield (measured on the bundle's own files)

`blade_fk.txt` part 0, from `assets/built/content/avatars/striker.gmm` (the Soldier's look,
`striker_mail` in `avatars.toml`) and `props/*.gmm`, posed as `gm-model` poses (`fkbase.py`):

- **His body**: the striker's frame, a capsule r 14 by 56 tall; the eye 46 u over the feet (the
  player hull's 22 over an origin 24 up); the hips 30.4 u; the head bone 51.2; the chest 37.7; the
  shoulders 6.8 u either side of his centre line; 17.9 u from the shoulder to the fist (`prop_r`).
  Units: 32 u = 1 m; his frame +X forward, +Y left, +Z up, the origin on the floor between his feet.
- **The sword** (Quaternius' warrior sword, `fit` turned 90 about X, scale 0.36): in the prop's own
  space the grip at the origin, the pommel at x -5.4, the guard x 3.8 to 6.1 (6 u across), the
  blade from x 6.1 to its tip at x 31.2: 25 u of blade, 4.2 u wide at its base and 1.4 at the tip,
  its flat 0.4 u thick, its edge along the prop's Y. Points used below: `BASE` (6.5, 0, 0), `MID`
  (18.8, 0, 0), `TIP` (31.2, 0, 0).
- **The shield** (the heater, held by `prop_l` with the left grip): 20.6 by 16 u, its face along
  the prop's +Z with the boss 4.5 u out. Points: `SHIELD` (0, 0, 2.1), its centre; `BOSS` (0, 0,
  4.5); its face's normal, the prop's +Z.
- **The musket** (fit turned 88 about Y): its long axis is the built mesh's +Y, the muzzle at y
  33.9. The zone's shot leaves the eye plus 20 forward, 4 right, 2 down: (20, -4, 44) from his
  feet (`resolve_origin`, the row's `spawn = { weapon = [20, 4, -2] }`); Illusion Slash's wave
  leaves (16, -4, 44).

At ease (`idle_blade`) the blade stands nearly upright beside his right shoulder (its tip at (10.7,
-6.8, 62.6), 73 deg over level), the fist at (2.8, -11.8, 32.8); the shield hangs at his left hip
(its centre (2.2, 9.4, 28.5)) with its face turned out to his left (normal (0.36, 0.93, 0.03)).

### 0.4 Anchors

Read every frame from the pose the body is drawn in (the right hand's `prop_attach`, the left's
`prop_attach_left`, a bone's skinned pivot), as `Avatars::push` has them:

| Anchor | Where | How the client knows it |
|---|---|---|
| `TIP`, `MID`, `BASE`, `GRIP` | the sword's points (0.3) and the grip | `prop_attach` times the prop point |
| `TIP@-k` | the tip and the base at earlier moments of the same clip: clip time minus 0.02 k s | the clip sampled at that time, skinned along the right arm's chain alone (hips, spine, chest, clavicle, upper arm, forearm, hand, prop) with the body's present root; nothing kept between frames (2.2) |
| `SHIELD`, `BOSS`, `SHIELD_N` | the shield's centre, its boss, its face's normal | `prop_attach_left` times the point; the normal is the prop's +Z turned |
| `FIST_R`, `FIST_L` | the `prop_r` / `prop_l` pivot as posed | the skin of the pose |
| `TOE_R` | the right toe's pivot (the Kick lands with it) | the skin of the pose |
| `FEET`, `CHEST`, `OVER` | his feet; 32 u up (`fx.rs` `chest_of`); 66 u up | the body |
| `EYE` | 46 u over his feet: where the zone measures every arc from | the body |
| `SPAWN` | where his bolts begin (0.3) | `resolve_origin`, as `own_launches` does |
| `HIT` | where a blow landed | `Hit.at` of the zone's word |
| `FLOOR@` | a point dropped to the floor under another (the arc's far edge, the tip's lowest place) | a trace down 64 u |
| `MUZZLE` | the musket's muzzle: on a body `prop_attach` times (1.0, 33.9, 1.3); in First Person the view model's (4.1) | the prop's built mesh |

When a pose is not drawn (a body beyond the model cache's reach) the anchors fall back to the
strike's place in the body's yaw frame, from `blade_fk.txt`: the Sword's `TIP` (41, 0, 30), its
`GRIP` (21, -10, 30); the shield's `SHIELD` (13, -8, 40) (the Shield Bash's strike); `FIST_R`
(23, -4, 43); `TOE_R` (26, -10, 25).

### 0.5 Weight

A blow is drawn and heard by its **weight**, a class the client computes from the row's own
numbers (no field is added). Proposed, for the architect (A1 12.4 left "heavy" open, IDENTITY 1.4
wrote one rule before any blow was built from it):

| Class | Rule | His rows | What it gives |
|---|---|---|---|
| **light** | wind-up 120 ms or less | Backcut (120), Fists (90), Hook (80), Kick (120), knife (100) | the narrow trail and the light hit; the hold of 1 to 2 ticks; no wind-up sound |
| **medium** | the rest | Sword (150), Shield Bash (150), Thrust (200), Break Armor (200) | the full trail; the hold of 2 to 3 ticks |
| **heavy** | the row's `heavy`, or a wind-up of 250 ms or more | Downcut (260), Mighty Strike (350) | a rim 12 u tall where others' are 8 (2.1); a sound at the wind-up's first tick (2.1); the heavy swing and hit layers; the hold of 4 ticks (2.3); the camera impulse given and taken (2.5) |

Separately, a **shove** is any blow of knockback 200 or more (the Kick 320, Downcut 220, the Shield
Bash and Mighty Strike 200): the struck body's flinch is the heavy one, whatever the blow's class
(2.4). And a blow that **knocks down or launches** gives the body it lands on its own fall and its
own impulse (2.4, 2.5), whatever its class.

IDENTITY 1.4's rule (the `heavy` flag, a wind-up of 300 ms or more, or knockback of 220 or more)
makes the Kick heavy (320) and leaves the axe's quick blow heavy by its knockback (240), while a
wind-up of 260 (Downcut) is only heavy by its 220 knockback. Weight is what a watcher sees coming,
which is the wind-up; the shove is what the struck body takes, which is the knockback; so the two
are told apart here. Over every blow of the game (`timeline.txt`): the two rules agree on every
row but the Kick and the axe (heavy by IDENTITY, not by this one), the Rising Stab and Shadow Slash
(theirs launch or knock down: with this rule their impulse is the fall's on the body they land on,
not a heavy blow's).

### 0.6 Inks

The kit's inks, sRGB and as a vertex takes them (`inks_linear.txt` has four places):

| Ink | C / M / E (sRGB) | Linear (the vertex) | Used for |
|---|---|---|---|
| slash | 255,255,255 / 235,242,250 / 80,95,125 | 1,1,1 / 0.831,0.888,0.956 / 0.080,0.114,0.205 | the sword's blows, the knife, Illusion Slash |
| pierce | 255,248,230 / 205,195,180 / 110,85,60 | 1,0.939,0.791 / 0.611,0.546,0.456 / 0.156,0.091,0.045 | the Thrust, the musket's and the Carbine's bullets |
| blunt | 235,228,215 / 158,144,130 / 60,52,45 | 0.831,0.776,0.680 / 0.342,0.279,0.223 / 0.045,0.034,0.026 | the Shield Bash, the Fists and the Hook, the Kick; dust where a body falls |
| parry | 255,255,255 / 255,246,220 / 120,96,60 | 1,1,1 / 1,0.922,0.716 / 0.188,0.117,0.045 | the guard: the Shield Wall's band, a block's flash and sparks; the parry star when his blow is parried; the sparks over a staggered head |
| air | 245,245,255 / 190,185,245 / 70,60,130 | 0.913,0.913,1 / 0.515,0.485,0.913 / 0.061,0.045,0.223 | Exposed (air exposes: IDENTITY 5) |
| grass | 200,255,190 / 60,205,115 / 15,80,40 | 0.578,1,0.515 / 0.045,0.611,0.171 / 0.005,0.080,0.021 | Weakened (grass weakens) |
| ground | 235,200,140 / 145,100,45 / 55,35,15 | 0.831,0.578,0.262 / 0.283,0.127,0.026 / 0.038,0.017,0.005 | Slowed (ground slows) |
| smoke | 160,155,150 (C) | 0.352,0.328,0.305 | the musket's puff |
| powder | 255,248,225 / 255,205,120 / 150,90,35 | 1,0.939,0.753 / 1,0.611,0.188 / 0.305,0.102,0.017 | the musket's flash (new: the powder's fire, white-yellow, no element) |

The guard takes the parry's ink because a block and a parry are the one family that turns a blow
(IDENTITY 4 draws the block's flash "core white with a gold rim"); the two are told apart by
shape and time (a block's band stands at the feet while the key is held, a parry's above the
hands for 150 ms; a block flashes on the shield, a parry is a star of eight rays), and by sound.

### 0.7 What reading his clips and rows corrected

The drafts were written before anybody posed his body. Posed on his own skeleton, the clips and
the rows correct them in eight places; parts 1 and 2 are built on these:

1. **No blade reaches its arc.** At its furthest the sword's tip is 43 u from his centre line in
   the Sword's cut, 49 in the proposed Backcut, 55 in the Downcut's, 50 in Mighty Strike's, 54 in
   the Thrust (`sweep_check.txt`), where the rows reach 72 to 84 u from his eye (and a body is
   caught 14 u further, its own radius). A trail drawn on the blade alone would show half the reach
   the zone tests: "the damage area is guesswork" again. So every blow draws two things (2.2): the
   blade's own ribbon, and a crescent at the row's reach that sweeps when and where the blade
   sweeps. The wedge on the floor is the truth: a body whose capsule's footprint touches it is
   caught, and at the wedge's two far corners one up to 4.5 u short of it too (6 u for a
   colossus): about what the ring drawn at a body's feet (16 to 19.6 u across a 14 u capsule) adds,
   so "the ring at its feet touches the wedge" is the rule a player can see (`arc_check.txt`, every
   blow of the kit; bodies stand at least 32 u apart, two hulls).
2. **Three wind-ups barely move.** `stab` (the Thrust) and `punch` (the Fists) are the library's
   cross punch, whose fist does not move for its first 0.17 s; under the Thrust's 200 ms wind-up
   the blade drifts 3 u. `bash` brings the shield across in its wind-up and holds it still from the
   strike on. These are the first owner's "using a skill just moves the arm a bit": each gets a
   keyed draw-back (1.4, 1.5, 1.10).
3. **`Hit_Knockback` is a fall, not a flinch.** CLIP-GAPS 13 and A1 5.5 took it for the heavy
   flinch; on its own skeleton it throws the body back and lays it on the ground by 0.33 s (the
   pelvis from 26 u to 1.4), lying from 0.60 s (`library_clips.txt`). Its last frame is
   `LayToIdle`'s first (the pelvis 7.4 and 7.7 u behind the feet, lying). They are the knockdown and
   the getting up (2.4). The heavy flinch is keyed (2.4).
4. **The chain's second blow cuts the same way as the first.** `cut` (Backcut today) falls from his
   high right to his low left: the Sword's cut rises from his low right to his high left. Both
   sweep to his left. The library's own sword combo is `Sword_Regular_A` (the Sword's `slash`),
   `Sword_Regular_B` (a backhand from his left to his right at thigh height, which begins where `A`
   rests: the tip high in front) and `Sword_Regular_C` (a big wound-up falling cut). So: the Backcut
   takes `Sword_Regular_B`, the Downcut takes `cut` (it is a downcut, with a step, ending low), and
   Mighty Strike keeps `smash` (the overhead its key is named for), which the Downcut shared with
   it until now (1.2, 1.3, 1.7).
5. **Break Armor swings the plain Sword's clip.** Its own stroke is `Sword_Regular_C` without its
   quick low pre-sweep: the blade presented forward, circled up over his left and his head, and
   brought down from high right to low left (1.9).
6. **The hit-stop is 50 ms for every blow in the town.** Every row's 30 or 40 ms rounds up to one
   20 Hz tick; at 64 Hz they are 2 or 3 ticks. And Mighty Strike, his heaviest blow, holds less
   (30 ms) than the Downcut or Break Armor (40). 2.3 proposes two row numbers.
7. **The own blow's word comes after its swing.** FEEL.md 9 shows the own hand's hit when its word
   arrives, 83 to 100 ms after the drawn strike at 64 Hz (90 to 133 ms at 20 Hz): by then the
   sword's 62.5 ms active window is over. A hold of his pose then would stop his recovery, not his
   strike. 2.3 proposes the hold at the strike on the client's own contact test, the confirmation
   kept on the word (a decision: the report's first).
8. **The Shield Bash's "broken outer rim" for "cannot be parried"** (AUDIT.md) would be read as an
   ally's dashes. The side owns the rim's pattern; "cannot be parried" is said by the front instead:
   it stands up as a wall (2.6).

## 1. The kit, ability by ability

Each ability below has its row's numbers, its time line at 64 Hz and at 20 Hz (`timeline.txt`), and
per beat its body, its world, its sound, what the struck body shows and keeps, what a miss is, and
what an onlooker gets at 10, 30 and 60 m. `recipes.toml` holds every layer with every number,
`sound_sets.toml` every sound, `clips.toml` every clip row. S is the press tick; a blow is WINDUP
for its wind-up's ticks, SWING for its active ticks (the strike is the first), RECOVER after.

### 1.0 What every blow shares

Said once here, and not repeated under each ability:

- **The wind-up** shows the wedge on the floor from its first tick (2.1): the own body's from the
  press (its predicted script), another's from its first WINDUP sample naming the ability. A heavy
  blow is also heard from its first tick (2.1). Nothing else is drawn in the wind-up: the body's
  clip carries the rest.
- **The strike** is the SWING's first tick (FEEL.md 3.2): the clip passes its strike mark, the swing
  sound starts and the strike's look is made on the same frame (kept since AP3 and AP4). The
  look: the wedge's fill flashes (its C at 0.45, falling `out` to 0 over 0.20 s); the **reach
  crescent** or the kind's own front sweeps the row's arc at its reach (2.2); a blade draws its
  **ribbon** on the blade itself (2.2). The wedge's rim fades in 0.08 s.
- **The impact** is one of four, shown when the zone's word is shown (FEEL.md 3.5: another body's
  blow on its drawn strike, the own hand's as its word comes): a **hit** (the kind's hit shape at
  `HIT`, the body lit 0.14 s and its number as today, the hit sound by kind, the hold, the flinch,
  for a heavy blow the impulse), a **block** (the guard's flash on the shield, the shield's sounds,
  the striker alone held, no flinch: 2.6), a **parry** (the parrier's star and clang, the striker
  reels: 2.6), a **miss** (nothing: the crescent swept empty air, the swing is heard alone, the
  recovery plays whole).
- **The recovery** is the clip's, at up to twice its speed, cut by the next stance's fade; nothing
  is drawn in it. A chain's next stage pressed in it cuts it at once (`mover.rs` `try_activate`):
  its own wind-up and wedge begin on that tick.
- **The hit shapes by kind** (`recipes.toml` `hit (slash)`, `hit (pierce)`, `hit (blunt)`; heavy
  ones add a layer), drawn for every struck body:

| Kind | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over its span | Tris |
|---|---|---|---|---|---|---|---|
| slash (0.25 s) | the cut line | streak, with its dark copy under it | through `HIT`, along the crescent's way where it met the body (its slope: 2.2) | 30 long, half-width 1.6 (the copy 3.2) | slash C at the middle, M at the ends, 1 -> 0 `in` over 0.20 s; the copy slash E at 0.55 | | 4 |
| | sparks x5 | streak | from 5 points along the cut line, 5 u apart, flung across it and away from the striker at 140 u/s, falling at 240 u/s^2 | 3 -> 5 long, half-width 0.7 | parry C -> parry M, 1 -> 0 over 0.25 s | | 10 |
| | flash | glint | `HIT` | r 10 | slash C, 0.85 -> 0 `out` over 0.08 s | | 4 |
| heavy slash adds | the line and the flash larger | | | 40 long, half-width 2.2; flash r 16; sparks x8 | | | +6 |
| | dome | glint | `HIT` | r 12 | blunt C, 0.6 -> 0 over 0.10 s | | 4 |
| | ring on the floor | sector (step 15) | `FLOOR@` under the struck body | a ring 4 u wide, r 10 -> 30 `out` over 0.25 s | blunt M, 0.5 -> 0 | | 48 |
| pierce (0.15 s) | the star | streak x4, an X facing the eye | `HIT` | 4 -> 16 long `out` over 0.12 s, half-width 1.2 | pierce C -> pierce M, 1 -> 0 | | 8 |
| | through | streak | from `HIT` 12 u on along the blow's way | half-width 1.0 | pierce C, 0.9 -> 0 over 0.10 s | | 2 |
| | flash | glint | `HIT` | r 8 | pierce C, 0.85 -> 0 over 0.06 s | | 4 |
| blunt (0.40 s) | ring | streak x12, a ring facing the eye | about `HIT` | r 4 -> 18 `out` over 0.15 s | blunt C, 0.85 -> 0 `lin` | | 24 |
| | dust | streak x6, radial | from `HIT`, every 60 deg | 4 -> 14 out, length 5 | blunt M, 0.6 -> 0 over 0.40 s | | 12 |
| | dome | glint | `HIT` | r 10 | blunt C, 0.8 -> 0 over 0.08 s | | 4 |

  The slash and blunt shapes are the identity's (IDENTITY 2: "a diagonal cut line with sparks along
  it"; "rings and waves"); blunt's is the Sorceress kit's staff hit, the same layers.
- **The sounds by kind** are families (part 3): a blade's swing `slash_swing`, its hit `slash_hit`;
  a point's hit `pierce_hit`; a blunt blow's swing and hit `blunt_swing` and `blunt_hit` (hers);
  the heavy ones are the same patches pitched down with a blunt layer under them. The swing is
  heard at the strike from `GRIP` (the own body's at the listener); the hit from `HIT`.

### 1.1 Sword (`sword`)

**The row.** A melee arc 72 u x 90 deg, half height 40; wind-up 150 ms, active 60, recovery 300; 6
slash, knockback 150, stagger 20; up to 3 bodies (each next at 0.7); parryable; hit-stop 30 ms; the
magnet turns him up to 30 deg toward the nearest foe within 108 u at the press. Cooldown 600 ms; he
moves at 0.6x; cut by a stagger. Pressed again in its recovery or within 400 ms after it, the slot
plays the Backcut. His Attack: the left button in Action, key 1 in Classic; not in First Person.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | S to S+9 (10 ticks, 156.2 ms) | S to S+2 (3 ticks, 150 ms) | `slash` [0, 0.20) at 1.28x (1.33x): the coil | the wedge, filling | none (medium) |
| Strike | S+10 to S+13 (4 ticks, 62.5 ms) | S+3, S+4 (2 ticks, 100 ms) | [0.20, 0.33) at 2.08x (1.33x): the cut | the floor lit; the crescent rising right to left; the ribbon | `slash_swing` 1.00, 0.75 |
| Impact | on the drawn strike (another's); as the word comes (own) | | the hold 2 ticks (31.2 ms) / 1 tick (50 ms); the flinch | the slash hit | `slash_hit` 1.00, 0.90 |
| Recovery | S+14 to S+33 (20 ticks, 312.5 ms) | S+5 to S+10 (6 ticks, 300 ms) | [0.33, 1.40] at 2x (clamped from 3.4): 0.63 s of it, the rest cut | | |

**Body.** `slash` (exists: Sword_Regular_A and its recovery). Through the wind-up he sinks 18 u (his
head from 49 to 31 u by the clip's 0.17 s) and draws the blade back low behind his right hip (the
tip from ahead of him at (22, -7, 49) round to (-22, -30, 27) at the strike mark), while the shield
swings forward and low across his belly as a counterweight (from his left hip to (24, 0, 22)). The
strike mark 0.20 is the coil's end. In the active ticks the cut rises: the tip through his front
right at knee height (bearing -45 deg at 14 u, the clip's 0.236), across his front (25 u high, 43 u
out) to his front left at chest height (bearing +25, 46 u), ending high over his front (64 u); the
shield is pulled back to his left as his shoulders turn. Then the blade is lowered back to the ready
beside his right shoulder. `blade_fk.txt`, `sweep_check.txt`.

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | the wedge | 2.1 | `FEET` (his eye's place), his drawn yaw | 72 x 90 deg | slash: 2.1's table | fills with the wind-up | 100 (a foe's 115, an ally's 44) |
| Strike (0.36 s) | the floor lit | sector | as the wedge | the wedge | slash C, 0.45 -> 0 `out` over 0.20 s | | 24 |
| | the crescent | 2.2's band | the eye's place, at the reach | r 72; swept -45 -> +45 deg (right to left) over 0.10 s; its centre 14 -> 52 u high along the sweep; 10 tall | 2.2: the leading 15 deg slash C 0.95, behind it slash M 0.85 -> 0; its dark foot slash E 0.5 | gone 0.16 s after the sweep | 48 |
| | the crescent's floor ribbon | sector | at the crescent's height | 0.7 x 72 to 72, swept with it | slash M, 0.30 -> 0 | (for the cameras above: Classic) | 24 |
| | the ribbon | 2.2's ribbon | `BASE`, `TIP` and `TIP@-1..-3` | the blade over the last 0.06 s of its clip | slash C at the tip -> M at the base, 0.9 newest -> 0 oldest; dark copy slash E 0.45 | while the clip is in [0.18, 0.37] | 12 |
| Impact | the slash hit | 1.0 | `HIT` | | | | 18 |

**Sound.** The blade's whoosh at the strike, bright and short (`slash_swing` 1.00, 0.75: 130 ms, a
band of noise rising 700 to 4,000 Hz with a thin edge-whistle under it, part 3). The hit from its
word, at `HIT`: `slash_hit` 1.00, 0.90 (a high bite, two steel partials and a thump of flesh). A
hit is the swing **and** the bite: a miss is heard as the bite's absence.

**Struck.** Lit 0.14 s, its number, the cut line across it rising from the striker's right to his
left with sparks flung off it, the light flinch (`hit` laid over: 2.4), both bodies held 2 ticks
(31.2 ms) at 64 Hz, 1 tick (50 ms) at 20 Hz (2.3); its stagger builds by 20. **Blocked**: 2.6.
**Parried**: 2.6. No mark.

**A miss.** The crescent sweeps empty air at its reach, the floor flashes, the ribbon trails the
blade, the whoosh alone; the whole recovery is played.

**Onlookers.**

| | 10 m (320 u) | 30 m (960 u) | 60 m (1,920 u) |
|---|---|---|---|
| The wedge | its reach 158 px, its rim 18 px tall | 53 px, rim 6 px; a foe's teeth 12 px wide | 26 px; the rim 3 px, no teeth (beyond 1,200 u) |
| The strike | the crescent 22 px tall sweeping 158 px of arc; the ribbon 55 px | 7 px and 53 px; the ribbon 18 px | 4 px and 26 px; no ribbon |
| The hit | the cut line 66 px, its sparks | 22 px, sparks 4 px | 11 px; no sparks |
| Heard (gain x distance) | the swing 0.33, the bite 0.40 | 0.16, 0.19 | 0.09, 0.11 |
| Late by (64 Hz / 20 Hz) | 0 / 0 | up to 1 tick (16 ms) / 0 | up to 5 ticks (78 ms) / 1 tick (50 ms) |

### 1.2 Backcut (`sword_2`)

**The row.** 76 u x 110 deg, half height 40; wind-up 120 ms, active 60, recovery 280; 6 slash,
knockback 60, stagger 25; up to 3 (0.7); parryable; hit-stop 30 ms; the magnet 30 deg. Cooldown
600 ms; 0.6x; the Downcut follows within 400 ms. The second press of his Attack in the chain.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | the Sword's S+14 (its recovery's first tick) at the fastest: S' to S'+7 (8 ticks, 125 ms) | S' to S'+2 (3 ticks, 150 ms) | `backcut` [0, 0.20) at 1.60x (1.33x) | the wedge, filling | none (light) |
| Strike | S'+8 to S'+11 (4 ticks, 62.5 ms) | S'+3, S'+4 (100 ms) | [0.20, 0.30) at 1.60x (1.00x) | the floor lit; the crescent left to right, low; the ribbon | `slash_swing` 1.12, 0.70 |
| Impact | | | held 2 ticks / 1 tick; the flinch | the slash hit | `slash_hit` 1.06, 0.90 |
| Recovery | S'+12 to S'+29 (18 ticks, 281.2 ms) | S'+5 to S'+10 (300 ms) | B_Rec at 2x | | |

**Body.** `backcut` (new row: the library's Sword_Regular_B and its recovery, `clips.toml`). It
begins where the Sword rests, the blade high over his front: in the wind-up the hilt comes down to
his left hip and the blade is laid back across his body, its tip behind his right hip at the strike
mark ((-13, -13, 29)); in the active ticks it cuts back across from his left to his right at thigh
height (the tip through his front 18 u high and 41 u out, then out to his right at 38 u), the body
low (the library's head at 28 u). It holds the blade out to his right and draws it back to the ready.
Told from the Sword by the way it goes (to his right, where the Sword went to his left) and by its
height (flat and low, where the Sword rose).

**World.** As the Sword's but for the arc and the crescent:

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | the wedge | 2.1 | `FEET` | 76 x 110 deg | slash | fills with the wind-up | 124 (foe 141, ally 54) |
| Strike (0.36 s) | the floor lit | sector | | the wedge | slash C, 0.45 -> 0 `out` 0.20 s | | 30 |
| | the crescent | 2.2 | at the reach | r 76; swept +55 -> -55 deg (left to right) over 0.10 s; its centre 18 -> 34 u high; 10 tall | as the Sword's | gone 0.16 s after | 60 |
| | its floor ribbon | sector | | 0.7 x 76 to 76 | slash M, 0.30 -> 0 | | 30 |
| | the ribbon | 2.2 | the blade | over the last 0.06 s of its clip | as the Sword's | while the clip is in [0.18, 0.34] | 12 |
| Impact | the slash hit | 1.0 | `HIT` | its cut line level, sloping 8 deg up to the striker's right | | | 18 |

**Sound.** The whoosh pitched up 12 % (`slash_swing` 1.12, 0.70: 116 ms, quicker and brighter), so
the second cut answers the first; the bite at 1.06. AUDIT.md proposed 1.08; 1.12 is a whole tone,
which an ear tells from the first at once where 8 % is a narrow step.

**Struck, blocked, parried, a miss**: as the Sword's (1.1), the cut line level.

**Onlookers.** The wedge 167 px at 10 m (56, 28); the crescent sweeps the other way, low: at 10 m
its centre passes 40 px over the floor where the Sword's ends 114 px up. Heard: 0.31, 0.15, 0.08
(swing); 0.40, 0.19, 0.11 (bite).

### 1.3 Downcut (`sword_3`)

**The row.** 80 u x 70 deg, half height 44; wind-up 260 ms, active 70, recovery 450; 8 slash,
knockback 220, stagger 40; up to 2 (0.7); parryable; hit-stop 40 ms; the magnet 30 deg; on a hit,
Knocked Down for 1,500 ms (a second control of its kind within 10 s lasts half, a third does
nothing: MODES.md 4.5). Cooldown 900 ms; 0.4x. The chain's end. **Heavy** (0.5: its 260 ms wind-up)
and a **shove** (220).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | at the fastest the Backcut's S'+12: S'' to S''+16 (17 ticks, 265.6 ms) | S'' to S''+5 (6 ticks, 300 ms) | `cut` [0, 0.27) at 1.02x (0.90x): the lift | the heavy wedge, filling | the heave: `dash` 0.62, 0.25 at its first tick |
| Strike | S''+17 to S''+21 (5 ticks, 78.1 ms) | S''+6, S''+7 (100 ms) | [0.27, 0.37) at 1.28x (1.00x): the downcut and the step | the floor lit; the crescent falling right to left to the floor; the ribbon; dust where it lands | `slash_swing` 0.70, 0.80 + `blunt_swing` 0.80, 0.45 |
| Impact | | | held 4 ticks (62.5 ms) / 2 ticks (100 ms), proposed (2.3); the struck body falls | the heavy slash hit | `slash_hit` 0.62, 0.90 + `blunt_hit` 0.70, 0.70 |
| Recovery | S''+22 to S''+50 (29 ticks, 453.1 ms) | S''+8 to S''+16 (450 ms) | `cut` [0.37, 1.40] at 2x: 0.91 s of it | | |
| The fall | Knocked Down on S''+17 or the tick it lands: 96 ticks (48 the second time) | 30 ticks (15) | 2.4: `fall`, lying, `get_up` | the dust ring of the fall | `land` 0.70, 0.60 + `blunt_hit` 0.55, 0.40; at the end `dash` 1.60, 0.30 |

At its fastest the chain strikes on S+10, S+22 and S+43 at 64 Hz (156, 344 and 672 ms after the
first press), on S+3, S+8 and S+16 at 20 Hz (150, 400 and 800 ms), and is over by 1.20 s (64 Hz) or
1.35 s (20 Hz) (`timeline.txt`).

**Body.** `cut` (exists: the library's sword attack; it was the Backcut's). The blade is lifted on
his right side over his shoulder in the wind-up (its tip 72 u high at the clip's 0.20), its weight
read in the slow rise (the clip at its own speed); at the strike it falls diagonally with a step
into it: through his front right high (bearing -28 deg, 62 u), his front at chest height (54 u
out), his front left low, to 9 u over the floor at his left (51 u out, bearing +63) where it rests;
he crouches with it (his head from 46 to 34 u). Then the blade is drawn up and back to the ready.
It flows from the Backcut, which leaves the blade out to his right.

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | the wedge, heavy | 2.1 (its rim 12 u tall) | `FEET` | 80 x 70 deg | slash | fills with the wind-up | 84 (foe 100, ally 37) |
| Strike (0.45 s) | the floor lit | sector | | the wedge | slash C, 0.55 -> 0 `out` 0.25 s | | 20 |
| | the crescent, heavy | 2.2 | at the reach | r 80; swept -35 -> +35 deg (right to left) over 0.10 s; its centre 64 -> 6 u high: it ends in the floor at the wedge's far left corner; 12 tall | as the Sword's, the leading edge 20 deg | gone 0.20 s after | 40 |
| | its floor ribbon | sector | | 0.7 x 80 to 80 | slash M, 0.35 -> 0 | | 20 |
| | the ribbon, heavy | 2.2 | the blade | over the last 0.125 s of its clip (five earlier samples) | as the Sword's, its copy 2 u wider | while the clip is in [0.25, 0.40] | 20 |
| | the bite in the floor | glint x3 and a ring | `FLOOR@` under the crescent's end (80 u out, +35 deg) | three puffs r 4 -> 10 rising 8 u; a ring r 4 -> 16 on the floor | blunt M, 0.6 -> 0 over 0.35 s; the ring blunt C 0.5 -> 0 | from the sweep's end | 12 + 24 |
| Impact | the heavy slash hit | 1.0 | `HIT` | its cut line falling 50 deg to the striker's left | | | 76 |
| The fall | 2.4's fall | | the struck body | | | | 2.4 |

**Sound.** At the wind-up's first tick the heave: `dash` at 0.62 (a swelling rush, 300 to 1,500 Hz
over 0.40 s), quiet (0.25): a heavy blow is heard coming, a quick one is not (2.1). At the strike
the whoosh an octave and a half lower than the Sword's and longer (`slash_swing` 0.70: 186 ms, 490
to 2,800 Hz) with her stick's swish under it (`blunt_swing` 0.80, 0.45) as the weight. The hit:
the bite pitched down (`slash_hit` 0.62: 200 ms, the steel partials at 1.4 and 2.1 kHz) over a
blunt thump (`blunt_hit` 0.70, 0.70): IDENTITY's "the same an octave down, with gravel", made of
the two families.

**Struck.** Lit, its number, the heavy cut line falling across it, the dome and the ring on the
floor, held 4 ticks with him (proposed: 2.3), then Knocked Down: it falls (2.4). **Blocked**: the
guard takes 80 % and its plain 1 stamina (the zone's "heavy", which makes a blocker pay twice, is
the row's `heavy` flag, which no row of his has: the weight of 0.5 is the picture's alone), and
**the knockdown lands through the block**: a blocked blow is a landed hit, and its statuses follow
it (`zone.rs` `resolve_swings`, `apply_damage`). So the guard's flash and the shield's sounds, then
the fall (2.6). **Parried**: 2.6.

**Mark.** Knocked Down: 1.15 and 2.4.

**A miss.** The crescent comes down in empty air and bites the floor at its far left corner (the
dust and the ring still drawn: the blow met the ground), the heave and the whoosh without the bite;
the whole recovery is played, the blade lifted out of the floor.

**Onlookers.** The heavy rim 26 px tall at 10 m, 9 px at 30 m, 4 px at 60 m; the crescent 26, 9, 4
px tall coming down 176, 59, 29 px of arc; the dust ring r 35, 12, 6 px. Heard: the heave 0.11,
0.05, 0.03; the whoosh 0.35, 0.17, 0.09; the bite 0.40, 0.19, 0.11.

### 1.4 Thrust (`thrust`)

**The row.** 84 u x 30 deg, half height 40; wind-up 200 ms, active 60, recovery 350; 7 pierce,
knockback 100, stagger 20; one body; parryable; hit-stop 30 ms; no magnet. Cooldown 700 ms; 0.6x.
A technique of the sword: on his bar only where techniques can be reached (KITS.md 1 leaves that
open). Medium.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | S to S+12 (13 ticks, 203.1 ms) | S to S+3 (4 ticks, 200 ms) | `lunge` [0, 0.20) at 0.98x (1.00x): the draw-back | the narrow wedge, filling | none |
| Strike | S+13 to S+16 (4 ticks, 62.5 ms) | S+4, S+5 (100 ms) | [0.20, 0.30) at 1.60x (1.00x): the lunge | the floor lit; the thrust line out to the reach; the ribbon | `slash_swing` 1.55, 0.55 + `blunt_swing` 1.70, 0.20 |
| Impact | | | held 2 ticks / 1 tick; the struck body shudders | the pierce hit | `pierce_hit` 1.00, 0.90 |
| Recovery | S+17 to S+39 (23 ticks, 359.4 ms) | S+6 to S+12 (350 ms) | stab's own, at 2x | | |

**Body.** `lunge` (new keyed row, `clips.toml`): from the ready the fist is drawn back to beside his
right ribs by the clip's 0.12 s, the elbow back, the blade levelled along his facing (its tip at
about (19, -10, 38)), his chest turned 18 deg to his right so that his shield shoulder leads, his
hips 3 u down; held to the strike mark 0.20; then driven straight out with a step (the offset 6 u
forward), the tip from (36, -6, 43) at the strike to (52, -6, 43) at 0.27, held level to the rest.
Today's `stab` lets the blade drift 3 u through these 200 ms (0.7).

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | the wedge | 2.1 | `FEET` | 84 x 30 deg | pierce | fills with the wind-up | 36 (foe 48, ally 18) |
| Strike (0.30 s) | the floor lit | sector | | the wedge | pierce C, 0.45 -> 0 `out` 0.20 s | | 8 |
| | the thrust line | streak with a dark copy | from `TIP` at the strike along his facing, at the tip's height (43) | out to the reach (84 u from his eye) over 0.08 s; half-width 2.5 (copy 4) | its head pierce C 1.0, its body pierce M 0.85 -> 0 at the tail; copy pierce E 0.45 | gone 0.15 s after | 4 |
| | the point | glint | the line's head | r 4 | pierce C, 1.0 | rides the head; at the reach it fades in 0.06 s | 4 |
| | the ribbon | 2.2 | the blade | over the last 0.06 s of its clip | pierce C at the tip -> M; copy pierce E 0.45 | while the clip is in [0.18, 0.30] | 12 |
| Impact | the pierce hit | 1.0 | `HIT` | its "through" streak along his facing | | | 14 |

**Sound.** The point through the air: the blade's whoosh pitched up to a thin rush (`slash_swing`
1.55: 84 ms, its band near the top of the range) with the lunge's push under it (`blunt_swing` 1.70,
0.20); the puncture at the hit (`pierce_hit` 1.00, 0.90: a click and a short falling tone, part 3).

**Struck.** Lit, its number, the four-ray star with the point through it, the light flinch (`hit`),
held 2 ticks / 1 tick. **Blocked**, **parried**: 2.6. **A miss**: the line runs out to the reach and
fades, the rush alone.

**Onlookers.** The wedge 185 px long at 10 m but narrow (its far edge 97 px across; 32 at 30 m, 16 at
60 m); the thrust line 106, 35, 18 px; heard: 0.24, 0.12, 0.06 (rush), 0.40, 0.19, 0.11 (puncture).

### 1.5 Shield Bash (`shield_bash`)

**The row.** 60 u x 60 deg, half height 40; wind-up 150 ms, active 50, recovery 300; 4 blunt,
knockback 200, stagger 70; one body; **cannot be parried**; hit-stop 30 ms. Cooldown 4,000 ms; 2
stamina; 0.5x. His second move (the shield names one): the right button in Action, key 2 in
Classic; not in First Person (it does not shoot). Medium; a shove.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | S to S+9 (10 ticks, 156.2 ms) | S to S+2 (3 ticks, 150 ms) | `bash_drawn` [0, 0.13) at 0.83x (0.87x): the shield cocked | the wedge, filling, **its front standing** (2.6) | none |
| Strike | S+10 to S+13 (4 ticks, 62.5 ms) | S+3 (1 tick, 50 ms) | [0.13, 0.27) at 2.24x (2.80x): the drive | the floor lit; the wave out to the reach; the boss's flash | `blunt_swing` 0.85, 0.65 |
| Impact | | | held 2 ticks / 1 tick; the heavy flinch (a shove) | the blunt hit | `blunt_hit` 0.85, 0.90 + `shield_wood` 1.00, 0.70 |
| Recovery | S+14 to S+33 (20 ticks, 312.5 ms) | S+4 to S+9 (300 ms) | bash's own, at 1.8x | | |

**Body.** `bash_drawn` (new keyed row): in the wind-up the shield is drawn back and up beside his
left shoulder, its face turned forward, his chest turned 25 deg to his left so that the left
shoulder is back, his hips 3 u down; at the strike it is driven forward with a step (the offset 6 u
forward) to (16, -2, 40), its face straight ahead, by the clip's 0.20; held there to the rest
(bash's own place, (13, -8, 40)); then bash's own return to his hip. The sword stays up at his
right throughout. Today's `bash` brings the shield across during the wind-up and holds it still
from the strike on (0.7).

**World.** Blunt's inks.

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | the wedge, its front standing | 2.1, 2.6 | `FEET` | 60 x 60 deg | blunt | fills with the wind-up | 68 (foe 77, ally 31) |
| Strike (0.40 s) | the floor lit | sector | | the wedge | blunt C, 0.45 -> 0 `out` 0.20 s | | 16 |
| | the wave | band | the eye's place | an arc standing at r 18 -> 60 `out` over 0.08 s, +-30 deg, its centre 40 u high (the shield's), 20 tall | its front edge blunt C 0.9, behind it blunt M 0.6; all x (1 - r/60) as it goes | | 16 |
| | its dust | streak x6 | the wave's foot | flung forward from it at 160 u/s, length 6 | blunt M, 0.5 -> 0 over 0.30 s | | 12 |
| | the boss's flash | glint | `BOSS` | r 8 | blunt C, 0.8 -> 0 over 0.06 s | | 4 |
| Impact | the blunt hit | 1.0 | `HIT` | | | | 40 |

There is no ribbon (no blade): the wave from the shield's face to the reach is the blow's way, so
that the 60 u it reaches past the shield (whose face is 17 u out) is seen.

**Sound.** The shield's push of air at the strike (`blunt_swing` 0.85, 0.65: 159 ms, lower and
fuller than a stick's); the hit is the blunt thump with the shield's planks on the body over it
(`blunt_hit` 0.85, 0.90 + `shield_wood` 1.00, 0.70).

**Struck.** Lit, its number, the blunt ring, the heavy flinch (2.4: a shove of 200), held 2 ticks /
1 tick. Its stagger builds by 70: one bash staggers any body whose threshold (40 + 3 x its
constitution, `matrix.rs`) is 70 or less (a constitution of 10 or less), 400 ms of STAGGER and a
second of immunity after. **A parry does not meet it**: a parry window open in front of it is passed
through and the bash lands in full (`zone.rs`: the parry needs `parryable`); the parrier's band and
whiff are drawn as always (her kit 1.3), and then the hit. **Blocked**: shield on shield (2.6).

**A miss.** The wave runs out to the reach and dies, the push alone.

**Onlookers.** The wedge 132, 44, 22 px; its standing front 22, 7, 4 px tall running out to it; the
wave 44, 15, 7 px tall. Heard: the push 0.29, 0.14, 0.08; the thump 0.40, 0.19, 0.11.

### 1.6 Shield Wall (`shield_wall`)

**The row.** A guard: a block of 150 deg before him; 80 % of a blow's damage taken by it; a blow
blocked costs 1 stamina (times the guard pieces' price, twice for a heavy blow); it stops bolts;
he moves at 0.5x. Held while the guard key is down (X in Action, Shift in Classic), while he is not
staggered, runs no script and has stamina. Not in First Person (no guard there).

| Beat | When | Body | World | Sound |
|---|---|---|---|---|
| Raised | the GUARD stance's first tick (own: the predicted guard; another's: its GUARD sample) | `shield_up` (exists): the shield before his chest, its face straight ahead, the sword up behind it | **the guard band** (2.6) rises in 0.06 s | `blunt_swing` 0.70, 0.25: the shield brought up |
| Held | while GUARD | the clip's held part | the band | none |
| A blow blocked | the word of a hit with `absorbed` (2.6) | `shield_jolt` laid over | the guard's flash, the sparks | the shield's wood and iron by the blow's kind (2.6) |
| Broken | the guard dropped by a blow that cost more stamina than he had, or by a stagger | `guard_broken` (the library's own): the shield thrown out to his left, a step back | the band shatters (2.6) | `shield_iron` 0.70, 1.00 + `blunt_hit` 0.60, 0.90; the zone's `stagger` |
| Lowered | the key let go | back to the idle (fade 0.12 s) | the band sinks in 0.10 s | none |

The guard band, the block's look on both bodies, the parried and the hit beside it, and the
Shield Bash's front are part 2.6.

### 1.7 Mighty Strike (`overhead`)

**The row.** 80 u x 60 deg, half height 40; wind-up 350 ms, active 60, recovery 500; 8 slash,
knockback 200, stagger 60; up to 3 (0.7); parryable; hit-stop 30 ms (proposed 60: 2.3); no magnet.
Cooldown 6,000 ms; 2 stamina; 0.4x. His body skill, in every style: key 1 (or Shift) in Action, 3 in
Classic, 4 in First Person (4.1). Heavy; a shove.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | S to S+22 (23 ticks, 359.4 ms) | S to S+6 (7 ticks, 350 ms) | `smash` [0, 0.47) at 1.31x (1.34x): the blade up behind his head | the heavy wedge, filling | the heave: `dash` 0.55, 0.30 |
| Strike | S+23 to S+26 (4 ticks, 62.5 ms) | S+7, S+8 (100 ms) | [0.47, 0.57) at 1.60x (1.00x): straight down | the floor lit; **the falling front**; the ribbon; the front lands: dust along the far edge | `slash_swing` 0.62, 0.80 + `blunt_swing` 0.70, 0.55; at the front's landing `land` 0.75, 0.50 |
| Impact | | | held 4 ticks (62.5 ms) / 2 ticks (100 ms), proposed; the heavy flinch; the impulse | the heavy slash hit | `slash_hit` 0.55, 0.90 + `blunt_hit` 0.60, 0.85 |
| Recovery | S+27 to S+58 (32 ticks, 500 ms) | S+9 to S+18 (500 ms) | [0.57, 1.57] at 2x: the whole of it | | |

**Body.** `smash` (exists, its own row; no longer the Downcut's). Blended in from the ready in 70 ms
it dips (the clip begins low, his head at 32 u) and rises as the blade goes up behind his head (the
grip 59 to 62 u high, his head 46 u, at the clip's 0.37 to 0.43), the blade lying back over his
head; at the strike mark 0.47 it comes over the top, and in the active ticks straight down his
middle (the tip 55 u high at 0.507, 15 u at 0.540, 50 u out) to rest 11 u over the floor, his body
crouched under it (his head 29 u); the recovery lifts it back to the ready, all of it seen.
Told from the Downcut by its path (straight down his middle where the Downcut falls across him from
his right) and its time (350 ms against 260); from the Drill (the same clip, the sparring master's)
by who swings it.

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | the wedge, heavy | 2.1 | `FEET` | 80 x 60 deg | slash | fills with the wind-up | 68 (foe 83, ally 31) |
| Strike (0.55 s) | the floor lit | sector | | the wedge | slash C, 0.55 -> 0 `out` 0.30 s | | 16 |
| | the falling front | 2.2 (a band over the whole arc) | at the reach | r 80, +-30 deg at once; its centre 72 -> 4 u `in` over 0.10 s; 12 tall | its lower edge slash C 0.95, the band slash M 0.85; its dark foot slash E 0.5 | gone 0.20 s after it lands | 32 |
| | the ribbon, heavy | 2.2 | the blade | the last 0.125 s of its clip (five earlier samples) | slash | while the clip is in [0.45, 0.60] | 20 |
| | the front lands | sector, and glint x6 | `FLOOR@` along the far edge | a strip r 74 to 86 over +-30 deg; six puffs r 6 -> 14 rising 10 u | blunt M, 0.6 -> 0 `out` over 0.35 s; the puffs 0.5 -> 0 over 0.40 s | from the front's landing (0.10 s after the strike) | 16 + 24 |
| Impact | the heavy slash hit | 1.0 | `HIT` | its cut line upright (falling 80 deg) | | | 76 |

**Sound.** The heave from the wind-up's first tick, deeper and longer than the Downcut's (`dash`
0.55: 455 ms, 0.30); the strike's whoosh lowest of the kit (`slash_swing` 0.62: 210 ms) with the
stick's swish under it (`blunt_swing` 0.70, 0.55); 0.10 s later, where the falling front meets the
floor at the far edge, the ground struck (`land` 0.75, 0.50: 160 ms); the hit the bite at 0.55 over
the blunt thump at 0.60 (0.85). The landing is heard whether or not it hit anybody: the blow met
the ground.

**Struck.** Lit, its number, the upright heavy cut line, the dome and the floor ring, held 4 ticks
with him (proposed), the heavy flinch, the impulse taken if it is the own body (2.5); its stagger
builds by 60 (one blow staggers a body of threshold 60 or less, a constitution of 6 or less).
**Blocked**: 2.6 (the blocker pays its plain 1 stamina: the row is not `heavy` for the zone).
**Parried**: 2.6.

**A miss.** The front falls on empty ground, the dust and the landing are seen and heard, no bite;
the whole recovery is played, the blade lifted from the floor.

**Onlookers.** The heavy rim 26, 9, 4 px; the falling front a band 26, 9, 4 px tall across 176,
59, 29 px of arc coming down 158, 53, 26 px (its 72 u fall); the dust line 26, 9, 4 px deep. Heard:
the heave 0.13, 0.06, 0.04; the whoosh 0.35, 0.17, 0.09; the landing 0.22, 0.11, 0.06; the bite
0.40, 0.19, 0.11.

### 1.8 Illusion Slash (`illusion_slash`)

**The row.** A bolt at 150 ms from `SPAWN` (16, -4, 44): 1,200 u/s, radius 12, no gravity, 375 ms of
life (450 u); it passes through two bodies (hits up to three); 6 slash, knockback 60, stagger 15.
Cooldown 6,000 ms; 2 stamina; 0.6x; cut by a stagger. His Weapon skill (the sword's spell): key 2
in Action, 4 in Classic; not in First Person (his sword is not held there).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Cast | S to S+9 (10 ticks, 156.2 ms) | S to S+2 (3 ticks, 150 ms) | `wave_cut` [0, 0.25) at 1.60x (1.67x) | the blade's glow; **the lane** on the floor (2.1), filling | `launch` 0.80, 0.35 from the first tick |
| Release | S+10 | S+3 | the strike: the blade across his front; with `after` the cut's second half and the recovery | the flash at `SPAWN`; the wave born | `slash_swing` 0.95, 0.80 + `launch` 1.20, 0.35 |
| Flight | 208 u in 173 ms (11.1 ticks); its end at 450 u, 375 ms (24 ticks) | (3.5 and 7.5 ticks) | | the wave and its ghosts, along the lane | none |
| Through a body | on each body's word | | lit, its number | the slash hit; the wave flashes | `slash_hit` 1.15, 0.80 |
| End | its 450 u, or the world | | | the wave frays; on the world a cut mark | on the world `slash_hit` 1.60, 0.40 |

**Body.** `wave_cut` (new row: the Sword's clip, its strike mark at 0.25, where the blade crosses his
front at chest height, 43 u out: `sweep_check.txt`): the coil and the cut's first half over the
cast, so that the wave leaves as the blade passes the place it leaves from. A cast's script ends at
its release, so the cut's second half is seen once a clip can play on past its stance (`after`,
accepted with her kit); until then the 0.12 s fade from the release.

**World.** Slash's inks.

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Cast | the blade's glow | glint x2, and a streak along the blade | `MID`, `TIP`; `BASE` to `TIP` | r 3 -> 7 and 2 -> 5 `in`; the streak half-width 1.2 | slash C, 0.6 -> 0.9 with u; the streak slash C 0.3 -> 0.7 | grows with the cast; gone at the release | 10 |
| | **the lane** | 2.1's lane | under `SPAWN`, along his facing | 450 long, 24 wide (the wave's diameter) | 2.1 | fills out to 450 u with the cast; held through the flight | 18 (foe 20, ally 10) |
| Release (0.10 s) | flash | glint | `SPAWN` | r 14 | slash C, 0.9 -> 0 `out` 0.08 s | | 4 |
| Flight | the wave | a crescent band of 6 segments, standing, facing along its flight | the bolt | its chord 26 (the bolt's 24 and 2), tilted 30 deg from upright, rising to his left as the blade rose; bowed 8 forward; 5 thick at its middle, pointed at its ends | its convex front slash C 0.95, its body slash M 0.85, its trailing edge slash E 0.6 | | 24 |
| | ghosts x4 | the same band, no edges | 20, 40, 60, 80 u behind it along its way (no further back than it has flown) | the same | slash M, 0.50, 0.35, 0.20, 0.10 | the "illusion": copies of itself fading behind it | 48 |
| | its light on the lane | sector strip | the lane under it | 24 wide, 30 long | slash C, 0.30 | moves with it | 2 |
| Through a body | the slash hit | 1.0 | `HIT` | its cut line at the wave's tilt | | | 18 |
| | the wave flashes | | the wave | | x 1.3 for 0.05 s | | 0 |
| End (0.12 s) | frays | streak x5 | where it ended | the crescent breaks into five sparks flung on along its way at 400 u/s | slash C, 1 -> 0 | | 10 |
| | a cut mark (the world) | disc, flattened | `IMPACT` on the surface | 20 by 4 u, at the wave's tilt | slash E, 0.45, 2 s, fading over its last 1 s | | 20 |

**Sound.** From the cast's first tick a thin rising whistle, the blade drawn (`launch` 0.80: 125 ms,
480 to 1,920 Hz, quiet): the own body hears it at the press (the own cast's cue, accepted with her
kit), another's at its first CAST sample. At the release the cut's whoosh (`slash_swing` 0.95,
0.80) with the whistle leaving higher (`launch` 1.20, 0.35). In flight nothing (a voice cannot
follow its source). Each body it passes through is bitten from its word (`slash_hit` 1.15, 0.80);
on the world a high bite into stone (`slash_hit` 1.60, 0.40). AUDIT.md proposed an air patch for
the whistle: none exists, and `launch` is today's rising whistle at no cost.

**Struck.** Lit, its number, the cut line at the wave's tilt, the light flinch; **no hold** (the
hit-stop belongs to melee arcs: it is a bolt). It flies on through.

**A miss.** The wave runs the lane to its end and frays in the air; nothing is heard of it there.

**Onlookers.** The lane, seen across its length at 10 m, 990 px long and 53 px wide (its rims 13
px), 330 and 18 at 30 m; the wave's chord 57, 19, 10 px, its ghosts 176, 59, 29 px behind it.
Heard: the release 0.35, 0.17, 0.09; a body bitten 0.35, 0.17, 0.09 where it is.

### 1.9 Break Armor (`break_armor`)

**The row.** 80 u x 60 deg, half height 40; wind-up 200 ms, active 60, recovery 400; 8 slash,
knockback 150, stagger 30; one body; parryable; hit-stop 40 ms; on a hit, Exposed for 12 s ("your
armour counts for nothing") and Weakened for 12 s (20 % less dealt). Cooldown 30 s; 60 % of his
stamina; 0.5x. His Signature (the Essence in the sword): key 3 in Action, 5 in Classic; not in
First Person. Medium.

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | S to S+12 (13 ticks, 203.1 ms) | S to S+3 (4 ticks, 200 ms) | `round_cut` [0, 0.37) at 1.82x (1.85x): the blade circled up | the wedge, filling | none |
| Strike | S+13 to S+16 (4 ticks, 62.5 ms) | S+4, S+5 (100 ms) | [0.37, 0.47) at 1.60x (1.00x): down from his high right | the floor lit; the crescent falling, its crack; the ribbon | `slash_swing` 0.85, 0.80 + `blunt_swing` 0.90, 0.35 |
| Impact | | | held 3 ticks (46.9 ms) / 1 tick (50 ms) | the slash hit; the armour breaks (1.15) | `slash_hit` 0.80, 0.90 + `crack` 1.00, 0.75; Weakened: `boon_end` 0.62, 0.45 |
| Recovery | S+17 to S+42 (26 ticks, 406.2 ms) | S+6 to S+13 (400 ms) | [0.47, 1.77] at 2x: 0.81 s of it | | |
| Marks | Exposed and Weakened 768 ticks (12 s) | 240 ticks | | 1.15 | their ends: 1.15 |

**Body.** `round_cut` (new row: the library's Sword_Regular_C without its first 0.23 s): the blade
presented forward, then circled up over his left side and over his head (his hand behind his head at
the strike mark), brought down from high behind his right shoulder through his front right (31 u
high), his front (22 u), to his front left low (14 u), his body crouched under it (his head 31 u),
rising in the recovery. Told from the Downcut, which also falls across him from his right, by its
wind-up: a circle over his head, where the Downcut lifts the blade straight up his right side.

**World.** As a medium slash (the Sword's layers) but for its crescent and its marks:

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| Wind-up | the wedge | 2.1 | `FEET` | 80 x 60 deg | slash | fills | 68 (foe 83, ally 31) |
| Strike (0.36 s) | the floor lit | sector | | | slash C, 0.45 -> 0 `out` 0.20 s | | 16 |
| | the crescent | 2.2 | at the reach | r 80; swept -30 -> +30 (right to left) over 0.10 s; its centre 46 -> 12 u; 10 tall | as the Sword's | gone 0.16 s after | 32 |
| | **its crack** | streak x4 | along the crescent's middle, behind its leading edge | four dashes, each 12 u of crescent with 4 u gaps, half-width 1.0 | air E, 0.75 -> 0 with the crescent | the armour's outline broken: Exposed's ink on the blow that gives it | 8 |
| | the ribbon | 2.2 | the blade | the last 0.06 s of its clip | slash | while the clip is in [0.35, 0.50] | 12 |
| Impact | the slash hit | 1.0 | `HIT` | | | | 18 |
| | the armour breaks | 1.15's Exposed, its birth | `CHEST` of the struck body | | | | 1.15 |

**Why it is not drawn in a status's ink** (the architect's third answer): its damage is real (8
slash, the most of any medium blow of his), so it is a blow with two marks, not a token blow for a
status as the Seal of Silence is; its crescent is slash's, and the dark crack along it is the one
sign of Exposed on the blow itself, so that a watcher tells his Signature from his plain cuts.

**Sound.** The strike: the whoosh at 0.85 with a little weight under it (`blunt_swing` 0.90, 0.35);
the hit: the bite at 0.80 and the armour cracking (`crack` 1.00, 0.75: a glassy fracture, part 3);
Weakened landing as a sinking tone (`boon_end` 0.62, 0.45: her boon's end pitched down). Three
voices on one frame (7.3).

**Struck, marked.** Lit, its number, the cut line, the light flinch, held 3 ticks / 1 tick; Exposed
and Weakened for 12 s (1.15). **Blocked**: the blow lands (80 % of it taken by the guard) and its
statuses land with it (`zone.rs`: the statuses follow a landed hit; a block is a landed hit). A
**parried** Break Armor lands nothing and its 30 s cooldown is spent: 2.6.

**A miss.** The cracked crescent sweeps empty air; the whoosh alone; no marks.

**Onlookers.** The crescent and its crack 22, 7, 4 px tall; the crack's dashes 26 px long at 10 m
and 9 at 30 m (beyond 1,200 u the crack is not drawn); Exposed's ring at the struck chest 1.15.
Heard: the strike 0.35, 0.17, 0.09; the bite and the crack 0.40 and 0.33 at 10 m.

### 1.10 Fists and Hook (`fists`, `fists_2`)

**The rows.** Fists: 48 u x 60 deg; wind-up 90 ms, active 40, recovery 220; 2 blunt, knockback 80,
stagger 8; parryable; hit-stop 30 ms; cooldown 450 ms; 0.9x; pressed again in the recovery or
within 300 ms, the Hook. Hook: the same arc; 80 / 40 / 260 ms; 2 blunt, knockback 120, stagger 12.
His empty hands in Action and Classic (no weapon worn). Light.

| Beat | 64 Hz (Fists; Hook) | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | 6 ticks (93.8 ms); 6 | 2 ticks (100 ms); 2 | `punch_drawn` [0, 0.20) at 2.13x; `hook` [0, 0.23) at 2.45x (2.3x) | the wedge | none |
| Strike | 3 ticks (46.9 ms); 3 | 1 tick (50 ms); 1 | the cross; the hook in with a lunge | the floor lit; the blunt front; the fist's streak | `blunt_swing` 1.30, 0.45; Hook 1.15, 0.50 |
| Impact | | | held 2 ticks / 1 tick | the blunt hit, small | `blunt_hit` 1.30, 0.75; Hook 1.15, 0.80 |
| Recovery | 15 ticks (234.4 ms); 17 (265.6 ms) | 5; 6 | at 2x | | |

**Body.** Fists: `punch_drawn` (new keyed row: the library's cross with the fist drawn back to his
chin and the shoulders turned 12 deg in the wind-up; today the fist does not move in it). Hook:
`hook` (new row: the library's unused `Melee_Hook` and `Melee_Hook_Rec`, CLIP-GAPS 14): the fist
cocked back to his right, swung wide and in to his middle at belly height with a deep lunge (his
head 44 to 24 u), and back. The two are told apart by the line of the fist: straight out at his chin's
height against round from his right and low.

**World.** Blunt's inks. The wedge 48 x 60 (68; foe 77; ally 31). At the strike: the floor lit
(16); the front: Fists, a small wave band r 16 -> 48 `out` over 0.08 s, +-20 deg, its centre 44 u high
(the fist's), 8 tall, blunt C at its front 0.9, blunt M behind (12); Hook, a blunt crescent at r 48
swept -30 -> +30 deg (from his right) over 0.08 s, its centre 30 u high (the body), 8 tall (16);
the fist's streak, `FIST_R` now and 0.02, 0.04 s of clip before, half-width 2, blunt C 0.7 -> 0 (4).
Impact: the blunt hit at two thirds its size (its ring r 3 -> 12; 40).

**Struck.** Lit, its number, the small blunt ring, the light flinch, held 2 ticks / 1 tick.

**Onlookers.** The wedge 106, 35, 18 px; the front 18, 6, 3 px tall. Heard: 0.20, 0.09, 0.05 (swing);
0.33, 0.16, 0.09 (hit).

### 1.11 Kick (`kick`)

**The row.** 64 u x 60 deg; wind-up 120 ms, active 50, recovery 250; 2 blunt, knockback 320,
stagger 40; parryable; hit-stop 30 ms. Cooldown 1,500 ms; 1 stamina; 0.6x. His second move in First
Person (key 2: the shield's bash does not shoot); in Action and Classic only without the shield.
Light; a shove (the kit's strongest, 320).

| Beat | 64 Hz | 20 Hz | Body | World | Sound |
|---|---|---|---|---|---|
| Wind-up | S to S+7 (8 ticks, 125 ms) | S to S+2 (3 ticks, 150 ms) | `kick` (exists) [0, 0.20) at 1.60x (1.33x): the knee up | the wedge | none |
| Strike | S+8 to S+11 (4 ticks, 62.5 ms) | S+3 (1 tick, 50 ms) | [0.20, 0.27): the leg out level (`TOE_R` (26, -10, 25)) | the floor lit; the front at the foot's height | `blunt_swing` 0.95, 0.60 |
| Impact | | | held 2 ticks / 1 tick; the heavy flinch (a shove), the body driven back | the blunt hit; dust under its feet as it slides | `blunt_hit` 0.95, 0.85 |
| Recovery | S+12 to S+27 (16 ticks, 250 ms) | S+4 to S+8 (250 ms) | the leg back | | |

**World.** The wedge 64 x 60 (68; foe 80; ally 31); the strike's front a wave band r 20 -> 64 `out`
over 0.08 s, +-25 deg, its centre 22 u high, 10 tall (16); impact: the blunt hit (40) and, while the
struck body slides from the shove (the zone's 320 u/s, slowed by its friction), two streaks on the
floor behind its feet, blunt M 0.4 -> 0 over 0.30 s (4). Her kit's Kick in First Person (its 4.1:
the view model dipping, the 1.5 deg nod) is his too (4.1 here).

**Sound.** Her kit's: `blunt_swing` 0.95, 0.60 and `blunt_hit` 0.95, 0.85 (no new bytes).

### 1.12 The knife (`knife`)

**The row.** 56 u x 70 deg; wind-up 100 ms, active 40, recovery 200; 4 slash, knockback 60,
stagger 10; parryable; hit-stop 30 ms; cooldown 400 ms; 1.0x. First Person's key 3 for everybody
("a dagger as every body has a fist: at full speed, silent", MODES.md 3.7). Light.

| Beat | 64 Hz | 20 Hz | Body (others see) | World | Sound |
|---|---|---|---|---|---|
| Wind-up | 7 ticks (109.4 ms) | 2 ticks (100 ms) | `jab` (exists: the dagger's) | the wedge | none |
| Strike | 3 ticks (46.9 ms) | 1 tick (50 ms) | the stab | the floor lit; a small crescent; the dagger's ribbon | `slash_swing` 1.40, 0.40 |
| Impact | | | held 2 ticks / 1 tick | the slash hit at two thirds | `slash_hit` 1.30, 0.70 |
| Recovery | 13 ticks (203.1 ms) | 4 ticks (200 ms) | | | |

**World.** The wedge 56 x 70 (84; foe 94; ally 37); the crescent r 56, swept -35 -> +35 over 0.10 s,
its centre 40 -> 46 u, 6 tall (40); the ribbon on the dagger's 13 u of blade (its tip at x 17.3 of
the prop) (12); the slash hit with a 20 u cut line (18). What the first-person view shows: 4.1.

**Sound.** Quiet, as the style asks ("silent" in MODES.md 3.7; it plays today's `swing`, BEFORE.md
7.10): a short high whisk (`slash_swing` 1.40, 0.40: 93 ms) and a light bite (`slash_hit` 1.30, 0.70).

### 1.13 The musket (`musket`): the shot and the reload

**The row.** A bolt at 0 ms from `SPAWN` (20, -4, 44): 20,000 u/s, radius 2, gravity 0.02, 400 ms of
life (8,000 u; its range 1,500); 11 pierce, knockback 160, stagger 15; on a hit Slowed 1.5 s (half
speed). The firearm: a magazine of 1 (a ball), the reload 2,800 ms, the cycle 1,200 ms, a bolt-action
(no shot while moving faster than a walk); a headshot x4; a scope of 2; the recoil 2.4 deg up; the
cone 6 deg standing, 5 crouched, 0.05 scoped, 4 moving, 10 in the air, +1.2 a shot, recovering in
400 ms. His First Person primary (the left button). Its script is one tick.

| Beat | 64 Hz | 20 Hz | Body (others see) | World | Sound |
|---|---|---|---|---|---|
| The shot | S (one tick: CAST for S only) | S | `shot_kick` after the tick (new keyed row, with `after`): the arms jolted 3 u back, the muzzle up 8 deg, back in 0.25 s | the muzzle's flash (0.05 s); the smoke; the tracer | `gunshot` 1.00, 1.00, heard far |
| Flight | 208 u in 10.4 ms (0.67 tick); 1,000 u in 50 ms | (0.21 and 1.0 tick) | | the tracer (exists) | |
| Hit | the zone's word | | lit, its number | the pierce hit; Slowed's mark (1.15) | `pierce_hit` 0.85, 0.90 |
| On the world | | | | the bullet's mark (exists) and grit | `pierce_hit` 1.40, 0.35: a ricochet's tock |
| The reload | S+1 to S+180 (180 ticks, 2,812.5 ms); the next shot S+181 | S+1 to S+56 (2,800 ms); S+57 | `reload_musket` (new keyed row) over the RELOAD stance: the musket dipped, a cartridge from the belt, three strokes of the ramrod, levelled | none | the reload's five sounds (below), heard to 400 u |

An empty magazine reloads by itself from the tick after the shot (`mover.rs` `reload_step`), so his
musket fires once every 2.83 s (64 Hz) or 2.85 s (20 Hz): its cycle (77 and 24 ticks) runs inside
the reload.

**World.**

| Beat | Layer | Primitive | Anchor | Size (u) | Ink, alpha | Over the beat | Tris |
|---|---|---|---|---|---|---|---|
| The shot (0.05 s) | flash | glint | `MUZZLE` | r 10 | powder C, 1.0 -> 0 `out` | | 4 |
| | rays x6 | streak | from `MUZZLE`, forward and out at 25 deg off the shot's line, every 60 deg about it | 6 -> 14 long `out`, half-width 1.2 | powder C -> powder M, 1 -> 0 | | 12 |
| | the flame | streak | along the shot's line from `MUZZLE` | 18 long, half-width 3 | powder M at 0.9 -> powder E at 0 at its tip | | 2 |
| The smoke (0.8 s) | puffs x3 | glint | from `MUZZLE`, drifting 10 u along the shot and 20 u up | r 4 -> 12 `out` | smoke C, 0.45 -> 0 | started 0.03 s apart | 12 |
| Flight | the tracer | today's (exists) | from the muzzle (own), the zone's bolt (others) | | the own's ink pierce (it was steel); others' by their owner's acted ability (her kit's line 10) | | 10 |
| Hit | the pierce hit | 1.0 | `HIT` | | | | 14 |
| On the world | grit x3 | streak | from the mark along the surface's normal and out | length 3, flung 120 u/s, falling | blunt M, 0.6 -> 0 over 0.20 s | beside today's mark | 6 |

**Sound.** The shot: `gunshot` 1.00, 1.00 (400 ms: a crack, a falling boom, the powder's roar, part
3), the loudest sound of the kit; MODES.md 3.8 asks for "the reach of the thunderclap": proposed a
reach of its own, its gain 1/(1 + d/768) and heard to 4,096 u (0.71 at 10 m, 0.44 at 30 m, 0.29 at
60 m); without it (part 6, #17) it falls off as every cue does. The reload, timed from the RELOAD stance's
first tick (the own body: its predicted reload; others: the RELOAD sample's tick), each heard to
400 u (gain 1/(1 + d/128)): at 0.05 s `click` 0.80, 0.40 (the pan opened); at 0.45 s `dash` 2.20,
0.15 (a cartridge torn: 114 ms of torn noise); at 0.95, 1.35 and 1.75 s `ram` 1.00, 0.45 (a stroke
of the ramrod: a scrape and a tap); at 2.50 s `click` 0.60, 0.50 and at 2.58 s `click` 0.90, 0.50
(the lock cocked: click-clack). A press on an empty magazine with nothing carried: `click` 0.70,
0.40.

**Struck.** Lit, its number, the pierce star with the ball through it, the light flinch; Slowed for
1.5 s (1.15). A headshot is told by its number (x4). No hold (a bolt). A Shield Wall stops it (its
guard `stops_projectiles`): the shield's flash and its sounds for a bolt (2.6).

**Onlookers.** The flash r 22, 7, 4 px; the smoke r 26, 9, 4 px rising; the tracer as today. Heard:
the shot 0.71, 0.44, 0.29 with its own reach (0.44, 0.21, 0.12 without); the reload at 10 m 0.11 of
its gain, nothing from 30 m (its 400 u reach).

### 1.14 The Carbine (`carbine`)

**The row.** The musket's technique (KITS.md 1: reachable or not, open): a magazine of 25, the cycle
100 ms held (fire `auto`), the reload 2,400 ms; the recoil a pattern of 25 pairs climbing to 4.5 deg
up and wandering 1.7 deg either way; the cone 0.45 deg standing, +0.35 a shot; 3 pierce, knockback
30, stagger 4; Slowed 1.5 s. 0.7x. Drawn as the musket (it has no model).

| Beat | 64 Hz | 20 Hz | Body (others see) | World | Sound |
|---|---|---|---|---|---|
| Each shot | every 7 ticks (109.4 ms: 9.14 a second) held | every 2 ticks (100 ms: 10 a second) | `shot_kick` at 0.4 of its size (an `after` that a new shot restarts) | a small flash; a wisp; the tracer | `gunshot` 1.60, 0.55, the gun's last shot stopped |
| The magazine out | its 25th shot on S+168 (2,625 ms) | S+48 (2,400 ms) | | | |
| The reload | 154 ticks (2,406 ms) | 48 ticks (2,400 ms) | `reload_musket` stretched to 2.4 s | | three sounds (below) |

**World.** Per shot: the flash glint r 6 and 4 rays 4 -> 9 long (12); one smoke wisp, a glint r 3 ->
7 rising 10 u over 0.40 s, smoke C 0.35 -> 0, at most four drawn for one gun (the oldest gives way)
(4 each); the tracer; the pierce hit at two thirds (14). Its kick in the view: 4.1.

**Sound.** Each shot the gunshot higher and shorter (`gunshot` 1.60: 250 ms, 0.55), and **each shot
stops the gun's previous shot** (the 8 ms fade of the accepted stoppable voice), so a burst holds two
voices at most, not three or four. The reload: at 0.30 s `shield_iron` 2.40, 0.30 (the magazine
out: a small clank), at 1.60 s `shield_iron` 2.00, 0.35 with `click` 1.00, 0.40 (in), at 2.20 s
`click` 0.80, 0.45 and at 2.27 s `click` 1.10, 0.45 (the bolt drawn and let go). Heard to 400 u.

### 1.15 What stays on a body: Exposed, Weakened, Knocked Down, Staggered, Slowed

A mark is drawn for every body whose status mask carries the bit (`EntityState.status`, on every
snapshot; the own body's from its predicted statuses), from the frame the bit appears (its sample's
tick) to the frame it goes, as her kit's 1.9. Beyond 1,200 u a mark becomes one glint at the chest
(8 u, its ink's M): Exposed violet, Weakened green, Slowed umber; Knocked Down and Staggered are
read from the body's pose.

| Status | Seen on the body | When it lands | While it holds | When it ends |
|---|---|---|---|---|
| **Exposed** (expose; air's ink) | a cracked ring at chest height: r 11 facing the eye at `CHEST` + 4 (36 u up), eight arcs of 45 deg with three of them broken off (gaps at 20, 150 and 260 deg), a dark line (air E at 0.90, half-width 1.4) under a light one (air C at 0.85, half-width 0.8); two shards (glints r 1.5, air C 0.8 -> 0) falling 16 u from its gaps on a 0.8 s loop, half a loop apart. 28 triangles | the ring bursts out from r 9 to 11 in 0.15 s with six shards flung from it (air C, 0.3 s); its sound is the blow's `crack` (1.9): nothing more | — | the gaps close in 0.20 s and the ring fades; `boon_land` 1.60, 0.40 (a rising chime: the armour back, IDENTITY 5) |
| **Weakened** (weaken; grass's ink) | at each wrist (`FIST_R`, `FIST_L`) two drooping tendrils (streaks 6 u long, half-width 0.8, grass M at their root to grass C at their tip, at 0.85, swaying at 1 Hz) over a dark copy of each (half-width 1.4, grass E at 0.80), with a thorn on each (a glint r 0.8, grass C). No tint (one tint at a time: stagger, root, taunt and haste have it). 32 triangles | the tendrils grow out of the wrists in 0.20 s (grass's "grows out over 120 to 200 ms"); `boon_end` 0.62, 0.45 (a sinking tone) | — | they wither: shrink to nothing and darken to grass E over 0.30 s; silent (IDENTITY 5) |
| **Knocked Down** (knockdown) | the body lying (`fall`, held at its last frame: 2.4) | the dust ring where it lands: a sector ring on the floor 4 u wide, r 8 -> 26 `out` over 0.30 s, under the hips at the fall's end, blunt M 0.55 -> 0 (48 with the step), and four puffs (glints r 4 -> 10 rising 8 u, blunt M 0.5 -> 0, 0.40 s); the thud: `land` 0.70, 0.60 + `blunt_hit` 0.55, 0.40, when the fall's hips reach the floor (the clip's 0.26 s after the bit) | lying | `get_up` (2.4) from the frame the bit goes; `dash` 1.60, 0.30 (cloth and a breath) |
| **Staggered** (stagger) | today's reel with `hit` laid over and the darkening (exist), and IDENTITY 5's three sparks over the head: glints r 1.6 circling `OVER` + 4 at r 7, a turn every 0.6 s, parry C at 0.9. 12 triangles | today's `stagger` (the zone's), and for a guard broken `guard_broken` (2.6) | — | the sparks go; silent |
| **Slowed** (slow; ground's ink) | three clods at the feet (on the floor at r 12 about the feet, every 120 deg: a dark glint r 3 in ground E at 0.85 under a light one r 1.6 in ground C at 0.90, so that a clod reads on a dark floor and on sand) and, while the body moves faster than 60 u/s, two streaks behind its feet along its travel (length speed x 0.06 s, ground M 0.6 -> 0). 28 triangles | nothing of its own: the hit that brings it is heard (her kit's rule for Burning) | — | the clods go; silent (the stride says it) |

## 2. The blow's own questions

### 2.1 The arc on the floor

**Its true shape.** The zone tests a melee arc from the striker's eye (46 u over his feet, straight
over them) against each body's capsule, on every tick of the active window, at the tick the striker
saw (its lag compensation): a body is caught when its centre is within the reach plus its own
radius horizontally, within half the arc plus the angle its radius makes at that distance
(`asin(r/d)`) of his facing, and within the half height plus its capsule's half extent vertically
(`mover.rs` `melee_hit_point`). On his own floor that is exactly: **a body whose capsule's footprint
touches the wedge drawn at the row's reach and arc is caught**, and at the wedge's two far corners
one whose footprint is up to 4.5 u short of it (a colossus's 6) is too; nothing outside that
(`arc_check.txt`, every blow of his kit, bodies 32 u apart or more). The ring at a body's feet
(16 to 19.6 u across a 14 u capsule) is the footprint a player sees: **a body whose ring touches
the wedge is in it.** Up and down, a striker is caught standing from 50 u below his floor to 86 u
above it (the Downcut's half height 44: 54 below, 90 above): a step, a ledge, a stair are inside.

The wedge is drawn from his drawn feet along his drawn yaw: the own body's from its prediction
(after the magnet's turn, which the mover makes at the press: the wedge points at the turned yaw
from its first frame), another's from its snapshot's yaw (12 bits). A body whose yaw is not locked
(no magnet turn, no target) turns the wedge with the mouse through the wind-up, as the zone tests
the yaw of each active tick.

**What is drawn**, in the order of SORCERESS-KIT.md 2 (the five parts), from the wind-up's first tick
to the strike, in the blow's kind's ink (slash, pierce or blunt):

| Part | Ink, alpha | Size | Over the wind-up | Tris (a 90 deg arc) |
|---|---|---|---|---|
| the faint fill | the kind's C, 0.06 at the apex -> 0.12 at the rim | the whole wedge, 0.7 u over the floor | whole from the first tick | 24 |
| the filled part | the kind's C, 0.12 -> 0.26 | out to u x the reach | u = the wind-up's time so far over its whole | 24 |
| the front | the kind's C, 0.75, 4 u wide (an unparryable blow's stands: 2.6) | a ring at u x the reach | on the rim at the strike | 24 |
| the rim, own | one band on the far edge and both sides, z 0 -> 8 (heavy: 0 -> 12), the kind's E at its foot -> C at its top, 0.85 -> 0.90 | the wedge's outline | whole from the first tick | 28 |
| a foe's rim | the band z 0 -> 4 (heavy 0 -> 6), E -> M; teeth 16 u wide, 8 tall (M -> C) on it every 16 u of the far edge and the sides | | | 28 + the teeth |
| an ally's rim | the own band in dashes, 40 u on, 24 off | | | about 0.6 of 28 |

One band carries the three tones (the Seal's rule): slash's E is a dark blue-grey and its C white,
pierce's a brown and a cream, blunt's a dark brown and a bone; the band reads by its dark foot on
light ground and its light top on dark (7.1). The fills are the kind's light tone, C, as her staff's
wedge is (blunt's M, a mid brown, all but vanishes on the yard's flagstones: 3.7 against C's 14.8,
`colour_check.txt`): the blunt and pierce fills read as a light tint on stone, slash's as a white
haze (7.1 has where each is weak).

**Which wedges are drawn whole.** A fight of sixteen bodies with a blow every half second each is
eight wedges on the floor at once at the busiest (`fx_budget.txt`): eight filled fans over each
other would make the floor one haze and cost fill, which is what the effects' line pays for. So:

| Whose | Drawn |
|---|---|
| the own | always whole: fills, front, rim |
| a foe's, near | whole, with teeth, when the viewer's body is within twice its reach of the striker, or its ring touches the wedge: a blow that can land on the viewer |
| a foe's, not near | the rim with its teeth and the front, no fills: its reach and its time are seen, not its area |
| an ally's | the dashed rim and the front only |
| beyond 1,200 u from the eye | the rim and the front only, no teeth, no dashes (a plain band) |
| more than six foes' wedges near | the six nearest whole, the rest as "not near" |

The front stays on every wedge drawn: it is the time, and the time is what a defender reacts to.

**A quick blow and a heavy one, told apart by a watcher.**

| | Quick (90 to 150 ms) | Heavy (260 to 350 ms) |
|---|---|---|
| the front's speed across the wedge (reach / wind-up) | 461 u/s (Sword), 608 (Backcut), 512 (Fists): at 10 m 1,000 to 1,340 px a second, gone in 6 to 10 frames at 60 | 301 (Downcut), 223 (Mighty Strike): at 10 m 490 to 660 px a second, 16 to 22 frames |
| the rim | 8 u tall (18 px at 10 m) | 12 u tall (26 px), its foot stripe 6 u where a foe's teeth stand |
| the sound | nothing until the strike | the heave from the first tick (`dash` 0.55 to 0.62, quiet): it is heard coming |
| the body | a short draw: the blade low behind his hip (Sword), across his belly (Backcut), the fist to the chin | the blade lifted high: straight up his right (Downcut), up behind his head (Mighty Strike), circled over it (Break Armor, medium but long) |
| the strike | a crescent across at waist to chest height, 10 u tall | a crescent coming down, 12 u tall; the floor struck, dust |

At 30 m the rims are 6 and 9 px and the front 2.9 px wide: the time still reads (the front's run is
53 px long); at 60 m a wedge is 26 px long and the heavy one is told by its slowness and its heave
(heard at 0.03 of its gain: barely) and by the dust when it lands.

**The lane** (Illusion Slash's line, from the cast's first tick): a strip on the floor from under
`SPAWN` along his facing, 24 u wide (the wave's diameter: a body whose ring touches it is crossed)
and 450 u long (its flight); the faint fill slash C 0.10; the filled part slash C 0.22 out to u x
450 over the cast; the front a band across it 4 u wide in slash C 0.75; its rim two standing bands
6 u tall along its sides and one across its far end, slash E -> C, 0.85; a foe's: two teeth on the
far end, its sides whole (450 u of teeth would be 56 triangles for one cast); an ally's: the sides
dashed. Held through the flight, the wave's light running along it; gone when the wave ends. 18
triangles (a foe's 20, an ally's 10).

### 2.2 The trail: the crescent at the reach, and the ribbon on the blade

Every blade blow draws two things at its strike, because no blade reaches its arc (0.7):

1. **the reach crescent**: the blow's way drawn where it does its damage, at the row's reach, swept
   across the row's arc **in the direction the blade sweeps and at the heights the blade passes**:
   the area's true edge, moving as the weapon moves;
2. **the ribbon**: the blade's own path over its last instants, on the blade, from the pose: the
   weapon seen to move fast.

**The crescent** is today's slash (`fx.rs` `Effects::draw`: a band standing at the reach, a flat
ribbon inside it, the floor lit, swept in max(active, 0.10 s), gone after) with three numbers made
the blow's own: the direction of the sweep, the band's height along it, and its thickness by
weight. A band standing at radius R from the striker's eye's place on the floor, over the arc from
bearing a0 to bearing a1 (0 is his facing, + to his left); at sweep progress `s` (0 at the strike,
1 at max(active, 0.10 s)) it covers a0 to a0 + (a1 - a0) s, and never less than its leading 15 deg
from the strike's own frame (the frame its swing is heard in shows the blade's way: today's band is
first drawn a frame after the sound, the tester's BEFORE.md 2); at a bearing it covers, its centre
stands at h(a) = h0 + (h1 - h0)(a - a0)/(a1 - a0) over the floor and it is `tall` from its foot to
its top, thinned to a point over its first and last 10 deg (thick in the middle, pointed at both
ends: IDENTITY's crescent); its leading 15 deg (20 for heavy) in the kind's C at 0.95, behind it
the kind's M from 0.85 down to 0 at its tail end; under its foot a strip 2 u deep in the kind's E
at 0.5 (its dark copy, for light skies). The flat ribbon (a sector at h(a), from 0.7 R to R) is
drawn under it in M at 0.30 for the cameras above (Classic: LOOK.md 13.6 found the standing band is
what reads from behind, the flat one from above). It is gone `linger` after the sweep ends.

| Blow | R | a0 -> a1 (deg) | h0 -> h1 (u) | tall | Sweep, linger (s) | From the blade (`sweep_check.txt`) |
|---|---|---|---|---|---|---|
| Sword | 72 | -45 -> +45 | 14 -> 52 | 10 | 0.10, 0.16 | the tip enters at bearing -45 at 14 u, rises to +25 at 46 u, ends high (64) |
| Backcut | 76 | +55 -> -55 | 18 -> 34 | 10 | 0.10, 0.16 | from his left at 16 u through his front at 18 to his right at 28 to 38 |
| Downcut | 80 | -35 -> +35 | 64 -> 6 | 12 | 0.10, 0.20 | in at -28 at 62 u, across at 37, out at +34 at 21, to the floor at +63 (9 u) |
| Mighty Strike | 80 | the whole arc at once | 72 -> 4 `in` | 12 | 0.10, 0.20 | straight down his middle: 55 u at +16, 15 u at +5, resting at 11 u |
| Break Armor | 80 | -30 -> +30 | 46 -> 12 | 10 | 0.10, 0.16 | in at -24 at 31 u, across at 22, out at +28 at 14 |
| knife | 56 | -35 -> +35 | 40 -> 46 | 6 | 0.10, 0.12 | `jab`: a stab whose damage is slash: the crescent says slash, small |

The **heavy crescent of Mighty Strike is a falling front**: not swept across, but the whole arc's
band at once, falling from 72 u to the floor (`in`: slow at the top, fast at the bottom, as a weight
falls); where it lands, the dust along the far edge (1.7). From behind his shoulder (his own Action
camera) a crescent swept straight down would be seen edge on, a line; a falling front over the
whole arc reads from every side and is the wedge's whole width struck at once, which is what the
zone tests.

The **Thrust** (pierce) has no crescent but a line: from the tip at the strike straight out along his
facing to the reach (1.4), its head a point of light; the narrow wedge's floor flash under it.
The **blunt blows** have a wave: the Shield Bash's from the shield's face (17 u out) to the reach
(1.5), the Fists' and the Kick's small ones (1.10, 1.11), the Hook's a crescent swept from his right.

**The ribbon** is drawn on the blade, from the pose, for the Sword, the Backcut, the Downcut, the
Thrust, Mighty Strike, Break Armor and the knife: a strip of quads between the blade's `BASE` and
`TIP` at the drawn pose and at three earlier moments of the same clip (clip time minus 0.02, 0.04
and 0.06 s; heavy: five, minus 0.025 k, over 0.125 s), each found by sampling the clip at that time and skinning
the right arm's chain alone (eight bones) with the body's present root: nothing is kept from frame
to frame (LOOK.md 13.1's rule), and the ribbon is where the blade was, whatever the frame rate. Its
tip edge in the kind's C, its base edge in M; the newest quad at 0.9, the oldest at 0; a dark copy
under it in E at 0.45, 1.5 u wider (2 u for heavy). It is drawn only while the clip time is in the
blow's cut (from 0.02 s before the strike mark to 0.04 s past the rest mark), where the tip moves at
1,000 to 2,100 u/s of clip time: 0.06 s of clip is 60 to 125 u of the tip's path behind it, played
in 26 to 46 ms. A sample earlier than the stance's start (the clip's own 0) is clamped there.
6 triangles and 6 for the copy (heavy 10 and 10).

**How the chain's second blow differs from the first.**

| | Sword (first) | Backcut (second) | Downcut (third) |
|---|---|---|---|
| the body | a coil down to his right hip, a rising cut to his left | the hilt to his left hip, a backhand to his right at thigh height | the blade up his right side, a falling cut to his left with a step |
| the crescent | right to left, rising 14 -> 52 u | **left to right**, flat and low, 18 -> 34 u | right to left, falling 64 -> 6 u, into the floor |
| its arc | 72 u, 90 deg | 76 u, 110 deg (wider) | 80 u, 70 deg, the heavy rim |
| the sound | the whoosh at 1.00 | at 1.12: a whole tone up, quicker | at 0.70, with the stick's weight under it, and the heave first |

So the three read as three strokes by their direction (left, right, down), by their height (rising,
low, falling) and by their pitch, from any camera, and a watcher counts the chain.

### 2.3 The hit-stop

**What holds.** A hold is the animator advanced by nothing for its span (the stance's clock and its
fade stop), in the client's presentation alone (A1 6.2; the architect's decision). Who:

| The outcome | The striker | The struck | Span |
|---|---|---|---|
| a hit | held | held, then its flinch | the row's `hit_stop`, in ticks of the zone's rate |
| a block | held (its blade stopped by the shield) | not held: its shield jolts (2.6) | the same |
| a parry | held | the parrier held | 60 ms (IDENTITY 4: 4 ticks at 64 Hz, 2 at 20 Hz) |
| a miss | not held | | |

A **stance change ends a hold at once** (a stagger, the chain's next stage, a death): the next
stance's first tick is drawn on time and its wind-up shows from it (FEEL.md 1.1). SWING into RECOVER
also ends it: a hold never reaches into a recovery; a hold longer than what is left of the active
window is cut there (the heavy holds below fill the whole window: the blade bites and stays until it
is drawn out).

**When.** Another body's blow (on another body, or on the own body): on the frame its word is
shown, which FEEL.md 3.5 puts on the striker's drawn strike: both at once. **The own blow: proposed,
on the client's own contact test at the strike** (a decision, the report's first). The own hand's
word comes 83 to 100 ms after the drawn strike at 64 Hz (90 to 133 ms at 20 Hz, FEEL.md 9): a hold
then stops his recovery, not his blade. So the own striker is held from the drawn strike when the
client's own copy of the zone's test (`melee_hit_point` against the drawn capsules, which is the
view the zone rewinds to) finds a body in the wedge on the strike's tick; the confirmation (the
spark, the light, the number, the bite, the struck body's hold and flinch) stays on the word, as
built. A body the test finds and the zone refuses (an evasion's grace, a lag that differs) gives a
hold and no bite: a hold is felt, the miss is heard. A block and a parry stop the blade too: their
holds are right. Rejected: holding the own striker on the word (a hitch in the recovery); no hold for
the own blow (the blow half of the standard is felt in the own blow first); the whole confirmation
predicted (FEEL.md 9 owner item 4: the number and the sound would then be wrong as often as the
test, and they are the authority).

**For how long, by weight.** The rows' numbers round up to ticks (`gm-content` `lib.rs`, `self.ticks`):

| Row | `hit_stop_ms` | 64 Hz | 20 Hz | Weight | Proposed |
|---|---|---|---|---|---|
| Sword, Backcut, Thrust, Shield Bash, Fists, Hook, Kick, knife | 30 | 2 ticks, 31.2 ms | 1 tick, 50 ms | light, medium | keep |
| Break Armor | 40 | 3 ticks, 46.9 ms | 1 tick, 50 ms | medium | keep |
| Downcut | 40 | 3 ticks, 46.9 ms | 1 tick, 50 ms | heavy | **60**: 4 ticks, 62.5 ms; 2 ticks, 100 ms |
| Mighty Strike | 30 | 2 ticks, 31.2 ms | 1 tick, 50 ms | heavy | **60**: 4 ticks, 62.5 ms; 2 ticks, 100 ms |

What reads: at 60 frames a second a hold of 31 ms is two frames (a tick of contact, felt more than
seen), 47 ms three frames, 62.5 ms four (a stop that is seen); in the town every blow holds 50 ms,
one tick, whatever its row says, so there light and heavy are told only by the proposed second
tick (100 ms). Mighty Strike, his heaviest blow, holds least of the three heavy-ish ones today: both
heavy rows go to 60 ms, which at 64 Hz is their whole active window (4 and 5 ticks) and at 20 Hz
the whole of their 2-tick windows. `hit_stop_ms` is read by nothing in the simulation (A1 6.1):
changing it changes no combat number, only the picture. 60 rather than 50 (4 ticks against 4 at 64
Hz, but 2 ticks against 1 at 20 Hz), rather than 80 (6 ticks: longer than both active windows, cut
to them anyway).

**What never holds**: the simulation and the prediction (ticks, places, the mover, the stance
timeline beyond the hold); the camera (it follows the body's simulated place; the impulse is its
own, 2.5); every sound; every effect's own clock (the crescent, the floor's flash, the hit shapes,
the numbers): the crescent at the reach is the area's edge and runs on; the ribbon, made from the
pose, holds with the blade by itself; other bodies; a thing (the dummy plays no clip).

### 2.4 The flinch, the knockdown and the getting up

**The flinch by weight**, laid over whatever stance the struck body is in (`over`, which today
serves the stagger alone: A1 6.2), from the end of its hold:

| The blow | The flinch | Its span |
|---|---|---|
| light or medium, not a shove | `hit` (exists: the library's `Hit_Chest`, a nod of the head and chest) | 0.33 s |
| heavy, or a shove (knockback 200 or more: the Kick, the Shield Bash, the Downcut, Mighty Strike), from the front (the striker within 90 deg of the struck body's facing) | `hit_heavy` (new, keyed: the chest and head thrown back, the arms out, a step back, `clips.toml`) | 0.42 s |
| heavy or a shove from behind | `hit` (a body thrown back toward a striker behind it would read wrong; the zone's knockback moves it the right way) | 0.33 s |
| it staggers (its stagger filled) | the procedural reel with `hit` laid over (exists), the three sparks over its head (1.15); from a heavy blow `hit_heavy` laid over the reel instead | the stagger's 400 ms |
| it is knocked down | the fall (below) | |
| a thing (the training dummy) | none: it plays no clip (`rigid`); the hit shapes, the light and the number as for any body; knocked down, it lies in its procedural pose (no `fall`, no `get_up`), and its thud and rising are heard as any body's | |

A body struck again during its flinch restarts it. The flinch is presentation; the zone's knockback
moves the body as it does today (the Kick drives it about 10 m/s back, slowed by friction).

**The knockdown** (the Downcut's 1,500 ms; the second within 10 s 750 ms, the third nothing): the
DOWN stance, which today is "on the back at once, the fall being the 90 ms fade" (A1 5.7).

| Beat | When | Body | World | Sound |
|---|---|---|---|---|
| the fall | the DOWN stance's first frame (its sample's tick) | `fall` (new row: the library's `Hit_Knockback` from 0.07 s): thrown back and up, the arms flung, a foot off the floor (to 0.13 s), down on its back by 0.26 s after the stance began (the clip's 0.33), a bounce | from 0.26 s the dust ring and puffs where its hips land (1.15) | at 0.26 s the thud (`land` 0.70, 0.60 + `blunt_hit` 0.55, 0.40) |
| lying | until the bit goes | the fall's last frame held (it lies on its back, the hips 7 u behind its feet) | | |
| getting up | the frame the bit goes (DOWN ends) | `get_up` (new row: `LayToIdle` from 0.40 s) at 2.5x its speed: 0.45 s from lying to standing, cut by any new stance but idle and run | | `dash` 1.60, 0.30 |

`Hit_Knockback`'s last frame is `LayToIdle`'s first (both lying, the pelvis 7.4 and 7.7 u behind the
feet): the two meet without a jump. **Why the getting up begins only when the knockdown ends**: the
body is down and "every hit lands in full" until the zone lets it go, and it is free to act on the
next tick; a body drawn rising before that would tell its attacker a lie, and one drawn rising
after it for the library's whole 1.53 s would be drawn helpless while it swings. So 0.45 s,
starting at the end, cut by its first action's fade: an attacker sees exactly when it is down. The
client cannot know another body's end before it comes (the duration is the status's, and the
target's gear lengthens or shortens it, `zone.rs`), so nothing is timed to a guess.

A body knocked down from behind falls backward in its own frame, toward its striker: rare (the
Downcut must face it), accepted; the zone moves it away by the knockback.

### 2.5 The camera impulse

The recoil's punch is the one impulse today (MODES.md 3.3: angles that decay, First Person only).
The impulse for heavy blows is the same mechanism in all three styles (A1 6.3): **angles only**,
added to the view's yaw and pitch after the camera's place is made (so nothing is traced against a
wall), never to the frames sent (`self.sim` yaw and pitch, which aim the zone). On by default,
with a setting to turn it off (the architect's decision).

| When | Whose | Pitch, yaw | Falls to a third in | Why this way |
|---|---|---|---|---|
| the own heavy blow lands (the predicted contact, with the hold: 2.3) | Mighty Strike | 1.2 deg down, 0 | 0.08 s | the view nods with a blade brought straight down |
| | Downcut | 0.9 deg down, 0.5 deg to his left | 0.08 s | its blade falls across to his left |
| the own body is struck by a heavy blow (its word, on the drawn strike) | anybody's heavy blow (0.5's rule: the Downcut, Mighty Strike, a greataxe, the Warden's Maul) | 1.4 deg up, 0.8 deg away from the side the blow came from | 0.09 s | the head snapped back, turned by the blow |
| the own body is shoved (knockback 200 or more, not heavy) | the Kick, the Shield Bash | 0.6 deg up, 0 | 0.08 s | the body is moved by the zone: the motion is the feel; a small jolt marks its start |
| the own body is knocked down | the DOWN stance's first frame | 2.5 deg up, 0 | 0.12 s | thrown down; the camera stays at standing height (the zone's body does not fall), so the jolt says it |
| the own musket fires | (exists: the recoil's punch, 2.4 deg up, MODES.md 3.3) | | 0.06 s (as built) | |

An impulse added while one is still decaying is summed with what is left of it, its total held to 3
deg. Each is an instant jolt and an exponential return (`PUNCH_DECAY_SECS`'s form). **The size on
the screen**: at 75 deg of vertical field a degree is about 14 px at 1080: the own heavy blow's
nod is 17 px, a heavy blow taken 20 px, a knockdown 36 px, for a tenth of a second. **Per style**:
in Action the shoulder camera turns about its own place by the angles (at 110 u behind the eye the
body moves 17 px in the frame); in Classic the orbit camera's view turns the same (at 240 u its
framing moves the same 17 px: the angle, not the distance, is what is seen); in **First Person** the
view's angles turn (the view model with them, as with the recoil), and the crosshair is off the aim
by the impulse for a tenth of a second, as it already is for the musket's 2.4 deg. A blow given in
First Person (Mighty Strike, 4.1) nods the view 1.2 deg down as in the others.

### 2.6 The block, the parry, the guard broken, and the bash that cannot be parried

**The Shield Wall while held**: the guard's arc drawn at his feet, so that an attacker sees where it
is shut and where it is open (behind him and to the sides, 210 deg of him):

| Layer | Primitive | Anchor | Size (u) | Ink, alpha | Tris |
|---|---|---|---|---|---|
| the guard band | band | `FEET`, his drawn yaw +-75 deg | r 24 (outside the side ring's 16 to 19.6 and the aspect ring's 8.5 to 14), z 0 -> 7 | parry E at its foot -> parry M at its top, 0.75 -> 0.60; the side's pattern on it (own whole, an ally's dashed, a foe's in teeth 8 u wide, 5 tall) | 40 |
| its ends | straight standing band x2 | at +-75 deg | 3 u wide, z 0 -> 12 | parry C, 0.85 | 4 |

It rises over the 0.06 s after the GUARD stance begins and sinks over 0.10 s when it ends. At 10 m
it is 15 px tall and its ends 26 px; at 30 m 5 and 9; at 60 m 3 and 4 (its ends still mark the
open side). In First Person there is no guard.

**The four outcomes of a blow on him (and of his blows on others), on both bodies:**

| | Hit | Blocked (a guard took part of it: the word's `absorbed` over 0) | Parried (the parrier's `Moment`, or its window closing within 0.25 s) | Guard broken (a blow cost more stamina than was left, or a stagger while guarding) |
|---|---|---|---|---|
| the struck or guarding body | lit 0.14 s; the kind's hit shape (1.0); its number; the flinch (2.4) | not lit (lit at 0.4 when part of the blow came through); its number grey; **the guard's flash**: the band lit over 30 deg about the blow's bearing, 1.5x its height, parry C 0.95 -> 0 over 0.15 s (12); a glint at `BOSS` r 12, parry C 1 -> 0 over 0.08 s (4); four sparks glancing off the shield along its face, +-50 deg off the blow's way, 180 u/s, falling, length 4, parry C -> M, 0.22 s (8); `shield_jolt` laid over (its shield 3 u back) | the parrier: its star of eight rays at the contact and its flash (her kit 1.3), then its riposte | the band **shatters**: its segments flung outward 60 u/s, tumbling, parry M 0.8 -> 0 over 0.35 s (40); `guard_broken`; then STAGGER 400 ms (the reel, the sparks over the head) |
| the striker | held (2.3); its crescent, ribbon and sound as always | held alone (its blade stopped) | held 60 ms with the parrier; then **it reels**: STAGGER 800 ms (the reel with `hit` over, darkened), and the riposte's slash hit lands on it | held; nothing more |
| heard | the bite by kind (`slash_hit`, `pierce_hit`, `blunt_hit`) | **the shield by the blow's kind** (below), no bite | today's `parry` (the clang), and the riposte: `slash_swing` 1.20, 0.60 then `slash_hit` 1.20, 0.80 | `shield_iron` 0.70, 1.00 + `blunt_hit` 0.60, 0.90; the zone's `stagger` |

**The shield's sounds by the blow's kind** (a Shield Wall, the Shield-bearer's, the Ironclad's tower
shield; a weapon's or a focus's guard rings in iron alone):

| The blow | `shield_wood` | `shield_iron` | Under it |
|---|---|---|---|
| slash (an edge on the planks and the rim) | 1.10, 0.70 | 1.00, 0.55 | |
| pierce (a point into the wood) | 1.30, 0.75 | 1.20, 0.25 | |
| blunt (a weight on the face) | 0.85, 0.90 | 0.80, 0.30 | |
| heavy (any kind, by 0.5) | the kind's | the kind's | `blunt_hit` 0.60, 0.50 |
| a bullet or an arrow (the guard stops bolts) | 1.40, 0.70 | 1.50, 0.35 | |
| an element's bolt | 1.20, 0.50 | | the element's impact as on the world, at its gain |
| on a weapon's guard (a Block with a blade or a focus) | | 1.60, 0.60 (a ting) | |

A blocked blow is heard as the shield struck, never as the bite: a block is told from a hit by ear
as by eye. **A heavy blow blocked** is the kind's two shield sounds with the blunt thump under them,
and its flash 1.5x larger; the zone charges the blocker twice only for a row whose `heavy` flag is
set (none of his).

**What goes through a block** (`zone.rs`: a blocked blow is a landed hit, its statuses follow it,
and the stagger it builds is not reduced by the guard): **the Downcut's knockdown** (the guard's
flash and sounds, then the fall), **Break Armor's marks**, and the stagger of every blow. So **the
Shield Bash breaks a Shield Wall**: its 70 of stagger fills any guard of threshold 70 or less, and a
stagger drops the guard (`apply_status`): shield on shield, `shield_wood` and `shield_iron` and the
bash's own planks, then the band shatters and the blocker reels. The page says it so that nobody
draws a block as a wall nothing passes.

**The Shield Bash's front, which says it cannot be parried.** Its wedge's front stands: instead of
the flat ring 4 u wide in C, a band standing at u x the reach over the arc, z 0 -> 10, blunt E at
its foot -> blunt C at its top, 0.85 -> 0.90, running out with the wind-up to the rim (16
triangles): a wall coming at the defender. It is the rule for every blow whose row says `parryable
= false` (of his, the bash; the riposte, which has no wind-up, is never drawn). AUDIT.md's "a broken
outer rim" is rejected: the rim's pattern is the side's (an ally's rim is dashed, and a dashed rim
would say "ally"), so "cannot be parried" is said by the front, the part that says when it lands,
which is what a parrier watches. At 10 m the standing front is 16 to 17 px tall where a parryable
blow's flat front is 1.4 to 6.7 px wide (under 2 px seen from in front of the striker, where its 4 u
lie along the line of sight); at 30 m 6.6 to 6.8 px against 0.2 to 2.6 (`telegraph_check.txt`).

## 3. The new patches

His kit is heard through **families**: a blade (`slash_swing`, `slash_hit`), a point (`pierce_hit`),
a shield (`shield_wood`, `shield_iron`), a gun (`gunshot`, `ram`), and armour broken (`crack`): eight
new patches. Everything else is a patch that exists, at another pitch, gain or layer:

| Already made | Plays in his kit |
|---|---|
| her `blunt_swing`, `blunt_hit` | the Shield Bash, the Fists and the Hook, the Kick; the weight under every heavy blade (the stick's swish under the swing, the thump under the bite); a guard broken |
| her `boon_land`, `boon_end` | Exposed ending (the armour back: 1.60), Weakened landing (a sinking tone: 0.62) |
| today's `dash` | the heave of a heavy wind-up (0.55 to 0.62), the getting up (1.60), a cartridge torn (2.20) |
| today's `land` | a body knocked to the ground (0.70), Mighty Strike's front landing (0.75) |
| today's `launch` | Illusion Slash's rising whistle (0.80 at the cast, 1.20 at the release) |
| today's `click` | the musket's pan and lock, the empty click, the Carbine's bolt |
| today's `parry`, `stagger` | a parry met (the clang is the parry's alone, IDENTITY 4), a stagger (the zone's) |

### 3.1 In the synthesiser's own terms

A patch is a name, a level and parts (`synth.rs`): each part a source (sine, triangle, band-limited
saw, seeded noise) at a frequency that may sweep, an envelope (attack, hold, decay to -60 dB, in
ms), a gain, an optional two-pole filter (low, band or high, a cutoff that may sweep, a resonance
q), and her kit's `start` (accepted). Rendered once at start to mono at 22,050 Hz, normalised to a
peak of 0.8 x the level; kept in 16 bits natively. `patches.toml` has them as data:

| Patch | Level | Parts | Length |
|---|---|---|---|
| `slash_swing` (a blade through the air) | 0.5 | noise, band 700 -> 4,000 Hz q 0.5, 5/15/110; sine 2,200 -> 1,400 Hz, 8/10/60, 0.12 (the edge's sing); noise, high 3,000 q 0.8, 2/6/30, 0.25 (the air's hiss as it starts) | 130 ms |
| `slash_hit` (a blade into a body) | 0.85 | noise, high 2,500 q 0.8, 0.5/4/30, 0.9 (the bite); sines 2,200 and 3,400 Hz, 0.5/2/120 and 0.5/1/90, 0.18 and 0.12 (steel); sine 140 -> 90 Hz, 1/6/60, 0.7 (the thump); noise, low 1,800 -> 500 q 0.8, 1/3/50, 0.8 (flesh) | 122.5 ms |
| `pierce_hit` (a point into a body) | 0.8 | noise, high 1,500 q 0.7, 0.3/1/4 (the click); sine 420 -> 260 Hz, 0.5/3/45, 0.8 (the tock); noise, band 900 -> 400 q 0.6, 0.5/2/30, 0.5; sine 120 -> 80, 1/4/40, 0.4 | 48.5 ms |
| `shield_wood` (a shield's planks struck) | 0.8 | triangle 180 -> 150 Hz, 0.5/4/110, 0.6 (the planks' boom); sine 410 -> 380, 0.5/2/70, 0.5 (a plank's ring); noise, band 900 -> 500 q 0.4, 0.5/3/40 (the knock); noise, low 400 -> 300 q 0.8, 1/5/90, 0.6 (hollow) | 114.5 ms |
| `shield_iron` (the boss and the rim) | 0.6 | sines 920, 1,475, 2,290 Hz (a plate's inharmonic partials), 0.5/2/140, 0.5/1/110, 0.5/1/70, gains 0.5, 0.35, 0.25, each low-passed 3,000 -> 1,200 Hz (dulled); noise, high 2,500 q 0.9, 0.5/1/12, 0.5 (the click) | 142.5 ms |
| `gunshot` (the musket) | 1.0 | noise, high 1,800 q 0.9, 0.3/2/25, 1.4 (the crack); noise, low 1,200 -> 200 q 0.7, 1/15/380, 1.6 (the boom's rumble); sine 75 -> 38 Hz, 1/10/300, 0.8 (the thump); noise, band 600 -> 250 q 0.5, 2/20/250, 0.7 (the powder's roar) | 396 ms |
| `ram` (a stroke of the ramrod) | 0.5 | noise, band 2,500 -> 1,800 q 0.6, 30/40/60, 0.6 (the scrape down the barrel); from 125 ms noise, high 2,800 q 0.8, 0.3/1/8 (the tap at the bottom) and sine 1,300 -> 1,100 Hz, 0.5/2/40, 0.3 (the iron's ring) | 167.5 ms |
| `crack` (armour broken) | 0.55 | noise, high 3,500 q 0.6, 0.3/1/8 (the snap); sines 3,150, 4,470, 5,800 Hz (glass), 0.3/1/60, 0.3/1/45, 0.3/0.5/30, gains 0.4, 0.3, 0.2; sine 2,400 -> 900, 0.5/2/50, 0.3 (a shard falling) | 61.3 ms |

### 3.2 What they measure

Rendered by the port of the synthesiser (her kit's, which follows `synth.rs` line by line), into
`audio/A6/*.wav`; energy by band and the spectral centroid (`synth_check.txt`):

| Patch | < 250 Hz | 250 Hz-1 kHz | 1-3 kHz | > 3 kHz | Centroid | Against the identity |
|---|---|---|---|---|---|---|
| `slash_swing` | 0.00 | 0.37 | 0.39 | 0.25 | 2,519 Hz | IDENTITY's slash swing: band 700 -> 4,000, attack 5, decay 110 |
| `slash_hit` | 0.38 | 0.02 | 0.08 | 0.53 | 3,979 Hz | its slash hit: the bite, steel at 2.2 and 3.4 kHz, a thud 140 -> 90 |
| `pierce_hit` | 0.19 | 0.57 | 0.07 | 0.17 | 1,552 Hz | its pierce hit: a click of 4 ms and a tone 420 -> 260 over 45 |
| `shield_wood` | 0.36 | 0.50 | 0.12 | 0.01 | 577 Hz | IDENTITY's `block_shield`, "a dull clonk", made wood |
| `shield_iron` | 0.00 | 0.55 | 0.31 | 0.15 | 1,981 Hz | the boss: told from today's `parry` (3,450 Hz, 0.62 of it 1 to 3 kHz) by its register |
| `gunshot` | 0.53 | 0.16 | 0.13 | 0.19 | 1,642 Hz | a crack over a boom |
| `ram` | 0.00 | 0.01 | 0.41 | 0.59 | 4,440 Hz | a scrape and a tap (loudest at 120 ms, the tap) |
| `crack` | 0.00 | 0.00 | 0.07 | 0.93 | 5,863 Hz | IDENTITY's "glassy crack" |

As his sound sets play them (the same file, pitched as the mixer pitches: a step through the
samples): the Sword's whoosh centroid 2,519 Hz, the Backcut's (1.12) 116 ms, the Downcut's (0.70)
1,362 Hz and 186 ms, Mighty Strike's (0.62) 1,199 Hz and 210 ms, the Thrust's (1.55) 84 ms with 0.71
of it at 1 to 3 kHz; the Sword's bite 3,979 Hz, the Downcut's (0.62) 1,753 Hz, Mighty Strike's
(0.55) 1,557 Hz and 223 ms; a slash blocked (`shield_wood` 1.10) 594 Hz and a blunt one (0.85) 462
Hz; the Carbine's shot (1.60) 247 ms. So a blade's blow is heard by its register (the whoosh at 1.2
to 2.5 kHz, the bite near 4 kHz), a point's by its short tock (1.5 kHz, 48 ms), a blunt blow by her
low thump (500 Hz), a block by the wood (under 600 Hz) and the iron (2 kHz), a parry by today's
clang (3.5 kHz), and the weight of a blade by how far its whoosh and bite are pitched down. Nobody
has listened to them (7.5).

### 3.3 Their bytes, and the running total against the cap

From `synth.rs` itself for today's (`patch_budget.txt`; today's twenty sum to SOUND.md 2's 1,228,060
bytes as floats), C3's air in place of today's three loops, her nine and his eight; natively in 16
bits (two bytes a sample), a browser in floats:

| | 16 bits | Running | Floats | Running |
|---|---|---|---|---|
| today's seventeen one-shots | 137,750 | 137,750 | 275,500 | 275,500 |
| the land's air (C3), for the three loops | 475,948 | 613,698 | 951,896 | 1,227,396 |
| the Sorceress's nine | 92,434 | 706,132 | 184,868 | 1,412,264 |
| **the Soldier's eight** | **52,162** (26,081 samples) | **758,294** | **104,324** | **1,516,588** |

Natively the patches then take 758,294 of 2,097,152 bytes (36.2 %): 1,338,858 are left for the six
bodies after him and everything else (30.4 s of one-shot sound). His kit took 3.7 % of what was left
after hers. In a browser the floats are 1,516,588 (72.3 % of the same 2 MiB, in the browser's own
audio memory). Each of his patches is under `synth.rs`'s 600 ms bound (the longest, `gunshot`, 396
ms); in 16 bits each keeps 93 to 99 dB under its peak (`synth_check.txt`). The hashes are the game's
to pin from its first render (the port differs in the last bits).

By patch: `slash_swing` 5,734 / 11,468; `slash_hit` 5,402 / 10,804; `pierce_hit` 2,138 / 4,276;
`shield_wood` 5,050 / 10,100; `shield_iron` 6,284 / 12,568; `gunshot` 17,464 / 34,928; `ram` 7,386 /
14,772; `crack` 2,704 / 5,408 (16 bits / floats).

### 3.4 Without a part's `start`

`ram` is the only patch of his with a late part (the tap at the bottom of the stroke, at 125 ms).
Without the field the tap and the ring sound at once with the scrape's beginning: the stroke is
heard backwards (a tap, then a scrape). The cheapest way: two cues, the scrape (`ram` without its
tap) and today's `click` 0.85, 0.50 started 125 ms after it by the reload's own timing (the reload's
sounds are timed by the client anyway, 1.13). No byte changes.

### 3.5 The sets in the table's own form (`soldier/sounds.toml`)

Sound sets became content while this page was written (`8b7e400e`: `assets/content/sounds.toml`, a
set to a key, a line to each beat, SOUND.md 2.1). `soldier/sounds.toml` is his kit's sets in that
form, ready to be added beside the verbs' six: eighteen sets, 38 lines (`sounds_check.txt`: every
key, beat, field, place and number passes the rules of `sounds.rs`, checked by a script of this
page, not by the content check). What the translation settled:

- **Keys** are the abilities' own (`sword`, `sword_2`, ..., `carbine`), and three status sets carry
  the marks' sounds, whoever puts the status on: `status/weaken`'s `mark` (`boon_end` 0.62, 0.45),
  `status/expose`'s `ends` (`boon_land` 1.60, 0.40), `status/knockdown`'s `ends` (the getting up,
  `dash` 1.60, 0.30). Exposed's crack stays Break Armor's hit's one layer, so no line needs two.
- **`vary`**: the chain's three stages vary by 0.03, not today's 0.08 (at 0.08 the Backcut's whole
  tone over the Sword would be blurred by a semitone either way); his other blows and hits keep
  0.08; a gun's shot 0.03; a mark 0.
- **A gun has no `cast` line**: the musket's one-tick CAST would otherwise play today's rising
  `cast`; its shot is the projectile's `release`. The empty click is `refused`. The Carbine's shot
  stops the one before it (`stop = ["release"]`).
- **Places**: GRIP and FIST_R are `palm_r`, SHIELD and BOSS `palm_l`, TOE_R `feet`, MUZZLE `spawn`,
  HIT `hit` (until the effects hand the pose's points to the sound, P8, every beat is heard where its
  rule puts it today).
- The content check will refuse the file until his eight patches and her four exist (P7a) and his
  rows name the sets (P14). What the table cannot hold yet, each a line of part 6: a blow blocked
  and the guard broken (#6), a line's delay (#14), a shot's own reach (#17), the reloads' timed
  sounds (#18); and five beats it holds that nothing plays yet (`windup`, `open`, `refused`, `mark`,
  `ends`: #19).

## 4. First Person and Classic

### 4.1 First Person: a blow with no arms

First Person draws no body: the held prop is the view model at the lower right of the frame
(`Avatars::view_model`), moved today by a blow's stance (drawn back to the right in the wind-up, cut
across to the left, half back in the recovery), a shot's kick, the stride's bob and a reload. His
First Person kit (KITS.md 2): the musket on the left button (its Carbine a technique), the Kick on
key 2 (the shield's bash does not shoot), the knife on key 3, Mighty Strike on key 4 (a body skill
is the body's in every style); no guard; his sword and shield are not held. `fp_check.txt` has every
place below, from the view model's own transform and the props' meshes (1920x1080, 75 deg).

**The musket in view**: at rest its muzzle is drawn at (1035, 617) px, 108 px from the crosshair; its
grip at (1258, 811). The zone's shot leaves `SPAWN`, which the frame shows at (1101, 610): 66 px from
the drawn muzzle.

| Beat | In First Person |
|---|---|
| the musket's shot | the flash, the rays and the flame of 1.13 at the view model's muzzle, at a third of their sizes (the flash r 3.5 u, 42 px; rays 2 -> 5 u), 0.05 s; today's kick (back 4 u, tipped up 14 deg, the muzzle to (1047, 520)) and the recoil's punch (2.4 deg, exists); the smoke puffs from the muzzle drifting up across the view's right half (r 1.5 -> 4 u, smoke C 0.30 -> 0, 0.6 s: thin, so as not to hide the target); **the own tracer drawn from the drawn muzzle** to where the shot met something (the bullet's 20,000 u/s is a line in one frame: it is drawn two frames), so that the flash and the line leave from one place; the bullet's mark as today |
| the reload | today's (the view model lowered, rolled over, worked nine times: its muzzle to (960, 829) at the deepest) and the five sounds of 1.13 at the listener, at their times |
| the Carbine | each shot the flash at the muzzle at 0.6 of the musket's, a kick of 0.35, the pattern's punches (exist); a wisp of smoke every third shot |
| the Kick | her kit's 4.1, the same: the view model **dips 4 u** through the wind-up instead of swinging across the view (the muzzle to (1035, 665)), the camera nods 1.5 deg down at the strike and back in 0.15 s, the wedge on the floor ahead (its far edge at 1046 px with the eye level: the bottom of the frame), blunt's ring at the hit |
| the knife | the dagger as the view model (as built): today's swing suits a knife's cut (its tip from (1711, 663) in the wind-up to (555, 697) across the view); the crescent of 1.12 drawn under the eye so that it crosses the view (as the own slash is today); the hold of 2.3 on the view model (`view.swing` stops easing) |
| Mighty Strike | **not today's swing** (it carries the musket 1,477 px across the view, a sideways club for an overhead blow): the view model **lifted 5 u and tipped up 18 deg** through the wind-up (the muzzle to (1043, 432): the musket raised butt first), **brought down 6 u and tipped down 12 deg** in the active ticks (the muzzle to (1035, 772)), back with the recovery; the falling front at the reach across the view (at the eye level it spans 554 to 1366 px and falls from 311 to 909 px: the lower two thirds of the view); the dust along the far edge (at 945 px); the hold on the view model; the impulse 1.2 deg down (2.5) |
| a heavy blow taken | the impulse (2.5): 1.4 deg up, 0.8 away; the red edge and the number lost (exist) |
| the marks on himself | Slowed, Staggered, Knocked Down are not seen on him: the HUD's chips (exist) say them; Knocked Down also drops the view: the eye eased 30 u down over 0.15 s while down and back over the getting up's 0.45 s (the zone's eye does not fall: this is the picture only, as the crouch's eye eases) |

### 4.2 Classic: what his blows and his one aimed ability show

Classic is not his first style but every cell of his works in it (START.md 4, MODES.md 5.3):

- **A blow with a target.** In range and seen, the press turns him to the target (the mover's
  `lock_yaw` for the script) and the wedge points at it from its first frame; out of range he walks
  along the nav grid until it is within 95 % of the reach (72 u: 68), then presses. The wedge, the
  heave and the wind-up begin at the press, never while he walks. The chain: the Attack key again
  within the window plays the next stage at the same target; a key pressed during a blow is held
  until the blow's script is over (the tester's run, `captures/soldier-before/BEFORE.md` 3), so in
  Classic no stage cuts a recovery short, the chain runs at about 0.65 s a stage, and every bite of
  it is heard (the 0.3 s gap of #20 never meets it). Its beats are the same; only their spacing is
  Classic's.
- **Without a target**, a key waits for a click: on a body, that body; on the ground, the blow is
  placed there: he walks until the point is within reach and strikes facing it.
- **Illusion Slash** with a target is aimed by the zone at it and led (a mind's lead, MODES.md 5.3):
  the lane is drawn from his `SPAWN` toward the led point from the cast's first tick (the own body:
  the predicted shot's line, as `own_launches` aims it; another body: along its yaw, which the mover
  has turned to its target: her kit's 2.5 says when that is wrong); placed on the ground, the lane
  runs to the point and on to its 450 u.
- **The Shield Wall** (Shift held) faces the frame's yaw, which in Classic is the camera's (MODES.md
  5.3; BEFORE.md 7.8 found a parry turned away from the foe by a side camera). The guard band says
  where it is shut: from Classic's camera above and behind him the band and its two ends are seen
  whole, so a player who has turned the camera sees that his guard is turned with it.
- **The camera** (240 u behind, 90 up, 20 deg down by default) sees a wedge's far edge from about
  33 deg above the floor against Action's 18, so its fills are seen nearer face on, but from twice as
  far: the rims 14 to 21 px tall against Action's 28 to 47, the fronts 4.4 to 6.3 px wide against 4.8
  to 8.3, the crescents 18.6 to 22.2 px tall against 37 to 44 (`telegraph_check.txt`, 7.2); the
  crescents' flat floor ribbons (2.2) add to the standing bands from there.

### 4.3 What differs between the three styles

| | Action (his own) | Classic | First Person |
|---|---|---|---|
| Aim | the crosshair; the magnet turns the chain 30 deg toward the nearest foe | the target, turned to; a placed point | the crosshair from the eye |
| The sword's chain, Thrust, Break Armor | left button; Break Armor key 3 | key 1; key 5 | not held (no sword) |
| Shield Bash | right button | key 2 | not held: key 2 is the Kick |
| Shield Wall | X: the band where he faces | Shift: the band where the camera faces | none (no guard) |
| Mighty Strike | key 1 or Shift | key 3 | key 4: the musket raised and brought down; the falling front across the view |
| Illusion Slash | key 2: the lane along his view | key 4: the lane at the target, led | not held |
| Fists, Hook | the left button, empty hands | key 1 | not his: in First Person his empty hand is the knife |
| Musket, Carbine | not held (melee in Action) | not held | the left button: the flash at the drawn muzzle, the kick, the punch |
| The camera impulse | the shoulder camera turned | the orbit's view turned | the view turned, the view model with it |
| What the camera sees of him | his back from 110 u, 24 right | him from above and behind, 240 u | the view model, lower right |

The beats, the recipes, the sounds and the clips are the same in all three; only where the view
model stands in for his body (First Person) and how the aim is made differ.

## 5. The reel

The first proof to Josip of the blow half of the standard is his kit finished, shown as 1920x1080
frames and one sound file (the brief; FEEL.md 8). This part is what the tester's and the coders'
packages shoot and judge once the kit is built; nothing of it has been run.

### 5.1 Where, and in what light

**The town's practice ground** (20 Hz), the `gm_area` `yard` (x -704 to 704, y -1728 to -1216,
`practice "1"`): every cell of his kit is open there (SKILLS.md 5), and it has a thing to strike and
a body that strikes back.

- **Three dummies** at (-288, -1312), (-192, -1312), (-96, -1312), facing south, "Training Dummy" as
  the client names them: the colossus frame (r 18, 60 tall), `rigid` and `still` (a thing: no clip,
  no flinch; knocked down it lies in its procedural pose, which the tester saw from about 0.6 s
  after the Downcut's press), Ground, 500 health, stagger threshold 60,000 (never staggered), SPR 5
  (a status lasts 1.15 of its row on it: Break Armor's marks 13.8 s), armour 0.175 (CON 5's 0.075
  and the colossus's 0.10). **A hit pushes a dummy back** (6 u for a knockback of 150, 10 for 220)
  and it stands where it was pushed until its encounter is reset, 15.5 s after the last hit; the
  zone's fight lock lasts as long (the tester's `captures/soldier-before/BEFORE.md` 1, whose first
  run lost two blows to a dummy pushed out of reach): the reel waits 16 s after every blow on it.
  On them the reel shows the blows: the wedges, the trails, the hits, the marks, the knockdown and
  the sounds; not the flinch, the struck body's hold or the stagger, which a thing never shows (2.4).
- **The Sparring Master** (encounter `spar`, (-512, -1344), facing east; "Sparring Master" as the
  client names him, `yard_master` in `creatures.toml`): a striker (r 14), 30 health, CON 5 (stagger
  threshold 55), SPR 5 (his knockdown lasts 1,725 ms, 1.75 s at 20 Hz), armour 0.125; his Drill
  (wind-up 700 ms, active 80, recovery 500, every 2.5 s: a practice sword's blunt blow, 1 damage, 20
  stagger) and a kick; he comes at whoever steps within 220 u (leash 320); beaten, he is back after
  5 s (`respawn_s`; START.md 3.3: `spar` has no trial and does not rest 30 s). Three other
  "Sparring Master"s stand in the rings to the north (AP1's `dump` from station A: the `spar` one
  361 u away, the others 633 to 801); `wait stance` takes the nearest of the name, which from
  station W is the `spar` one, 128 u away. On him
  the reel shows what the dummies cannot: the flinch, the hold of the struck, the stagger, the
  knockdown and the getting up, a real blow blocked, a beaten body.
- **His numbers on them** (`gm-core` `matrix.rs`): a created Soldier deals 0.60 + 0.04 x STR of a
  row's physical damage (about 1.2 at STR 15); against the Master's armour a blow lands at about 1.05
  times its row: the chain 21, the bash 4, the Sword 6, Mighty Strike 8. The chain and the bash leave
  him about 5, so the order of 5.3 beats him with a Sword and shows Mighty Strike on him whole when
  he is back.
- **Stations** (`reel.conf`): **M** (-192, -1372) facing north, the middle dummy 60 u ahead centre to
  centre (inside every reach: the Fists' 48 + 18 = 66 at the least), the side dummies 113 u away and
  58 deg off (out of every reach: the Downcut's 80 + 18 = 98 at the most); **A** (-192, -1520), the
  middle dummy 208 u ahead (Illusion Slash's flight, the musket, Classic's walk to range); **W** about
  (-640, -1344), walked to from M looking west and turned east: the Master in reach, the Yard's west
  wall at his back.
- **The light**: her kit's 5.1, the town's sun, sky and fog; under the dummies the flagstones in sun
  (131, 112, 96 as drawn), the wall's shadow just east (51, 46, 43), the rings' sand to the north
  (197, 165, 134), the roof tiles high behind (175, 89, 55) (`../sorceress/grounds.txt`). 7.1 checks
  his layers over these and the other grounds the client draws.

### 5.2 The shot list: his kit's contact sheets

Each beat is a burst of consecutive frames from its press (`shots N NAME`, 10.6 ms apart on the
stage's software GPU at load 2: AP1's proof, 94 a second), or stills where a burst cannot follow
the game (5.3). The frames below are where each beat falls in its burst at that rate
(`shotlist.txt`: the press read by the prediction's next tick, 0 to 50 ms later; another body's
part of a beat a render delay later, 90 to 133 ms at 20 Hz). The contact sheet takes one frame
each for the wind-up, the strike and the hit; pick by what the frame shows, using the burst's
`.frames.tsv` (its frame numbers, ticks and the sound's sample) beside it.

| Sheet row | Ability | Style, station, facing | Camera | Target | Frames: wind-up / strike / hit / after | What each frame must show |
|---|---|---|---|---|---|---|
| 10 | (before) | Action, M, north | 110 u behind his eye, 24 right, 12 up, level | | a still | the dummies standing, the sword and shield in his hands, his aspect ring |
| 11 | Sword | Action, M, north | the same | the middle dummy | 1-16 / 15-20 / 23-33 / 52-58 the recovery's end | **the wedge in slash's ink filling, its front running out**; the blade drawn back over his right shoulder; at the strike **the crescent rising right to left at the reach** (14 -> 52 u) and **the ribbon on the blade**; the dummy lit, its number, the cut line; the recovery |
| 13 | Backcut | Action, M | the same | the middle dummy | / 15-20 after its own press / 23-33 / 52-58 | the Sword's recovery cut at the press without a hitch; the crescent **the other way** (left to right), flat and low (18 -> 34 u); `backcut`'s swing back from his left |
| 14 | Downcut | Action, M | the same | the middle dummy | 1-30 / 29-35 / 37-47 / 81-86 | **the heavy wedge** (its rim 12 u tall, its front slower), the heave; the blade lifted over his head; **the crescent falling into the floor**, the dust where it meets it, the heavy hit (no hold on a thing), the camera turned 0.9 deg down and 0.5 left |
| 16 | Shield Bash | Action, M | the same | the middle dummy | 1-20 / 15-20 / 23-33 / 48-53 | **the front standing** (a wall coming, not a flat ring), the shield cocked and driven; the bash's wave; blunt's ring at the hit |
| 17 | Mighty Strike | Action, M | the same | the middle dummy | 1-35 / 34-39 / 42-52 / 90-96 | the blade up behind his head through 350 ms; **the falling front** coming down across the whole wedge; at the strike the dust along the far edge and the camera's 1.2 deg down |
| 18 | Illusion Slash | Action, A, north | the same | the middle dummy, 208 u | 1-20 / 15-20 the release / 39-49 / 50-56 the wave's end | **the lane on the floor from the cast's first tick**, the blade's glow; the wave and its ghosts along the lane; the dummy cut as the wave passes (31-37), its number; the wave flying on and fraying |
| 19 | Break Armor | Action, M | the same | the middle dummy | / 19-25 / 28-38 / 67-72 | the circle over his head in the wind-up; the cracked crescent; **Exposed** (its dark and light lines) and **Weakened** (the tendrils at the wrists) landing on the dummy; then a still of both steady |
| 20 | the marks end | Action, M | the same | the middle dummy | stills from about 12.5 s after the press, about 0.3 s apart | Exposed's lines going and the armour back (the sound), Weakened's tendrils withering, silent |
| 21 | Fists, Hook | Action, M, empty hands | the same | the middle dummy | / 10-16 / 18-28 / 38-44; the Hook / 10-16 after its press / 18-28 / 43-49 | the fist drawn back (`punch_drawn`), the Hook swung in from the side (`hook`); blunt's front and ring |
| 22 | Shield Wall | Action, W, east | the same | the Master | a still of the guard held; each block from his blow drawn: the flash 1-2 / the jolt to 24-26 | **the guard band shut where he faces** (parry's ink, its two end posts); at each of two Drills the block's flash and sparks on the boss, the shield's jolt, the Master's blade stopped (his hold) |
| 23 | the chain on the Master, the knockdown | Action, W | the same | the Master | stills of the Sword's and the Backcut's strikes and his flinches; the fall from his DOWN drawn: thrown back 1-15 / on his back 25-27 / the bounce to 30-32; then 36 stills | the flinches of the Sword and the Backcut (`hit`); **his fall**: thrown back, a foot off the floor, down on his back, the bounce; the dust ring, the thud; lying; **the getting up in 0.45 s** (in the stills, about 20 a second) |
| 24 | Shield Bash staggers him | Action, W | the same | the Master | / 15-20 / his reel 23-33 to 61-71 | the standing front reaching a body; his reel with `hit_heavy` over it; the three sparks over his head |
| 25 | the Sword beats him | Action, W | the same | the Master | / 15-20 / his death 23-33 | the hold on the last blow; a beaten body's fall, as today |
| 26 | Mighty Strike on him | Action, W | the same | the Master, back and whole | / 34-39 / his reel 42-52 to 80-90 / 90-96 | **the heavy hold** (60 ms proposed: 2 ticks at 20 Hz, 34-39 to 43-49; 1 today); his reel with `hit_heavy` over it; the impulse |
| 30 | (before) | Classic, A, north | 240 u behind, 90 up, 30 deg down | the middle dummy (Tab) | a still | the target's ring under the dummy |
| 31 | Sword, walked to | Classic, A | the same | the middle dummy | from his wind-up drawn: / 15-17 / 23-29 | he walks to 68 u and strikes; the wedge from above (its fills nearer face on); the crescent and its flat floor ribbon |
| 32 | Backcut, Downcut | Classic | the same | the middle dummy | as 13 and 14 | the same beats from above |
| 33 | Shield Wall turned | Classic, the camera turned to the west, 40 deg down | | | a still | **the band shut toward the camera's way, open toward the dummy**: the guard follows the camera (MODES.md 5.3; BEFORE.md 7.8) |
| 34 | Illusion Slash at the target | Classic, about A | 30 deg down | the middle dummy | as 18 | the lane laid toward the dummy, led |
| 40 | (before) | First Person, A, north | the eye, 2 deg down | the middle dummy | a still | the musket's view model, its muzzle at (1035, 617) |
| 41 | the musket | First Person, A | the eye | the middle dummy, 208 u | the shot 1-6 / the word 9-19 / the kick gone 6-12 | **the flash at the drawn muzzle**, the kick (the muzzle to (1047, 520)), **the tracer from the drawn muzzle**, the dummy's number; the smoke rising; then nine stills of the reload (the view model lowered, its muzzle to (960, 829)) |
| 42 | the Kick | First Person, about 60 u from the dummy | the eye, level | the middle dummy | 1-16 / 15-20 / 23-33 | **the view model dipping** (to (1035, 665)), not swinging; the 1.5 deg nod; the wedge's far edge at the frame's foot; blunt's ring |
| 43 | Mighty Strike | First Person | the eye, 6 deg down | the middle dummy | 1-35 / 34-39 / 42-52 | **the musket raised butt first** (its muzzle to (1043, 432)) and brought down (to (1035, 772)), not swung across; the falling front across the view's lower two thirds; the dust at the far edge |
| 44 | the knife | First Person, key 3 | the eye | the middle dummy | / 10-16 / 18-28 / 34-39 | the dagger's cut across the view; the small crescent under the eye |

**Not shot**: the Thrust and the Carbine unless the tester's build puts them on the bar (techniques:
KITS.md 1 leaves open whether a player can reach them; the scripts hold their lines commented out);
**a parry against him** (nobody in the Yard parries, and the Master has a buckler but no guard): his
blow parried and the Shield Bash passing through a parry window are judged on a duel of two
Soldiers in the tester's package, or on the zone's tests; **the beats at 64 Hz** (the town is 20
Hz): the strike moment and the hold at 64 Hz are FEEL.md 8's strike test's, not the reel's; **an
onlooker's view** at 10, 30 and 60 m: a second client's (her kit's 5.2 has none either), or the
telegraphs' numbers of 7.2. The marks Slowed (the musket's) and Knocked Down on the own body are the
HUD's chips.

### 5.3 The reel's script

`reel.ui` plays his kit in order in Action, his own style, for a person to watch: the Sword, the
Backcut and the Downcut each from its own press, the Shield Bash, Mighty Strike, Illusion Slash
from station A, Break Armor and its marks ending, his empty hands (the sword taken off in the
inventory: `#bag.item.sword`, then `#bag.wear`, which reads Take off on a worn row), then at the
Master: the Shield Wall held through two Drills (its third lands on him once it is let go), the
chain and its knockdown, the bash's stagger, the Sword that beats him, Mighty Strike on him when he
is back. `reel-classic.ui` and `reel-fps.ui` play what differs in the other two styles (4.3);
`reel.conf` is what the operator does before each (a place per style; SolFP's musket lent by the
Yard's rack). The order is chosen so that no cooldown is waited on (the bash's 4 s and Mighty
Strike's 6 s are pressed with time between; Break Armor's 30 s once), so that the marks' end falls
in the reel's own time, and so that a wait that could miss its moment comes last. A run, on a slot
the tester is given (COMMON.md 1):

```
scripts/dev/stage.sh run --slot S --script reel.ui --out DIR --name reel -- --sound-dump DIR/reel.wav --sound-trace DIR/reel.trace.tsv
```

What the reel tool cannot do, and how the scripts go round it:

- **The dummies are reset 15.5 s after their last hit** (5.1): every blow on one is followed by
  `sleep 16`, as the tester's run does, so each lands from station M's 60 u; the reel is the longer
  for it (about four minutes in Action), not the less exact.
- **A press made before a tick has read the last one is the same press** (CLIENT.md 9.1: no key
  goes up unread), and a wait right after a press reads the frame before it: the Downcut's third
  press waits for the Backcut's own wind-up and then its recovery (`wait stance me windup`, then
  `recover`), as the tester's script does. In Classic a key pressed during a blow is held until the
  blow's script is over (the tester's BEFORE.md 3), so there the bursts from the press hold the
  stage that follows the held press.
- **A burst holds the script until its files are written** (CLIENT.md 9.1), and the chain's next
  stage needs a press of its own (the primary is pressed on its edge: `mover.rs`), so the whole
  chain (1.35 s at 20 Hz, three presses) cannot be one burst: each stage is a burst from its own
  press, the stages before it pressed on their recoveries' first frames (`wait stance me recover`).
- **A burst's files take about 0.27 s and 0.024 s a frame to write** before the next line runs (a
  60-frame burst 1.7 s, a 100-frame one 2.7 s), and a still about 0.05 s: measured on the tester's
  Soldier run (`captures/soldier-before/action/a-seq.stamped.log` against its `.frames.tsv`; AP1's
  log has no times). Every wait after a burst is placed with that in mind.
- **Nothing waits for a stance to end**, and a wait that is not met in its seconds ends the run. The
  getting up begins when the Master's DOWN ends, 1.75 s after it began: the fall is a burst of 34
  frames from his DOWN drawn (written in about 1.1 s), then 36 stills one after the other from
  about 1.45 s into DOWN, about 20 a second, which hold the getting up's 0.45 s. If the machine is
  slower and they miss it, the getting up waits for a crowd capture (MODELS.md 9.1, which draws a
  clip but no effect) once its `--crowd-state` list, idle to sit today (`main.rs`), has `down` with
  its exit clip (part 6, #26). The chain's first two stages on him are stills on the own stances
  (the tester's run took such stills in order: the waits were met).
- **The blocks start at his blow drawn** (`wait stance "Sparring Master" swing`, the frame his blow's
  word is shown on): a burst from his wind-up (0.7 s earlier) would leave the second block for a
  Drill later than the guard is held for.
- **The body's name**: the tool's own example (CLIENT.md 9.1, BUILDING.md 902) and her kit's draft
  reel wait on "Sparring Partner", a name no body in the game has (`en.toml`: "Sparring Master").
  A wait on it gives up after its seconds and ends the run; the scripts here use the name the client
  shows. (CLIENT.md's line wants the same correction.)

### 5.4 The kit's sound file

What the game's dump of the reel (`--sound-dump`) must contain, in order, is `kit_wav.toml`: 94 cues
in nineteen groups, reel.ui's fifteen (the Sword; the Backcut after a Sword; the Downcut after both;
the Shield Bash; Mighty Strike; Illusion Slash; Break Armor; the marks' end; the Fists; the Fists and
the Hook; the Shield Wall against two Drills and the third on him; the chain on the Master with the
knockdown and the getting up; the bash's stagger; the Sword that beats him; Mighty Strike on him) and
reel-fps.ui's four
(the musket and its five reload sounds, the Kick, Mighty Strike, the knife), each cue with its patch,
pitch, gain, distance and its onset after its group's key press (`after`), which the dump shows
quantised to a frame; the trace (`--sound-trace`) names each voice's rule and patch, so the tester
reads the dump against this list line by line.

`audio/A6/kit-mock.wav` is the same list rendered by the port of the synthesiser (31.9 s, the reel's
gaps shortened), mixed as the mixer mixes (a voice at its pitch's step, the distance's gain, the
soft clip past 0.7) but without the pan and the voice limit: the families in the reel's order, to
judge before a line of code exists. Its levels by group are in `mock_levels.txt` (the loudest 50 ms,
and the peak):

| Group | Loudest 50 ms | Peak |
|---|---|---|
| the Sword on the dummy; the Backcut after it | -23.6 dB | 0.49 |
| the Downcut after both: its heavy bite; the dummy knocked down, its thud | -19.1; -16.4 | 0.60 |
| the Shield Bash | -17.8 | 0.52 |
| Mighty Strike on the dummy (and in First Person) | -14.9 | **0.74** |
| Illusion Slash from 208 u | -22.2 | 0.37 |
| Break Armor (the crack and Weakened's tone under the bite) | -21.8 | 0.50 |
| the marks' end (Exposed's; Weakened's is silent) | -27.5 | 0.11 |
| the Fists; the Fists and the Hook | -22.4; -21.4 | 0.39; 0.42 |
| the Shield Wall: a Drill on the planks and the boss, with his whoosh; the third on him (today's `hurt`) | -17.9; -13.3 | 0.53; 0.52 |
| the chain on the Master, the knockdown's thud | -16.5 | 0.60 |
| the bash staggers him (the stagger cue in the hit's frame) | -14.9 | **0.81** |
| the Sword beats him (today's `death`) | -11.2 | 0.65 |
| Mighty Strike on him with his stagger | -11.3 | **0.90** |
| the musket at the listener and its reload | -15.1 | **0.80** |
| the Kick; the knife in First Person | -20.1; -28.1 | 0.46; 0.38 |

What it says: the heavy blows (the Downcut, Mighty Strike) stand 4.5 and 8.7 dB over the Sword in
their loudest 50 ms; a knockdown's thud (`land` 0.70 at 0.60, brought down from 1.00, which stood 6
dB over the Downcut's bite) still stands 2.7 dB over it: the fall is heard as the blow's weight
landing, for the first listening to judge; the gun is as loud at the own ear as Mighty Strike; the
knife is the quietest blow, as a knife's cut should be; a Sword's whoosh and its bite are about level (-27.7 and -27.5 dB
RMS at their gains, `synth_check.txt`), told apart by their bands, not their loudness. **Where layers stack in one frame** (a
heavy bite, its thump and a stagger; the gunshot's crack), the peak passes the mixer's soft clip
(0.74 to 0.90): today's `hit` and `stagger` stack the same way on every stagger. The stagger cue in
this list is at 0.6 when a hit on the same body is heard in that frame (part 6, #21; 1.0 today);
whether the heavy bites come down too (0.9 to 0.7, -2.2 dB) is for the first listening (7.3).

Changed from the first version of the list (before 5.3 was made safe): the chain shot as two
bursts after a Sword (so the Backcut's run is heard twice); the getting up 1.75 s after the fall
began, not 1.5 s after it landed; the marks' end 14.1 s after Break Armor's press (its status time
on the dummy); two Drills blocked, heard on the frame of his drawn blow, and the third landing on
him once the guard is let go (today's `hurt`); the Sword that beats the Master (its strike, then
today's `death`: a death blow's hit is not heard, `cues.rs` `struck`) and the Master's stagger
under Mighty Strike; the dummy's fall and rising after the Downcut. **The Backcut's and the Hook's
bites are not in today's dump**: a body is heard hit no oftener than 0.3 s (`cues.rs`
`HURT_GAP_SECS`), and the Backcut lands 250 to 300 ms after the Sword at 20 Hz (188 ms at 64 Hz),
the Hook 0.2 s after the Fists (the tester's run heard neither); the list keeps them and says so
(part 6, #20).

## 6. What it needs that does not exist

One line each for the architect, with the package of A1's plan it falls in (A1 10.2) and the
cheapest way to do without it. **No byte on the wire is needed for his kit**: every beat is told by
what the wire already carries (the stance and its `acting`, the zone's words of hits with their
`absorbed`, `GuardBroken`, the status bits, the gun's projectile).

| # | What | Kind | Package | Without it |
|---|---|---|---|---|
| 1 | **The reach crescent made the blow's own** (2.2): today's slash with the recipe's sweep direction (a0 -> a1), the band's height along the arc (h0 -> h1; Mighty Strike's whole arc falling `in`), its thickness by weight, its pointed ends, its flat floor ribbon | a primitive's arguments | P8 | today's slash for every blow: right to left at one height; the chain reads as one cut three times |
| 2 | **The ribbon on the blade** (2.2): the blade's `BASE` and `TIP` at three earlier instants of the clip (five for a heavy blow), from the same pose the frame draws, no state kept | an animator query the effects ask | P8 (with P10's animator) | the crescent alone: where the blow lands is seen, the weapon's own speed is not |
| 3 | **His props' anchors from the pose**: `TIP`, `MID`, `BASE`, `BOSS`, `SHIELD`, `SHIELD_N`, `FIST_R`, `FIST_L`, `TOE_R`, `MUZZLE` (0.4; her kit's #4 for the staff's head and the palms, extended) | a thing the client knows but does not pass | P8 | 0.4's fallbacks in the body's yaw frame: the sparks of a block at the shield's rest, not where it is |
| 4 | **The standing front** (a blow whose row says `parryable = false`) and **the falling front** (Mighty Strike) (2.1, 2.6) | the telegraph's front, two forms | P9 | the flat front for every blow: "cannot be parried" said by nothing (AUDIT's broken rim is rejected, 0.7) |
| 5 | **The guard band** (2.6): r 24, z 0 -> 7, the guard's arc (+-75 deg) in parry's ink with its two end posts, turned with the guard's facing | a telegraph of a guard | P9 | where a guard is shut is not seen; Classic's guard turned with the camera unseen (BEFORE.md 7.8) |
| 6 | **A blow blocked and a guard broken, seen and heard** (2.6): on a word with `absorbed` over 0 on a guarding body the flash and sparks at `BOSS`, the shield's jolt, the striker's hold, the sound by damage kind; on `GuardBroken` the band shattering, `guard_broken`, the iron's clank; beats `blocked` (by damage kind) and `broken` in the sound sets | marks and cues; two beats in the table | P4, P6 | a block shows and sounds nothing (`cues.rs` `struck` hears no blow all blocked): the number's absence is the only sign |
| 7 | **The lane** (2.1): Illusion Slash's line on the floor from `SPAWN` along the aim, 24 u wide to 450 u, filling over the cast | a telegraph of a line | P9 | nothing on the floor before the wave leaves |
| 8 | **The wave and its ghosts** (1.8): Illusion Slash's projectile drawn in slash's ink | an effect recipe | P8 | today's amber bolt for a blade's wave |
| 9 | **Which wedges are drawn whole** (2.1): the own always; a foe's whole when the viewer is within twice its reach or its ring touches it; the rest as rim and front; at most six whole | a rule of the telegraphs | P9 | every wedge whole: eight fills on the floor at once in a fight of sixteen (7.2) |
| 10 | **The own blow held on the client's own contact test** at its drawn strike, the confirmation kept on the word (2.3) | a rule (a decision: the report's first) | P10 with P4 | the own striker held on the word, 90 to 133 ms late at 20 Hz: a hitch in his recovery; or not held at all |
| 11 | **The flinch by weight laid over any stance** (`over`, today the stagger's alone): `hit`, `hit_heavy`; `hit` from behind (2.4) | animator | P10 | a struck body plays nothing unless staggered |
| 12 | **The knockdown's fall and its getting up** (2.4): `fall` as DOWN's clip; `get_up` played from the frame DOWN ends at 2.5x, cut by any new stance but idle and run (an exit clip of a stance, or her kit's `after`) | animator, two `[[play]]` rows | P10, P13 | today's DOWN: on the back in a 90 ms fade, up again in 0.12 s |
| 13 | **"Heavy" and "a shove" computed by the client** (0.5): the row's `heavy`, or a wind-up of 250 ms or more; a knockback of 200 or more | a rule | P10, P11 (A1's "A: what heavy is") | IDENTITY 1.4's rule, which differs on four rows of the game (`timeline.txt`: the kick, the axe, `dagger_3`, `shadow_slash`) |
| 14 | **A sound line's delay** (`after_ms` on a line): Mighty Strike's front meeting the floor 0.10 s after its strike, the knockdown's thud 0.26 s after the fall began | a field in the table, a timer in the cues | the table (P5b's), P6 | both left out (played on time they would come before what they sound) |
| 15 | **The camera impulse** with his numbers (2.5): Mighty Strike 1.2 deg down, the Downcut 0.9 down and 0.5 left, a heavy blow taken 1.4 up and 0.8 away, a shove 0.6 up, a knockdown 2.5 up; the sum held to 3 deg | camera | P11 | none: the heavy blows felt only through the hold and the sound |
| 16 | **First Person's own motions** (4.1): the view model raised and brought down for Mighty Strike, dipped for the Kick; the eye eased 30 u down while knocked down; the own tracer from the drawn muzzle | view model, effects | P10, P8 | today's swing across the view for both; the eye at standing height while down; the tracer from `SPAWN`, 66 px off the drawn muzzle |
| 17 | **A shot's own reach**: the gunshot's gain 1/(1 + d/768) to 4,096 u, the reloads' 1/(1 + d/128) (1.13) | a field of a line, the mixer's gain by it | the table, P6 | the shot falls off as every cue does and is unheard past 2,048 u (64 m): a musketeer is heard no further than a sword |
| 18 | **The reloads' sounds at their times**: a list of timed lines from the RELOAD stance's start (the musket's five, the Carbine's three) | a beat of the table, a cue | the table, P6 | the reloads silent, as today |
| 19 | **P6's new cues for what his sets name**: `windup` (the heave), `open` (the guard raised), `refused` (the empty click), `mark` and `ends` (Weakened lands, Exposed ends, the getting up) | cues | P6 | those lines silent: the blows' strikes and hits are heard, nothing before or after them |
| 20 | **A blow's word heard on every struck body without today's 0.3 s gap** (`cues.rs` `HURT_GAP_SECS`, kept for pulses: a bleed's four a second) | a rule of the cues | P6 | the Backcut's bite unheard in a chain at its speed (250 to 300 ms after the Sword's at 20 Hz, 188 ms at 64 Hz), the Hook's always (0.2 s after the Fists): the tester heard neither (BEFORE.md 2: at exactly 6 ticks the f32 difference is under 0.3 for 64 % of tick values) |
| 21 | **The stagger cue at 0.6 when a hit on the same body is heard in that frame** (5.4, 7.3) | a rule of the cues | P6 | a heavy blow that staggers goes into the mixer's soft clip (0.81 to 0.90 in the mock) |
| 22 | **The status marks** of 1.15: Exposed, Weakened, Knocked Down, Staggered, Slowed | effects | P12 | the HUD's chips for the own body; nothing on anybody else |
| 23 | **The clips** (`clips.toml`): to key and bake `lunge`, `bash_drawn`, `punch_drawn`, `hit_heavy`, `shield_jolt`, `shot_kick`, `reload_musket`; from the libraries `backcut` (`Sword_Regular_B`), `round_cut` (`Sword_Regular_C`), `wave_cut` (`Sword_Regular_A`), `hook` (`Melee_Hook`), `fall` (`Hit_Knockback`), `get_up` (`LayToIdle`), `guard_broken` (`Idle_Shield_Break`); their `[[play]]` rows | clips to key and bake | P13 | today's clips: the Backcut cutting the Sword's way (0.7, 4), Break Armor the Sword's own clip, still wind-ups for the stab and the punch, no flinch, no fall |
| 24 | **His rows**: `hit_stop_ms` of the Downcut 40 -> 60 and of Mighty Strike 30 -> 60 (2.3); their `sound` keys (`sounds.toml`) and `fx` keys (`recipes.toml`) | content rows | P14 | every hold one tick in the town: light and heavy alike |
| 25 | **The reel tool** (5.3): presses at set times inside a burst (or a burst that lets the script go on); a wait for a stance to end; CLIENT.md 9.1's and BUILDING.md 902's example corrected to "Sparring Master" | the reel's tools, a document | P1 | each chain stage its own burst; the getting up caught in stills; an example that fails when copied |
| 26 | **The crowd capture's `down` state** with its exit clip (MODELS.md 9.1: idle to sit today, `main.rs`) | an option of the offline client | P13 | the getting up judged only in the reel's stills |
| 27 | **His eight patches** (3): `slash_swing`, `slash_hit`, `pierce_hit`, `shield_wood`, `shield_iron`, `gunshot`, `ram`, `crack` (52,162 bytes in 16 bits) | synthesiser | P7a | today's `swing` and `hit` for every blade, point and shield: no bite, no planks, a gunshot as a `launch` |

**Also needed, from her kit's part 6**, the same lines: #1 the inks in linear light; #5 `after` (the
follow-through of Illusion Slash's `wave_cut`; the getting up, if it is not an exit clip); #6 a voice
that can be stopped (the heave at the strike, Illusion Slash's whistle at its release, a Carbine shot
by the next); #7 a part's `start` (`ram`'s tap: 3.4 has the way without it); #8 the own cast heard
from its first tick (Illusion Slash's whistle); #11 the telegraphs; #13 the sound sets (built at
`8b7e400e`) and the effect recipes as content.

**Decisions that are no feature** (for the architect, with the report):

- **A blocked blow is a landed blow** (`zone.rs` `apply_damage`: the guard's mitigation, then the
  stagger and the statuses as for any hit): the Downcut knocks a Shield Wall's bearer down through
  his shield, Break Armor's marks go through it, stagger builds through it (guard mitigation does
  not reduce it), and the Shield Bash's 70 breaks every guard of threshold 70 or less, which is
  every body of CON 10 or less (40 + 3 x CON). The page draws what the zone does (2.6); whether it is
  what is wanted is not this page's to decide.
- **"Heavy"** (#13) replaces IDENTITY 1.4's rule; AUDIT.md's "pays twice" is the row's `heavy` flag,
  which none of his rows has (1.3, 1.7).
- **The documents to amend** once the above is decided: IDENTITY.md 1.4 (heavy), AUDIT.md (the
  Shield Bash's broken rim; the Downcut's and Mighty Strike's clips), CLIP-GAPS.md 13 and A1 5.5
  (`Hit_Knockback` is a fall), KITS.md 2's clip column (the Backcut, the Downcut, Break Armor), CLIENT.md
  9.1 and BUILDING.md 902 (the Master's name).

## 7. The check of this design

### 7.1 Colours, against the grounds and skies the client draws, and four visions

`colour_check.py identity_kit.toml > colour_check.txt` (her kit's method and functions): every
see-through layer at its named alpha, blended in linear light over the grounds measured on captures
(the yard's flagstones in sun and shade, the rings' cobbles and sand, the town's wall, roofs and sky,
the dungeon's floor and wall, the arena's boards, sand and sky) and, for what is drawn on a body, his
own shirt and red; under normal vision and protanopia, deuteranopia and tritanopia (Machado 2009),
CIEDE2000 (20 and over at a glance, 10 to 20 side by side, under 5 one colour):

| Layer | Weakest | Where | Reading |
|---|---|---|---|
| a wedge's rim, as its two tones (the better on each ground) | 21.4 slash, 22.3 pierce, 24.5 blunt | the town's sky, the rings' sand, the town's wall | **reads everywhere in every vision**: it carries the shape |
| a wedge's front (C 0.75) | 19.8 slash, 15.8 pierce, 13.2 blunt | deutan, the rings' sand | reads; at a glance on every other ground (on the flagstones 28.8 to 34.4) |
| the standing front (E / C) | 24.5 | the town's wall | reads everywhere |
| the fills (C 0.12; 0.26) | slash 4.4 and 8.7, pierce 3.4 and 6.9, blunt 2.7 and 5.4 | deutan, the rings' sand | **a tint**, as fills are meant to be: on the reel's flagstones 8.1 to 18.8 in normal vision; the rim and the front carry the shape. The kinds' M (the first draft) was weaker still: blunt's filled part 3.7 on the flagstones against C's 14.8, so the fills take C (2.1) |
| the crescent: its leading edge (C 0.95), with its dark foot (E 0.50) | 22.1 | tritan, the town's sky | reads at a glance against every sky and wall; the foot alone is weak (8.0 against the arena's sky), as a dark copy for light skies is |
| the ribbon on the blade (C 0.90) | 17.7 | deutan, his own shirt | reads; its dark copy 7.1 alone (the arena's sky) |
| the cut line with its dark copy | 19.1 | deutan, his shirt | reads, on a body as on the dummy |
| sparks, a block's flash (parry C) | 18.4 to 19.1 | deutan, his shirt | read |
| the pierce star; the thrust line | 15.0; 8.4 | deutan, his shirt; the rings' sand | the star reads; the line is a tint on sand and reads on stone (23.7) |
| the bash's wave: its front; its body | 15.1; 2.9 | deutan the sand; tritan the town's wall | the front carries it; the body is a haze |
| the guard band: its foot with its ends; its foot with its top | 20.9; 15.9 | the town's sky; the rings' sand | reads by its posts at a glance, its band side by side; its foot alone (E 0.75) vanishes on the roof tiles (2.4), as a dark foot on a dark-red roof must |
| Break Armor's crack (air E) | 14.8 | tritan, the yard's shade | reads |
| Exposed's two lines | 26.5 | the arena's sky | reads everywhere |
| Weakened's tendril, with its dark copy | 16.7 | deutan, the roof tiles | reads side by side; the tendril alone is 3.3 on the rings' sand, which is why it has the copy |
| Slowed's clods, dark under light | 23.4 | deutan, the arena's sand | reads everywhere; its trail (2.7) is a hint |
| Staggered's sparks | 17.7 | deutan, his shirt | reads |
| the musket's flash; its rays; its smoke | 18.7; 10.0; 3.1 | the rings' sand; the arena's sky | the flash reads; grey smoke on a grey sky is faint, as it is in the world |
| the lane's fill (slash C 0.22) | 7.5 | deutan, the rings' sand | a tint on sand, side by side on stone (16.8) |
| dust | 5.2 | protan, the rings' sand | a hint |

**His inks against each other** (main against main, the weakest vision): every pair that meets in
one beat is 11 or more apart, and each is also told by its shape. The closest: slash and parry 11.6
for a tritanope (the crescent and a block's sparks: a band and stars), pierce and parry 11.3, slash
and air 12.2 (Break Armor's crescent and its crack: the crack is the dark tone on the light band),
pierce and grass 12.5, pierce and powder 12.9, pierce and blunt 14.2, slash and pierce 15.9 for a
protanope. Grass and powder are 4.8 for a protanope; they never meet in a beat (Weakened is on the
struck body, the powder at a musket's muzzle).

What this check is not: a screen. It says the numbers do not forbid the design; the reel's frames
judge it (COMMON.md 4).

### 7.2 Triangles, the screen filled, and what reads at 10, 30 and 60 m

`fx_budget.py recipes.toml ../sorceress/fx_budget2.txt > fx_budget.txt` counts every recipe (66 beats)
and builds the busiest frame a fight of sixteen bodies could give his kit, four of them Soldiers:
his own Downcut's heavy wedge with the Sword's strike fading; three foes near with a Sword, Mighty
Strike and a Shield Bash in their wind-ups; a Mighty Strike, a Backcut and a Break Armor landing;
six hits (three slash, one heavy, one blunt, one pierce); two Shield Walls held, one blocking, one
breaking; an Illusion Slash's lane and wave; a musket shot and two Carbine shots; ten marks; three
foes' wedges not near and two allies'; the twelve others' blows as today:

| | Triangles | Vertices | Bytes uploaded |
|---|---|---|---|
| today's drawing of the sixteen bodies (aspect rings, shadows, side rings) | 3,960 | | |
| the twelve others' blows as today (2 wedges, 3 slashes) | 596 | | |
| **his kit's effects** | **1,872** (29 % of the frame) | | |
| **the frame** | **6,428** | 19,284 | 539,952 |
| the frame with four Sorceresses at her kit's busiest beside them | 8,358 | 25,074 | 702,072 |

The effects buffer starts at 6,144 vertices and doubles when outgrown (render.rs): 24,576 for his
frame, 49,152 for the two kits' (one growth more, once). His largest effects: Mighty Strike's strike
(108), the Downcut's strike (136), the Backcut's (132), the Sword's (108), a foe's Backcut wedge
(141); eight foes' Sword wedges near at once would be 920 triangles whole, 824 with the cap of six
whole (2.1). Beyond 1,200 u (no teeth, ribbons or sparks) a foe's Sword wedge is 100 triangles, a
Mighty Strike 88, a slash hit 8.

**The screen filled** (fill is what the effects' line pays first, AP2): each layer's area times the
pixels a unit is at its distance, squared, times the sine of the angle a floor layer is seen at;
overlap counted, so an upper bound. An onlooker 10 m away sees each of his beats cover at most 2.6 %
of the frame (Illusion Slash's lane; Mighty Strike's strike 1.7 %, a Sword's 1.2 %, a wedge 0.2 to
1.0 %); **from his own Action camera** the effects are about 150 u away and large: a wedge 2 to 7 %
of the frame, a blade's strike 5 to 9 % (Mighty Strike's 8.8 %), Illusion Slash's lane 2.0 % for its
two fills (integrated along its 450 u; the table's figure, all of it at 150 u, is 17 %). The busiest frame's kit covers at most 24.6 % of the frame, 13.4 % of it his own Downcut wedge
and Sword strike seen from his shoulder. **Not measured**: what any of it costs on a GPU. That is the
effects bench's (A1 P2, `--crowd-fx`, the `[look] max_fx_draw_ms` line of 1.5 ms; 48 bodies cost
0.84 ms today), on the software GPU, where the own wedge's blended fill near the camera is the
thing to watch.

**What reads** (`telegraph_check.py > telegraph_check.txt`, her kit's cameras: a feature reads at 4
px, a band at 3):

| Seen by | The rim | Teeth / dashes | The flat front | The standing front | The crescent | The guard band |
|---|---|---|---|---|---|---|
| himself, Action | 28 to 56 px | 25 to 226 px | 4.8 to 8.3 px wide | 44 to 52 | 37 to 44 | 32 to 42 (posts 55 to 73) |
| himself, Classic (20 / 40 deg) | 14 to 23; 11 to 16 | 23 to 87 | 4.4 to 6.6 | 19.3; 13.6 | 18.6 to 22.2; 14.9 to 18.2 | 13.6 to 14.2; 9.4 (posts 16 to 25) |
| himself, First Person | 66 to 154 | large | 16 to 34 | below the frame at level | 95 to 106 | (no guard) |
| the body in his wedge (50 u in front, looking back) | 40 to 57 | 58 to 302 | 19 to 24.5 | 49 to 50 | | |
| an onlooker at 10 m | 12.8 to 23.8 | 7.0 to 79.8 | 1.4 to 6.9 | 16.1 to 17.4 | 16.1 to 19.5 | 11.3 to 12.0 (posts 19 to 21) |
| at 30 m | 5.2 to 8.5 | 5.5 to 28 across the view (1 where an edge points at the eye) | 0.2 to 2.6 | 6.6 to 6.8 | 6.6 to 7.0 | 4.6 to 4.7 (posts 8) |
| at 60 m (beyond 1,200 u: no teeth) | 2.8 to 4.3 | | 0 to 1.4 | 3.5 | 3.5 to 3.6 | 2.4 to 2.5 (posts 4.2) |

So: everything reads from his own three cameras (Classic's smallest is the guard band at 40 deg,
9.4 px; in First Person the Sword's wedge's corners are below the frame with the eye level, 42 deg
down, and in it at 10 deg down) and for the body his blow can reach (its front 19 to 24 px wide).
At 10 m everything reads but the flat front seen along the blow's line (1.4 px from in front of
him): from there the rim and the crescent say the blow (14 to 24 px), and the standing front of
an unparryable one stands 17 px. At 30 m the side reads (teeth on the edges across the view) and the
blow's moment by its crescent; the flat front is gone, which matters to nobody out of reach. At 60 m
a light blow's rim is a smudge (2.8 px) and a heavy one's a line (4.3), the crescent and the
flashes say the fight: a Soldier's fight reads from afar as crescents, not wedges.

### 7.3 Sounds, against 32 voices and 8 cues a frame

`voices.py > voices.txt` models twenty seconds of sixteen bodies within hearing, four of them
Soldiers using his kit with these sound sets (three in Action chaining, bashing, guarding, and one
musketeer in First Person firing and reloading), twelve others fighting with today's patches,
everybody's steps, every hit heard on its struck body; and the same fight with four Sorceresses (her
kit's model, copied) in place of four of the others; 200 runs each:

| | His kit | Both kits |
|---|---|---|
| cues started a second | 75 | 91 |
| voices playing at once | mean 8.2, 99th percentile 16.8, the most in any run 26 | mean 12.0, 99th percentile 23.1, the most 39 |
| time with more than 32 voices wanted (the quietest stolen) | 0.00 % (worst run 0.00 %) | 0.01 % (worst run 0.46 %) |
| cues wanted in one frame | at most 12; the cap of 8 drops 0.2 a run (worst 4) | at most 14; 2.7 a run (worst 13), the farthest |

His kit is lighter on the mixer than hers: a blow is two short cues (a whoosh and a bite, 0.05 to
0.2 s each), and his one long sound, the gunshot (0.40 s), comes once in 3 s from a musketeer. The
model hears every bite, an upper bound: today's 0.3 s gap per body (#20) drops some.

**What the mock showed that the model does not**: where layers stack in one frame, the sum passes
the mixer's soft clip (past 0.7): Mighty Strike's bite, thump and floor (0.74), the bash's hit with
a stagger (0.81), Mighty Strike staggering the Master (0.90), the gunshot at the own ear (0.80).
Today's `hit` and `stagger` stack the same way on every stagger. #21 brings a stagger heard with a
hit down to 0.6 (in `kit_wav.toml` already); whether the heavy bites' 0.9 comes down to 0.7 (-2.2
dB) is for the first listening of the WAV.

### 7.4 Bytes

`patch_budget.py > patch_budget.txt`, from `synth.rs` itself for today's and the port for the new:

| | 16 bits (natively) | Running | Floats (the browser) | Running |
|---|---|---|---|---|
| today's seventeen one-shots | 137,750 | 137,750 | 275,500 | 275,500 |
| the land's air (C3) in place of today's three loops | 475,948 | 613,698 | 951,896 | 1,227,396 |
| the Sorceress's nine | 92,434 | 706,132 | 184,868 | 1,412,264 |
| **the Soldier's eight** | **52,162** | **758,294** | **104,324** | **1,516,588** |

Natively 758,294 of the 2 MiB cap (36.2 %): 1,338,858 bytes are left for the six bodies after him
and everything else, 30.4 s of one-shot sound; in a browser, which keeps its own audio memory, the
same patches as floats are 72.3 % of 2 MiB. His share of what her kit left: 3.7 %. His sets in the
manifest: the six verbs' sets take 513 bytes (`8b7e400e`), so his eighteen should take about 1.5
KB of the bundle's line (`[content] max_bundle_bytes`: 1,242,436 of 1,441,792 before them, A1).

### 7.5 What was not checked

- **Nothing was built, run, seen or heard in the game.** The clips were posed by forward kinematics
  on his skeleton (`blade_fk.txt`, `library_tip.txt`), never looked at on a model, and the seven
  keyed clips are key tables with places to solve, not poses (`clips.toml`: `SOLVE`); the patches
  were rendered by a port and measured, never listened to; the effects exist as recipes; the
  telegraphs' readings are projections, not captures; the colour numbers are numbers.
- The effects' cost on any GPU (7.2); the frame rate of the stage under load (AP1: 94 a second at
  load 2, 85 at load 11 to 13), which moves every frame number of 5.2 by up to a tenth.
- The reel's scripts: written against CLIENT.md 9.1, the branch's `bag` ids, the screens' keys and
  AP1's proof script and the tester's Soldier run, not run themselves; the write times they rely
  on (5.3) are the tester's run's, on its machine and load; the Yard's rack lending SolFP the
  musket.
- Whether the Thrust and the Carbine can be put on his bar (techniques: KITS.md 1).
- The view model's numbers are computed from `avatars.rs` (`fp_check.txt`), not captured.
- The sound sets in the table's form were checked by this page's script against the rules of
  `sounds.rs`, not by `gm-tools content check`.
- The machine's load during this work was not measured: no game ran, only Python checks of a few
  seconds each.

## 8. Hand-over

### 8.1 For the coders

- **Where each number is**: the effects in `recipes.toml` (66 beats: every layer's primitive,
  anchor, size, ink, alpha, curve and triangles; `make_recipes.txt` sums them), the sounds in
  `sounds.toml` (the table's form, checked by `sounds_check.py`) with what the table cannot hold yet
  in `sound_sets.toml`, the clips and their `[[play]]` rows in `clips.toml`, the new patches in
  `patches.toml`, the expected dump in `kit_wav.toml`. The page says why; the files say how much.
- **The order that shows something soonest**: P8's crescent and ribbon with the props' anchors (#1 to
  #3: the chain alternates on screen), P9's wedge (fills in C, the standing and falling fronts, the
  guard band, the lane, who is drawn whole: #4, #5, #7, #9), P4 and P6's blocks and cues (#6, #19 to
  #21), P10's hold, flinch and fall (#10 to #12, #16), P11 (#15), P12 (#22), P13's clips (#23,
  #26), P14's rows (#24). The patches (P7a, #27) can go first: the table refuses his sets without
  them.
- **Traps this page fell into and got out of**, each a test worth writing: the blade never reaches
  the row's reach (draw the crescent at the reach, `sweep_check.txt`; test the wedge against
  `melee_hit_point` as `arc_check.py` does: a footprint that touches the wedge is caught, the far
  corners 4.5 u generous); `cut` sweeps the slash's way (the chain's clips must alternate: 1, 2, 3
  on `blade_fk.txt`'s bearings); every 30 and 40 ms hold is one tick at 20 Hz; the own word comes
  83 to 133 ms after the own strike; DOWN is drawn over STAGGER (`compute_anim`), and a status's
  time is the row's times the struck body's `status_duration` (the Master's knockdown 1.75 s), so
  nothing of another body's end is timed from the row.
- **Sound traps**: a gun's one-tick CAST plays today's rising `cast` unless its set has no `cast`
  line; a death blow's hit and a blow all blocked are not heard today (`cues.rs` `struck`); one body
  is heard hit no oftener than 0.3 s (#20); a hit and a stagger in one frame reach the soft clip
  (#21).
- **The reel**: run `reel.ui` (then `reel-classic.ui`, `reel-fps.ui`) on a stage slot with
  `--sound-dump` and `--sound-trace` (5.3), never with sound playing; read the dump against
  `kit_wav.toml` by the trace's rule and patch; the frames against 5.2's rows by `shotlist.txt`.
  The bodies are "Training Dummy" and "Sparring Master".
- **What was proposed, not decided**, and must not be built as if it were: the own hold on the
  client's contact test (#10), the heavy rule (#13), the two `hit_stop_ms` changes, the gun's own
  reach (#17), the stagger at 0.6 (#21). Each is one line of the report for the architect.

### 8.2 For the designer who bakes his clips

- **Solve on his body**: every keyed pose in `clips.toml` names its places in his feet frame (+X
  forward, +Y left, +Z up, units) and leaves the joint angles as `SOLVE`; solve them on
  `striker.gmm`'s own skeleton, start and end each clip on `idle_blade`'s own rotations, key the legs
  by IK, and check every frame for a blade or shield through the body (A5's lessons: a key worked
  out on a mannequin did not fit her body). The 0.12 s stance fade stays.
- **The seven to key**: `lunge` (the Thrust's draw-back and lunge), `bash_drawn` (the shield cocked
  back by the strike and driven after it), `punch_drawn` (the fist drawn to the chin), `hit_heavy`
  (0.42 s: chest and head thrown back, the arms out, a step back), `shield_jolt` (laid over the
  guard: the shield 3 u nearer his chest and tipped 8 deg back at 0.04 s, back by 0.20), `shot_kick`
  (the musket's recoil on a body in the third person), `reload_musket` (2.8 s, its strokes at the
  sound list's times: the pan at 0.05 s, the cartridge at 0.45, the ramrod at 0.95, 1.35 and 1.75,
  the lock at 2.50 and 2.58).
- **The seven from the libraries**, cut and marked as `clips.toml` says: `backcut`
  (`Sword_Regular_B` and its `_Rec`, strike 0.20, rest 0.30), `round_cut` (`Sword_Regular_C` from
  0.23 to 2.00, strike 0.37, rest 0.47), `wave_cut` (`Sword_Regular_A` and its `_Rec`, strike 0.25),
  `hook` (`Melee_Hook` and its `_Rec`, strike 0.23, rest 0.30), `fall` (`Hit_Knockback` from 0.07 to
  0.83), `get_up` (`LayToIdle` from 0.40 to 1.53, played at 2.5x), `guard_broken`
  (`Idle_Shield_Break`). `fall`'s last frame and `get_up`'s first are the same lying pose (the pelvis
  7.4 and 7.7 u behind the feet): keep them so.
- **The stretch**: each blow's wind-up and active parts are stretched to the row's times within x1/3
  to x3 (`blade_fk.txt` has every ability's factors); a clip whose strike mark moves changes them.
- **Judge on captures of his body** (MODELS.md 9.1's crowd capture, `--prop sword --off shield`),
  each against `blade_fk.txt`'s places for the existing clips and `library_tip.txt`'s for the
  library's (within about 2 u of each other where both exist).
