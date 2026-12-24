# Maps, clips and sound: a handover (2026-12-24)

For whoever takes over the maps, the skill animations and the sound. It holds what the people
who last worked there know and what cannot be read off the code quickly. The contracts stay
where they are and win over this page: `docs/BUILDING.md` "Maps", `docs/LOOK.md` 14 and 15,
`docs/CONTENT.md` 7, 14 and 15, `docs/MODELS.md` 9, `docs/SOUND.md`.
The last section is about models made by a generator on a graphics card, for whoever wants to
go on with that.

**State of main on the day.** The start-phase campaign has stopped working in these three
areas. Two pull requests were still landing when this was written; the text below describes
them as merged:

- 150: clip set version 3 (`[[play]] model = ...`), the clips `arms_folded`, `talk` and
  `akimbo`, the idle's arms at the sides, a sheath for lent companions, the Warden drawn and
  hit at 1.3.
- 168: the town's stalls, well, signposts, anvil, rack, fence and lanterns as scenery models.

The last change to a map is on main: the Antechamber's haze at 0.0012 with the dungeon
rebuilt, and the web gate's own budget for the town's first frame (pull request 175).

Nothing else is open in these files, and nothing new of the campaign depends on the town's
layout: its tests build their own scenes or find things by key.

---

## 1. Maps

### 1.1 From a generator to a built, lit, checked map

Everything goes through `gm-tools`; the pinned compilers are `tools/ericw-tools`, fetched by
`scripts/fetch-ericw-tools.sh`.

1. A generator is a Rust file in `crates/gm-tools/src/` (`town.rs` with `town/`, `dungeon.rs`,
   `arena.rs`, `title.rs`) using `mapgen.rs` (`Map`, `boxb`, `prop` with its `Collider`s,
   `Air`, `Bake`). Add a `map gen-<name>` subcommand in `main.rs` beside the others. One table
   at the top of each generator says which surface wears which tile (`surf` / `tex`); tiles
   are the names in `assets/textures/textures.toml`.
2. `gm-tools map gen-<name>` writes `assets/maps/src/<name>.map`.
3. `gm-tools map build assets/maps/src/<name>.map` runs qbsp, vis (`-threads 1`) and light
   (`-threads 1 -extra4 -soft -lit`), merges the crouched hull from a second (Hexen II)
   compile, and takes the textures' pixels out. Result: `assets/maps/built/<name>.bsp` and
   `.lit`. The town takes six minutes. A far bigger map takes far longer on one thread, and
   one thread is what makes the build reproducible.
4. `gm-tools map check assets/maps/built/<name>.bsp`, then `gm-tools budget check`.
5. Commit the generator, the `.map`, the `.bsp` and the `.lit` together. A zone and its
   clients must hold the same `.bsp` (the zone tells its hash).

A hand-made map (TrenchBroom, BUILDING.md "Looking at a map in TrenchBroom") skips steps 1
and 2 and has no `--check` in CI; everything else is the same.

### 1.2 What CI reproduces, and how it fails

`ci.yml`, job `assets`:

- `map gen-<name> --check` for each generated map: fails when the committed `.map` is not
  the generator's output (one was edited without the other).
- `map build` of every map into a scratch directory and `map same --light-drift` against the
  committed files: fails when the map was not rebuilt after a change, or was built with other
  tools or threads. A few light samples differ between machines; `--light-drift` forgives
  exactly that.
- `map check` on every built map, then `budget check`.

The loops in `ci.yml` name the maps: add a new one to both.

When two branches change a map, **whoever merges second rebuilds**: take main's sources, run
the generators, `map build` all maps. A debug `gm-tools art build` takes two minutes; the
town's bake six.

### 1.3 What a map must hold for the game to run on it

The table is BUILDING.md "The vocabulary"; the classes are in
`assets/maps/src/gamengine.fgd`. Point entities only: the game draws, traces and walks BSP
model 0, so a brush entity other than `func_group` and the `func_detail*` family compiles to
a model nothing reads, and `map check` refuses it.

- **A start**: `info_player_start` (offline play, bots, the crowd gates' anchor) and
  `gm_spawn` (`team`, `angle`; `first "1"` on the spawns of a new character's first arrival).
- **Creatures**: `gm_creature` with `creature` and `encounter` (`name#2` is a second post of
  trial `name`). The zone, `gm-ai` and the bots read them (`Bsp::creature_posts()`).
- **Places**: `gm_area`, a POINT with `origin`, `size "X Y Z"`, `key`, optionally
  `practice "1"` and `fog_density` / `fog_color`. The corner's label is the words key
  `place.<key>.name`.
- **Where to go**: `gm_goal` with `key` = a journey stage's key (`arrival`, `yard`, `gate`,
  `hall`, `antechamber`, `warden`, `rite`), `to:<zone>`, or a place of interest. The HUD's
  tracker and waypoint read these.
- **The market and the crafts**: `gm_stall_grid`; `gm_forge`; `gm_shrine`, `gm_campfire`;
  the rite's `gm_altar`; a weapon to try, `gm_rack` (`family`).
- **Ways out**: `gm_travel` (`to` = a zone's id, `radius`); signposts `gm_sign` (`text` = a
  words key). A door that locks is a `gm_prop` with `when "locked:<zone>"` and its twin with
  `when "open:<zone>"`; the client shows one of them by what the hub says.
- **The front screens**: `gm_camera` (`title`, `creation`) and `gm_stage` (`creation`), in
  the map `title`.
- **Fire and air**: `gm_flame` is a fire the client draws (its glow on the walls is a light
  entity beside it); the worldspawn's `gm_ambience` names the air's sound, up to two of
  `wind`, `murmur`, `drone` (SOUND.md).
- Every spawn, post, goal, altar, rack, travel, sign, stage, forge, shrine, campfire and
  stall grid must be walkable from the first spawn on the nav grid: `map check` floods it.
  Stairs run at least twice their rise. A prop is drawn only: what makes it solid and what
  shadows the ground are brushes (`Map::prop`, BUILDING.md "Props").

### 1.4 What a new town changes outside the map

The journey of a new character is data that names today's places. A map with another start
zone and another town changes these with it, in the same pull request or the next:

- `assets/content/journey.toml` (the stages, in order, what each opens and pays) and
  `assets/content/trials.toml` (each stage's `encounter`: `yard`, `gate`, `hall`,
  `antechamber`, `warden`). The Yard's trial is three posts of one encounter (`yard`,
  `yard#2`, `yard#3`) of the creature `yard_master`; the first stage is a blow on a `dummy`.
- The words: `place.<key>.name` for every `gm_area`, the stages' sentences (`stage.*`), the
  signposts' texts, in `assets/words/en.toml` (`docs/WORDS.md`).
- The play stack's script places its own people by coordinates
  (`scripts/dev/play.sh`: the sellers, the keeper, the sparring owners, the walkers).
- The bots walk the town (`crates/gm-bot/src/stroll.rs`, `brain.rs`) and the newcomer bot
  plays the journey (`gm-bot --behaviour yard` and `journey`); they find posts and goals by key, but their
  walks were tuned on today's streets.
- **Gates and scripts that name coordinates or walk today's maps, and will be red on a new
  one until they are re-recorded**: `scripts/dev/journey/*.ui` and `journey.conf`,
  `scripts/check-items.sh`, `check-look.sh`, `check-party.sh`, `check-smithy.sh`,
  `check-sound.sh`, `check-journey.sh`, `check-web.sh` (the town's entry),
  `scripts/creation-steps.sh`; the tests `crates/gm-server/tests/{items,journey,party}.rs`
  and `crates/gm-ai/tests/maps.rs`. The nightly lane (`gates.yml`) runs the scripts; the
  fast lane runs the tests.

The dungeon, the arena and the title scene are maps of their own (`dungeon`, `arena`,
`title`) and are untouched by a new town.

### 1.5 Budgets a big outdoor map hits first

`budgets.toml` `[art]`, printed by `gm-tools budget check`:

- **`max_map_bytes` 1,572,864** for the `.bsp` and `.lit` of one zone. The town is 1,286,680
  already. A huge map will not fit: this number, or the map's size, is a decision to take
  before the map is built. Lightmaps must also fit one 2048x2048 atlas at 16 units a luxel
  (`map check` says when they do not).
- **The phone's world share** (`max_world_bytes_phone`, 6 MiB): about a quarter of a megabyte
  left. Every new tile costs it 43,696 bytes, every map its whole size.
- **32 textures a zone** (one array); the pack holds at most 48 tiles (34 today). A forest
  needs tiles that do not exist (bark, leaves, earth paths): each is a row in
  `scripts/art/textures.py` (1.7).
- **`max_software_frame_ms_720p` 40** for a zone without bodies on the software GPU, and the
  nightly web gate on SwiftShader: long open views cost there. Nothing culls by distance but
  the PVS; an open forest has no walls to cut the view, so everything is drawn.
- The far plane is 8,192 units (`render.rs` `FAR`), the near 4.

### 1.6 What the renderer assumes today

- The air is the worldspawn's (`gm_sky_zenith` / `gm_sky_horizon`, `_sunlight*`,
  `gm_sun_color`, `gm_fog_density` / `gm_fog_color`): one sky gradient, one sun, one fog a
  map; no time of day, no clouds. Under a sky keep the fog thin and a notch darker than the
  horizon (the town: 0.00006); a pale fog lifts every far shadow. A forest's green dusk is
  these keys.
- A room's own fog is a `gm_area` box the eye is in; the first that holds it wins; it eases
  over a quarter of a second. It is a box, so it suits rooms, not glades.
- Sky is any face textured `sky*`: the compiler lets sunlight through it and the client
  draws the gradient there. An outdoor map is still a sealed box with a sky lid and sky
  walls; a leak fails qbsp.
- Trees and anything with leaves are scenery models (`gm_prop`, `assets/scenery/`,
  CONTENT.md 14), not brushes: there is no alpha-tested world texture.
- Bodies are lit by the lightmap sample under their feet plus the map's sun direction;
  shadows under bodies are discs traced onto the ground. Nothing casts a moving shadow.
- The tiles' array is one size for a whole map (512, or 256 on a phone or a CPU adapter).
  In a browser the tiles stream in behind the first frames (WEB.md 4.1).
- CPU adapters draw the air by vertex and get plain air (LOOK.md 14.6).

### 1.7 Things paid for once

- **A new tile**: add a row to `TILES` in `scripts/art/textures.py`; `scripts/art/build.py
  textures [NAME]` (needs `GM_ART_CACHE`); `gm-tools wad make`; `gm-tools art build`; add the
  file to its row in `assets/content/LICENSES.md` ("The world's tiles": `art check` fails
  without the credit); rebuild every map that wears it. A changed span changes the stand-in's
  size: `map check` then fails old maps ("the tile's span is N: rebuild").
- **Pixels are stripped after light** (`mapbuild::strip_textures`), not by `qbsp -notex`:
  light needs them for bounce colour. `test_room` keeps its pixels (`"gm_embed_textures"
  "1"`) and is the one map drawn through the palette at 64 a side. That is on purpose: it
  keeps `check-perf.sh` and the `gm-bsp` fixture test still.
- **A map's own pixels win over the pack** (`world::surface`). It looks wrong and is right.
- **`render.rs`**: `globals.wgsl` is prepended to three shaders; the Rust `Globals` is 240
  bytes and a test pins it. Bit 31 of a world vertex's layer is the sky flag. Sky colours are
  stored as square roots and blended so (linear blending went mauve). The world shader has
  two entry-point pairs (`vs_main` / `fs_main`, `vs_plain` / `fs_plain`).
- **Shadows** are effect triangles spliced to the front of the frame's effects, so they draw
  under the others. When they seem missing they are usually too faint: measure pixels first.
- **The arena** still names its old texture names through aliases; `sand` and `cloth_blue`
  are in the pack for it.
- **Pictures without a server**: `gm-client --offline --headless --size 1920x1080 --bench 2
  --map M --start X,Y,Z,YAW --screenshot F.ppm` (`--bench 2` keeps the yaw). Headless cannot
  pitch the camera, shows no own body and no fires; `--crowd N` stands at the map's
  `info_player_start`, not at `--start`. For the raised camera use a stage
  (`scripts/dev/stage.sh run`, BUILDING.md). Judge pictures at native pixels: a small sheet
  hides shadows and tiling.

### 1.8 Scenery: what exists for a map to place

`assets/scenery/` and CONTENT.md 14. A piece is a row of `assets/scenery/scenery.toml`, built
by `scripts/art/scenery.py`, placed by a generator as a `gm_prop` (or `Map::prop` with its
colliders). Besides the town's and the dungeon's own pieces there are six that stand in no
map yet and were made for the next one to place: `bread_basket`, `fish_crate`, `cloth_bolts`,
`pots`, `cheese` and `bell` (generated from concept pictures: section 4 and CONTENT.md 7.8; a good's front
is +X, towards the buyer; their backs are guesses, so stand them front to the buyer). Pieces
marked `detail` are never fetched by a phone and cost its share nothing.

### 1.9 Numbers nobody has yet

- The software town's frame on the tiled maps with scenery, on a quiet machine, against the
  40 ms: `gm-client --offline --headless --software --size 1280x720 --bench 60 --map
  assets/maps/built/town.bsp`, the median of several runs.
- Peak memory of the software town with decoded tiles (218.7 MB was measured before the
  scenery) against the lane's 209,715,200, which that job reads on the arena, not the town.
- WebGL2 on a software adapter with props.

---

## 2. Clips: how bodies move

### 2.1 The pipeline, as a recipe

`scripts/art/` and its tables; CONTENT.md 7 is the contract. The sources are CC0 archives
that are **not in the repository**: `scripts/art/sources.toml` names each with its hash, and
the scripts read them from the directory in `GM_ART_CACHE`. The Fantasy outfits archive sits
behind an itch.io page and has to be put into the cache by hand. Blender runs in Docker
(`scripts/art/blender.sh`) and sees only the cache and the work directory.

```
export GM_ART_CACHE=<the archives> GM_ART_WORK=<a scratch directory>
python3 scripts/art/build.py people KEY --look --no-fetch --jobs 1   # pictures only, in $GM_ART_WORK/KEY/look_*.png
python3 scripts/art/build.py people KEY --no-fetch --jobs 1          # the model (and, for a body, its armour cuts)
python3 scripts/art/build.py people --verify                          # every row rebuilds byte for byte
python3 scripts/art/build.py props KEY                                # a prop
python3 scripts/art/clips.py KEY ...                                  # clips of anims.toml -> assets/content/anims/KEY.gmk
python3 scripts/art/licenses.py && python3 scripts/art/build.py check # LICENSES.md, then the tables against the repository
gm-tools content build && gm-tools content check --built assets/built/content
gm-tools budget check                                                 # must end "0 over budget"
```

- `assets/content/anims.toml` is the whole table of clips; its header explains every field.
  MODELS.md 9.1 has the judgement of each clip.
- A change to content changes the bundle: bump `assets/content/VERSION` and rebuild it
  (CONTENT.md 5). The bundle must be rebuilt by a `gm-tools` of that very tree whenever
  `gm-content`, `gm-tools`, `gm-model` or `gm-ingest` changed. A dev build of `gm-tools`
  makes the same bytes as a release build.
- A person is a row of `scripts/art/people.toml`; who wears a model is `avatars.toml`
  (`[[avatar]]` a frame and body, `[[look]]` a trader's), `creatures.toml` and
  `builds.toml` (`model =`). A prop's fit in a hand is `items.toml`
  `fit = { move, turn, scale }`; the turn is applied X, then Y, then Z. Look at it with
  `gm-tools content look KEY [--clip aim] --out x.png`.
- `crates/gm-core/src/sim/test_content.rs` mirrors the shipped creatures and abilities field
  by field and a `gm-content` test compares them: change both or CI fails. `gm-ai`'s dungeon
  tests fight that fixture, so a boss's scale or a reach changes their times.

### 2.2 What each state plays, and what is missing

States with rows: idle (with the blade, heavy, spear and gun holds, and the looks' own), run
(walk, jog and sprint blended by speed), air, blow (per hold), cast, guard and parry (per
hold and shield), stagger (over the procedural), use, dead.

**Still procedural** (never the bind pose; a test holds that every body and state resolves
to a clip or a procedure): dash, charge, leap, knockdown and lying down, reload, command,
sit, strafing and backwards legs.

**Missing from the free library** (MODELS.md 9.1 "Still procedural"): a hammer blow at an
anvil, hands on a counter, a seat, a lean, a second and third "talking", a bow's draw (keyed
by hand today), strafes.

A skill has no clip of its own: an ability plays its state's clip for the weapon's hold
(a blow, a cast, a guard), and its look in the air is the effect code (`crates/gm-client/src/fx.rs`).
A clip per skill would be new rows in `anims.toml` keyed by ability, and the choice in
`gm-model/src/anim.rs`.

### 2.3 What is still wrong, body by body

| Who | Still wrong |
|---|---|
| Soldier, Brute, Veteran | nothing known but the Veteran's crossbow in first person (unchecked) |
| Huntress | the bow is carried in the right hand with no string hand; no arrow is drawn on a shot |
| Sorceress | the staff's orb is the pack's bright green; her mantle clips the staff on her back |
| Elder | the book in a guard is held up beside the shoulder, not before her |
| Whelp | an adult's mesh scaled (the Teen base is in the paid tier) |
| Thief | one dagger; the second belt is empty |
| Smith | stands with his back to his anvil (the map's post) and has no hammer blow |
| Keeper and the four sellers | three idles between five; `talk` loops in 3 s |
| Lent Mender and Frostweaver | no look of their own: they wear a body's |
| Shield-bearer, cutthroat, venomer | fine at fighting distance; identical to each other in a pack |
| Warden | black iron before a black dais in a dark room: his size reads beside somebody and in daylight, not alone from his door. A light on his post or lighter tints on his row |

A body that falls stays on the ground until its encounter's creatures stand again (600 s at
the Gate): the client draws it for as long. A sink and fade after some seconds would be in
`crates/gm-client/src/avatars.rs` and the snapshot's dead stance.

### 2.4 Budgets

`gm-tools budget check`: the characters' share is the heaviest 14 bodies, the heaviest
wardrobe, the props and the clips. On a phone about 235 KB of 5,242,880 are left; on a
desktop 6.14 of 8 MiB are used. A portrait is baked into every interface atlas for every
look, which is why `[[look]]` rows get none.

### 2.5 Paid packs that would help (all CC0, from the kits' maker)

- Universal Base Characters, Source tier: the Teen base (the Whelp), regular bodies, twenty
  hairstyles. Rows change by one line.
- Modular Character Outfits, Fantasy, Source tier: knight, noble and wizard outfits in three
  colourways (the Warden's and the Ironclad's plate from one kit, robes for the casters).
- Universal Animation Library, Pro: strafes and more idles.

---

## 3. Sound

The campaign did not touch it. `docs/SOUND.md` is the contract and is current.

- Every sound is synthesized at start from a patch written in code
  (`crates/gm-client/src/sound/synth.rs`; the cues in `cues.rs`): no sound file is shipped,
  nothing is on the wire, a sound is inferred by the client from what it draws. Natively a
  small mixer over `cpal` (`mixer.rs`, `device.rs`); in a browser the page's own Web Audio
  nodes (`web.rs`).
- The limits are in SOUND.md 1: 22,050 Hz, about twenty patches, thirty-two voices, and a
  budget measured in kilobytes of the browser build.
- The gate is `scripts/check-sound.sh` (the nightly lane's "sound in the browser"), which
  proves sound on a machine with no sound device.
- A map chooses its air's sound in its worldspawn (`gm_ambience`: up to two of `wind`,
  `murmur`, `drone`, or none); a new map with a forest will want patches that do not exist.
- There is no music and no music system. The owner's plan is music generated elsewhere and
  added at a later stage; the "no asset bytes" principle of SOUND.md 1 is the first thing
  that plan changes.
- The interface plays no sound of its own yet: the new notices, cards and windows are silent.

---

## 4. Generated models: what a GTX 1060 managed, and how to pick it up

An experiment of the campaign's last day: can a generator fill what the free kits lack? The
reference is `docs/CONTENT.md` 7.8 (the chain and every licence in it, the table of pieces,
what the Blender step does, every measurement). This section is the short of it for whoever
wants to go on.

### 4.1 The process

1. **A concept picture**, 512 pixels, of one thing on a plain ground. `scripts/art/gen3d/concept.py`
   asks an image model for it from a row's words (`motif`) and `seed`; a hand-made picture at
   the same path does as well.
2. **A raw mesh** from that one picture, on a GPU: TripoSR (MIT, code and weights), run on the
   machine with the card by `generate.sh`. Twenty-five to 235 thousand triangles with a colour
   at every vertex, lit as the picture was, its unseen side guessed.
3. **The kit's standard**, in Blender (`finish.py`): crumbs off, the colours flattened to a
   palette, the unseen side painted from its mirror image, the piece stood level, cut down to
   the row's triangles (590 to 1,400), unwrapped and painted. No GPU needed.
4. **Into the game** by its kind's ordinary pipeline: a plate on a body (`people.toml`), a prop
   in a hand (`props.toml`), a thing that stands in a map (`scenery.toml`). CONTENT.md 7.8.5.

Every input is committed (`scripts/art/gen3d/pieces.toml`, the pictures in `concepts/`); the
raw meshes are not (megabytes, and not the same twice on two machines), so a generated model
is committed as made and is remade only to change it.

### 4.2 What it made, and how it held

Judged in the game's own renderer at 1920x1080 beside the kit piece of its kind, near and at
twenty metres, by the builder and the campaign's director; nobody else has looked.

| Piece | Where it is | How it holds |
|---|---|---|
| Shoulder plates (a pair, 788 triangles) | on the Ironclad, the shield-bearer (darkened), the Warden (wider) | Reads as plate near and far; rounder than the kit's flat wedges |
| Thorn staff (886) | the venomers' hands | Holds; its paint is softer than the kit's flat colours |
| Maul (886) | the Warden's hands | The weakest that shipped: massive, dark and lumpy. It had to be narrowed: as generated the head hid his face |
| Bread basket, fish crate, cloth bolts, pots, cheese (984 to 1,378) | in no map: made for the next one's market | Hold from the front, on a stall's counter and beside the kit barrel |
| Bell (1,180) | in no map | Holds standing on the ground; not judged hung |
| Breastplate (590) | not shipped | Failed: a rigid plate on the chest stands off the coat like a paunch and cannot bend with the spine |

**Good for** rigid things seen from one side or held in a hand: goods, props, weapons, a plate
that sits on a body. **Not good for** anything that must fit round a body; anything thin (a
generator fattens a shaft and would close a cage or a chain); anything seen from behind (the
far side of every piece is a guess, so a good stands with its front to the buyer); and
close-ups under about two metres, where the paint is blotchy and the shapes lumpier than the
kit's planes.

### 4.3 What it cost on the GTX 1060 (6 GB)

- A piece: 2.2 to 3.0 s for the model and 4.3 to 6.4 s for the mesh. Eight pieces in one run:
  78 s on the clock. Loading the model: 14 to 22 s (164 s the first time, with the 1.68 GB of
  weights).
- Memory: 3,050 MiB reserved at the peak, in 32-bit floats. It ran beside a desktop in use.
- A concept picture: 11 to 22 s. The Blender step: 30 to 60 s a piece.
- The same picture gave the same raw mesh on that card every time it was asked.

The card was never what held it up. The time goes into looking at the result and changing the
row: a tilt, a girth, the number of colours, how the back is painted.

### 4.4 To pick it up on another machine

Needs: an NVIDIA card with 4 GB free that can be reached by `ssh` from where the repository
is; Docker for the pipelines' Blender (`scripts/art/blender.sh`, as every art step);
`GM_ART_WORK` (a scratch directory); for the pictures a Google AI Studio key
(`$GEMINI_API_KEY`, else `~/google-ai-studio-api-key`) with Pillow and numpy.

```sh
scripts/art/gen3d/setup.sh user@host                 # once. Everything goes under ~/gm-ai there (8 GB): no sudo, nothing system-wide
$EDITOR scripts/art/gen3d/pieces.toml                # a [[piece]] row: key, kind, motif, seed, triangles, colours, height
scripts/art/gen3d/concept.py KEY                     # the picture -> scripts/art/gen3d/concepts/KEY.png
GM_GEN3D_HOST=user@host GM_ART_WORK=DIR scripts/art/gen3d/generate.sh KEY     # the raw mesh -> DIR/raw/KEY.ply
GM_ART_WORK=DIR scripts/art/gen3d/finish.py KEY      # the finished piece, and DIR/KEY_look_front.png, _back.png to judge it by
```

Then look at the two pictures (the raw mesh, its flattened colours and the finished piece side
by side), change the row and run `finish.py` again until it holds: that loop needs no GPU.
After that the kind's own steps (CONTENT.md 7.8.5), `scripts/art/licenses.py`,
`gm-tools content build` with a bumped `assets/content/VERSION`, `gm-tools art build` for
scenery, `gm-tools budget check`.

- `setup.sh` installs a Python and a torch of its own (2.4.1 for CUDA 12.1, the last line of
  builds that still knows a GTX 10-series card) and TripoSR at a pinned commit. Two of
  TripoSR's dependencies are replaced on purpose by small stand-ins in `pc/shim/`: `rembg`
  (its default model is not free for commercial use) and `torchmcubes`.
- `generate.sh` runs the job through `pc/gpu-job.sh`, which waits while the card is more than
  40 % busy or has less than 4 GB free, holds a lock (`GM_GPU_LOCK`, by default
  `~/gm-reference/gpu.lock`) and runs at the lowest priority: written for a card that is
  somebody's desktop.
- Options go to the generator through `GM_GEN3D_ARGS` (`--resolution`, `--chunk`, `--half`:
  `pc/gen.py`).
- What a piece costs: a scenery piece 50 to 60 KB and a prop about 43 KB as fetched. Goods are
  `detail` and no phone fetches them; anything else counts against the phone's shares, which
  are nearly full (1.5, 2.4).

### 4.5 A GTX 1070 Ti with 8 GB: what it changes and what it does not

It runs this set-up as it is: the same generation of card, the same torch build.

**What it does not change.** Neither speed nor memory was the limit: a piece took seven to
nine seconds and three of the 1060's six gigabytes. The faults in 4.2 are the method's, not
the card's: one picture in, so the far side is a guess; a rigid mesh, so nothing that wraps a
body; a photograph's shading, so paint that has to be flattened afterwards. The same generator
on a faster card gives the same pieces sooner.

**What it opens**, untried:

- **TripoSG** (MIT, code and weights): its authors state 8 GB or more, which an 8 GB card just
  meets and a 6 GB card does not. It makes geometry only, no colour, so the paint would have to
  come from somewhere else: the concept picture projected onto it, or a brush.

**Worth trying on either card**, untried:

- **A finer grid.** The raw mesh carries its colour at its vertices, and the finished piece is
  painted from it; the grid was 256 a side. A finer one
  (`GM_GEN3D_ARGS="--resolution 384"`) is the first thing to try against the blotchy paint. Its
  cost grows with the cube of the number, in time rather than in the card's memory: the grid
  is sampled in chunks and the mesh is cut on the processor.

**What stays closed.** The generators that are plainly better were ruled out before any card
was asked, by the rule that code and weights must both allow commercial use without a
condition the project cannot meet (the table with each licence is CONTENT.md 7.8.1):

- InstantMesh: needs weights that are non-commercial; 16 GB and more.
- TRELLIS and TRELLIS.2: their export goes through non-commercial renderers; 16 and 24 GB.
- Hunyuan3D: its licence does not apply in the European Union.
- Stable Fast 3D and SPAR3D: by their stated 6 to 10 GB they would fit an 8 GB card, and
  they make a textured, unwrapped mesh, which is what this method lacks most. Their licence is
  free only under a revenue of one million dollars. That is the one of the four where the bar is a decision of the
  project's owner and not a wall.

### 4.6 Traps that each cost time

- The generator stands a thing as it was pictured: a picture taken from above gives a model
  tipped 17 to 38 degrees towards the viewer. `finish.py` levels scenery by itself; a basket's
  round foot and a hanging bell fool it and need the row's `tilt`.
- A shaft comes out fat (`girth`). A prop used by an ability has no `fit`, so its lean in the
  hand is in the mesh (`hold`).
- The unseen side comes out dark as well as guessed (`back`: `auto` or `mirror`).
- The colours are a photograph's: the palette and `vivid` flatten them; too few `colours`
  loses a checked cloth, too many keeps the blotches.
- `finish.py` prints only at its end. `gm-tools content build` and `content look` take minutes
  on a loaded machine: capture nothing while one runs, the client reads a half-written bundle.
- A scenery piece must be `detail` unless a phone is to pay for it.
