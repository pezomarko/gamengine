# Maps, clips and sound: a handover (2026-12-24)

For whoever takes over the maps, the skill animations and the sound. It holds what the people
who last worked there know and what cannot be read off the code quickly. The contracts stay
where they are and win over this page: `docs/BUILDING.md` "Maps", `docs/LOOK.md` 14 and 15,
`docs/CONTENT.md` 7, 14 and 15, `docs/MODELS.md` 9, `docs/SOUND.md`.
The last section is about models made by a generator on a graphics card, for whoever wants to
go on with that.

**State of main on the day.** The start-phase campaign has stopped working in these three
areas, and nothing of it is open in their files. The last changes are on main: clip set version
3 with the town's standing poses, weapons sheathed out of a fight, a shield that stays on the
arm, and the Warden drawn and hit at 1.3 (pull request 150); the town's well, signposts,
lanterns, anvil, rack and fence as scenery models, with its stalls drawn as the pack's `stall`
and `stall_cart` (168); the Antechamber's haze at 0.0012 with the dungeon rebuilt (175).

Nothing new of the campaign depends on the town's layout: its tests build their own scenes or
find things by key.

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
- **Doors and chests** (since 2026-12-26, START.md 5, "Doors"; BUILDING.md "The vocabulary"): a map
  whose rooms are fought in order places a `gm_fixture` door in the way out of each and a chest in
  each (its `encounter` the room's fight, its `opens` the door). Then nobody is held by a box of his
  own, and the rest of this point is asked only of what stays true of a room: its creature posts
  and its shrine inside it, no overlap. `gm-tools content check` says what a map's fixtures lack.
- **The rooms of the journey** (since 2026-12-24, START.md 5, "In order"): an area whose `key` is a
  fought stage's (`gate`, `hall`, `antechamber`, `warden`), and the one the goal `rite` stands in,
  is that stage's room. To a character who may not enter yet the box is a wall, so it must close
  every way into the room (from wall to wall, floor to ceiling), begin where the room begins, hold
  the room's creature posts and, where the stage asks for the wash (the Antechamber), a shrine, and
  overlap no other stage's room. Several areas of one key are one room. The creatures of a cleared
  room come back early for who needs them and stands inside it. They fight inside it and turn at its
  mouth (since 2026-12-25, COMPANIONS.md 9.4), so leave them ground to fight on. `crates/gm-ai/tests/maps.rs`
  (`the_journey_s_rooms_can_be_shut`) says what is missing.
- **Where to go**: `gm_goal` with `key` = a journey stage's key (`arrival`, `yard`, `gate`,
  `hall`, `antechamber`, `warden`, `rite`), `to:<zone>`, or a place of interest. The HUD's
  tracker and waypoint read these.
- **The market and the crafts**: `gm_stall_grid`; `gm_forge`; `gm_shrine`, `gm_campfire`;
  the rite's `gm_altar`; a weapon to try, `gm_rack` (`family`).
- **Ways out**: `gm_travel` (`to` = a zone's id, `radius`) is a door: `E` within its radius goes
  through. A map without one still has a door where its goal `to:<zone>` stands (3 m round it: the
  Dungeon's stairs), so put that goal where the way out can be seen. Signposts `gm_sign` (`text` = a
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
  2026-12-27 (G21): a headless frame draws the map's fires since then, as the windowed client
  does (`fx::fire`, LOOK.md 13.16); earlier headless pictures show none.

### 1.8 Scenery: from a model to a placed prop, and what exists

The repository's own account is `docs/CONTENT.md` 14 (the pack), `docs/LOOK.md` 16 and 17 (the
drawing, the town's models) and `docs/BUILDING.md` "Props: collision and shadow are brushes".
This is the short way in, by the builder of the pack, its drawing and the town's models.

Besides the 48 pieces of the pack below there are six generated ones that stand in no map yet
and were made for the next one's market: `bread_basket`, `fish_crate`, `cloth_bolts`, `pots`,
`cheese` and `bell` (section 4 and CONTENT.md 7.8; a good's front is +X, towards the buyer;
their backs are guesses, so stand them front to the buyer). Pieces marked `detail` are never
fetched by a phone and cost its share nothing.

#### From a source model to a placed prop (the commands, in order)

1. **The kits.** Three CC0 Quaternius kits are the sources (`scripts/art/sources.toml`: fantasy props `fp`, medieval
   village `mv`, stylized nature `sn`). `scripts/art/fetch-sources.sh` puts them in the cache (the directory in `GM_ART_CACHE`).
2. **A recipe** in `scripts/art/scenery.py`, in `recipes()`: `model('key', parts, ...)`. A part is a kit file
   (`'fp:Barrel'`, or `kit('mv:Prop_Crate', scale=0.8, turn=(..), move=(..), tint=(..))`) or made geometry (`box`,
   `prism`, `cylinder`, `panel` over a kit's trim sheet: `WOOD`, `WOOD_DARK`, `IRON`, `STONE`, `CLOTH`...). Recipes are in
   metres, Blender's axes: **Blender -Y is the model's +X (its front); Blender X runs along the model's Y: confirm with
   `art look`**; 32 units are a metre. Options: `triangles=` (1,500; hero 3,000), `texture=` (256; hero 512), `hero=True`,
   `mount='wall'|'drape'`, `origin=(0,0,0)` to keep your own origin, `fill='near'` (say it for anything with thin limbs).
3. **A row** in `assets/scenery/scenery.toml`: `python3 -I scripts/art/scenery.py --row key` prints a starter; write
   `place`, `boxes` (hand-fitted, whole units, in the model's space) and `blocks` by hand. Measured columns are written
   by the build.
4. **Bake and build**: `GM_ART_CACHE=... GM_TOOLS=$PWD/target/debug/gm-tools python3 -I scripts/art/scenery.py key [key..]`
   (Blender in Docker by digest through `scripts/art/blender.sh`; about 3 min a model on the loaded machine; without
   keys: all 48, 4 at a time). It writes `assets/scenery/src/<key>.glb`, then runs `gm-tools art build` (writes
   `assets/built/content/world/scenery/<key>.gmm` and `.etc.gmm`, and the measured columns) and `art check --built`.
5. **Look**: `gm-tools art look key --out x.png` (the model beside a body with its boxes), `gm-tools art sheet --out
   sheet.png`, `gm-tools art report` (the totals).
6. **Credit it**: add `key.glb` to its kit's row in `assets/content/LICENSES.md` ("Scenery": a hand-kept table; `art
   check` fails a model not named there). `python3 scripts/art/build.py check` must say OK.
7. **Place it** in a generator (below), regenerate (`gm-tools map gen-<name>`), compile (`gm-tools map build
   assets/maps/src/<name>.map`: pinned ericw-tools through the `tools/` symlink, one thread; the town took 11 min on the
   loaded machine, `--fast --no-light` 25 s for iterating on geometry and the nav graph), `gm-tools map check
   assets/maps/built/*.bsp`, `gm-tools map gen-<name> --check`.
8. **See it**: `gm-client --offline --map assets/maps/built/<name>.bsp --headless --size 1920x1080 --start X,Y,Z,YAW
   --bench 2 --screenshot out.ppm` (the iGPU; add `--software` for a CPU adapter; the last line `scenery: props= models=
   instances= triangles= draws=` says what was drawn). `gm-tools map gen-props` + `map build` gives a court with every
   model of the table.
9. **Budgets**: `gm-tools budget check` (the `[art]` lines), `gm-tools content check --built assets/built/content`.
   Bump `assets/content/VERSION` and run `gm-tools content build` when the bundle changes.

#### What a generator's `gm_prop` needs

- The entity: `classname gm_prop`, `model` (a key of `scenery.toml`), `origin` (the model's origin: ground models the
  middle of the footprint on the ground; `wall` models on the wall's face at their lowest point, reaching out along +X;
  `drape` on top of a block), `angle` (yaw; +X of the model is its front), optional `scale` (uniform), `tier "detail"`
  (not drawn on a phone; such a model never blocks), `when "open:<zone>"` / `"locked:<zone>"`.
- In Rust: `Map::prop(&Prop { model, at, yaw, scale, detail, when }, &colliders)` (`crates/gm-tools/src/mapgen.rs`).
  **The model is not solid by itself**: collision and the baked shadow are brushes, the row's `boxes` turned with the
  yaw: `shadowed` (stops bodies, arrows, the camera; shadows), `plain`, `clip` (stops bodies, not arrows), `shadow_only`.
  `town/props.rs` (`Things::put` / `cored` / `over`) and `dungeon.rs` show the three ways.
- Unseen brushes wear `trigger` (solid + shadow) / `skip` / `clip`; `map check` lets those names pass its tile rule.
  **An unseen brush must be a detail** (`m.detail(..)`): one of the world cuts a hole in the floor under it.
- A stall is not a `gm_prop`: the client stands `stall` / `stall_cart` on a tile of the map's `gm_stall_grid` when a
  keeper opens one (LOOK.md 17.3). A new market only needs the grid entity; keep tiles clear overhead.
- A signpost: a `sign_post` at the post, a `sign_arm` at the same origin raised to the board's foot, `angle` = the
  `gm_sign`'s; LOOK.md 17.4 has the board's rectangle for the words.
- Light: a prop takes the lightmap's light around its foot, read once at load (no floor: dark where the map is dark);
  the client's flames are `gm_flame`s of the map, not of the model (a `lantern_post`'s lamp is at 33 out, 74 up at
  scale 1).

#### What a piece costs

- **Bytes**: a 256-atlas model is 24 to 70 KB, a hero (512 atlas) 127 to 184 KB; the ETC2 file a phone takes is a few
  per cent smaller; a cutout (leaves) has no ETC2 file and a phone decodes its BC1. A client fetches only the models a
  map places (plus the two stalls where there is a `gm_stall_grid`); a phone skips models only `detail` props are of.
  `[art]` charges the WHOLE pack to the world's share (12,582,912 desktop), **phone 6,179,496 of
  6,291,456: 111,960 bytes left** with 34 tiles, 48 models and six maps (measured with the title's map; desktop then 10,803,018).
  A new map adds its own `.bsp` + `.lit` to that share (the town is 1.23 MB).
- **Triangles**: 1,500 a model, 3,000 a hero. On the iGPU 50 to 70 props in view cost 0.05 to 0.2 ms. On a CPU adapter
  (the gates' software GPU, a browser's software GL) triangles are the cost: a prop is drawn from 10 times its radius,
  at least 768 and at most 3,072 units; `detail` from 384; the market's street with eight stalls was a fifth dearer
  than without (LOOK.md 17.6). Culling is by the eye's PVS leaf first: closed rooms and winding streets are free,
  one open square shows everything.
- **Instances** are 80 bytes each; one draw a model in view.

#### Which pieces the pack has (48; size in units X×Y×Z, triangles, bytes, ETC2 bytes)

| Key | Size | Triangles | Bytes | ETC2 | |
|---|---|---|---|---|---|
| `barrel` | 24×24×29 | 824 | 48,575 | 46,514 |  |
| `crate` | 28×28×28 | 230 | 36,111 | 34,354 |  |
| `crate_big` | 38×34×38 | 1476 | 57,327 | 55,379 |  |
| `weapon_stand` | 32×46×36 | 2955 | 183,979 | 175,285 | hero |
| `tool_rack` | 6×42×39 | 1477 | 59,529 | 58,510 | detail wall |
| `dummy` | 20×26×60 | 1477 | 69,260 | 69,283 |  |
| `hay_target` | 26×42×36 | 1428 | 56,425 | 54,239 |  |
| `bench` | 18×90×18 | 404 | 31,627 | 29,842 |  |
| `fence` | 4×70×27 | 40 | 24,633 | 23,360 | 64 a length |
| `banner_yard` | 52×8×77 | 448 | 35,980 | 33,434 | wall |
| `well_roof` | 60×86×104 | 1656 | 154,087 | 137,574 | hero; posts 32 either side |
| `signpost` | 70×70×91 | 88 | 23,854 | 21,298 | four fixed arms |
| `sign_post` | 8×8×100 | 24 | 9,053 | 5,958 |  |
| `sign_arm` | 41×2×10 | 16 | 18,893 | 18,179 |  |
| `rack_long` | 21×180×88 | 1477 | 70,631 | 68,244 |  |
| `cart` | 130×64×49 | 1672 | 147,995 | 132,793 | hero |
| `lantern_post` | 49×12×102 | 1477 | 61,376 | 57,874 |  |
| `bucket` | 14×14×10 | 976 | 48,318 | 48,700 | detail |
| `anvil` | 14×36×18 | 744 | 32,899 | 26,005 | detail |
| `anvil_log` | 28×30×35 | 1473 | 62,530 | 60,316 |  |
| `workbench` | 34×66×29 | 1368 | 55,631 | 52,796 |  |
| `chimney` | 32×32×102 | 618 | 41,804 | 41,360 |  |
| `stall` | 30×60×85 | 1496 | 143,563 | 128,185 | hero; red banners take a dye |
| `stall_cart` | 34×98×85 | 2955 | 159,695 | 145,594 | hero |
| `sack` | 18×22×26 | 858 | 46,752 | 44,715 | detail |
| `apple_crate` | 18×30×11 | 1476 | 67,850 | 64,382 | detail |
| `table` | 36×92×27 | 986 | 44,852 | 42,829 |  |
| `portcullis` | 4×64×162 | 216 | 27,046 | 21,910 | a bay of 64 |
| `portcullis_chained` | 8×64×162 | 888 | 46,784 | 44,713 |  |
| `torch` | 13×8×21 | 959 | 46,274 | 42,308 | wall |
| `lantern` | 42×12×43 | 1477 | 60,501 | 57,932 | wall |
| `brazier` | 28×30×35 | 1477 | 52,432 | 48,022 |  |
| `banner_red` | 52×8×77 | 448 | 34,747 | 32,330 | wall |
| `banner_blue` | 52×8×67 | 429 | 30,399 | 29,479 | wall |
| `sign_hanging` | 52×8×53 | 422 | 36,540 | 34,733 | wall |
| `door` | 7×36×75 | 1228 | 53,965 | 53,797 | wall |
| `fence_iron` | 6×64×92 | 1477 | 58,019 | 56,133 |  |
| `pine_a` | 180×186×252 | 1494 | 55,309 | none | cutout |
| `pine_b` | 146×159×235 | 1489 | 61,719 | none | cutout |
| `tree_bare` | 148×158×245 | 2955 | 127,011 | 123,890 | hero |
| `bush` | 64×62×51 | 900 | 32,718 | none | cutout |
| `rock_a` | 48×52×37 | 342 | 37,904 | 33,447 |  |
| `bedroll` | 60×28×7 | 428 | 27,411 | 21,983 | detail |
| `campfire_logs` | 48×48×23 | 1204 | 66,237 | 66,545 |  |
| `altar_cloth` | 34×31×38 | 1313 | 53,977 | 50,271 | drape |
| `shrine_bowl` | 22×24×10 | 1068 | 42,053 | 36,522 |  |
| `table_tipped` | 28×92×36 | 986 | 45,574 | 43,372 |  |
| `rubble` | 46×54×20 | 1016 | 47,599 | 46,511 | detail |

For a forest the pack has two pines, a bare tree, a bush and one rock: the stylized nature kit (`sn`) has many more
(trees, ferns, flowers, mushrooms, rocks, grass) and none are baked yet. Leaves are cutouts (alpha test, BC1 only).

#### Pitfalls paid for

- **The pack is at a body's scale** (a body is 56 units; a counter 27, a stall 60 wide). Brushes built before it were
  larger. Scale the model (`scale` is uniform only) or build the place to the models from the start.
- **Do not put a model over old brushes unless you must.** PR 168 did, to keep the town's nav graph (3,916 nodes) and
  test coordinates: every replaced brush stayed, unseen. A new map has no such debt: place props with their rows'
  colliders and nothing invisible sticks out. Changing a collider by a few units can move the nav graph (the anvil:
  +3 nodes), and `gm-ai/tests/maps.rs`, `gm-bsp/tests/*` and the zone's tests hold coordinates.
- **Decimation shreds thin limbs** (the bare tree at 1,477 triangles was slivers): make it a hero, and say
  `fill='near'` or the bake leaves black texels on faces smaller than a texel (CONTENT.md 14.6a).
- **Pale albedo stands out in the dark**: a prop is lit by the lightmap with no floor; the kit's pale stone (rubble)
  and bright cloth needed a `tint`.
- **A tall model's foot may be in shade**: the client takes a tall thing's light from wider rings (LOOK.md 17.5); a
  tree hard against a wall still comes out dark.
- **A state the player must read (a gate barred or open) needs a `when`**: such a prop is drawn to the far limit on
  every adapter; anything else of its size disappears at 768 units on a CPU adapter.
- **Offline headless captures draw no flames** in their two frames; a brazier's coals are a `gm_flame`.
- **`art check` and CI reproduce everything**: the built `.gmm`, the `.map` from its generator, the `.bsp` from the
  `.map` (pinned tools, one thread), the bundle. Regenerate and rebuild after ANY merge that touched a generator, and
  only commit maps you built from the merged generator.
- **Tools**: a debug `gm-tools` is enough for the whole art and map pipeline. Frame times are only worth measuring by
  difference, turn about, on a quiet machine: say the load beside every number.
- **Not verified**: the town's models and the stalls in a browser build (both wasm targets compile and lint; the
  first drawing of scenery was seen in both), any phone.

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
the scripts read them from the directory in `GM_ART_CACHE`, where `fetch-sources.sh` puts them
(the animation libraries and most of what the people are made of from this repository's mirror,
CONTENT.md 7.2; only the sword's file is still put there by hand). Blender runs in Docker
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

The table is `assets/content/anims.toml`; MODELS.md 9.1 has the judgement of every clip and
the file format. 35 clips, 92 KB packed (as merged by PR 150). Choice of a row, first that exists: the acted
ability's own; the look's for the hold; the look's for any hold; the hold's; anybody's.

| State (snapshot `anim`) | Plays |
|---|---|
| idle | `idle` (arms at the sides since pull request 150); by hold `idle_blade`, `idle_heavy`, `idle_spear` (the last two carried on the move), gun `aim`; by look: smith, quartermaster, weaponsmith, sparring master (weapon sheathed) `arms_folded`; keeper, outfitter `talk`; armourer `akimbo` |
| run | `walk` (31 u/s), `jog` (172), `sprint` (264), blended by ground speed, phase by distance |
| air | `air` |
| windup, swing, recover | per hold: `slash`, `cut`, `smash`, `smash_two`, `thrust`, `stab`, `jab`, `punch`, `shoot`, `throw`, `bash`, `kick`, `draw`; stretched to the ability's own ticks |
| cast | `cast`, `bolt`, `zap` (nearest wind-up) |
| guard, parry | `block`, `block_two`, `block_spear`, `shield_up` (the left hand's hold) |
| stagger | `hit` over the procedural reel |
| use | `drink` |
| dead | `death` |
| dash, down, reload, command, sit | procedural (no library clip fits: MODELS.md "Still procedural") |

A weapon sheathed makes the hold `empty`: a lent companion and a `sheathes = true` creature
are sheathed by the zone out of a fight (LOOK.md 6.7), so they play empty-hand rows.
**Never the bind pose**: `gm-tools` test `no_stance_of_any_hold_is_the_bind_pose` (every
frame x stance x hold, with clips and without). **Missing** (free tiers have none): a hammer
blow at an anvil, hands on a counter, a seat, a lean, more than one "talking", strafes and
backward steps (the stride's legs are the forward loops whichever way a body moves), a
bow's draw (keyed by hand), a reload, a knockdown and getting up.

A skill has no clip of its own unless a row names it: the choice above starts with "the acted
ability's own", so a clip for one skill is a `[[play]]` row keyed by that ability in
`anims.toml` and nothing else. Without one an ability plays its state's clip for the weapon's
hold, stretched to its own ticks; its look in the air (a bolt, an area, a spark) is the effect
code in `crates/gm-client/src/fx.rs`, not a clip.

### 2.3 What is still wrong, body by body

Rows marked * were seen on earlier captures and not looked at again.

| Who | Still wrong |
|---|---|
| Soldier | at ease his shield hangs on his left arm (it no longer goes to his back); nothing else known |
| Brute | the greataxe's head now rests beside his left shoulder in the armed idle: checked as sticks, not on a dressed body |
| Veteran | the crossbow's `fit` is rolled level (fitting room only); its first-person `fit_view` is NOT rolled and not looked at |
| Huntress * | the bow is carried in the right hand with no string hand; no quiver arrows drawn on a shot |
| Sorceress * | staff's orb is the pack's bright green; her mantle clips the staff on her back |
| Elder | the book (ours, small, brown) is carried by its spine; in a guard it is held up beside her shoulder, not before her |
| Whelp | an adult's mesh scaled (the Teen base is in the paid tier: 2.5) |
| Thief * | one dagger; the second belt is empty |
| Sparring master | at ease arms folded, sword on his back, the buckler on the folded arm before his chest (passable) |
| Smith | arms folded, hammer over the shoulder; his back is to his anvil (the map's post) and there is no hammer blow |
| Keeper, quartermaster, armourer, weaponsmith, outfitter | three idles between five; `talk` loops in 3 s |
| Ironclad | everybody's idle, tower shield at his side (`akimbo` swung it across his belly: row removed). The lent Mender and Frostweaver wear a body's look, so no row can name them |
| Shield-bearer, cutthroat, venomer | fine at fighting distance; identical to each other in a pack |
| Warden | wears main's generated great pauldrons and maul (PR 169) at 1.3. Black iron before a black dais in a dark room: his size reads beside somebody and in daylight, not alone from his door (700 u). A light on his post (the world's file) or lighter `tints` on his row |
| Dummy | fine (`rigid`) |

The ring the HUD draws under a boss is not widened with him: the number it needs is
`app::looks::drawn_scale(pack, kind)`.

A body that falls stays on the ground until its encounter's creatures stand again (in the
dungeon: until it is made new, START.md 5, "Doors"): the client draws it for as long. A sink and fade after some seconds would be in
`crates/gm-client/src/avatars.rs` and the snapshot's dead stance.

### 2.4 Budgets

`gm-tools budget check`: the characters' share is the heaviest 14 bodies, the heaviest
wardrobe, the props and the clips. On a phone 5,059,642 of 5,242,880 bytes are used (183 KB
left); on a desktop 6,185,916 of 8,388,608. The interface's share is 1,260,046 of 1,441,792 (182 KB
left): the eight bodies' portraits are baked into every interface atlas; every other look's
goes to the icon sheets (2026-12-24, 6 KB a face on a phone; CONTENT.md 5.3), whose share has room. A new cast model lighter than the 14th-heaviest adds nothing to the share and
about 200 KB to what a session downloads.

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

**The recipe above all this has moved on** (2026-12-24, the same evening: `docs/CONTENT.md`
7.9): another painter, another shape generator, no Blender, and paint that is the picture's
own, all with licences as free as before, and it runs on a 6 GB card. The library it made is
`assets/gen3d/library/`: chests, barrels, weapons, furniture, and for a forest town stumps,
logs, rocks, mushrooms, elven lanterns, wells, a gate. To use one in a map: copy its `.glb` to
`assets/scenery/src/`, give it a row in `scenery.toml` (1.8) and a line in `LICENSES.md`, and
build it like any other. For anything new start from 7.9; what follows is the record of the
first try and of the two models from it that the game wears.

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
  *(2027-01-02: TRELLIS.2 is used without its export, on a rented card: CONTENT.md 7.10.)*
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
