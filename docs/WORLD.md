# The world (v0: a proposal with a prototype)

One continuous outdoor country of nine zones, each about 3 km across, walked on foot from
zone to zone with no loading screen, with a walled city as large as a zone in its middle.
This is the contract for what that land is made of, how it is stored, walked, seen, drawn
and paid for.

**Status (2026-12-24).** A proposal. Nothing here is decided until Josip, who decides the
game's rules now, has said so; each section says what is proposed, what was rejected and
why, and what still has to be measured. Until then the work lives on `world/*` branches
and behind a switch (`--land DIR`), and today's maps and today's travel are untouched.
Sections 5, 6 and 9 change rules written elsewhere (PLAN.md 2.2 and 1.2, docs/HUB.md,
docs/BUILDING.md "Maps", `budgets.toml`); they are listed in section 13.

Code follows this document; a change to either goes in one commit.

Where this document names a log (`logs/WL2/...`), a working document or a folder of pictures
(`gamengine-teams/...`), it names files kept outside the repository by the team that
measured: evidence for the one who measured, not something a reader can open here.

## 1. Principles

1. **A country that is walked.** On foot across any line between two outdoor zones there
   is no screen, card or prompt (the new land's name fading in for a moment is none of
   these); the land ahead is drawn before the line is reached; input is never taken away;
   the body is where it walked, facing as it faced, with its velocity; and no frame is
   longer than 50 ms because of the crossing (section 11 measures it).
2. **Size, count and shape are data.** How large a zone is, how many there are and where
   their lines run are rows in a file. No code names nine, 3 km or a rectangle.
3. **Measured in megabytes** (PLAN.md 0). What a zone costs to commit, to download, to hold
   in memory and to draw has a number in `budgets.toml` before the zone is built
   (section 9).
4. **A generator is the author.** Land, like every map, is written by a generator in
   `gm-tools` and reproduced byte for byte by CI. Nothing is edited by hand
   (docs/START.md 8.1).
5. **One code path for collision.** The zone, the native client and both browser builds
   compile the same collider and read the same bytes. Agreement is by tolerance, as today
   (PLAN.md 11.3: f32, 2 units and 16 units a second, docs/PROTOCOL.md 7.2), and is gated by
   counting corrections nobody can explain.
6. **Today's maps stay what they are.** The title scene, the arena, the dungeon, and the
   town until the switch-over, are sealed BSP maps built by ericw-tools and none of their
   paths change. Land is a second kind of world beside them.
7. **No invisible walls.** Mountains, a gorge, the sea, a river and a city's wall close the
   world. Where a body cannot go, something it can see stops it. A barrier that closes it (a
   wall, a gate, a grille) stands at least 96 units over the highest ground a body can walk
   within 12 m of it, on the zone's side and along it, so that no run-up, jump and crouch
   puts a body on its top and no joint leaves a step to it; it reaches 32 units under the
   lowest ground under it (the architect's decision of 2026-12-24; measured in 15).

## 2. What the land is made of

### 2.1 The grid

A country is one grid of square **tiles**. A tile is 8,192 units a side (256 m). Its
ground is a **heightfield**: heights 128 units (4 m) apart, 65 by 65 a tile with the edge
rows shared, stored as whole quarter units over a base of the tile's own, so that every
height is an exact f32. The tile's side and the spacing are fields of the file, not
constants of the code. A zone of 96,000 units is about 12 by 12 tiles and its heights are
1.13 MB raw (0.44 to 0.58 MB packed, on synthetic land); the country's are 10.2 MB raw.

The grid's 4 m is the reference game's too (its corner heights are about 3.8 m apart).
What is finer than the grid (a terrace's wall, a stair, a kerb, a stream's bank) is a
solid standing on the land (2.2), not a denser grid.

**As built (2026-12-24, `crates/gm-land`, package WL1).** A tile is `cells` by `cells`
square cells. Each cell is two triangles, split along the diagonal from its south-west
corner to its north-east corner, and any cell can be a **hole**, where the land is not (a
piece stands there). Columns run east, rows north; the tile at column c, row r has its
south-west corner at (c × side, r × side). Refused with a sentence: a side outside 1 to
65,536 units or not a whole number of at most 1,024 cells; a height more than 16,777,215
quarter units from zero, or more than 65,535 steps of the tile's scale over its base (512 m
in quarter units, 1,024 m in half units: below); a tile reaching farther than 4,194,304
units from the origin.

The tile's file is a header of 28 bytes in the clear (`GMLT`, version 1, flags, column,
row, side, spacing, the sections' inflated length), then tagged sections deflated together
by `miniz_oxide`. The same tile writes the same bytes, and a test pins them. A section is a
four-letter tag, a length and its bytes. **A tag that begins with a capital is needed**: a
reader that does not know it refuses the tile with a sentence. **A tag in small letters is
not**: the reader skips it and lists it. What changes collision (the hole mask, a ground
kind that slows, a cell of water) is in capitals, so a zone and a client never read one
tile two ways; a light texture is in small letters, so last month's tools still read this
month's tiles. Two sections exist:

- `HGHT`: the base, then every corner's rise over it, coded as what is left after the guess
  west + south − south-west; the low bytes of all corners first, then the high bytes.
- `HOLE`: one bit a cell, written only when the tile has a hole.

(The first generated land's bytes, measured: section 15.) A tile of rolling land (28 m from its lowest corner to its highest, four octaves of noise
from 256 m down to 32 m) is a file of 3,200 bytes, against 8,450 bytes of raw heights, so a
zone of 144 such tiles is about 0.46 MB; rough land (40 m, five octaves down to 8 m) is
4,996 bytes. Generators get integer value noise and its fractal sums (`gm_land::noise`:
integer arithmetic only, the same land from the same seed on every machine), tiles made
from a function of the frame (so neighbours agree along their edges by construction), holes,
and the ground's height at a point.

Rejected, with the heights' own bytes once deflated: rows stored as differences from the
row before (the study's proposal: 5,152 bytes for the rolling tile against 3,161, and 6,050
for the rough one against 4,956); the guess without splitting the bytes (3,450 and 5,743;
better only on very gentle land, by 15%); deflate's levels 6 and 10 (within 0.1% of level
9 where measured); a stream a section (more bytes, nothing gained); skipping every unknown
tag (a client could ignore a section the zone collides with) and refusing every one (an old
tool could not read a tile that only gained light); heights as f32 or i32 (twice the bytes,
and f32 admits heights that are not quarter units); a diagonal that alternates cell by cell
(one more rule for every reader to agree on, for a look the 4 m grid does not need).

**The height scale (2026-12-24, package WL2).** The mountain face north of the world rises
up to 823 m within one tile (study W5 2.14: 33 tiles of the sheet over 512 m), and the
mountains are not lowered. A tile's heights are in quarter units, or in **half units** where
the tile rises more than 512 m: then every height is a whole number of half units, its
base and its rises are stored in half units, and it rises 1,024 m at most; both steps are
exact in f32. A tile is in quarter units whenever they hold it, so every tile of quarter
units is written to exactly the bytes it had before (tests pin five, WL1's and four more).
A tile of half units sets flag 1 of the header (`FLAG_HALF`); its `HGHT` is coded as
before, in half units. A reader refuses a flag it does not know, so WL1's builds refuse a
tile of half units with a sentence and never misread it. A half-unit tile's edges are whole
half units too, and its neighbours share them: a generator rounds every corner of a tile that
needs the range, its edges included, to half units, and the rest to quarter units.
Measured on the tests' face (827.5 m from the valley floor to the top, the tile at column
-3, row 16 beside a valley tile of quarter units): 3,514 bytes; 4,500 boxes dropped on it
stop within 1.25 steps of the f32 at their height (1/512 unit up there) of the oracle's
highest ground; gm-core's movement walks the valley across the seam between the two scales
and up the face's walkable foot until the face holds it, at 64 and 20 ticks a second, never
in the ground. Rejected: a new version of the file (WL1's first thought: every reader keeps
two versions for one bit of meaning, and a flag is refused by an old reader just the same);
a capital section saying the scale (the heights' meaning split across two sections); a u32
rise (twice the heights' bytes on every tile, for 33 of 1,482); lowering the mountains above
a knee (W5: the world's edge squashed by a third); clamping a tile (it tears from its uphill
neighbour, whose edge it must equal).

### 2.2 What stands on it

- **Boxes**: convex solids at any yaw (a house, a length of wall, a tower, a rock, a
  trunk). They stop bodies, bolts and sight. A blocked-out building is its boxes drawn in
  one flat colour; a dressed one is a scenery model whose row carries its boxes, as props
  do today (docs/BUILDING.md "Props").
- **Pieces**: what one walks through or into and wants baked light on (a gatehouse, the
  monastery's church, a dungeon's mouth) is a small BSP map built by today's pipeline and
  placed on the land at a whole-unit offset, without rotation. A piece carries its own
  floor; the land is flattened to it around the piece and holed under it.
- **Scenery**: trees, bushes, fences, carts: models drawn in instances, listed by tile.

**As built: solids (2026-12-24, `gm_land::solid` and `gm_land::make`, package WL2).** A
box of 2.2 is a **solid**: a convex footprint of 3 to 16 corners, walls straight up from
its base to its top, and a roof over them, flat, a **gable** (two roof planes from two
opposite sides up to a level ridge over the middle of the other two, on a footprint whose
opposite sides are parallel and equal) or an **apex** (a pyramid). A roof's wedge alone, a
spire alone (walls of no height under a roof) and the well's eight-sided curb are solids
too. A solid can be **clip**: it stops bodies, and bolts and sight lines pass it, as a map's
`clip` brush (BUILDING.md "Props"). Every coordinate is a whole number of quarter units
from the solid's own origin, a point of whole units in the land's frame; nothing in it is
an angle. A generator turns a yaw into corners once, when it makes the solid, with the
machine's sine (`gm_land::make`: a box as an exact parallelogram, its two half axes rounded
once each, so that a gable's ridge is level whatever the yaw; a house; a spire; a regular
prism; a wall), and only the corners are stored. **How the planes are stored so that every
build reads the same bits:** they are not stored. The server, the native client and both
browser builds read the same whole numbers and make the same plane list from them, faces and
bevels (each edge crossed with x, y and z where that plane bounds the solid, then the six
axes through its farthest corners, which together make a box of any hull swept against it
exact), by exact integer arithmetic; each plane is then rounded once to f32 and made unit
with f32 `/` and `sqrt`, which round alike on every machine and in WebAssembly. A test scans
the code that does it for any other arithmetic (`tests/exact.rs`).

A wall's stretches meet **mitred** (`make::wall`): each stretch's ends are cut along the
line that halves the turn at its joint, and two stretches share their corners there
exactly, so nothing is between them and nothing stands out. Measured on a curve of 247
stretches (the City's count) turning 0.3 to 2.4 degrees at a joint: no joint holds a body
walking along either side, pressing into it, at 64 or 20 ticks a second, and no body or bolt
passes a joint. Stretches as boxes overlapping 32 units past each joint (study W5 4.1's
layout) hide their ends inside a turn, but outside it each box's end stands out of its
neighbour's face by up to two units: 29 of the 246 joints hold a body there. The generator
writes the City's wall mitred (section 13).

**Rings and lattices (2026-12-24, package WL3).** A curtain all round a court (the castle's,
the Arena's) is a **ring** (`make::ring`): a wall whose last stretch joins its first, every
joint mitred as a wall's, the closing one too. The parts of one building that meet side by
side (an L-shaped house's two boxes, a court house's four) are made on one **lattice**
(`make::Lattice`): every corner is the centre plus a fraction along plus a fraction across,
each of the three rounded once to quarter units, so two parts that name the same fraction
have the same numbers there and meet as a mitred joint does, with nothing standing out; each
part is an exact parallelogram, so a gable on it is level. Measured (`cargo test -p gm-land
--test walls`): a ring of 36 stretches on an oval turning 10 degrees a joint on average, every
joint's corners shared exactly, the closing one's too; 144 walks past its joints, both sides,
both rates, pressing into it: none held, the slowest 312.9 u/s. An L and a court house at
yaws of 17.3, -146.62 and 61 degrees: every corner named twice is one point; a body walking
along the L's outer side across the joint of its two parts, pressing into it, at both rates:
never caught. Rejected: W5's boxes overlapping 1 m past each joint for the castle and the
Arena (their turns of 10 degrees stand out by more than the City wall's, which hold bodies
at 29 joints already); a part's corners rounded on their own (two parts' faces then meet a
quarter unit apart, a notch the slide's step of 1/32 does not free).

Rejected: the plane lists stored as f32 (7 to 20 planes of 16 bytes, where a box is eight
corner numbers and three heights, and a convex solid cannot be checked from rounded
planes); the yaw
stored and turned by every reader (a native build and a browser build may round a sine
differently); boxes alone (the City needs gables, a spire, an eight-sided curb and mitred
stretches); a box at a yaw as a true rectangle with irrational corners (a gable's ridge and
the corner two stretches share could not be exact); a roof as a solid of its own on its walls
(one solid, one plane list, is cheaper to sweep and has no seam at the eaves).

**As built: pieces (2026-12-24, `gm_land::piece`, package WL2).** A piece is a `.bsp`
built by today's pipeline, with its crouched hull as a zone's map must have, placed at a
whole-unit offset without rotation, with **inner bounds**: a box in its own coordinates.
It is traced by today's hull tracer in its own coordinates, reached by subtracting the
offset (exact near it), and clipped to its bounds: within them the piece is there,
outside them it is not. The bounds are for a hull's origin, as the hull tracer's clip hulls
are: a sweep that starts within them is the tracer's as far as it stays within them; one
that enters them from outside is the tracer's from where it enters, and if the piece is
solid there the bounds' face stops it. A compiled map's outside is solid, so a piece is
sealed with sky at least 48 units outside its bounds (a standing or crouched body reaches
32 up, 24 down and 16 aside) and its solids that reach the bounds go on outside them as
the land's solids (study W5 5.2: the gate's wall stubs run to the bounds' edge, where the
land's first wall stretch overlaps them). The land is holed under the bounds' footprint and
level with the piece's floor around it (its generator's work, study W5 5.3), so within a
box's reach of the bounds the land and the piece both answer, alike.

Measured on the test room (its bounds 64 units inside its walls and 48 under its ceiling)
on rolling land 100,032 units out, across the edge between two rows of tiles, the land a
pad level with its floor 256 units round it and holed under it: 36,000 sweeps of the three
hulls within the bounds are the room's own, to the bit (the same start in solid, fraction,
plane and end moved by the offset); gm-core's movement walks from the pad across the hole's
edge onto the floor and out again, along x, along y and at a slant across a corner of the
bounds, at 64 and 20 ticks a second, on the ground every tick, at 319 u/s or more after half
a second, never higher or lower than the floor by more than 0.04; over a sill of 8 units it
steps up 8 and down 8; outside the bounds the room's walls and its void are not there, and
a body walking off its platform at the bounds' edge drops onto the land.

Rejected: tracing a piece unclipped (its sealing walls and its solid outside would stand
in the land); the bounds as the piece's geometry, the solid clipped to them before a
hull's reach (the hull tracer's clip hulls are made for the origin; clipping them in the
origin's space is exact for every hull and needs nothing compiled); rotated pieces (WORLD.md
10).

**The valley's pieces (2026-12-25, package WP1).** Monastery Valley's three buildings one
walks into, the church, the cloister and the smithy of study W10 5.2, are pieces written by
one generator from the designer's tables: `gm-tools map gen-piece
assets/land/valley/<name>.csv` (`crates/gm-tools/src/piece.rs`) writes
`assets/maps/src/<name>.map`, built, checked and committed as every map is. The tables are
copied as the designer wrote them, and the land's generator reads the same files for the
pieces' bounds. A table's first line says the piece's origin on the land, its inner bounds
and how far outside them the sky seals it; then a row says a brush (a box, a prism of a
convex polygon in two axes swept along the third, or the convex hull of its points) and the
tile of its faces that look up, down and aside, or a course of another tile at its foot; and
a row says a thing: a model of the scenery table, standing with its row's colliders and tier
as `Map::prop` writes them, a flame, a light, or the spawn `map check` asks of every map.
Each map's first lines say what the generator reads into its table beyond the rows: a roof's
slopes wear its tile and its underside and ends the tile of what it stands on (as
`Map::gable_x` writes a house's roof), and the mends of 13 (2026-12-25), each refused when
the rows it names are not as it found them.

| Piece | Origin (land u) | Inner bounds (local u) | Brushes | Tiles | Compile | `.bsp` + `.lit` (bytes) | Nav nodes |
|---|---|---|---|---|---|---|---|
| `church` | 102,912, 115,008, 9,408 | x -128..2,816, y -704..704, z -128..704 | 160 | 11 | 18 s | 282,248 + 281,564 | 8,070 |
| `cloister` | 96,000, 115,712, 9,440 | x -1,024..1,024, y -1,024..1,024, z -128..448 | 58 | 11 | 16 s | 208,620 + 228,296 | 6,411 |
| `smithy` | 75,904, 74,752, 6,480 | x 0..256, y 0..384, z -128..256 | 11 | 10 | 0.6 s | 28,808 + 13,076 | 194 |

(Tiles as `map check` counts them, `skip`, `trigger` and `sky_day` among them; a compile on
one thread at a load of 17 to 58; nav nodes from each piece's own spawn.) **The places in
them are the land's, not the pieces'**: the church's and the cloister's areas with `music
"holy"` and their air, the altar, the Rite's goal and the forge are rows of the land's places
(study W10 6.3 and 6.8) at the points where the pieces' things stand, the altar's block on its
dais and the hearth. The land reads only its own places (2.5), the client takes a piece's
props and flames and not its places (8, as package WL4b draws a piece), and a map that names
an area needs that area's words, which `place.church` and `place.cloister` do not have yet. A
piece's spawn is for `map check` only, as the North Gate's is.

Measured (the package's logs, on main 1f98445f): each map built twice into two directories
is the same bytes; `map check` passes on each; gm-core's mover walks a body on flat land level
with each piece's floor and holed under its bounds, the piece placed as the land places it, at
64 and 20 ticks a second: into the smithy between its front posts to the hearth and out (2.2
s); into the cloister by the slype, round its four walks, onto the garth and round it and out
(27.3 s); into the church at the west door, up the nave and the dais's steps to the altar's
foot, out at the north door, in again and out at the west door (22.1 s); never held, never in
anything, never half a second in the air (off the dais's 24 units at a run it is a quarter of
one). Voxelised at 8 units with its two doors and its windows filled, the church's rooms are
closed to the space round it, and without either of its two closing mends they are not. The
pictures of each piece drawn as a map, 1920 by 1080, are kept outside the repository (WP1).

Rejected: the bell tower in the church's piece (its table has none: W10 5.9 makes the tower
eleven land solids 14.5 m east of the church's bounds, a body does not go in, and the land
cuts its hole by the table's first line); the places in the pieces (above); a generator a
piece; the North Gate as a case of this one (its map's bytes would have to stay as they are,
and nothing of the valley needs it); the land's areas copied into the pieces, so that a piece
drawn as a map had its air (two sources of one place).

### 2.3 Water

A water body is a level and an outline, drawn as a flat surface. What a body may do in
water was open in v0 (section 13) and is decided below: it wades to the waist, and deep
water carries it back.

**As built (2026-12-24, `gm_land::regions`, package WL2).** A body of water is a key, a
level in quarter units and an outline of whole units in the land's frame, in the manifest
(14). The water over a point is the highest body whose outline holds it, ties to the first
(`LandWorld::water_at`; the sea under a lake's land is then the lake's). Nothing else reads
it yet: the collider does not, and water is no contents of the land's. It is drawn since
package WL4b (8): each body flat at its level in a paint of the palette, a fall where its
edge stands over a lower body's water.

**A body's outline is its level's contour (the architect's decision of 2026-12-25, after
WL4b's drawing found the pair's lake standing over the ground along 4.1 km of its outline;
as built for the valley in package WV1, 16).** A body of water's outline is where its level
meets the ground as built: the part of each triangle of the 4 m cells under the level,
clipped to the body's own stretch, joined over the triangles (`land/contour.rs`), and cut
straight only where the body meets the next one at a weir; no outline stands over dry
ground. A weir's sill is a solid, not the bed's ramp cut by the 4 m cells. The pair's water
is not yet so (its lake and its river's banks as WL4b found them): a later package, with the
pair's corrected tables.

**A body wades: every bank it can get into is walked up (the architect's answer 4 of
2026-12-25, after TW3).** Water is no liquid to gm-core's movement: a body in it walks on the
bed. So every bank of a water a body can get into is a slope the mover walks up at 64 and at
20 ticks a second, with no step over the mover's own 18 units, but where a table says a wall
(a quay, a weir, the gorge, a bridge's abutment); `land check` holds it: from every reached
triangle of a water's bed a body walks out (15, "The waters walked out of"; 16).

**Deep water carries a body back (2026-12-27; the architect's answer 1 to W8, the World
lead's decision of the same day, built as `gm-server` `zone/water.rs`).** The sea, the lake
and the river close what the plan says they close, and by no wall. The rule is the zone's,
on a land only (a map has no water and asks nothing); the mover knows no water, as before.

- **Deep.** A body is deep when its feet (its origin less the hull's 24 units) stand more
  than the waist under the level of the highest water whose outline holds its place
  (`gm_land::regions::deep_at`; the waist is `regions::WAIST`, 30 units, the six zones'
  `[water] waist_u`, which a test of the generator holds it to). It is asked of the feet and
  not of the ground: who stands on a deck, a jetty or a bridge whose top is within the waist
  of the level is held up by it and is not deep (the Old Causeway under water), who walks the
  bed under one is, and so is who stands on a solid sunk deeper (the Sea Bridge's fallen
  span). The zone reads no solid for it.
- **The dry place.** Four times a second of the zone's ticks the zone looks at every living
  body that is no ghost and that no scene holds: a client's, a creature's, a companion's and
  a recruit's alike. One that stands on ground and is not deep has that place remembered as
  its dry place, unless it stands in a zone a gate keeps it out of (`gate::keeping`: the dry
  place is never beyond a gate shut to the body, so this rule and the net under the walls,
  16, cannot throw a body back and forth).
- **Carried back.** A body found deep at every look for a second of ticks (a short wade: a
  jump into a pool's deep, a slip off a ford) is set down at its dry place, facing as it
  faced, with no velocity (`Zone::put_at`, the gates' net's own means), and its client is
  told one sentence (`said.deep_water`; once in five seconds at most, for one who keeps
  walking in). Nothing is taken and nothing hurts. Where another
  body stands on the dry place it is the nearest free spot round it that is not deep; for a
  body with no dry place (it arrived deep) and where no such spot is, the rest place nearest
  to it (5).
- **Held on no floor (2026-12-27).** The same look and the same dry place serve a body at
  rest on no floor for three seconds, wedged between faces or hung on one: it is set down at
  its dry place and told `said.no_footing` (4, "What the cure took from a body"). The three
  seconds are the body's own: counted in the frames it runs, not the zone's ticks
  (2026-12-31, 4).
- **Saved.** While a body is deep the hub is told its dry place, not where it is: who leaves
  the game in the deep comes back on the strand.
- **In a fight.** A body knocked into the deep is carried back as any other, after the same
  second, and so is whoever follows it in; blows in that second land as anywhere. Each body
  of a squad has its own dry place. One that dies in the deep lies where it fell and gets up
  at the rest place nearest to it, as everywhere on land (5): a dead body is not carried.
- **Minds.** The minds' grid floods the bed as any ground (water is no contents of the
  land's), so a mind's way can lead through the deep; its body is then carried back like a
  client's. Closing the deep in the grid's flood is not built.
- **The line between zones.** One process holds the country (5), so a dry place is a place
  of the land and nothing happens at a zone's line. At a seam between two processes (not
  built) the dry place would have to go with the body.
- **The client.** A body set down is a correction the client already takes (the record's
  `placed` bit: not glided). No number of the wire moves and the client gains no code.
- **Not closed by it:** a stretch of deep water narrower than a body runs in the wade (a
  second and up to a quarter more: about 15 m at 379.5 units a second) is crossed on the
  bed. `land check` closes every deep triangle, so it is stricter there than the zone.
  The river is 2.5 m deep in Lake Country and River Mouth and is waded on the City's
  reaches (17), so in the City nobody is carried back from it but at a weir's foot.

Measured (2026-12-27, the built country, the Soldier's body with forward held for 20 s into
the nearest deep water, the mover's own walk; `cargo test -p gm-server --lib on_the_country
-- --ignored` with `GM_TEST_LAND`): from River Mouth's rest place into the sea, set down 10
times, deep at most 74 ticks, 349 units into it at the most; off the Sea Cliffs' edge (a
fall of 100 m into the sea) 4 times, 66 ticks, 306 units, each time back on the cliff's top;
Salt Marsh 14, 70, 330; the lake at the Ferry House 10, 80, 370; the river in Lake Country
(`river.01`) 11, 80, 378 and in River Mouth (`river.10`) 11, 78, 368; never set down in the
deep. Not carried: a body that walks the Great Bridge from end to end, and one that stands
30 units deep in the mill pond, the fishpond, the City's river and three reaches of the
valley's stream, on the Sea Bridge's deck and at the Old Causeway's goal. The world's walk
(the walk gate's loop, `walk-loop.csv`) stands in the deep at none of 85,151 places looked
at along it, 16 units apart. Over real UDP on the suite's small land a walker held to a way
into the sea was set down ten times in 20 s and told three times, and left 139 units past
the line, the largest correction 387 units. The land holds 317 waters of 8,982 outline
points; a look costs a body on dry land one comparison a water.

**Through the hub** (`scripts/check-land-water.sh`, 2026-12-27; BUILDING.md's stack on the
country, a bot that logs in as a player does): set down on River Mouth's strand and walked
into the sea, and on the lake's shore by the Ferry House and walked into the lake, it was
told the sentence three times in each walk; it left the game 48 units under the sea
(and 104 under the lake) and the hub's record held its dry place, 13 units over the sea's
level (16 over the lake's); it came back 0.11 and 0.10 units from the record. The check
fails when the bot is never told, when the record's feet stand deeper than the waist, and
when the return is more than a unit from the record. Its two places are the built
country's; a land whose shore has moved there fails it with "never told".

Rejected: the shared mover meeting the deep line as a face (an invisible wall, and the
client's prediction and the arena's pinned duels would have to follow it); swimming (a way
of moving of its own: its clips, its fights, its balance are not this order); a lip raised
along every coast (it cuts the beaches, and a jump clears it); drowning (a death the game's
rules have no place for); the zone reading the solids under a body, as the check reads them
over a triangle (the feet say the same, and say it for a body in the air too); a look every
tick (a quarter second is 3 m of a run, and the look reads every water's outline).

### 2.4 Zones

A zone is a named region of the grid: an outline in the country's frame, and with it a
name, a sky, a sun's colour, a fog, an air sound and a piece of music. Nothing but these
changes at its line, and they change over a stretch of ground (a band either side of the
line), not at the line. The sun's direction is the country's, because shadows are baked.

**As built (2026-12-24, `gm_land::regions`, package WL2).** A zone is a key (its words are
`place.<key>.name`), an outline of whole units in the land's frame, and its air: the keys a
map's worldspawn has today (docs/HANDOVER.md 1.6: `gm_sky_zenith`, `gm_sky_horizon`,
`_sunlight*`, `gm_sun_color`, `gm_fog_density`, `gm_fog_color`, `gm_ambience`), any key
kept, so `Zone::worldspawn` hands them to the reader of a map's air
(`gm_bsp::atmosphere::atmosphere_in`) unchanged. (2026-12-26: `gm_friendly "1"` among them
says the zone is friendly ground, SKILLS.md 2.2: the zone's keeper reads it,
`ZoneWorld::friendly_at`; no land says it yet.) `LandWorld::zone_at` gives the first zone
whose outline holds a point and the point's distance from that zone's line. Whether a
point is inside is decided exactly (the point taken to 1/256 of a unit, each crossing of
the outline by the sign of a product of whole numbers), so a point on the line two zones
share is in one of them only, the same on every machine; the distance is f64. A blend of
two zones' air across the band is the drawing's to make, from the distance. Since
2026-12-26 (package K8, LOOK.md 14.9) the land's light is blended so too, by the same
weights, and a zone's air may say its band (`gm_air_band`, metres; 400 where it says none).

### 2.5 Places

Spawns, creature posts, areas, goals, signs, stalls, forges, shrines, campfires, ways into
the maps behind doors: the vocabulary of docs/BUILDING.md "Maps", unchanged, as entity
text in the land's manifest and read by the readers that read a map's entities today.

**As built (2026-12-24, package WL2).** The manifest's `PLAC` section is the places'
entity text, as a map's entity lump is, read by `gm_bsp::entity::parse_entities`
(`LandWorld::places`). Every reader of gm-bsp works on any list of entities now: those that
were the `Bsp`'s methods alone (creature posts, points, forges, stall grids, the player
start) gained a function over a list, the methods calling it. Measured: the vocabulary map's
entities, written as a land's places and read back, are the map's own, and every reader
gives the map's answer from them; study W5's 134 entities (19 areas, 3 goals, 66 props, 13
signs, 31 spawns, a stall grid, the start) are read and written back unchanged.

**The things that sound (2026-12-27, package C1).** The places' `gm_sound`s are read by
the air as a map's are (SOUND.md 3.3), and the client's map of nothing adds a `gm_sound`
of `stream` along the outline of each body of running water (2.3; LOOK.md 15.9's flow),
its gain by how fast it runs, so that the stream is heard along its banks; still water adds
none. Nothing of it is written into the land's files.

### 2.6 Rejected

- **One BSP a zone.** At the town's density a zone is 723 MB of `.bsp` and `.lit` (460
  times `max_map_bytes`), 18 lightmap atlases and about 8.4 hours of `light` on one
  thread; BSP29's clip nodes run out at 3.2 times the town's area and its coordinates at
  2,048 m.
- **A grid of BSP cells.** The same bytes and hours, divided, and a seam at every cell's
  edge, because a compiled map's outside is solid.
- **Brushes for the ground.** About 135 MB a zone at 4 m as prisms.

(Study W1 of 2026-12-24 holds the arithmetic; the numbers above are computed from the
committed maps and this machine's build times, not measured on built land.)

## 3. Coordinates

A zone server simulates in one f32 frame whose origin is a tile corner of the grid. In the
first version one process holds the country (section 5) and its origin is the country's
middle, so no coordinate exceeds about 147,000 units, where an f32 rounds to 1/64 unit.
That is half of the collider's epsilon (1/32), so:

- every collider does its arithmetic in the tile's or the piece's own coordinates, after an
  exact subtraction of a whole-unit origin;
- the client draws relative to the tile the eye is in;
- positions on the wire stay quarter units, exact in f32 to 4,194,304 units.

If section 11's test (the same sweeps moved by 144,000 units) shows more than rounding, a
process's region shrinks until it holds: frames are whole tiles apart, so a position moves
between them by an exact subtraction.

Rejected: a frame per zone inside one process (every blow, bolt and distance across a line
would convert between frames); f64 in the simulation (all of gm-core).

**As built (2026-12-24).** `gm_land::Ground` holds tiles of one side and one spacing in one
frame. It refuses a set in which two tiles share a place, or a shared edge differs at any
corner (a crack would stand as a wall). Every tile corner is a whole number of units, so a
position near a tile moves into the tile's own coordinates by an exact subtraction.

**Measured (2026-12-24, package WL1).** The same 12,000 sweeps of the three hulls on the
same hills moved 18 tiles of 8,192 (147,456 units: past 144,000, where an f32 is a multiple
of 1/64 too) and 30 tiles of 4,800 (144,000 itself), in x, in y and in both: where the
sweeps' points are the same points there (on a grid of 1/64), the ends differ by at most
1/128 unit, the end's own last rounding, with the same plane and fraction to the bit.
Sweeps from any f32 are not the same sweeps once moved, their points rounded to 1/64: 36 to
119 of 12,000 end more than 1/64 apart, at most 0.48 units, all of them grazing a slope,
which carries a start's 1/128 far along it; every end is open. A walk of 1,500 ticks there
drifts up to 30 units from the same walk at the origin (gm-core's movement rounds every
tick there; at the origin one nudge of 1/128 drifts up to 2.6); it never sinks, and no 32
ticks of it go under 150 u/s. So the frame of one process holds: no region needs to shrink.

**Measured (2026-12-24, package WL2): not for a face at a slant.** Solids moved 147,456
units sweep as they do at the origin (on a grid of 1/64 the same plane and fraction to the
bit, ends within 1/128: section 4). But a body pressing along a wall that is not along an
axis is held by it, far sooner far from the origin: at 30 degrees after 1.2 to 1.4 s at
49,152 and at 147,456 units out, after about 25 s at the origin, in four walks of four. At 1
and 45 degrees and along the axes no walk was held in 30 s at any distance. Why, and what
it asks for: section 4, "held by rounding".

**Cured (2026-12-24, package WL2b).** On land gm-core's slide steps a body off a face it is
held on (section 4). The brief's walks along walls turned 0, 1, 15, 30, 45, 60, 75 and 90
degrees, at the origin, 49,152 and 147,456 units out, pressing at 5, 20, 45 and 70 degrees,
at both rates, 30 s each, four walks a case: none of the 768 is held (before the step, 70 of
them were, in 35 of the 192 cases), and none slides slower than 99.85% of the speed its
slide settles at. So the frame of one process holds for sliding along walls at a slant too.

## 4. Collision: what a land collider keeps

Land answers `gm_core::trace::CollisionWorld`, the one seam every mover, bolt, sight line,
camera, shadow and nav query already goes through; gm-core does not change, but for the
one thing land asks of its slide (`slide_steps_off`, "held by rounding" below). A land collider
keeps the hull tracer's contract to the letter:

1. `Trace` as today: `fraction` in 0..=1; `end` pulled back `DIST_EPSILON` (1/32) along
   the sweep; a unit `plane_normal` with a consistent `plane_dist`; `start_solid` and
   `all_solid` as today; a zero-length trace is a point test.
2. Boxes swept exactly for the `Player`, `Crouch` and `Point` hulls, the crouch on the
   same feet.
3. A floor is a normal with z of at least 0.7. At a crease between two triangles the
   normal reported is one of the two faces', chosen the same way every time.
4. The 18-unit step works on slopes, at a box's foot and at a piece's sill.
5. A box swept over a ridge or into a fold neither catches on the edge nor sinks into it.
6. f32 `+ - * /` and `sqrt` only; no transcendental function, no `mul_add`; cells and
   triangles visited in one fixed order with ties broken by that order.
7. At least as cheap as the hull tracer (the zone's tick budget is 8 ms mean).

Pieces are traced by today's hull tracer at their offset, clipped to their inner bounds.
Boxes are swept as convex brushes with bevels and the same epsilon.

**As built (2026-12-24, `gm_land::trace`, package WL1).** Each cell is two prisms, one of
its triangles and everything under it. A hull's box is swept against each prism made convex
with bevels, Quake III's way with our epsilon: the prism's top and upright sides, the box's
axes (a cap over the highest corner, the axes beside the footprint), and each sloped edge
crossed with x and with y where that plane bounds the prism, each pushed out by the box's
reach along its normal. The box overlaps a prism exactly when its origin is behind all of
them; a brute force in whole numbers finds the same planes for every order of a cell's
heights. One tracer, one epsilon: the boxes at any yaw of 2.2 are the same sweep.

What the hull tracer does, read on `test_room.bsp` and kept by land: a sweep is stopped
only by a plane it crosses into the solid, so a start or an end exactly on a face is open;
the end lies where it is `DIST_EPSILON` in front of the first plane crossed, along the
sweep (at a slant that is farther back than `DIST_EPSILON`: gm-core's own box sweep pulls
back `DIST_EPSILON` of length instead, collide.rs:98-103); if that end is in the solid
after all, it backs up a tenth of the sweep at a time (never, in the 8,306 stopped sweeps
the tests count it in). A start in the solid gives `start_solid`, `fraction` 1 and the
requested end, with `all_solid` when that end is in it too, as
`gm-bsp/src/trace.rs:190-202` gives them; the trait's own comment (`fraction == 0`,
`end == start`) and gm-core's `BoxWorld` say otherwise (section 13). A side two prisms
share is the ground's, so nothing passes between them, even exactly along a cell's line; a
side facing a hole or the end of the land is open, as a face. Arithmetic is f32 `+ - * /`
and `sqrt` in the cell's own coordinates; whole numbers only pick cells; ties go to the cell
first in rows from the south and columns from the west, the lower triangle first, then to
the top, the cap, the bevels, the sides and the axes, in that order.

The seven points, tested in `crates/gm-land/tests` (a test's name says its rule):

1. Holds. On the test room's floor, fold, ramp, ridge and platform built as land, 60,000
   sweeps of the three hulls agree with the hull tracer on `start_solid` and on hit or
   miss; of 11,134 stopped, 11,130 name the same plane with ends 0.00017 units apart at
   most, and 4 at a crease name another face (ends 0.027 apart, every end open in both).
   26,645 started in the solid; the hull tracer gave fraction 1 and the requested end in
   25,934 of them (in the rest its tree finds a later hit), and the same `all_solid` in
   82%.
2. Holds. Dropped anywhere on hills, a box stops where the highest ground under its
   footprint meets its bottom, to 0.0005 units, by an oracle that knows no planes. The
   crouch sweeps as the standing body to the bit: the ground is under the box, so only its
   feet and footprint meet it.
3. Holds for faces. At a fold, and for a point on a ridge, the normal is one of the two
   faces', the same on every asking. A box on a ridge rests on the ridge's line, and the
   face between the two faces of their sum is what it reports (level for a level ridge, a
   floor): the hull tracer's clip hull has that face too, as a bevel. At creases the hull
   tracer itself names faces by its tree, a face it does not touch at times (point 1's
   four).
4. Holds on slopes, not for a rise made of ground. gm-core's step carries a body up every
   walkable slope at the full 320 u/s, at 64 and at 20 ticks a second, and down without a
   stop. But a rise steeper than a floor and lower than 18 units is climbed only when one
   tick's move carries the box's front past its top; else the step lands on the rise's
   face, gm-core keeps the slide and the body stops at the foot (a 16-unit rise 4 units
   wide: 11 of 40 arrivals climb at 64 ticks a second, all 40 at 20; a map's vertical riser
   is always climbed). On the 4 m grid every triangle too steep to stand on rises more than
   130 units across its cell, so the ground makes no such rise; with heights under about 18
   units apart it can. Steps, kerbs and sills are boxes and pieces (2.1).
5. Holds. 11,918 sweeps of the three hulls over rough land (faces far too steep to stand
   on, 40 holes a tile, the seams of four tiles): no end is in the ground (the nearest
   0.0096 units clear), no sweep is in it before its contact, every contact touches it. In
   76,320 ticks of gm-core's walking on hills as steep as a floor allows (both grids, 64
   and 20 ticks a second), no tick put the box in the ground and no 32 ticks went slower
   than 258 u/s.
6. Holds by construction; a test scans the collider's source for any other arithmetic or a
   hashed container, and the answer is the same whatever the order of the tiles.
7. Not to the letter. Nanoseconds a sweep (the hull tracer on the test room, which gm-bsp's
   bench uses, and on the town; land level and on hills as steep as a floor allows), all
   from one run of `cargo bench -p gm-land --bench trace`, Ryzen 9 9950X, load 2.07 to
   1.72:

   | Player hull | room | town | level land | hills |
   |---|---|---|---|---|
   | a tick's step, 5 u across | 27 | 72 | 25 | 46 |
   | the ground check, 1 u down | 44 | 108 | 67 | 91 |
   | a step up a slope, 5 u | 48 | 135 | 29 | 118 |
   | across the room, 450 u | 55 | 64 | 84 | 150 |
   | a second of walking, a tick | 229 | 252 | 320 | 221 |

   For the player, land is cheaper than the town's tracer for every short sweep and dearer
   for the long one (to 2.3 times); against the small test room it is dearer for most (to
   2.7 times). For the point and the crouch on hills the ground check is dearer than the
   town's too (121 against 87 ns, 91 against 71). A body walking costs 0.9 to 1.3 times its
   cost in the town: 64 µs a tick for 200 walking bodies, 0.8% of the zone's 8 ms.

   **Measured again with solids (2026-12-24, package WL2).** WL1's commit and this one
   built and benched alternately on the same machine, twice each, within 16 minutes (load
   2.7 to 13.4, Ryzen 9 9950X, 53 GB free; the lower of the two runs, nanoseconds for the
   player hull; `logs/WL2/37-bench-after-fix.txt`). `street`
   is the bench's street of a city of 1,552 houses with gable roofs on level land, the body
   between the two rows (its `up` a step onto a kerb along the street); `wall` is beside the
   curved wall of 247 mitred stretches, the body walking along it pressing into it, so its
   tick makes the slide's extra sweeps every tick:

   | Player hull | room | town | level land | hills | street | wall |
   |---|---|---|---|---|---|---|
   | a tick's step, 5 u across | 27 | 73 | 27 (WL1 25) | 54 (46) | 57 | 66 |
   | the ground check, 1 u down | 43 | 109 | 77 (65) | 107 (91) | 109 | 178 |
   | a step up a slope, 5 u | 48 | 133 | 29 (28) | 137 (114) | 124 | 65 |
   | across the room, 450 u | 58 | 63 | 83 (83) | 153 (144) | 178 | 283 |
   | a tick of walking | 232 | 250 | 341 (315) | 246 (218) | 467 | 930 |

   A sweep in the street costs about twice one on bare level land and the town's; a tick
   of walking there 1.4 times one on level land and 1.9 times the town's: 93 µs a tick for
   200 bodies walking in such streets, 1.2% of the zone's 8 ms; pressing along the wall,
   186 µs, 2.3%. Found on the way: `LandWorld` became a second caller of the ground's sweep,
   which the compiler then stopped inlining into WL1's world, and a short sweep of bare land
   cost 45% more (30 against 44 ns); the sweep is now inlined into both and a stop takes one
   square root, as WL1's did. Level land's sweeps are WL1's again within the noise; its
   ground check is 12 ns dearer and its tick of walking 8%, the sweeps on hills 6 to 20%
   dearer and a tick there 13%, which nothing in the prism code (unchanged) explains; a
   height kept as a whole number instead of a scale's match, and the inside test inlined
   too, changed nothing measurable. Not cut further.

Rejected: the study's first choice, a box swept against each cell's two triangles as such.
For a box coming from above it meets the same faces, but triangles are a sheet with nothing
under it: a start in the ground, the wall at a hole's edge and the end of the land each
need geometry of their own, which the prism has for nothing, and boxes at any yaw need a
brush tracer anyway (not built: the comparison is the code it would need, not a test it
failed). Every side open, as a floor is (a point exactly on a cell's line fell through
between two prisms, found writing the crease test); prisms overlapped by a small width
(bumps of that width at every ridge); a sorted list of each piece's prisms (slower than it
saved, 2 KB written a piece).

**As built: solids and the world (2026-12-24, `gm_land::world`, package WL2).**
`LandWorld` answers `CollisionWorld` for the ground and the solids standing on it together
(and the pieces, below). A solid is swept by the ground's own rule against its plane list
(2.2), every face open, as a brush's are. Which solids a sweep is put to is a grid of
buckets of 512 units over the land (made larger while there would be more than 4,194,304),
each listing the solids whose bounds reach into it; a sweep visits the buckets its own
bounds reach into and each solid once, in the first of them that holds it. Solids are kept
sorted by their description and each once, so a solid given twice (it is in the files of
both tiles it crosses) is one solid and the answer is the same whatever order they come in.
If a sweep starts in the ground or a solid, the answer is the hull tracer's for a start in
solid (`start_solid`, fraction 1, the requested end, `all_solid` when that end is in
anything). Else the one that stops the sweep **soonest** wins, ties to the ground, then to
the solids in their order; its end is `DIST_EPSILON` in front of its plane along the sweep,
and if it is in anything after all it backs up, as the hull tracer does. Soonest by where
the sweep stops, not by where it enters, because that is what the hull tracer does with a
map's planes (where a sweep crosses a ceiling at a slant just after entering a wall, the
tracer's pull-back from the ceiling stops it first) and what gm-core's `nearer` does; the
stop is before every entry either way, so the end is in nothing.

Measured, `cargo test -p gm-land` (tests named for their rules): boxes at 14 yaws (0, 1,
44, 45, 46, 89, 90, 91, 30, 135, 200.5, 271, -1, 359 degrees): 27,072 sweeps of the three
hulls, 14,638 stopped; gables (ridges along and across, 0 to 146.6 degrees), a roof's wedge
alone, two spires and an eight-sided curb: 15,221 sweeps, 6,775 stopped; 150 solids of every
kind, clip fences among them, sunk into rolling land: 9,087 sweeps, 3,374 stopped. By the
oracle (no planes: each solid's top as triangles from its corners, clipped to the box's
footprint): no end is in anything, no sweep is in anything before it crosses the plane it
is stopped by, and there it touches something; a hit ends
`DIST_EPSILON` in front of its face, head on, at a slant and grazing. A start inside is
`start_solid`; a zero-length trace is a point test. The same answers with the solids
reversed, shuffled and each given twice. Moved 147,456 units in x and y (18 tiles), 9,000
sweeps on a grid of 1/64 name the same plane and fraction to the bit, ends at most 1/128
apart.

Against the hull tracer: the test room's walls, ceiling, pillars, low wall and platform as
solids on level ground (its floor; the ramp left out): of 45,945 sweeps of the three hulls,
`start_solid` agrees in every one (13,856), 21,845 meet nothing in both, and of 10,231
stopped 10,219 name the same plane with ends at most 0.0004 apart; 13 are at an edge or a
corner, where the tracer stops 3 sooner at a corner the sweep passes within `DIST_EPSILON`
of (it goes on past each plane it splits a sweep at from a point `DIST_EPSILON` back on the
near side) and names another face or another end for 10; there land's answer is judged by
the oracle alone and holds. `point_contents` agrees on 28,684 points.

Walking (gm-core's movement, every tick checked by the oracle, at 64 and 20 ticks a
second): along a wall at 7 yaws, pressing into it at 8 and 30 degrees, at least 200 u/s
along it in every half second (60 degrees into it: 100); into corners of 60, 90 and 120
degrees, held there, and out at the full speed when it turns away, also along either wall;
up a 1-in-3 slope into a house at a yaw sunk into it, held on the slope, and along its walls
and round its corners at 150 u/s at least; onto a kerb of 16 units 40 times of 40 and onto
one of 20 never, at 0, 1 and 45 degrees, from 40 places a tick can end. The curved wall of
247 mitred stretches: each of the 246 joints walked past on both sides at both rates near
the origin, 984 walks: no joint holds a body (the slowest quarter second of the others 323
u/s); one walk was held mid-face, by rounding.

**Held by rounding (cured on land: the next paragraph).** A body pressing along a face that is not along an
axis is held by it at times, until it turns away. The hull tracer lets a sweep end anywhere
in front of a face; a body pressing at 20 degrees steps into the face by about
`DIST_EPSILON` a tick, so it comes to rest nearer than `DIST_EPSILON` to it, at times a
hair from it. Every new position is rounded to the f32 grid, which moves the body to and
from the face by up to half a step of the grid at its place; once the body is within that
of the face, its next move along the face rounds into it, the sweep stops at once (fraction
0) and gm-core's slide tries the same move again. Along an axis nothing rounds across the
face: the clipped velocity runs exactly along it. Measured (four walks a case, pressing at
20 degrees for up to 30 s along a straight wall, `far_from_the_origin_...`): at 30 degrees
every walk is held, after 1.2 to 1.4 s at 49,152 and at 147,456 units from the origin, and
after 25 s near it (where the walk passes 2,048 units and the grid's step doubles); at 1 and
45 degrees and along the axes none in 30 s; at 17, 45 and 60 degrees far out a walk
crawls at times (its slowest half second 154 to 194 u/s). Near the origin it is rare (one
walk of the 984). A cliff of the ground at 30 degrees to the grid (3 in 1) held no walk of
four at the origin, at 49,152 or at 147,456 units: its faces are not upright. The hull
tracer keeps the same rule for a map's faces at a slant (not measured: the committed maps'
walls are along the axes, near their origin). Tried and rejected in the collider: stopping
a sweep that ends within `DIST_EPSILON` of a face (Quake III's rule) makes bodies rest on
the very surface that stops them, and a body sliding at 1 degree is held even at the
origin; every other rule tried leaves a body able to come within a grid's step of a
stopping surface. What cures it is a push away from the face after a slide, which only the
mover can give: gm-core's. Tried outside the repository, in a copy of gm-core's mover with
one change (when a bump of its slide stops at once against a plane, the body steps
`DIST_EPSILON` off it along the plane's normal, by a trace, so it never enters anything):
of 96 walks (six yaws, the four distances, four walks), none was held and every one slid
at the full speed, and on the cliffs the same; without the change the same copy held the
same 12 walks as gm-core does (`logs/WL2/39-nudge-experiment.txt`).

**As built: the slide steps off, where the world asks (2026-12-24, package WL2b).** The
architect's decision of 2026-12-24: the cure is gm-core's, asked for by the world.
`CollisionWorld::slide_steps_off` says whether the slide steps a body off a face it is held
on; it is false unless a world says otherwise, and a world that wraps another answers as the
other does (the trait's `&W`, `Composite` for the client's prediction, `EntityWorld` for the
zone). `LandWorld` says yes; the zone, the client's prediction and the bots all walk one. A
bare `Ground` is a test's world and does not step off (a cliff of ground holds nobody); nor
does any map. The rule, in gm-core's slide (`fly_move`): when a bump stops at once (fraction
0) against a plane and the slide goes on along it (the velocity clipped to the face and not
stopped dead), the body is moved `DIST_EPSILON` off the plane along its normal, if a sweep
from where it stands to there meets nothing. A body pushed straight at a wall, whose clipped
velocity is nothing, is not moved: it stands still as before. Measured (`cargo test -p
gm-land`; logs in `logs/WL2b/`, 03 before, 05 after):

- The brief's 768 walks (section 3): none held, before 70. A slide settles where friction (4
  a second, doubled by gm-core's edge friction, whose trace starts in the floor: 13) meets
  the acceleration toward a wish the face clips: pressed at 5 degrees 320.9 u/s at 64 ticks
  a second and 320.2 at 20; at 20 degrees 335.0 and 323.4; at 45 degrees 282.8; at 70
  degrees 136.8. Every walk's slowest half second from 4 s on is at least 99.85% of it.
  The step is taken 0.1 to 78 times a second of a walk, by the case (58 to 63 a second at
  64 ticks a second along the axes, where nothing rounds across the face and a body rests
  exactly `DIST_EPSILON` from it; 0.1 along a face at 1 degree 147,456 units out), and
  moves the body 0.027 to 0.035 units: `DIST_EPSILON` along the normal, rounded. No tick
  ends in anything, by the oracle.
- Pressed straight into a wall turned 0 to 75 degrees for 60 s, at the origin and 147,456
  units out, at both rates, four walks a case: from 2 s on the body moves exactly as before
  the step, to the bit, in all 28 cases. It does not move at all in 27 of them; in one (75
  degrees, 147,456 units, 20 a second) it moves 0.0017 units along the face in 171 ticks,
  without a step and as before: under one rounding of its place (half the f32 grid's step,
  1/128 there).
- Unchanged: a body walked into a corner of 60, 90 or 120 degrees stays there and walks out
  at the full speed; a kerb of 16 is stepped 40 times of 40, one of 20 never; the 246 joints
  of the mitred wall, 984 walks, hold nobody and pass nobody, and now no walk is held
  mid-face (one was); W5's overlapping boxes still hold 29 walks at the outside of their
  turns (a notch 2 units deep, which a step of 1/32 does not free). The walks from the land
  onto the test room's floor and back are the same to the bit with and without the step.
  Every committed map moves a body to the same bits as before the step existed
  (`tests/map_movement.rs`, pinned before the change); through a map that asked, every
  map's walks would move otherwise (296 to 6,082 steps in them).
- Cost, a tick of walking (`cargo bench -p gm-land --bench trace`, `walk/`, the commits
  before and after built and run alternately twice, Ryzen 9 9950X, load 11.3 to 4.9, log 10):
  beside the wall 924 and 933 ns before, 1,060 and 1,090 after (14 to 18% more: a short sweep
  for each step, and both of the slide's tries in a tick may take one); in the street 459
  and 462 before, 458 and 481 after, within the noise; the room, the town, level land and
  hills within the noise.

Rejected: the experiment's rule as it was, the step taken whenever a bump stops at once. A
body pushed straight at a wall is then stepped off it and walks back about every tick (60 a
second at 64 ticks a second, 19 at 20, along the axes too): it moves away by 1/32 and creeps
along the face, 0.0033 units in 58 s at the origin, where one rounding is 0.000004 (log 04).
The cure in the collider (package WL2: Quake III's rule holds more, not less); a frame per
tile for the mover (the hold comes at the origin too); the cure for maps in the same step
(it moves every map's movement: see the pin above; 13).

**The world with pieces (2026-12-24, package WL2).** Pieces join the world's order after
the solids, by name. A sweep that meets the ground, a solid and a piece stops at the one of
the three that stops it soonest, each as it stops a sweep alone, to the bit (the test room
on its pad with a house at a yaw beside it, 24,000 sweeps: 3,168 stopped first by the
ground, 2,825 by the house, 1,600 by the room, 7,795 starting in one of them and so
`start_solid` in the world; none backed up). `point_contents` is solid exactly where one of
the three is, on 60,000 points of every hull where a body can be; a piece's water, slime or
lava are its contents within its bounds.

**After the first review (2026-12-24, review RW1, package RWF1).** The review read the land
cold and attacked it where a random test does not look; its tests are the crate's own now
(`tests/on_the_lines.rs`, `tests/damaged.rs`, `tests/measure.rs` and those named below).
What it found at the collider's edges, and what each fix makes true:

- **A piece's bounds' face** (F1, `piece.rs`). A sweep that is within a piece's bounds for
  no length is not the piece's: one that starts exactly on a face of them and goes outward,
  or passes through one point of their edge, meets nothing of the piece. Before, the hull
  tracer's answer for the whole sweep, outside the bounds, was the piece's: from the test
  room's bounds' east face a point stopped at the room's wall 64 units out and a body 48
  out, and from the North Gate's bounds' faces 50 of 80 sweeps along the road stopped at the
  gate's sky sealing. Now none does (`tests/pieces.rs`,
  `outside_its_bounds_a_piece_is_not_there_for_a_sweep_that_starts_on_their_face`; on the
  built pair, `tests/measure.rs`, `the_north_gate_s_bounds_faces_stop_nothing`: 0 of 80). A
  start on the face where the piece is solid is a start in solid, as before.
- **A sweep to a far place returns** (F3, `trace.rs`). The tiles a sweep's box reaches were
  looked up whether the land has them or not: 2^32 columns of them for a coordinate that is
  not finite, so such a sweep never returned and the zone stood still (to 1e12 units: 12 s
  in the dev profile). Where a piece of a sweep reaches across more than three columns or
  rows of tiles, they are now looked for only within the columns and rows the land has
  (`Ground` keeps them). To 1e9, 1e12 and 3.4e38 units, to infinity and to a coordinate that
  is no number, along an axis, at a slant and down, for a bare ground and a world with a
  solid: each sweep, the sweep back and the point test there return within 0.04 s
  (`tests/far.rs`, `a_sweep_to_a_place_far_outside_the_land_returns`). What a sweep to a
  place that is not finite answers is not defined, on land as on a map; that it answers is.
  Every other sweep is the same to the bit, and costs the same: the lookup is made only for
  such a box (made on every sweep it cost a short one on level land 2 ns of its 29;
  `cargo bench -p gm-land`, five runs each way at load 18 to 24, the lowest of each: the
  body's step on level land 33.1 ns before and 29.2 after, on hills 54.0 and 54.7, its
  ground check there 108.0 and 110.4: nothing the machine can show).
- **A piece far from a sweep is not asked** (F4, `world.rs`). The world keeps each piece's
  inner bounds side by side as four numbers and asks them first, for a sweep, for a point
  and for a piece's water; and where no piece is near a sweep, none is asked for the water
  at its end. Before, every piece of the land was looked into on every sweep (its bounds
  made from six whole numbers each time), twice on a sweep that met nothing. The review's
  measurement again (`tests/measure.rs`, `measure_what_far_pieces_cost_every_sweep`: level
  land, the pieces 4,000 units and more from the body; release build, Ryzen 9 9950X, load 14
  to 20, the lowest of four runs, ns):

  | far pieces | a tick's step, before | after | the ground check, before | after |
  |---|---|---|---|---|
  | 0 | 44.3 | 44.2 | 107.5 | 102.4 |
  | 1 | 45.6 | 45.1 | 107.9 | 102.2 |
  | 10 | 57.9 | 47.6 | 111.1 | 103.5 |
  | 50 | 118.4 | 57.9 | 144.8 | 118.4 |
  | 200 | 354.9 | 108.8 | 266.0 | 171.3 |

  A far piece costs a sweep 0.3 ns where it cost 1.6 (0.8 on a sweep that stops): with 50
  pieces in the country a body's step costs 1.3 times what it costs with none, before 2.7
  times. The answers are the same to the bit (the crate's piece tests). It is still a list
  walked from end to end; when the country has more pieces than some fifty, they go into
  buckets as the solids are (not built: the solids' grid of 512 units would cost a
  country's few pieces megabytes, so it wants a bucket side of its own).
- **The oracle judges a point** (F8, `tests/common/mod.rs`). Point 5's claim was not shown
  for the point hull: the oracle shrinks a box's footprint so that touching a cliff is not
  being in it, a point's footprint shrunk is inside out, and its depth was minus infinity
  wherever it was, so a third of point 5's 11,918 sweeps were judged by the collider alone.
  A point is now judged by the ground under it, and the same 11,918 sweeps pass with it
  (the nearest end 0.0096 clear, as before). The review's own check has joined them
  (`tests/property.rs`, `no_point_sweep_ends_under_unbroken_ground_or_names_an_upright_plane`):
  points swept over the same rough land without its holes, mostly shallow as a bolt flies,
  judged by the height under the point: of 400,000 (the ignored full count; the suite runs
  20,000) 108,385 stopped, none ended under the ground, none passed through it, none named
  an upright plane. So point 5 holds for a point too.
- **A tile that has not come stops a sweep at its side** (F6: the architect's decision of
  2026-12-24, as the review recommended). A world can be told the tiles its land lists (a
  manifest's): `LandWorld::with_listed`, `Ground::with_listed`; `LandDir::world_of`, a
  world of some of a land's tiles, tells it. A tile the land lists and the world does not
  hold (`Ground::unheld`) stands solid over its whole square at every height until it
  comes: a sweep that reaches it is stopped at its side, `DIST_EPSILON` before it, by an
  upright plane facing the held land, as by a wall (a body's box with its face there, a
  point at the side itself); a sweep that starts in it starts in solid; a point in it is in
  solid. So a body walking toward land that has not arrived stops at the edge of what its
  world knows, slides along it and walks back, and a bolt, a sight line or a camera's ray
  does not fly through the hill that is on its way; a client's prediction waits there
  instead of falling, and is right again when the tile comes. **A place the land does not
  list is open, as the land's end has always been**: a body walks off it and falls. A world
  that holds every tile its land lists (the zone's, a bot's, `LandDir::world`), or was told
  nothing, has none, and answers as before to the bit.
  The sides: one that faces held land or the land's end is open, as a face (a point exactly
  on it is outside, and may move along it); one that two such tiles share is closed, as a
  side two prisms share, so nothing passes between two of them, even exactly along their
  line; and the side of a held tile's ground that faces one is the ground's and its (closed),
  so nothing passes under the wall's foot along the seam either. In the world's order of
  stops they come last: the ground, the solids, the pieces, then these.
  Tested (`tests/unheld.rs`; two held tiles of a land that lists six): a body walking east
  and north stops within 0.1 units of 16 from the side, standing, at 64 and 20 ticks a
  second, slides along it at a slant and walks back 250 units in a second; a bolt and the
  two bodies' boxes swept at the side stop `DIST_EPSILON` before it and name its plane; a
  sight line of 6,144 units at a slant and a look down from 60,000 units up end at it; a
  point along the line two such tiles share is stopped; under the side's foot is solid; no
  body passes the corner where three of them meet the held land; to 1e9 units, to infinity
  and to a place that is no number every sweep returns (F3's rule: the tiles looked for are
  the land's); the land's end south and west is open, a body walks off it and falls to the
  same bits as in the world told nothing, and 12,000 sweeps that keep a body's reach from
  the tiles that have not come are answered as by that world, to the bit. **The same bits
  as before** (`tests/bits.rs`): a digest of every number of 54,000 traces (rough ground
  with holes; solids of every kind on rolling land; through a piece) was taken on `main`'s
  gm-land before this package and is pinned: the same after it, and the same for a world
  told its land's tiles that holds them all.
  Cost (release, Ryzen 9 9950X). A world with none (the zone's): one comparison a sweep;
  `cargo bench -p gm-land`, `main`'s binary and this one run alternately seven times at load
  17 to 50, the lowest of each, ns: a point's step on level land 28.1 before and 29.1 after,
  its ground check 78.9 and 81.0; the body's 27.1 and 28.2, 79.5 and 78.5; on hills a
  point's 52.7 and 52.4, 132.1 and 133.7; in the street 63.6 and 63.4, 114.4 and 113.7;
  beside the wall 69.0 and 71.2, 187.4 and 189.2: a nanosecond on the shortest sweep, no
  more than the machine's noise elsewhere. (Asked with a call on every sweep, or with the
  ground's own answer kept across the question, it cost a short sweep 3 to 12 ns; the
  question is asked before the sweep and answered apart.) A world with some (a client's
  window: nine tiles of a land that lists 1,482, as the pair's sheet does;
  `tests/measure.rs`, `measure_what_tiles_that_have_not_come_cost_a_sweep`, load 7): a
  tick's step 49 ns told nothing and 81 told, the ground check 94 and 132, a sight line of
  1,750 units 528 and 562: some 30 ns a sweep, a search of the sorted list, for the one body
  a client predicts and its camera's rays. Not built: a table of the listed tiles indexed
  by column and row, which would make it a few ns, should a client ever sweep by the
  thousand.
  Rejected: open air for both, as it was (a body falls off a tile that is late, and is
  corrected every tick until it comes); every client holding the whole sheet's ground (26
  MB resident for the pair: not a phone's share); the wall as tall as the neighbours'
  ground only (a bolt or a look over it would see through land that is on its way); a new
  field of `Parts` for the list (every maker of a `Parts` would have to name it: the zone,
  the tools and the client make theirs field by field).

**The client's world (2026-12-25, package WL5; narrowed 2026-12-26, below).** The native
client's world holds every tile of its land, in a zone and offline, whatever it draws (the architect's, 2026-12-25,
after the tester's walk: where the land ends is the land's to say and not the far
plane's; the pair's world is 27 MB; until tiles are loaded by the eye's place). Before,
the offline client held the tiles within the far plane of its start and a body that
walked past them fell for ever (the tester: 260 m before the South Bridge on the software
GPU, z to -69,073 and falling). The client's world is also told its land's tiles
(`Land::open`, `gm-client/src/land.rs`): a world that holds them all answers as one told
nothing, and one that one day holds fewer stops a body at the side of a tile that has
not come. So the client's collider is the zone's own, made of the same files in the same
order. A test of the client's holds the two to the same bits over 5,292 sweeps of a body
and a point (down onto the ground, level through a house on two tiles' shared edge and a
tower, slanting off the land's end; 2,000 and more stopped) and over 512 ticks of
gm-core's movement with jumps and turns; another opens a land of two tiles about a start
in one, finds one tile meshed and walks a body over the other to the bit where it walks
on the land opened whole. The walk of section 8 is the measurement on the pair: 2,484 m
from the fork of the roads through the gate's piece to the Great Square, 16,950 snapshots
of the zone, no correction.

**Since 2026-12-26 (package K7, as the brief allowed)** the client's world holds the
tiles within 12,288 units of the body, twice the 6,144 within which the zone sends the
bodies the client predicts and places, and is made again about the body, on a thread of
its own, as soon as a tile within that reach is not held, of the tiles within it and a
tile's side (`land/stream.rs`). Made of the same files in the same order, it answers as the
zone's world wherever both hold the land; a tile it does not hold is still a wall (above).
A body at a dash (1,600 units a second at the most) is seven seconds from that wall when
the new world is asked for, which takes milliseconds; a body moved further in one frame
than 4,096 units (an arrival) has its world made before the frame. Rejected: the whole
land's collider (27 MB for the pair, four and a half times that for nine zones); a world
that takes tiles in and lets them go one by one (gm-land's world is made whole and sorted,
and a second way to make it is a second way to differ from the zone's).

**A held move follows the ground (2026-12-27, package K18).** On a land, gm-core's mover
takes a rule that maps do not (docs/SKILLS.md 3.1). While a Dash or a Charge lasts, and for
any body faster than 360 u/s, no clip gives the body vertical speed beyond the frame's own.
A face steeper than a floor is a wall to the held move. Until then a dash turned a slope into
height: 1,003 units up a 45 degree slope in two seconds (a walker: 517) and 1,363 up a 60
degree face. Now: 657 and 27. The mover knows a land by the same answer the slide's step
asks for (`slide_steps_off`), so the zone and the client's prediction take the same branch,
and every map moves as before, to the bit. Mountains and walls by the gates are now judged
against a dash that cannot climb them. A jump is as before. The Leap is within 3% of
before on walkable ground and climbs a face a quarter less.

**No climb up a face, on foot or in the air (2026-12-27, package K19, item 0).** On a land
no sweep of gm-core's mover gains upward speed from a clip against a face steeper than a
floor (a normal under 0.7) beyond the frame's own: such a face, met by a sweep it would turn
upward, is a wall to it (the held move's world of K18, now every frame's on a land), so a
body slides down or along it. Until then a body that held forward into a face climbed it in
the air: each tick its 30 u/s of air control, clipped into the face, gave it vz = 30 tan(a) -
12.5 tan(a)^2 against gravity at 64 frames a second (about 18 u/s at 50 degrees; every face
under 67.4 degrees), so a newcomer on foot walked round the west end of the Narrows' wall and
off the valley's south-west corner (review RV14, finding 1). Held forward for a minute against
a face of 50, 56, 60 and 67 degrees a body rose 1,092, 1,029, 875 and 89 units; now nothing,
and a jump into it rises the jump's 43.5. What it leaves as it was, to the bit: a jump up a
walkable slope (the steepest floor, 45 degrees, is walked up as before; the jump of 37 degrees
keeps the speed the slope gave it, as it leaves the ground), a jump onto a ledge (a ledge's
side is upright: no clip lifts), a fall along a face (it slides down as before); a body thrown
by a blow into a face no longer rides up it (1.1 units at 60 degrees before). On a map every
move is what it was, to the bit (the arena's duels are the balance record). Rejected: the cure
in the air alone (a body walking into a face of 56 degrees still rose 40 units: the ground
frame's clip launched it, then it fell), and a floor's limit raised for the flood instead
(closing the valley by land would mean cutting its whole ring of mountains to faces over 67
degrees).

**What the cure took from a body, and what holds it now (2026-12-27, review RV15, board card
TB-79).** The sentence above is corrected: a body that presses nothing, or presses at 60
degrees or more to the face, slides down or along it; a body that holds forward *into* a face
of 50 to 67 degrees stops and hangs on it (let fall from 150 units over the face it stops 36
units under where it met one of 50 degrees and 55 under one of 60, creeping up 0.5 to 2.4
units a second), and is on the floor within half a second of letting go. And between faces
steeper than a floor (a pit, a gully, the gap behind a building set against a bank) a body
has no way out of its own: it is never on ground there, so it cannot jump, and the air's
climb was the way out. Three things hold it.
*The zone.* A body at rest on no floor for three seconds (two looks of the water's, 2.3,
less than a unit apart; not deep) is set down at its dry place, where it last stood, and
told `said.no_footing`, at most once in five seconds; while it is held the hub is told that
place, as for the deep. It is not at rest in a fall or on a slide (the slowest slide
measured, forward held into a face of 70 degrees, goes 12 units a second; the line is 4).
This is the rule for every zone and for the hang (nobody stands on a cliff out of a
fight's reach for longer than three seconds). A test walks a body by the mover's own steps
into a made pit of four faces of 56 degrees: it rests at the point, and is set down on the
level it left (`gm-server` `zone/water.rs`).
*2026-12-31: three seconds of the body's own frames (TB-240).* A body runs no step without
a frame, and a body is on the ground for the zone only once it has stepped: until its client's first
frame (16, "Not yet in"; a browser fetches the land first, seconds long) it rests on no
floor where the zone put it. Counted in the zone's ticks, every client that sent nothing for
three seconds after it entered was set down at the rest place nearest to it (it had no dry
place yet), 88 m off on the monastery's land for a browser on the software renderer. Now the
three seconds are counted in the frames the body runs; a mind's body runs one a tick, so
for minds nothing changed. A test over real UDP has a client send nothing for six seconds
after it enters: it stands where it was put (`gm-server` `tests/on_land.rs`). Rejected:
leaving a body that is "not yet in" out of the look, since a client whose frames stop
mid-jump on a slow line is as still and was set down as well; the deep's second (2.3)
stays in the zone's ticks, since a body there is deep whether or not it steps.
*`land check`.* The shut valley's flood (16) followed a slide off reached ground to where a
body stands and let the slides that end in a low place between faces drop without a word.
Now gm-core's mover is asked at each such cell: a body let down there slides on to a floor
(from where the flood goes on, if it had not been there), or a walk or a jump takes it to
one (forward held in eight headings, with and without a jump every 20 frames, 6 s each), or
it is held, and a held cell is a fault. On the country (pin `0x2dcb96d5ee8800cd`): 1,375
cells; from 1,364 the body slides on to a floor, none where the flood had not been; from 2 it
walks out; in 9 it was held, one place: behind the Dungeon's door in the Old Quarry, between
the door's back and the cut face of 56 degrees, 238 units long (a body that walked down from
the quarry's top slid in, its feet at 8,208 u, and stayed). Cured in the land: a block
behind the door's front, built into the face, its top level with the door's (`boxes.csv`,
"back; built into the face", 448 by 192 units): 1,366 cells, none held, on first, lake and
country; the three counts of solids one more; the pins taken again.
*The land's tools walk as the zone does.* `gm_core::sim::keys_move` is `step_mover`'s own
movement of a body with nothing but its keys, and `land check`'s walk out of the water,
`land nav`'s walk and the probes' shots call it (they called `player_move` bare, and still
climbed what a body no longer climbs: review RV15, 3). A test holds it to the zone's body
frame for frame (`gm-land` `tests/held_move.rs`). `land check` on the country says the lines
it said, to the number.
The review's three scans, run on the country (release, the valley's zone): `rv15_5` (grid
256 u): 106,187 places, 8,904 on a face, 7,636 slid to a floor in 20 s, 459 places of rest
on no floor, 448 of them with no way out in sixteen ways now and 441 before the cure (the
mountains' own folds, which no body reaches; what a body reaches is the check's rule
above). `rv15_4` (grid 600 u): of 133,544 links of the minds' net that are no drop, 1 is
walked as on a map and not now, 1 the other way, 21 by neither: the review's guess 5 (a
ridge between two floors met as a wall) is one link. `rv15_8`: an old client's prediction
against the new zone on 69,312 walks of 4 s: 11,827 of 17.9 million frames more than 4 units
apart (0.07%), the farthest 98.8: corrections only, and the switch-over ships one build.
Rejected: the review's cure of the hang in the mover (the bump after a laid-level one given
its true plane: it changes every frame against a face on the zone and in the prediction, and
the K19 record, for a case the zone's rule ends in three seconds); a jump from a rest on a
face (it climbs 43 units a jump); filling the fold by the ground (at 128 units between the
ground's corners the ramp behind the door's back leaves a wedge 64 units wide at any
height); the rule for clients' bodies only (a creature knocked into a fold would stay).
Not done: finding 4 (the fastest body leaves the ground on floors of 37 to 44 degrees and
climbs them slower than a slower body) is the owner's call (TB-95).

## 5. The border between zones (proposed)

**Regions are data; the first version runs the country in one zone process.** A process
owns one or more regions of the grid and a file says which. With one process a zone's line
hands nothing over: a blow, a bolt, a pursuit, aggro, a party, a squad and a trade work
across it with no new rule, and "exactly one place" (docs/HUB.md) is untouched: crossing a
line is a save of the region the body stands in. The client holds the tiles around the
body and one connection.

Where two processes meet (a **seam**) is designed (study W2 of 2026-12-24, section 6: a
second, watch-only connection to the neighbour, the body's state pushed through the hub,
no hang-up) and is built only when a measured crowd needs it, at the narrowest places: a
city gate, a pass. It is not part of the first version.

How the City holds more than 64: the cap is a default of the process, each client is sent
at most K bodies (section 6), and beyond one process's measured ceiling the country runs
in more than one copy, as zones are sharded today (PLAN.md 2.2).

**The City's three answers on the built country (2026-12-27; the numbers are section 11's,
"The measures the order asks").** *How it holds more than 64.* `gm-server`'s cap is 64 by
default and a flag (`--max-players`); the land's stack passes 256. With 64, 128 and 200
bodies on the Great Square, the densest place there is, one process ran its tick at 0.5,
0.9 and 1.2 ms at the mean and 1.4, 2.4 and 3.4 ms at the p99 (lines 8 and 12 ms), sent
11, 16 and 19 KB a player a second (line 30) and held 128, 176 and 220 MB (line 512 MiB):
at 200 in one place nothing is past a third of its line, and what a client is sent stops
growing at the 96 nearest (the sky's count: 31 and 103 others cut at 128 and 200). So the
answer on the numbers is the cap: the City holds 200 in one process, and the two-test-zone
measure of 2026-12-25 (600 in one place inside every line) was not taken again on the
country. *What a street view costs.* 3.2 to 5.4 ms at the median and 3.7 to 6.4 at the p99
on the integrated GPU at 1080p, 12 to 14 ms on the software GPU at 720p, with the 8,654 row
houses: a third of what the valley's heart costs, where the trees are. *Whether walls and
houses cut what is drawn and sent.* They do not, and at these numbers need not: the land
has no visibility set, what is drawn is cut by the range and the view, what is sent by the
nearest 96 and the far radius (6). **The one decision this leaves to the owner**: the cap
the City is served with (the stack's 256 stands until he says otherwise; 200 is what was
measured on the country, 600 on the pair), and with it whether a second copy of the country
is ever started before that cap is reached. Nothing is built for it here. Not measured: a
browser's frame and memory with 200 bodies in view (the WebGL2 module holds 61.1 of 64 MiB
on the empty Square, 11).

One tick rate and one content pack for every region a body can walk between.

**As built: a zone on land (2026-12-24, package WS1).** `gm-server --land DIR` in place of
`--map PATH`: the land's directory is read once and whole (`LandDir::world`), and the zone's
world is a map or a land (`ZoneWorld::geometry`). The simulation, the minds, the arrivals and
the sight statistics trace it through `CollisionWorld` as they traced the map, so every map's
results are what they were (gm-server's and gm-core's tests, no pin changed); only who is sent
whom reads the map itself (section 6). Measured (release build, Ryzen 9 9950X, load 18): the
pair's 1,482 tiles, 16,832 solids, its piece and 134 places are read in 0.09 to 0.13 s, and the
zone holds 31.6 MB resident after it (36 MB at its peak over a run of two seconds). The places
are the manifest's `PLAC`, read by gm-bsp's readers as a map's entities are: the pair's 32
spawns (W5's 31 `gm_spawn` and the start). A piece's own entities are not read: the North
Gate's `gm_spawn`, there for `map check`, is no spawn of the land. A body arrives at its
saved position (the hub's, where it is a place to stand), else at a `first` spawn, else at a
spawn of the places named by `--arrive-at PLACE,...` in turn (a place is a zone of the land,
whose outline holds the spawn, or a `gm_area`, whose box does), else at the first spawn: never
at a random spawn of the country, as a map's arrival is. The arrival is put at the first free
spot within 160 units of the spawn, as a journey's first arrival is (spread over the place since
package WS2: below). Not yet: the hub's record of a place on land, where a body gets up after
dying (a random spawn of the land, as on a map), creatures and their minds (`--squads` is
refused on land: WORLD.md 7). A bot cannot ask for its place: `Hello` has no field for one
(section 13). (The first two and the spreading came with package WS2, below.)

**Where a body gets up on land (2026-12-25, package WS2; study W6 5.1 and its E3).** On a map
nothing changes: a body gets up 3 s after it fell (`RESPAWN_MS`; in an encounter when its party
is out, COMPANIONS.md 9) at a free spawn of its team, at random. On land it gets up after the
same wait at **the rest place nearest to where it fell**, by the distance on the ground's plane
(x and y: a hill's height counts for nothing), facing as that rest place's spawn faces:

- **A rest place** is the spawns that carry one `rest` key (the valley's `r1` to `r11`: W10's
  answer 13); the mean of their places is its middle, which the distance is measured to. A key
  that begins `from:` names the arrivals at a door (W6's E4, `from:dungeon`), and a spawn keyed
  `first` is a newcomer's alone: neither is a rest place. **A land none of whose spawns names a
  rest place** (the test pair: 32 spawns, no `rest` key, no campfire, no shrine) has each of its
  other spawns as a rest place of its own.
- **Never inside a fight's reach if another is as near.** A rest place is in a fight's reach
  when a living body that dealt or took damage within the fight lock (the ten seconds of
  `gear_after_fight`) stands within 1,536 units (48 m) of its middle: a little beyond the
  longest reach of the content's abilities (1,500, the farthest bolt) and a companion's sight
  (1,400). When the nearest is in one, the nearest of the rest places no more than 1,536 units
  farther that none reaches is taken instead; when every one of those is in one too, the
  nearest. "As near" is a distance and not a share: a share would forbid the step aside where it
  matters most, a body killed beside a rest place by somebody standing on it; the distance
  bounds the longer walk back at five seconds.
- **Where in it**: the first of its spawns where a body can stand (open space, ground within 96
  units under it, nobody there: what gm-core's `spot_near` asks); when every one is taken, a
  free spot round them, as an arrival's (below, "Arrivals spread").
- **The rest of the respawn is gm-core's**: the pools, a pending build, the cooldowns, what is
  in the guns and on the bar. The zone stands the body at its rest place in the tick it gets up,
  before any snapshot shows it and before any rewind can find it (gm-core's history holds the
  living only and is written before the respawns). Creatures and companions get up where their
  minds put them, as before.
- **Only a body that fell is moved** (2026-12-26, review RV2, F1): gm-core tells a living
  body's change of build and a game master's respec as a respawn too, and those stand where
  they are. Until then such a body was stood at the rest place nearest to it.
- **Only a human's fall is kept** (2026-12-27, review RV6, 9): where a body fell and the rest
  spot it is saved at are worked out and kept for a human's body alone; a creature or a
  companion gets up where its mind puts it, and what was kept for one (a trace a spawn, an
  entry nothing removed) was never read.

**A return to land (2026-12-25, package WS2; docs/HUB.md 3.11).** A character that left the game
on the land arrives where it stood, facing as it faced (the hub's record: `pos_zone` names the
zone on land, `position` and `yaw` are in the land's one frame), when a body can stand there now
(open space, ground within 96 units under it, nobody there); else at the rest place nearest to
that place, by the rule above. A newcomer's first arrival is at the land's `first` spawns (the
pair has none: there the places of `--arrive-at`, else the first spawn). On a map nothing
changes: a saved position is resumed when it is open space, whoever stands there.
A character that leaves while down is saved at the rest spot it would have got up at (the one
nearest to where it fell when it fell), not where it fell (2026-12-26, review RV2, F5): it came
back standing where it fell, with full pools.
When the place is open ground and only a body is in the way, it stands beside it, at a free
spot round it as arrivals are spread (below), facing as it faced, and goes to the rest place only
when none is free within 640 units (2026-12-26, the architect's, review RV2, F6). Rejected: the
rest place for a place another body stands on (until then the rule: the player lost the place,
and after a zone's crash two saves up to 30 s old can overlap).

**Arrivals spread (2026-12-25, package WS2; review RW2, F3).** An arrival on land with no place
of its own is put at the first free spot near each spawn of its place in turn (gm-core's
`spot_near`'s 33 spots, the point and rings to 160 units), from the spawn after the last
arrival's there, then on rings farther out round each, every 48 units to 640: a free spot is
open space, reached from the spawn in a straight line, with ground within 96 units under it and
nobody in it. With no place named it is the spawns within 1,024 units of the land's first spawn
(on the pair, the West Pass's three), from the first of them every time: the stack's newcomers
stand round the first spawn, 48 units apart. Only when all of that is taken is it put on the
spawn itself, inside whoever stands there, as before. A newcomer's `first` spawns and a rest
place (above) are spread the same way. Until then an arrival looked round one spawn only, and
once its 33 spots were taken it was put on the spawn's own point: of 600 arriving at once in the
Great Square, 136 stood inside an earlier one (the review's test; at the review's commit 150 had
not come 64 units from it ten seconds later, held by the body they stood in, which gm-core lets
go since main's 70fc45bd).

Rejected: the rest place last sat at (W6 5.1: state to keep, and a "set your home" chore); the
nearest by path (a cost for nothing on open land); a share of the distance for "as near"
(above); holding a land's dead in gm-core and raising them with `Zone::revive` (it makes a new
body, whose guns would come back loaded and whose bar would come back empty: MODES.md 11.2 says
a respawn refills nothing); a place on land saved by the zone and not by the hub, and an arrival
point the client chooses (the architect's, 2026-12-25).

Rejected: one geometry trait object for the zone's world (`Box<dyn ...>`): the PVS and the
leaves are a map's alone, and an enum says which one the zone has where it matters; a random
spawn of the land for an arrival (W2 2.6: "a random place in 3 km").

Rejected: a process a zone with a seam along every line (twelve lines, each kilometres of
open ground, a second connection and rules at the line wherever a player walks).

To measure before this is decided: section 11, "the ceiling of one process".

## 6. Who sees whom in the open (proposed)

Under an open sky the PVS culls nothing (the town's rows hold 99.6% of its open volume).
On land a client is sent: its own body, its companions and whatever is within 128 units, as
today; then at most K = 96 other bodies within `R_far` = 6,144 units (192 m), its party,
its target and whoever it fought first, then the nearest. The update bands stay.

What answers seeing through a hill or a city's wall is a table the land's build makes, in
the spirit of the PVS: for each cell of 64 m, which cells within `R_far` can be seen from
it over the ground and the boxes. The zone sends a body only if its cell is in the
viewer's row. Inside a piece the piece's own PVS cuts further.

Rejected: a line of sight traced per pair at run time (PLAN.md 1.2 rejected it for its
cost and its pop-in); distance alone (everything within 192 m through any wall).

**As built, without the table (2026-12-24, package WS1, `gm_server::sky`).** On land a client
is sent: its own body; its companions and every body within 128 units of its eye
(`TOUCH_DIST`), as on a map; every bolt and area within `R_far`; and of the other bodies within
`R_far` (and within their stealth radius, as on a map), at most `K`: its party, its target and
whoever it struck or was struck by within the fight lock (the zone's ten seconds of
`gear_after_fight`) first, then the nearest, ties by entity id, so the same crowd is always the
same choice. `K` = 96 and `R_far` = 6,144 units unless the zone is told otherwise
(`gm-server --sky-k N --sky-far UNITS`). The distance bands are as before. The datagram's 1,100
bytes drop the farthest first, as before, but on land a drop frees what the record cost (F1) and
the cap goes in the choice's order from its end (F4; review RW2, 2026-12-25, PROTOCOL.md 1): the
bodies of the count go first, farthest first, and the party, the target, the bodies fought, the
companions and those within touch last. On a map the cap is as it was. Squad sight is a map's
(the companions' PVS rows); on land the companions are sent anyway. On a map the PVS rule is the
same code, to the bit. A zone's report says, a window at a time, how many other bodies a
snapshot carried (counted after the cap since 2026-12-25), how many a client was sent that it
was not sent the tick before (a second), how many the count cut, and how many the cap dropped;
with `--sky-probe`, of the bodies sent, the share that no line of sight from the eye reaches
(the game's own `sees`, to the centre and to the head; one client a tick, in turn). Tests
(`cargo test -p gm-server --lib sky`, `--test on_land`): of a crowd the nearest `K` and the
farthest dropped; a party member, a target and a body fought kept before 200 nearer; the
companions and those within touch besides `K`; the stealthed and the far left out; ties; two
groups 7,000 units apart, each sent its own and not the other, over real UDP. What it costs and
what a wall would save: section 11.

Rejected: keeping a body sent for a while after it drops out of the `K` (W2 3's hysteresis):
not without a number for what the churn costs, which section 11 now gives; the rule as decided
first.

**The full band by rank (2026-12-25, package WS2; a measurement's switch, off).** With
`gm-server --sky-full N` (`OpenSky::full`; `SKY_FULL=N` in `scripts/check-land-swarm.sh`), of
the bodies a client is sent within the full-rate band (512 units) only the nearest N are listed
every tick, the others in the band at the half band's interval, as if they stood 1,536 units
away; beyond the band, and on a map, nothing changes. A zone's report says how many bodies a
snapshot had within the band (`full_band`) and how many of them the rank listed at the half
band's interval (`full_halved`). It stays off (N = 0: by distance alone, as on a map), for two
reasons. The client reckons a body's band by its distance (gm-net's client: the distance and
`BAND_DOUBT`'s 128 units): a record that a snapshot carries forward unchanged is to it the
body's state now when that band lists the body in that tick, so a body within 384 units that
the rank put at the half band's interval would stand still for the client every second tick.
Shipping it needs the client to reckon the rank as the server does, or the band in the record:
gm-net's and the client's, not the zone's. And where it was meant to cut, it cuts nothing
(section 11): at 600 in the Great Square a client has some 20 bodies within 512 units, so the
nearest 32 are all of them, and most of a tick's records are of the 76 others it is sent, at the
farther bands' intervals. Tests: `cargo test -p gm-server --lib sky` (the rank's threshold) and
`--test sky_cap` (60 walking bodies within the band: the nearest 32 listed every tick and the 28
others every second tick, 481 bytes a snapshot down to 332).

## 7. Navigation and minds

The grid of 32-unit cells is kept, in tiles: a tile is 65,536 nodes, 8 to 13 MB and 0.15
to 0.2 s to flood (computed; measured below: 1.1 to 1.3 MB and 0.2 to 0.25 s), built when
first needed, shared, and dropped when nothing uses it. A flood says when it was cut short.
Long ways (a bot across nine zones, a signpost's road) go by a coarse graph of tiles and
roads. A creature's post, leash and camp are inside its tiles.

**As built: nothing stops without a word (2026-12-24, package WN1).** A map's whole grid
(`gm_nav::NavGrid`) stops its flood at 400,000 nodes and a search at 200,000 expansions, as
before, and now says so: `NavGrid::cut`, and `NavGrid::search`, which answers a way, no way,
or gave up (COMPANIONS.md 7). `map check` faults a cut flood. Every map's grid and ways are
what they were, to the bit (below).

**As built: the grid in tiles (2026-12-24, `gm_nav::tiles`, package WN1).** A tile of the
grid is a tile of the land: its side over 32, at most 256 cells a side (a cell's index is a
`u16`; the pair's tiles of 8,192 units are 256). Its nodes are found by the map's flood
with the map's rules, the very functions (the lift, the sweep across, the settle, the
drops, two floors a cell 28 units apart), bounded by the tile: a link that leaves it is
kept as an **exit**, the height of the floor it lands on beyond the edge, and a way crosses
it where the neighbouring tile has a node on that floor, so the flood on each side says
where the edge is crossed. The flood is seeded at the places that stand in the tile (spawns,
the start, creatures' posts), then at the ground of every one of its cells that no floor
has yet (`LandWorld::ground_at`, a body's origin 24 over it), then at its **entries**: the
floors of it that a neighbour's flood leads onto and its own did not reach (the half of a
platform whose stairs are in the next tile). The first two seeds are the world's and the
tile's alone, so what is found from them is the same to the bit whichever tiles were built
before; the store remembers every entry it sees and builds a held tile again when a new one
reaches it, so once the tiles around a floor have been built, every build of its tile has
that floor. A tile is stored by cell, row by row, its floors in rising order: a node is its
height (f32), its cell (u16), eight links of a byte (the floor of the neighbouring cell, an
exit, or none) and a byte of drops, about 20 bytes a node with the cells' index and the
exits. Its flood stops at four floors a cell on average and says so. One store a process
(`Tiles`) builds a tile when it is first asked for, shares it (`Arc`), and drops it when
nothing but the store holds it (`drop_unused`); a `Hold` keeps the tiles around a point. A
search on the tiles (`TiledNav`) is the map's A* with its estimate, its costs and its cap,
building the tiles it reaches; `nearest` and `walkable_line` are the map's rules across
tiles.

2026-12-27 (package K11): the estimate is the distance across and the height as the two sides
of a right angle, not their sum (COMPANIONS.md 7): on the valley's hills the sum looked at the
same nodes again and again, and nothing that walks by the tiles found a way from the Gateway
into the church (2,000,000 nodes looked at inside fourteen tiles; the piece's doors were never
the fault: from the court before the west door to the altar the way was 85 nodes before and
after). Now a newcomer bot's way from the Gateway's first spawn to the Rite's goal is 1,624
nodes, 1.93 km, 1,030,701 looked at; into the cloister by its slype 2,615, the smithy by its
front 300, through the North Gate 1,162 (`cargo test --release -p gm-bot --test church --
--ignored` with `GM_LAND` the first build). Rejected: the church's west door widened, its
nave's floor seeded from a place, and the long way's cap raised.

Measured (`cargo test -p gm-nav`, a land of three by three tiles of 1,024 units small enough
to flood whole: rolling hills, a cliff, a level ground with the test room on it as a piece
across the edge between two rows, a house at 23 degrees across a column's edge, a wall with
a door across a row's, a wood of 36 trunks, a kerb, and a platform across a column's edge
whose six steps are all in its western tile): the map's flood of the whole land, seeded at
the same places and every cell's ground, makes 9,333 nodes and 72,170 links; the tiles make
the same nodes, cell for cell and floor for floor, and the same links with the same drops,
4,439 of them across an edge; 60 nodes of the platform's eastern half come from entries. 376
of the nodes lie in a ring of cells just outside the land, where a body's box rests on the
land's very edge, which the collider leaves open as a face (section 4); the tiles beyond
the land have them from their entries alone. Heights agree to 0.00003 units (1,149 of 9,333
differ, by a few steps of the f32 at that height): a node's height is the end of the settle
from whichever neighbour reached it first, and the map's flood itself, seeded the other way
round, differs from itself by 0.000015 at 60 nodes. The tiles built in three orders (rows
forward, backward, and columns from the east, which builds the platform's eastern tile
before its stairs and builds it again for its entries) are the same to the bit, nodes,
links, drops and exits, and every exit joins the same node. 60 ways between nodes of the
land are as long on the tiles as on the whole grid (54 found, 6 none in both). Every
committed map's grid and 400 ways on each (`path`, `path_between`, `walkable_line`,
`reachable`, `leads`) hash the same before and after the map's flood was put into the
functions the tiles share (`logs/WN1/` logs 07 and 08).

Rejected: a tile made of its own seeds alone, without entries (its joins agree in any order
by construction, but the half of a platform reached from a neighbour has no nodes, and the
whole map's flood has); seeding a tile from every exit of its neighbours before its own
ground (the heights it finds would depend on which neighbours were held when it was built);
a node's x and y stored (they are its cell's centre, to the bit, and 8 bytes a node); links
as node numbers (32 bytes a node where 8 name the floor of the neighbouring cell); a node's
height made canonical by rounding (the map's grid would differ from the tiles' then, by
design).

**As built: the coarse graph and the long way (2026-12-24, `gm_nav::coarse`, package
WN1).** A long way is found in two levels. The coarse graph's nodes are **areas**: the
floors of a block of 32 by 32 cells (1,024 units, eight by eight a tile of the pair) that
are joined within the block, each two neighbours by a link both ways; an area leads to
another wherever a node of the one links to a node of the other, within a tile or across its
edge, a drop one way. An area is stood for by its node nearest its middle and an edge costs
the distance between the two. The graph is made from every tile the land's zones touch,
each flooded once, in rows, two rows held at a time, and the tiles are dropped. A long way
is the shortest over the areas from the area of the walker's nearest node to the goal's
(each found on its own tile by the same rule, so a block that a wall cuts in two gives the
right half); then the walker walks it **tile by tile**: on the tile it is in, to the way's
first area beyond that tile, on the fine grid (`TiledNav`), and the next leg when it is in
the next tile; on the last tile, to the goal. A walker that the fine way takes across the
corner of a tile the long way does not pass through keeps to the leg it is on (sent back to
the way from there, 17 walkers of 100 on the pair crossed such a corner back and forth for
good: `logs/WN1/` log 16). The land's places name no roads (2.5: spawns,
signs and their arms, goals), so the graph has none and a long way is the shortest; what a
road would change is section 13's to decide. Measured on the tests' land (blocks of 8 cells
there): its 9 tiles make 153 areas and 1,003 edges (17 KB), six tiles held at most; for 80
pairs of nodes the graph has a way exactly where the fine grid has (68 of them); four long
ways walked leg by leg on the fine grid are 1.000, 1.000, 1.079 and 1.013 times the fine
grid's shortest. On the pair: section 11.

Rejected: areas of whole tiles (the City's streets cross a tile's edge a dozen times, and one
area of a tile with a river or a wall through it is two places); the cost of an edge found by
a search within its tile (a search for every pair of a tile's ways in and out, tens of them in
the City); the graph made from the land's triangles, as the land's check floods them (cheaper,
but other rules than the fine grid's: a coarse way the fine grid cannot walk); the graph made
as the walker goes, from the tiles it has built (a way to the North Gate from the west would
learn the City's wall a tile at a time).

**As built: a mind on tiles (2026-12-24, `gm_nav::Nav`, package WN1).** What a mind asks
of the grid is four questions (`gm_nav::Nav`): the floor nearest a point, whether a straight
line can be walked, the way between two points, whether there is one at all. A map's whole
grid and the tiles (`TiledNav`) both answer them; a mind is shown either (`Senses::nav`,
`ZoneView::senses`), its `Navigator` steers on either, and so do a companion's places and a
raider's objectives. On a map nothing changes: every mind asks the same `NavGrid` the same
questions, and every test of gm-nav and gm-ai passes as it was. A creature's post holds the
tiles within its leash and a chase's margin (`Tiles::hold`), a companion's would hold those
around whom it follows. Measured (`cargo test -p gm-ai --test land`, `cargo test -p
gm-nav`): a creature of the test content, leashed at a post in a wood of trunks 12 units
across and about 64 apart (four by four tiles of 1,024 units), hurt by a body that runs out
of the wood, chases it through the trunks to its tether (645 units, the tether 644) and holds
there; with the body gone it walks back to its post in 4.2 s, never a whole second without
coming on (its slowest second 23 units: a trunk held it until the navigator stepped it
aside), and no tile is built but its post's 16. On the built pair (the same test with
`GM_LAND`, in its densest wood, eight trunks to a square of 600 units there): out to 845 of
a tether of 844 and back in 2.8 s, its slowest second 280 units, one tile held, none built
besides (`logs/WN1/` logs 25 and 26, with the edge's cost
below). A navigator walking a body with
gm-core's movement along a long way across the tests' small land, leg by leg, takes 12.20 s
where the fine grid's shortest way is 12.24 s at 320 u/s. Not in this package: the zone's
director on land (it builds one whole grid at start and holds `NavGrid` for its orders), a
bot's walk over the wire, creatures placed on land, the client's click-to-walk on land
(section 13).

**As built: minds on land keep off an edge (2026-12-24, package WN1).** On land a way pays
64 units more for each node it passes at an edge, one that a wall, a face or a drop takes a
link from (`TiledNav::edges`, `EDGE_COST`), so that where the ground is wider than the way
it keeps a cell off a drop; and a body standing where no floor is within two rings of cells
(on a face too steep to stand on, in the air) starts its way from the floor it comes down
to, the nearest within four cells, a body's height above it or 300 units below it
(`floor_under`). Both are the tiles' alone: a map's grid, and the tiles with `edges` at 0
(the tests' equal ways), cost what they did. Why (`logs/WN1/`
logs 17 to 19, picture `captures/WN1/tile-3-8-way84.png`): of 100 random ways on the pair one
was walked for 625 s and not ended; in the benched pit of Quarry Hills' tile (3, 8) its way
ran along the very top of the pit's face, the walker going up at 320 u/s left the ground at a
crest and came down on the face (normal 0.50, no floor within two rings), from where the
navigator had no way and pushed it into the face until it slid back to the pit's floor, and
again. With both rules it walks that way to its end, and so do all 100 (section 11).
Rejected: a navigator that slows over a crest (it is a map's too, and steering on maps does
not change); a rule that a straight line keeps half a body from an edge (the way's nodes hug
the face already, and a line between them is drawn over floor); the edge's cost on the
map's grid (a map's ways would move).

**As built: minds on land (2026-12-25, package WN2).** A zone on land runs minds as a zone on
a map does: the same creatures on their posts, the same minds, orders and numbers; what changes
is where the grid comes from. Its director (`Director::on_land`) floods no map's grid (its
`nav` is empty there) but holds a `LandGrid`: one `Tiles` store for the zone, which its minds
walk through a `TiledNav` at the land's cost of an edge (`MindsNav`), seeded at the land's
spawns and at the creatures' posts. On a map the director is built and runs as before, to the
bit.

- **What it holds.** Each post holds the tiles round it as far as its creature's leash and the
  chase's margin (256 units: a creature chases no farther than its tether, its leash less the
  margin or half its leash), built when the zone starts and held while it runs. Once a second
  the director holds anew the tiles round every body a mind is near (within the sight and the
  margin of a living creature with a mind: 512 units round it, the two rings of cells a search
  snaps its end to and a second's run) and round every commander with a squad (as far as a
  `MoveTo` reaches, 4,096), and drops every tile nothing holds (`Tiles::drop_unused`). A body a
  creature knows that is farther off is not held for it: where its tiles are not held a search
  towards it finds no floor at its end and ends at once, and the creature, leashed, goes no
  farther than its tether whichever way.
  Since 2026-12-26 (review RV2, F3) a tile counts as held while a hold keeps an earlier build
  of it (`Tiles::drop_idle`): a post's tile built again for a late entry was dropped from the
  store, and the post's creatures had no floor to plan on.
  Since 2026-12-26 (review RV2, F4) a tile nothing holds is kept for 60 renewals, a minute
  (`KEEP_RENEWALS`), while the tiles held come to 64 MiB or less (`KEEP_BYTES`, the line
  proposed in 13); beyond that the tiles unheld longest go first. Before, a body's tile was built
  again inside the tick at every visit near a mind; a real tile floods in 199 to 249 ms (the
  pair's four tiles of `gm-tools land nav`, release, load 3 to 7).
  Since 2026-12-27 (review RV6, 6) only the tiles nothing holds count against those 64 MiB:
  the posts hold theirs for as long as the zone runs, and with some thirty spread camps they
  alone passed the line, so that nothing unheld was kept and the build at every visit was back,
  without a word. Rejected: a line once when the held tiles alone pass it (the keep would still
  be off).
  Since 2026-12-26 (review RV2, F7) a renewal floods the tiles it builds as the posts' are
  flooded at the start, every door open and what is solid of a fixture whatever its state
  (`Director::renew_tiles`, called by the zone before the minds think); until then it flooded
  them against the doors as they stood, and a tile flooded while a door was shut had no way
  through it until it was dropped. Latent: no land has a fixture yet.
  Since 2026-12-27 (review RV6, 8) the zone asks whether a renewal is due before it lists the
  open solids it floods against (once a second, not every tick), and the renewal reads the
  bodies of its own tick (the director's view refreshed first): a body that came in that tick
  was held for a second later.
- **A mind's search on land stopped at 20,000 nodes** (until 2026-12-26, the next line;
  `MIND_EXPANSIONS`; a map's at 200,000,
  `gm_nav::MAX_EXPANSIONS`). A map's grid is a few thousand nodes and its table says at once
  that there is no way; the tiles held round a zone are hundreds of thousands and have no
  table, so a search for a body it cannot reach expands its whole cap. A chase within a leash
  and a companion's way to its commander expand a few thousand. The searches and those that
  gave up are counted (the zone's report: `searches`, `gave_up`).
- **All the minds' searches of a tick share 4,096 nodes** (2026-12-26, review RV2, F2;
  `MIND_EXPANSIONS`): a search gets what is left and gives up at once when nothing is. A search
  that gave up with half of it or more is remembered for 3 s, and until then no mind within
  1,024 units of where it was made searches for a goal within 64 units of its goal
  (`LandStats::held_back`). The cap of 20,000 bounded one search, not the tick: a camp of five
  whose foe stood on a ledge no way leads to searched 5 x 20,000 nodes in one tick, again every
  0.75 s, 71.7 ms in one tick (`cargo test --release -p gm-ai --test land_minds_cost --
  --ignored`, load 2). Now 4 searches in 10 s, 76 held back, and the minds' worst tick is 3.0
  ms, under a quarter of the tick (load 4.5, Ryzen 9 9950X). On the ground beside the ledge
  there are 469 searches and none gives up, as before. A way of more than 4,096 nodes is not
  found on land now. Rejected: a budget for each mind (five minds would be five budgets); the
  tiles' connected parts labelled at the build (the reviewer's later cure, a larger package).
  Since 2026-12-27 (review RV6, 7) the creatures think from another one each tick (the tick
  modulo their number), so that minds which plan in the same tick, those after a foe who moves,
  are not the last of the budget every tick; and the zone's report says `held_back` beside
  `searches` and `gave_up`. A map's minds think in their order, as before. A camp of five whose
  foe paces behind a wall a way leads round: 217 searches in 10 s, none given up, none held
  back, before and after (`gm-ai --test land_budget`, the reviewer's).
- **A land whose tile side the grid cannot take is refused when it is loaded** (2026-12-26,
  review RV2, F8; `ZoneWorld::load_land`), with a sentence: gm-land takes any side to 65,536,
  the grid multiples of 32 to 8,192. Until then the zone panicked at its start. The shipped
  lands' tiles are 8,192 units.
- **Where a tile is built.** At the start, for the posts; at a renewal, at most one tile a
  renewal (`BUILDS_A_RENEWAL`), for the bodies nearest a mind first: a body whose tiles are not
  all held keeps those that are and has the rest built at the next renewals (`Tiles::hold_some`).
  **Never in a mind's own search**: the minds think while the store does not build
  (`Tiles::set_builds`), and a tile nobody holds is, to their searches, a tile without a floor,
  counted (`LandStats::unheld`; the zone's report: `tiles_unheld`). A tile of the pair takes a
  fifth of a second to flood; one built inside a tick stalls the zone for everybody, and the
  first run of this package's chase had the sentinel's own search build one while its soldier
  ran off (the package's log 02).
  Since 2026-12-27 (package K16) a renewal builds nothing on the tick's thread: the tiles it
  picks are built by a worker and come into use at the next renewal ("As built: tiles built off
  the tick's thread", below).
- **Posts** are the land's entities as a map's are a map's: `gm_creature`s among the land's
  places, read by the same reader. The pair has none by design. For development a zone on land
  takes `--posts FILE`, an entities file of `gm_creature`s alone (anything else is refused),
  each stood on the land's ground under its x and y (its z is not read; a post whose body
  would stand in something is refused), beside the land's own; nothing of it ships in the
  pair's inputs. The tests' lands carry
  their posts in their places.
- **What a zone says.** At the start, the tiles its posts hold and their bytes; in every report,
  the tiles held, their bytes, those built, the unheld asks and the longest renewal; on land,
  when a fight is reset or cleared, one line a creature (`Director::take_chases`): whom it turned
  on first, how far from its post it came, how far from it it stood when the fight was over (a
  reset then stands it on its post at once, COMPANIONS.md 8.2).
- **Squads and recruits stay refused on land.** Not for nothing yet: a `MoveTo` on land would
  need the zone's world in `Director::order` (a signature every caller shares; on land the
  director's map grid is empty, so such an order is refused as "nobody can stand there"), and
  a commander's hold, four of the pair's tiles round him, is built as he walks, a fifth of a
  second for each new tile, inside the tick, until tiles are built off the tick's thread.
  2026-12-27 (package K15; COMPANIONS.md 3.4): taken, lent in Monastery Valley only. A zone on
  land takes `--squads`, and `--recruits` with `--lend-in ZONE[,ZONE]` (the zones of the land
  that lend; the journey's stack names `monastery_valley`). The hold round a commander is still
  built at the renewals, one tile a renewal (`BUILDS_A_RENEWAL`); measured with sixteen lent
  squads in COMPANIONS.md 14. Since K16 (2026-12-27) off the tick's thread (below).
- **Orders on land** (2026-12-27, package K15). The zone hands its world to the order
  (`Director::order_on`; `Director::order` stays the world-less call, a map's, and on land it
  refuses a `MoveTo` as before). On land a `MoveTo` is asked of the held tiles with the store's
  builds off, as the minds' searches are (a tile nobody holds is no floor, and nothing is built
  in an order): the point must have a floor of a held tile within `MOVE_TO_SNAP` (64 units) on the
  ground's plane, else "nobody can stand there"; each companion's way to it is searched on the
  held tiles to `MIND_EXPANSIONS` (4,096 nodes), and only a search that finds no way refuses it
  ("there is no way there"); a way, or a search that ran out of nodes, takes it, and the
  companion goes to that floor (the minds' own searches, under the tick's budget, walk it).
  Rejected: the map's question "is there a way at all" (on land a search of up to 2,000,000
  nodes: the Gateway to the church's altar looked at a million); building the tiles the order
  asks for (a fifth of a second a tile, inside the tick).

Measured (`cargo test -p gm-ai --test minds_on_land`, a land of six by six tiles of 1,024 units
with hills of 48 units, a wall 230 units high, the test room as a piece on a level ground, and
the real content; the package's logs 03 to 08): six posts (a camp of five on a corner of four
tiles, a lone sentinel) hold 24 tiles, 617,850 bytes; their creatures stand on the floor under
their posts for five seconds, five renewals drop nothing a post holds and no search asks for an
unheld tile. **A sentinel** (sight 700, leash 900, a tether of 644) is pulled by sight in its
first decision, follows the soldier round the wall's end to where he stands behind it (53 units
from him, its sword's reach), chases him to 658 units from its post when he runs off east, and
when his party has been out of the fight for five seconds (at 15 s) the fight is reset and it
stands on its post; beyond its sight and the margin the soldier's tiles are not held for it, and
of its 607 searches none gave up. **A camp of five** (the sentinel at its fire, two
cutthroats east and west of him and two venomers north and south, 224 units off) answers as
one: the east cutthroat sees the soldier first and the four others turn on him eight ticks
later, a decision of theirs (pull one, fight all, COMPANIONS.md 9). Each keeps its leash: the
venomers chase to 385 of their tether of 384; the sentinel (722) and the cutthroats (383 and
391, of a tether of 200) a dash past their tethers and inside their leashes, as on a map (both
kits have Dash). 2026-12-26, on main's fights (merged): the east cutthroat dashed twice a second
apart and slid to 416 units of its leash of 400 before it walked back (the sentinel 740), so the
test allows a dash's slide, 64 units, past the leash. Rejected: stopping a dash at the leash,
a change to the fighter that maps share. Since 2026-12-26 (review RV2) the test asserts what the
land needs, that the sentinel and the cutthroats stay on the ground their posts hold (the leash
and the chase's margin, 256 units); how far a dash slides is the maps' fighter's. **A bolt** (the sentinel's crossbow, 800 units over the open ground) strikes
its mark; the same shot across a hill 300 units high, the two at its feet, ends in the hill, as
the line of sight does: a mind's sight and a bolt ask the land's collider as a map's ask the
map's.

**Over the wire, and on the pair** (`cargo test -p gm-server --test minds_on_land`, and
`scripts/check-land-camps.sh` on the built pair with development posts; the package's logs 14
to 16, 19). On a land of hills with a wall whose places hold a camp of five, a bot of the
Soldier's kit (the build `blade`, the duelist) that arrives 900 units off walks up, pulls the
camp and fights it over real UDP: in 40 s 74 blows, 19 of them bolts and thrown knives, three
engagements and two resets, one kill and two deaths, no correction unexplained. On the pair, a
camp of five on the hillside by the West Pass and one such bot (`CASE=fight`): the five turn on
it, chase out to 198 to 530 units from their posts (blows knock back: a kick is 320) and walk
back to them when it falls, 5 to 11 units off at the reset; the tick 42 us at the median and
132 at the 99th hundredth, 4.5 KB a second to the player. **Sixty-four awake** (`CASE=awake`:
sixteen camps of four round the Great Square's ring of spawns and a bot at each): 0.45 ms at the
median and 9.5 ms at the 99th (the tick's 99th is the snapshot pass's wall time on the loaded
machine: every tick that overran did there, none in the minds), the minds 129 us a tick (2 a
mind), 7.1 KB a second a player, 63.7 MB at most, four tiles held (4.6 MB), and of 592 searches
none gave up. Before the two rules above (the first run, log 12) the same 64 went from a 0.7 ms
median to ticks of 0.7 to 1.16 s twenty seconds in: creatures kept the bots on their threat
tables however far they ran, the bots' tiles were held, and every search towards one expanded a
map's whole cap, again each time the bot moved 64 units. **What the posts hold**: the sixteen
camps of four round the square, 4 tiles (4.6 MB, 0.8 s to build at the start); the same 64
creatures at sixteen camps spread over Quarry Hills one a tile (log 19), 27 tiles, 32.8 MB, 8.2 s
at load 30 before the zone serves: a fifteenth of the zone's memory line (512 MiB).

Rejected: a second kind of mind for land (the brief's); building a tile when a mind's search
reaches one nobody holds (a fifth of a second inside a tick, above); a renewal that builds
whatever its bodies need (a crowd that arrives at once would stall the tick for a second);
holding the tiles of every body on a threat table however far (the run of log 12); the map's
cap of 200,000 for a mind's search on land (the same run); a hold as wide as a creature's sight
round its post (the bodies its minds are near are held instead, and a post's tiles are the ones
its creature can stand on); a post's tiles dropped while its creature is dead (its encounter
stands again where they are).

**As built: tiles built off the tick's thread (2026-12-27, package K16; proposal (3) of 13,
decided on K15's measure).** Since K15 every commander lent a squad in Monastery Valley holds
the tiles 4,096 units round it, and the renewals built them inside the tick: 12 builds of 158 to
388 ms in 120 s with sixteen commanders, a stall for every player of the zone (COMPANIONS.md
14). Now nothing of a tick builds a tile after the zone serves; the posts' tiles are still
built at the start, before it serves. The rule keeps a zone's results the same run to run,
whatever a thread's speed:

1. The renewal at tick T picks its builds as before (`BUILDS_A_RENEWAL`, the bodies nearest a
   mind first, each body's nearest tiles first) and makes one job of them (`Tiles::job`): those
   tiles in that order, and the store as it is at T, its held tiles and its remembered entries
   (shared, not copied: a tile is never changed once built, and the entries are copied on
   write), with the fixture boxes of the world the renewal floods against
   (`CollisionWorld::fixture_boxes`: the solids of every door open). It borrows nothing: the
   worker floods against a handle of its own on the land's collider.
2. A worker builds from that copy alone what `Tiles::get` would have built at T, one tile
   after the other, each with every rebuild of a held neighbour that its new entries call for
   (`TileJob::run`).
3. The results are taken into the store at the next renewal (renewals are a second apart),
   before its holds: the tiles in the order built, the entries learned, the counts
   (`Tiles::take`). Nothing changes the store in between: a renewal drops its idle tiles
   before it posts, and the minds' searches and the orders read it with its builds off.
4. A build not finished then is waited for there (the join), so the tick in which a tile comes
   into use never hangs on a thread's speed. A wait is a stall again: counted
   (`LandStats::waits`, the longest `wait_max_ms`), and the zone says so in a line when one
   passes 5 ms. The longest wait is the job's builds less the second: a tile is 0.16 to 0.39 s
   on this land at load 12 to 17, so a wait takes a tile and three rebuilds or more, or a
   machine so loaded that the worker gets less than a third of a core. How often: none of 120
   renewals with sixteen lent squads in the valley, none with sixty-four (COMPANIONS.md 14,
   "The tiles off the tick's thread, measured"), so the next cure (two renewals between the
   post and the take-in, or a build in steps) is not needed now.
5. A director without a worker (gm-ai's tests, an offline harness) runs the job on its own
   thread when the renewal posts it and takes it in at the next renewal as the worker's is
   taken: the same tiles in the same ticks. Until a tile is taken in the minds read it as
   unheld, as before: no floor there; a search towards it finds no way, and the navigator
   walks straight at the goal (COMPANIONS.md 7).

Changed from the rule as first proposed (several jobs a renewal, taken in in tile order): one
job a renewal, its tiles built one after the other on the copy, so that the second sees the
first's tile and entries as the inline renewal did, and the deferred store is the inline store
a second later, to the byte (gm-nav's test). Taken in tile order, each job would miss the
others' tiles and entries.

- **The worker**: one thread a zone on land (`gm_ai::TileWorker`), started with the zone's
  director and joined when the zone stops (it finishes the build in hand). One, not a pool: a
  renewal builds one tile, at most 0.4 s of its second, and the builds of one job follow one
  another by nature; a pool is for when a renewal builds more. It lives in gm-ai, not gm-nav:
  gm-nav is in the client, and the browser has no thread (the job and its build are gm-nav's,
  plain data and a function).
- **Memory while a build is in flight**: what the build itself takes, as on the tick's thread
  (the flood of one tile, a few MB, and the tiles it makes, 1.1 to 1.3 MB each on this land);
  one job is in flight at a time, and its copy shares the store's tiles and entries. It keeps
  no dropped tile alive: idle tiles are dropped before the post and after the take-in.
- **What moves**: a tile a renewal builds comes into use a renewal later than before; nothing
  else. A map's director has no tiles and does not move.

Rejected: results taken in as they come (a run's ticks would hang on the machine's speed); a
pool (above); the worker in gm-nav (the browser build); a hold of the valley's tiles for the
zone's life (about 120 tiles, 250 MB) and a smaller hold alone (fewer stalls, each as long),
the architect's.

**As built: the coarse graph's second pass (2026-12-25, package WN2).** A tile that gains an
entry after its areas were taken (a floor only a later neighbour's flood leads onto) had what
that entry reaches in the fine grid and not in the coarse graph: on the pair (-2, 13) and
(6, 11). `Coarse::build` sweeps the tiles again when a sweep finds such tiles: the store
remembers every entry it has seen, so the next sweep builds each tile with them from the start
(three sweeps at most; `Made` says how many, which tiles were late in the first and which are
left). On the pair the first sweep finds those two and the second leaves none: 166.5 s for both
at load 19 to 50 (276 ms a tile a sweep), 24,907 areas, 149,394 edges (log 17). The graph is the
land build's to write (the generators' track, answer 3 of WN1); there a second sweep is a build's
minute.

**As built: roads are cheaper to walk (2026-12-25, package WN2; answer 4 of WN1).** The land's
places name no roads, its ground does: a ground kind is a road's when its key in the land's
palette is one of `ROAD_KINDS` (`bo_road`, the ways' formations; `bo_verge`, their shoulders;
`bo_paving` and `bo_lane`, the City's streets, square and lanes; `bo_gravel`, the valley's
walks; no new kind of place). A node on the ground (its floor the ground's, not a roof, a
bridge or a piece's floor) whose ground is a road's is marked when its tile is flooded
(`Land::roads`; one bit a node), and a step between two such nodes costs `ROAD_COST` of its
length, 0.5; the search's estimate is scaled by the same, so that it never says more than a way
along roads costs. The coarse graph's area is a road's when an eighth of its nodes or more are,
and an edge between two road areas costs the same share of its length. A land with no roads
(every test's land; `Land::roads` `None`) and every map cost what they did. The zone's minds
walk by the same rule on a land whose palette has road kinds.

Measured on the pair (`gm-tools land nav DIR`, its part `noroads` for the grid without; the
package's log 18, load 19 to 41, the same land and the same hundred ways; the tests' land:
`cargo test -p gm-nav`, a road 100 units wide 200 north of two points, the way on it for 38 of
its 49 nodes, 1,642 units against the straight 1,510):

| | without | a road's step at 0.75 | at 0.5 (kept) |
|---|---|---|---|
| The designer's walk: farthest off the roads' lines | 642 m | 304 m | 14 m |
| its metres more than 20 m off them | 3,007 | 1,002 | 0 |
| walked (the roads' own 4,254 m), on a road's ground | 3,692 m, 357 | 3,967 m, 2,682 | 4,266 m, 3,494 |
| seconds at 64 ticks a second (W5 along the roads at 320 u/s: 425.4) | 367.6 | 395.8 | 425.7 |
| its coarse search, the end tiles held | 0.9 ms | 0.9 ms | 0.5 ms |
| the mind's steering, every fine search of the walk (a second walked) | 5,116 ms (13.9) | 6,648 ms (16.8) | 9,552 ms (22.4) |
| 100 ways: found, walked to the end, a second under 32 u | 100, 100, 1 | 100, 100, 0 | 100, 100, 0 |
| their metres walked, on a road's ground | 156,519, 7,110 | 160,701, 38,138 | 173,668, 63,081 |
| their seconds walked | 15,641 | 16,050 | 17,344 |
| tiles built, the most bytes held (one store for all) | 234, 269 MB | 246, 284 MB | 262, 302 MB |

At 0.5 the designer's walk is the designer's route, metre for metre, and the hundred ways are
11% longer with 36% of their walk on roads (4.5% without); at 0.75 the walk still cuts a bend of
the road to the West Pass 304 m off it. Finding a way stays a matter of the tiles at its ends
(0.7 s for the walk's three); the median of the hundred (208 ms without, 1 ms with) is not the
search's cost but how many of their end tiles the walks before them had left held. What the
road costs is in the fine searches: with its estimate halved a search expands more nodes, and
the walk's steering took 9.6 s of the machine's time over its 425.7 s against 5.1 s over 367.6
s, 22.4 ms a second walked against 13.9, 61% more. (A zone's minds search the tiles round
their posts, and their searches share 4,096 nodes a tick whatever the road: "All the minds'
searches of a tick share 4,096 nodes", above, since 2026-12-26.) The coarse graph is made in the same time (142.7 s without, 152.5 s with: the
bit a node).

Rejected: roads as places (the brief's); a road's cost by its distance from the plan's lines
(the ground's kinds are the land's own, the lines the generator's input); 0.75 (above); a
straight line's walk over a road made cheaper (the navigator's shortcuts are the map's rule: a
line is walked where it is walkable, and the way's nodes are already the road's).

## 8. Drawing

Land is drawn by tile, distance and frustum, in levels of detail with skirts, with a light
texture a tile (the sun at run time over a baked shadow, made by our own baker and matched
to `light`'s look on a piece's floor). The horizon is fog: how far each tier sees (a GPU,
an integrated GPU, a phone, a CPU adapter) is a number of section 9. Land is drawn with
reversed depth and the sky as a pass of its own; maps keep their 8,192 and their depth.
Scenery far away becomes cheaper before it disappears. A landmark that must be seen from
another zone (the Bell Tower) is drawn beyond the land's horizon as a silhouette.

**As built (2026-12-24, package WL4a: `crates/gm-client/src/land.rs`, `land.wgsl`,
`render::Depth`; `gm_land::shape`).** The native client, started offline with `--land DIR`
in place of `--map`, draws a land's ground and the solids standing on it under the eye's
zone's sky and fog, and the offline body walks it (docs/BUILDING.md "Land";
`scripts/dev/land.sh`). The pieces' own meshes and lightmaps, the water and the trees (the
tiles' `inst`) came with package WL4b (below). Not built yet, each a package of its own:
baked shadows, the far canopy of a wood, the browser builds, a zone server on land (loading
and letting go of tiles as the eye moves: built 2026-12-26, "The land held by the eye"
below).

- **What is read** (until 2026-12-26; since then "The land held by the eye" below): every
  tile, once, at the start, for the world a body walks on
  (`LandWorld::from_parts`; since 2026-12-25, section 4: until then only the tiles that
  were drawn, and a body fell off their end). Meshed and drawn are the tiles whose squares
  lie within the far plane of the start: a body that walks further than that from its
  start walks on, on ground that is not drawn (from the fork a GPU's 5 km is all of the
  pair's roads; the software GPU's 3 km ends 260 m before the South Bridge). In a zone the
  whole land is meshed (below). A start
  given at the ground's own height (a view's eye less its height, a spawn) is in the
  ground by a rounding wherever it slopes, and a body that starts in the ground neither
  falls nor walks (the fork of the roads and North Street halfway were such): the start is
  raised by quarter units until the standing body is clear (`Land::free_start`), and one
  given under the ground is brought up to the ground first, however deep (since
  2026-12-25: more than 40 units under, it stayed in the ground for good).
- **The depth and the far plane are the world's own** (`render::Depth`): a map keeps near
  at 0, far at 1 and 8,192 units, to the bit; land is drawn with the range reversed (near
  at 1, greater is nearer, cleared to 0) and a far plane of 160,000 units on a GPU and
  96,000 on an adapter that is a CPU. **Since 2026-12-26** (the review's finding 3, the
  architect's decision): the far plane is 1.8 times that range (`land::RING`), so that no
  edge is cut by it and turning the head moves none; on a GPU the land is drawn on to it,
  less a tile's diagonal, as a last ring of tiles meshed and drawn at their coarsest step
  alone, and the fog closes on its colour over the last fifth of what is drawn (the
  horizon is fog: no silhouette is cut out); an adapter that is a CPU keeps its land to its
  range, for its frame and its memory (measured below), and only its far plane moves.
  Measured (V06 of the valley and the City's south at yaw 90, the integrated GPU, load 5):
  the south view 2.22 and 2.23 ms a frame before, 2.29 and 2.29 with the ring (406 to 582
  tiles drawn), V06 the same within the runs; the offline client's peak at V06 265 to 280
  MB (with the ring meshed at every step it was 331 to 342). Every pipeline that tests
  the depth of a frame, the clears and the projection ask it; it is said before the
  renderer is made, as `--air` is, and since 2026-12-25 again whenever the world's kind
  changes in a run (a zone on land entered from a map, or the other way: below), when the
  pipelines that ask it are made again.
- **The ground** is one vertex buffer a tile holding four steps (every node, every second,
  fourth and eighth), each step with vertices of its own: 12 bytes each (the height in the
  tile's steps, the node, the normal's x and y, the paint), the mean paint of the cells a
  coarse cell covers and the normals of the coarse surface, so that a road far off fades
  and does not break into dashes. A cell's paint is its south-west corner's, taken by the
  whole triangle. One index buffer a step is shared by every tile; a tile with holes has
  its own, without the cells a piece stands in, and at a step where every cell is a hole
  nothing of its ground is drawn (2026-12-26, the review: an empty list was bound and
  ended the client). A tile of more than 253 cells a side is refused with a sentence: a
  step's corners and its skirts' are named by a u16. A step is taken where its cells cover 8
  pixels (`--land-cell`): at 1080 lines every node to 352 m, every second to 704 m, every
  fourth to 1,408 m. Round every step hangs a skirt as deep as the tile's edges ever stand
  off the straight lines a coarser step draws there, so two tiles at different steps show
  no sky between them.
- **The relief** (2026-12-27, G20; LOOK.md 15.5, "The far faces"). The coarsest step draws
  a node every 32 m and its normals are smoothed over 64 m, so a buttress or a gully finer
  than that did not light from afar. Each tile, when it is meshed, also gives a block of
  its full heights' relief: a texel every second node (8 m) and a ring of them round it
  (34 a side for 64 cells), RGBA bytes, the normal's x and y across four nodes and how far
  the node lies under the mean of a ring of eight nodes four off (`land.rs`
  `relief_block`). The blocks share one texture, a block a tile's slot, as many as the land
  has tiles (the country's 1,482 in 1,326 by 1,292 texels, 6.85 MB; none where they do not
  fit the adapter's largest texture, and the vertices' normals light the ground as before).
  The ground past 256 m is lit at the pixel by it (blended in from 64 m), its rock and snow
  laid by its slope, and its hollows darken the rock from 256 to 768 m on. The land's files
  carry nothing more: the heights are read already. Measured on the country from the Green
  (600 turning frames): the iGPU at 1080p 8.93 to 9.35 ms at p50, llvmpipe at 720p 19.81 to
  19.74; the offline client's peak 249 to 262 MB on the iGPU. Rejected: the coarse step's
  vertex normals from the mean of the fine ones (still one light every 32 m); the relief in
  the land's files (bytes for what the client can make from the heights).
- **The solids** are one mesh a tile from `gm_land::shape::faces` (walls, roof, underside:
  the collider's own planes, tested), walls and roof in the paints of the solid's look; a
  solid painted `unseen` is not drawn; one in several tiles' files is drawn by the first
  of them that is held.
- **Coordinates**: a vertex is in its tile's own, and a tile is placed relative to the
  corner of the tile the eye is in (section 3), in f64 on the processor: 147,000 units
  out an f32 is a 64th of a unit, and nothing of the ground is added up there.
- **The light** is the world's one sun and its dome, read from a zone's air, as `light`
  bakes them on a piece's face that nothing shades: the sun by half its cosine and a half
  on the faces turned to it, the dome by how much of it a face is open to, the least light
  under both. Fitted to the gate piece's lightmaps: its floor in the sun is 113.8 109.4
  102.5 of 255 and the formula gives 113.0 108.9 102.9; its walls turned from the sun are
  at the least light, 10.9 12.1 15.3. Two things are the land's own. What lit ground gives
  back to a face that looks down on it (half of the ground's light, by how much of the
  ground the face is open to): on a piece `light` adds its bounce only beside ground in
  the sun, and land has no shadow, so without it every wall turned from the sun stood at
  9% of its paint. And the sun comes in over a few degrees where the ground turns from it,
  where `light` has a hard line that ran along the cells as a saw's edge. A body is lit as
  level ground in the sun is.
- **The air** is the zones': each zone weighs by the eye's distance from its line, one
  inside by 200 m, a half on the line, nothing 200 m outside (the band of 2.4 is 400 m),
  and the fog, the sky's two colours and the sun's colour are their mean; outside every
  zone the air is the nearest zone's. **The sky** is one triangle at the far depth, drawn
  after what is solid and before what is seen through; below the horizon it is the fog's
  colour and becomes the sky's own over the first 7 degrees, and the fog closes on its
  colour over the last fifth before the far plane, counted from the eye and not along the
  view: nothing drawn is cut by the far plane, and turning the head moves no edge.
- **A map of nothing** (made from 296 bytes; gm-bsp makes a map from bytes only) stands
  where the client expects a map and holds the land's places as its entities: the start,
  the signs and the 66 props are read and drawn by the readers that read a map's (2.5).

**Measured (2026-12-24, release build of b2835721 on main 673404b5, Ryzen 9 9950X; the
load is said with each).** The pair opened at the fork of the roads to 160,000 units: 968
of 1,482 tiles, 2,695 solids drawn, 73.9 MB of vertices; the first frame 0.18 to 0.28 s
after the start (the tiles read in 8 ms on 16 threads, meshed in 79 ms, the world made in
18 ms). 600 frames turning 200 degrees at each of three views, 1920x1080:

| View | Tiles, triangles, draws (the last frame) | GTX 1070 Ti, median (99th) | Integrated GPU (RADV), median (99th) |
|---|---|---|---|
| a street (W5's T11) | 332, 159,400, 414 | 0.32 ms (0.42) at load 4.5; 0.33 (0.68) at 14.8 | 0.81 ms (1.04); 0.84 (1.14) |
| the square (T12) | 387, 187,184, 498 | 0.31 (0.43); 0.32 (1.36) | 0.82 (1.09); 0.94 (1.34) |
| the hills (T02) | 164, 114,628, 197 | 0.30 (0.41); 0.31 (0.68) | 0.77 (1.13); 0.81 (1.32) |

Against 16 ms the integrated GPU has twelve times the room. Peak RSS 248 to 300 MB on the
GTX and 228 to 253 MB on the integrated GPU (`max_rss_bytes_desktop` is 320 MiB; the
town alone is 130 MB). The software GPU (llvmpipe, 1280x720, 120 frames, load 14 to 15):

| Far plane | Street, square, hills: median (99th) | Tiles | Peak RSS |
|---|---|---|---|
| 48,000 units (1.5 km) | 5.0 (6.0), 5.2 (6.3), 4.9 (6.1) ms | 46 | 234 to 242 MB |
| **96,000 (3 km)** | 7.3 (9.3), 7.0 (8.7), 7.4 (9.0) ms | 155 | 309 to 312 MB |
| 160,000 (5 km) | 10.5 (11.4), 10.3 (11.2), 11.4 (16.6) ms | 400 | 359 to 405 MB |

All three hold `max_software_frame_ms_720p` (40 ms) on this machine; at load 21 the 5 km
plane's 99th percentile was 39 to 41 ms. The town's Square at the same hour (load 14.6,
`--map town --start 0,-420,40,90`): 0.26 ms on the GTX, 0.95 ms on the integrated GPU and
2.7 ms on llvmpipe (99th 4.4), peak RSS 165, 145 and 236 MB. So on a GPU land costs what
the town costs, and on the software GPU 1.9 times the town to 1.5 km, 2.7 times to 3 km
and 4 times to 5 km. The 40 ms line was set where the town took 9.7 ms on that GPU
(`budgets.toml`), 3.6 times this machine's: by that ratio, which nobody measured, land
would take about 26 ms there to 3 km and about 40 ms to 5 km. The software GPU's horizon
is therefore 3 km: it has room under the frame's line where 5 km has none, and it stays
under the memory line, which 5 km does not. Lost at 3 km: the Bell Tower from the corner
zones and from the tunnel (4.1 km), and the mountains from the City. How fine the far
ground is, at the hills and the street (integrated GPU 1080p; llvmpipe 720p to 160,000):

| Pixels a cell | Triangles | Integrated GPU | llvmpipe |
|---|---|---|---|
| 2 | 566,084 / 722,776 | 1.19 / 1.21 ms | 29.7 / 27.0 ms |
| 4 | 244,676 / 294,488 | 0.88 / 0.91 | 15.6 / 14.5 |
| **8** | 114,628 / 159,400 | 0.80 / 0.83 | 11.9 / 11.5 |
| 16 | 63,172 / 103,264 | 0.79 / 0.79 | 11.4 / 9.6 |
| 32 | 52,932 / 91,824 | 0.75 / 0.81 | 9.6 / 9.2 |

A GPU fills pixels and does not notice the triangles from 8 pixels on; the software GPU
pays for them below 8. **The depth**: the same view from two eyes a unit apart (the street
at 30 to 300 m, the wall 160 m off, the wall and the City at 1 to 2.5 km, the City at 3.4
and 4.1 km): 221 to 957 of 2,073,600 pixels differ by more than 16 of 255, all on edges
but 50 pixels of the City at 4.1 km; no patch changes. **The walk in the client** (a UI
script on a stage's display, the software GPU, `--report`): from the fork down the North
Road 615 m in 61 s at 320 u/s in every second, on the ground in every one, never more than
3.1 m from the road's line; from the gate down North Street 120 m, 0.1 m from its line.
**Today's maps are the same bytes** (15 captures, five views on three adapters, before and
after; again on main f527c832 with the package rebased onto it). **Both browser builds**
have the same functions, the same code size and fill the same memory with the same number
of data segments (22 and 24 function bodies differ in a few bytes each, none in length:
the line numbers of the files both builds share); each file is one byte smaller (2,069,792
and 4,049,124 on f527c832), because the runs of zeros that `wasm-opt` leaves out of the
data fall differently round those line numbers. A trial build with the land in the
browser builds (every `cfg` taken off, a page's assets opening a land; not committed)
adds 112,939 bytes to the WebGPU build and 118,981 to the WebGL2 build, 35,839 and 36,129
packed: the WebGL2 build would stand at 4,157,461 of its 4,194,304 and at 1,289,162 of
its 1,310,720 packed, before anything that fetches a tile. The native client grows by
274,416 bytes to 12,149,376 (on f527c832; 268,400 on 673404b5 before the start's fix).

**What it lacks to the eye** (looked at on 19 captures at 1920x1080,
`gamengine-teams/captures/WL4a/`): no shadow, so houses stand on
the ground without a foot and a street is as bright as a field; ground of one kind is one
colour with no grain, and nothing on a level square says how far a thing is but the
horizon; a kind's border is a cell's staircase, large beside the eye; the gatehouse is a
gap in the wall with a hole in the pad (the piece is not drawn, and stops a body);
the river is a dry dark trench; a wood is its floor's colour; at 4 km the City is nearly
the fog's colour (W5's 21% of its contrast).

**As built: the piece, the water, the trees (2026-12-25, package WL4b:
`crates/gm-client/src/land.rs`, `land/water.rs`, `land/trees.rs`, `land.wgsl`, `render.rs`;
nothing of gm-land changed).** What the first walk met and did not see.

- **A piece is drawn as a map is**, by the map's own pipeline and shader, in its own
  coordinates: its mesh and its lightmap atlas are built as a map's are (`world::build`),
  less its sky faces (the land's sky is behind it) and every triangle wholly outside its
  inner bounds (where the piece is not; a triangle across the bounds is drawn whole, and
  the gate has none). It has a block of its own, the one every pass of a map shares: the
  land's view moved by the piece's offset, worked out in f64, so a piece far from the
  origin is as exact as one at it. The map's fog is by distance alone; the land's closes on
  its colour before the far plane, so the piece's block carries the density with which the
  map's fog comes to the land's at the piece's middle. Its `gm_prop`s and `gm_flame`s stand
  in the map of nothing where they stand on the land (its spawns and lights do not: the
  land's places are the land's), the props lit by the piece's own lightmap about their feet
  as a map's are; a body within a piece's bounds is lit by the lightmap under its feet.
  They join it with the piece (`App::stand_pieces`), one that is there when the land opens
  and one that comes later by the same way: until 2026-12-27 a piece that came later, as
  they do in a browser, stood without them, and the workbench of the smithy stopped a body
  that did not see it.
  No leaf's sight is used: a piece is drawn whole when its bounds are in view.
- **Water** (2.3): a body's outline is cut into triangles once, by ears, in whole numbers
  (the lake has 843 corners; its areas in i128 since 2026-12-26, the review: an outline at
  the ends of i32 panicked a debug client and was cut inside out by a release one); a tile draws the part of each triangle within its square
  where its ground dips under the body's level, as part of its solid mesh: flat at the
  level, facing up, in the palette's `bo_<key>` (the key up to its first dot: `bo_sea`) or
  else `bo_water`, lit as level ground is, drawn after the ground and tested against the
  depth as a solid is, so under a bridge's deck and never over ground that stands higher.
  **A fall** hangs under an edge that stands over lower ground where a lower body's water
  lies beyond it (looked for 4 to 512 units out, past the ramp a weir's sill makes of the
  bed): a face from the body's level down to the lower one's, lit as a wall is (W5 2.13:
  "a vertical fall at each weir"). No wave, no reflection, no colour by depth.
  *Amended 2026-12-27 (G23, LOOK.md 15.9):* water is seen through, its colour by the depth
  of the bed under it (the tile's heights, read within 1 km), nothing of it at the bank, and
  the ground beside it darker where it is wet.
- **Trees** (14: a tile's `inst`, the manifest's `modl`): a model of the land's list is the
  pack's scenery model of that key, and **its crown is the pack's `<key>_crown`** where
  there is one (an opaque stand-in of a few dozen triangles; a model without one, as the
  two placeholders, is its own crown). A tree is drawn as its model near the eye, as its
  crown further off, and past the crown's band not at all: the far canopy of a wood is a
  shell its generator will make. **The bands are numbers by adapter** (`trees::Bands`):
  on a GPU the model to 150 m and no further than seven of the tree's own heights (the
  designer's measurement of where a tree and its crown cover the same pixels, LOOK.md
  16.8), the change scattered by a tenth from tree to tree by where it stands, the crown
  to 2.4 km; on an adapter that is a CPU 24 m and 96 m. A tile's trees are kept by model
  and by block of 64 m; a frame takes the blocks in view within the crown's band, each
  whole where it lies wholly in one band, and looks at the trees one by one only in the
  blocks a band's line crosses; what it takes is written into one buffer (20 bytes a tree:
  its foot, exact in an f32 to the quarter unit as far as a land reaches, its scale, its
  turn), a run a draw, so a wood of one model is one draw or two. A tree is lit as a solid
  is, by the sun and the dome on each corner's normal, over the model's atlas (its own
  occlusion is in it); a cut-out atlas goes through a pipeline that discards and an opaque
  one through one that does not. No shadow lies under it. `--no-scenery` draws none;
  `--land-trees MODEL,CROWN[,HEIGHTS]` is for measuring.
- **A headless body on land falls until it stands** before its first frame (the
  simulation takes a quarter of a second a call, 25 units of fall: a view whose start
  stood higher was pictured from the air), and the run says where it stood.

**Measured (2026-12-25, release build of c807d021 on main f527c832, the same machine; 600
frames turning 200 degrees at 1920x1080, 120 at 1280x720 on the software GPU; load 15 to
22).** The gate is 1,152 of its map's 1,293 triangles, one draw; from the same eye in its
passage the gate on land and the gate as a map differ in 22,265 of 2,073,600 pixels, all
in the arch's opening. The water of the whole pair is 14,678 triangles and 26 falls: one
at each of the twelve weirs, five edges of the lake over the first reach, nine of the last
reach over the sea. The pair holds 14,085 trees.

| View | GTX 1070 Ti, median (99th) | Integrated GPU | Software GPU, 720p |
|---|---|---|---|
| a street (T11) | 0.34 ms (0.85) | 0.88 (1.15) | 7.6 (10.7) |
| the square (T12) | 0.33 (0.82) | 0.85 (1.13) | 7.3 (10.5) |
| the hills (T02) | 0.33 (0.70) | 0.83 (1.10) | 7.3 (9.4) |
| the gate from the road (T09) | 0.37 (1.15) | 0.86 (1.08) | 7.9 (10.8) |
| the river and its bridge | 0.35 (0.47) | 0.88 (1.15) | 8.5 (10.6) |
| the wood's edge (T07) | 0.38 (0.72) | 1.01 (1.28) | 6.9 (9.6) |
| inside the wood | 0.41 (1.25) | 1.03 (1.30) | 7.9 (9.2) |

(The crown's band to 600 m on the GPUs in this table. A second sitting on the package's
tip, the band at 2.4 km, load 5: the GTX 0.35 to 0.43 ms and the software GPU 7.1 to 8.5
ms in the same views. The integrated GPU ran three times slower in that sitting for every
build, the last package's own with it, the river's view 2.3 to 3.1 ms where it had been
0.88: the adapter's state and not the code, as BUILDING.md warns of a monitor in standby;
its numbers here are the first sitting's.) Against 16 ms the integrated GPU
has fifteen times the room, against 40 ms the software GPU five. Peak RSS 251 to 282 MB on
the GTX, 232 to 258 MB on the integrated GPU, 317 to 334 MB on the software GPU. **The
bands, inside the densest wood** (wood.03, 100 pines a hectare, 12 to 20 m tall), the
integrated GPU and then the GTX, the crown's band to 600 m, 1.2 km, 2.4 km and the far
plane, with the placeholders (48 triangles): 1.02, 1.08, 1.09, 1.10 ms and 0.44, 0.43,
0.47, 0.44 (0.90 and 0.38 without a tree; 6,620 trees and 481,542 triangles at the far
plane). With the designer's pine and its crown in the placeholder's place (a scratch pack:
2,200 triangles cut out, and 72): 2.49, 2.61 and 2.61 ms on the integrated GPU, 0.65,
0.61 and 0.64 on the GTX; the model's band flat at 150 m 3.28 ms (370 models for 212), at
75 m 2.12, at 300 m 6.35 (1,103 models, 3.5 million triangles). So a GPU's crown band is
2.4 km: a tenth of a millisecond, and a wood stands at a kilometre before its far shell
exists. The software GPU at 1280x720: no tree 6.5 ms; 24 and 96 m 8.0; 48 and 192 m 9.4;
96 and 384 m 12.5; 150 and 600 m 12.9 inside and 15.0 at the edge (99th 21.8); with the
pine 24 and 96 m is 11.4 (99th 17.8) and 48 and 192 m 18.1 (99th 46.8, over its line):
it keeps 24 and 96 m. **The walk through the gate in the client** (a UI script on a
stage's display, the software GPU, muted, `--report`): from 97 m outside the outer face to
132 m inside the inner one, 253 m at 320 u/s in every second, never in the air, 7 units
from the road's line at the most, x -18 to 12 in the passage. **Today's maps are the same
bytes** (15 captures, five views on three adapters, the tip against its base), and **both
browser builds** are the same size to the byte (2,070,501 and 4,050,147), with the same
functions (2,554 and 5,316), no function's body changed and the code section the same
bytes; 39 bytes of each data section differ, the line numbers of the files both builds
share. The native client grows by 78,880 bytes to 12,204,192 (on main 4d3b4298, where the
package was rebased: its commits there are 9788addd to 6ae86b9c, and the build measured
above is ed5ce390's).

**What it lacks to the eye** (37 captures at 1920x1080 and the walk's 14,
`gamengine-teams/captures/WL4b/`). *Where the land's sun meets the
piece's baked light*: the gatehouse is a darker, greyer, textured stone (the tile
`stone_wall` under a lightmap that knows the towers' shade and dirt: 0.66 of its paint on
the north faces) between stretches of wall in one flat paler paint under a light with no
shadow and a constant for what the ground gives back; the join is a straight line down
each tower's side, and across the street the piece's cobbles end in a straight line
against flat paving. A body darkens as it enters the passage, at once at the bounds. What
would make it right: the land's solids wearing the tiles a piece wears, the land's own
baked shadows (the wall's north face then stands in its own shade as the towers do), and
the body's light eased over a few steps. *Water*: one tone from bank to bank, no shore
line; a weir is the fall's face over a brown sill, the bed's ramp, ragged by the 4 m
cells; the lake's level stands over the ground along 4.1 km of its 5 km outline (the
first rule for falls hung a wall of water there: the land's fault, for its generator);
the river's banks run on into the sea as a ring. *Trees*: no shadow under them, so a
wood's floor is evenly lit; the placeholders are one dark green and nearly black against
the sun; past 2.4 km a wood is its floor; on the software GPU a wood ends 96 m off.

**As built: the land a zone runs on (2026-12-25, package WL5: `crates/gm-client/src/land.rs`,
`render.rs`, `characters.rs`, `scenery.rs`, `app/window.rs`, `app/online.rs`,
`scripts/dev/land.sh online`; nothing of gm-land, gm-core, gm-net or the servers
changed).** A client that a zone on land welcomes opens that land and plays on it as it
plays on a map: the game, not a viewer, is on the land.

- **The switch is the zone's welcome.** It names the zone's world and gives its hash
  (section 5: a land's name is its directory's, its hash its manifest's). A name with a
  map's file of that hash under `--maps-dir` is a map, as before, and on a map nothing
  changes. Otherwise the client looks for a directory of that name under `--lands-dir` (by
  default `target/land` beside the build, where `land build pair --out target/land/pair`
  puts the pair), as a map's file is found. A land found there whose hash is the zone's is
  opened; one whose hash is another is another build of the land and is not played on:
  the player is taken back to the characters and reads the old copy's sentence, as for a
  map of another build, and the log names both hashes. The hash is compared on the
  manifest, before a tile is read. No flag says "land": `--land DIR` stays the offline
  walk and is refused together with `--connect` or `--hub`.
- **The whole land is held** (the architect, 2026-12-25: a native client holds all of a
  land for now; since 2026-12-26 a zone's land is held about the body as an offline one
  is, "The land held by the eye" below): every tile read and meshed when the welcome comes, before the zone's
  first frame, as a map is loaded then; the frame that takes it lasts as long as that
  takes (below). It is drawn as far as the adapter draws a land, wherever the body walks.
- **The depth turns with the world.** A client starts on a map (the title scene, the test
  room) and its renderer is made for a map's depth. When a land takes a map's place, or a
  map a land's (a travel between zones, the title scene after a zone is left), the
  pipelines that write or test a frame's depth are made again for the new depth
  (`Renderer::set_depth`: the world's own three, the bodies' two, the props' two) and
  nothing else is: the bodies' models, the props and the HUD's atlas stay on the GPU.
  Run through a hub: the title scene, the Town, the land, the Town, the land, the
  characters over the title scene and the land again, each drawn right.
- **The prediction runs on the land's collider** (section 4), and so does every other
  trace of the online frame, through the one world the body stands on: the
  reconciliation and its replay, the third person's camera and its re-aim, a name hidden
  by what stands between, what muffles a sound, the own bolts' flight, the Classic
  style's picks and sight. The Classic style's walk to a click goes straight at its goal
  on land: its grid is a flood from where the body stands, which on a land is the whole
  land (section 7's tiles are not used by that walk yet); it is given up once the body has
  stood a second short of its goal, as a map's walk is where no way leads on, and the
  player is told so of an action (2026-12-26, the review: it pressed on a wall until the
  next click). A click's ray begins at the end
  of the depth's range nearer the eye (2026-12-26, the review: on land, whose range runs
  the other way, it began on the far plane and looked back, so a click picked nothing and
  walked nowhere); a map's ray is the same to the bit.
- **The other bodies** come and go as the zone sends them (section 6) and are drawn as on
  a map, with their names, rings, effects and cues. They are lit by where the own body
  stands (level ground's light in the open, a piece's own within one): one light a frame
  for every body. A signpost's words are hidden by the land between, as a body's name is.
  **At the edge of section 6's rule a body dissolves**: each other body has a share of
  itself that is drawn (the bodies' veil; `land::Edge`), which rises to the whole over a
  quarter of a second from the frame the zone first sends it and falls as fast once a
  snapshot leaves it out, while the body is drawn on along its last way; one sent again
  while it dissolves goes on from the share it has. Until this it stood there whole, or
  was gone, from one frame to the next (measured below). What the zone sends is not
  changed, and on a map nothing of this is done.
- **A land's zone says its name** in the banner's lane when the body walks into it
  (CLIENT.md 4.7), once on entering: a body is in a zone for this once it stands four
  metres inside the zone's line and on the line it is where it was (`land::zone_said`),
  so walking along a line says nothing twice. The corner's line and the record's
  `game.zone` say the same place, from the words table's `place.<key>`. Never a card,
  never a pause. (The banner does not fade in: it is the lane's own, three seconds.)
  From the same frame the air's sound is the zone's (`gm_ambience` of its air, as a map's
  worldspawn names it): the wind in Quarry Hills, the murmur and the wind in the City.
- **`scripts/dev/land.sh online`** starts a zone alone on the pair, a few bots and the
  client on it, muted; where the checkout has the play stack on land it starts that
  (docs/BUILDING.md "Land").

**Measured (2026-12-25, release build of 6f9b20b0: the last package with `world/nav-on-land`
9ff513bc and `world/zone-on-land` 60876c83 merged in; the zone and its bots on the same
machine over UDP on loopback, the client in a window on a stage's own display; Ryzen 9
9950X shared with fourteen other agents, the load said with each number).**
*Opening the pair whole*: 1,482 tiles, 112.8 MB of vertices; read in 9 to 39 ms, meshed in
122 to 393 ms, the world made in 20 to 61 ms (the spread is the machine's load); peak RSS
in a window 416 MiB on the GTX 1070 Ti and 552 to 578 MiB on the software GPU (offline
about a start, in a window, 375 MiB there with 478 tiles): over every line of the client's
memory, as the land about a start was, until tiles are loaded by the eye's place. A run
that opened the land three times (through the hub: land, Town, land, title scene, land)
peaked at 749 MiB on the software GPU; where that memory stays was not looked into.
*The walk* (a UI script of 136 places, `towards`, CLIENT.md 9.1): a client and thirty
walking bots on one zone; the client from the fork of the roads down the North Road,
through the gate's passage and down North Street to the Great Square, 79,483 units (2,484
m) in 258 s of walking, 0 corrections in 16,950 snapshots and none unexplained; 22 of the
bots were seen, the nearest 400 units off, twelve drawn at once at the most. Again for
the pictures on the GTX: 79,607 units, 0 corrections in 17,321 snapshots. To and fro
through the gate among eight wanderers: 4 corrections, none unexplained, 2.7 units at the
most (a body walked into). *Two clients* outside the gate, walked towards each other and
stood 198 units apart: each drew the other within 0.11 units of where that body's own
prediction had it (the wire's quarter of a unit), with no correction on either side.
*A fight* at the West Pass (the zone not `--wild`, so that the bot is of the other team): a
dagger's blow on a bot that stands (its number over the bot, the bot's ring and wind-up
drawn), a knife thrown over open ground that flies its 300 units and is gone, one thrown
up the slope south of the pass that ends on the slope 235 units off, 0.185 s after it left
the hand (`own-bolt-end` at the place the land's collider stops it); the cues in a WAV of
the frame clock and its trace, never played.
*The frame on the software GPU*, 1280x720, against 40 ms and the longest frame against 50
ms. The walk, the load rising from 12 to 44: the median of the seconds' mean frames 15.6
ms (the hills 13.5, the gate 20.7, North Street 17.1, the Great Square 11.8); the longest
frame 81 ms, and 25 of 260 seconds had one over 50 ms, in every stretch of the walk; at the
gate the longest 58.1 ms, at the zone's line, which runs through the gatehouse, 53.9. To
and fro through the gate and over the line, eight crossings a run of 44 s, turn about
offline (the land alone), in a zone alone and in a zone with eight wanderers at the gate
(nine bodies drawn), two sittings of two rounds, the first at load 21 to 47 and the second
at 13 to 22. For each run: the median of the seconds' mean frames; the seconds' longest
frames, their median and the worst; the same for the seconds that ended within 320 units
of the line; ms:

| Run | First sitting | Second sitting |
|---|---|---|
| offline, first round | 12.9; 18.3 and 66.0; by the line 19.7 and 66.0 | 13.7; 17.9 and 41.1; 19.5 and 24.4 |
| offline, second round | 23.5; 100.2 and 210.9; 114.0 and 201.1 | 10.4; 13.1 and 75.2; 14.4 and 25.5 |
| in a zone alone, first | 12.5; 17.5 and 238.0; 18.9 and 238.0 | 12.8; 16.1 and 72.4; 17.1 and 72.4 |
| in a zone alone, second | 11.7; 15.7 and 428.6; 17.0 and 184.0 | 10.0; 12.9 and 29.0; 13.0 and 17.4 |
| with eight wanderers, first | 24.8; 34.6 and 259.9; 39.1 and 195.2 | 14.6; 19.0 and 46.9; 18.9 and 31.3 |
| with eight wanderers, second | 14.1; 17.5 and 28.6; 18.4 and 24.4 | 15.8; 26.6 and 223.0; 25.3 and 223.0 |

In eleven of the twelve runs the seconds by the line had a longest frame of 13 to 39 ms at
the median, inside the 50 ms; single frames of 66 to 430 ms came in seven of the twelve,
offline as in a zone, by the line and away from it. They are the machine's (a test of
another seat on seventeen cores, compilers): the land alone, with no zone, had them, and
two runs with the zone, its nine bodies and eight crossings of the line had none (their
longest frames 28.6 and 46.9 ms, 24.4 and 31.3 by the line). Being in a zone costs the frame
nothing this measurement can tell from the load; nine bodies at the gate cost one to two
milliseconds. Headless and offline at the walk's places on the tip (load 13; 600 frames at
1920x1080, 120 at 1280x720 on the software GPU): the integrated GPU 1.37 to 1.58 ms at the
median (99th 4.2 to 8.1, the longest 13.4 at the line), the GTX 0.42 to 0.48 (99th 3.3 to
4.0), the software GPU 9.7 to 12.2 (99th 15.3 to 17.7, the longest 17.8
at the line). **A GPU's frame in a zone was not measured**: a stage's display (Xvfb) has
no DRI3, so the integrated GPU cannot present there, and the GTX presents by copying each
frame out, 36 to 40 ms whatever is drawn; a window on the owner's own display was not
opened.
*The edge of the zone's rule* (a zone told to send the nearest four, fourteen wanderers
about the Great Square, a client that stands; what was drawn read every 0.4 s for 103 s):
four or five bodies drawn; 23 came into the picture and 23 went out of it, 1,146 to 1,836
units off; a stay lasted from one reading to 129 (the median 8, about three seconds). So
a body at the rule's edge popped in and out, and two bodies about as far as each other
change places as often as they pass each other in rank. The client draws what it is sent:
it makes the pop a dissolve (above; in bursts of a client's frames, a second client that
came to the gate and left the zone: the body's drawn pixels go 558, 632, 709 ... 1,117
over nine frames as it comes and 713, 667, 582 ... 91, 0 over sixteen as it goes; its
name's plate still comes and goes at once); it cannot make a body stay. What cures the
coming and going is a margin in the rule itself (taken within the rule, let go only a
little beyond it), which is the zone's.
*What holds the memory* (the tester's walk peaked at 351 MiB on the GTX and 366 MiB on the
software GPU in a window, over `[art]`'s desktop 320 MiB; taken apart headless and offline
at the fork, the peak by difference, the GTX at 1920x1080 and the software GPU at
1280x720): the client on a map before any land, 157 and 222 MiB; the land's world, whole,
its pipelines and its piece, some 30 to 55 MiB; the drawn tiles' vertices, four steps of
every tile within the far plane whatever step is drawn, which on a GPU are the driver's
(23 MiB for 64 MB of them, and 42 more at the start while the meshes are on both sides)
and on the software GPU the process's at two and a half times their size (197 MiB for
79 MB: every tile has buffers of its own); the trees, 15 MiB; all of the pair drawn, 284
and 508 MiB. What would bring it under the line is holding only the steps a tile can be
drawn at from where the eye is: loading by the eye's place.

**What it lacks to the eye** (looked at on the walk's eleven pictures at 1920x1080 on the
GTX, the two clients' four, the fight's bursts and the hub's seven; the package's, kept
outside the repository). What the land lacked before it lacks in a zone (no shadow, the
seam of light and stone at the piece, flat kinds). **The sky's bands** (the tester's
walk: rings round the sun and bands across the sky in a window on a GPU, the stored
pixels a step apart): a land's sky fills half the frame and rises slowly, so a step of
the screen's eight bits is a band tens of pixels wide; the grain taken over from the
map's sky was added before the sun's glow and the horizon's haze, which were therefore
not grained, and its noise, a sine of the pixel's place, has lost its last digits a
thousand pixels in. The land's sky is now grained once, as the screen stores it, after
haze and glow, by a little over a step, with a noise that is even at every pixel: of the
means of 24 pixels across the glow, 40 and 51 in a hundred sat within a tenth of a whole
step in the tester's pictures and 37 and 29 in this build before, where a fifth would by
chance; 21 and 15 after. The map's sky keeps its grain (its pictures are the same bytes),
and on an adapter that is a CPU neither sky has any, by the plain air's rule (LOOK.md
14.6): bands ten pixels wide there, on land as on today's maps.

New with the zone: a body that arrives at the North Gate's spawns stands a metre from a
tower's wall and looks at it (the spawns are at x 192 either side of the road, the passage
is at 0); a name's plate at 50 m is larger than the body under it; every body is lit as
the own one is, so a body in the passage seen from the road is as bright as the road; a
pale upright stripe on the steep mountain face south of the West Pass, where two tiles
drawn at different steps meet; the hub's zone of the land has no words yet (`country` is
read in the travel list and under "Last seen").

**For the packages that follow.** *Loading by the eye's place*: `Land::open_whole` and
`App::switch_land` are where a land is taken whole today; the world must hold the tile a
body stands in before the body is placed (section 4), which the first snapshot's place
gives; `zone_said` needs only the manifest's zones; the name's banner, the corner and the
light ask the own body's place a frame. *A browser*: the welcome's path is native today
(`#[cfg]`): a page would fetch the manifest by the land's name as it fetches a map,
compare its hash and then fetch tiles; the depth's turn (`set_depth`) is native too and a
browser build makes its pipelines once, as before.

Rejected: a flag or a second binary for land (the welcome is the switch); the renderer and
the bodies' models made again at the switch (every model, prop and atlas the content
handed out would have to be handed out again: the pipelines alone hold the depth); both
depths' pipelines made at the start (twice the pipelines of every run for a change most
runs never make); the land's depth for maps too (section 8, above: their pictures are the
same bytes only with their own); a land opened in the background while the map stays up
(the land is read in a third of a second: a map is loaded in the frame of its welcome
too); the land's name said by the process's zone name (one process is the whole country:
section 5); a banner at every crossing of a line (a body on a line would be told its place
at every step).

Rejected: one mesh for the whole land (12 million triangles); the kinds as a texture over
the land sampled by pixel (it keeps a road crisp at any distance and is what the ground's
tiles will want; it costs a sample a pixel on the software GPU and an atlas the streaming
must keep, and a blocked-out land needs neither); the steps sharing one set of vertices (a
coarse cell would take one fine cell's paint: a road breaks into dashes); a cell's holes
by `discard` (a test in every pixel of ground for two tiles of 1,482); the land's depth
for maps too (their pictures are the same to the byte only with their own); a piece's
vertices moved to the land's frame (an f32 147,000 units out is a 64th of a unit, and the
map's shader would need the land's fog); a piece's sky drawn (a box of sky round the
gate); the water as one polygon a body (the sea is the whole sheet: its fog by vertex
would be the far plane's, and nothing of it could be culled); a fall wherever the ground
beyond an edge is lower (924 of them on the pair, 721 round the lake); a tree's band cut
in the shader (a tree outside it drawn as a point: every tree of a block was sent, three
times the vertices in a wood of real trees); billboards; every tree tested each frame
(only those of the blocks a band's line crosses are: some hundreds); the sky drawn
first (the software GPU would shade every pixel of it twice); the fog by pixel on land
(by vertex it is the same picture: a cell is 4 to 32 m and the fog 1 in 80,000 a unit).

**As built: the land wears its tiles (2026-12-26, package K3: `land.rs`, `land/wear.rs`,
`land.wgsl`; the table and its rules are CONTENT.md 16; nothing of gm-land or the land's files
changed).** The valley's designer chose the numbers by mock pictures (kept outside the
repository: "What the valley wears", G2); the drawing follows them where it says.

- **The kinds.** Each tile's kinds go to the GPU once, as a block of its cells with a ring
  of its neighbours' round it, in one texture of bytes for the whole land. A pixel of
  ground gathers the four cells whose middles surround it; where they are one kind it wears
  that kind. Where they are more, each kind's weight by the pixel's place between them is
  raised or lowered by a noise of 3 m of its own (0.55 of it), and a kind is worn as far as
  it comes within its softness of the strongest (the designer's rule): two kinds meet over
  an irregular edge of one to two metres, not at a cell's edge or along a ramp ruled by the
  grid. A tile is projected from above in the world's metres (the picture's x along x, its
  top to the north, as qbsp lays a floor), times its tint and its macro, lit as before. The
  land's tiles are one texture array, the tiles its table names for its palette (32 at
  the most, at the tier's side in the GPU's format, made as a map's: CONTENT.md 15.2).
- **Open ground** (the grass, Quarry Hills' grass) is its own below 370 to 430 m and drier
  above, by the height and a noise of 30 m; the generator's rock and snow cells (its 40
  degrees and 850 m, a staircase of cells) wear the grass under them, and the drawing
  decides them again. The flats are darker and cooler under 0.5 m over the sea and dry from
  2 m (the country's table, 2026-12-26):
- **Rock** by steepness, from the normal at the pixel, from 34 to 42 degrees with 5 degrees
  of noise: its tile projected along the three axes and blended by the normal, so it does
  not stretch down a face, and banded by a noise of the height every 20 m, so a valley wall
  of 50 to 60 degrees is layered rock and not one grey sheet. **Snow** from 830 to 890 m
  with 40 m of noise, taken off faces steeper than 46 to 56 degrees, so cliffs above the
  line stay rock and the snow's edge follows the land, not the cells. What the steep rule
  lays over the ground goes by the cells under it (2026-12-26): a kind's own steep wear
  where one of the pixel's four cells names one (a quarry's pale cut faces; chalk with its
  bands at half), none where one keeps its own tile (a bank, a bed, mud: cut by hand or by
  water), the rule's rock elsewhere; far off by the cells about each corner, which carries
  it in its paint's last byte. It costs no read: the four cells are gathered already. The slow noises
  (40, 60 and 120 m) are read at the corners and blended; the rest at the pixel, each one
  filtered read of a texture of noise of 256 a side (a run of hashes cost 3 ms on the
  integrated GPU).
- **Far off.** Tiles are read to 256 m and fade into the flat colours by 512 m. A tile
  wholly past 512 m is drawn by a pipeline of its own that reads no tile (only the noise):
  the near ground's registers cost every pixel of the shader they are in. The flat colour
  at a node is now the mean of the cells about it (at a coarse step, about its coarse
  node), open ground's by the node's height, blended across the triangle; it was the cell's
  own, flat, so a far border was a staircase. Rock with its bands and snow are laid over it
  in their flat colours, so a mountain at 3 km is layered rock with snow. An adapter that
  is a CPU reads no tile at all (LOOK.md 14.6, the plain way): its ground is the flat
  colours with the same blends and rules, softer at the feet than the cells were.
- **The solids** wear their colours' tiles, the walls and the roof each their own (the
  table's `[[solid]]` rows), in the world's own metres: across a face level and up it (a
  roof along its eaves and up its slope, a level face from above), measured from the land's
  origin, so a long wall repeats its tile along its length and the stretches of a straight
  wall continue; the whole repeats under a face's least are taken off before the f32. A
  vertex is 28 bytes: its place on its tile in repeats, and the tint and the layer in its
  paint (or its flat colour and no layer: the water, a paint the table does not name). An
  adapter that is a CPU draws each face in its tile's average times its tint. Not drawn
  yet: the designer's plinth of dry stone on a cottage's wall.
- **Drawn near, drawn far** (14): an instance with a reach is drawn within it as its whole
  model and not past it (never as a crown, and no further than the adapter's crown band, a
  CPU's 96 m); a solid with a distance is drawn only when the eye is farther than that from
  the middle of its footprint at its base, where the model that stands for it near has its
  foot. Such a solid's faces come after its tile's other solids and its water, a run of
  indices each, so a frame draws a tile's solids in one draw or a few; a collider only is
  never drawn. The switch is hard, no fade. A solid is hidden only as far as the model
  that stands for it is drawn this frame (2026-12-26, the review: between an adapter's
  crown band and the solid's distance neither was drawn): the model of the instance with
  a reach whose foot is within 2 m of the solid's point, tied when the land is meshed,
  drawn to the crown band's end; with no trees drawn, a model the pack lacks or no model
  at its foot the box is drawn at every distance, and a CPU adapter switches at 96 m. Measured on the first build with the valley's
  strewn things (61,895 instances in the zone, ground cover to 60 m, rocks, haystacks and
  vines to 400 m), V06 on the integrated GPU as above, load 5 to 7: 16.3 and 16.5 ms a frame
  without the reach, 12.1 and 12.2 ms with it (3.10 to 2.50 million triangles).

**Measured** (release builds, headless, 1920x1080, the integrated GPU (RADV, the Ryzen 9
9950X's), V06 of the valley's views, 600 frames turning; before is the branch's base, 219a11ea,
load 5 to 8; three runs each, turn about): the median frame 10.49, 10.55
and 10.58 ms before, 12.04, 12.14 and 11.97 ms after: **+1.5 ms**. Without the scenery
(`--no-scenery`, load 6 to 12): 0.73 ms before; 1.25 ms with the flat colours, blends and
rules but no tile read; 2.3 to 2.4 ms with the tiles. The tiles near the eye are the rest:
one gathered read of the kinds and two of the tiles a pixel. What to cut, by the same
measurement: the rules 0.3 ms, the macro 0.1 ms, the anisotropy 0.1 ms; reading the tiles
to 200 m in place of 512 m about 0.15 ms. The first build of this package, its noise by
hashes and its blend in arrays indexed by a variable, was +7.4 ms.

Rejected: a blend wider than a cell (sixteen reads a pixel where four do the cell); a
kind's weights carried by the vertices (the three corners of a triangle touch up to eight
cells' kinds, and the steps' index buffers are shared by every tile, so a vertex cannot
know its triangle); a layer of weights a kind (as many textures as kinds); the far ground
textured (it repeats and costs, and the mips make it its mean anyway); the noise by hashes
in the shader (above).

**For the land's browser package** (the review RV4, F5): the kinds are read with
`textureGather`, which WebGL2 has not: that build reads the four cells with four loads (what
the first build did, a few hundredths of a millisecond more), or gathers on WebGPU alone.

**As built: the land held by the eye (2026-12-26, package K7: `land.rs`, `land/stream.rs`,
`land/water.rs`; nothing of gm-land changed).** The client holds the land about the body,
offline and in a zone alike, and no longer reads the whole land:

- **Levels.** A tile within the distance from which the frame draws its coarsest step
  (1,408 m at 1080 lines, followed from the frame's height) and a tile's side is held at
  every step; past it, as far as the land is drawn (the last ring's end on a GPU, the
  adapter's range on one that is a CPU), at the coarsest step alone, which is what a frame
  draws there; past that and a tile's side, not at all. A tile is let go, or keeps only its
  coarsest step (copied on the GPU, no meshing), only when it is two tiles' sides past those
  distances, so turning round at a border lets nothing go. Distances are the adapter's and
  the frame's, never the land's: nine zones need no change.
- **Off the frame's thread.** Two threads read a tile with its eight neighbours (the
  heights, kinds, feet and falls a tile's mesh asks of them reach a few cells over its
  edge) and mesh it; the frame takes in what has come for 2 ms at the most (a tile at
  least). What is asked is ordered by the distance from the nearer of the body and where
  it will be four seconds on at its speed and heading, and asked again in that order
  whenever the body has moved a 32nd of a tile, so what lies ahead comes first.
- **The same tile draws a solid** whatever is held: the first the land lists that carries
  it (it was the first held). A fall is found with the tile its edge's middle stands on,
  by the ground about it (it was found once for the whole land).
- **A start and an arrival** (a body moved more than 4,096 units in a frame: the zone
  placing it, a respawn) mesh what the frame shows on every thread before it is shown,
  and make the world about the body (section 4); the margins come in behind. A zone's
  land is opened about the land's first spawn and held about the body once the zone has
  placed it.
- **The near ground's kinds** go to 128 slots of one texture, taken within the tiles'
  reach and a tile's side and given up past two; a tile without one is drawn in its flat
  colours, as past the reach.

Measured (release builds, headless, 1920x1080, the integrated GPU (RADV); the base is the
walk's commit, the land is the first build; one run each): the walk from the West Pass down
the North Road through the North Gate to the Bell Tower (`--walk`, 4.3 km, 25,885 frames
of a sixtieth): the longest frame 93.7 ms before (13 frames over 50 ms, load 1.7 to 3.5)
and 22.5 ms after (none over 33 ms, load 9.3 to 5.4); the 99th percentile 12.0 and 6.4 ms;
the peak RSS 266.3 and 226.4 MiB. V06 turning for 600 frames: 275.6 and 213.6 MiB. The
start holds 1,458 of the land's 1,482 tiles either way (the drawn distance covers nearly
all of three zones), 119 of them at every step, 15.9 MB of vertices against 65.0, the world
of 30 tiles made in 6 ms against 41. The pictures at the North Gate looking ahead and back
and at V06 are the same to the bit before and after. Rejected: meshing a tile from its
file alone (its edges' normals, kinds and falls ask its neighbours: borders would show);
holding a step a tile is not drawn at (four steps of every tile was 65 MB of vertices);
a tile's kinds for every tile held (17 MB of bytes for nine zones, read only within 512 m);
the threads' results taken without a budget (a frame would pay for every tile at once).

**Fixed forward after review RV5 (2026-12-26, package K8).** What is held at every step
follows the frame's height, not its zoom: a scope of 4 asked every tile within 6.5 km at
every step, and the frame it was let down coarsened 1,218 tiles at once. A frame coarsens
16 tiles at most, the rest on the frames after, and a frame's copies go in one encoder and
one submit with the frame. A mesh dropped while its tile is wanted and not held makes the
next frame plan again (it waited for the body to move 256 units). The near ground's kinds
have 128 slots, given in slot order: a land whose tile's side is under about 3,000 units
can run out of them near the eye. The world about a body the zone places far off (an
entry, a respawn, a return) is made where the placement is learnt, before the frame's
ticks are predicted (`Land::hold_about`; it was made in the draw's half, a tick late, and
not at all in a frame whose surface was not acquired), as section 4 says of an arrival. A
tile whose file cannot be read is left out of the world, a wall where it lies, said once,
and the world is made of the rest; a neighbour that cannot be read is as the land's edge
to a tile meshed beside it (one damaged tile stopped every world from being made, with a
warning every frame, and kept its eight neighbours from being meshed).
Fixed forward after review RV6 (2026-12-26, package K10): what a start or an arrival reads
on every thread leaves an unreadable tile out in the same way (said once, a wall where it
lies, a neighbour meshed beside it as at the land's edge); one damaged tile within the drawn
reach failed the whole load, so a start there did not open the land and an arrival there
was shown none of the tiles about the body. A window of tiles whose world cannot be made
(its parts refused) is tried and said once, not again until the body's window is another
(review RV6, finding 10: twice a frame).

**A fall over a sloping cliff (2026-12-26, package K8).** A fall's sheet hung straight down
from its edge, so over a cliff that slopes out under the lip it stood inside the rock and
only its top showed, a blue notch (the Spring's 30 m fall, V35). Its foot now stands out
from the edge as far as a straight sheet down to the lower water must to clear the ground
under it, a quarter, a half and three quarters down (the nearest of none, half and all the
way to where that water was found, and 64 and 128 units past it); a weir's stays upright.

**A face as wide as the water below it; a high fall broken (2026-12-27, TB-88).** A single
face (a weir's upright one, or a fall higher than 3 m) is now as wide as the ground under
the lower water's level holds where the face meets it, top to foot, and a low step's strips
no wider than their foot, the first as wide as it ends: edges that run on over the bank
beside a sill hung plates down the bank, a film over its own lowest ground (V29). A fall
higher than a step (the Spring's) is drawn in ten bands down: at each side no other fall of
its tile shares it narrows by 8% of its width at the lip, spreads by 6% of its height to the
foot (2 m at most), and wanders by up to 22% of its width by a hash of its place, with a
strand of water beside it from under the lip to partway down; the white at its foot and the
spray follow the width it holds and the spread. Client only: no pin moved for it. Rejected:
fading the sides in the shader (the face is opaque, drawn with the solids; a seen-through
face sorts against the spray). **The Spring's pool** (`pool`, 20 by 18 m at 329.5 m, in the
first build since WV1) does not show from V35 because of the eye: V35 stands in the stream's
cut, its eye 1.4 m over the bed and so at the hollow's floor (330.0 m), 0.5 m over the pool
36 to 54 m off; from there a flat pool is a band of under 0.3 degrees behind the floor's rim.
From the hollow's floor 25 m off it lies at the fall's foot with the stream leaving it (the
package's frames). Moving V35's eye is the views table's, not this package's.

**Ground cover grown round the eye (2026-12-26, package K8; the orchestrator's decision of
that day, CONTENT.md 17).** Tufts, tall grass, flowers, pebbles and mushrooms are no
instances of the land: the client grows them from the kind of ground under each cell of
1 m, by the content's table, round the body (`land/cover.rs`). A cell's place, whether it
grows, its model, yaw and scale are a hash of its indices (the same on every machine); it
grows where the hash's share is under its row's density at its distance times the cell's
area, so the thinning to none at the row's reach keeps the same things as the eye moves.
It keeps off ground steeper than 35 degrees, water over the ground, a kind that grows
nothing (a way, a bank, a bed) by 1.5 m, and where a body's box would meet a solid, a
trunk's or a rock's box or a piece (about half a metre). Not kept off as the generator
did: a solid's 3 m, a piece's hole's 4 m, a placed thing's 2 m and a tree's 1.6 m (the
client has the boxes, not the margins), and a placed thing without a box. Blocks of 16 m
are looked at once when they come within reach, all on the first frame and six a frame
after, and let go past it. The things are drawn as the trees' models are, by a second
`Trees` of the cover's models, culled by block. The switch is the table's `on`, false while
the land still strews the same models; `--grown-cover` grows them anyway and leaves the
land's instances of those models undrawn. Measured once, V06 on the integrated GPU (RADV,
`WGPU_POWER_PREF=low`, 600 frames, load 5 to 10): 11.86 ms a frame (p99 15.68) before and
12.19 ms (p99 16.05) with 440 things drawn of 5,354 held, at the designer's density.
Rejected: a denser stored rule or a wider index (the decision); growing on the GPU (a pass
of its own for 0.3 ms).

**The switch turned (2026-12-26, package G9).** No land's rule strews the five models now:
the valley's `cover_meadows`, `cover_woods` and `cover_verges` left `dressing-rules.toml`
(the pair's and the six zones' rules never strewed them; the banks' reeds stay a rule, for
they need the water's edge the generator knows), and `on` is true. The valley's instances
went from 62,016 to 37,714 in the country's build (24,302 of the zone's 65,536 given back),
the land's files 308 KB smaller (the first build 7,637,743 to 7,329,623 bytes, the country
10,090,054 to 9,781,929); the first build's, the lake's and the country's pins were taken
again, the pair's did not move. Rejected: the land's strewn cover kept beyond the grown
cover's reach (the same models twice on a meadow, and the cap kept full).

**Grown things rise from the ground (2026-12-26, package K10; review RV6, finding 1).** A
grown thing came and went at its whole size the frame the density at its distance passed
its share (668 in one frame within 20 m in 10 s at a run on the old table). Each thing now
knows the distance it grows to (where the density times a cell's area falls to its share,
found once when its block is looked at) and rises from the ground over the last 4 m before
it, sinking past it: nothing appears or goes whole. The things drawn and their count are
the same, only their size changes, and a frame no longer asks the table's density of each.
The blocks are looked at a row of 16 cells at a time within 1 ms a frame, the nearest first
(review RV6, finding 4: the first frame and every arrival looked at about sixty blocks at
once, 65 ms; a block is about 1.1 ms natively), beside the stream's 2 ms; the cover fills
in over the first second. A frame whose eye moved less than 0.1 m and whose blocks did not
change keeps the last frame's things (it made about 130 runs anew).
On an adapter that is a CPU nothing grows past 24 m (768 units, the band a tree is drawn
as its model there), the things near that end rising from the ground (2026-12-27): at the
stream's meadow (90,400, 76,800 units, yaw 10) on llvmpipe at 1280x720, 120 frames, load
3.2, 24.2 ms a frame with the table's 60 m (p99 31.5; 1,241 things drawn) and 14.0 ms with
24 m (p99 15.7; 503 drawn), against 12.1 ms without the cover (the designer's, G9).

**The table tuned by pictures (2026-12-26, package G9).** Every ground kind of the three
palettes has a row or is named bare in the table's last comment (the night's review: the
moor, the marsh and the reed beds grew nothing, and a kind without a row keeps its
neighbours' cover 1.5 m off). The moor grows dry tall grass and tufts in its heather (0.15 a
square metre), the marsh rushes (the tall grass, 0.3), the reed beds tall grass (0.4), the
dry beck pebbles; the yards, the sand, the fields, the peat, the hearths, the ways and the
banks stay bare (a path and a yard stay bare: G5's sprinkle on the yards went). The meadow
takes 0.45, a tenth of it tall grass and smaller flowers (0.6 to 1.0); a wood's floor 0.15
of tufts, pebbles and smaller mushrooms, not a meadow's. `feet` equals `at_30` in every row
(the review: a thing appears whole the frame the density at its distance passes its share):
nothing comes or goes within 30 m as the eye moves, where the old meadow changed 7.6 things
a metre within 20 m (76 a second at a run); what changes is past 30 m. Measured once at the
meadow by the stream (90,400, 76,800 units, yaw 10), release builds, 600 frames turning, the
GTX 1070 Ti, load 5 to 9: 2.43 ms a frame without the cover, 2.49 with the old table (621
things drawn), 2.53 with this one (1,319 drawn of 6,432 held): +0.10 ms. On the software
adapter (llvmpipe, 120 frames): 12.1, 22.8 and 27.9 ms. Rejected: the meadow at 0.7 (fuller
at 30 m, about +0.2 ms by its count, but `bo_grass` is also the Green and the City's Green,
where it stood as a wall of hay; a kind of their own would let the meadows take it); the
`reeds` model in the table (the client would hide the banks' reeds the land strews).

**The land in a browser (2026-12-26, package K10; the architect's decisions of that day).**
Both browser builds draw and walk a land; the native client does what it did.

- **Named and served.** A page names a land as it names a map (`land=NAME`, offline, with
  `start=X,Y,Z,YAW`; `land-cpu=1` on a software page, which holds and draws it as near as an
  adapter that is a CPU does natively). `scripts/build-web.sh` copies the lands a page is meant
  to name (`country`, or what `LANDS` names; built when missing) to `assets/lands/NAME/`
  beside the maps, as written: a file a tile.
- **Fetched one by one.** The manifest comes once; each tile at its own address with the
  manifest's hash of it (`tiles/c3_r-2.gmlt?h=...`), from the browser's cache when it has it
  (`force-cache`): a cache cannot hand an old tile to a new manifest (14, RW1), and a tile met
  again is never fetched over the network again. What comes is checked by
  `Manifest::tile_from`. Six are asked at once, in the order of the jobs that read them (the
  nearest to the body and to where it heads first). A tile that fails to come is a wall
  where it lies and is asked again four seconds later (one that fails again twice as long
  after, up to 16 s since 2026-12-27, a minute before, well inside a placed body's 30 s
  wait: review RV7, finding 6, and RV11, finding 10; while one within the world's reach of the
  body is failing the page's status line says "The land ahead is still coming.", gone when
  it has come), of the site and not of the cache
  (`reload`; review RV7: the browser's cache kept an HTTP error as it keeps a file and
  `force-cache` handed it back at every ask, on every visit); so is a tile whose bytes are
  not the manifest's, and a piece that fails (once more at the start, then every four
  seconds behind it, its ground open until it comes). A file that has not come in 10 s is
  given up (its request aborted) and counts as failed, so one that never answers delays the
  first frame by 10 s and does not hold it, nor a world nor the pieces (review RV7, finding
  5: no frame in 60 s); the manifest is waited for 45 s, as a map is. The tiles read are kept, 256 of
  them, trimmed once a frame and never inside a job, and a world made without a tile that
  may yet come does not hold it (review RV7, 2026-12-27: a world's job let kept tiles of its
  own window go as it read the tiles that had come, walled them off under the body, and
  asked no new world until the body had moved a tile's side, which the wall kept it from).
  A tile that failed to come is not prepared for a world: it is a wall in it until it has
  come, its solids read from it then (an empty list prepared for it stood for its solids in
  every later world, review RV7, finding 3), and bytes that are not the manifest's make a
  tile one that failed, asked again after the pause. A world made without a tile as a wall
  is made again when the tile comes, not at each ask (the recheck of review RV7: a world at
  every retry), the wall said once a tile; and in a browser a world is never made whole on
  the frame, even when the body stands beside a tile that has come. When a tile that had failed comes, the
  tiles held beside it are meshed again: they were meshed with the land's edge on its side
  (review RV7, finding 7). What a long walk would grow is not kept (finding 9): the bytes of
  tiles that came and that no job reads any longer are let go at the next plan (the
  browser's cache keeps them); a page reads the resource timings (`land_net_bytes`) only
  with `report`; offline the manifest is asked at its own address and checked with the site
  (`no-cache`), one entry in the cache and not one a visit. A connection that failed with no
  answer at all is asked once more at once (a page server's reset is not a failed file).
- **The same jobs, on the frame.** A browser has no thread: the jobs the native threads do
  (a tile's mesh, a world) run on the frame within the native budget, 2 ms, one job at the
  least, each once its tiles have come. A world was 9 to 29 ms made at once (29 tiles,
  5,073 solids about the Gateway; natively 4.4 ms, 4.0 of it the solids' planes), so a
  browser prepares a tile's solids a job at a time (`gm_land::Prepared`, the planes of
  `Solid::brush`) and makes the world of them (`LandWorld::from_prepared`, the same world to
  the plane: a test holds it) in 1.5 to 3.0 ms. A tile's mesh took 0.5 to 0.6 ms (mean),
  3.8 at the most.
- **The start.** A browser's first frame waits for the tiles held at every step about the
  start (113 at the Gateway) and the world's window, 165 tiles, and for the pieces within the
  world's reach: the far land fills in over the first seconds, the nearest first (15 s for
  the country's 1,482 tiles on loopback). The other pieces come behind, the nearest first;
  until one has come its ground is open where it stands. The trees' models (3.7 MB for the
  country's 59) and the ground's tiles come behind the first frame too, as a map's tiles do
  (the site lists the scenery's files, `files.txt`); a model or its crown that fails is
  asked again after 4 s, waiting in the queue and not in a worker, three times at the most,
  the last time drawn without the crown (review RV7, finding 4 and its recheck). Since RV9's
  cure it is asked again for as long as it fails, waits doubling to 16 s; a crown that fails a
  third time has its trees drawn bare (2026-12-27, review RV11, finding 10: they stayed
  undrawn for ever). Left open: the model is fetched again with its crown at every try.
- **The shaders.** WebGL2's shading language has no gather: on the GL backend the four cells
  about a pixel are read with four loads, the same integers in the same order; a tile's step
  is bound at its first vertex, not drawn with a base vertex, which WebGL2 has not (every
  backend). The Gateway's view in WebGPU and in WebGL2 is the same to the bit; against the
  native client's it differs by 2.0 grey on average (2.2% of pixels by more than 16), the
  framing alone (the page's frame is a little wider).

- **Online (2026-12-27).** A zone's Welcome that names a land the page has no map of has
  the page open the land by that name with the zone's hash (its manifest at
  `land.gmlm?h=HASH`, another build refused with a sentence), about the body's place, which
  the zone's first whole snapshot gives (2 s at most, then about the land's first spawn),
  taken as a native client takes its land (`switch_land`: the renderer's pipelines made
  again for the land's depth). The zone places the body: where the world about it is not
  made yet (an arrival far from the first spawn: a returning character at its rest place),
  the body is neither predicted nor moved, no tick is sent (the zone holds it still) and
  the page says the game is loading, until the world of its window is made, behind the
  frames, with every piece whose inner bounds lie within the window (review RV10, a body on
  the church's floor was predicted over the hole until its piece came, 311 corrections in
  10 s; with the church 5 s late it waited 11.3 s, none; until 2026-12-27 a piece that had
  failed counted as held where a tile did not: one rule for both since, RV11, finding 10);
  a tile of the window that failed to come keeps the wait until it comes, for a failed
  tile is a wall of the client's alone (RV10: the body walked inside it, 435 corrections;
  with its own tile failing 15 s it waited 12.1 s, then walked its route, none), and the
  page's line is the land's alone to say (the wait's end wiped it). **The wait is a
  placement's alone and ends** (2026-12-27, K12; review RV11, finding 3): it begins when the
  zone puts the body down (the first snapshot, a respawn, a move further than a quarter of
  an arrival's reach between two frames), never because a walking body comes within 32 m of
  a tile that fails (it froze there and was hit, and a tile that failed for good kept a
  character from every browser); and after 30 s the body plays on what is held: a missing
  tile is a wall to its prediction alone (`LandWorld::with_listed`), and where the missing
  tile is the one under it, its prediction starts in solid and it moves by the zone's
  corrections, as it did before the wait; the page's line ("the land ahead is still coming")
  stays up while a tile within the world's reach keeps failing. Rejected: waiting until the
  zone's two minutes (the reload then does the same). The land's open says the same after 30 s, and a
  zone that puts out for no tick a body whose page still loads its land is told as a load
  that did not finish ("Reload the page."), not as a player away too long (review RV10: two
  minutes of "Loading", then "You were away too long"); since 2026-12-27 (K12, review RV11,
  finding 8) only that kick's sentence is, any other the zone says ("taken elsewhere", "the
  place is full") is its own, and a land's open that was given up (the player went back, or
  the zone was a map's) is forgotten. Until its first tick the body is solid in the zone
  and can be hurt (review RV10: a body killed while its page still read "Loading"): opened
  about the body, the land's first tiles are the body's and it waits once (2026-12-27: from
  the Welcome to the first predicted tick 554 ms at 2.2 km from the first spawn on WebGL2,
  524 on WebGPU, 4.0 s with every land file 100 ms late, where it was opened about the first
  spawn and waited 246 ms and 1.2 s more besides); the zone's half (a body that has not
  ticked is not hurt) is the server's. Run through `scripts/dev/land-stack.sh` on a stage slot, both builds: a
  character at the Gateway ran 200 m south, the client's last place and the hub's record
  of it the same to the unit (77,760.5, 62,076.0), no correction in 2,537 snapshots; a
  character placed 2.3 km from the first spawn waited 246 ms for its world (1,229 ms with
  every tile 100 ms late), its height the zone's from the first report, no correction.

Measured (2026-12-26, the integrated GPU (RADV) through headless Chrome, muted, loopback,
the country land of nine zones, one run each, load 2 to 13): the first frame at the Gateway
with the land under the body 672 ms (WebGPU) and 827 ms (WebGL2); 1,731,945 bytes of land
for it (165 tiles and the smithy); 10.4 MB for the whole country, all of it held within 15 s,
every tile once; a walk of 2 km down the North Road (64,471 units) fetched nothing more over
the network. The wasm memory with the whole country held 39.5 MB (WebGPU) and 50.5 MB
(WebGL2) at the Gateway, 37.9 and 46.9 MB after the walk, under the 64 MiB line. Frames at
60 Hz, the 99th percentile 17.4 to 20.9 ms. On the software GPU (SwiftShader, `land-cpu`,
483 tiles held, load 29) 20.8 ms a frame (WebGPU) and 29.7 ms (WebGL2) at 1920x941.

What it costs the browser builds (2026-12-27, the merged tree on main a2a1bc37): the land
added 450,571 and 460,025 bytes of wasm to the WebGPU and WebGL2 builds (133,989 and 135,279
packed), 2,880 to the native client; of the code, 86 copies of the sort (each sort with a
closure of its own: 83 KB) and the shaders' comments (16 KB, a browser fetches every byte)
were the cheap part to cut: the land's sorts call two functions (`stream::by_rows`,
`stream::nearest_first`) and `build.rs` gives the client its shaders without comments or
indentation. That took 38,246 bytes off the WebGL2 wasm (5,309 packed: 1,551,382 of the
1,572,864 line).

Rejected: tiles in packs (the land's format would change, a pack carries tiles nobody wants
and one changed tile is a new pack); a Web Worker (a second instance of the module, a second
copy of the land and a protocol for meshes; shared memory needs headers static hosts do not
send; the slices hold the budget); every piece at the start (a megabyte, the church and the
cloister 1.7 km off); the trees' models before the first frame; the tiles' bytes kept in
the module's memory (the browser's cache keeps them, outside the 64 MiB); the world made
whole in a browser (above).

## 9. Budgets (to be proposed with their measurements)

A `[land]` section of `budgets.toml`: bytes a tile and a zone, committed and downloaded;
what a first session fetches; memory of the client's window of tiles; scenery instances a
tile; the horizon a tier; frame time on land per tier; the zone's tick with 64 and with
200 bodies on land. None is proposed before it is measured.

## 10. Deliberately not done

Time of day and weather. Caves and overhangs in the ground itself (a piece or boxes make
them). Destructible or changing land. Rotated pieces. A seam between two processes in the
first version (section 5). Mounts.

## 11. What is measured, and how

The prototype is two zones of full size from the world plan (section 12), Quarry Hills and
the north of the City, joined at the North Gate. For each number: the command, the commit,
the machine and its load.

| What | How | Result |
|---|---|---|
| Frame time on land, per tier | `gm-client --offline --headless --land DIR --bench`, five views, turn about with the town | section 8 (three views, three adapters; seven with the gate, the water and the trees, WL4b; not yet turn about with the town, nor on a phone) |
| The longest frame at a zone's line and through the gate | the same, walking | in a zone, the software GPU at 1280x720, to and fro over the line: 13 to 39 ms at the median of the seconds by the line in eleven of twelve runs, single frames of 66 to 430 ms in seven of them, offline as in a zone (the machine's load; section 8, WL5). Headless at the line: 13.4 ms on the integrated GPU, 17.8 on the software GPU. Not measured: a GPU's frame in a zone, in a window |
| Memory: client, browser, zone | peak RSS, wasm linear memory | the client: section 8 (about a start, offline; in a zone, the whole pair held: 416 MiB on the GTX, 552 to 578 MiB on the software GPU, WL5) |
| Bytes: a tile, a zone, a first walk | raw and packed | |
| Collision: native against wasm | a million sweeps hashed in both | |
| Collision: far from the origin | the same sweeps moved by 144,000 units | |
| Corrections on land | four bots, ten minutes, native and browser | the client's: a walk of 2,484 m among thirty walking bots, 0 in 16,950 snapshots; 4 and 34 to and fro through the gate among eight wanderers, none unexplained (section 8, WL5). The bots': below. A browser's: not run |
| Seams between land, boxes and a piece | a walker's stops a kilometre | the client's walk of 2,484 m over the hills, through the gate's piece and down the street: no stop and no correction (the slowest second 176 units, while a picture was written; section 8, WL5) |
| Navigation | `gm-tools land nav DIR` on the pair (WN1, log 24, branch `world/nav-on-land` on `main` c957f651); `cargo test -p gm-ai --test land` with `GM_LAND` | A tile: 54,849 to 65,536 nodes, 1.13 to 1.29 MB, 196 to 240 ms to flood (the gate's piece, a street, open ground, a wood). The coarse graph of the 301 tiles the zones touch: 66 s on one thread (219 ms a tile), 24,908 areas, 2.4 MB, 38 MB of tiles held while it is made. The designer's walk: found in 0.6 s (0.6 ms of it the areas of its ends and the search over the graph, the rest the floods of the three tiles of its ends; log 32), walked by a mind in 367.6 s at 64 ticks a second and 367.5 s at 20 (W5's along the roads at 320 u/s: 425.4 s), no second under 32 u, 20 tiles built, 5.0 MB of tiles held at most; 642 m off the roads at most. 100 random ways the land's check reaches: 100 found (181 ms at the median, 599 ms at most), 100 walked to their end. Ryzen 9 9950X, load 10 (section 7) |
| Minds on land | `cargo test -p gm-ai --test minds_on_land`; `cargo test -p gm-server --test minds_on_land`; `scripts/check-land-camps.sh` (`CASE=fight`, `CASE=awake`) on the pair with development posts (WN2, logs 14 to 19, branch `world/minds-on-land` on `main` 5a0e3f04) | A test land's camp of five answers as one (pulled one, the four others turn eight ticks later), each keeps its leash, a reset stands them on their posts; a bolt crosses open ground, a hill stops one. Over real UDP a bot of the Soldier's kit pulls a camp and fights it (74 blows in 40 s). On the pair: one camp and one bot, the tick 42 us at the median and 132 at the 99th, 46.7 MB; 64 creatures awake with 16 bots, 0.45 ms and 9.5 ms (the snapshot pass's wall time), the minds 129 us a tick, 7.1 KB a second a player, 63.7 MB, no search given up of 592. 64 creatures at sixteen camps hold 4 tiles round the square (4.6 MB) or 27 spread over Quarry Hills (32.8 MB, 8.2 s at the start). Ryzen 9 9950X, load 9 to 31 (section 7) |
| Roads | `gm-tools land nav DIR` with and without its part `noroads` (WN2, log 18) | The designer's walk 14 m off the roads at most (642 without), 0 m more than 20 m off (3,007), 4,266 m in 425.7 s (the roads' 4,254 m in 425.4 s); the hundred ways all found and walked, 11% longer, 36% on roads (section 7, "Roads") |
| The ceiling of one process | bots on land with section 6's rule: 200, 400, 600 | 600 in one place inside the tick, the memory and the bytes at a moderate load, with bots that receive (below; measured again after review RW2) |
| Build | `land build` a zone, twice, the same bytes | |

**The ceiling of one process (2026-12-24 and 25, package WS1; its rows at 400 and 600 and the
town's from 200 measured again on 2026-12-25 after review RW2).** `scripts/check-land-swarm.sh`
(`BOTS=N CASE=square|roads`, or `MAP=assets/maps/built/town.bsp`): N bots over real UDP on
loopback, on the same machine, 60 s, the zone at 64 Hz with `--wild`, section 6's rule with `K`
96 and `R_far` 6,144; the last report window of 10 s with every bot in. `square`: every arrival
at the Great Square's 16 spawns, wandering within 1,500 units; `roads`: arrivals in turn at
Quarry Hills' and the City's 32 spawns, each walking the road nearest it back and forth. Release
builds, Ryzen 9 9950X, 32 threads, 60 GB, shared with up to fifteen agents; the zone ran at nice
10 like every non-gate shell, so the median tick is the steady number and the mean and the p99
carry what the load did (the load during each run is beside it). The rows at 64 and 200 are
WS1's (branch `world/zone-on-land` at b0d8f0f2, two runs each, every bot in one process; up to
200 a bot received what the zone sent: in the square 11,403 bytes a second of 11,086 at 64 and
19,398 to 19,557 of 18,846 to 19,208 at 200). The rows at 400 and 600 on land are of b6f750c3
and the town's of 69603232 (at 200 of 3982ec6b, before the cap looked its drops up by a search),
all with the cap's cures in (13, F1 and F4), the bots in processes of a hundred, each its own UDP
socket, set going two seconds apart (so that no crowd stacks on a spawn: F3). The script fails a
run whose bots received less than 95% of the bytes the zone sent them or went 60 ticks without a
snapshot: the land's runs received 0.981 to 0.992 of them, the town's at 400 and 600 0.940 to
0.949 (marked). Two runs of each land row, one of each town row (the package's log,
`06-series.txt`, `07-town.txt`, `08-town.txt`).

| Bodies | Case | Tick median / mean / p99, ms | Mover / snapshots, ms | Bytes a player a second, sent / received | Others in a snapshot | Zone's peak memory | Corrections a bot a minute (unexplained) | Load |
|---|---|---|---|---|---|---|---|---|
| 64 | square | 0.40-0.43 / 0.44-0.56 / 0.66-5.2 | 0.14 / 0.22-0.34 | 11,083-11,086 / 11,403 | 63 | 77-82 MB | 7.2-8.2 (0-0.02) | 8-32 |
| 200 | square | 1.08-1.09 / 1.26-1.51 / 3.6-11.3 | 0.40-0.41 / 0.59-0.82 | 18,846-19,208 / 19,398-19,557 | 96 | 194-214 MB | 15 (0.02) | 8-32 |
| 400 | square | 2.20-3.30 / 2.91-4.00 / 13.2-28.0 | 0.77-0.95 / 1.49-2.07 | 25,284-25,488 / 25,962-26,014 | 96 | 334-363 MB | 10.3-11.0 (0.03-0.07) | 36-59 |
| 600 | square | 3.28-6.25 / 3.34-6.97 / 4.5-20.4 | 1.00-1.51 / 1.38-3.76 | 28,487-28,762 / 28,936-29,142 | 97 | 446-486 MB | 6.8-52 (0.01-13) | 17-55 |
| 64 | roads | 0.55-0.56 / 0.61-1.04 / 1.9-12.0 | 0.27-0.30 / 0.24-0.68 | 7,287-7,564 | 12 | 55 MB | 110-186 (0) | 8-32 |
| 200 | roads | 1.18-1.20 / 1.41-2.49 / 9.9-22.9 | 0.71-0.76 / 0.47-1.45 | 13,505-14,165 / 14,628 | 39-42 | 128-139 MB | 529-536 (0) | 8-32 |
| 400 | roads | 2.81-3.62 / 3.17-3.91 / 7.6-11.7 | 1.47-1.68 / 1.08-1.45 | 19,086-19,237 / 19,551-19,952 | 66-69 | 261-318 MB | 476-606 (0.04-0.08) | 17-39 |
| 600 | roads | 5.05-7.02 / 5.25-7.33 / 9.7-14.8 | 2.44-2.83 / 1.73-3.01 | 20,745-21,745 / 21,762-22,772 | 77-80 | 413-433 MB | 575-578 (0.30-0.34) | 19-59 |
| 64 | town (map, PVS) | 0.57-0.60 / 0.59-0.81 / 1.0-4.3 | 0.19 / 0.29-0.49 | 13,141-13,530 | 64 | 56-65 MB | 74-76 | 8-32 |
| 200 | town | 1.77 / 2.18 / 10.5 | 0.51 / 1.22 | **34,398** / 36,872 | 184 | 329 MB | 179 (not counted on a map) | 37-51 |
| 400 | town | 7.68 / **8.65** / 26.9 | 1.12 / 6.56 | **66,087** / 63,918 (0.949 of it: under the rule) | 373 | **970 MB** | 246 | 41-44 |
| 600 | town | 38.1 / **47.8** / 213 | 5.43 / 38.4 | 22,738 / 28,096 (0.940 of it: under the rule; the zone made 0.42 of its 64 snapshots a second) | 440 | **2,059 MB** | 743 | 41-45 |

Against `budgets.toml` (tick mean 8 ms, p99 12 ms, 512 MiB, 30,720 bytes a player a second),
with bots that receive: **on land one process holds 600 bodies in one place inside every line at
a moderate load**, and so do 600 spread along the roads (the first run in the square, load 36 to
17: the median 3.28 ms, the mean 3.34, the p99 4.5; 446 MB; 28,487 bytes a second a player; 6.8
corrections a bot a minute, 0.013 unexplained; the second run on the roads, load 27: 5.05, 5.25
and 9.7 ms; 413 MB; 20,745 bytes). Nearest its line at 600 is the bytes in the square, 93 to 94%
of it, then the memory, 87 to 95%; on a loaded machine the tick's mean and p99 go over first (at
a load of 55 the median doubles and the snapshot pass on its thread pool goes from 1.4 to 3.8
ms). The open sky's count is what keeps land cheaper than a map: snapshots cost the sent, not
the zone. The corrections in the square are few in a quiet run and many in a loaded one (52 a
bot a minute, 13 unexplained, at load 55, where the bots missed 1.7% of their snapshots); the
walkers on the roads, put down by the hundred and walking the same lines in files, are corrected
some 500 to 600 times a bot a minute, nearly all explained by a body within 128 units, which at
600 tells little (review RW2, N8). Today's town, a map whose PVS shows nearly everyone to
everyone, is another workload (its bots swing and jump and its creatures have minds: review RW2,
N7a). Its rows from 200 were measured with the land's cure of the cap applied to the map too (as
these commits first had it, later that night made the land's alone: 13), and are what curing the
map's cap would cost: its clients are sent whom they see, and at 64 Hz 200 of them are sent 34.4
KB a second a player, over the line, and 400 are over every line (8.65 ms at the mean, 6.6 of it
the snapshots; 66.1 KB a second, every snapshot at the cap; 970 MB); 600 hold neither (47.8 ms a
tick, 38.4 of it the snapshots: the zone makes 27 of its 64 ticks a second; 2,059 MB). On the
map as it is, the cap's fault stands: from 200 on its clients are sent none of a crowd they were
never sent (WS1's rows: 4.8 to 14.7 KB a second), and "today's town takes 400 and not 600"
compared the land with that. The play stack's town runs at 20 Hz, a third of these bytes. Turned
at 600 (WS1, one run each, the bots in one process: their bytes are not measured as received):
`K` 48 in the square, 21.0 KB/s and 313 MB; `R_far` 3,072 on the roads, 60 others and 21.6 KB/s;
12,288, 78 others and 20.6 KB/s. `K` 192 with the cap cured (the review's run, three bot
processes): 251 to 262 others, 44 to 48 KB a second a player and 780 MB, over both lines (until
2026-12-25 this row read "`K` is bounded by the datagram, not by the tick": that was the cap's
fault F1, whose clients were blind). What a wall would save (`--sky-probe`, 200 bodies): in the
Great Square 4.0% of the bodies sent are behind something (the Bell Tower), on the roads none; a
body in the City's lanes was not measured. Section 5's proposal stands on these numbers: the
country in one process, the City's crowd held by `K`, with no cut of the densest place's bytes
needed yet (6% to spare).

**What the rows at 400 and 600 were** (until 2026-12-25; review RW2, F2): every bot of a run in
one process, on one UDP socket, which takes in some 13,000 snapshots a second. The bots took in
a third to a half of what the zone sent (at 600 in the square 10,925 to 11,693 bytes a second of
30,331 to 31,952 sent, 1,338 to 1,390 snapshots a bot of 3,840) and went up to 2.8 s without a
snapshot; at 600 in the square a quarter of the bodies stood stacked on their spawns (F3); and on
the town from 200 on, and wherever a bot went 60 ticks without a snapshot, the cap's fault F1 had
the client sent nobody. They read, at 600 in the square, 2.91 to 3.22 ms at the median, 487 to
495 MB, 30.3 to 32.0 KB a second a player "at and over the line" and 25 to 46 corrections a bot
a minute; on the town at 600 everyone was sent "everyone" and 4.8 to 5.6 KB a second. Their tick
and memory stood as the zone's own cost; their bytes, their corrections and "what gives first is
the bytes" are withdrawn.

**The full band by rank (2026-12-25, package WS2; section 6).** 600 in the Great Square as in
the table's row (the bots in processes of a hundred), the zone with the switch and its counts,
the rules alternating run by run (the package's log, `34-` to `36-full-band.txt`; load 13 to
40): a client's snapshot has 19.8 to 20.3 other bodies within the full-rate band, of the 96.5 to
97.1 it carries. The nearest 32 are all of them (`full_halved` 0.0): 28,665 to 28,890 bytes a
second a player in four runs, against 28,483 to 29,714 by distance in six. The nearest 16 put
4.5 to 4.9 a snapshot at the half band's interval: 27,684 to 28,952 in three runs (and 25,639 in
one at a load of 40, whose zone made 94% of its snapshots), some 3% less. The tick, the memory
and the corrections moved with the load and not with the rule (the snapshot pass 1.9 to 3.3 ms
under either rule at a moderate load, 7 to 9 ms in the runs where other work on the machine
rose). The densest place's bytes are not the full band's: of the records a snapshot writes some
20 are its (20 bodies every tick) and up to 38 the farther bodies' (76 of them, every second
tick or every sixth). A cut, if one is ever wanted, is `K` (at 48, 21.0 KB/s in WS1's run above,
its bots in one process) or the half band's interval, not a rank within the full band.

**The acceptance walk.** Four bots over real UDP on a zone on the pair (`--arrive-at west_pass`,
the bots `--behaviour walk --ways walk.txt --walk-gap 2`; the way written from the plan as the
script writes it), at b0d8f0f2, load 21.6 to 25.0: all four at the walk's end after 444.1 to
444.7 s (4,254 m at the body's 306 u/s), the first 8 units from it and the others beside it at
124 to 172; the slowest half second 210 to 298 u/s; 0 corrections, none unexplained (the
package's log, `14-walk4-final/`).

**The world walk (2026-12-27, package K17; the owner's proof of the country).**
`scripts/check-world-walk.sh` (BUILDING.md): the country's stack fresh, one zone process, and
bots that log in at the hub as players walk the designer's loop (`assets/land/six/walk-loop.csv`,
42,290 m: the nine zones, each of the City's four gates in and out, 16 crossings) over real UDP.
The standard form walks it in 8 legs at once, each set down where the one before ends (the hub's
record, `land-stack.sh place`, facing along the loop), every cut 300 m or more from a border and
off the stretches the loop walks twice, so each crossing is walked inside a leg; `WHOLE=1` walks
it with one bot. Its rules: *no travel card or handoff*: one session in one zone process, and
nothing the zone hands or asks (a ticket, a refusal, a scene, a kick); *no stall*: in every 5 s at
least half of what its running covers (the body's own steps; the line is the walker's own
speed since K22, below), no stretch let off (a gate's turn and a stair included); *no loss of
position*: at most one correction a minute (`budgets.toml [net] max_walk_corrections_per_min`,
a new line approved by the orchestrator on 2026-12-27 on this run's 0 on every leg; no cap
moved), the hub's record within a unit of where the bot stood and facing as it faced, the body set down
within 64 units of its leg's start; *each zone named as it is entered*: the zones the bot is told
it is in by the client's rule (`zone_said`, 4 m inside a line; gm-bot reads it as the client
does) are those of the loop's column, in its order; the zone's tick within `[server]` in every
report window. Measured (release, the branch `world/walk-gate`, Ryzen 9 9950X, load 3.2 to 2.8):
green; the legs 4,884 to 5,282 m walked in 510.9 to 552.4 s, 0 corrections, the least ground in
5 s 1,456 to 1,471 units, each leg's first 5 s from standing (no stretch on the way, a gate's turn
included, is slower), no snapshot missed, every crossing told in the loop's order (Quarry Hills
135.5 s into the first leg, Monastery Valley 426.8 s, ...), the zone's worst window 0.46 ms at
the mean and 6.4 ms at the p99. A second run (merged with main 7db2c9fa, load 4.6 to 6.8) gave the
same table to the tenth of a second (the walk is deterministic) and the worst window 0.71 and
9.1 ms: with eight bodies the p99 is the machine's load on a zone at nice 10, not the walk.
Rejected: stretches let off the stall's rule at the gates and stairs (none is slower than a
start), a bound on corrections from the acceptance network's loss (`test_loss`: no network loss
on loopback).
2026-12-27, K22: a stall is a 5 s stretch under half of the walker's own running, its sheet's
speed ((280 + 2 agility) times its frame's mobility and what it wears: the legs' bodies run 306
units a second, the line 765), no more 800 written by hand. On main a4d26e88 (the zone's pace
taken back, 4ed19c72) the gate ran once green with the same table to the tenth of a second
(load 2.9 to 8.2). Rejected: the walk at the zone's pace of 0.7 (the pace left main).
2026-12-27, after the cold review RV16 (`docs/world/review/RV16/REVIEW.md`, findings 1, 2 and
4): a green run did not prove two of the owner's clauses, and its legs were not the loop.
*No stall* asked half of 5 s of running, so a stop of 2.4 s at a line passed, and the ground
was the bot's own prediction, which steps on the bot's clock: a zone that stood still was not
seen, nor by the mean and p99 of a window of thirty seconds. *No loss of position* was a rate
over a leg of nine minutes: eight corrections of any size passed. And a walker took for its
place the nearest of the next forty segments of its way, so on the avenue into the Great
Square, where the way out lies 0.3 units beside the way in, it left the one for the other
and was done 263 to 418 m of loop short (legs 2, 4, 6 and 8; no border lies there). Now: a
walker's progress gains at most twice its aim in a step (`gm-bot` `walk.rs`, `STRIDE`, 256
units; a test on a way that comes back along itself), and the gate also fails on less ground
than half of running in any 1 s; on a wait for a snapshot, by the wall, longer than
`budgets.toml [net] max_walk_snapshot_wait_ms` (250); on a tick of the zone's that took more
of its own thread's time than `[server] max_walk_tick_own_us` (50,000: section 1's 50 ms);
on a correction larger than `[net] max_walk_correction_units` (16); and on a leg that covered
less than 97% of its metres of loop. Three new lines of `budgets.toml`, each stricter than
what stood; no cap moved. Measured (release, main dca5594d with this change, the water rule
on it, load 5.4 falling to 0.5): green, 98 verdicts; the legs 4,996 to 5,564 m walked of
5,001 to 5,575 m of loop (99.6 to 99.9%) in 522.5 to 581.9 s; 0 corrections; the least ground
in 5 s 1,456 to 1,471 units and in 1 s 232 to 246 (a start from standing; half of running is
153); the longest wait for a snapshot 28 ms on every leg; the zone's longest tick 877 us of
its own time (12,413 us by the wall), its worst window 0.43 ms at the mean and 6.9 ms at the
p99; the first leg's crossings at the seconds they were told before (135.5 and 426.8). Not cured here: the
gate judges gm-bot's copy of `zone_said`, not the client's; the p99's line is the wall's and
can be red on a loaded machine with nothing wrong (RV16 9 and 11). Rejected: a stride of 96
units (a walker aims 128 ahead: at a turning point it stood still, a test showed it);
judging the zone's longest tick by the wall (on a machine that builds beside it a tick is
late, not long); the bounds as numbers of the script (every other bound of the gate is a
line of `budgets.toml`).

**The measures the order asks, taken (2026-12-27 evening; board cards TB-80, TB-81, TB-82).**
Release, main dca5594d (the water rule and the lending's cures on it; the walk gate as cured
above), Ryzen 9 9950X; the integrated GPU is its RADV RAPHAEL_MENDOCINO at 1920x1080, the
software GPU llvmpipe at 1280x720; the country's pin 0x2dcb96d5ee8800cd. No whole check of
the repository and no build ran beside any of them; the load is said with each.

*The walk whole* (`WHOLE=1 scripts/check-world-walk.sh`, one bot, load 3.7 falling to 1.2):
green, every verdict. One body logged in at the hub walked 42,146 m of the loop's 42,290
(99.7%) in 4,412.4 s (73.5 minutes) in one session of one zone process, nothing handed or
asked; the nine zones and each of the City's four gates in and out were told in the loop's
order, 16 crossings (Quarry Hills 135.5 s into the walk, Monastery Valley 426.8 s, the City
by the East Gate 877.0 s, ..., the City by the North Gate 4,220.8 s); 0 corrections; the
least ground in 5 s 1,461 units and in 1 s 237 (the start from standing; half of running is
765 and 153); the longest gap between snapshots 16 ms and the longest wait for one 33 ms;
the hub's record where it stood at the end, to the hundredth of a unit, facing as it faced.
The zone's tick in 147 windows: the worst 161 us at the mean and 277 us at the p99; its
longest tick 923 us of its own time (10.6 ms by the wall), no wait for a tile. The eight
legs at once (above) and this one walk agree: the first two crossings are told at the same
tenth of a second.

*The crossings* (`CROSSINGS=1 scripts/check-world-walk.sh`, load 0.4 rising to 2.5): the
longest frame within 2 s of the line, each crossing walked alone from 300 m before it.

| Crossing | Integrated GPU | Software GPU |
|---|---|---|
| The East Gate, in | 6.2 ms | 19.1 ms |
| The South Gate, in | 6.3 | 20.1 |
| The West Gate, in | 6.4 | 19.5 |
| The North Gate, in | 6.2 | 20.2 |
| Quarry Hills into Monastery Valley | 19.7 | 17.4 |
| Salt Marsh into the Old Forest | 9.3 | 15.3 |

None is over the owner's 50 ms (1, point 1). The valley's line costs three times a gate's:
its woods come into the range there. Not measured: the ten other crossings of the loop, a
gate outward, and a crossing in a browser.

*The valley holds* (`LAND=target/land/country CASE=valley BOTS=64
scripts/check-land-swarm.sh`, 60 s, load 1.8 falling to 0.6): the tick 577 us at the mean,
535 at the median, 1,533 at the p99 (`[server]` 8,000 and 12,000); 8,729 bytes a player a
second (`[net]` 30,720); 29.1 others in a snapshot; the zone's peak 131.6 MB (512 MiB); the
bots received 0.980 of the bytes sent; 49.4 corrections a bot a minute, none unexplained
(sixty-four bodies set down on the Green's sixteen spawns stand in each other's way); the
water rule set nobody down. Its frames, 600 turning frames a view, one client at a time
(`gm-client --offline --headless --bench 600 --land DIR --start` at the view's row, load 0.4
to 1.5):

| View (`assets/land/valley/views.csv`) | Integrated GPU: median, p99, longest | Software GPU | Peak RSS |
|---|---|---|---|
| V01, the arrival through the Gateway | 9.1, 16.7, 17.1 ms | 15.9, 18.1, 25.5 ms | 259 MB; 471 MB |
| V03, the Green from under the arch | 9.6, 16.0, 16.3 | 18.2, 20.7, 21.3 | 259; 462 |
| V06, the heart from the West Pass road | 14.0, 18.0, 18.3 | 14.8, 19.3, 20.2 | 259; 466 |

The software GPU is inside its line (`max_software_frame_ms_720p` 40) and the integrated
GPU's process inside the desktop's (320 MiB); the software GPU's process is over it, as
known (above). **On the integrated GPU the p99 of V01 and V06 is at and over one 60 Hz
period (16.7 and 18.0 ms)**: no line of `budgets.toml` holds a land view's p99 (the 16 ms of
`[avatars]` is the town's with a hundred avatars), so nothing is red; whether the valley's
heart is to hold 60 Hz at the 99th frame on that GPU is the owner's (it is the trees: the
City's views below cost a third). In a browser (`scripts/build-web.sh`, then `LAND_ONLY=1
SKIP_BUILD=1 scripts/check-web.sh --browser`, headless and muted, the machine's GPU, to the
land's full range of 1,467 to 1,482 tiles; load 1.0 to 1.5): the WebGL2 build settled at 60
frames a second on all three pages, the worst p99 of a second 18.4 ms at the Gateway, 18.8 on
the Green, 19.0 on the Great Square; its module's memory 52.5, 54.4 and **61.1 MB on the Great
Square** (61,145,088 of the 67,108,864 line: the City's 8,654 row houses are in it, never
measured since they landed; 6 MB are left). On Chromium's software GPU (`--software`, its
3 km: 471 to 562 tiles): the WebGPU build 60 frames a second, p99 17.8 to 18.0 ms, memory
38.3, 40.3 and 46.8 MB; the WebGL2 build 30 to 40 frames a second, p99 36.0, 44.1 and 29.3
ms, memory 47.0, 48.9 and 55.6 MB. **Not measured: the WebGPU build on a GPU** (headless
Chrome has no WebGPU adapter on this machine but the software one: the page fell back to
WebGL2 and the check said so).

*The City holds* (the same client's bench, load 1.2 to 3.3; `CASE=square`, 60 s each, load
2.5 falling to 0.7):

| View | Integrated GPU: median, p99, longest | Software GPU | Peak RSS |
|---|---|---|---|
| The Great Square and the Bell Tower (`pair/views.csv` C05) | 3.2, 3.7, 4.2 ms | 14.0, 15.2, 15.4 ms | 254 MB; 477 MB |
| The Bell Tower down North Street (P03) | 4.0, 4.7, 4.9 | 13.5, 15.1, 15.6 | 254; 477 |
| North Street (`--start -352,31537,-20000,270.6`) | 5.4, 6.4, 7.2 | 12.2, 17.7, 18.1 | 252; 479 |

| Bodies on the Great Square | Tick: mean, median, p99 | Bytes a player a second | Others in a snapshot (cut by the sky's count) | Zone's peak |
|---|---|---|---|---|
| 64 | 514, 489, 1,397 us | 10,972 | 63.0 (0) | 128 MB |
| 128 | 890, 878, 2,430 | 16,034 | 96.2 (30.8) | 176 MB |
| 200 | 1,189, 1,135, 3,378 | 19,106 | 96.2 (102.8) | 220 MB |

No line is crossed at 200: the tick at a tenth of its mean's line and under a third of its
p99's, the bytes at 62% of theirs, the memory at 41%. What section 5 says of the City with
these numbers: there.

*The walk captured* (`CAPTURE=DIR`, the same day): the release client, offline on the country,
headless and muted, walked the eight legs (`--walk`, four at a time on the integrated GPU, 1920
by 1080): 218 pictures, a picture every 250 m of the loop and three at each of the 16 crossings,
none missing, no leg stuck, the client's peak 250 to 280 MB; the pictures, eight contact sheets
and the table of frames (frame, metre, zone, what, where the eye stood) are kept outside the
repository as "K17 walk". Seen: the land ahead is drawn before each line (the City's roofs
through the East Gate's arch at 30 m before it, the valley through the West Pass), the zones'
grounds and woods change where the loop says. Its frames are no measure (four clients at once,
legs 5 to 8 while a whole check of the repository built beside them: frames of 135 to 272 ms
there, none over 34 ms in legs 1 to 4): the crossings are measured alone (below). The client's walk file
takes a line `frames FILE` for it: every frame's clock, time and eye.

**Why the software GPU holds the country over 320 MiB (2026-12-27, K17; one view taken apart,
no cure).** At North Street (`--start -352,31537,-20000,270.6`, G16's T01), release client,
headless, offline, 120 turning frames, `--software` at 1280x720 (llvmpipe) against the
integrated GPU (RADV) at 1920x1080, the peak RSS (`bench: peak_rss_bytes`), load 7 to 9:

| What | Software GPU | Integrated GPU |
|---|---|---|
| The client on a map, before any land (the test room) | 176 MiB | 130 MiB |
| The pair to the adapter's range (3 km; 558 tiles, 122 at every step, 2,605 solids) | 315 MiB | 209 MiB (1080 lines, 5 km and the ring) |
| The pair to 750 m (`--land-far 24000`: 62 tiles, 455 solids) | 263 MiB | |
| The country to 750 m (62 tiles, 2,341 solids, 7 pieces, 72 tree models) | 359 MiB (329 without the scenery) | 175 MiB |
| The country to 1.5 km (`--land-far 48000`: 173 tiles, 5,883 solids) | 384 MiB | |
| The country to the adapter's range (3 km: 558 tiles, 9,972 solids, 48,852 trees) | 445 MiB (418 without the scenery) | 245 MiB |

So the horizon is not what puts the software GPU over: held to 750 m the country is still 359
MiB. Of its 445 MiB, 176 are the client before any land (55% of the line: on a CPU adapter the
textures, the atlases and the buffers a GPU keeps in its own memory are the process's); the
pair's land to 3 km adds 139 more; the country over the pair 130 (96 of it already at 750 m,
where the two hold the same 62 tiles; what differs there, not taken apart further: its six
more pieces, held whole wherever the eye is, the valley's 72 tree and dressing models, the
City's row houses among the solids, and the scenery, 30 MiB by `--no-scenery`), and
from 750 m to 3 km 86 (496 tiles at their coarsest step, 7,600 solids, 47,000 trees). What it
would take to come under 320 MiB on this view: the land's whole share cut to 144 MiB from 269,
which no one change does. A second view held to 750 m, High Moor's arrival (H02: 67 tiles, 12
solids, no tree), holds 385 MiB, more than North Street's 359 with its 2,341 solids: what the
country holds beyond its tiles is mostly held whole, wherever the eye is.

*Decided* (2026-12-27, the architect through the orchestrator): `[art] max_rss_bytes_desktop`
(320 MiB) is the line of a desktop with a GPU, where the country measures 245 MiB to its range,
and holds; the software adapter is the gates' tool, not a player's machine, and its process
holds what a GPU would hold in its own memory: its numbers are written beside the line as
measured (the table above), with no line of their own, and the line's old word that its 3 km
horizon keeps it inside is amended (it no longer does: at 750 m it is over too). Rejected: a
second line for the software tier (a line nobody's machine is held to); raising 320.

*Open, for a real machine's memory and the browser's 64 MiB* (a package when the wasm memory at
the Great Square asks for it, below): (1) the pieces held by the eye's place as the tiles are
(today all seven are held whole wherever the eye is: the church and the cloister 3 km from
North Street; not measured alone: at most the 66 MiB the country holds over the pair at 750 m
without the scenery); (2) the solids held by the eye's place (little on this evidence: High
Moor's 12 solids hold more than North Street's 2,341); (3) the range: on the software GPU 3 km
to 1.5 km gives 61 MiB and to 750 m 86; on the integrated GPU its range to 750 m gives 70 MiB
(245 to 175).

## 12. The world plan

(Comes with the plan's package: nine zones, the City and its four gates, the starting
valley, the five closed ways out, each with its character, its landmark, its roads and
borders, and what closes the world's edge there.)

**The plan's data in the repository (2026-12-24, package WL3).** The plan's own files, as
the designer's package W3 wrote them, are inputs of the land's generator (15), copied
unchanged into `assets/land/pair/`: `world-plan.json` (every outline, road, river, gate,
house and landmark of the drawn map, with its control points), `world-curves.json` (every
line and outline sampled about every 6 m, each sample in metres and in whole units) and
`elevation-64m.csv` (the elevation concept's heights every 64 m over the sheet). Their
SHA-256 and the drafts they were copied from are in section 15. They are the whole
country's, not the pair's: when the next zones come, they move to a directory of their own
that every zone's inputs share.

## 13. Decisions and review log

- 2026-12-24. v0 written from two studies of the engine at `main` 01c8fb99 (W1: the land;
  W2: the border). Open, for Josip:
  1. sections 5 and 6 against PLAN.md 2.2 ("each zone is a separate server process") and
     1.2 (PVS-based culling), docs/HUB.md (a character's place) and docs/BUILDING.md
     ("nobody walks through a gate");
  2. water: wading, banks, or swimming;
  3. the horizon each tier sees, and whether a phone and a CPU adapter are tiers of the
     first version;
  4. the `[land]` budget lines;
  5. how many players at once the first version is built for, in the country and in the
     City.
- 2026-12-24, package WL1, the tile (team World, coder seat). The tile, its file and its
  frame built as 2.1 and 3 say, in `crates/gm-land`, used by nothing yet. Chosen by the
  coder: the diagonal of every cell runs south-west to north-east; the file's rule for
  unknown tags (capitals needed, small letters skipped); the guess that codes the heights.
  Open: whether 512 m of rise over a tile's base is enough (a tile that needs more is
  refused today; half units would double it, as a new version of the file).
- 2026-12-24, package WL1, the collider (team World, coder seat). Built as 4 says, the
  architect's leaning (prisms through a brush tracer) over the study's first choice. The
  contract holds but for its points 4 and 7 (section 4); far from the origin it holds
  (section 3). Open, for the architect and Josip:
  1. Point 7, the cost: land is cheaper than the town's hull tracer for the player's short
     sweeps, up to 2.3 times dearer for long ones and up to 2.7 times the small test
     room's; a walking body costs 0.9 to 1.3 times its cost in the town. Accept it, or have
     it cut (heights kept a block of cells at a time, so a long sweep over open land skips
     blocks; a cheaper end check). To measure before deciding: the zone's tick with bodies
     on land.
  2. Point 4, steps: no rise made of ground is a step the way a map's riser is, only rises
     a tick's move clears. The 4 m grid makes no such rise; a finer grid can. Proposed: the
     rule that steps, kerbs and sills are boxes and pieces only (2.1) stands, and the
     land's check refuses a rise steeper than a floor and lower than a step where bodies
     walk.
  3. A start in solid: land gives what the hull tracer gives (`fraction` 1, the requested
     end); the trait's comment and `BoxWorld` give `fraction` 0 and the start. gm-core's
     edge friction traces from the feet, so in the floor: on the test room's floor (and
     wherever the solid goes 58 units under a floor) and on land the friction is doubled
     while walking, where `BoxWorld`'s tests run with it single. Which is meant is
     gm-core's to say; this package changes nothing there.
  4. The pull-back: the hull tracer puts an end `DIST_EPSILON` from the plane, gm-core's
     box sweep `DIST_EPSILON` back along the sweep. Land follows the hull tracer; boxes at
     any yaw (the next package) go through land's sweep, so they will too.
- 2026-12-24, package WL2, the height scale (team World, coder seat), as the architect
  answered WL1's open point on the rise: built as 2.1 says, quarter units, or half units on
  a tile that rises more than 512 m, as flag 1 of the header; a new version of the file was
  rejected.
- 2026-12-24, package WL2, solids and the world (team World, coder seat). Built as 2.2 and
  4 say. Chosen by the coder: a solid as whole-number corners and a roof, its planes made by
  every reader and not stored; a wall's stretches mitred; the world's sweep won by the
  soonest stop, as the hull tracer and gm-core's `nearer` do. Open, for the architect:
  1. Held by rounding (4): a body pressing along a face at a slant is held by it at times,
     after about a second far from the origin (49,152 units out and more), rarely near it.
     It is gm-core's mover that can cure it; the collider cannot without breaking the hull
     tracer's contract, as tried. Proposed, for gm-core's owner: when a bump of the slide
     stops at once (fraction 0) against a plane, step the body `DIST_EPSILON` off it along
     the plane's normal by a trace (in a copy of the mover outside the repository, 96 walks
     of 96 then slid at the full speed). It touches every world, maps too, so it goes with
     gm-core's own tests and the hull tracer's parity on the committed maps. Until it is
     cured, walls at a slant far from the frame's origin hold bodies, and the frame of one
     process (3) holds only for the ground.
  2. The City's wall as mitred stretches (`make::wall`) instead of study W5's boxes that
     overlap 32 units past each joint, which hold a body outside 29 of 246 joints.
- 2026-12-24, the architect (under Josip's delegation), on WL2's open point 1: cured in
  gm-core's slide, asked for by the world (`CollisionWorld::slide_steps_off`, false unless a
  world says otherwise; land says yes), so that every map's movement keeps its bits. Rejected:
  the cure in the collider (measured worse); a frame per tile for the mover (the hold comes
  at the origin too); the cure for maps in the same step (it moves the bits the arena's
  balance gates, the bots' walks and the dungeon's tests pin). On the coder's two points: a
  bare `Ground` answers no, `LandWorld` yes; whether the step is taken also by a body that
  stops is decided by measuring the drift of a body pushed straight at a wall.
- 2026-12-24, package WL2b, the slide's step off (team World, coder seat). Built as 4 says.
  Every committed map's movement pinned first, on the branch as it was
  (`tests/map_movement.rs`), and the same bits after. The step's rule chosen by that
  measurement: the experiment's rule (a step whenever a bump stops at once) moves a body
  pushed straight at a wall 1/32 away and back about every tick and lets it creep along the
  face, so the step is taken only when the slide goes on along the face, and such a body
  stands still as before, to the bit. Held by rounding is gone on land (3, 4). Open, for the
  architect:
  1. Maps keep the old slide. Before a map asks too, measure the hold on a map's faces at a
     slant (the town's well and posts are such faces near the ground); through a map that
     asks, its walks take a step 296 to 6,082 times (the test room's), so its pins, the
     arena's gates, the bots' walks and the dungeon's tests would all move.
  2. The cost beside a wall, 14 to 18% more a tick of walking (4).
- 2026-12-24, package WL2, pieces (team World, coder seat). Built as 2.2 and 4 say, the
  bounds clipping the hull's origin as the hull tracer's clip hulls are made. A piece must
  have its crouched hull, be sealed 48 units outside its bounds, and continue as the land's
  solids where its own reach the bounds; the land is holed under it and level with its floor
  around it.
- 2026-12-24, package WL2, the land on disk (team World, coder seat). Built as 2.3, 2.4,
  2.5 and 14 say; gm-bsp's readers over any list of entities. Chosen by the coder: a
  binary manifest with the tile's sections and rule for unknown tags; the land's hash over
  the manifest, which holds every file's hash; a solid in the file of every tile it touches,
  whole. Open, for the architect: the formats hold every solid, entity and outline study W5
  specifies (2,455 solids made from its tables, none refused), but not a scenery placed by
  rule (W5's 14,085 trees: a section of its own, with the drawing's package) and not a
  house's front side (kept for dressing: a small-letter section when dressing needs it).
- 2026-12-24, package WL3, what gm-land gains for the generator (team World, coder seat).
  Built as 2.2 and 14 say: rings and lattices; the land's own solids and scenery given to the
  writer, which spreads them over the tiles and refuses what no tile would carry; the tile's
  `inst` and the manifest's `modl`; section lengths that no damaged file can make overflow.
  The scenery section comes with the generator (the architect's answer to WL2's point 5),
  not with the drawing's package.
- 2026-12-24, package WN1, navigation on land (team World, coder seat). Built as 7 says:
  a map's grid says when its flood or a search was cut; the grid in tiles of the land's
  tiles, joined at their edges, with entries for the floors only a neighbour leads to; a
  coarse graph of areas and the long way, walked tile by tile; a mind asks any grid
  (`gm_nav::Nav`); minds on land keep a cell off an edge. On a map nothing changes: every
  map's grid and ways hash the same, every test of gm-nav and gm-ai and `map check` on the
  seven built maps are as before. Chosen by the coder: a tile seeded at the ground of every
  cell (on land a floor is walkable wherever a body can come to it); the entries and the
  store that remembers them; 20 bytes a node; areas of 32-cell blocks; the cost of an edge.
  Open, for the architect:
  1. Where the coarse graph is made. Every tile the zones touch is flooded once for it: 66 s
     on one thread for the pair's 301 tiles, so about 5 minutes for a country of nine zones
     (some 1,300 tiles), 2.4 MB kept for the pair. Proposed: made by the land's build as a
     file of the land beside its tiles, its hash in the manifest (the generator's track and
     the pin); until then a process that walks long ways makes it at start, in threads.
  2. The memory of the tiles in use: 1.1 to 1.3 MB a tile of the pair. A creature's post
     holds one to four (one on the pair), a walker two to four (5.0 MB at most on the
     designer's walk), a browser's click-to-walk would hold one to four (not built); a zone
     of 64 bodies spread over nine zones, four tiles each, would hold 256 (330 MB, computed),
     and a store that never drops held 234 tiles (269 MB) for the 100 ways. Proposed: the zone holds the tiles of its posts and of every body with a mind
     about it and drops the rest each second; a `[land]` budget line of the tiles held.
  3. Roads. The land's places name none, so a long way is the shortest and leaves the roads:
     the designer's walk by up to 642 m, 3,007 m of its 3,692 more than 20 m off them. If
     long ways should keep to roads (a signpost's road, a bot's walk that looks like a
     traveller's), the land must say where roads are: a ground kind the palette marks as a
     road, which the ways would pay less on, or roads as places.
  4. The City's streets need nothing the grid does not give: 50 random ways through them,
     every one found and walked to its end, none slower than 32 u in any second.
  5. Two tiles of the pair (columns and rows -2, 13 and 6, 11) gained an entry after their
     areas were taken while the coarse graph was made: what those entries reach is not in
     the coarse graph (the fine grid has it). A second pass over those tiles would add it.
- 2026-12-24, package WL4a, the land drawn (team World, coder seat, the track "the land in
  the client"). Built as 8 says, natively and offline; gm-land gains `shape` (one file, two
  lines of `lib.rs`) and nothing of its collider changes. Chosen by the coder: the steps'
  own vertices with mean paints; a step where a cell covers 8 pixels; skirts by the edges'
  own deviation; the sky drawn after what is solid, the fog's colour below the horizon;
  the air by every zone's signed distance; a map of nothing for the places; the depth said
  once a run. Open, for the architect:
  1. The software GPU's horizon, 3 km of 5 (8: by memory and by the town's own cost).
  2. What lit ground gives back (8): a constant in place of a bounce nobody bakes yet; it
     goes when land has its own baker.
  3. The `[land]` lines of 9 this package can propose from its measurements: the far plane
     a tier (160,000 and 96,000), a frame on land on the integrated GPU at 1080p (measured
     0.77 to 0.94 ms), the software GPU at 720p (7.0 to 7.4 ms to 3 km), the client's peak
     RSS on land (228 to 312 MB by adapter, against `[art]`'s 320 MiB; `[client]`'s 200 MiB
     is the test room's and land is over it), the seconds to the first frame (0.3).
  4. The native client is 12,149,376 of 12,582,912 bytes (on main f527c832): 433,536
     left. The WebGL2 build has room for the land's 118,981 bytes today and for nothing
     after it (8): its two caps move before land is drawn in a browser.
- 2026-12-24, review RW1 and its fixes, package RWF1 (team World, the reviewer's seat and a
  coder's). The land was read cold on `main` and attacked; the review is
  `gamengine-teams/drafts/review/RW1/REVIEW.md`, its tests are the
  crate's own, and what each fix makes true is written where it belongs (4 and 14, "After
  the first review"; 15, the pin). Here, what belongs to no other section:
  1. **A zone's line** (F5, `regions.rs`; 2.4). A point on the line two zones share is in
     exactly one of them whichever way their outlines turn: the zone east of the line, or
     north of it where the line runs level. Before, the tie went by the way each edge ran,
     so of two outlines turning the same way both held the point (clockwise) or neither
     did (counter-clockwise: no zone, so no air, for a body standing on the line). The
     pair's two outlines both turn clockwise, so its line had one answer by the order of
     the list; it has the same answer by the rule now. Tested with both turnings on an
     upright line, a level one and one at a slant with a corner on it
     (`a_point_on_the_line_two_zones_share_is_in_one_of_them_whichever_way_they_turn`).
  2. The review's other findings, where they are written: a piece's bounds' face (F1), a
     sweep to a far place (F3), pieces far from a sweep (F4), the oracle and the point (F8)
     and the tile that has not come (F6, the architect's decision) in 4; a spire's apex
     (F2), the manifest's checks on bytes (F7), the indices and the caps (F9) in 14; what
     the pin rests on (F10) in 15. No fix moved a byte of the built land (the pair's pin
     holds) or a bit of an answer that was right (`tests/bits.rs`).
  3. What changed for who builds on gm-land: `LandDir::world_of` tells its world the
     land's tiles, so a world of some tiles is walled where the others will come; a maker of
     a `LandWorld` from `Parts` of some of a land's tiles calls `with_listed` with the
     manifest's. `file::MAX_BODY_BYTES` is `file::max_body_bytes(cells)`;
     `FileError::BodyLength` carries the tile's cells and cap; a tile read through the
     manifest, and a land written, name only paints and models the land has.
  4. Open, for the architect: F11 (the land check's flood steps only between floors) waits
     for the second tester's walk; F12's notes stand as the review wrote them (a hole's
     diagonal corner under the pad's level; `&W` does not forward `point_contents`; long
     sight lines through a wood); pieces want buckets past some fifty (4); a reader that
     fetches wants the tile's hash in its address (14); the tiles that have not come cost a
     client's sweep a search (4).

- 2026-12-25, package WL4b, the piece, the water and the trees drawn (team World, coder
  seat, the track "the land in the client"). Built as 8 says, natively; no line of gm-land
  changed. Chosen by the coder: a piece through a block of its own in its own coordinates,
  its fog by an equal density; water by tile in the solids' mesh, and falls only where a
  lower body's water stands beyond the edge; the trees' blocks of 64 m and the one-by-one
  look only across a band's line; a crown as the pack's `<key>_crown`; a headless body that
  falls until it stands. Open, for the architect:
  1. The bands (8): on a GPU the model to 150 m and seven heights, the crown to 2.4 km
     (not W4's 600 m: the measurement says a tenth of a millisecond); on an adapter that
     is a CPU 24 m and 96 m. A finished forest zone (60,000 trees) was not measured: the
     pair's densest wood is 35 hectares.
  2. The seam of light and of stone at a piece (8): to be closed by the land's baked
     shadows and by solids that wear tiles, or the piece blocked out in the wall's paint
     until then.
  3. The land's own faults the drawing shows (15's to mend): the lake's level over its
     shore, the river's banks in the sea, a weir's sill ragged by the cells.
  4. The native client is 12,204,192 of 12,582,912 bytes (on main 4d3b4298): 378,720
     left; the piece, the water and the trees are 78,880 of it. The browser builds are
     unchanged (8).
- 2026-12-25, package WP1, the valley's pieces (team World, coder seat). Built as 2.2 says:
  the church, the cloister and the smithy of study W10 5.2 from their tables, by one
  generator. Chosen by the coder: the places left to the land (2.2); a roof's underside and
  ends in the tile of what it stands on; a course of a tile (`stone_wall (lowest 32)`) read
  as one from the brush's foot to 32 units over the floor. Mended in the tables, where a row's
  own neighbours show it wrong, each said in its map and refused when its rows are not as
  found:
  1. the church's nave and choir roofs run on to the transept's ridge (x 1,600): they ended
     standing up to 177 and 145 units out of its slopes;
  2. a wall over each of the church's aisles' mouths into its transept, from the aisle
     roof's underside to the eaves: the transepts were open to the sky there, 128 units wide;
  3. the church's aisle walls and west gables go up into their lean-to roofs: a slit of 3 to
     15 units ran under each roof along the aisles' 44 m;
  4. the dais's east end follows the apse walls' inner corners: as a box its two east
     corners stood 61 units outside the apse;
  5. the altar cloth hangs to the nave (angle 180), where the table hung it to the apse;
  6. the cloister's east and west ranges' roofs run on to the north and south ranges'
     ridges: they ended standing up to 105 units out of those roofs' slopes; and the garth's
     sides wear meadow, where `skip` showed a strip of nothing 2 units high along its edge;
  7. the smithy's tool rack hangs on the back wall's face, where the table hung it 4 units
     off it.
  Open, for the architect:
  1. The bell tower: the brief put it in the church; the tables make it the land's (W10
     5.9). Built as the tables say.
  2. The altar's place, the holy area and the forge: the brief asked them of the pieces;
     built as the tables say, the land's places, for 2.2's reasons. The church's area of the
     land's places (W10 6.8) is the piece's bounds, 4 m and more outside its walls: as the
     Rite's room (docs/HANDOVER.md 1.3) it is a wall 4 m outside the west front to a
     character who may not enter yet, which the switch-over should weigh.
  3. The lists that must name the three maps and are not this package's: CI's two loops
     (`ci.yml`: `map gen-piece assets/land/valley/<name>.csv --check` and the rebuild with
     `map same --light-drift`), and the land's pieces in the land's generator.
- 2026-12-25, package WV1, the valley's land and the first build (team World, the tools
  coder's seat). Built as 16 says: `land build first`, the pair and Monastery Valley in one
  land, the West Pass open and the Narrows shut; the valley's ground the reference's own to
  the quarter unit at every one of its 426,387 nodes (after TW3 but the fishpond's 30 at its
  kerb, below); its water on its levels' contours, its
  weirs' sills solids; its barriers by the rule as the generator's floor; its trees by W13's
  rules with the understorey at 150 a hectare; its three pieces placed from their tables;
  `land check` knowing the first build and passing on it; its pin. What the tables say and the
  land does not, every time by the land as built: 16, "Where the land differs from the
  tables". After TW3 (the architect's answer 4): `land check` walks a body out of every
  reached triangle of a water's bed (15), the fishpond's ground raised at its kerb so that a
  body steps out over it, the pair's river found walked out of as it is (16, "Water a body
  walks out of"); the ways' paint by cells measured and a finer edge proposed (16, "The
  ways' edges").

- 2026-12-24 and 25, package WS1, a zone on land (team World, coder seat). Built as 5 and 6
  say; measured as 11 says. Open, for the architect:
  1. **The ceiling** (11): 600 bodies in the Great Square within the tick (median 2.9 to
     3.2 ms) and memory (495 MB); the bytes give first (30.3 to 32.0 KB/s at 600). Proposed: the
     country in one process stands; cut the densest place's bytes before a seam (the full band
     by rank, the nearest 32, not by distance; or `K` 64 in the full band). (The bytes were of
     bots that took in a third of them: withdrawn 2026-12-25 after review RW2, below.)
  2. **`K` and `R_far`**: keep 96 and 6,144; `R_far` costs little either way on roads. (The
     reason given for `K`, that it is bounded by the 1,100-byte datagram, was the cap's fault F1
     of review RW2 read as a law, and is withdrawn: below.)
  3. **The wire**: no change needed. A bot cannot ask for its arrival place (`Hello` has no
     field); the zone's `--arrive-at` serves the measurement, and a player's place is the hub's
     record (the next package).
  4. **The visibility table**: in the square 4% of the sent are behind something, on the roads
     none: build it on a measurement of the City's lanes, which this package did not make.

- 2026-12-25, review RW2 of package WS1, and its cures (team World, coder seat; the architect's
  answers of 02:06). **F1, the datagram's cap**: a dropped record was reckoned to free 6 bytes,
  what a changed one does; one the client never had is written whole (16 to 19 bytes) and is
  left out, so from about a hundred first-sight bodies every one of them was dropped, tick after
  tick: a client that arrived in a crowd on land, or was unheard for a second, was sent nobody
  (the review's 130 bots at the West Pass saw nobody in 50 s; its test: none of 96 after 192
  snapshots). Cured: a drop frees what the record cost (PROTOCOL.md 1); the zone counts "others"
  after the cap and reports the cap's drops (`cap_drops_s`). **The cure is the land's** (the
  architect's, later that night): on a map the cap drops as on main, byte for byte, held by a
  test against main's arithmetic (`session::tests`), so that the first owner's swarm gate reads
  what it read. The same fault stands on maps, as found: a client with some 80 bodies or more in
  its PVS that it was never sent (82 at 19 bytes a record, 106 at 16) is sent none of them; what
  curing it there costs is the town's rows of 11 (at 64 Hz, 200 in view are sent 34.4 KB a
  second a player, over the line; 400 are over every line). Open, for the game's owner: the
  reviewer's patch is the cure, and a count on maps as on land is what would bound the bytes.
  **`K` stays 96, for another reason**: at 192 with the cure the zone sent 44 to 48 KB a second
  a player and held 780 MB (the review's run): `K` is bounded by the bytes and the memory, not
  by the datagram. **F4, the cap's order**: it dropped the farthest first whoever they were, so
  the party member, the target and the body fought that the sky had chosen before the nearest
  were the first to go (the review's test: a party member in sight across a melee for 451
  snapshots, known in none). Cured: on land the cap drops the count's bodies first and the sky's
  first class, the companions and those within touch last (6); the same test, known in 451 of
  451. **F2, the measurement**: every bot of a run shared one UDP socket, which takes in some
  13,000 snapshots a second; at 400 and 600 the bots took in a third to a half of what the zone
  sent and went up to 2.8 s without a snapshot, and at 600 in the square a quarter of the bodies
  stood stacked on their spawns (F3). The rows of 11 at 400 and 600 and the town's from 200 were
  measured again with the cures in and with bots that receive: the script runs them in processes
  of a hundred set going two seconds apart and fails a run whose bots did not receive (11). On
  them the country in one zone process stands on the tick, the memory and the bytes: 600 in the
  Great Square inside every line at a moderate load (3.3 ms of 8 at the mean, 446 MB of 512,
  28.5 KB of 30.7 a second a player), 600 along the roads too; the bytes there are nearest their
  line (93 to 94%), then the memory; on a loaded machine the tick's mean and p99 go over first.
  "What gives first is the bytes", of the old rows, is withdrawn; the densest place's bytes need
  no cut on these numbers (6% to spare). With the land's cure applied to today's town too (64 Hz
  in these runs), its clients that the cap leaves blind would be sent their bodies: 200 are sent
  34.4 KB a second a player, over the line, and 400 are over every line (8.65 ms a tick, 66.1 KB
  a second, 970 MB): a map that shows everyone to everyone is over its lines from 200 on once
  its cap is cured (the play stack's town runs at 20 Hz). That cure is left to the map's owner
  (F1, above). **F3, arrivals stacked** at a spawn whose 33 spots near it are taken: the next
  package's (the stack on land); these runs set their bots going in waves of a hundred, which
  stacks nobody. **F5, open**: a bolt or an area within the far radius is always sent, has no
  count and cannot be dropped by the cap, so a fight's bolts can carry a datagram over 1,100
  bytes; no run has had a bolt on land (the bots there do not strike). A count for bolts and
  areas as for bodies, nearest first and those of the client's own fight first, waits for the
  first fight on land. **The review's notes**: the fight list has a test now (N1); a map's
  client is pinned (N2); the count of who a snapshot carried is one merged walk, on a map too
  (N4); the churn at the edge of `K` is an ignored measurement (N5); the swarm's script fails
  what it took for a pass (N6); a land without a spawn is refused at the start (N7c), the cap's
  drops are reported (N7f), BUILDING.md's walk starts at the West Pass (N7g). Open: a client may
  name any body its target (gm-core, not checked), and on land a named body is chosen first: the
  far radius and stealth bound it today, and the table of what is seen must not let the name
  through (N7b); a body inside a piece is sent everything within the far radius, the piece's own
  PVS not asked (N9); "a correction explained by a body within 128 units" tells nothing at 600,
  where somebody is that near nine ticks in ten (N8): the evidence that the mover and the
  prediction agree on land is the spaced walk and the thin crowds, not a crowd's "explained";
  the bots cannot find a fault of the collider's edges, which they never walk into (N10); a
  walker held short of its way's end reports the way's whole length (N7d: `to_end` beside it is
  the honest number); the map's condition of who is sent, written anew, hides a body whose
  distance or stealth radius is NaN, which the old one sent (N3: no finite simulation makes
  one).
- 2026-12-25, package WS2, the stack on land (team World, coder seat). Built as 5 says (where a
  body gets up on land, a return to land, arrivals spread: review RW2's F3) and HUB.md 3.11 (the
  hub's part, which needed no change of the hub's); the stack is `scripts/dev/land-stack.sh` and
  its check `scripts/check-land-stack.sh` (BUILDING.md). Checked: a bot through the hub walked
  200 m on the pair, left, came back and stood 0.12 units from where it had stood, facing as it
  had faced (the hub's record, before and after, in the check's output); killed at three named
  places of the pair it got up at the nearest rest place, 27 m, 846 m and 36 m away (42 m, 867 m
  and 84 m with a fighter standing at that one); killed in the Town it got up at gm-core's
  spawn, as before. The full band by rank cuts nothing (6, 11). Open, for the architect:
  1. **The pair has no rest places**: no `rest` key, no campfire, no shrine, so every spawn is
     one, and a death on a road is walked back up to some 1.5 km (the worst on the City's south,
     east and west streets 1,460 to 1,476 m, on Quarry Hills' road 1,064 m). A land's designer
     names them, as the valley's `r1` to `r11` do.
  2. **The fight's reach and "as near"**: 1,536 units each (the farthest bolt 1,500, a
     companion's sight 1,400), to confirm.
  3. **An arrival at the door one came through** (W6's E4, the `from:` keys, read and kept out
     of the rest places): the hub hands a position on a claim only when the character's record
     names the claiming zone, and blanks the zone otherwise (HUB.md 3.2), so a zone cannot tell
     where a traveller came from. The hub's claim must keep it: a change of HUB.md 3.2's
     meaning.
  4. **Peace between players** on land needs a rule of gm-core's: its `set_unhurt` stops every
     blow, a creature's too.
  5. **The zone's id** on the stack is `country`, which names no place: a client names where a
     body is by the land's zones (5), not by the zone's id.

- 2026-12-25, package WN2, minds on land (team World, coder seat of navigation and minds;
  the brief's decisions, measured, section 7 and 11): a zone on land runs minds as a zone on a
  map does, its creatures pulled, chasing, keeping their leash and standing home again, a camp
  answering as one, and the first fight on land fought over the wire. Found on the way and cured
  in the package: a mind's search on land had no table to say there is no way and expanded a
  map's whole cap towards bodies it could not reach (ticks of over a second with 64 awake): it
  stops at 20,000 nodes, and a body's tiles are held only while a creature is near it. The coarse
  graph's second pass takes the two tiles whose entries came late (answer 6 of WN1). Roads are
  cheaper to walk (answer 4): a step on a road's ground costs half, measured against 0.75 and
  none. **Proposed, for the architect**: (1) the `[land]` line for the tiles a zone holds,
  `max_tiles_held_bytes = 67108864` (64 MiB, about fifty tiles of the pair): sixteen camps spread
  one a tile hold 32.8 MB, round one place 4.6 MB, beside a zone of 600 bodies at 446 to 495 MB
  of its 512 (WS1), so the country's camps in one process count against that line; (2) the
  posts' tiles built in threads at the zone's start (8.2 s on one thread for sixteen spread
  camps before it serves); (3) tiles built off the tick's thread before squads come to land (a
  commander's hold is four tiles, a fifth of a second each, at a renewal); (4) the road's cost of
  0.5 kept, to be measured again on the valley's ways. 2026-12-27 (the architect, on package
  K15's measure, COMPANIONS.md 14, "Sixteen lent squads in the valley"): (3) decided and
  scheduled as the next package; sixteen lent squads in the valley built twelve tiles inside the
  tick in 120 s, 158 to 388 ms each, and put `max_mind_us` over its line. The switch-over waits
  for it. 2026-12-27 (package K16): built (7, "As built: tiles built off the tick's thread").

- 2026-12-25, package WL5, the client in a zone on land (team World, coder seat: the land in
  the client). Built as 8 says ("the land a zone runs on") and measured there; section 4
  says what the client's world is told. Chosen by the coder: `--lands-dir` and its default
  `target/land`; the old copy's sentence for a land of another build (the words table has
  no sentence of its own for it); the depth turned by making the pipelines again, both
  ways; four metres inside a zone's line before its name is said, and the air's sound
  with it; the Classic style's walk straight at its goal on land; two lines for a UI
  script (`towards X Y`, `dump place`: CLIENT.md 9.1). Open, for the architect:
  1. **Memory** (8): the whole pair held is 416 MiB of peak RSS on a GPU in a window and
     552 to 578 MiB on the software GPU, over every line of the client's memory, until
     tiles are loaded by the eye's place.
  2. **A GPU's frame in a zone was not measured** (8): a stage's display cannot show what
     a GPU draws at the pace it draws it. Wanted: a run on a real display, or a way to run
     the online frame without a window.
  3. **The edge of section 6's rule** (8): a body pops in and out at it, as often as two
     bodies change rank. Proposed: a margin in the zone's rule (a body let go only a
     little beyond where it is taken); the client's part, a dissolve in and out, is
     described and not built.
  4. **Words**: the hub's zone of the land has none (`country` is read as it is), and a
     land of another build is told with the old copy's sentence.
  5. **Arrival at the North Gate** faces a tower's wall a metre off (the land's spawns):
     for the land's designer.

- 2026-12-26, package G4, the church's light (team World, designer of the buildings). A
  tester found the church darker than the dungeon's Hall, its altar not to be made out from
  the west door, no window in the apse and the candle flames beside the candles. Now, in
  its table and the generator as it is: a window in each of the apse's facets 2 to 7 (192
  to 352 over the floor, 2 m wide inside and 1.5 m outside; each facet's row kept whole
  under its window, so the mends find their corners); the four candle flames and lights
  at the altar cloth's wicks (its recipe's candles: x 2,534.4 and 2,553.6, y ±10.6, 65.7
  and 67.4 up), where the table stood them 17 units beside them; twelve wall lanterns, each
  with its `gm_flame` of 0.5 and its light in the lamp, as the town's burn (light 200 on
  three pillars of each arcade, 220 on the crossing's east piers and the choir's walls, 240
  on the apse's two plain facets beside the altar). Mean brightness (Rec. 709 luma of the
  whole 1920x1080 frame, First Person, headless) from the west door, the crossing and the
  altar: 45.5, 32.1, 30.2 before; 54.7, 42.8, 63.7 after; the dungeon's Hall 35.6 (its four
  ways from its start). The map grows by 916 bytes; its lightmap holds 90,991 luxels.
  Rejected: brighter candles alone (four lights at the altar do not reach a nave of 44 m);
  taller clerestory windows (their sills stand on the aisles' roofs and their heads 32
  units under the eaves); a floor candle stand (a new model, when the pack's free slots
  go to the valley's buildings first). Open: the client draws a flame's seven glints no
  smaller than 5 to 8 units across (their floor, reached under a size of about 1) and its
  embers rising 24 units, so a candle's flame stays larger than a candle's (the client's).
- 2026-12-27, the water rule (the open point 2 of v0, "water: wading, banks, or swimming").
  A body wades to the waist and deep water carries it back: 2.3, with what was rejected.
  Until this day `land check` closed deep water in the rule's stead and was green while a
  body walked out along the sea's floor. Open after it: the minds' grid still floods the
  bed; a deep stretch under about 15 m wide is crossed within the wade.

## 14. The land on disk

**As built (2026-12-24, `gm_land::land` and `gm_land::file`, package WL2).** A land is a
directory a generator writes and a zone, a client and a bot read:

```text
<land>/land.gmlm                    the manifest
<land>/tiles/c<column>_r<row>.gmlt  a tile's file each
<land>/pieces/<name>.bsp            a piece's map each, its .lit beside it
```

**The manifest** is a header of 12 bytes in the clear (`GMLM`, version 1, flags, none
defined, the sections' inflated length), then tagged sections deflated together by
`miniz_oxide`, with the tile's rule (2.1): a tag in capitals is needed, one in small letters
is skipped and listed. `GRID`: the tiles' side and spacing, then each tile's column and row
and its file's length and FNV-1a 64, by row and column. `PIEC`: each piece's name (small
letters, digits and underscores: the stem of its files), offset, inner bounds, and its
`.bsp`'s and `.lit`'s length and hash, by name. `ZONE`: each zone's key, outline and air
(2.4). `WATR`: each body's key, level and outline (2.3). `PLAC`: the places (2.5). `pale`:
the palette, a key and an sRGB colour a paint, which the tiles' kinds and the solids'
paints index. Size, count and shape are all data: no code names a tile's side or a
number of zones.

**A tile's file** (2.1) gains three sections. `SOLD` (needed): every solid whose bounds reach
into the tile, whole: a solid that crosses a tile's edge is in the files of both tiles, is
one solid when both are held (the world keeps each solid once) and is whole when only one
is, so it arrives with either. A solid is its flags (clip, the roof's kind), its number of
corners, its origin, its base and top, its roof's numbers and its corners: whole numbers,
as 2.2 says, so every build makes the same planes from them. `kind` (not needed): a byte a
cell, the ground's kind. `look` (not needed): each solid's two paints, its walls' and its
roof's. A tile with nothing on it is written as before, to the same bytes.

**One hash of the whole**, as a map's: the FNV-1a 64 of the manifest's bytes. The manifest
holds every file's length and hash, so the land's hash changes when any byte of any file
does, and a reader checks each file it fetches against the manifest before it reads it. A
zone tells its clients the land's hash as it tells a map's (PROTOCOL.md 8).

**Reading** (`LandDir`): the manifest read and checked; a tile's file or a piece's map read
only when its length and hash are the manifest's, and a tile only when it is the tile and
of the grid the manifest says; `LandDir::world` and `world_of` (some tiles, all pieces: what
a client holds about a body) make the `LandWorld`, with the lookups: a point's zone and its
distance from the line (2.4), the ground's height and kind under a point
(`LandWorld::ground_at`), the water over it (2.3). Everything refused is refused with a
sentence.

Measured (`cargo test -p gm-land --test disk`): a land of four tiles of rolling ground with
the test room holed into their corner, houses, a spire, a wall across the tiles' edge, a
clip fence, two zones, a lake and the sea, the vocabulary map's places, kinds and paints:
written and read back, the same, as files and as one world; the same land written twice,
or given in another order, is the same bytes (the manifest 1,160 bytes, pinned); a manifest
cut at every length, damaged, of another magic, version or flags, with an unknown section
in capitals is refused with a sentence, one in small letters is skipped and listed; a tile
changed, cut or missing, a piece's map changed, a tile's solids cut at every length, a solid
outside its tile or breaking a rule, paints or kinds that do not match: refused with a
sentence. The hash changes for each of 16 changes (a height, a hole, a solid moved a quarter
unit, made clip, a roof's rise, the piece moved, its bounds, its map, its light, a zone's
line, its air, a lake's level, a place, a ground kind, a paint, the palette). A street of 35
houses across a tile of 8,192 units is a file of 1,144 bytes (72 bare: 30.6 bytes a house),
1,160 with their paints. Study W5's tables (houses, wall, landmarks, test edge) make 2,455
solids, none refused, carried in 164 tiles (3,102 times, counting each tile a solid touches):
the densest tile holds 32 of them in 1,169 bytes (34.3 bytes a solid); all 164 tiles' solids
and paints are 114 KB.

**What a generator gives, and scenery by rule (2026-12-24, package WL3).** A generator
gives a land's solids and its scenery for the land as a whole (`Source::solids`, `looks`,
`instances`), not tile by tile: the writer puts each solid into the file of every tile it
touches and each instance into the file of the tile its origin stands on, and **refuses**
one that no tile would carry, with a sentence (study TW1 found seven far wall stretches
dropped without a word when a generator had to do it). Scenery placed by rule (a wood's
trees) is a tile's section `inst` (not needed: the drawing): each instance a model, its
origin in the land's frame in quarter units (on the tile: its west and south edges included,
its east and north not), its yaw in tenths of a degree and its scale in thousandths, 17
bytes; the manifest's `modl` (not needed) lists the models' keys, which the instances index.
What of an instance stops a body (a trunk) is an ordinary solid in `SOLD`, made by the
generator from its model's box, so the collider needs no table of models. Section lengths
are compared with what is left of the sections, so a damaged length near 4 GiB is refused
with a sentence on a 32-bit build too (TW1: `k + 8 + len` passed a browser's `usize`).
Measured (`cargo test -p gm-land --test disk`): a solid across four tiles' corner is in all
four files and one solid in the world; instances on a tile's east edge go to the tile east
of it; a solid off every tile, an instance off every tile and paints for one solid of two are
refused with a sentence; a land without them is written to the same bytes as before.

**The far canopy shells (2026-12-25, package WV1; 16).** A wood's far shell is a tile's
section `shel` of its own (not needed: the drawing; an older reader passes over it, as it does
every section in small letters): for each block of 64 m of the tile that the shell covers,
the blocks the drawing's trees go by, the block's column and row in the tile, its paint, which
of its 8 by 8 cells of 8 m it covers (a bit a cell) and its top at the 9 by 9 corners of those
cells in quarter units in the land's frame, 335 bytes a block; along the covered cells'
outline the drawing makes a skirt down to the ground less 1 m. A block's shell is meant to be
drawn exactly when the block's trees are not. A tile without shells is written to the bytes it
always was (`land build pair --check` holds), and a shell of a block outside its tile or of
other than 81 corners is refused with a sentence (`FileError::Shell`; a section cut short,
`ShellsCut`).

**Drawn near, drawn far (2026-12-26, package K4; the orchestrator's decision of that day).** A
building placed as an instance has no far crown and would vanish beyond seven of its heights,
so it is drawn as its model near and as its box far. Two sections of a tile's file, both in
small letters (an older reader passes over them; a tile without them is written to the bytes
it always was): `away`, each solid's distance in metres beyond which alone it is drawn, in the
order of `SOLD` (u16 each: 0 at every distance, as a solid without one; 65,535, `file::NEVER`,
never: a collider only); and `near`, each instance's reach in metres, in the order of `inst`
(u16 each: 0 its model's own rule, a tree's bands; else it is drawn only within it). Each is
written only when one of the tile's is not 0, and reads back as none when every one is. In
`gm_land`: `TileData::beyond_m` and `TileData::within_m` (none, or one a solid or an
instance; `beyond(k)`, `within(k)` give 0 for none) and `Source::beyond_m`, `Source::within_m`
(the land's own solids' and instances', carried into each tile's file with them); a count
that is not the solids' or the instances' is refused with a sentence (`FileError::Away`,
`Near`; `LandError::Away`, `Near`). The collider reads neither: a box drawn only far still
stops a body near. Rejected: the distance a field of `Look` and the reach one of `Instance`
(every literal of them in the other crates would change); a flag in `SOLD` (a needed section:
an older reader refuses a solid's flag it does not know, and with it the tile). The client
measures each box of a building to its own middle (2026-12-26, the review RV4), so a building
of several boxes changes box by box at its distance: one point a building is for, when the
format is next touched.
Rejected: instances as `gm_prop` entities in the places (a map keeps 1,024 and drops the
rest; each is a brush entity's worth of text); a table of models in every tile (the same
keys in hundreds of files); the trunks left to the drawing's table (the zone would need the
scenery table to collide).

Rejected: a text manifest (TOML or entity text for all of it: several times the bytes for
1,482 tiles' hashes, and its bytes change with a serializer's version, so its hash would);
the solids in the manifest (a client would fetch every solid of the country to walk one
street); a solid clipped to each tile it touches (a seam inside every solid on a tile's
edge, and two halves that must meet exactly); an id a solid (its description is its
identity: two equal solids in one place are one solid); a hash of all the files run
together (a client fetching tiles one by one could check none of them); the plane lists
stored (2.2).

**After the first review (2026-12-24, review RW1, package RWF1).** The review damaged
400,000 tiles and 150,000 manifests as a fuzzer would (`tests/damaged.rs`: a share of them
in the suite, the whole count as ignored tests) and found one fault in the two readers:

- **A spire's apex is held as its corners are** (F2, `solid.rs`): 32,768 quarter units from
  the solid's origin at most, refused with `SolidError::Far`'s sentence before any
  arithmetic on it. Before, the apex was read from the file unchecked and subtracted from a
  corner in i32: a debug build panicked ("attempt to subtract with overflow": 26 of the
  400,000 damaged tiles), and a release build wrapped and took a leaning footprint with its
  apex 536 million units away for a spire. Now both builds refuse both, and none of the
  400,000 panics (`a_tile_whose_spire_s_apex_is_far_away_is_refused_with_a_sentence`,
  `a_spire_whose_apex_is_half_a_billion_units_away_is_refused_in_a_debug_and_a_release_build`).
  No solid that stood is refused: an apex must be inside its footprint.
- **One function checks a tile's bytes against the manifest, however they came** (F7,
  `land.rs`). `Manifest::tile_from(at, bytes)`: the bytes' length and hash must be the
  manifest's before anything is read of them; then the file is read; then it must hold the
  tile asked for, of the land's side and spacing (and what the next point adds).
  `Manifest::piece_from(name, bsp, lit)` likewise for a piece's map and its light, the light
  given exactly when the manifest lists one. `LandDir::tile` and `LandDir::piece` read the
  files and call them, with the answers they gave before; a reader that fetches calls the
  same two, so the promise above ("a reader checks each file it fetches against the
  manifest before it reads it") is kept by one piece of code and not written a second time.
  Before, the checks were inside the reader from a path, where a browser could not call
  them. For the reader that fetches, still to come: a tile's address does not carry its
  hash (`tiles/c3_r-2.gmlt`), so a cache can hand an old tile to a new manifest, which
  refuses it; the fetch wants the hash in its address.
- **A tile names only paints and models the land has** (F9). A cell's ground kind and a
  solid's two paints are indices of the manifest's palette, an instance's model an index of
  its models, and nothing checked them against their lengths: whoever drew had to.
  `tile_from` refuses a tile that names a paint or a model past the list's end
  (`LandError::TileKind`, `TilePaint`, `TileModel`, each a sentence), and the writer
  (`Source::files`) refuses to write one. The pair names none (its build and its pin are
  unchanged).
- **What a file may inflate to is near what is real** (F9). A manifest's sections may
  inflate to 4 MiB (it was 64): 43 times the pair's 97,073 bytes, which already list the
  whole sheet's 1,482 tiles. A tile's may inflate to what its grid's own sections are (its
  heights, holes and kinds: 13,062 bytes at the pair's 64 cells a side) and 1 MiB for what
  stands on it (`file::max_body_bytes`; it was 16 MiB): 21 times the 48,564 bytes of the
  pair's densest tile (666 trunks; its sections are 61,114 bytes in all, 26,874 packed). So
  the most a damaged file can make a reader hold before it is refused is 4 MiB for a
  manifest and 1.06 MiB for a tile of the pair's grid, where it was 64 and 16 (a megabyte
  of zeros packs into a kilobyte, and a browser's memory, once grown, does not shrink). A
  writer writes no file its reader would refuse: a tile under more than about 22,000 small
  solids, or a manifest of more than 4 MiB, is refused with the reader's sentence. Rejected:
  1 MiB flat for a tile, the review's number: a tile may have 1,024 cells a side (2.1), whose
  heights alone are 2.1 MB, so a flat megabyte would have changed that rule by the back
  door; 4 MiB flat for a tile (it holds any grid, and is 65 times what is real on the grid
  the land has). `budgets.toml`'s `[land]` lines, when they are written, name these.
  (`tests/disk.rs`: `a_tile_s_or_a_piece_s_bytes_pass_the_manifest_s_checks_however_they_came`,
  `a_tile_names_only_paints_and_models_the_land_has`,
  `a_file_s_sections_may_inflate_to_a_small_multiple_of_what_is_real`.)


## 15. The land's generator (`gm-tools land`)

**As built (2026-12-24, package WL3).** A land is written by a generator, as a map is (1.4):
`gm-tools land build pair --out DIR` writes the test pair, Quarry Hills and the City of
study W5 (`gamengine-teams/drafts/world/W5-test-pair-spec.md` and
its reference implementation), as a land's directory (14). The same inputs give the same
bytes on every run. The land itself is not committed (the architect's decision of
2026-12-24: megabytes of tiles on every change of a rule); the generator, its inputs and a
pin are.

**The inputs** (`assets/land/pair/`, copied from the designer's drafts as they are, nothing
edited by hand afterwards; SHA-256 of 2026-12-24):

| File | From | What | SHA-256 |
|---|---|---|---|
| `params.toml` | `drafts/world/test-pair/` | every constant, seed and rule of W5 | `e2efa5ad…3024486` |
| `palette.csv` | `drafts/world/test-pair/` | the 39 flat colours | `7e36a352…4dd6f38` |
| `check-heights.csv` | `drafts/world/test-pair/` | 1,374 heights of the reference, for the test | `c48693b6…74d6` |
| `world-plan.json` | `drafts/world/plan/` | the plan (12); its source's `file` a bare file name since 2026-12-25 (no path of the machine it was made on; the generator reads no such field, so no land's pin moves) | `6da760cc…21a3bf1b` |
| `world-curves.json` | `drafts/world/plan/` | the plan's lines, sampled | `3ddadd92…fa378f79` |
| `elevation-64m.csv` | `drafts/world/plan/` | the concept's heights every 64 m | `915e3e5c…3a5d4b9` |
| `wall.csv` | `drafts/world/test-pair/` | the towers', shut gates' and water gates' boxes (its chords are derived, for the test) | `89a81500…bc872c7` |
| `landmarks.csv` | `drafts/world/test-pair/` | the landmarks' boxes (the castle's and the Arena's chords derived) | `3933dd1b…742ea2a` |
| `entities.map.txt` | `drafts/world/test-pair/` | the places (2.5); two spawns moved (WG1, below) | `b8ed9daa…7cfc53d4` |
| `houses.csv` | `drafts/world/test-pair/` | the houses' parts, for the test | `4cf69f16…ab391ff1` |
| `test-edge.csv` | `drafts/world/test-pair/` | the field wall's chords and its gates', for the test | `a12a031e…79ec080` |

What `params.toml` gives as a number is read from it; what it gives as words (a heap's
sides "1 in 0.7", a pit filled back "12 m times...", the spine's top "the profile + 1 m")
is a constant beside the rule in the code, named so.

**The sheet and the pair.** The land is every tile whose corners lie on the concept's grid:
38 columns (-19 to 18) by 39 rows (-20 to 18), 1,482 tiles of 8,192 units of 64 cells.
The pair is the 301 of them that touch Quarry Hills or the City (found as the reference
finds them, a node every 16 m); the rest is bare land (W5 1.2): the natural ground, the
relief and the river's channel, in one colour a zone. Measured: 35 tiles of the sheet rise
more than 512 m and are of half units (2.1), 7 of them in the pair's window, the very seven
W5 2.14 names, all in row 16 under the mountain face.

**The ground** follows W5 section 2 in its order (2.9), rule for rule as the reference's
`ground.mjs` runs it: the concept's 64 m heights with the pits filled back in, Catmull-Rom
to every 4 m node, the relief outside the City, the pits with the North Road's spine, the
spoil heaps, the roads of Quarry Hills, the tunnel's notch, the river's channel along the
whole lower river, the square, the markets and the castle's court, the four main streets,
the North Gate's pad; each node rounded once to its tile's step (half units on a tile that
needs them, its edges included, repeated until no tile changes). Every line is the polyline
of its whole-unit samples (W5 1.1). The ground kinds are the reference's `kindAt` (W5 3),
a byte a cell, but for the river's bed: under the water by its reach's level, as the
specification's table says, where the reference paints bed below its designed surface less
1.5 m.

Measured against the reference (`cargo test -p gm-tools land`, logs in
`logs/WL3/` 05 to 09): the natural ground and the relief are
the reference's to the bit at every node probed. Of the 1,374 heights of
`check-heights.csv`, 1,362 agree within a quarter unit; 12 differ by 2 to 4 quarter units,
each listed in the test with its reason: the reference read the plan's lines at their
centimetre samples where W5 1.1 says the whole-unit ones (the curve rounded to 1/32 m, up to
1.6 cm from the centimetres, which a face of 3 in 1 and a bank of 1 in 1.5 turn into 1 to 4
quarter units: ten pit faces and banks of the Main Quarry and its spine, two nodes of North
Street's bank), and it pulls the North Road from the pad to 466 m where its control point is
at 465.64 m (one node). Proof both ways: given the centimetre samples and 466 m, the
generator gives all 1,374 of the file's heights (the node at the pad's pull to the bit); a
scratch copy of the reference given the whole-unit samples and the true length gives the
generator's heights at all 1,374 nodes. Rejected: reading the centimetre samples to match
the file (W5 1.1 names the whole units, the exact form; the reference is the one to change:
W8's reference reads the centimetres too, `six-zones/reference/lib.mjs` line 6, so its
1,575 check heights will show the same kind of difference).

**What stands on it** (W5 sections 4, 6 and 1.3). Derived by W5's rules: the City's wall,
the houses, the castle's curtain, the Arena's ring, the rocks, the field wall and its two
gates, the trees. Read from the designer's tables, box for box (`wall.csv`, `landmarks.csv`
in the inputs): the 20 towers, the shut gates, the water gates, the Bell Tower, the well's
curb, the castle's towers and keep, the Tavern, the forge and the Storehouse (walls and gable
roof one solid each, so 4 solids for W5's 7 boxes), the South Bridge, the Great Crane and
the tunnel's portal. The places are W5's entity text (`entities.map.txt`), written as the
manifest's `PLAC` (2.5); each prop among them stands on the land with the colliders of its
model's row (docs/BUILDING.md "Props": a sign post, the well's roof, every portcullis bay of
the water gates' grilles and the Arena's door), as land solids, clip where the row's box is
clip. Paints are the palette's (W5 3 and `palette.csv`), and one more key, `unseen`: a solid
painted so is the collider of a model drawn by its instance or its prop (a trunk, a sign
post, a portcullis bay), and is not drawn itself (magenta, should a drawing not know it).

Where W5 lays boxes overlapping past their joints, the land has mitred stretches (2.2):
the City's wall and its parapet (a second wall on the line moved 1.5 m out), the castle's
curtain and parapet and the Arena's ring (rings), the field wall. A house's parts are made on
one lattice. **A fault of the specification, mended:** W5's shut gates (East, South and West)
are towers 12 m long set 12 m either side of the gate's middle, so they reach 18 m from it,
while the wall's gaps are 32 m either side; each shut gate left two openings 14 m wide in the
City's wall, which W5's own check missed (`edgecheck.mjs` blocks every cell near the wall's
line, gaps included). The wall now runs on from each gap's end into the gate's towers, to 2 m
inside them: a stretch each side of every gate, eight in all; at the North Gate that stretch
is the gate's stub, which the piece then does not carry (section 15, the gate piece). W8's
gate pieces, which span the gaps, replace the shut gates and those six stretches.

Measured (`cargo test -p gm-tools land`): every count of W5 10 but the stated ones: 1,552
house parts on 1,364 houses (each the table's part to 0.77 units, its foot and eaves to the
unit, its roof's rise the table's); 247 chords of the City's wall and 8 stretches into the
gates, 255 parapets; 20 towers, 12 boxes of shut gates, 6 of water gates; the castle's 77
(36 stretches of curtain, each the reference's chord to the unit, 36 of parapet, 4 towers,
the keep), the Arena's 32; 123 outcrops, 58 quarry blocks, 46 boulders; 219 stretches of
field wall (each the reference's chord), 8 boxes of its gates; 52 colliders of props;
13,433 pines (12,208 in the three woods, 1,225 on the open hills) and 652 broadleaves (166 on
the Green, 486 in the Gardens), each an instance with its trunk a solid: 16,832 solids, all
distinct, and 14,085 instances. The places: 19 areas, 3 goals, 13 signs, 31 spawns and the
start, the stall grid and 66 props, as gm-bsp's readers read them. The wall's chords are cut
from the whole-unit samples, the reference's from the centimetre ones: 80 of the 247 are the
reference's to a unit and a half, and the other 167 lie a metre or two along the curve from
its, after the first chord of a run whose rule decides the other way; given the centimetre
samples, all 247 are the reference's, their feet and walks to the unit (WL3 log 12). The 26
places' words are in `assets/words/en.toml` (W5's `words-proposed.toml`): the English blob
the native client compiles in and the browser builds fetch grows from 82,555 to 87,277 bytes.

**The gate piece** (W5 5). The North Gate is a map like the others: written by `gm-tools map
gen-north-gate` (`crates/gm-tools/src/northgate.rs`) into `assets/maps/src/north_gate.map`,
built by `gm-tools map build` into `assets/maps/built/north_gate.bsp` and `.lit` (with its
crouched hull, as every zone's map), and committed as maps are; the land's build reads the
built files and places them as the piece `north_gate` at land (0, 47,552, 1,088), inner
bounds x -1,024 to 1,024, y -448 to 576, z -128 to 800, and holes the 128 cells under its
footprint; round the hole the ground is the pad at 1,088 units, the floor's height. The
piece is W5 5.2 brush for brush (the floor, the two towers and their parapets, the block and
its parapets, the sixteen voussoirs, the open leaves and their bands; the four portcullis
bays raised, six torches with their lights and flames, two banners; the one sun's keys), but
for two things: W5's two wall stubs are the land's wall (its stretch from 2 m inside each
tower to the gap's end, above), so the wall's faces are one solid's across the bounds' edge,
where a body pressing along a stub and a land stretch side by side would meet a step the
size of their rounding (a piece's solid standing out of a land's face by more than 1/32
stops a body at the bounds' face); and one `gm_spawn` on the passage's floor, because `map
check` (CI runs it on every built map) asks every map for one: nothing on land reads a
piece's spawns, the land's are its places. It is sealed with sky 64 units outside its bounds.
Measured: 100,744 bytes of `.bsp` and 120,320 of `.lit`, built in 5 s; `map check` passes
(3,185 nav nodes from its spawn); within `max_map_bytes`. `scripts/build-web.sh` copies
every built map into the browser build's directory, so it holds these 221,064 bytes more;
a browser fetches a map only for a zone it goes to, so no download grows today. CI's two
loops of maps (`ci.yml`, "the generated maps are their generators' output" and "rebuild the
maps") do not name `north_gate` yet: until they do, CI checks the piece with `map check`
only (a file this package may not touch).

**The checks** (`gm-tools land check DIR`, `crates/gm-tools/src/land/check.rs`): W5's own
(its reference's `diag.mjs` and `edgecheck.mjs`) on what a land's directory holds, read from
the files alone; what the specification fixes (the roads' lines, the fork, the notch, the
counts of W5 10) from the land's inputs. Every tile read, and of the smallest step that holds
it; every edge shared alike (`Ground::new`); a flood of the walkable triangles from the fork
(W5's rule: normals of z 0.7 or more, and a hole is a piece's floor), each step across a
shared edge open unless gm-land's own collider stops a body's box going from one triangle's
middle to the edge's middle and on to the other's, at a step's height over the ground (18)
and at a jump's and a step's (64; it is open if either is clear), traced only where a solid
or a piece stands within reach; no triangle reached outside Quarry Hills and the City but in
the tunnel's notch (and within 12 m of a zone's line, see below), the flood stopping at 500
outside; every spawn, sign post, sign and goal on a reached cell or beside one; the roads'
grades between their samples more than 3 m apart, at least two cells inside Quarry Hills (a
cell on the zone's line mixes formed and unformed nodes: W5's own diag finds 20.1% at the
West Pass gate and 13.0% past the beck there), each within W5 2.4's designed grade, the
junction's 9.3% within 30 m of the fork; the counts. A test plants a fault of each kind in
the pair (a tile cut short, a seam, a tile of half units that quarter units hold, a house
gone; a gap in the field wall; a spawn in the castle's shut court; a bump of 2 m on the North
Road) and every one is found.

On the pair (`cargo test -p gm-tools land`, and the release build in 3.0 s): 1,482 tiles
read, 35 of half units; no seam; 1,816,458 triangles reached in the two zones, 62 in the
notch, 50 within 12 m of the City's line and none anywhere else: the 50 lie in the river
between the wall's line and the south water gate's grille, which stands 3.6 m outside the
line (the plan's water gate points are the river's control points, 3.6 and 8.2 m off the
wall's line, and W5 stands the gates' towers, arch and grille there; the grille closes the
river, the strip before it is the City's). 51 of 51 places reached; the steepest grades
9.3% at the fork (the North Road and the road to the West Pass), 8.0% on the moor road.
**A fault of the reference, mended:** it forms the roads only in a box whose west edge, x
-1,800 m, stops 24 m short of the moor road's gate at -1,824 m, leaving the road's last
stretch unformed (11.3% where W5 2.4 designs 7.9%); the generator forms them over Quarry
Hills' bounds, to the test's edge as W5 2.4 says. The check heights do not move; the two
field wall stretches and the gate's four boxes there stand 2 to 6 units off the reference's
table.

**The checks hardened: what a body can do** (2026-12-25, package WG1, after the tester's
report TW2 of 2026-12-24: four ways out of the pair on foot and two spawns in the gate's
towers, none of which the checks above saw). The check now says what gm-core's own mover does,
not what a triangle is; where the flood and the mover disagree, the mover is right (the
architect's decision of 2026-12-24). Added, each with the tester's planted fault as its test
(`crates/gm-tools/src/land/probe.rs`, `check.rs`, `tests.rs`):

- **Holes.** Every hole of the ground lies under a piece's inner bounds; a hole no piece
  covers is refused (a body falls out of the world there: TW2's holed North Road and its gate
  piece moved 1,024 units off its hole).
- **The flood crouches and drops.** A step is also open for the crouched hull (28 units tall)
  at 18 and at 2 units over the ground, so a body crawling under what stands low is seen; and,
  round by round, a body is walked off every reached triangle onto the steep one below it
  (two seconds of the mover at 64 ticks a second) and the walkable triangles it comes down on
  are flooded on from. A triangle reached outside the pair is a way out, named, and the flood
  does not go on from it, so the rest of the check still judges the pair.
- **Places.** A spawn's or the start's body is put at its origin: it must be in nothing, come
  to rest on a floor within 48 units under it in two seconds, and rest on or beside a reached
  triangle. Posts, signs and goals keep the old test (on or beside a reached cell).
- **Barriers.** Every side of 32 units or more of every solid whose outside is in a zone, its
  middle within 400 units of a zone's line, standing on the ground there (the tester's
  `barrier`), is shot at by the mover, from ground the flood reaches, at 64 and 20 ticks a
  second: a body set at full speed 48 units before its jump, the jump pressed once at 30 to 230
  units before the side, the crouch at once in the air or none, at five places along the side
  and five approaches from square to 45 degrees off (300 shots at 64, 200 at 20); a side whose
  top stands 96 units or more over the highest reached ground within 12 m of it (the
  architect's rule, see the edge of the test below) gets 18, as no jump reaches its top. And at
  each end of every side, the joints: ten walks along it and square to it, standing and
  crouched. A body more than 2 m past a zone's line with no corner of its box over reached
  ground walks on away from the zone for three seconds: it is out of the pair if it gets 12 m
  past the line (the flood's own allowance) or if it stood on a solid's top on its way (it came
  over a barrier); else it is in a pocket by the line, counted and said (the river before the
  east water gate's grille, 7.6 m outside the City's line: TW2's F5, which goes with the water
  gates' move onto the wall's line). Its jump is gm-core's, measured on gm-core's own floor:
  the feet 57.5 units over the floor at 64 ticks a second with the tuck in the air (the 59.6 of
  the brief is the jump's continuous apex, 45.6, and the tuck, 14), 53.0 at 20.

Measured on the pair as built on 2026-12-24 (`main` at f527c832, land `0xd9ae697889a6602e`;
WG1 log 10): the check fails, naming every one of the tester's findings and nothing else: F2,
10 triangles outside the City under the south water gate's grille, crouched, first at (-575,
-1,473 m), and the mover's crouched walk there; F4, both spawns at (+-192, 48,000, 1,128) in
a solid; F1, the field wall on the High Moor border (the beck, -1,843 to -1,770 m by 3,108 to
4,095 m, and south of it, -1,529 to -1,466 m by 1,709 to 1,898 m), at the north-east corner
(1,372, 1,377 m) and at the West Pass gate, its leaves and its stretches (1,574 to 1,575 m by
2,988 to 3,027 m), at both rates: 1,037 sides of 513 solids, 91,498 fair shots at 64 ticks a
second and 67,752 at 20; 391 and 96 of them out of the pair; 21 and 23 in the east water gate's
pocket. The release build takes 6.0 s for the whole check on 8 threads (the barriers 2.5 s) at
a load of 20 to 33, where it took 3.1 s before; a test's build 56 s (the barriers 29 s). The
tester's planted faults (`tests.rs`): the City wall's joint opened by 48 and by 40 units is
found by the shots at its joint, the field wall's by 40 at 66 degrees rightly is not (a body's
box needs 42.4 units there); the holed road and the moved piece are refused; a spawn under the
ground, in the City wall, in a trunk, 2 m inside a house and in its middle is refused.
Rejected: the tester's whole grid of 1,176 shots a side (854,118 at each rate, minutes on 8
threads): the fewer shots and the walks into the joints find all four places where the
tester's grid crossed, and sides beside them it did not find; a fixed 12 m past the line
for every body (the bodies that cross the field wall land 2 to 9 m past it and stop on the
slope beyond, so they were not seen); a body judged over reached ground by its middle alone (a
triangle whose middle lies within a body's half width of a solid is not reached, though a body
stands on the rest of it: the river by the grilles).

**The barrier's rule** (2026-12-25, package WG1; the architect's decision of 2026-12-24,
principle 7). W5 1.3 set each stretch of the field wall 80 units over the highest ground under
its own 1 m footprint; a body jumps from other ground: a slope rising away from the wall (the
beck), the next stretch's ground where the wall climbs (the north-east corner), the road as
formed at a gate, and the crouch adds 14 units to the jump. Now the field wall's stretches,
its gates' posts and leaves, the City's wall and the boxes of `wall.csv` (but the water gates'
arches) stand at least 96 units over the highest corner of every walkable triangle (a normal's
z of 0.7 or more) whose middle lies within 12 m of their sides and along them, on Quarry Hills'
side for the field wall, either side for the rest; a gate's leaves and a box reach 32 units
under the lowest ground under them (`things.rs`, `surface.rs` `walkable_high`). Measured: 210
of the field wall's 219 stretches raised, by 17 to 345 units (the most where it meets the
mountains, (-1,776, 4,087 m), the ground a body walks within 12 m standing 8 m over the ground
under the stretch); the West Pass and moor gates' posts by 18 and 39 units, their leaves by 34
and 55, the leaves' feet lowered by 11 to 29 units; the City's wall, its towers and its shut
gates stood by the rule already (12 m over the ground); nothing is lowered. On the built pair
all 1,037 sides that close a zone stand 96 units or more over the ground the flood reaches
within 12 m of them (the least, 96, at (-1,858, 2,966 m)) and no shot leaves the pair over a
barrier at either rate. **For the designer's next correction of `test-edge.csv`:** every
field-wall stretch's top (the generator's test prints each with its change) and the eight
gate boxes' feet and tops above; its specification and reference are not edited. Rejected:
raising `params.toml`'s 80 to 96 (the ground under the footprint is not the ground a body
jumps from: the beck and the joints stay open); every triangle within 12 m, walkable or not
(the mountain's face would raise the wall at its foot by the face's height); measuring from
the wall's line rather than its sides (the check measures from the sides, and 25 of them stood
60 to 95 units over the ground so measured).

**The test edge's gates over a climbing jump** (2026-12-26, package K4; the tester's finding
TW4). The ground climbs a hump at about 18 degrees 150 units before the West Pass gate's
leaves; a body running up it carries about 99 u/s of climb into its jump, and its feet came to
7,827.1 under the leaves' 7,833: 5.9 units, where WG1's 38 held only on level ground. Now a
test edge's gate's posts and leaves, and the field wall's stretches within 16.25 m of it, stand
a body's worth, 32 units, over the highest feet of a jump at a run (320 u/s, 270 up, gravity
800, the tuck's 14) from any floor within 40 m, the floor's climb towards the gate (its slope
times the run) added to the jump (`things.rs` `gate_top`; the build says each gate's numbers).
The West Pass gate: the rule's 7,833, the climbing jump's feet 7,832 by this reckoning (the
tester's mover measured 7,827.1), its posts and leaves to 7,864: 36.9 units over the tester's
measured feet, and by the same reckoning a body arriving at 450 u/s (strafe-jumping) peaks at
about 7,851, under them. The moor road's gate stands by the rule already (6,031 over a jump's
5,966). In the first build the West Pass's gate of the test edge is left out (the valley's
gateway is open there), so only the pair's land changes: one tile, the pair's pin taken again.
Rejected: the climb in every barrier's rule (every pin of both builds would move for a fault
found at one gate); a faster arrival in `land check`'s shots (its bodies already run onto a
slope 48 units before they jump; the reckoning above is the margin's measure).

**The grilles and the weirs** (2026-12-25, package WG1; the architect's decision of
2026-12-24). A weir stood under each water gate's grille: the plan's water gates stand at
the river's control points 3 and 10, and W5 2.13's weirs fall at those points. At the south
gate the bays are drawn on the upper reach's bed at 235 units and the weir dropped the bed under
them to 179.25, 55.75 units, so a crouched body (28) walked under (TW2's F2); at the east gate
the bays stand on the City's reach's bed at 523 and the upper reach's 611 rose at their line.
Now the weir at a water gate's river point stands 8 m out of the City along the river
(`ground.rs` `WEIR_OUT_M`: the arch is 2 m either side of the grille, the towers 6 m), so the
City's reach runs under the grille, its arch and its towers; the water's outlines move with
it. The reaches it changes: at the south gate reach 9 to 10 (8.25 m) runs on 8 m past point
10 and reach 10 to 11 (6.5 m) begins 8 m later; at the east gate reach 3 to 4 (17.25 m)
begins 8 m before point 3, outside the City, and reach 2 to 3 (20.0 m) ends 8 m sooner. And
each bay of a grille (a `portcullis` prop) has its collider reach 32 units under the lowest
ground under it, as every solid's foot does (`things.rs` `props`), its model drawn where the
designer put it. Measured (`cargo test -p gm-tools land`): the 40 bays of the two grilles,
the lowest bed under each 0.25 units or more over its foot as drawn, each collider 32.18
units or more under that bed; none of the 1,374 check heights moves. On the built pair the
flood reaches no triangle outside the pair (50 within 12 m of the line, the south strip
before the grille, as before the crouch) and no shot leaves it at either rate. **For the
designer's next correction:** the weirs at control points 3 and 10 in `params.toml` (`weirs`)
and the reference's water; the bays' origins are unchanged. Rejected: moving the grilles off
the weirs (the brief: the grille's place is the plan's, and the water gates' move onto the
wall's line is the designer's correction already decided); a bay's collider down to the
lower bed alone (the weir would still stand under a grille drawn 55.75 units over that bed:
a wall a body sees through).

**The spawns in the gate's towers** (2026-12-25, package WG1; the architect's decision of
2026-12-24). Two of W5's spawns, at (-192, 48,000, 1,128) and (192, 48,000, 1,128), put a
body's box 16 units into the gate towers' north faces (the piece's local y 448): a body
spawned there is in a solid and does not move (TW2's F4), and the old check said it was on
reached ground. They are moved in the land's input, `entities.map.txt`, to the pad's second
row, local y 480 (world y 48,032), the one hand edit of the inputs since they were copied:
the check finds each body clear, resting 16 units lower on the pad, on reached ground. **For
the designer's next correction of `entities.map.txt`:** the two origins above.

**The waters walked out of** (2026-12-25, package WV1; the architect's answer 4 of
2026-12-25, after TW3, 2.3). A triangle is of a water's bed when its middle lies under the
level of a water whose outline holds it; the bed's triangles the flood reached and a body
stands on (none a solid stands over: a sill's, a pier's) are each walked out of with gm-core's
own movement, W held, no jump, no crouch, at 64 and at 20 ticks a second: along the fewest
steps over reached triangles, each open to a body that walks (standing, its feet 18 units
over the ground), to a dry triangle, steered a step and a half ahead; where there is no such
way or it fails, straight in 16 headings for 6 s (a body steps onto a sill and down beyond
it, which the steps of triangles do not see). It is out when it stands over a dry triangle of
the land it walks back from to where the flood began (flooded back from there with the same
steps, each asked from the far triangle into the near one: a kerb stepped over going in and
not coming out keeps the ground it encloses out of that land) and nothing stands between the
body and that triangle's middle. The dry triangles round a reached bed (six rings) that are
no floor are counted by water. A body that does not walk out is a fault, with its water, its
place and where it stood at its time. The pair (release): its river's 10,818 reached
triangles of bed, every one walked out at both rates, the longest way 35.9 m, the slowest
3.8 s; 13 bank triangles no floor, the South Bridge's abutments. A planted fault is found
(16: a kerb raised 1 m).

**The walk** (W5 9.1, a test of `gm-tools`): gm-core's own movement on the pair read back from
its files, steered at a point 4 m ahead along the roads' lines, from 13 m inside the West Pass
gate down to the fork, the North Road to the gate, through the gate piece and North Street to
the square and across it to the Bell Tower's north face, at 64 and 20 ticks a second:
4,254 m in 425.4 s (7 min 5 s) at both rates, the body at its full 320 u/s the whole way (its
slowest half second 314 and 315 u/s), never more than 0.9 m off the roads' lines, never in
anything, no drop between two ticks on the ground over 5 units. W5's 7 min 51 s is the walk
at 290 u/s; at 320, over this walk, it is 425.4 s: the land costs the walk nothing.

**The picture** (`gm-tools land picture DIR --out FILE.png [--scale M] [--tiles C0,C1,R0,R1]`,
`picture.rs`): a plan from the files alone, the ground in its kinds' colours lit by the
zones' one sun (`_sunlight_mangle`) as W5's reference picture is, the water where its level
stands over the ground, every solid but the unseen from above in its paints (a roof's planes
lit as the ground, the taller over the lower), the trees' crowns as dots, the pieces' bounds,
the spawns red, signs and posts yellow, goals white. The pair at 2 m a pixel, W5's window
(columns -8 to 6, rows -6 to 17), 1,920 by 3,072 pixels, in 2.3 s.

**The pin** (`assets/land/pair/pin.txt`, written by `gm-tools land build pair --pin`, never by
hand): the land's hash and each of its 1,485 files' length and FNV-1a 64.
`land build pair --check` and the generator's test rebuild the land and compare. Built twice
into two directories, every file is the same bytes (WL3 log 21). Like `disk.rs`'s pin, it
holds on the machines whose sine rounds as this one's (solids at a yaw, 2.2).

**What the pin rests on (2026-12-24, review RW1, F10; accepted by the architect as a known
condition).** The generator and `gm_land::make` call the platform's f64 `sin`, `cos`,
`sin_cos`, `atan2`, `atan` and `hypot` and round what they give to quarter units, so the
land's bytes, and with them the hash a zone tells its clients, are those of this C library
(glibc on x86-64, which picks a variant of some of them by the processor's features). The
pin holds on the machines that build the land today, this one and CI's (`land build pair
--check`); it need not hold on a Mac, on Windows or with another C library, and a pin that
moves there says so loudly. Nothing else of the machine is on the generator's path (no
hashed container, thread or clock), and the collider asks none of these functions
(`tests/exact.rs`; `tests/bits.rs` pins its answers from whole numbers alone). The cure
when it first bites: the `libm` crate's software functions for these calls.

**Measured** (the release build, Ryzen 9 9950X, load 15.3 from the other teams' builds at
21:45 on 2026-12-24; WL3 logs 18 to 21): the pair's build 2.0 s (1.8 s at load 4.7); 1,485
files, 5,094,670 bytes: the pair's 301 tiles 1,387,036 bytes packed (5,032,915 raw), the
bare land's 1,181 tiles 3,432,112 packed (14,873,514 raw), the manifest 54,458, the piece
221,064. 16,832 solids (2,695 drawn as themselves, 14,085 trunks, 52 colliders of props),
14,085 instances, 134 places. W5 2.12 estimated 1.0 to 1.5 MB for the pair and 3.5 MB for the
bare land: measured 1.39 and 3.43. The bare land is under the 4 MB at which the architect
asked what a coarser spacing would save; for the record, an 8 m grid there would hold a
quarter of the nodes, about 0.9 MB of its 3.4 (by the heights' share of the bytes, not
built), and needs what the grid does not have: `Ground` holds tiles of one spacing (it refuses
a mix), so two spacings must agree along their shared edge, the fine tile's every other
node on the coarse one's edge lying on the coarse edge's straight line between its nodes,
and the collider and the drawing must take the edge as the coarse one's.

**The City's places, blocked out (2026-12-27, package G8).** What the game needs to run in the
City is in the City's own tables (`entities.map.txt`, `landmarks.csv`; the outer posts in
`six/entities.map.txt`), its names in `en.toml`; a list of every place against what the tables
held is kept outside the repository ("The City's places", 2026-12-26). Now: **the tavern** is a
house of its own on the Great Square's west edge, 24 by 14 m, hollow, a door 4 m wide and 3.5 m
high facing the square, the goal `hire` inside and an area with the air `hall` (a door's band,
192); the plan's 84 by 60 m block, which stood on lane.04 with no door, is gone. **The forge**
(the plan's building) has its `gm_forge` 1.5 m off its south wall under the chimney's end, a
`gm_rack` beside it (no practice there: it lends nothing, START.md 3.3) and the smith's post
(`smith#2`). **The Arena's door** has a `gm_travel` to `arena` before its portcullis, the goal
`to:arena`, and four arrivals keyed `from:arena` facing out; the area before it is
`arena_gate`, and the City's `arena` area is `arena_ground` (the key `arena` is the Arena's
zone and its words). **The Great Market's grid** is 16 by 16 tiles 10 m apart (256: a full
zone's 200 bodies each with a stall and room over, half the 512 a land may have, a 6 m aisle
round every stall), its east column the play stack's sellers' (a table read by people, part 3).
**Rest places**: 22 groups of four spawns, each named (`city_square`, `city_north_gate`, ...;
the generator makes none for the City since), so that no point of a street or lane lies more
than 420 m from one, measured on the plan's sampled lines; every spawn faces the Bell Tower.
**Signposts**: a second post on the square, inside and outside each gate, East, South and West
Street at the ring, and the forks of East Street with lane.13 and of West Street with lane.11
(14 posts of 46 arms, and the Gardens a fifth arm on North Street's at the ring; a post holds
five). `market_quarter`'s box now holds the Great Market and the Storehouse; the City's green is
**The Common** (DECISIONS 2026-12-24, 18). Measured: `land
check` green on the pair (186 of 186 places) and the country (461 of 461); the four pins and
the counts of every build taken again (the pair 2,701 solids, 115 spawns, 51 signs, 5 goals,
20 areas, 115 props; the country 59 areas of 64, 125 signs, 34 goals, 262 spawns, 258 props).
In the build `pair` alone Quarry Hills' spawns are no rest places any more (a land that names
one names them all; the first build and the country name Quarry Hills' by the generator). The
tavern's door is 4 m and on one row of the land's cells: at 3 m the flood, which goes from
triangle to triangle, did not see through it. Rejected: the plan's tavern made hollow (an 84 m
hall, on a lane); a grid at 5 m (a stall within the block cannot be reached when its neighbours
stand); the City's rest places left to the generator (two, 1.5 km apart). The houses stay A:
B, decided, is a rule of the generator's (it reads the houses from `world-plan.json` and builds
one solid a part); its table is kept outside the repository for the coder.

**The tavern and the forge seen** (2026-12-27, package G8, after their first pictures at fifty
paces). The client shades a face by its normal alone, so the tavern's door showed the back wall's
inner face lit as the front and did not read as a door: the inside is lined dark (`bo_dark`,
0.25 m on the back and side walls' inner faces) and the door reads as an opening. The plan's forge
read as a long blank wall: an open lean-to on two posts against its south wall (14 by 7 m, roofed
at 4 m) shelters the hearth (3 by 2 m, 1 m high) and its chimney to 13 m, which takes the place of
the chimney on its ridge; the `gm_forge` stands before the hearth. Plain volumes in the forge's
colours (`landmarks.csv`); the pair's drawn solids 2,708.

**The City's views** (2026-12-27, package G8): `views.csv` (the City's tables, read by people), a
standard view of each place from a body's eye at about fifty paces (a signpost from fifteen
metres), each eye clear of every box with nothing between it and the place: C01 the tavern from
the Great Square, C02 the forge from its south side, C03 the Great Market from the way in, C04
the Arena's door from the ring lane, C05 the square's second post before the Bell Tower, C06
inside the East Gate (the build `country`; in `pair` and `first` the gate is shut boxes), C07
South Street at the ring. Each looked at once in the real client (headless and muted, 1920 by
1080, the build `country`; the pictures are kept outside the repository): each reads as what it
is with nothing but volumes, the market only once stalls stand (`--stalls 256` draws them on the
grid's 256 tiles; empty, it is an open paved square).

**Who stands in the City** (2026-12-27, package G8): `people.csv` (the City's tables, read by
people, not by the generator), a spot for each of the play stack's people (`scripts/dev/play.sh`):
the Fine Goods seller, the keeper, the quartermaster, the armourer and the weaponsmith on the
Great Market's east column, tiles 15,15 down to 15,11 (the way in from the Great Square by
lane.04 meets that column first), facing east as the grid's keepers do; the tavern's keeper (no
person of the play stack today) 2 m before the tavern's front beside its door, facing the
square; and the smith, whose post is in the places. Rows only: no new creature, and play.sh does
not read it yet (W6 8.2 puts the keeper, the quartermaster and the sellers on the valley's Green
at the switch-over and the Fine Goods seller in the City: these are the City's spots for a stack
that stands them there).

**The first build** (2026-12-25, package WV1): `gm-tools land build first` writes the pair
and Monastery Valley as one land, from the valley's inputs beside the pair's; section 16.

## 16. The first build: Monastery Valley beside the pair (2026-12-25, package WV1)

**What it is (the architect's decisions of 2026-12-25).** The country is one land in one frame
(3, 5), and it grows. Its first build is the pair's two zones and the third, Monastery Valley,
the starting valley around a monastery (study W10, its tables corrected by W13), joined to
Quarry Hills at the West Pass, which is open; the Narrows into Lake Country are shut, Lake
Country being bare land. `gm-tools land build first --out DIR` writes it: the pair from
`assets/land/pair/` exactly as `land build pair` reads and builds it, the valley from
`assets/land/valley/`. `land build pair` and its pin are untouched. As for the pair, the land
is not committed: the generator, its inputs and a pin are. Rejected: a land of the valley's
own (nobody could walk out of it); the pair's corrected tables in the same package (two
moving pins); the coarse navigation graph here (the navigation seat's).

**Decided on 2026-12-30 and not yet built: the start in the monastery, a ground with hills, a
forest (Josip's orders of that day; board cards TB-190 to TB-230, "Monastery 1" to "41").** Each
card that builds a line of this paragraph writes what it built, with its measure, where this
section has the thing today; until then the section below describes the land as it stands. The
record of the day, with the evidence by file and line, is `docs/world/monastery/`.

- **The start.** A new character arrives at the Yard's Gateway above the monastery's outer court
  (built 2026-12-31, TB-199, below; the outer court was the first word), and the whole training
  ground (the areas `gateway`, `yard`, `range` and `yard_ring`, their people and things) stands
  inside the monastery's wall. Their old site in the valley's heart is cleared; the street and
  the arch are kept as the Green's way in from the south unless the land's design says otherwise.
  `docs/START.md` 2 has the journey's beats on the land. **The land now differs from the owner's
  map by his own word**: `assets/land/pair/world-plan.json` still marks the start and the
  journey's first three badges in the heart, and that extracted file is not edited.
- **The wall is the start pocket.** It encloses 495 by 465 m and its outer court stands 78 m over
  the Green. No hill and no wood hides the monastery's tower from a view whose `must_show` asks
  for it (`assets/land/valley/views.csv`): the valley's way-finding stands on that tower.
- **Rolling ground** of 3 to 10 m on open natural ground, a rule of the valley's ground with a
  tag of its own. It is at nothing within a set distance of every way, water, level area, solid
  and placed thing: a way keeps its drawn profile, the stream its 98 levelled reaches, and the
  tables their heights. A way is given a new profile only where a hill is meant to carry it.
- **Named hills**, more than eight, of 20 to 60 m, by a table (a middle, a height, a radius), each
  with a reason to climb it. Slopes of 35 degrees or less where trees stand, under 45 degrees
  wherever a body walks, and no fold a body cannot leave. Since 2026-12-31 (the owner's word
  after the first look): nine strong hills of 55 to 110 m over their floors, one side of each
  walked, rock on the others (TB-198, below).
- **Built 2026-12-30 (board card TB-194): the rolling ground and nine named hills**, the rule of
  `land/valley/relief.rs` with `[relief]` in `params.toml` and the hills by `hills.csv` (a hill a
  row), by the designer's numbers and model (TB-193). Where it runs: after the hollow fill,
  before the decks and the mountains; its nodes are tagged `v_relief`, and the trees, the kinds
  and the strewn things read them as natural ground. It does not look ahead at the mountains,
  and the mountains' keep counts its nodes as another rule's: the mountains carve no face
  where it makes ground a body walks. A first version looked ahead (the mountains' moves kept)
  and read its nodes as natural. With the foothills, 34 walked nodes by the West Pass then
  differed by up to 1.4 m between the first build with and without the mountains
  (`nothing_a_body_walks_on_moves_with_the_mountains`), so both were dropped.
  - The rolling ground is `10 m x smoothstep(-0.30, 0.60, n)`, `n` the land's value noise
    (192 m, 3 octaves) read on a lattice turned 36.87 degrees.
  - Each hill is `h (1 - rho^2)^2` over an ellipse whose radius the noise bends by 18%.
  - Raise only. It is held by a bank in absolute height: 1 in 6.7 for the rolling ground and
    1 in 3.3 for the hills, rising from every node it keeps. The kept nodes are those another
    rule moved, 10 m round them, round solids and
    placed things, 40 m round the precinct's wall, 150 m round the ways out's barriers, 50 m
    inside the outline (the designer's 30 m; see TB-195 for why), 25 m round the Spring's shelf, the precinct's grounds, and ground
    steeper than 30 degrees.
  - The bank is met by a polynomial smooth minimum over 6 m. The raise is capped along the 32
    kept sight lines, and a slope guard runs last (35 degrees where a body walks today).
  - Every height is exact on every machine: integer noise, square roots, and slopes compared
    as tangents, never an arc tangent.
  - Measured on the first build of TB-194 (30 m kept inside the line): 204,451 nodes raised
    (327 ha), the most 44.1 m. The slope guard took 112 rounds, more than 1 m off 3,511 nodes. The hills stand 25.6 to 48.0 m over
    the lowest tenth of their raised footprints (Lookout Hill highest, its top 354.3 m).
  - Against the designer's model, on its own grid: the median raise 3.12 m against 3.15, the
    same most. The model's reconstruction of natural ground misses the generator's at 21,007
    of the valley's nodes, so it held 13,893 nodes down as moved that the generator holds
    natural. On the generator's own inputs the two agree to 1.01 m at most (818 nodes over a
    quarter metre). The model's foothills' smooth minimum, negative where there is no
    foothill, is clamped at nothing.
  - `land check` 0 faults on first, lake and country, its counts taken again (the strewn rocks
    of the slopes follow the slopes).
  - Rejected: running it before the hollow fill (every basin a pan); a fade or a slope gate in
    place of the bank (cliffs where they cut a raise of 40 m); the model's natural ground in
    the generator's place (the rule is "natural ground no other rule moved").
- **Built 2026-12-30 (board card TB-196): the training ground's terraces inside the wall**, the
  ground only. The areas, the people, the racks and the first spawns move in a later card,
  after the look, and the old site in the heart is not touched.
  - The Yard's terrace stands at 285.0 m and the rings' at 288.0 m, north of the outer court
    (the designer's site A: the heart's frame moved to (2954, 3431), not turned), with W5's
    banks. They are listed in `[levels] monastery` before the outer court, which now ends at
    y 3400 (it was 3420).
  - The church road leaves the court eastward and runs up east of the terraces, past the herb
    garden's west gate. The cloister's track becomes the Yard's street: through the Gateway
    into the Yard (1 in 5.6), through its north gap to the rings (1 in 3.7), and on to the
    cloister. It starts at the court's edge, as it did; the designer's first point lay 2 m
    from the court's well. The cart track needs nothing: it ends inside the court at 280.0.
  - Measured on the first build: each pad is level to the quarter unit and reached on foot
    from the fork, as the court is. Their banks' steepest cells are 30.7 and 32.6 degrees,
    beside the Yard's street (a floor is 45.6). Round the pads the cut is 8,000 m3 and the
    fill 13,800 m3, the moved roads with them (the designer's 7,774 and 11,421).
- **Built 2026-12-31 (board card TB-199): the training ground stands in the monastery.** Its
  frame is the heart's moved by (524, 1298) m to (2954, 3431) and not turned (`[frame]
  training`), so its local numbers keep their values; the two terraces above carry it.
  - The places (`entities.map.txt` and the people's tables): the eight first spawns at the
    Yard's Gateway, (2954, 3437), facing north into the Yard, 5 m over the outer court and 47
    m from its well; the four masters, the six dummies, the rack and the goals `arrival`,
    `yard`, `rack` and `range`, each a post 40 u or a goal 24 u over its terrace. The areas
    `gateway`, `yard`, `range` and `yard_ring` are listed before the monastery's, with its air
    (court, holy, the band 960). Their edges are whole units, so the Yard's box touches the
    range's and the Gateway's; in the heart they missed by half a unit. A teacher's ground
    takes no region round it (`docs/START.md` 5): the Spar Master's is the Yard, the range
    and the Gateway, each ring master's the rings.
  - The Arrival's three dummies and its goal stand (+12, -14) m from the design's places,
    towards the Gateway (the orchestrator's decision). The nearest dummy now stands 18.4 to
    23.2 m from every first spawn, inside the 25 m the client sees creatures at. In the heart
    it stood 36 to 42 m off, so the first lesson there pointed at nothing.
  - The solids (`boxes.csv`, `buildings.csv`): the Yard's 23 wall stretches, the Gateway's
    posts, the crouch course, the range's butt and the masters' shelter. Each foot stands 32 u
    under the lowest ground under it and each top over the ground at its middle, on the land
    as built; the butt, the crates and the shelter keep their models. The shelter stands on
    the bank between the terraces, where the ground rises 0.6 m across it, so its model's
    origin stands on the lowest ground under it.
  - The monastery's rule against the Leap (2026-12-31). Clips cover the Gateway's two posts
    and the shelter's roof to 9,900 u, and the moved S7's post to 9,500 u. A Leap stands a
    body on the range's butt (80 u: a bank, not capped), and a crouch-jump on the Yard's wall
    (48 u, as on the herb garden's). The crouch course is meant to be climbed. A scan with
    gm-core's mover from every 64 u of the site found nothing else of it stood on (the Leap,
    hasted, hopped and with a Blink; the Dash; the Bull Rush).
  - The court. S7 stood 1.8 m from the church road that TB-196 moved, inside its formation.
    The signposts' rule pushed it to (2948.86, 3402.42). Its arms read the moved road, and a
    third points to the Training Yard along the Yard's street. S2, by the old Gateway, points
    to the Green in place of the Yard (the design's page 7). The court's well (r6) is the
    rest place nearest to every point of the four areas, 25 to 177 m off; the next, r5, is
    448 m or more. A body that falls in the Yard gets up at the court.
  - The worn earth (`[yard]`) reads the training ground's rows. It wears the two terraces,
    with the rings' sand within 9 m of each ring, and the heart's Yard keeps plain packed
    earth. The trees' keep (8 m off the Yard's wall) refuses the monastery garden's one tree
    that stood in the range.
  - Until Monastery 11 (TB-200) clears the old site, the heart keeps doubles of the Yard's
    and the rings' terraces, the wall stretches, the posts, the crouch course, the butt and
    the shelter. They are named "(old site)" in `boxes.csv` and `buildings.csv`, and nothing
    reads them. The old site's dressing (330 rows), its banners, and its braziers' flames and
    lights stay there until Monastery 12 (TB-201) dresses the new site.
  - Measured: `land check` 0 faults on first, lake and country, its counts taken again (32
    solids, 4 clips, 3 models and an arm with its sign more; a tree fewer); the three pins
    taken again.
  - Rejected: the first spawns in the outer court (the nearest dummy 56 m off and 5 m
    higher); the shelter moved onto a terrace (into the rings' rails or the Yard's wall).
- **Built 2026-12-31 (board card TB-200): the old site cleared.** The heart is the Green's own
  ground again, as the design's page 7 has it.
  - Out: the Yard's and the rings' level pads (`[levels] heart_local`), so their ground is
    natural ground with the rolling ground on it; the old site's 33 rows of `boxes.csv` (the
    wall's 23 stretches, the Gateway's posts, the crouch course, the butt, the shelter), its 3
    of `buildings.csv` and its 330 of `dressing.csv` (the weeds at the walls' feet, the rack,
    the range's targets and rail, the rings' rails, the benches, the stores, the cart, the
    lamps, four braziers); in `entities.map.txt` the old Gateway's two banners and the four
    braziers' flames and lights; `[things.heart]`'s rows of them. The kinds keep no Yard and no
    rings in the heart: the old site is grass, the Green's south field.
  - Kept: the heart's street and the arch, the Green's way in from the south, with the
    street's profile as it stood on the pads (201.5 to 202.5 m). The road from the Narrows
    met the Yard's pad 3 m short of its end and took its 201.5 m there. It now ends at the
    street's level by its own profile (`road.eastN`, its last height 201.5 m, W8's 200).
    Without that it would have ended 1.5 m under the street. Its last 25 m lie 0.08 to 0.14 m
    lower than before (five of `check-heights.csv`'s rows). The ridge path leaves it where it
    did, on the same ground. S2 keeps its arms. S11, inside the Narrows' gateway, pointed to
    the Gateway and now points to the Green.
  - No solid, spawn, post, goal, area, flame or worn ground is left on the old site. No tree
    grows there. The strewn rocks take its open ground as they take any meadow (rock_small 891,
    boulders 156). The fixed points of the Gateway, the Yard and the rings are the
    training ground's in the monastery's wall (285.0, 285.0, 288.0 m).
  - Measured: `land check` 0 faults on first, lake and country, its counts taken again (32
    solids, 127 colliders of models, 330 placed things, 3 buildings and 2 props fewer); the
    three pins taken again.
  - Rejected: the old site's banners and braziers carried to the new Yard in this card (its
    dressing is Monastery 12's, TB-201); the street's profile laid on the natural ground (the
    design keeps it as it stood, and the road from the Narrows and the ridge path meet it).
- **Built 2026-12-31 (board card TB-201): the training ground dressed, the arrival framed.**
  - The first frame: the eight first spawns face yaw 48, north-east, and the Arrival's three
    dummies stand east of the Yard's street at local (5.5, 20), (10.5, 26) and (4.5, 28), each
    facing the spawns. The goal `arrival` stands 2 m before the middle one. The frame (75
    degrees high) holds the dummies on its left and the church with its tower free on its
    right: the tower 27 degrees inside the edge at 16:9 and 19 at 4:3, the dummies 17 and 9,
    from every first spawn, the action camera's eye 110 u behind. The nearest dummy stands 13
    to 17 m from every spawn and all three within 25 m, where the client draws creatures.
    Chosen by the orchestrator from three variants framed with the zone's people. The frame
    facing north could not hold the tower (68 degrees right of north).
  - The training ground's own dressing came from the old site with the frame's shift: the
    range's targets, rail, benches and arrows, the rack between its two stands, the rings'
    rails and benches, the stores, the trough and the straw, the weeds at the walls' feet,
    and four braziers at the Gateway and the north gap. Each foot sits on the land as built.
    Banners hang on the Gateway's posts, facing into the Yard.
  - The arrival's own framing: two braziers about the prior's place at local (8, 12) frame
    the church's bearing, the left fire just right of the body and the right one 36 degrees
    right. The monastery's stores came in by the Gateway: a cart with its sacks, barrels and
    crates. A wayside shrine of the valley's kind (stone, slate, a candle) stands just inside
    the Gateway, its niche to the arrivals, at the frame's right edge. Nothing tall stands on
    the church's or the tower's bearing, and no smoke rises there.
  - The worn earth (`[yard]`) gains a line from the dummies' ground to the rack's goal, the
    next lesson. From the arrival it runs under the church, and on it points at the church
    road beyond the Yard's east wall.
  - Against the Leap (the monastery's rule): unseen clips over the rack (88 u) and the
    shrine (74 u to its pillar's top) to 9,900 u. The haystacks stand 0.45 high (58.5 u). Nothing
    that stops a body is stacked (the cart's sacks have no collider). A scan with gm-core's mover from every 64 u of the site (both press sets) found
    no stand the dressing adds: the same surfaces as before it, the butt, the crouch course,
    and the barn's and the infirmary's roofs (capped by TB-242).
  - Measured: `land check` 0 faults on first, lake and country, the dressing's check among
    them; its counts taken again (324 placed things, 120 colliders of models and clips); the
    three pins taken again.
  - Rejected: the frames facing yaw 50 with the dummies before the rack (their nameplates
    sit on the church) and facing yaw 35 along the south wall (at 4:3 a nameplate covers the
    tower's top; the Yard's street and rings leave the frame). Also rejected: the fires across
    the prior's facing (the right one stood on the church's bearing, its smoke over it), and
    lantern posts (102 u, a thin top) in the arrival's framing.
- **What named the old site by a number follows the new one** (2026-12-31, board card TB-202;
  the land does not move, no pin changes).
  - Read from the land, so that they follow its next move: the land's pages of
    `scripts/check-web.sh` start at the valley's first `first` spawn (its places' table) and
    run 100 m north of it, up the Yard and through its north gap onto the rings' terrace, as
    they ran in the heart; the journey on land's part 30 (`journey-land.conf`) stands the
    character 140 u before the first of the Arrival's dummies by `before`; gm-bot's ignored
    tests on the first build (`church.rs`, the stroll on the Green) take the Gateway's first
    spawns from the land's places; the hub's test of a saved place takes the first spawn
    from `spawns.csv`.
  - The views table (read by people): V01 is the arrival from the first spawn and V02 the
    Yard from its north-west corner, both inside the monastery's wall; V06 no longer names
    the Yard's wall.
  - Unchanged on purpose: both walk loops (`walk-loop-valley.csv`, `six/walk-loop.csv`) run
    the heart's street through the old site, which TB-200 kept; gm-ai's test of a teacher's
    ground at the old site keeps the heart's boxes as they were; the pair's `world-plan.json`
    still holds the old Yard (`valley.heart.yard`), which nothing reads.
  - Measured on the first build (its pin as before): a newcomer bot's way from the Gateway to
    the altar is 503 m and to the Dungeon's door 873 m (1.3 km from the heart); the minds'
    ways from it to every place the journey names are at most 1.35 times the straight line
    (to the altar's goal; the bound is 1.5); the strollers from two first spawns keep out of
    the masters' sight.
  - Rejected: typing the new numbers in where the land's places give them.
- **Built 2026-12-31 (board card TB-216): the monastery's people posted.** Six persons who speak,
  as the porter does (`npc`, still, sight 0: nothing hurts them and nobody fights them), each in a
  look of the cast's (`docs/CONTENT.md` 3.2), posted in `entities.map.txt` with their reasons in
  `[people]` and the people's table:
  - Prior Dobrovit at the place TB-201 kept for him between the arrival's two braziers (training
    local 8, 12), 10 m from the first spawns' middle and facing it; his greeting welcomes and
    points at the dummies behind him. 5 m off the way from the spawns to the nearest dummy.
  - Brother Toma in the Yard (local -32, 70): 13 m north-east of the Sparring Master and off his
    front (the master faces east, his pupils come from the rack), 11 m beside the way from the
    rack to him, far out of the range's line; facing the Yard's middle.
  - Sveti Ćiril on the church's dais beside the altar, 3.5 m south of its axis (the church's local
    2536, -112), inside no clip, facing the Rite's place. The scene's own witness set stands on
    the north side, so he is apart from every mark; its eyes stand on his side and look north at
    the altar and the one who kneels, none of them past him to the stone. Seen whole from the
    nave and from the Rite's place (view V54); talked to from the dais west of him, out of the
    altar's reach (120 u) and in his (160).
  - Three of the brethren where a newcomer passes: the outer court (18 m east of its well, off the
    way from the Yard's Gateway to the gate and 9 m from the church road), before the church's
    west door (2.5 m out, 3.75 m north of its axis), and the cloister's garth before the letters
    of the east arcade, facing the slype. Three of the house's eight: enough that the precinct
    reads as lived in, few enough that none stands in a way.
  - Measured on the journey's stack (slot of the package, the first build of this commit's
    places): the first frame holds the prior between the braziers, right of the three dummies;
    brother Toma asked by `E` says his first question and the Attack landed on the Sparring
    Master lights Az in the cloister ("Az is lit in the cloister."); Sveti Ćiril says his hello;
    the Rite played at the altar with him standing beside it (the card, the scene with its bars
    and its eye, the banner). `land check` holds no creature's post (its places are spawns,
    signposts, signs and goals): the posts are proven on the stack.
  - Rejected: Toma between the dummies and the master (on the pupils' way, and in the master's
    front where his fights are); Sveti Ćiril before the altar (the Rite's marks), 2 m behind
    its stone (the candles and the chalice hid his small figure from the nave) and on its north
    side (the slab before the dais did, and the witnesses stand there); a brother at the court's
    well (its rest place's spawns are round it).
- **Built 2027-01-01 (board card TB-291): the house's eight brethren, each at his office.** Josip
  found the starting zone empty ("can we add ... some monks"): eleven people stood inside 23 ha and
  the three monks shared one line. The story's eight brethren (`docs/story/content/PEOPLE.md` 6)
  are posted as eight persons of their own (`docs/CONTENT.md` 3.5), the three monks of TB-216
  among them, moved to an office: in `entities.map.txt`, with their reasons in `[people]` and the
  people's table. Each z is where a body let down on the built land comes to rest, 16 u over it.
  - Brother Krševan at the writing room's door: the cloister's north walk, 1.25 m before the
    north range, between two piers (seen from the slype through the arcade); the garth's monk
    moved there. Moved 8.5 m east along the walk by TB-292 (below).
  - Brother Stjepan the cellarer at the stores: 4 m outside the west range, 10 m north of the
    slype, facing the way up from the rings. Moved into his cellar by TB-297 (below).
  - The gardener on the herb garden's walk between beds 5 and 6, 9 m north of its gate, seen over
    its wall from the church road; the cook at the fishpond's north-west corner, seen past the
    garden's south-west corner (moved into the cloister's kitchen by TB-297, below).
  - The sacristan in the choir, 1.5 m before the dais's steps and 3.5 m north of the axis, facing
    the altar: off the Rite's place, 4.5 m from its witnesses' nearest mark, north of every line
    from the nave to Sveti Ćiril. He stands; kneeling is TB-293's.
  - The infirmarian by the infirmary's porch, 4 m north of its door, facing the court and the
    gate (the court's monk moved there); the mason and the carpenter at the church's works, 5 and
    8 m south of the south aisle (the west door's monk moved there), where TB-290's builders' yard
    is to stand round them. Moved before the west front by TB-292 (below).
  - Kept clear: the journey's way (the Gateway to the gate, the church road, the nave's axis),
    every way's formation, the doors' gaps, the dummies. Only `land.gmlm` moves (the places, +163
    bytes); no tile, tree or count.
  - Rejected: a brother left in the court and at the west door beside the eight (the story has
    eight; the court keeps the porter and the infirmarian, and the guest hall's pilgrims are
    TB-292's); the sacristan south of the axis or on the dais.
- **Built 2027-01-01 (board card TB-292): people where a newcomer walks.** The tester of TB-291
  stood a newcomer at the walk's six eyes (the first spawn, the court, inside the gate, the
  church's door, the nave, the garth): the people named in those frames went from 3 to 1, since
  a name shows only within 28 m with the head in sight and the three monks had left the court,
  the church's door and the garth for offices outside those frames. Six persons of their own
  (`docs/CONTENT.md` 3.5) and three moves:
  - Three pilgrims: one in the outer court, 14 m west of its well and 15 m south-west of the
    signpost (out of the rest place's spawns), 21 m before the court's eye and 11 m off the way
    from the Gateway to the gate; one before the church's west door where TB-216's monk stood;
    one in the nave's first pew north of the axis (the church's local 448, 104), 6 m from a body
    just come in.
  - Three recruits of the king's host by the Yard's west wall beside its benches (training local
    -48, 52; -47, 44; -48, 36), watching the Sparring Master's bouts from behind him and off his
    front: 50 m from the Yard's street, the dummies and the way to them, the range's line and the
    rack, and out of the first frame. They stand 8 m apart: the client speaks to the first person
    within 5 m of the body, not the nearest (a client fault, told to its session), so no two
    people who speak stand within 6.5 m of each other.
  - The mason and the carpenter before the west front's south part (3203, 3580 and 3199, 3572),
    in sight from the church road's last 80 m and from the church's door, 12 and 18 m off the
    road's end and 14 m or more south of the apron's axis; south of the aisle the pad's bank hid
    them from the road.
  - Brother Krševan 8.5 m east along the north walk (3002.5, 3633.25), between the piers at x
    3000 and 3004: seen whole through the arcade, 24.4 m from a body entering the garth, inside
    that frame.
  - Only `land.gmlm` moves (the places); no tile, tree or count.
  - Rejected: the pilgrims at the guest hall's doors (outside every eye of the walk); the
    recruits on the rings' terrace (the masters' bouts) or by the rack (the journey's way).
- **Built 2027-01-01 (board cards TB-285, TB-286): the herb garden planted.** The owner, having
  played the start: the zone "feels empty, can we add some crops there". `dressing.csv` (483 rows
  more, at its end) plants six of the garden's eight beds with the first two crop models
  (`cabbage_row`, `herb_row`: CONTENT.md 14.6l), herbs and cabbages by turns from the south (beds
  1, 3, 5 herbs; 2, 4, 6 cabbages; 7 and 8 were kept for the crops of the card's second part).
  - A bed holds four rows along it, 2.5 and 0.83 m either side of its middle line, each of
    four-metre lengths end to end; rows by turns turned about (so a herb row's order runs the
    other way beside its neighbour). A row's foot is its bed's top (`boxes.csv` z1). First 449
    lengths, 81,809 triangles, from 2 m short of the east end; since the beds' steps (below) the
    whole bed.
  - **The beds' west ends lie under the slope.** The ground rises to the north-west across the
    garden, and at the west ends it stands over the beds' tops: by up to about 0.4 m on beds 1
    to 4 and 0.5 to 1.1 m on beds 5 to 8 (measured by a body set down on the land as built). A row
    there would stand in the ground, so each row began where the ground is at or under its bed's
    top along the whole row (the first 2 to 34 m of a row stayed bare, the north rows longest).
  - **The beds stepped down the slope** (the same day, TB-285's second part, the orchestrator's
    word: a bed a third bare reads as unfinished). Each bed is cut into lengths of 8 m from its
    west end; a length's top is the bed's own, or where the ground under it stands higher (at the
    bed's north edge, over the length and 2 m beyond its ends) 6 units over that ground;
    neighbouring lengths whose tops lie within 7 units of each other are one box at the higher,
    so no step is lower than 0.22 m. `boxes.csv`'s 8 beds become 26 boxes (`bed N (length K of
    M)`; the ground is as it was): the west ends rise 0.44 to 1.4 m in one to three steps, and
    all beds but bed 4 rise 0.13 to 0.6 m along the rest, where their north edges stood within
    6 units of their tops or over them. A body set down 0.6 m inside each bed's edges every 4 to 8 m, 240
    places, stands on the bed's top at every one. The rows run each bed's whole length, every
    four-metre length on one of its lengths at that length's top, and beds 7 and 8, the two
    beside the way, take herbs and cabbages too until their own crops are made: 704 lengths,
    128,128 triangles. The solids' counts (18 more) and the pins move; V12 sees the beds' west
    ends stepped up, whole, at its left, the pond, the church and its tower as before.
  - **Beds 7 and 8 their own crops** (the same day, with the models of CONTENT.md 14.6n). Bed 7:
    two rows of beans on poles, 1.75 m either side of its middle line, the whole bed (44 lengths).
    Bed 8, the one nearest the way: standing grain over its west 56 m (strips 2 m across, four
    side by side, 8 m end to end: 28), its east 32 m reaped, 29 stooks in three rows 3 m apart,
    and the scarecrow at the standing grain's east edge on the bed's middle line, facing the way
    (its post a clip). On the walks a barrow and a basket by the beans' east end and a basket
    between beds 2 and 3 (`detail`, their feet on the walks' ground). Beds 1 to 6 keep their
    rows (528 lengths). All of it stands on the beds' tops as stepped (each length of a row or a
    strip on one of a bed's lengths). The frame with all of it (as above, load 10 to 16): M05
    7.24 and 7.31 ms, M01 7.22 and 7.25, the middle of the way (M03) 7.93 and 8.04, M04 10.01
    and 10.10: 0.1 ms or less at every eye, the median at most 0.2 ms more (M05).
  - **The grain and the scarecrow remade** (2027-01-02, board card TB-329; CONTENT.md 14.6s): the
    standing grain in tufts of stalks and ears 0.65 to 0.85 m over its bed, the scarecrow with a
    coat and arms. Its post is a thin top a Leap stands a body on: `boxes.csv` caps it with a clip
    from the post's top to 704 units over its foot (TB-242's rule; the church's clips' reach).
  - **The way sees it.** The tester's measure of a newcomer's round inside the wall (TB-284's
    `empty.py`, 928 m; nothing placed and nobody within 30 m): 33.5% and a longest stretch of
    189 m on `main` (the court to the church), 25.0% and 121 m with the garden whole (the church
    to the cloister; the court to the church keeps 110 m empty beyond the garden, the orchard's
    to fill, TB-287). From the church road at the garden's west gate and from the round's cut
    across its north-west corner the rows show over the low wall.
  - 32 reeds (`detail`) in the fishpond's margins, 1.2 to 1.9 m in from its edge on the wading
    shelf, their feet 0.5 m under the water, in nine clumps; two hives (`detail`) between the
    garden's south wall and bed 1, their entrances to the beds.
  - `land check` on the first build, the lake and the country: none of the 5,962 things of the
    dressing at fault (inside a solid, on a way, in the water or inside another thing); the
    counts and the first, lake and country pins move, the pair's not. V12 keeps the beds, the
    pond, the church and its tower, and now shows the rows.
  - The frame (the integrated GPU, 1920x1080, 600 frames turning, the lower 99th of two passes,
    main's land and this one in turn, load 3 to 12): at V12's eye (TB-284's M05) 7.54 and 7.25
    ms, at the first spawn facing east (M01) 7.37 and 7.15, from the church's door (M04) 10.11
    and 10.18: inside the noise; the median 0.1 ms more at M05 and M01. V12's frame draws 483
    more instances and 90,033 more triangles (838,537 to 928,570).
  - Rejected: a rule for crop rows (the strewn rules do not run on the monastery's level areas
    and keep 3 m off every solid, a bed among them); rows across the beds (four times the
    lengths for the same ground); planting the buried west ends over the ground (the plants would
    float where the ground falls away).
- **Built 2027-01-02 (board card TB-297, its first room): the cloister's south range a kitchen
  and a refectory, and a door from the court's side.** Josip, having played the start: "all
  buildings inside it should be able to be entered". Only the church could be, and the tester of
  TB-278 found no way into the cloister from outside (its east and south walls blank; the slype
  opens west, off the way up from the rings). The four ranges stood in the cloister's piece as
  closed boxes; the south one is now three rooms inside the same piece, on its level pad, its
  bounds, origin and roof as they were (`cloister.csv`, local units; walls 1 m thick, the roof's
  flat underside the ceiling at 8 m, oak tie beams under it every 8 m):
  - **The way in from the court's side**: the screens passage (x -640..-512, 4 m wide) through
    the range from a door in its south wall (3 by 4 m, land 2980.5 to 2983.5 m, y 3584) to a
    door onto the south walk's west end, the garth beyond. The door has a dressed frame 0.75 m
    proud of the wall, a gabled hood and a lantern each side: it is seen from the Yard's street
    where it leaves the rings for the cloister and from the court's side of the pad. The slype
    is as it was. S7 in the court has a fifth arm, the last its post holds: "Cloister", along
    the Yard's street as the Yard's arm (the street ends at the slype, the door 30 m east of it).
    G18's "its path leaves 8 m from the post" rejected this arm; the Yard's arm along the same
    street has stood since TB-199, so the reason no longer holds.
  - **The kitchen** (x -928..-656): a hearth 4 m wide on the west wall with coals, logs and a
    fire (a flame of 1.4 and a light of 240, as the smithy's forge), its sooted back, cheeks and
    breast, and a chimney up through the roof 2.5 m over its ridge, so the kitchen shows from
    outside; a work table with pots, bread and cheese, barrels, a bucket, sacks, a lamp; a window
    south; a door into the passage.
  - **The refectory** (x -496..928, 44.5 by 8 m): two rows of tables along the long walls with
    their benches on the walls' side (21 tables and benches, the north row open before the door
    from the walk, the aisle 4.1 m), the high table across the east end on a dais of 0.4 m under
    an east window, bread, cheese and pots on every group of tables, five windows south, ten wall
    lamps; an arch 4 m wide from the passage and a door from the walk in the bay between the piers
    at x -256 and -128. Light: the fourteen lamps and the fire (light 200 to 240) and the sky
    through the six windows and the doors.
  - The windows' sills are 3 m up, in a Leap's reach: clip rows fill them through the wall, as
    the church's are, and one caps the door's hood to the piece's top (no body stands on the
    monastery's roofs, TB-242). A body walks in at the south door, through the passage onto the
    walk and the garth, into the refectory from the walk, down its aisle and back, into the
    kitchen and out at the south door (gm-core's mover at 64 and 20 ticks a second, never held,
    never in anything), and of 1,914 drops over the piece 1,904 stand on its floor and go off it
    (the rest come to rest on a table, a bench, the hearth or the dais; with the west range, 2,091 of 2,101).
  - Two named places, `kitchen` and `refectory` (`place.*` words), each a `gm_area` before the
    cloister's with the church's air (`hall`, the band 96 units, under half the rooms' 256), its
    fog and the holy music: the corner names the room a body walks into.
  - Nobody moved: the cook stays at the fishpond (TB-291), the cellarer outside the west range
    until his cellar is built.
  - Bytes: the cloister's `.bsp` and `.lit` from 206,332 and 228,296 to 325,892 and 280,280
    (434,628 to 606,172); `land.gmlm` 88,188 to 88,257. Four models the valley did not place
    before are fetched with it: `table`, and the detail `pots`, `bread_basket` and `cheese`
    (212,549 bytes on a desktop; a phone, which leaves detail out, 42,829). The pins of the first
    build, the lake and the country move (the places and the cloister's map); the pair's not;
    no tile, tree or solid moved. `areas` +2, `signs` and `props` +1 each.
  - Rejected: an arch through the range into the garth (it would cut the refectory in two; the
    screens passage between the kitchen and the hall is where a refectory's outer door is); a
    door from outside straight into the refectory (the passage keeps the way to the garth clear
    of its tables); benches on both sides of the tables (the aisle to 2.7 m, for a house of eight);
    a lower ceiling (the roof's underside is the room's at no cost; the beams give it scale).
- **Built 2027-01-02 (board card TB-297, its second room): the west range the cellar and the
  storeroom, brother Stjepan in his cellar.** The west range stood as two closed boxes either
  side of the slype ("the stores"). Both are rooms now, in the cloister's piece as the south
  range's (`cloister.csv`; walls 1 m thick, the roof's flat underside the ceiling at 7 m):
  - **The cellar**, north of the slype (x -928..-672, y 96..608, 8 by 16 m): its door from the
    slype (3 by 4 m), two windows west over the track to the slype; the casks along the west
    wall in three stacks of nine, crates and sacks along the north wall, a table of cheeses and
    one of jugs on the east wall, three lamps.
  - **The storeroom**, south of it across the slype (x -928..-672, y -640..-96): its door from the
    slype facing the cellar's, a back door into the kitchen (2 by 3.5 m, through the south
    range's north wall), two windows west; grain sacks and crates along the west wall, salt and
    flour barrels, crates and a table of the kitchen's stores on the east wall, two lamps. From
    the kitchen's back door a body looks through the storeroom and across the slype into the
    cellar.
  - Brother Stjepan the cellarer stands in his cellar (the piece's local -784, 288; land 2975.5,
    3625), facing its door: seen through it from the slype, 9 m. TB-291 stood him 4 m outside the
    range; his post's z is a body's rest on the cellar's floor and 16 units, as every post's.
  - Clip rows fill the four windows through the wall (a Leap reaches their sills). Two named
    places, `cellar` and `storeroom`, as the kitchen's. The walk: in by the slype, through the
    cellar's door to its north end and back, across into the storeroom, down it through the
    kitchen's back door and back, out by the slype (64 and 20 ticks a second, never held).
  - Bytes: the cloister's `.bsp` and `.lit` from 325,892 and 280,280 to 408,964 and 303,272 (606,172 to 712,236); no model
    new to the valley (the casks, crates and sacks are the land's, the table and the cheese the
    refectory's). `areas` +2; the pins of the first build, the lake and the country move.
  - Rejected: one cellar of both parts (the slype between them is the way in from the west and
    stays open); a door from the cellar onto the west walk (the cellar would be a way round the
    slype).
- **Built 2027-01-02 (board card TB-297): the cook in his kitchen, a carter at table.** The
  tester of the first room: "both rooms are empty. Nobody eats, nobody cooks, so the finest room
  of the house is the emptiest."
  - The cook stands in the kitchen, 1 m south of its work table (the piece's local -770, -872;
    land 2976.94, 3588.75), facing the door from the screens passage with the floor clear
    between them: 4 m from a body that comes in by it. TB-291 stood him at the fishpond. His
    hello is a kitchen's now ("The fire is never let out. No meat in Lent: ...").
  - A guest at table: `carter` (a person as the pilgrims are, docs/CONTENT.md 3.5), at the aisle's
    side of the south row's table nearest the refectory's door from the walk (local -218, -844;
    land 2993.19, 3589.63), facing that door, 5.4 m from a body coming in by it; he brought the
    house its salt (the storeroom's). He stands: a person who sits at a table is the minds'
    (only a sparring master and a companion sit), not the land's.
  - The kitchen's corners beside the hearth are closed: the fireplace's cheeks and its breast
    run to the south and north walls, and the two barrels that stood in those corners stand by
    the back door. (The tester: walked into the corner between the barrel, the cheek and the
    wall, the camera had no room and the frame was the body's own back.)
  - No two people who speak stand within 6.5 m: the cook and the carter are 17 m apart,
    Stjepan 36 m from the cook.
  - **Moved the same day (the other session's TB-295 and TB-346): the cook's post and his
    passage stop.** The walkers' rule (a walker never comes to a stand between two solids under
    120 u apart, furniture a body cannot step over counts, nor within 48 u of a door's mouth)
    asks it of every stop of a round. His post lay in the 83 u gap between the work table (26 u
    high: a wall to a body) and the south wall, and a body there shut it; it is the kitchen's
    south-east corner now (local -688, -904; land 2978.5, 3587.75), facing the table and the
    hearth (135 degrees), the way by the door and round the table open. His stop in the screens
    passage is 1 m west of its middle line (land 95392, 114840 u), where a player walking up
    the middle was held by him; the middle and 80 u on the east side stay free. The points are
    the other session's, by its rule; the carter is 14.7 m from him. The kitchen's two sacks
    (which stop nobody) stood on that corner and by his way to the door: they lie 1.5 m west
    along the south wall (local -736, -906 and -762, -900), 48 u from his post.
- **Built 2027-01-02 (board card TB-297, its fourth room): the chapter house.** The east range
  ("chapter house, dormitory over") stood as one closed box. Its middle is the chapter house now,
  one storey (the dormitory over it is not built), in the cloister's piece as the other rooms
  (`cloister.csv`; the roof's flat underside the ceiling at 7 m):
  - x 672..928, y -160..288 (8 by 14 m): its door from the east walk (3 by 4 m, a dressed frame)
    in the bay between the piers at y 0 and 128, whose garth faces carry Dobro and Glagolje, and
    an opening each side of it onto the walk (2 by 2 m, sills 2 m up: the walk hears the
    chapter, a way between two insides, left open). Two windows east (clip-filled).
  - Ten benches round its walls; the prior's seat against the east wall facing the door: a
    stone seat on a step with its back and arms and a red cloth hung behind it (brushes of the
    table, as the church's dais); four lamps.
  - The range's ends north and south of it stay closed masonry (the parlour, the warming room
    and the day stair are not built); the card names the chapter house alone.
  - A named place, `chapter_house`, as the kitchen's. The walk: from the garth across the east
    walk, in at the door, round the floor before the benches and the seat, and out.
  - Bytes: the cloister's `.bsp` and `.lit` from 710,696 to 765,216 (446,164 and 319,052); no model new to the valley.
    `areas` +1; the pins of the first build, the lake and the country move.
  - Rejected: the chapter house the range's whole length (38 m of benches read as a hall, not a
    chapter); its door on the axis of the pier at y 0 (the pier hid it from the garth).
- **Built 2027-01-02 (board card TB-297, its third room): the writing room and the library.**
  The north range ("scriptorium and library") stood as one closed box. Two rooms now, in the
  cloister's piece as the others (`cloister.csv`; the roof's flat underside the ceiling at 7 m),
  furnished with four models made for them (docs/CONTENT.md 14.6r):
  - **The writing room** (x -320..448, 24 by 8 m): its door from the north walk (3 by 4 m, a
    dressed frame) in the bay between the piers at x 0 and 128, behind brother Krševan's post:
    he stays at it in the walk, where a body entering the garth sees and names him (and, with
    the people who turn on `main`, turns to one who speaks to him). Four writing desks under its
    four north windows, the writers facing the light, a lectern in the middle with its book to
    the door, a table of books, seven bookcases on its west wall and either side of the door, six
    lamps. It is his room: the corner names it "Writing Room", and its line says so.
  - **The library** (x 464..928) beyond a door in its east wall: twenty bookcases along its north
    and south walls, a reading table with books, a lectern by its door, two windows north and
    one east, three lamps.
  - The range west of the writing room stays closed masonry.
  - Clip rows fill the seven windows (sills 3 m up). Two named places, `writing_room` and
    `library`. The walk: from the garth past Krševan's post, in at the door, round the lectern
    and the table, into the library and down it between its presses, and out (64 and 20 ticks a
    second, never held); of 2,405 drops on the piece 2,381 stand and go off it.
  - Bytes: the cloister's `.bsp` and `.lit` from 765,216 to 841,840 (500,072 and 341,768); the
    four models, fetched with the valley, 44,403 bytes on a desktop and 40,175 on a phone (which
    leaves `books` out). `areas` +2; the first, lake and country pins move.
  - Rejected: the writing room the range's whole length (58 m); desks facing the door (the
    writers would have their backs to the light); the bookcases over the windows (the presses
    are 2.2 m, the sills 3 m).
- **Built 2027-01-02 (board card TB-298): the porter's lodge a room, the valley's fourth
  piece.** The lodge inside the gate (W10 5.9's 8 by 5 m, a closed model on a solid box with
  its door painted on: a body stopped at it) is a piece of its own, `porter_lodge.csv`, written
  from the smithy's table and placed as the other three (2.2):
  - **Its place.** The model's footprint to the unit (land 2894 to 2902 by 3331.19 to 3336.19
    m: its back a hand from the precinct wall, its east gable 1 m from the gate's west tower),
    because the court's dressing stands against its north and west walls. Its bounds are the
    land's 4 m grid round that, x 2892..2904, y 3328..3340 m (origin 92544, 106496, 8960; local
    x 0..384, y 0..384, z -128..256): they take in the precinct wall's foot and 1.4 m of the
    gate's forecourt outside it, whose floor is the piece's grass (`meadow`) at the court's
    280.0 m; the wall, the tower and their caps are the land's and stand over it as before.
  - **Its room** (6.75 by 3.75 m inside, walls 0.6 m of plaster over a stone course, the roof's
    flat underside the ceiling at 3 m): the door where the model's is (1.75 by 2.5 m, the end
    nearer the gate, a timber frame, a threshold stone, its leaf of boards standing open
    inside), a window west of it over the table and one in the east gable over the bed, open
    shutters. A hearth on the west gable under the model's chimney (a flame of 1.0 and a
    light of 200), its cheeks to the south wall and its hood to the ceiling; a table under the
    window with bread, cheese and the gate's book, a bench, a wall lamp over the table (200
    and 160 with the fire); the bed under the east window, 22 units high so that a body walks
    round it and not onto it, the gate's chest in the corner beyond the hearth's north cheek, a
    water barrel at the bed's foot, a bucket. (The tester of the first tip: the chest at the
    bed's foot lay in the door's line, 18 units high, and every body walking in stepped up onto
    it; the barrel's 29 units are a block, not a step.) Eaves and barge boards of the round
    tiles, the model's red-brown trim.
  - The walk: from the court in at the door, past the bench's end and the chest, along the
    south wall to the hearth and out (64 and 20 ticks a second, never held); 72 of 72 drops on
    it stand and go off. The roof is clip-capped from its eaves (TB-242), the windows too.
  - Bytes: `porter_lodge.bsp` 84,880 and `.lit` 18,968 (with the barge boards; 78,448 and 16,508 without). One model new to the valley, the
    `bedroll` on the bed (27,411 bytes on a desktop; detail: a phone leaves it out and sees the
    mattress); the leaf and the mattress are the table's boards (the pair's `door` model would
    be 53,965 bytes on every device for one leaf).
  - **On the land** (the same day): its name in the pieces' lists (`piece_places`, the tests,
    `map check`), the lodge's row of `buildings.csv` and its three boxes (walls, roof, the roof's
    clip) gone. Its pad, `[levels] monastery` `porter_lodge`, is its bounds' rect at the court's
    280.0 m, after the court's: the court's pad ends at x 2896 and the lodge's west gable stands
    at 2894. It moves the ground only there: the nine cells under the bounds are holes (the
    piece's floor), the heights of the strip x 2888 to 2896 m along them are the pad's and its
    bank's, one cell north of it (2892 to 2896 by 3340 to 3344 m) wears the court's rough grass.
    No tree, strewn thing or solid moved. The tiles: the lodge's (c11_r13) and its south
    neighbour's shared edge; seven more are written again because the models after
    `porter_lodge` in the land's list move down one (the lodge's model is placed nowhere now and
    leaves the list; it stays in the scenery table).
  - A named place, `porter_lodge` ("Porter's Lodge"), a `gm_area` of the room before the
    monastery's with the church's air (`hall`, the band 48 units, under half the room's 120).
  - The porter stands at his door, just east of it outside (the piece's local 312, 292; land
    2901.75, 3337.13 m), facing the gate's mouth: seen from the gate, 8.4 m from its axis and off
    its gravel, 3.3 m east of the court's bench. G18 stood him 6 m off the lodge.
  - Counts: `pieces` +1 (first 5, lake and country 8), `areas` +1, `solids` and `unseen` -1 each,
    `porter_lodge` out of the instances; the pins of the first build, the lake and the country
    move, the pair's not. `land.gmlm` 88,409 to 88,488 bytes; the land's download grows by the
    piece's 103,848 bytes and the bedroll's 27,411 on a desktop.
  - Rejected: moving the piece inside the court's pad (x from 2896 m: the lodge 2 m narrower,
    its west gable off the court's firewood); the lodge 1.3 m north so that the bounds miss the
    precinct wall (its north wall would stand on the court's bench and barrel); the back wall
    against the bounds' edge (a slot of 1.4 m behind it a body walks into and out of).
  - **Eleven tiles, no more (the same day, the merged run's web check).** Every tile a piece's
    map names is a layer of that piece's own texture array (256 a side with its levels, about
    350 KB a layer where the adapter takes no compressed tiles), and the WebGL2 build passes
    each layer's upload through the page's memory, where the WebGPU build does not. The
    lodge's seventeen took the browser's land page at the Gateway from 62,259,200 to
    68,419,584 bytes of wasm memory, over `[web] max_wasm_memory_bytes` (67,108,864); the
    house's fields, the orchard's track and the seated guests moved it by under 0.1 MB. So the
    lodge gave up six: the hearth, its cheeks and hood wear the walls' `stone_wall` (the fire's
    flame, light and logs stay; no `soot_stone`, no `coals`), the threshold the floor's
    `paving`, the leaf and the chest's lid the frame's `wood_dark` (no `wood_plank`), the
    chest's band the roof's `roof_slate` (no `metal_iron`), the mattress the walls'
    `plaster_warm` (no `cloth_cream`). Eleven layers; the page measured 66.1 to 66.5 MB (10 to
    15 pages of 64 KB under the line, five pages the noise of one tree from run to run). Each
    further layer of a piece within the Gateway's reach costs about five pages, whether or not
    another piece wears the same tile (each piece has an array of its own), and no piece has
    fewer than six (`skip`, `clip`, `trigger`, `sky_day` and its tiles): another room the page
    builds as the lodge's would take it over the line again (measured here only for the lodge).
  - **Its door admits the minds (the same day, the other session's finding on TB-342).** The
    minds' grid stands its nodes on cell centres (land x and y 16 mod 32) and sweeps a 32 u
    body from centre to centre; the doorway was clear only from the west jamb (local x 234) to
    the open leaf's edge (284), which holds no centre's span, so no companion could walk in.
    The leaf stands open behind the east jamb (x 290..296) and the doorway is clear from 234
    to 290: `gm-tools land nav` finds a way from the court point (92806, 106796) to the room
    point (92786, 106634), where it found no node inside. The rule for every room: a door's
    clear opening holds a 32 u span centred on 16 mod 32 (64 u clear always does).
- **Built 2027-01-02 (with board card TB-298): two guests seated**, now that a post may sit
  (`"pose" "sit"`, TB-339): each block's origin over a bench's seat, the zone sets him on it.
  - The pilgrim (the elder's man) on the bench south of the court's well (TB-290's; land 2948.5,
    3381.5 m), facing the Gateway (82.5 degrees): a newcomer coming out of it sees a man sitting
    by the well, where the testers twice found the view neat but empty. He stood 14 m west of
    the well. The well's rest spawns (r6) are 6 m off, the nearest speaker 63 m.
  - The old soldier on the nave's first north pew (church.csv local 384, 96; land 3228, 3597
    m), facing the altar; he stood in the row behind it. The widow is 14.5 m from him.
  - Rejected: the carter at the refectory's table and a writer at a desk seated (the pose reads
    as a man on a bench with open ground before him, not at a table).
  - **Moved 2027-01-02 (board card TB-343): the pilgrim and his bench to the Gateway.** By the
    well he sat 42 m from the Yard's Gateway's mouth (2954, 3423 m), behind the signpost on
    the mouth's line, where no name shows (28 m): the first view of the court still read empty.
    His bench now stands 14 m before the mouth, west of the Yard's street on the bank below the
    Yard (land 2945, 3412 m, its foot 9011 u), 26 degrees right of the mouth's line through the
    signpost, and he sits on it facing the mouth (51 degrees). The well keeps its south-east
    bench. The nearest speaker is 30 m off, the well's rest spawns 19 m; nothing stands within
    6.5 m before him. Rejected: a second guest (a person row, its words and the content's
    bundle, for the same view); a bench east of the street (45 degrees off the mouth's line, at
    the frame's edge).
- **Built 2027-01-02 (board card TB-299): the masters' shelter a room, the valley's fifth
  piece.** The shelter between the Yard's north wall and the west ring (TB-199's 6 by 4 m, the
  quarry's model `quarry_shelter` on a solid box: a body stopped at it) is a piece of its own,
  `masters_shelter.csv`, written as the lodge's:
  - **Its place.** The model's footprint to the unit (land 2916 to 2922 by 3520.81 to 3524.81
    m, its door on the rings' side where the model's is, at x 2920.3 m), its bounds the land's
    4 m grid round it, x 2912..2924, y 3520..3528 m (origin 93184, 112640, 9162; local x 0..384,
    y 0..256, z -128..768: its roof's clip reaches the monastery's 9,900 u). Its floor is
    286.3125 m, the height the ground had at the bounds' south edge, 0.56 m under the model's
    floor; its eaves and ridge stand where the model's stood (9,263 and 9,302 u), so its
    outline from the rings and the Yard is the model's.
  - **Its room** (5.25 by 3.25 m inside, walls of dark boards on a field-stone footing, under
    thatch, the roof's flat underside the ceiling at 3.15 m): the door 1.75 by 2.5 m in a
    light timber frame, a barred window in each gable. The masters' table under the west
    window with bread and cheese, a bench at it and one along the south wall facing the door,
    the practice weapons (`weapon_stand`) west of the door, a brazier in the south-east corner
    under the east window (a flame of 0.8 and a light of 200), a wall lamp over the weapons
    (160). Every model of it is one the valley places already.
  - The tester's cure (the same day): the brazier stood in the door's line and beside the south
    bench, so a body walking in at the door's middle met its corner and one walking along the
    bench stepped into its fire. The table stands against the north wall west of the door with
    a bench before it, the south bench in the south-west, the brazier in the south-east corner
    47 units from the bench's end, the weapons against the east gable beside it: the door's
    line (local x 250 to 282) runs clear to the south wall.
  - The walk: from the rings' side in at the door, down the door's line to the south wall and
    out (64 and 20 ticks a second, never held); 43 of 43 drops stand and go off. The roof is
    clip-capped from its eaves, the windows too.
  - Bytes: `masters_shelter.bsp` 58,236 and `.lit` 10,544.
  - **Eight tiles** (the same day, as the porter's lodge's eleven: every tile a piece's map names
    is a layer of its own texture array, which the WebGL2 build holds in the page's memory):
    the floor, the sill, the door's frame and the windows' bars wear the walls' `wood_dark` (no
    `wood_plank`, no `metal_iron`); with `meadow`, `stone_rough` and `thatch` it names three of
    its own beside the five every piece has (`skip`, `clip`, `trigger`, the sky's).
  - **On the land** (the same day): its name in the pieces' lists, the model's row of
    `buildings.csv` and its three boxes (walls, roof, the roof's clip) gone. Its pad,
    `[levels] monastery` `masters_shelter`, is its bounds' rect at 286.3125 m, after the
    Yard's and the rings' pads: it stands on the bank between them, whose last level rows of
    nodes are 4 m outside the bounds (the Yard's at y 3516, 285.0 m; the rings' at y 3532,
    288.0 m), and a pad after them keeps both for any level from 285.33 to 287.0 m (the banks'
    fill of 1 in 2 and cut of 1 in 1.5 over those 4 m). Its level is the height the bounds'
    south edge had (the Yard's cut, 9,161.75 units), so the cell of the Yard's north wall
    moves a quarter unit at its north corners and nothing else of the Yard does. The twelve
    nodes of the bounds alone move (read from the built land's tiles): the south row a
    quarter unit, the middle 0.31 to 0.63 m down, the north row 1.16 m down, so the rings'
    south lip, 3528 to 3532 m (outside the west ring's rail, which begins at 3534.06), is a
    bank of 1.69 m over 4 m (23 degrees) from the shelter's door up to the rings' level, where
    it rose 0.52 m. No node outside the bounds, no tree, strewn thing or solid moved; one tile
    (c11_r13) and `land.gmlm` are written again. The trial's goal (3538 m), the three
    masters' posts (3545 m, where each also rests on his knee between bouts and after
    yielding), the Sparring Master's post in the Yard, the rails and the way through the
    Yard's north gap are as they were. The masters' stores (two barrels by the east wall,
    inside the bounds) stand on the pad, 7 and 14 units lower than on the bank.
  - A named place, `masters_shelter` ("Masters' Shelter"), a `gm_area` of the room before the
    monastery's with the lodge's air.
  - Rejected: the floor on the rings' level with a step down to the Yard's side (any level
    over 287.0 m raises the Yard's last row of nodes), the piece moved off the model's place
    (no need: the pad holds both terraces where it is), a pad before the terraces' (their
    banks then cut the bounds' south row to 286.31 m and fill the north row to 287.48 m: no
    level holds the whole rect).
  - Rejected: the rack of the Yard (`rack_long`, 180 units: longer than the room is deep);
    the walls of `wood_plank` (light boards, a new box beside the model's dark ones).
  - **A clip over the brazier and the weapons (the same day, the infirmary's tester).** A jump
    from the floor by the brazier landed a body on it, in its fire, and from there on the
    weapon stand. A clip box stands over both from their tops (36 units) to the ceiling, x 284
    to 308 over their colliders (284 to 311), 2 units clear of the door's line (250 to 282): a
    body walking the line that touches a box is held (the walk test held it at 282). `clip` is
    one of the tiles every piece has, so no layer more. `masters_shelter.bsp` 59,212 bytes,
    the `.lit` as it was.
- **Built 2027-01-02 (board card TB-301): the infirmary a ward, the valley's sixth piece.** The
  infirmary on the court's west side (W10 5.9's 40 by 14 m, the model `infirmary` at 3 on a
  solid box, its door painted on) is a piece of its own, `infirmary.csv`, written by a script
  kept outside the repository from the model's footprint:
  - **Its place.** The model's footprint (land 2865 to 2879 by 3370 to 3410 m), its bounds the
    land's 4 m grid round it, x 2864..2880, y 3368..3412 m (origin 91648, 107776, 8960; local x
    0..512, y 0..1408, z -128..640), its floor at the court's 280.0 m.
  - **Its ward** (12.5 by 38.5 m inside, the roof's flat underside the ceiling at 6.25 m):
    plaster over a stone plinth, two rows of windows on both long sides as the model's (eight
    below, seven above), the door 2 by 3 m in the middle of the east side under a little slate
    hood, six buttresses. Sixteen beds with their heads to the long walls (22 units high, a body
    walks round them), two hearths on the west wall under the model's two chimneys, the
    infirmarian's table of pots and herbs with a bench on the ward's axis, four wall lamps, a
    water barrel. Every model of it is one the valley places already.
  - **Its door** is 64 units clear (local y 672 to 736), so that it holds two cells of the minds'
    grid (land y 16 mod 32): a companion can walk in (COORD's rule of 2027-01-02, after the
    porter's lodge's door held none).
  - The walk: from the court in at the door, along the axis past the table to the north end and
    out (64 and 20 ticks a second, never held); 437 of 437 drops stand and go off. The roof is
    clip-capped from the door's hood to the model's 9,550 u, the window bands too.
  - Bytes: `infirmary.bsp` 168,996 and `.lit` 105,260: more than the card's 40 to 150 KB, the
    ward being the valley's second largest room after the church.
  - **Eleven tiles** (the same day, as the porter's lodge's): the hearths, their cheeks and hoods
    wear the walls' `stone_wall` (the fires' flames, lights and logs stay; no `soot_stone`, no
    `coals`), the mattresses the walls' `plaster_warm` (no `cloth_cream`), the threshold the
    floor's `paving` (no `stone_trim`): fifteen before.
  - **On the land** (the same day): its name in the pieces' lists, the model's row of
    `buildings.csv` and its three boxes (walls, roof, the roof's clip) gone; the model `infirmary`
    is placed nowhere now and leaves the land's list (it stays in the scenery table). Its pad,
    `[levels] monastery` `infirmary`, is its bounds' rect at the court's 280.0 m (the ground
    there 278.7 to 280.5 m); the court's pad is 16 m east and keeps its level. The sixty nodes of
    the bounds alone move (read from the built land's tiles); no node outside them, no tree,
    strewn thing or solid. The infirmary's tile and three more are written again (the models
    after `infirmary` in the land's list move down one).
  - A named place, `infirmary` ("Infirmary"), a `gm_area` of the ward before the monastery's with
    the cloister's rooms' air (the band 96 units).
  - The infirmarian stands inside his ward now, 3 m in from the door and 1 m north of its lane
    (the piece's local 376, 768; land 2875.75, 3392 m), facing the door: the first a body coming
    in sees. He stood 3 m outside its east wall until the ward was a room; the herbs quest holds
    his role, not a place (COORD's answer of 06:09).
  - Counts: `pieces` +1 (first 7, lake and country 10), `areas` +1, `solids` and `unseen` -1
    each, `infirmary` out of the instances; the level areas 16.
  - **Its hearths raised (the same day, its tester's look).** The hearth stones were 14 units,
    a step: every body walked onto one and stood in the fireplace between the cheeks, the flame
    at its feet. They were raised to 20 units and were still a step: the ward's paving is 2
    units thick, so a height is counted over the floor a body walks on, not over the piece's
    z 0 (at 20 the stone stood 18 over the paving; the tester's body walked from x 124 onto it
    at both hearths). They are 24 units now, 22 over the paving as the beds' 20 clear the step,
    and the logs, the flame and the light stand 10 units higher than at first. The porter's
    lodge had the same arithmetic: its hearth 14 units (12 over its paving) and the gate's
    chest 20 (18): both are 24 now, the lodge's fire 10 units higher. The masters' brazier
    (its collider 33 over the boards) and the barn (no hearth; its haymow's foot 70) clear it.
  - **The infirmarian on the door's axis (the same day, its tester's look).** At local 376, 768,
    1 m north of the door's lane, the wall hid him from the court and from 2 m before the door:
    not seen, not named, E did nothing. He stood on the door's axis 3 m in, and a body walking
    straight in stopped against him; he stands 3 m in and 40 units south of the axis now (local
    360, 664; land 2875.25, 3388.75 m), facing the door (20 degrees): in its view from the court
    (the door's 64 units show 630 to 780 at his depth from 4 m out) and out of the straight lane.
  - **The sick (the same day, its tester's look: sixteen beds and nobody in them, so the hall
    read empty after the first look).** Nobody lies, as no lying pose is drawn (another card's);
    with the stances there are: a pilgrim sick with a fever seated on west bed 7 (local 88,
    1136, the mattress's top 22 units his seat) and a recruit of the Yard with a cracked head,
    whom the infirmarian's line speaks of, seated on east bed 2 (local 424, 272), both facing
    the aisle; a servant of the house kneeling before hearth 1 (local 132, 392), facing the
    fire he keeps. Each speaks (`pilgrim_sick`, `hurt_recruit`, `infirmary_servant`: persons as
    the carter, CONTENT.md 3.5); the nearest two speakers are 9.9 m apart (the recruit and the
    servant), the infirmarian 12.3 to 15.8 m from each. None is a brother: the house's
    brethren are eight and the ninth is missing (the story's), so the tester's "brother on his
    bed" and "brother kneeling" became a guest and a servant. The seated pose is the bench's (a
    knee up, the feet on the seat): on a bed it reads as a man sitting up on it, not on its
    edge.
  - **A cross on the north apex (the same day, its tester: the outside plainer than the model,
    both gables blank, the windows frameless holes).** A stone cross stands on the ridge's
    north end where the model had one (its shaft and arms, the walls' `stone_wall`: no layer
    more): 5,268 bytes (`infirmary.bsp` 147,612, `.lit` 66,152). Left out for the phone's
    world budget, with what they cost: frames round the court's face's fifteen windows (a sill
    and a lintel of the door's dark wood each) 40,424 bytes, more than the line leaves after
    the cross (about 31,000); a window in each gable, after them, not tried.
- **Built 2027-01-02 (board card TB-300): the monastery's barn a room, the valley's seventh
  piece.** The barn north-west of the court (W10 5.9's 36 by 12 m, a closed model on a solid box
  with its great doors painted on) is a piece of its own, `monastery_barn.csv`, written from the
  porter's lodge's table and placed as the others (2.2):
  - **Its place.** The model's footprint to the unit (land 2879 to 2891 by 3452 to 3488 m: the
    court's dressing stands at its great doors), its bounds the land's 4 m grid round that, x
    2876..2892, y 3448..3492 m (origin 92032, 110336, 9112; local x 0..512, y 0..1408, z
    -128..512): 3 m of grass west of it, 4 m at each gable and 1 m before the doors, the piece's
    `meadow` at its floor's 284.75 m (the model's floor stood at 284.8).
  - **Its room** (10.5 by 34.5 m inside, one storey, the roof's flat underside the ceiling at
    7 m): walls of boards over a plinth of field stone 1.5 m high (`wood_dark` over
    `stone_rough`; `wood_plank` until its tester's look, below), a thatched gable roof with a ridge of 11.25 m. The two great doors on the
    court's side where the model has them (4 by 5 m each, land y 3459 to 3463 and 3477 to 3481
    m), timber frames and a board sill, each pair of leaves standing open flat against the
    wall; the model's two smaller doors on the west side shut. A frame of posts in both walls
    at every bay of 6 m with tie beams under the ceiling, flush with it. Between the great
    doors a threshing floor of boards with three stooks on it and a cart by the west wall, its
    shafts to the north; north of the second door the haymow against the north gable (4.5 m,
    a lower step of 2.25 m before it) and fallen hay; in the south bay sacks of grain in two
    rows, three barrels, three crates and a basket; the house's tools on a rack and a barrow by
    the hay. Four wall lamps (a flame of 0.5 and a light of 210 each): opposite each great door,
    on the south gable and between the doors.
  - The walk: from the court in at the first great door, past the cart along the threshing
    floor's west edge, out at the second and back along the front (64 and 20 ticks a second,
    never held); 415 of 423 drops on it stand and go off. The roof is clip-capped from its
    eaves (TB-242); the tie beams meet the ceiling, so nothing stands on them. The threshing
    floor and the fallen hay are flush (2 u), the haymow's lower step 72 u: no step a body
    climbs by walking.
  - Nothing new to fetch but the piece (`monastery_barn.bsp` 124,500 and `.lit` 78,560 bytes):
    every model in it is placed in the valley already.
  - **On the land** (the same day): its name in the pieces' lists, the model's row of
    `buildings.csv` and its three boxes gone, its pad the bounds' own rect at 284.75 m
    (`[levels] monastery monastery_barn`, after the lodge's): natural ground there is 283.6 to
    285.1 m, and the Yard's pad (285.0 m) lies 6 m east, so neither bank reaches the other's
    level ground or the Yard's west wall. A named place, Barn (`gm_area monastery_barn`, the
    room inside the walls, the church's air). The court's sacks, barrel and crate at the doors
    stand on the pad's edge (their feet 9112, 9110 and 9106 u), 0.5 m off the open leaves; the
    cart stands away since TB-338. The minds' grid goes through both doors (`land nav
    --probe`: from the court before each door to the threshing floor and inside the second).
  - Rejected: the leaves swung in (the wall posts stand there); the threshing floor 2 u over
    the earth (the walk's body rose onto it); the model's slit windows (the doors and four
    lamps light it).
  - **Its boards dark (the same day, its tester's look).** In sun the south gable of
    `wood_plank` read lighter and more orange than the model's dark boards beside it. Every
    board of the table (the walls, the threshing floor, the sills, the leaves, the roof's
    underside and its gables' faces by `under_roof`) wears the frame's `wood_dark`: the barn
    names nine tiles where it named ten (`clip`, `dirt`, `meadow`, `skip`, `sky_day`,
    `stone_rough`, `thatch`, `trigger`, `wood_dark`), a layer fewer of its texture array for
    the WebGL build. `monastery_barn.bsp` 124,336 bytes, the `.lit` as it was.
- **The infirmary's and the barn's light coarser (2027-01-02, the phone's world budget).** With
  the masters' shelter, the infirmary and the barn on one tree, `[art] phone world` counted
  6,339,423 bytes against its 6,291,456: the three rooms' `.bsp` and `.lit` are 545,496 bytes,
  and most of a room's bytes are its baked light (4 a luxel: 1 in the `.bsp`, 3 in the
  `.lit`; the infirmary's plaster alone held 16,557 of its 33,945 luxels, the barn's boards
  15,352 of its 25,391). The maps carry no lightmap scale of their own (no BSPX lump: the
  crouched hull's merge refuses one), and a luxel is 16 texels, so a face's light is coarser
  only where its tile is drawn larger. A piece's table may write a tile `NAME x2` (x3, x4):
  its faces' texture scale, the tile drawn that many times as large and its light that many
  times as coarse (`piece.rs`). The infirmary's plaster (walls, the roof's underside and
  gables), its roofs' slate and tile trim and its grass, and the barn's roof thatch, beaten
  earth and grass are drawn twice as large; the boards, the hay, the stone, the flagstones
  and everything near the eye in small pieces stay as they were. The infirmary 20,479 luxels
  (`.bsp` 143,712, `.lit` 64,796 bytes), the barn 21,089 (117,656 and 65,420): 85,568 bytes
  fewer, the phone's world about 37,600 bytes under its line. Frames from the same eyes before
  and after (kept outside the repository): the hearths' and lamps' pools and the windows'
  light read as before; the earth's and the plaster's grain is coarser. Rejected: the barn's
  boards twice as wide (33 KB more, but boards a hand wide read as planks from a shed); a
  lightmap scale in a BSPX lump (the engine reads none).
- **Built 2027-01-02 (board card TB-351): the court's first view alive.** From the Yard's
  Gateway's mouth (2954, 3423 m, the testers' C1) a newcomer saw one seated pilgrim and nothing
  that moved ("It feels empty ... no other people, animals, smoke, carts or clutter").
  - **A servant who walks** (`servant`, a person row; the weaponsmith's look, empty-handed). His
    post 3 m out of the guest hall's west gable, 4 m south of its door, facing the court; his
    `stops` the wash trough by the well (2960.5, 3391.5 m, 25 s) and the fire by the Gateway
    (2960, 3409.5 m, 40 s). 125 m at a walk, a round of 169 to 189 s (his post's time is drawn,
    20 to 40 s), all of it inside the frame from C1 (107.5 degrees wide, from the camera 3.4 m
    behind the body) and a third of it within the 28 m a name shows at. All of it lies east of
    the Yard's street and the church road's bend, the land journey's way: he crosses the church
    road's east arm, never the way the bot walks. His stops stand on open ground, 3.6 m or more
    off a way's formation and 5 m off the well's rest spawns; nobody who speaks is within 15 m.
  - **A fire in the open** on the bank east of the street, 14 m from the mouth and 36 degrees
    left of its line: the camps' logs (a `gm_prop`, as theirs are: the dressing's check lets a
    pot stand in its fire, not a fire in its pot), a `gm_flame` of 1.6 (by day it smokes as
    coals do) and its light, a `camp_tripod` pot over it and a bucket beside it.
  - **The carter's salt cart** on the bank west of the street, 22 m from the mouth and 37
    degrees right of its line, its side to the mouth: three sacks on its bed, two barrels and a
    crate behind it. **The carter's boy** (`carter_boy`, the whelp's body look) sits on the
    ground at its shafts (`"pose" "sit"`), facing the mouth: 22 m from it, 9.7 m from the
    pilgrim, nothing within 6.5 m before him. The refectory's carter (TB-297) brought the salt.
  - Kept: nothing on a way's formation, on the lines from the Gateway to the gate and to the
    signpost, or before the pilgrim; nothing stands on another; no new model. Only the places,
    the dressing's rows and the content's two person rows change (the pins of the first build,
    the lake and the country; the counts: 5 colliders, 9 instances, a prop).
  - Rejected: the gate and the barn's doors in his round (west of the journey's way: he would
    cross it twice a round); hens or a dog (the content has no such creature); a `gm_campfire`
    under the fire (it smokes in full, but it is a rest, and its "Sit and rest" stands beside
    the servant's stop, where `E` should speak to him).
- **Built 2027-01-01 (board card TB-287): the house's orchard along the church road.** The walk from
  the court to the church was 189 m of open grass; the early design gave the house an orchard of
  about a hundred trees, and one stood. `[scatter] precinct_orchard` (params.toml; `trees.rs`
  `precinct_orchard`) plants rows parallel to `roads.precinct_church` from where it leaves the
  court (3030, 3445) to the church's pad (3190, 3588), 11.5, 20.5 and 29.5 m either side of its
  centre line, a place every 8 m along: `orchard_tree` at 1.0 + 0.2 d0 (placed at 2.0 to 2.4:
  4.6 to 5.5 m tall), each where the trees' keep lets it stand (as the monastery garden's, on the
  monastery's level ground too; 4 m off every solid and piece; 6 m off the way's formation: a
  first row at 9.5 m was refused whole by that keep, 11.5 m stands), outside the
  training ground's two terraces and 6 m, and outside the sights it keeps open, each an eye and
  its target's two ends and 2 m beside: from the court's eye (TB-284's E02) and from the way
  where it leaves the court to the church's west front, and from V12 to the front and to the bell
  tower. 81 trees: three rows on the way's north-west side along its whole length, and on its
  south-east side only its first 60 m, by the garden's north-west corner. Beyond, the court's
  sight of the west front runs 13 to 29 m south-east of the way, and trees of 5 m there would
  hide the front's lower half and its door from the court; the planted garden is the walk's
  other side (the orchestrator's word: the one-sided orchard).
  - **The forest's count** (above): the valley places 39,927 things (39,846 before), the
    growth 33,708 (33,627), `orchard_tree` 1,002 (921), 81 more trunks among the colliders; of
    the line of 44,000 and the zone's 65,536. It is growth of the clearings, outside the forest;
    no forest rule changes.
  - The round inside the wall (TB-284's `empty.py`): 3.7% of its 928 m with nothing placed and
    nobody within 30 m (25.0% before; 33.5% on `main` before the garden), its longest empty
    stretch 34 m, between the church and the cloister from (3094, 3605) to (3062, 3612): the
    orchard's outer row reaches the church-to-cloister stretch (121 m before) from the south.
    The court-to-church stretch is closed.
  - Seen: from the court's eye E02 the frame changes by a speck of 7 by 3 pixels (the west front
    and its door as before); V12 by a strip of 115 by 27 pixels at its left edge (the beds, the
    pond, the church and its tower as before); from the middle of the way (M03) the rows stand
    on the left, the church ahead, the garden on the right.
  - The frame (the integrated GPU, 1920x1080, 600 frames turning, the lower 99th of two passes,
    the land without the orchard and with it in turn, load 6 to 12): the middle of the way (M03)
    9.88 and 9.26 ms, the church's door (M04) 11.01 and 10.82, V12 (M05) 7.29 and 7.32, the first
    spawn facing east (M01) 7.28 and 7.30: inside the noise; the median at M03 0.2 to 0.5 ms more
    (5.53 and 5.59 against 6.08 and 5.75). A tree is its full model only within seven of its
    heights (about 32 m), its far crown beyond.
  - A test holds it (`the_precinct_orchard_keeps_its_way_and_its_sights`): every tree an orchard
    tree more than 9 m from the way, none in a sight, three in four on the way's north-west side.
  - Rejected: both sides in full (the west front's lower half hidden from the court); a fourth
    row north-west for the church-to-cloister stretch (the court's dressing's, TB-290); rows by
    hand in `dressing.csv` (no keep, and they would not follow the way if it moved).
- **Built 2027-01-02 (board card TB-290): the builders' yard at the church.** The story has the
  Templars burn the church's roof this winter and the prior set the brethren building, and the
  mason and the carpenter stand on the church's pad before the south part of its west front
  (TB-292: (3203, 3580) facing the front, (3199, 3572) facing the roof). `dressing.csv` (12 rows,
  "the church's works") dresses their yard on the pad west of x 3212 and south of y 3584: a
  scaffold against the south aisle's west front (y 3583 to 3589; its north end 2.6 m south of the
  door's jamb), the Old Quarry's crane with its mast in the yard and its boom over the aisle's
  south-west corner, three of the quarry's cut blocks, two stacks of squared timber and the
  carpenter's bench along the pad's west edge behind and beside him, the cart that brought the
  timber, lime in sacks and a bucket by the scaffold (the two new models: CONTENT.md 14.6o).
  - Kept clear: the road's end and the apron before the door; each builder's front within 6.5 m
    (the player's place to speak: the nearest thing 6.9 m before the mason, the crane's mast
    9.6 m to the carpenter's right); the court's sight of the door and V12's (the things stand
    south of the lines from the court's eye, from where the way leaves the court and from V12 to
    the door's jambs; the scaffold's north end 1.4 m south of the court's and 0.3 m of V12's). A
    body walks between the mason and the stone, past the crane's foot, and along the pad's
    west edge north of the timber.
  - Against the Leap (the monastery's rule, TB-242): the scaffold's poles and decks are one clip
    to its top (7 m), and `boxes.csv` caps it and the crane's mast (12 m) with clips to 704
    units over the pad, the height of the church's own roof clips.
  - Rejected: the yard on the church's north side (the hand-over's first thought; the builders
    stand at the west front); a crane inside the church's piece (the piece's bounds begin at
    x 3212); a new model for the cut stone.
- **Built 2027-01-02 (board card TB-290): the outer court dressed.** A newcomer comes down the
  Yard's street into the court and looks round: the court had a well, a signpost and its lime.
  `dressing.csv` (24 rows) makes each building read as used from outside, with the kits' things
  and the court's firewood (`woodpile`, CONTENT.md 14.6p), each against its building's wall:
  - By the well: two benches 9 m from it (south-east and south) and a wash trough with a bucket
    8 m east, all off its rest place's spawns (within 5.5 m of it) and 7 m or more off the church
    road, which bends 6 m north-west of the well and runs past its west side to the gate; a bench
    under the court's lime.
  - The porter's lodge: a bench against its front west of its door, a barrel at its corner, firewood
    on its west gable. The guest hall: firewood on its west gable north of its door, barrels, a
    sack and a crate south of it; sacks and a cart by its north door. The infirmary: firewood in
    the two bays between the buttresses south of its east door, a bench in the bay north of it
    behind the infirmarian. The barn: sacks and barrels at its two great doors, a cart along its
    wall between them on the lane to the Yard.
  - Nothing on a way's formation (the dressing's check), in a door's gap, on the pilgrim's front
    or on the line from the Yard's Gateway to the gate; nothing stands on another (the monastery's
    rule: the benches, barrels, crates, carts and woodpiles are low wide tops; no cap is needed).
  - Rejected: the wash trough and a bench on the well's west side (on the church road's
    formation); a haystack at the barn (the Yard has three; the barn's things stand at its doors).
  - Held against the people on `main` (the same day, after 1a5e4053 brought them: TB-291,
    TB-292): nothing of the card within 6.5 m before a person or within his body. The lodge's
    barrel stood 5.5 m before the porter (east of its door; now at the lodge's north-west
    corner), the carpenter's bench 3.4 m at his left hand and the cart 6.4 m at his right (the
    bench now behind his left hand, the cart 0.8 m east): the nearest thing before the mason is
    6.9 m off, before the carpenter none, the widow's and the recruits' 8.5 m and more.
- **Built 2027-01-02 (board card TB-290): the church road and the way to the cloister marked.**
  `dressing.csv` (21 rows) and `boxes.csv` (20 caps):
  - **The church road**: a `lantern_post` every 30 to 35 m on its south-east side from the
    court to the church's pad, nine, 3.8 m off its centre line (its formation is 3 m), the lamp
    over the way. The centre line is the way's spline (`lines.rs` `catmull`), not its points'
    chords: at the court's two bends it bows 3.5 m off them, and two posts set off the chords
    stood on the formation. A wayside cross (`wayside_cross`, CONTENT.md 14.6q) on the outer
    side of the bend where the road turns east for the church, facing the bend; a bench on the
    road's south-east side 48 m on, the herb garden before it.
  - **The way to the cloister**, which has no road (a road reshapes the ground 60 m out): four
    posts from the church's apron west through the orchard's outer rows, a second wayside cross
    where the way turns along the cloister's south side, two posts on the cloister's pad along
    that side to its south door (TB-297's, in the south range's south wall at x 2980.5 to
    2983.5, a lantern each side of it, the piece's), two from the Yard's street to that door
    (the first beside the street where it leaves the rings, 5 m off its line) and one at the
    slype's mouth on the street. From the church's door the posts lead west; from the street the
    two lead east to the door's hood.
  - Every post and cross stands 9 m or more from the orchard's trees: the trees' keep is a
    solid's footprint and its margin, and at 2.7 to 6.6 m five trees gave way to posts. The
    orchard keeps its 81.
  - Against the Leap (TB-242): a clip box over each post from its top (100 units) and over each
    cross's shaft from its top (106) to 704 units over its foot.
  - The round inside the wall (TB-284's `empty.py`): 0.0% of its 928 m with nothing placed and
    nobody within 30 m (3.7% and 34 m between the church and the cloister before).
  - Kept: the court's and V12's sight of the church's door (the last post by the pad stands
    north of their lines); the road's formation (the dressing's check); the journey bot's way
    (the church road from the court to the gate has no post on it).
  - Rejected: a new way or a trodden line for the cloister (the ground's rules: a road
    reshapes it; a kind line is code); posts on the road's north-west side (the orchard's rows);
    lighting the lanterns (they stand unlit by day, as the Green's).
- **Cured 2027-01-02 (TB-288's branch): the orchard off the worn track.** The orchard's rule was
  made before TB-338 drew the worn track to the cloister (`[court_ways] track_m`), and a trunk
  stood 0.76 m from the track's line, inside its half width, between its points (3180, 3598)
  and (3147, 3603.5). `[scatter] precinct_orchard` keeps every trunk more than `track_off_m`
  (4 m: the track's half width of 2.1 m, a trunk's reach and a hand) off the track's line: the
  orchard's 81 trees are 78 (`the_precinct_orchard_keeps_its_way_and_its_sights` holds it).
- **Built 2027-01-02 (board card TB-338): a path under the feet wherever a post leads.** The
  court's level area took its kind (`bo_rough`) over every way that crossed it: the church road
  from the gate to east of the well (90 m), the foot of the Yard's street that a newcomer walks
  down from the Gateway to the gate, and the abbey path's and the cart track's ends in the
  forecourt. At the road's three bends beyond the court its centre line crossed a grass cell's
  corner (a cell's kind is its south-west node's, and those nodes stood off the formation). And
  TB-290's posts from the church's apron to the cloister led across 160 m of meadow with no track
  (its tester: "a lantern post standing alone with no path"). `[court_ways]` (params.toml;
  `kinds.rs` `CourtWays`), kinds only:
  - In the monastery's rough level areas (the outer court and its forecourt, the fishpond's
    ground) a cell whose node lies on a way's formation is that way's kind elsewhere: the
    precinct's ways gravel, the abbey path and the cart track earth road and verge.
  - A cell whose middle lies within 2.7 m of a precinct way's centre line is gravel too, in the
    court and on open ground (a cell the line crosses has its middle within 2.83 m of it; the
    bends' cells lie 2.0, 2.2 and 2.6 m off it): the line is gravel from the gate to the
    church's pad.
  - The gate's passage (4 m) is gravel from the abbey path's end to the church road's start.
  - A worn track of packed earth (`bo_yard`, the Yard's dust; `bo_trodden` is the training
    ground's alone, `[yard]`) along the posts from the church's apron to the cloister's pad, a
    cell wherever its middle lies within 2.1 m of the track's line (over half a cell, so the
    line is unbroken whichever way it runs; at 1.5 m it broke into dashes), 1.8 to 3.4 m beside
    each post and the cross. It takes the cloister pad's east bank at y 3585 to 3588, where the
    bank is 2 m over 4 m (1 in 2, 27 degrees, under the 35 degrees a body walks), onto the paved
    walk along the south range to its south door. The court's well has the same packed earth
    round its ring and on a spur to the road.
  - 122 cells change (gravel 43 from rough and 24 from grass, packed earth 40 from grass and 4
    from rough, earth road 5 and verge 6 in the forecourt); the court's grass and the meadow stay
    between the ways. No height, solid, spawn, goal or post moves: the rest place's spawns, the
    well, the signpost and the pilgrim's place stand where they stood. Gravel is a road's kind to
    the navigation (gm-nav `ROAD_KINDS`, half the cost a step), packed earth not: a long way
    across the court now keeps to the road, as it does beyond it. The first build's land is 80
    bytes larger (8,261,782 to 8,261,862).
  - Two of TB-290's things moved on its tester's notes: the crane 2 m south (from the church's
    door its slung block stood cut by the frame's edge; now it is out of that frame), its foot's
    cut block with it; the barn's cart, seen only from the strip between the barn and the Yard's
    wall, to between the infirmary's north end and the barn, where the court sees it past the
    Yard's south-west corner. Nothing of either within 6.5 m before a person.
  - A test holds it (`the_court_s_ways_are_drawn_under_the_feet`).
  - Rejected: moving the church road's first point outside the gate, and a way for the track to
    the cloister (a way's formation shapes the ground it crosses, 60 m out); worn earth for the
    court's road (the precinct's ways are gravel everywhere else; the Yard's street inside the
    Yard is its worn earth, `[yard]`).
- **Built 2027-01-02 (board card TB-288): the house's own fields in the precinct's north
  strip.** North of the church and the cloister the precinct was bare grass to the wall (about
  7 ha; the owner: the zone "feels empty, can we add some crops there"). A field is ground
  first, painted by rule, with few standing things, drawn only within a reach: a hectare of the
  real grain strips would be about 675,000 triangles. `[fields]` (params.toml; `fields.rs`,
  `kinds.rs`, `strewn.rs`):
  - **Plots**, rectangles of natural ground each wearing its kind: the vineyard on the
    north-west hill, which faces south-east to the sun at 9 degrees, too steep for plough and
    cart (`bo_soil`); the grain field north of the cloister, its west part standing
    (`bo_field`) and its east part reaped (`bo_rough`, the drier grass, for the stubble: on
    `bo_field` the stooks stood on a green crop); a ploughed field east of the headland way (`bo_soil`); a
    sown field before the track between the church and the cloister (`bo_field`, the next crop
    in its rows, seen from the round); the hay meadow north of the church and the lower meadow
    west of the cloister, mown in swathes 4 m wide every 12 m (`bo_rough`, the drier grass, in
    the grass kept). A balk of grass a cell wide parts each plot from the ways.
  - **Cart ways** of packed earth (`bo_yard`, as the court's track; no road's kind, so no
    way's cost moves), a cell wherever its middle lies within 2.1 m of the line: the headland
    way from the court's track north to the wall, the cloister's way along the top of its north
    bank and up to the vineyard's gate, the church's way along the foot of its north bank and
    down the bank to the north door. The lines lie on the cells' middles (a line on a cell edge
    drew a way two cells wide).
  - **Rows by rule** (the vineyards' rule of the terraces made general): lines so many metres
    apart inside a rectangle, a thing every so many metres along them, or one line with gaps;
    the model's Y along the line; where a row has a seed, a draw turns each thing and moves it up
    to a metre. A spot is kept where its cell still wears the plot's kind, off every solid, piece,
    placed thing, way and tree as the vineyards' are. The grid rules (the meadows' rocks, the
    haystacks on `bo_field`) leave the plots alone. Single things stand where the table says.
  - **What stands**: 120 lengths of vine in ten rows 4.5 m apart, the vineyard fenced on its
    south and east sides with the gate's leaf standing open; the grain field's standing part as
    200 stands of `grain_stand` (CONTENT.md 14.6t: 232 triangles for 8 by 4 m in four rows, a
    fifth of the strip's triangles a metre) inside a band of the real `grain_strip` on all four
    of its edges (42), so that a body that comes up to the grain meets the strip; 86 stooks in
    the reaped part, a cart at its edge by the headland way, a scarecrow in each of the reaped
    field and the vineyard (their posts capped, TB-242); twelve haystacks and a second cart in
    the meadows: 522 things, 136,052 triangles. TB-288's tester on the first form (stands of a
    mass with a straight side, the strip on two edges only): from 5 to 13 m the stands' east and
    north edges read as "a raised slab with a straight brown side wall, like a thick plate laid
    on the ground"; so the strip bands every edge and the stand is rows with the soil between.
  - **Drawn within 400 m** (`TileData::within_m`, a strewn rock's reach): from the track between
    the church and the cloister the strip's far corners are 230 to 290 m off, and at 300 m the
    fields' far corners were cut from the views 175 m over the precinct. Beyond the reach the
    plots' ground shows the fields.
  - **The wall**: nothing a body may stand on (the carts, the haystacks) within 40 m of it, the
    caps' reach (`wall_caps`); the fences' tops (27 units) are under the caps' margin of 32.
  - A test holds it (`the_house_s_fields_are_worked_land`).
  - Rejected: the real strip over the whole standing part (about 505,000 triangles for its
    0.75 ha); a stand as a mass with a ridged top and side walls (a floor seen along it and a
    plate seen beside it, the tester's words above); planting the strip as dressing rows (no reach: drawn
    to 2.4 km); a new kind for stubble or a mown meadow (every kind is a row of the client's
    compiled wear table: a client change).
- **Built 2027-01-02 (board card TB-289): a field each side of the path outside the gate.** A
  newcomer leaves the monastery by the abbey path through its meadow (K06) between the avenue's
  oaks. By the same `[fields]` rule, two plots on natural ground: east of the avenue the gate's
  field, standing grain (48 stands of `grain_stand` inside a band of 20 real strips on all four
  of its edges: the path, the forecourt and the cart track pass beside it) and south of it a
  ploughed field, a way of packed earth to it
  from the path between two of the avenue's trees; west of the avenue, between it and the grove,
  a reaped field, its stubble `bo_rough`, with 18 stooks. Nothing of the wood is cut: the plots lie in the meadow's open
  ground, 17 m and more off the avenue's trees, and no tree moves (the land's tree counts are
  the same). The kept views: from the cart track (V37) the wall and the gate stand over the
  reaped field's stooks, which are 1 m high; from the shrine on the abbey path (V26) the fields
  lie beyond the rise. No haystack or cart outside the wall: each would stand over a body's eye
  on the first walk's lines of sight.
- **Built 2026-12-30 (board card TB-195): the foothills**, `[relief] foothills` by the same rule.
  - The apron against the faces is the cone envelope at 1 in 4 of the ring of nodes just
    outside the line and of the valley's own faces steeper than 40 degrees within 350 m of it.
    Each face counts no higher than its floor (the lowest ground within 200 m) plus 55 to 70 m
    by the spur noise, and 10 m lower again, so it meets the face as a step no body jumps up
    (the designer's 6 m; a body rises 9.4 m at the most, below).
  - The raise is times the spur factor, at most 70 m, fading out inside 420 m and near the
    border with Lake Country, and held by its own bank. Its smooth minimum is held at nothing:
    the designer's model let it go negative, taking up to 1.5 m off near kept nodes.
  - New ground of every kind keeps 50 m inside the line, not the designer's 30 m (25 m for
    the foothills). The tester's harness on gm-core's mover (TB-233, 2026-12-30) found a body
    that rises 300 u (9.4 m) and is at the top of its flight 30 m out: 50 m in all.
  - The walking guard, then the slope guard. The guard is a node flood from the Green with the
    walls and gates barred; where it reaches anew outside or within 60 m of the line, the
    foothills go back to nothing within 40 m and rise from there at 1 in 3.3.
  - Measured on the first build: 48.6 ha raised by more than 0.5 m (44.2 ha inside the four
    bands). By band: north 13.8 ha, north-east and east 18.3, west south of the West Pass
    8.5, west north of it 2.9. The designer's were 18.0, 20.6, 10.1 and 3.2, with 30 m kept;
    the 50 m takes the rest.
  - New ground of any kind stands at least 50.6 m inside the line, 64 m from the Spring's
    shelf and 156 m from a way out's barrier. Walked new ground meets a face's foot at 233
    nodes, raised there by 12.5 m (median) and 17.8 m at most, none nearer the line than
    50.6 m. Today's ground meets a face's foot 4 m from the line.
  - The highest new walked ground near the line is on the north side of Shrine Hill. At
    (3040, 4104), 52 m inside the line, it stands 23.2 m over every node a body stands on
    today within 50 m. Its kept ground at 50 m is the face's, and the bank rises from it.
  - How the 50 m is measured (2026-12-31, the tester's read of TB-198): the rule keeps 50 m
    on the 4 m node grid to the nearest node outside the zone, not to the line itself, and
    the two distances above (50.6 m, 52 m) are by that measure. Measured to the land's own
    zone outline, 86 changed nodes of the strong ground stand between 48.1 and 50.0 m inside
    the line and none nearer: most on the east side at x 4,144 to 4,152 m (raised by up to
    4.6 m), and Shrine Hill's north side at (3040, 4104), 49.5 m in, raised by 6.9 m. So
    the distances overstate by up to 2.5 m against the outline. No flight leaves from that
    ground in the long scan.
  - The walking guard found nothing in its first round: the 50 m keeps the east edge, where
    with 30 m it found 310 nodes. The slope guard took 127 rounds, more than 1 m off 7,624
    nodes. 21 cells with a raised corner that a body walks today are now steeper than 35
    degrees (1 over 35.2, 1 over 40, none at 45).
  - The mountains keep the new walked ground. Where the west face's foot is walked now, the
    face is not carved: up to 57.6 m higher than before at (1704, 3632).
  - The shut valley's flood on first, lake and country: within 20 m no flight leaves the line.
    The walk reaches 6,006,831 cells, about 6,200 more than before, none beyond. The whole
    range's report stays 20,611 / 20,611 / 19,431 cells, as before.
  - The first build takes 8.9 s to build (5.2 s before), the country 14.0 s.
- **2026-12-31 (board card TB-198): the designer's second round (r2)**, its corrections after
  the built ground, by the design kept outside the repository ("Monastery Valley's new ground,
  second round", TB-236):
  - North Hill and Shrine Hill stand 50 m further south (y 3935 m): a way's keep held North
    Hill and the 50 m keep inside the line cut Shrine Hill's north side.
  - The foothills' top is 76 and 61 m over the floor (it was 70 and 55): with the face 10 m
    lower and the 50 m keep the four bands had come to 43.5 ha.
  - The foothills keep 40 m from the west wall's face, rising from there at 1 in 3.3
    (`west_face_keep_m`): the valley's nodes within 300 m of its border with Quarry Hills whose
    four cells are all steeper than 45 degrees at the relief's time, the face the mountains'
    rule carves. Built without it, the apron at the face's foot kept 400 of the face's nodes
    from the carving, up to 57.6 m higher at (1704, 3632). Rejected: carving the face over the
    apron (a change to the mountains' rule for a strip a body hardly sees).
  - A kept line's corridor opens at 1 in 3.3 beyond its 15 m, and behind the eye at the larger
    of that and the hills' grade (`[relief] corridors.grade`): at the rolling ground's 1 in
    6.7 it notched every hill within about 150 m of a line.
  - Measured on the first build: the four bands 57.7 ha (north 18.7, north-east and east 25.0,
    west south of the West Pass 11.4, north of it 2.5; the designer's model 56.3); 1.6 ha
    outside them. The slope guard took 140 rounds.
  - The generator's ground at the relief's time is written for the designer's model by an
    ignored test, `the_ground_at_the_relief_s_time_is_written_for_the_design` (the directory in
    `GM_RELIEF_DUMP`), at every change of the rule.
- **2026-12-31 (board card TB-198): the strong hills, all nine**, the owner's word after the
  first look, which found that the hills read as low swells: about twice as high, one walked
  side each and rock on the others (the designer's variant, the same design's part 2; the
  hills by `hills.csv`, the rule's numbers in `[relief] hills`).
  - A hill's radius turns with the bearing from its middle: `r_walk_m` (3.2 h) within
    `walk_sector_deg` (25) of `walk_deg`, the bearing its walked side faces (from east
    towards north), `r_rock_m` (1.1 h) beyond `walk_sector_deg + walk_fade_deg` (115), a
    smoothstep between. The height is `h (1 - rho^2)^2` as before, rho bent by the noise. The
    angle and the walked bearing's sine and cosine are taken by IEEE arithmetic alone (series
    to fixed powers), exact on every machine.
  - The hills' own bank rises at 1 in 2 (26.6 degrees, walked) from every kept node
    (`[relief] hills.grade`); the foothills keep 1 in 3.3. A kept line's corridor opens at 1
    in 2 (`corridors.grade`): at 1 in 6.7 it notched every strong hill near a line by 20 to
    67 m.
  - The slope guard holds a cell to 35 degrees on a hill's walked sector, on its top (rho
    under `walk_top`, 0.15) and everywhere off the hills, and to 65 degrees (`rock_rise`)
    where any corner lies on a rock side (more than the sector off the walked bearing, rho
    from 0.15 to 1.05). Its step is 2% of the raise a round, not 15%: at 15% a cut of a 25 m
    raise is a step of 3.75 m that the cell above cannot take, and one cell on a walked side
    sank a whole hill from 72 m to 27 m in the designer's model. A round looks only at the
    cells round the nodes the last round cut (no other cell changed); the build fails if the
    guard does not settle in 4,000 rounds. On the first build it took 32.
  - Measured on the first build (the design's measures: the top among the nodes raised by
    four fifths of the hill's most; its floor the lowest tenth of the ground at the relief's
    time on its footprint; the easiest climb the least, over the ways from the footprint's
    edge to the top, of the steepest node on the way): Oak Hill 307.3 m, 81.8 m over its
    floor, 25.5 degrees; Stone Hill 290.9, 56.4, 23.2; Lookout Hill 399.6, 110.0, 26.8; North
    Hill 362.4, 71.5, 26.8; Shrine Hill 362.8, 55.3, 28.4; Field Hill 300.6, 66.2, 27.1; Bare
    Hill 270.3, 71.4, 27.3; Ridge Hill 278.5, 61.1, 25.9; Round Hill 264.5, 62.0, 26.0. Each
    top is the design's within 0.1 m and at its place within 4 m. The foothills' four bands
    are r2's, 57.7 ha.
  - The rock sides: cells with a raised corner steeper than 35 degrees grow from 0.03 ha (r2)
    to 10.2 ha, 5.5 ha of them over a floor's 45.6 degrees, where no body climbs and a body
    slides to the foot. The trees' rule plants nothing on a cell over 35 degrees, so no tree
    stands on rock: of `main`'s 33,765 trees and bushes in the valley, 870 stood where the
    strong hills make a cell steeper than that, and the build plants none there (the first
    build's trees and bushes 680 fewer than `main`'s; the strewn rocks of the slopes 61 to
    138 boulders, 19 to 60 crags). The counts, `trees.csv`, `dressing-strewn.csv`, the
    woods' shells and `check-heights.csv` (343 natural rows now the relief's) are the land's.
  - No fold: the design's node walker from the Green finds the same 147 nodes it cannot leave
    as on `main` (on the mountains' carved west face), none new. The west face is carved as
    on `main`: in the strip from (1640, 3300) to (1760, 3740) the 198 nodes that differ from
    `main`'s, by 1.7 m at most, are all foothills 40 m or more off the face.
  - `land check`: 0 faults on first, lake and country (15.7, 20.1, 27.5 s). The walk reaches
    5,955,609 cells (6,006,831 before: the rock sides), none beyond the line; the whole
    range's report stays 20,611 / 20,611 / 19,431 cells, as on `main`.
  - The bare ground's frame on the integrated GPU (the first look's eyes, 600 turning frames,
    load 4 to 9), 99th percentile, `main` and strong: E01 16.6 and 16.0 ms, E02 14.2 and
    13.5, E08 19.2 to 19.7 and 20.9 to 21.1, E09 15.0 to 15.2 and 15.7 to 16.4, E10 19.7 and
    19.1. E08 stands on Lookout Hill's middle, now its top 90 m over today's ground, and sees
    the whole valley; E09 on Stone Hill's (the built ground of 2026-12-30 gave 15.5 to 16.4
    there already). 2026-12-31, the orchestrator: E08 and E09 stand on new hilltops and cost
    1.2 to 1.9 and 0.7 to 1.2 ms more at p99 on the integrated GPU than the same eyes on
    `main`'s ground; the forest's far-draw card (Monastery 22, TB-211) is charged with bringing
    them back to `main`'s 19.7 and 15.2 ms.
  - Rejected: the first round's ellipse of `a_front`, `a_back` and `b` (steep, no side of it
    was walked); a fade of 30 degrees between the walked side and the rock (cells of 60
    degrees at the edge, which the guard ate from); dropping Stone Hill and Round Hill (the
    owner chose all nine).
- **Foothills** at the mountains' feet: walked ground that rises to the faces. The valley stays
  shut: the flood of the shut valley runs with a jump and the Leap in it before the foothills are
  built against it (board card TB-125).
- **Forest is the default.** The fields, the Green, the farms, the orchard, the terraces, the
  three camps' grounds, the ways' and the water's margins are clearings in it, in place of the
  five woods' outlines. Three sizes of tree: ordinary, of 12 to 20 m; old, of 25 to 35 m, about a
  fifth of a wood; a few giants of 40 to 50 m, placed by a table as landmarks. Clumps and glades
  in place of the even grid, kinds by site, dead trunks, and a tree's own tint and lean.
- **Built 2026-12-31 (board card TB-207): wood unless a clearing**, `land/valley/forest.rs`
  with `[forest]` in `params.toml` and `clearings.csv` (the land's design's 27 outlines, its
  second round's hilltops on the strong hills, copied byte for byte), in place of the five
  woods' outlines (wood.04 to wood.08).
  - Wood is every point of the valley in no clearing, no margin and no ride, on the trees'
    keep's ground (natural, the terraces' banks, the hollow fill, the new ground; no cell over
    35 degrees). The margins: 12 m beyond the formation of the two roads in and the heart's
    street, 6 m beyond every other way's, 12 m from the stream's line (its alders stand in
    it) and 30 m inside the valley's line. The rides: 10 m either side of the eight kept
    lines a canopy would cut (V07, V18, V26, V37, V36, the Green, the West Pass, the Narrows)
    where the line runs less than 22 m over the ground.
  - The forest's own trees and bushes keep 6 m off every place's point (spawns, goals,
    posts, signs, people, the rest places' things) and 6 m off a face (a cell steeper than
    45 degrees): a first build's oak at the west wall's foot held a body sliding off the face
    between them (`land check`'s low places). No tree of any rule stands where its top comes
    within its line's 2 m of a ride's line: 11 left out, among them the Green's north-east
    oak, which stood on the line from the Green's rest place to the tower, and the abbey
    slope's first oak before V26's eye. No tree of the forest stands within 30 m of the
    valley's line: a first build's trunk on the line by the Narrows was taken by the
    barriers' check for a closing solid that a Leap left the valley from.
  - Until the clumps (board card TB-208) the woods' even grid of 11 m runs over the whole
    forest, kept at 0.52 for the count's 43 living trees a hectare. The edge band is the
    woods' edge trees and edge bushes within 12 m inside the forest's edge, thinned at one
    chance along the whole edge to the count's 5,000. The forest's bushes that stop a body
    are one a cell of 25 m kept at 0.375, inside the band; the five woods' understorey (its
    flowering bushes, ferns and young trees) is no longer placed, until the client grows the
    understorey that stops nobody (board card TB-209).
  - The kinds: `bo_forest` wherever it is wood; the camps' grounds `bo_clearing` to 45 m
    (18 and 24 m before) and the Captain's hollow; the glades, the hilltops, the margins and
    the rides take the open land's kinds. The meadows' single oaks and groups and the slopes'
    pines grow on the open land only: the clearings of the Green, the fields and the meadows,
    not a margin or a ride. The rocks of the woods follow `bo_forest` over the whole forest.
  - The places' air: unchanged. The two woods' areas (`orchard_wood`, `ridge_wood`, the air
    `wood`) are the camps' and hold their 45 m grounds. The forest has no air of its own: an
    area is a box, and boxes over 395 ha of wood with 27 holes in it would be hundreds, each
    naming a place. Left for a later card: the client taking the air from the kind of ground
    under the body, as it grows the ground cover.
  - Measured on the first build: the forest 394.9 ha (the design's model 379.5, which counted
    the hollow fill as shaped), its edge 44.5 km (the cell sides between wood and what is
    not, times pi over 4). The forest's trees 16,746 (42.4 a hectare), the edge band 5,000
    of the 25,777 its rules drew (1,404 trees, 3,596 bushes: one a 8.9 m of edge), the
    forest's bushes 1,888; the meadows' oaks 19 and the slopes' pines none (166 and 10). The
    rocks of the woods 3,348 (786), of the slopes 48 (167). The valley places 31,638 things
    (38,374 on `main` ddb372aa), 24,944 of them growth. Merged with the training ground in the
    monastery's wall and its people (TB-199 to TB-201, TB-216; 2026-12-31) nothing of the forest
    moved: the precinct is a clearing (K05), the forest keeps 6 m off every place, and the
    valley places 31,634 things, 24,943 of them growth (the monastery garden's tree in the range
    gone).
  - `land check`: 0 faults on first, lake and country. The flights' whole range: 20,524 cells
    beyond the line on first and lake and 19,344 on the country (20,611, 20,611 and 19,431
    with the five woods), none a fault yet (TB-86).
  - The frame on the integrated GPU (the first look's fourteen eyes, 600 turning frames, the
    lower 99th percentile of two passes, load 9 to 23): every eye 2.4 to 8 ms under `main`'s,
    E08 on Lookout Hill 15.1 against 19.8 ms and E13 above the terraces 14.0 against 22.1:
    the five woods' understorey (900 and 1,368 triangles a bush) is gone. The old trees, the
    giants and the client's understorey come after.
  - Rejected: today's woods' rules over the whole forest (about 91,000 placed things); the
    edge band at today's density (26,000 along 44.5 km of edge); a forest's air by boxes.
- **Built 2026-12-31 (board card TB-208): clumps and glades, three sizes, kinds by site, dead
  trunks, the ten giants.** `[forest] trees`, `clumps`, `giants` and `edge`, `[trees] forest`
  and the new models' rows in `params.toml`; `giants.csv` (the land's design's second-round
  table of giants, copied byte for byte). Begun by World 3's developer, finished by World 4's.
  - In place of the even grid: a candidate a cell of 7 m over the forest, and the clumps'
    weight, the land's value noise (90 m, two octaves) through a smoothstep from -0.40 (an
    opening) to 0.30 (a closed stand). Where the weight is under 0.12 the floor takes the open
    land's kind: openings, about a sixth of the forest's ground, besides the design's six
    glades and four bare tops.
  - The old trees, the ordinary ones and the dead trunks are each a weighted draw without
    return to so many a hectare of the forest: 9 old trees (oak_old, ash_old) by 0.25 + 0.75 of
    the weight, their crowns' middles 13 m apart, none in low wood along a ride, none within
    9 m of a face, none on high ground; 52 ordinary trees by the weight, 3.5 m apart and 6 m off
    an old tree's trunk; one dead trunk (a snag, or a fallen log along the contour on ground
    under 12 degrees), more on the slopes. 61 living trees a hectare, not the count's 43 nor its
    60 at the most: the orchestrator's word of 2026-12-31 (13:55) lets the living trees spend
    the count up to the valley's line of 44,000 placed things, the frame being the limit.
  - Kinds by site: wet ground within 20 m of water (alders and birches; its old trees ashes);
    high ground over 335 m, a cell over 26 degrees or within 14 m of a face (pines and firs, no
    old tree); the floor (oaks and broadleaves; old oaks and ashes). Each tree's own draw moves
    the thresholds, so that no kind changes along a line.
  - The edge band: 6,000 young trees and no bush (1,404 trees and 3,596 bushes before): the
    leaning edge tree turned so that its crown hangs out of the wood, birches in twos and
    threes, young broadleaves. The bushes were what a view of the edge paid for (2,000 cost
    0.3 to 1.9 ms at the measured eyes, World 3's developer's variants of 2026-12-31).
  - The giants: nine oak_giant and the Court Lime (lime_giant) at their table's places and
    scales (placed at six times it), each turned by its key's draw, on the trees' keep (the
    Court Lime on the court's level ground), moved to the nearest free ground within 20 m if a
    thing stands on its place (the Green's Oak 6 m off the market's cart). The six whose places
    lie on a hill's top (within 15 m of its middle) stand off it toward the rock side, the
    farthest point within 30 m along the bearing opposite the walked side before the ground
    passes the trees' keep (35 degrees), their crowns turned to hang out over the rock side: a
    giant on the summit took the top a climber comes up for, its bole before his eyes (the
    orchestrator's word, 2026-12-31). Lone Oak 17 m, North Oak 18 m, High Oak 15 m, Field Oak
    15 m, Ridge Oak 10 m, Round Oak 12 m off their hills' middles. No tree of the forest
    stands within the larger of half a giant's crown and its table's `clear_m` of its crown's
    middle.
  - `trunk_u` is a list of boxes, one solid each (oak_old three, oak_giant two, the snag two,
    the fallen log two); `stored` (4 for the old trees, 6 for the giants) and `crown_u` (the
    crown's middle off the trunk, by which the old trees and the giants are spaced) are the
    models' own. The old oak's limbs between 6 and 9.5 m have no box: a Leap passes through
    leaves and thin limbs there (accepted, the tester's note on TB-234). The forest also keeps
    6 m off every thing placed by a table (`dressing.csv`, `buildings.csv`).
  - Measured on the first build: the forest 394.9 ha; 3,554 old trees (9.0 a hectare: 2,063
    old oaks, 1,491 ashes), 20,536 ordinary ones (52.0: 7,243 oak, 4,574 oak_b, 2,769
    broadleaf, 3,721 broadleaf_b, 1,197 pines and 815 firs on high ground, 132 alders and 85
    birches on wet ground), 395 dead trunks (266 snags, 129 logs), the ten giants, the edge
    band's 6,000 (3,250 birches, 1,489 edge trees, 1,261 young broadleaves); by height 4,248
    under 12 m, 22,683 of 12 to 20 m, 3,554 of 25 m and over, the giants 42 to 50 m. The
    forest's bushes that stop a body 1,788, the rocks of the woods 2,227 (5.6 a hectare: they
    follow the forest's floor, not its openings). The valley places 39,380 things, under the
    line of 44,000; 14,689 more boxes of models (an old oak's three, a giant's two); the first
    build's files 8,125,330 bytes (7,618,001 before). `land check` 0 faults on first, lake and
    country, the flights' whole range unchanged (20,524, 20,524 and 19,344 cells). The
    eye-height test: 17 to 24% of the lines clear at 60 m inside the five woods of before (25
    to 31% at TB-207), the median line 20.5 to 29 m. The frame on the integrated GPU (the first
    look's fourteen eyes, 600 turning frames, the lower 99th percentile of two passes, load 0.5
    to 12.4): 2.9 to 8.2 ms under `main`'s at every eye and under TB-207's at 13 of the 14 (no
    bush in the edge band), E09 on Stone Hill the closest (12.4 against 15.4 ms), E08 on
    Lookout Hill 12.9 against 21.1 ms with the High Oak 15 m off the eye.
  - Rejected: the count's 43 living trees a hectare (a see-through park, seen at TB-207);
    bushes in the edge band (their cost at the eyes); openings over a quarter of the forest
    (the clumps from -0.25: a patchwork of wood and meadow on the plan, not the forest asked
    for; the orchestrator's choice on plans and frames side by side); giants on the hills'
    summits as the table has them (above).
- **2026-12-31 (board card TB-261, the tester's look at TB-208): a view from every hill's top, a
  ring round every giant.** `[forest] hill_views`, `giants` ring and wedge.
  - No tree of the forest within 35 m of a hill's middle (`hills.csv`, all nine); from an eye
    1.6 m over the middle a level line toward the valley's middle (the Green), 800 m long, is a
    ride of the forest 15 m either side where it runs less than 22 m over the ground, and no
    tree of any rule but the giants stands with its top within 2 m of it, as the kept sight
    lines are. The tester's table on TB-208's land: the valley seen from Oak, Bare, Ridge and
    North Hill, half from Shrine and Lookout Hill, not from Stone, Field and Round Hill (an
    oak 1.1 m from Field Hill's middle, wood 30 m from Stone Hill's); now from all nine.
  - Round each giant, within one of its heights of its trunk and in a wedge 15 degrees either
    side of the bearing to the valley's middle out to three of its heights, no tree of the
    forest taller than a third of it (about 15 m round a giant of 45 m). The counts hold: the
    draws take their trees elsewhere (old trees 3,554, ordinary 20,536, dead 395, the edge
    band 6,000, as before). The valley places 39,368 things (39,380 before: trees of other
    rules in the views); land check 0 faults on first, lake and country, the flights' whole
    range unchanged. The fourteen eyes' 99th frame (load 0.6 to 5.3): 3.7 to 9.1 ms under
    `main`'s, within 0.6 ms of TB-208's at every eye.
  - Seen: every top's frame opens on the valley; the giants from 500 m and from the ways do
    not read better: from a way the wood between hides them, and past 150 m every tree is its
    far crown (the client's 150 m cap), the giant's of its true height but a dark stack of
    168 triangles. What shows a giant from far is its model drawn farther (`docs/LOOK.md` 16.8,
    a giant's own near band, not built), not the land.
  - Not taken: the bearing of the church's tower (the orchestrator gave either): the valley's
    middle gives each top the view down the valley, and the tower has its own kept lines (T01
    to T17). A ride 10 m either side, looked at first, left Lookout, Field and Round Hill a
    slot between firs and oaks; 15 m opens them.
- **2027-01-01 (board card TB-209): ferns on the woods' floor, grown by the client.** The
  content's cover table (`assets/content/cover.toml`, CONTENT.md 17) grows `fern` on `bo_forest`,
  0.07 a square metre at its own size (scale 0.8 to 1.3: 0.7 to 1.1 m tall, 2.2 to 3.6 m
  across), beside the tufts, mushrooms and pebbles' 0.15, to 40 m and thinning past 30 m, with
  no collider: nobody is stopped, and the land places nothing new. Seen from inside a wood
  (the tester's F04 and two eyes 45 to 50 m into the wood ahead of F02 and F03, which stand on
  grass): a green floor and a low band of fern between the trunks from 15 to 40 m. A fern stands
  under the eye (1.44 m) but where the ground rises, and the cover ends at 40 m, so the
  eye-height test's lines clear at 60 m go from the land's 17 to 24% to 15 to 22% (the median
  line 20.5 to 30 m to 15 to 23 m): the ferns close the floor, not the eye's line. The frame
  (integrated GPU, p99, the lower of two passes, no other client drawing, load under 1): inside
  the wood +0.15 ms at F04 (12.97 against 12.82 ms) and +0.09 at F03w; the fourteen
  eyes 3.6 to 8.2 ms under `main`'s of the morning before the forest (E09 the closest, 11.85
  against 15.42 ms) and within 0.8 ms of today's (E13 11.85 against 11.05; load 0.7 to 2.7).
  - Rejected: ferns at 1.2 to 2.2 (1.0 to 1.85 m, 0.03 a square metre; 13 to 20% clear): the
    near fronds six metres across were out of scale; the flowering bush grown over the ferns
    (12 to 20%): a gain in the look, but the cover's check and the client's hiding of the land's
    own instances of a cover model (the gardens' 21 flowering bushes) would change for it: a
    card of its own, with a new plant of the pack as the other way.
  - The woods' rocks to their table (the count's 5 a hectare; 5.6 since TB-208): `rocks_woods`
    draws with a chance of 0.22 a cell of 16 m (0.25 before), 1,973 rocks of the woods (794
    `rock_b`, 1,179 `rock_small`; 2,219 before), 5.0 a hectare of the forest's 394.9; the valley
    places 39,122 things (39,368), 106 fewer boxes of models (`rock_b`'s). The bushes
    that stop a body stay as they are: 4.5 a hectare inside the wood against the table's 6, none
    in the edge band (TB-208), and nothing thins them.
- **2027-01-01 (board card TB-261, the tester's look at TB-208): three sizes side by side.** A
  stand showed "one taller tree over an even wood": the old trees stood evenly 13 m apart and three
  quarters of the trees were the middle size. By `[forest] ages` the land's value noise (150 m,
  two octaves) gives each point of the forest an age: a young stand under -0.25, an old grove
  over 0.25, grown wood between. A young stand has no old tree, and its ordinary trees are
  drawn twice as often, 0.7 of their spacing apart, at 0.55 of their scale; an old grove draws the
  old trees six times as often, 8 m apart (13 m elsewhere), over ordinary trees drawn 0.6 times as
  often at 1.15 of their scale. The counts hold (3,554 old, 20,536 ordinary, 395 dead, the edge band's
  6,000); the hills' views, the giants' rings and the kept sight lines hold as they are (a tree
  is drawn elsewhere when its top would stand in one). Measured on the first build: young stands
  98.0 ha (25% of the forest), grown wood 224.8, old groves 71.8 (18%); the old trees 0, 1,353 and
  2,201 (0, 6.0 and 30.6 a hectare against the forest's 9.0); the ordinary trees 8,815, 9,996 and
  1,725, their mean height 8.2, 14.9 and 17.2 m. The valley places 39,179 things (39,122): the
  trees moved leave room for 41 more of the forest's bushes and 16 more rocks. The fourteen eyes'
  99th frame (integrated GPU, the lower of two passes, load 0.7 to 2.6): within 0.4 ms of `main`'s
  at every eye, 3.5 ms or more under the morning before the forest (E09, 11.92 against 15.42 ms). The three ages lie within 70 m of a way at 114
  places 20 m apart: on the Dungeon path (29), the road in from Quarry Hills (54), the east road
  (27) and the lower path (3); at (2021, 2705) on the road from Quarry Hills a walker sees the old
  grove's ashes on one side and the young stand, low under the mountains, on the other. Rejected:
  stands by the clumps' noise (young where the wood opens: the openings would read as young wood
  everywhere); a young stand in a view's ride (the rides hold as they are).
- **The forest's bounds.** A zone still places at most 65,536 things by rule (the valley places
  38,381 today), and the forest is built to hold one 60 Hz frame at the 99th frame on the
  integrated GPU at 1920x1080 in the measured views. The count is written, by rule, before a tree
  is planted (board card TB-204). The scenery pack's cap goes from 128 models to 160 with that
  card (122 are in it).

What goes red by design and is taken again, not mended: the valley's three pins, the check heights,
the counted tables of trees and strewn things, the tests keyed to the five woods and to the
heart's Gateway, the walk loop, the land's pages of the whole check, the 54 standard views and
the audit's 147 rows (`docs/world/monastery/REVIEW-2026-12-30.md`, finding 6, has the table). The
ignored test against the design study's dump is retired when the ground changes: the ground is
then no longer the study's, rule for rule.

Rejected: a smaller outline for the zone (it is joined to two neighbours); an enclosed vale of 400
to 500 m built of hills round the monastery (the planning's first proposal: the wall is that
pocket, and the hills would hide the tower); a meadow valley with more woods; rolling ground on
the whole floor with the ways following it (a swell of 10 m across a way makes a cutting 10 m deep
and 30 m wide, not a road that rolls).

**The forest's count, written before a tree is planted (2026-12-30, board card TB-204).** The
land's design (board card TB-193; kept outside the repository until the ground's cards carry
its numbers in) makes 379.5 of the valley's 681.7 hectares forest; today's five woods are 139.5.
A hectare of today's wood places about 237 things (66 trees, 117 of understorey, 48 of its edge
band, 5.6 rocks), so the same recipe on the new forest would be about 91,000 against a zone's
65,536. The valley placed 38,381 on 2026-12-30 (33,722 grown, 4,017 strewn, 611 dressed, 31
buildings; measured on `main` 51f64814). So the forest is not today's wood made larger. It is
counted like this, each number a mean that the rule clumps round:

| Rule | A hectare of forest | In 379.5 hectares | Stops a body |
|---|---|---|---|
| Ordinary trees, 12 to 20 m | 34 | 12,903 | its trunk |
| Old trees, 25 to 35 m, about a fifth of the living trees (9 of 43) | 9 | 3,416 | its trunk |
| Dead trunks | 1 | 380 | its trunk |
| Bushes that stop a body, inside the wood | 6 | 2,277 | yes |
| Rocks of the wood | 5 | 1,898 | yes |
| The edge band: young trees and bushes that stop a body, within 12 m inside the forest's edge, at one density along the whole edge, set from the edge's measured length so that the band is 5,000 or less | by the edge's length | at most 5,000 | yes |
| Giants, 40 to 50 m, by a table | | 10 | its trunk |
| The understorey that stops nobody (ferns, the flowering bush) | none placed | 0 | no |
| **The forest** | | **at most 25,884** | |
| Outside the forest: what is strewn, dressed and built today (4,659), growth of the clearings (the orchard, the stream's alders, single trees, the Old Quarry's top: about 1,500, by the build), new dressing for the training ground and the stones (about 300; the 330 rows that move with the training ground are among today's 611 and are not counted again) | | about 6,460 | |
| **The valley** | | **about 32,300 of 65,536** | |

- **The understorey that stops nobody is grown by the client** from the kind of ground, as the
  ground cover is since 2026-12-26 (that change gave 24,302 placed things back). It is the
  largest part of today's 240 a hectare and the reason the forest fits.
- **Fewer trunks, larger trees.** 44 trunks a hectare (43 living trees and a dead one) stand
  where today's wood has 66, and a fifth of the living are old trees whose crowns cover the
  ground of several ordinary ones. Whether a
  wood of that count closes overhead and at eye height is seen, not reckoned: the first rough
  cut is looked at and measured (board card TB-212) before anything is built on it.
- **A thinner edge than today's.** Today's five woods have 6,675 things in their edge bands. The
  new forest has several times their edge, and its band is held to 5,000 in all: young trees
  and bushes that stop a body, thinly, with the bushes that stop nobody grown by the client as
  inside the wood. Whether an edge that thin still reads as an edge is looked at with the first
  rough cut.
- **The valley's line for this work is 44,000 placed things**, two thirds of a zone's. Up to it
  the trees may go to 60 a hectare if the look asks for it, by a dated line here with its
  frame's measure. The rest of the zone's count is kept for what the valley's own quests will
  place. 2026-12-31 (board card TB-208, the orchestrator's word of 13:55): 61 living trees a
  hectare (52 ordinary, 9 old) and an edge band of 6,000 young trees and no bush, the valley
  39,380 placed things; the fourteen eyes' 99th frame on the integrated GPU 2.9 to 8.2 ms under
  `main`'s at every eye (E09 on Stone Hill the closest, 12.4 against 15.4 ms), the 2 ms kept
  for the understorey (TB-209) held.
- **The frame decides before the count does.** On the integrated GPU at 1920x1080 the 99th
  frame is over one 60 Hz period (16.7 ms) today on three of five measured views and at it on a
  fourth (V01: 16.3 and 16.8 ms in two passes; 17.1 at
  V06, 18.6 inside a wood at V31, 20.4 from above the terraces at V32, 13.5 in the monastery's
  court; `main` 51f64814, 2026-12-30). The forest starts from today's bands (`docs/LOOK.md`
  16.8), is measured at its first rough cut on those five views and from the highest named
  hill, and what is drawn far off is then cut by that measure: the crowns' band where a
  canopy shell can stand in, a light bush, a near band of their own for the giants. Today every tree gives way to its crown at seven of
  its heights and at 150 m at the most. The old trees keep that cap (seven heights of 25 to
  35 m would be 175 to 245 m), and how their change at 150 m reads is judged at the first
  rough cut. The giants alone are to be drawn as models to seven of their heights with no cap,
  about 315 m for a tree of 45 m, with a crown of more than 72 triangles beyond; that band is
  built since 2026-12-31 (board card TB-261, `docs/LOOK.md` 16.8). Which number the forest is
  held to on those views is Josip's and is asked of him: one 60 Hz period, which three views
  miss before any forest, or no view worse than it is today.
- **The scenery pack's cap goes from 128 to 160 models** (Josip, 2026-12-30), with the first
  card that adds a model, in `budgets.toml` and in the tool's own constant together. 122 are
  in it. What this work adds, at most: two old trees, three more kinds by site, two giants, a
  crown for each of those seven, two dead trunks, one light bush (17); the Glagolitic stones
  (at most 19: the cloister has 32 plaques, one letter on each of its 32 piers, the six
  lit letters a row each and the other 26 grouped by neighbouring piers; and the lintel,
  the slab, the altar's front and the year stone); 2 kept back: 160. (Until the Glagolitic
  sheet was written this line said 14 stones and 157.)
  A land's instances name a model by one byte, so 256 is the format's end. 2027-01-01: 176, by
  the architect for the New Year plan's crops, the builders' yard and the writing room
  (CONTENT.md 14.6m); 160 in the pack that day.

Rejected: today's recipe at a lower density over the whole forest (156 a hectare at the cap: a
thin wood everywhere, and the understorey's triangles, 900 to 1,368 a bush, are the dearest
part of it); the cap of 65,536 raised (no file stops it, and the frame would); the count written
after the forest is grown (it was grown to 61,895 of 65,536 once, on 2026-12-26, and cut back).

**The inputs** (`assets/land/valley/`, the designer's corrected tables copied byte for byte,
nothing edited by hand afterwards; SHA-256 of 2026-12-25):

| File | What | SHA-256 |
|---|---|---|
| `params.toml` | every constant, seed and rule of W10 and W13 (`[barrier]`, `[trees]`) | `d24dc35d…e6247c24` |
| `boxes.csv` | every solid of the valley, 1,170 rows, the first build's states | `f587fc08…8aa8a5f4` |
| `church.csv`, `cloister.csv`, `smithy.csv` | the three pieces (their maps are `map gen-piece`'s, #252) | `6b59b766…16861a79`, `f8f5ad88…dad62d9c`, `502fadc0…6995cc8e` |
| `entities.map.txt` | the places, 375 | `bcc58363…d36da7cc` |
| `palette.csv` | the colours the valley wears, 11 new | `d4cf3ace…431c4860` |
| `check-heights.csv`, `fixed-points.csv` | 1,193 heights and 27 points of the reference, for the tests | `218e0762…a7139dd4`, `395d5103…db717833` |
| `trees.csv` | the trees by rule and model, counted at 40 a hectare, for the test | `5480b27e…b05335a5` |
| `walk-loop-valley.csv` | the loop through the valley, for the walk | `1462d724…ef66e220` |
| `views.csv` | 37 standard views | `5df177f0…c4fcaa4e` |
| `dressing.csv` | W14's things placed by hand, 71 rows (2026-12-26) | `b0ce010b…a598e982` |
| `dressing-rules.toml` | W14's strewn rules, read as the valley's `[dressing]` (2026-12-26; the three rules of ground cover gone that night, G9) | `38dadb93…abb90cec` |
| `dressing-strewn.csv` | the strewn things by rule and model, for the test (2026-12-26; G9 as above) | `b52db22a…4ccbcaa7` |
| `buildings.csv` | the houses' table: each building's model over its boxes, 30 rows (2026-12-26; the guest hall, the infirmary, the monastery's barn, the quarry's shelter, the footbridge and the bell tower added that evening: left out, and said, until their models are in the pack; the column `reach_m`, added here, empty but for the bell tower's 1,200) | `e3aa87e7…4267e13e` |
| `areas.csv`, `signposts.csv`, `spawns.csv`, `people.csv`, `words-proposed.toml` | the places as tables, the words: read by people, not by the generator | `a788952d…25adf224`, `456375a0…f4629a3b`, `5cc61104…d07b6b98`, `029072fb…40dea1b6`, `276644d5…78139b03` |

**The frame.** The pair's sheet (1,482 tiles of 8,192 units), three zones: `quarry_hills`,
`city` and `monastery_valley` (its outline `zones.mv`'s whole-unit samples; its air W10 6.1's:
`vale`, the music `valley`, its danger, and W4 5.3's sky, sun and fog, which `[zone]` gives in
words and the generator holds to them). Its palette is the pair's 38 colours and after them
the valley's 11 new (`bo_soil`, `bo_rough`, `bo_gravel`, `bo_earthbank`, `bo_mud`,
`bo_clearing`, `bo_bone`, `bo_canvas`, `bo_thatch`, `bo_iron`, `bo_dungeon`), `unseen` last:
the pair's kinds keep their indices.

**The ground** (`land/valley/ground.rs`) is W10 section 2, its reference's `valley.mjs` rule
for rule: the Old Quarry's tiers and heaps, sixteen ways by W5's template, nearest wins,
with the area-edge rules and the two decks, the level areas, the Captain's hollow, the
Spring's shelf and its cliff, Ridge Wood's shelf, 23 terraces on the land's contours with the
east path over them, the door's cutting, the water's channels (the head reach, the pool,
98 reaches with the mill's pond, the race, the fishpond) and the hollow fill last. They run
after the pair's ground: no rule of the pair that comes between the valley's in W8's order
(2.16 of W8) writes a node of the valley or of the band outside every zone by it, so the
order is the reference's, and the pair's nodes are the pair's to the bit. Measured: every one
of the 426,387 nodes the valley's rules decide is the reference's own first build's to the
quarter unit but the fishpond's 30 at its kerb ("Water a body walks out of", below), and all
of the same tag (an ignored test, against a dump of the reference; `GM_VALLEY_REF`); 1,189 of the 1,193 check heights within a quarter unit, the other four in
Lake Country on W8's `road.eastN` (the table was written from the whole country's ground,
W10's order B; the reference's own first build gives this build's heights there); 25 of the
27 fixed points within a unit, the two whose cells hold nodes of Lake Country likewise. The
kinds are W10 3's (`kinds10.mjs`) on every cell whose south-west node is the valley's.

**Water.** Every body is its level's contour on the ground as built (2.3): the head reach cut
at the lip, the pool at its outlet, each reach at its weirs, the races at the wheel and off the
stream's channel. 156 regions, none of whose 3,802 corners stands over the ground by more
than 5 cm. On cells of 4 m a stream 4 to 6 m wide, its flat bed 1.3 to 3.3 m, is a chain of
pools: water stands where the cells' triangles dip under the level (the reference's own
levels hold 611 wet nodes, one every 4.5 m), so 31 reaches are in two to four pieces, the head
reach in seven, and the tail race holds none. A weir's sill is a solid: at each of the 96
weirs but the mill's (a row of the table) a stone sill across the channel by the mill weir's
rule (1 m thick, 2 m into each bank, 0.1 m over the reach above).

*Amended 2026-12-27 (TB-88).* **A reach's flat bed is at least 1.5 m each side of its line**
(`[stream] bed_half_min_m`), its half width widened to hold it with the template's banks (2.85
m: the stream 5.7 m across at its bank tops from the pool to the bridge, its water about 4.2 m).
The chain of pools was what the tester saw at V29: every reach from the pool to the mill falls
1 in 26 to 1 in 10, and none of the valley's water reads as one running stream where its 2.5 m
of water runs between the 4 m cells' nodes. The valley's bodies are 122 now (34 fewer): the
stream's reaches are one piece each but for ten slivers of a few metres at weir ends and
stream.93 (past the bridge, untouched); the head reach is still seven pieces and the tail race
still holds none (both later). A rock of the dressing at the pool's outlet stood in the wider
water and moved 8.5 m west. The first build's pin, the lake's and the country's moved; `land
check` 0 faults on all three. Rejected: widening only the steep reaches (all are steep);
drawing strips across the gaps in the client (the gaps are the land's: the water a body wades
in should be where it is drawn); a narrower bed of 1 m (2.1 m of water still misses the nodes
where the line runs along a cell's middle).

**Water a body walks out of** (2.3, 15's check; the architect's answer 4 of 2026-12-25, after
TW3). The stream's, the race's and the pool's banks are the template's 1 in 1.5 (W8 2.7) and
the pond's and the pool's shelves 1 in 2 under a wading shelf: slopes the mover walks up. The
fishpond's were not: cut 0.5 m into its level ground (273.5 m) with its kerb 0.3 m on that
ground at its edge (`[things.monastery] fishpond_kerb`), the kerb's top stood 0.8 to 1.0 m over
the shelf at its inner face. As first built, none of its 107 reached triangles of bed had a way
of open steps out; walked straight a body got out only at the four corners, where the 4 m
lattice lifts the ground to a step under the kerb's top, the slowest at the 6.0 s it is given.
**The generator raises the ground inside the kerb** so that at the kerb's inner face its top
is 16 units (0.5 m) over it: a node within a cell inside an edge is raised by its share of
the face's height (`KERB_STEP_M`): 30 nodes, by 0.70 to 1.04 m (against the reference's dump
of the first build, every other of the valley's 426,387 nodes the same), the water's edge
about 1.6 to 2.4 m in from the kerb where it met it. Measured on the first build (release, `land check`, the package's log): of
every water's reached bed, the fishpond 96 triangles, the mill pond 71, the pool 33, the head
race 7, the stream's reaches 1,268 (4 in pockets between a sill and the mill bridge or on a
sill's slope, walked out straight over the sill) and the pair's river 10,818, every one walked
out at 64 and at 20 ticks a second; the longest way 35.9 m, the slowest 3.8 s; the bank
triangles that are no floor only the pool's cliff (49, the shelf's south edge as the table has
it), the mill bridge's abutment (1) and the South Bridge's (13). Planted: the kerb raised 1 m,
none of the 96 walks out (a test). **The pair's river** is its own code (`land/ground.rs`: a
40 m channel, its bed 0.9 m under each reach's level, banks 1 in 1.5 up to the quay height 1.5
m over the designed surface): walked out of as it is, so nothing of the pair changes and its
pin holds. TW3's walk into it (`river-west-bank`: from (-700, -24,300) south, W held) crosses
the 20 m bed and walks up the south bank onto the quay at both rates (a test); the tester's
body stood still 9.8 m short of the bank's foot when its key was let go (its height never over
the north quay's again), not at the bank. The water is 0.9 m deep there, as W5 designed: a
body's hips, its eye 0.5 m over it.

**The ways' edges** (the architect's question of 2026-12-25, after TW3: the road's paint in
big rectangles beside the body). A tile holds a kind a cell (64 a side, 4 m: 14) and the
client paints each cell flat in it; a valley cell is a way's when its south-west node lies on
the way's formation within its half width (`bo_road`, the precinct's `bo_gravel`; `bo_verge`
on to the formation's edge). The valley's 13 paths are 3 or 4 m wide and the heart's street 6:
narrower than a cell or barely wider, each is a chain of whole cells about as many as its own
area (0.96 to 1.10 of it; the street 1.35), but a cell reaches 4 m north and east of its node,
so the chain lies off the line by up to a cell: it reaches 3.0 to 5.6 m past the way's edge,
and only 12 to 80% of a way's line lies over its own paint (stretches of 4.9 to 136 m off it,
where the line runs between two rows of nodes). Measured over every way (an ignored test, the
package's log): the paint is wrong, a way's where none runs or none where one does, over 224 to
608 m² a 100 m of way, as much as the ways' own 300 to 600 m². A kind by the cell's middle
would halve that (184 to 223 m²) and keep the staircase. **A way's edge can follow its line**
if the tile holds at its nodes (65 by 65) each node's signed distance from the nearest way's
line (eighths of a metre, a byte: 16 m either side) and which way (a byte; the land's table
holding each way's half width, formation and paints): the client interpolates the distance
across each triangle and paints the way where it is under the half width, the verge on to the
formation's. Measured on the same ways: wrong over 2 to 25 m² a 100 m, 14 to 230 times less,
a straight stretch exact; the errors left are at the ways' ends and where two meet (a node
holds one distance: the nearer way's). Two bytes a node, 8,450 a tile raw where a way runs, in
a section of its own that an older reader passes over (14). Not written yet: the client's
wearing of tiles reads it, and the land writes it when that package is decided (it moves the
pins).

**What stands** (`land/valley/things.rs`). `boxes.csv` box for box: a closed building's walls
and its roof on the same footprint one solid (25 gables, 5 pyramids), a wall's stretches
mitred where one ends where the next begins, a shrine's wider roof and the bell tower's spire
on their own: 1,140 solids. **A barrier's rule is the generator's floor, whatever the table
says** (the architect's decision of 2026-12-25): a closing barrier's top is at least 96 units
over the highest walkable ground within 12 m of it, the flat tops near it that a body gets
onto with a crouch-jump from the ground beside them (or from such a top, twice over) counting
as ground, and over every running jump at 320 u/s from a floor within 40 m (its arrival + 1
u); its foot 32 u under the lowest ground under it. The closing barriers: the passes' walls,
piers, shut block and grille, the two field walls, the precinct's wall, its gate's towers and
beam, the east gate's piers (308 solids). On the first build's ground the rule raises six
stretches over the table (four of the West Pass wall by 13 to 16 u, by the benches and the
weapon stand of its watch post; two of the precinct wall by 10 u, by the fishpond's kerb).

**The seam.** The valley's West Pass wall and its open gateway stand in place of the test
edge's 26 West Pass rows (its 22 stretches on `border.qh_mv` from s 1,084 to 1,437 m and the
shut gate's two posts and two leaves), which the first build leaves out; the beck's, the moor
road gate's and the north-east corner's stay until the six zones' package. The Narrows'
gateway is shut, as the table has it.

**The pieces.** The church, the cloister and the smithy are maps of their own (#252), placed
from their tables (`crate::piece::Table`) once their maps are built: the land holes the 515
cells under their bounds and carries their records; a piece whose map is not built leaves the
land whole there, its pad level at the piece's floor. The bell tower and the places (the
altar, the Rite's goal, the forge) are the land's.

**The Glagolitic stones (2026-12-30, board card TB-214; Josip: "Add some glagolic symbols at
the monastery structure also").** Five stones, their letters the designer's sheet of that day
(CONTENT.md 14.6j has the models): rows of the pieces' tables, built into their maps, and one
row of the land's dressing. In each piece's own units:

- **The cloister** (`cloister.csv`): a plaque on the garth face of each of the 32 arcade
  piers, its middle 2.0 m over the walk (z 52 to 76), the letters Az to Ju clockwise seen from
  above, Az on the north-east pier, so that one in the garth reads each arcade left to right.
  The six of the east arcade's north end (piers at x 512, y 512 to -128: Az, Buki, Vidi,
  Glagolje, Dobro, Jest) are a model each at the pier's face (x 496, yaw 180), the six a
  newcomer's answers will light; Dobro faces the slype across the garth. The other 26 are four
  models whose origins are in the garth at the plaques' foot: (320, -372), (-241, -320),
  (-320, 241), (192, 400). Read from anywhere in the garth (it is 32 m square), best from 5 to
  16 m. *(2026-12-31, TB-222: each of the six is two props on its pier at the same origin and
  yaw: the plain stone under `unpassed:<question>` and its gilded twin `glag_<letter>_lit`, the
  designer's (gold leaf in the groove, the same mesh to the unit), under `passed:<question>`,
  the table's fifth field `when`: Az toma_attack, Buki toma_guard, Vidi toma_body, Glagolje
  toma_second, Dobro toma_weapon, Jest toma_signature. Each character sees its own. Neither
  has a box, and a conditional prop writes none: the cloister's light is the same bytes.)*
- **The church** (`church.csv`): the lintel over the west door, on the door's head (0, 0, 192),
  0.04 m proud of the west front, read from the outer court; the slab at the dais's west edge
  north of the axis (x 2240, y 32 to 96, on the dais's top), facing the nave, read from the
  dais's steps and the front benches; the altar's front on the altar's west face (x 2528),
  0.04 m proud and 1.6 cm over its top, over the cloth's drape. The slab's box stops a body;
  the walk up the nave to the altar's foot (y 0) passes it a metre off. Over its top a clip
  box of the church's own table (`slab clip`, x 2240..2243, z 56..70: 46 units over the dais;
  2026-12-30, board card TB-238) stops bodies and nothing else: a body that jumped from the
  dais's steps stood on the slab's 3-unit top edge, and a jump rises about 40 units, its feet
  at most 36 over the dais. It is the piece's and not the model's, since the scenery table
  holds a model's boxes inside its bounds. It casts nothing: the church's light is the same
  bytes, its nav grid the same 8,064 nodes, and of the land's pins only the church's map and
  the manifest that names it move.
- **Where a Leap cannot take a body in the church** (2026-12-31, board card TB-239). A Leap
  (forward 400, up 320) pressed as a jump leaves the ground lifts a body's feet about 232
  units. On 2026-12-31 it stood a body on the altar, on every sill of the choir, the apse
  and the south transept (6 m up) and of the aisles (2.5 m), on the open door leaves' tops
  and on the slab clip's top. A body hull passed every one of those 39 openings, and Leaps
  ended outside the church behind each of them. Clip rows of the church's table now fill every reachable window opening through
  the wall, cap the four leaves and the altar, and raise the slab clip, each to z 320. That
  is 296 units over the dais and 64 over the highest feet a Leap reaches from it. The
  clerestory (sill 288) is left open: no floor in the nave lets a body's feet reach it.
  A clip is in the body hulls only. The point hull (sight, shots, the camera's boom, the
  light) is the same bytes as before, as are the church's light, its nav grid and both
  doorways. Rejected: a sloped or narrow top, because the body hull widens any top into a
  floor 32 units wide; and one clip box for each opening of the aisles, because one box
  over each wall's row does the same in fewer rows.
- **The church from outside** (2026-12-31, board card TB-242; the tester's finding on
  TB-239). From the court a jump and one Leap stood a body on an aisle's eaves (6 m, under
  the Leap's 7.25 m); the lean-to is a floor, so it walked up to the nave wall, stepped onto
  a clerestory sill 16 units over the roof's head and came down in the nave. The rule since
  that day: nobody stands on the church's roofs. A clip box over each aisle's lean-to and
  its west gable from the eaves (z 192), and one over each of the other roofs (the nave's,
  the transept's, the choir's, the apse's) from their eaves (416), all to the piece's top
  (704), close them past every reach: from the slope north of the pad, 6 m over the floor,
  a hopped Leap with a Blink at its top stood a body on the nave's roof, and the highest
  feet any scanned body reached over the church were 621. The clerestory's openings are
  filled as the aisles' windows are, so that a roof reached some other way still leads
  nowhere. The point hull and the light are the same bytes as before, as are the nav grid
  and both doorways. Rejected: clips to the nave's eaves alone, which that Blink cleared.
- **Thin tops in the monastery are capped** (2026-12-31, board card TB-242). A Leap stood a
  body on tops it visibly floats over: the gate's two open leaves (feet 144 over the gate's
  floor), the roof posts of the court's well and of the garth's well (inside the roof, 103
  over the ground) and the post tops of the signposts in the court (S7) and before the gate
  (S6; 96). Clip boxes of the land's table (`boxes.csv`, solid `clip box`, painted `unseen`:
  never drawn) stand on the leaves and the posts and over the court well's roof, from the
  top to 9,500 units, out of every reach; a clip row of the cloister's table covers the
  garth's well roof from its underside to the piece's top. Nothing else changes: the
  cloister's point hull and light are the same bytes.
- **No body stands on the monastery's roofs** (2026-12-31, board card TB-242; the
  orchestrator's rule until Josip answers whether a body may: no roof in a newcomer's reach
  is stood on). A plain Leap from the garth stood a body on the cloister's four walk roofs
  (lean-tos, feet 144 to 192) and a tucked one on the five parts of the ranges' roofs and
  over them, from the garth or from the court; from the court a Leap stood a body on the
  porter's lodge, the guest hall, the infirmary and the barn, and from the Green on the
  smithy's lean-to and its chimney. Clip rows close them past every reach: in the cloister's
  table one over each walk's roof from its eaves (z 128) and one over each range from its
  walls' top (224), to the piece's top (448); in the smithy's one under the lean-to's
  underside over its whole span and the chimney to its top (256); in the land's table a
  clip box over each of the four buildings from its eaves to 9,500 units (the barn's 9,700,
  the infirmary's 9,550), and one over the smithy's whole bounds from 200 units over its
  floor to 500: a piece is cut at its bounds, so a body stood on its clip's cut top 24 units
  under the bounds' top (256), which a Leap from the Green reaches. The generator keeps a clip over a roof clip on every face (a row
  named for a roof that is not a box wore the roof's underside tile). The pieces' point
  hulls and light are the same bytes; the frames show nothing new.
- **The precinct's caps** (2026-12-31, board card TB-242; the orchestrator's choice (a)).
  The rule holds the precinct's wall and the east gate's piers against a running jump only
  (they close no way out of the valley), and a jump and the Leap stood a body on their tops
  all round the court: it walked the wall and came down on either side. The generator now
  caps each of the wall's 146 stretches and the east gate's two piers
  (`[things.monastery] wall_caps`): over the solid's own footprint, mitres and all, a clip
  painted unseen from its top (after the rule) to the top of the flight of `[barrier_moves]`'
  moves, with the walk's lift up the floor's slope, from every floor within 40 m wherever it
  is, and their margin (32). The top and not the arrival at the floor's distance, because a
  hopped Leap with a Blink at its top carries that top far out: with the arrivals from 24 m
  a hasted Leap from 33 m still stood a body on the east gate's piers, and a run up a slope
  of 13 degrees lifted a Leap 50 units onto the south wall's caps. The caps follow the wall's
  rows: a moved stretch moves its cap. 148 clips, the highest 375 units over its wall;
  `land check` takes the same time with 148 caps as without (15.4 s first, 19.7 lake, 26.9
  country, at a load of 7 to 9). Rejected: the walls drawn taller by the rule (a look nobody
  asked for) and leaving them (the court's training ground beside them).
  - 2026-12-31, after the tester's read: the beam over the gate (its top 9,248 u, 320 over
    the gate's floor) was the one top in the wall's line the caps left open. At reachable
    speeds a body's feet came within 22 units of it. It is capped by the same rule, generated
    with the wall's caps, so that a moved gate moves its cap. 149 clips; the beam's reaches
    85 units over it (to 9,333).
- **The bell tower** (`dressing.csv`): the date stone on the shaft's west face (x 106,192 of
  the land), over the door, its foot 0.5 m over the door's head (9,391), set on the door's stone
  hood; read from the court and the path, 5 to 25 m.

Nothing of them stops a body but the slab, and no land solid moves: `land check` holds the date
stone to the dressing's check (in no solid, on no way, in no other thing). The land's pins
move with the rebuilt church and cloister and the date stone's instance; the counts of the
first build, the lake's and the country's take one `glag_year` after `well_ring`.

**Growth** (`land/valley/trees.rs`): W13 4's rules and models (its `trees13.mjs`), each tree
by its rule's draw (W5's) and a second draw at the same cell for its model and scale, placed
at twice the rule's scale (bushes and ferns at their own), the origin at the lowest ground
under the trunk, the trunk's box times the scale a solid, unseen (a bush's a clip box). The
land names the ten models; it does not need their files. **The understorey is 150 a hectare**
(the architect's decision of 2026-12-25): a clump of five every 17.7 m, every clump kept
(`[trees] understorey`'s 25 m and half the clumps make 40). Measured: at 40 a hectare the
rules give the table's 21,433 trees but two (an oak whose cell has a corner on a tile of half
units, a bush 1.2 m off a trunk the reference measures from its trees' rounded places); at 150,
33,502 instances, 51% of the cap of 65,536 a zone, 22,911 trunks' and bushes' boxes; the
designer's eye-height test leaves 6 to 11% of the level lines of sight clear at 60 m in each
wood (W13: 6 to 11%): the woods close. Since 2026-12-31 (board card TB-207) the five woods are
the forest (above) and the understorey is the forest's bushes that stop a body; the test,
restated, holds the land's share of the closing: from the forest inside its edge band, in
each of the five woods of before, 25 to 31% of the lines stay clear at 60 m (the median line
27 to 36 m), the rest of the closing being the client's understorey. Since 2027-01-01 (board
card TB-209) the test also reckons with what the client grows round the eye: the cell's draws
(whether it grows, where, its model, its scale) by the client's own hash and salts, which moved
from the client into `gm_content::cover` for it, the row's density at the distance and the rise
over the last 4 m; a grown fern stops a level line where its dome (its height at the middle,
falling as a paraboloid to its spread's edge) stands over the eye, a grown bush within 0.8 of its
crown as the land's bushes. It does not ask what the client also keeps the cover off (steep
ground, water, a solid's box), nor that the client's eye is the camera's. Rejected: a copy of the
hash in the test (two truths that can part without a word).

**The far canopy shells** (W13 5, the architect's answer 7 of 2026-12-25: a height grid on
the land's 8 m lattice; 14 has the section): every wood of the valley's from its placed trees
(not the understorey, not the bushes), the cells of 8 m within reach of their crowns, at each
corner of them the top of the highest crown dome over it, a corner no crown reaches the mean of
its neighbours', every corner a metre over the ground at the least (a dome's foot is the ground
at its tree, and the corner of a crown on a slope can lie higher: 25 corners of the 81,536 did
before this floor), in the paint `bo_shell` (44 53 30, the first build's palette's last colour
before `unseen`). Measured: 463 blocks in 55 tiles, 65,173 bytes packed; by wood, against W13
5.2's table: wood.04 1,950 trees, 3,465 cells, 1,196 outline edges, 13.5 m (its table's); wood.05
2,138, 4,004, 1,168, 14.0 m (its table's); wood.06 2,151, 4,043, 1,186, 13.9 m (2,150, 4,042,
1,188); wood.07 2,902, 5,201, 1,814, 13.5 m (2,902, 5,200, 1,818); wood.08 2,040, 3,671, 990,
13.7 m (2,040, 3,673, 986): the differences are two trees and the reference's places rounded to
the centimetre. The pair's three woods' shells (W13 5.2: their placeholder pines, 44 68 48) are not
written yet: in the first build they would be new sections of the pair's tiles, and they
wait for the package of the pair's corrected tables. The
client does not draw the shells yet: its drawing's package. Since 2026-12-31 (board card
TB-207) the five outlines' shells are written from the forest's trees inside them (973 to
1,339 trees a wood), until the forest's own shells (board card TB-209). Since 2027-01-01 (board
card TB-209) the forest's old trees, birches, firs and edge trees make the shells too (not the
giants, whose crowns stand 40 to 50 m over a wood of 15, nor the dead trunks, the bushes or the
ferns), and the forest outside the five woods has a sixth shell of its own (the rules `forest`,
`forest old` and `forest edge`), of the cells no wood's shell has: 1,428 blocks in 121 tiles;
the five woods 1,533 to 2,010 trees, 2,968 to 4,050 cells, 16.1 to 16.8 m; the forest 21,426
trees, 36,791 cells, 16,478 edges, 15.8 m. The land's files are about 149 KB larger (the first
build 8,118,244 to 8,267,551 bytes, the country 10,686,495 to 10,835,767). The client still does
not draw them. Rejected: one shell for the whole forest (the five woods' counts against W13's
table would go) and the giants in it (a spike of 30 m in a lid of 16).

**The dressing (2026-12-26, package K4; study W14's table).** `dressing.csv` row for row: an
instance of its scenery model at its place, yaw and scale, its foot at the row's height (71
instances of 17 models, listed after the trees' in the order of their first row). What a row
replaces is no longer drawn. The 14 props it names (ten benches, four shrines' bowls) go from
the places, with their colliders. Of the 39 solids of `boxes.csv` it names, 38 go; the
Narrows' shut gate, a closing barrier, stays as its four leaves' collider, painted `unseen`
(the barrier's rule is the generator's floor whatever is drawn over it, so the box may stand
unseen over the leaves' 144 units). A thing stops a body by its model's boxes that are not
shadow only, scaled and turned, solids painted `unseen` (clip where the box is), as a prop's
colliders, reaching 32 units under the lowest ground under them where it stands on the
ground: 47 boxes; a seat, a trough, the bees and the tripod have none (the designer's rows: a
body walks over a seat). Near a closing barrier their tops count in the barrier's rule as
the solids' do (nothing more is raised). The four shrines' flames and lights move to their
candles' wicks and the two beacons' to their baskets' tops, each light 16 units over its flame
as before. The format did not change for it: a collider that is not drawn was already a solid
painted `unseen` (15). **The check** (`land check` on the first build; `--scenery` the table):
every instance that is not a tree's, by its model's footprint (its boxes that stop a body,
else its boxes, else its bounds) sampled every 0.25 m as the designer's `dressingcheck.mjs`
samples it, against the drawn solids (drawn in by 2 units: what touches is not inside), the
valley's ways (nothing within a way's half width, nothing but ground cover on its formation),
the water (over the ground by more than 5 cm) and every other thing (instances, a tree by its
trunk's box, props; drawn in by 3 units, within 6 units and overlapping by a unit in height);
let off as that check lets off by design: the wheel and the sluice in the race, the reeds at
the water's edge, a gate's leaves on their way, the pot over its fire, a well's kerb under
its roof. Measured on the first build: the 71 things, none at fault, in the check's 9.6 s;
planted (a test), a boulder in the mill's house, one on a way, one in the mill pond and a
second shrine on the first are each found. Rejected: every replaced box kept as an unseen
collider (the cut blocks stand 0.5 m off their boxes, the crane's post is 20 units where its
box was 32: a body should meet the thing); a collider from a row's box where its model has
none (a seat a body walks over).

**The strewn things (2026-12-26, package K4; W14's rules).** `dressing-rules.toml` is the
valley's `[dressing]` (read beside `params.toml`, a key of both refused): rocks on the slopes,
in the woods and on the meadows, the ground cover of the meadows, the woods, the banks and the
verges, haystacks in the fields, every rule as the designer's `dressing14.mjs` runs it on the
trees' draw (`land/valley/strewn.rs`), and vines in rows up every third terrace; what the rules
say in words (3 m off a solid, 4 m off a piece, 2 m off a placed thing and the water, a way's
formation and 3 m, the vines' spacing) is a constant beside the rule, named so, and the vines'
words are held to (a change in them is refused). A thing's foot is the lowest ground under its
model's bounds (a rock sinks into a slope's high side, as a trunk); a rock's or a haystack's
boxes that stop a body are unseen solids as the placed things' are (724), and near a closing
barrier their tops count in the barrier's rule (nothing more is raised). Then the land's own
facts, in the order of what stands (rocks, haystacks, vines) before the ground cover: a thing
whose footprint meets one kept before it, stands in a weir's sill (the sills are not in the
designer's table, so nothing keeps 3 m off them) or in the water as the land holds it (its
contours, where the rules ask the nodes) is left out, by the check's own tests, so that the
land passes the check. **A strewn thing's reach** (14): the ground cover within 60 m, what
stands within 400 m, the distances the designer's renderer drew them to in W14's pictures;
until the client honours `near`, it draws every model without a crown to its crown band's end
(2.4 km). Measured: with the designer's trees (40 a hectare) and no sills the rules draw
29,006 things, the table's count, four of them other things than the table's (each traced:
two of the woods' cover 0.3 and 1.2 mm past the rule's 2.2375 m from a tree and a rock of the
woods 2.2 mm inside its 2.5 m, the designer having measured from trees rounded to the
centimetre; a rock of the slopes on a cell 19.97 degrees steep, under the rule's 20, the
designer's ground there differing). On the land (150 a hectare) they draw 28,390, 616 fewer: the
woods' cover and rocks 588, kept off the understorey's feet, 27 vines and the one rock of the
slopes; 68 are left out
by the land's facts (38 met by a thing before them, 25 in a sill, 5 in the water): 28,322
strewn things, 61,895 instances in the valley of the 65,536 a zone may place by rule. The
check (above) finds none of them at fault. **The frame** of the meadow view V06 on the
integrated GPU (Radeon of the Ryzen 9 9950X, `WGPU_POWER_PREF=low`, 1920 by 1080, 299
frames of the headless bench turning 20 degrees a second, the client not honouring `near`;
load 12 to 18): 12.1 and 12.4 ms at the median before the strewn things, 17.6 and 17.6 ms
after, turn about; 9.1 million triangles a frame before, 14.9 million after. Rejected: the
rules' 3 m about the sills (half the banks' reeds go); the rocks kept as the designer had them
and the cover over them dropped by the check alone (the land would fail it). Since 2026-12-26
(package G9) the meadows', the woods' and the verges' ground cover is no rule here (section 8,
"Ground cover grown round the eye": the client grows it); the rules left draw 4,265 things
with the designer's trees, the table's 4,267 less the two rocks above.

**The buildings (2026-12-26, package K4; the houses' table, the orchestrator's decision of that
day).** `buildings.csv` row for row, its columns `dressing.csv`'s but for `hides`: each
building an instance of its model at its place, yaw and scale (its foot the row's height: the
floor less the model's plinth), drawn within 256 m (`near`, `dressing::BUILDING_REACH_M`) or the reach its row names (`reach_m`, the orchestrator's decision of 2026-12-26: the bell tower, 43 m, stands as its model from across the valley at 1,200 m; rejected: one reach for all, which would draw a house's model to 1.2 km); the
boxes it hides stay as they were, the building's collider with their paints and the barrier's
rule where they close the valley, each drawn only beyond 256 m (`away`, 14): a building is its
model near and its box far. A model has no collider of its own. A row whose model the pack does
not have yet is left out and said; a part it hides that `boxes.csv` does not have is refused
with a sentence. The check judges a
building by its boxes (a thing beside a cottage is judged against the cottage's box, drawn
far), not by its model's bounds. Measured on the first build: 24 buildings (eight cottages,
the two farms' houses, byres and barns, the mill's house, the porter's lodge, the monastery's
gatehouse, the two watch towers, the Dungeon's front, the mill bridge, the Training Yard's butt
and crates, the street's arch), 40 boxes drawn only far; the check green. Until the client
honours `away` and `near` a box is drawn near as well, over its model (the upper farm's
yard shows the byre's pale box walls over the model's stone), which the orchestrator accepted
for a merge.

**Places.** The valley's 375 but one: the goal `to:lake_country`, 8 m beyond the shut Narrows in
a zone the first build does not have, waits for the package that builds Lake Country. A rest
place's spawn whose body meets a solid as the land is built (six by the campfires' benches;
two since the dressing's seats took the benches' places, 2026-12-26) moves out along its ray
to the first clear place (`[rest_places] spawns`'s rule). Their names
are rows of `assets/words/en.toml` (14 places, four people, the gates' two refusals); the
Captain's row waits for his creature's.
**Goals within reach of what they point at** (2026-12-27, package G8; the orchestrator's finding:
a newcomer who walked to the rack's marker was lent nothing). A goal of the start stands within
reach of its thing, on the side a walker comes from, as the Town's did: `rack` 64 units south of
the `gm_rack` (was 144; a rack lends within 120), `arrival` 64 south of the nearest dummy (was
128), `to:dungeon` 64 south of the `gm_travel` (was 176; its prompt reaches 96), `market` 96 west
of the grid's first tile, before its counter (was 226 from every tile; a stall sells within 120),
`smith` inside the smithy's open front, 100 from the `gm_forge` and 107 from the smith (was 303
from the forge; the forge works within 120, the smith speaks within 160). `rite` stands 48 from
the altar and keeps its place. The first, lake and country pins move.

**Posts the content cannot stand yet** (2026-12-26, found by the music's seat: `gm-server`
refused the first build): a post (`people.csv`, a `gm_creature` place) whose creature
`assets/content/creatures.toml` does not have is left out of the land and said (the miller, the
farmer, the porter, the two watchmen, the Captain: six of 23), so that a zone always runs on it;
`land check` holds every post to the content. Who stands where, and as what, is the valley's
design to come; the content is not touched for it. The first build's pin 0xeefabed31c1fe397.

**The check** (`land check`) knows the first build by its zones and reads the valley's inputs
beside the pair's: its counts, and its open gateways (from `boxes.csv`: the West Pass's) where
a body crosses from one zone into another by design, as through the North Gate's piece (within
40 m of the gateway, the three seconds a shot walks on; 45 m since the shots run at
379 u/s). Measured (release, load 17 to 32):
it passes in 7.6 s; 2,567,761 triangles reached in the three zones, none outside them but the
tunnel's notch (62) and by the zones' lines (50); 234 of 234 places where a body walks, the same
from the valley's first spawns; 1,504 sides of 640 solids close a zone, 37,724 shots at 64
ticks a second and 36,268 at 20, none out of the land, none into another zone away from a gate.
Planted faults are found: the Narrows' shut block taken away (64 triangles of Lake Country
reached), a West Pass stretch 130 m from its gateway lowered to 40 u (99 of 320 shots over it).
The designer's own check on the tables in the first build's world (`barrier13.mjs A`): no
closing barrier under the rule, no running jump at 320 u/s landing on one (at 600, one West
Pass stretch), every grille 32 u or more under its bed.

**The walk** (a test): the loop through the valley (`walk-loop-valley.csv`, the West Pass to
8 m before the shut Narrows) with gm-core's own movement on the land read back from its
files: 1,927 m in 192.8 s at 64 and at 20 ticks a second, its slowest half second 318 and
317 u/s, never more than 0.5 m off its line, never in anything, no fall.

**The bridges' decks** (2026-12-26, package K4; the designer's finding: at the mill bridge's
west end the ground stood up through the deck's middle and the road met the deck about half a
metre low). Last of the valley's rules (`ground.rs` `decks`): every node of the valley under a
deck of `boxes.csv` (a row whose `walk` is `deck`), or beside it within a cell, is kept a
quarter metre under its walked top, inside its slab; every node within a cell beyond either
end, as wide, is at the walked top, so that the way meets the deck level. `land check` refuses
ground above a deck (sampled every half metre over its footprint). Before the cure it found the
mill bridge's ground 5.7 units above its deck at its east end (the way's profile there is
higher than the deck); after it the highest ground under the mill bridge is 3.6 units under its
top and under the footbridge 2.1; the waters are walked out of as before.

**Three views re-placed** (2026-12-26, package K4; W14 4's finding that they no longer showed
their subject). `views.csv` takes the designer's eyes for V14 (the mill and its wheel, now from
the race's east bank, 22 m), V20 (the old quarry, now from the pit's mouth, 60 m) and V26 (the
shrine on the abbey path, 25 m off with the eye 2.7 m over the ground, over the crest that hid
it): the one hand edit of that table, a table read by people, not by the generator.

**The tables set right by what was seen** (2026-12-26, package G6; the valley looked at as a
whole that night, a list kept outside the repository, its items 8, 15 and 16). The wayside
shrine stood 60 m east of the abbey path once the path had moved: the shrine, its pillar and
roof, its bowl, candle and light, its rest place R5 with its nine spawns and the signpost S5
move 55 m north-west to the path's east side, the shrine 5 m off the line with its niche to the
way (yaw 147.7), the post 4 m off it (`dressing.csv`, `boxes.csv`, `entities.map.txt`,
`spawns.csv`, `signposts.csv`; `[rest_places] r5` records it); V26's eye stands on the path 21 m
below it. The herb garden's wall stood 1.6 to 1.9 m over the land's ground at its stretches'
middles and hid the beds from the gate: each of its 70 stretches' top is now 1.0 m over the
ground at its middle, a wall a body's eye sees over. The tree before the mill in V14 is the
growth's, which keeps 4 m (the stream's trees) or 8 m off a solid of `boxes.csv`; no row of the
tables keeps a building's front clear, so V14's eye moves 9 m along the race's bank (17 m from
the wheel, facing it) and a keep-off by a building's door side is left to the generator.
Rejected: a solid added before the mill only to push the trees off. The strewn cover gives one
grass tuft more where the shrine stood (12,079); the pin moves.

**The monastery's slope and the Old Quarry** (2026-12-26, package G6; the same list's items 4
and 12). The 750 m from the mill to the gate were open meadow. The woods' outlines are the
pair's curves (not this table's), so the slope grows by `[scatter] single`, the Green's oak's
rule: 74 oaks, an avenue every 32 m up the abbey path's last climb (from s 700, 11 m either
side of its line, clear of the keep's 6 m off the formation) and two groves of a 22 by 20 m
lattice on the slope below the precinct's south wall, either side of the forecourt and left
out of the Green's sight of the gate and the church. From the Green they are the dark band
the tower stands pale over; V07's eye keeps its place (the tower shows from it since the
tower's model). The quarry's works stood on meadow 100 m south-east of the pit as the land
cuts it (the floor at 267.0 m is cut only where the land stood higher: an oval 156 by 144 m
north-west of the drawn mouth, rimmed by low faces and the two benches). The six cut blocks,
the three placed spoil heaps, the shelter, the cart and the tool rack move 90 m west and 150 m
north onto that floor (`dressing.csv`, `boxes.csv`, `entities.map.txt`), and 12 boulders
(`dressing.csv`, at its end, scaled 0.6 to 1) lie 3 m out from the faces' toes. V20's eye
stands on the floor's south part looking north up the benches. Rejected: the floor lowered to
the mouth's grade (W10 2.8 says "open to the south at grade"; with the floor at W5's 267.0
the mouth lies 8 m under it): it moves the ground, the reference's check heights and the
cutting, and is the generator's and the designer's question together. Measured on the first
build: oak 3,408 instances (3,333), boulder 79 (67), the colliders 37,921 (37,834), the
meadows' cover grass_tall 5,377, grass_tuft 12,081, flowers 5,304; the table's trees at 40 a
hectare 75 single oaks and 166 meadow oaks (one meadow oak more where the shelter stood);
`dressing.csv` 83 rows; the pin moves again.

**Views re-placed by what they showed** (2026-12-26, package G6; the list's item 14).
`views.csv` takes new eyes for V18 (the terraces seen along their walls from their south-east
end, the monastery at their far end), V19 (between the orchard's first two rows, along them),
V20 (above), V30 (25 m outside the north wood's nearest edge, which stood 172 m off) and V32
(above the terraces looking south-west over the valley: the ridge over the east wood has no
ground a body stands on, and a body started there falls 47 m into the wood; renamed). V07
keeps its eye: the tower shows from it since its model. V33 and V34 keep theirs: by the ground
the City's Bell Tower stands whole over the horizon from both (80 m of 80), and what hides it
at 2.9 and 3.4 km is the air's fog, not the eye.

**The fighting places dressed** (2026-12-27, package G11; W6 4.2, 4.3 and its asks A9, A10; the
places looked at that morning, a list kept outside the repository). Before it nothing of either
camp showed from its path's end, a tent stood on Orchard Wood's way in, Ridge Wood's shelf read as
a grassed mound, and of the Spring's floor within the Captain's leash 3% lay behind a rock.
`dressing.csv` (83 rows, now 131) and five flames with their lights (`entities.map.txt`, each over
its brazier's bowl, the light 16 units over the flame) dress them; no post, goal, spawn or rest
place moved, and every solid thing stands 2 m or more off every post and off each camp's way in.
- *The camps*: a standard of the Warden's people (`war_banner`, a scenery model of its own, CONTENT.md
  14) either side of each way in with an iron brazier inside each, one behind Orchard Wood's leader
  and one on Ridge Wood's shelf, and one at 1.5 times its size on the open ground 6 m short of the
  wood beside each path's end; the tents' doors turned to their fires, Orchard Wood's first moved 11
  m off the line from its goal to its leader (its boxes with it); two more seats a fire, the stores
  (barrels, crates), an anvil. Ridge Wood's shelf: 13 crags at 0.78 at its faces' feet, square to
  them so that their colliders stand apart, their tops under the lip (the posts shoot over it), its
  south-east corner left as the slope the walk to the ramp passes, and a brazier and stores on it.
- *The Spring*: its five boulders larger (1.2 to 1.35, one a crag), four more rocks 15 to 22 m from
  the Captain on the mouth's side, four at the pool's rim out of the water. Measured (a sight trace
  from 60 units over his feet to a walker's middle, 28 over its own, through the rocks' colliders,
  floor points every 2 m within 28 m): 13% behind a rock (3% before), none within 14 m of him; on
  the line from the mouth a walker is hidden from 16 m out and seen inside it.
- Rejected: a black cloth (from 100 m it vanished against the trunks; rust carries against the
  greens, LOOK.md 15.7); the path-end standards inside the wood's edge (the same); a clearing widened
  so that a camp shows from its path's end (the clearings are the generator's constants, and the
  woods close by design, W13: 6 to 11% of level sight lines open at 60 m). `land check` on the first
  build, the lake and the country finds none of the 4,153 things of the dressing at fault. The
  tables' counts move: two broadleaves of Orchard Wood more where the moved tent's box kept them
  off (`trees.csv`), one reed fewer at the pool's rim (`dressing-strewn.csv`: the rules draw 4,264
  with the designer's trees); the counts and the first, lake and country pins move, the pair's not.

**The watch posts' walls on the mountain** (2026-12-27, package G11; the list's items 5 and 17).
The gates' leaves are the monastery's `gate_leaf` (two side by side a leaf), standing open into
the valley at the West Pass and, when the Narrows open, there; their boxes are gone and the
models stop a body: item 17 holds no more. Where both walls climb the mountain their level
stretches stepped 2 to 3 m at a time, seen from the whole road (item 5). A stretch's top is the
barrier's rule (96 u over the walkable ground within 12 m, over every running jump), 13 to 20 m
over its middle on the Narrows' 30 to 35 degree climb: no table can bury it on ground a body
walks. So `boxes.csv` gives each stretch on ground of 15 to 46 degrees in four pieces (76
stretches, 228 rows more), each piece as high over its own ground as the stretch stood over its
uphill end, and the generator lifts any piece under the rule (212 were): the wall rises in steps
of 0.6 to 0.9 m. On the unwalkable faces at the walls' ends (over 46 degrees, past the mover's
0.7 normal) a crag on every other stretch replaces two of them, which stay as unseen colliders (14
stretches, 8 crags). The beacons stand at 1.4 (their baskets 1.6 m over the merlons), their flames
on the baskets' tops. Measured on the first build: 536 closing solids; 43,766 and 42,198 shots
from reached ground, none out of the land or deep into another zone (the same as before), the
flood's reach unchanged; on the lake and the country the same. Rejected: rock drawn over the
walkable climbs with the stretches unseen under it (a body would walk into the rock before it met
the wall); a top that follows the slope in one solid (the generator's: a wall stretch with a
sloped top is the ask to its coder). The counts and the three pins move.

**Five views more** (2026-12-27, package G11; the views taken again on the tree that holds the
dressing, a table of what each promises and shows kept outside the repository). No view showed a
camp, Ridge Wood's shelf or the Captain's ground near: `views.csv` adds V38 (Orchard Wood's camp from
its way in, 20 m), V39 (Ridge Wood's shelf from where the way in arrives, 25 m), V40 (the Captain's
ground from the hollow's south-west edge, 30 m), V41 and V42 (each camp's standard where its path meets
the wood, 100 m). Of the 42, 20 show what they promise, 19 partly, 3 not; of those 22, twelve are an
eye of this table's to re-place, seven the client's drawing (the air over the far valley, the fall,
the grown cover over a fire, the tower beyond the horizon), one the generator's (the quarry's pit),
two the first build's by design (the Narrows shut, Lake Country bare).

**The Yard dressed as a place people train** (2026-12-27, package G12; the first minute looked at
from the arrival, a list kept outside the repository). From the arrival nothing stood nearer than
60 m, and the rack had no model: its `gm_rack` lent, but a newcomer sent to it saw bare earth.
`dressing.csv` (119 rows more), the masters' shelter (`buildings.csv`, its walls and roof in
`boxes.csv`) and eight fires with their lights (`entities.map.txt`, each over its brazier's bowl or
at its torch's cup) dress it; no post, goal, spawn, rest place or signpost moved, and nothing stands
within 6 m of the line from the arrival to the arch.
- *The rack and the range*: `rack_long` 1.1 m behind the rack's mark with a `weapon_stand` at each
  end, the weapons to the south (the Town's); a `hay_target` 2.5 m behind each of the range's dummies;
  a rail of 17 `fence` lengths on the lane's west side from 5 m past the shooters' line to the butt.
- *Its walls*: benches, a trough, water, stores and small straw ricks along them, out of the line
  from the arrival to the first dummy; a brazier either side inside the Gateway and inside the north
  gap.
- *The rings*: a rail round each at 11 m (the sand reaches 10), open to the north gap and to the
  arch, the middle one open where the street runs through it; benches outside the north wall; the
  masters' shelter (the pack's `quarry_shelter`, its door to the rings) between the wall and the
  west ring.
- *The arch*: a `banner_yard` on each pier's outer face (broadside to the Yard and the Green), a torch
  on each pier's south and north faces.
- *The arrival framed* (the same day, judged on V01's picture: what stood in its near third was 30 to
  70 px high, the Yard read as a plain; 19 rows, six of them moved from the Yard's): within 10 to
  18 m of the arrival a lamp post either side (280 and 303 px high in V01), a stack of crates two
  high on the left and a loaded cart on the right (about 150 and 140 px), then a lesser group at 20
  to 31 m either side (stores stacked two high; a
  bench, water and straw), all 3 m off the lines from the arrival to the first dummy and to the rack,
  6 m off the line to the arch and 3 m off the arrival's spawns. The first dummy stands 18 degrees
  inside V01's left edge, so on that side only a thin thing (the lamp) fits within 12 m.
- Rejected: weapon racks along the walls (a dressing row is no `gm_prop`, so it would not lend:
  a rack that answers nobody was the fault cured on 2026-12-25); banners on the Yard's wall (a
  `banner_yard` is 2.4 m tall, the wall 1.5). `land check` on the first build, the lake and the
  country finds none of the 4,517 things of the dressing at fault; the counts and the first, lake
  and country pins move, the pair's not.

**The Green dressed as a place people trade and live in** (2026-12-27, package G12, the same look).
From each of its four sides five things stood nearer than 60 m: the well, its roof, two benches and
the signpost. `dressing.csv` (97 rows more) and two oaks (`[scatter] single`, as the Green's own)
dress it; no goal, spawn, rest place, signpost or post moved, every solid stands 2 m past a way's
formation, and the market's eight tiles stay bare (the game draws a stall where a keeper stands).
- *The well*: a bucket at its kerb, a trough and bucket 9 m off (outside the rest place's spawns), a
  lantern post at each of its square's north corners (unlit: no light without a fire).
- *The Green*: a bench and a log under the oak, facing the well; a cart and its load on the east edge
  before the market; a hedge (bushes, flowering ones between) along its south edge either side of the
  street, a gap each side; a fence along the road from the West Pass where it comes to the Green.
- *The smithy's front* (the shed is a piece with its anvil, bench and trough inside): an anvil on its
  log and a quench trough out before it, north of the smith's way in; coal in barrels and sacks south
  of it; a woodpile of five logs in two courses against its north wall.
- *The market's edge*: a cart and goods on its south edge, stores at its east end and behind its
  second row, a lantern post at each corner on the Green's side.
- Rejected: stalls or an awning at the market (a stall drawn where no keeper stands; nothing of the
  pack reads as an awning). `land check` on the three lands finds none of the 4,571 things at fault;
  the two oaks stand (`trees.csv`: 77 single trees), one meadow rock fewer where a thing stands
  (`dressing-strewn.csv`: the rules draw 4,263 with the designer's trees); the counts and the first,
  lake and country pins move, the pair's not.

**The mountains round the valley (2026-12-27, package G13).** The walls beyond the mountain
line on the north and the east (outside every zone) were one curtain under one smooth ramp of
a crest: along the ring, two summits in 5.2 km. The valley's last rule (`ground.rs`
`mountains`; its numbers are `[mountains]` of `params.toml`) shapes them, on the nodes
outside every zone whose nearest point of `edge.mountains` lies between the corner with Lake
Country (`border.mv_lc`'s east end) and the corner with Quarry Hills (`border.qh_mv`'s north
end), growing from nothing over 300 m inside either end: the neighbours' mountains and every
zone's line keep their heights.
- *What a body may come to is kept*, by the rule's own reckoning: every node of a zone, every
  node another rule wrote (the Spring's shelf, the hollow fill), every node a flood from them
  reaches over cells gentler than 55 degrees (the mover stands on 45.6 at most); the shape is
  nothing within 12 m of them and grows to its full over the next 60 m. A test holds it to the
  land check's own flood: on the first build without `[mountains]`, every node of a cell the
  flood reaches and two nodes round it keep their quarter units, and the flood reaches the
  same 1,301,174 cells (`nothing_a_body_walks_on_moves_with_the_mountains`; a moved node of
  the Yard is found).
- *The skyline*: the land's integer noise at each node (`ValueNoise`, a seed of its own,
  periods of 360 and 180 m) made into ridges where it crosses nothing, their tops rounded,
  and broad saddles between, moves the ground by up to 90 m either way: nothing on the face
  under 550 m, all of it from 950 m. Along the ring's skyline (the highest ground within 600 m
  beyond the line) eight peaks 375 to 700 m apart, most 100 to 200 m over their saddles (two
  before).
- Measured on the first build: 279,668 nodes of the ring looked at, 263,187 moved, by up to
  90 m, none kept. 4,356 cells of the ring's box became gentler than the mover's floor (ledges
  on the ridges behind the crest), and a flood from the zones' ground over such cells reaches
  no node more than before. `land check` on the first build, the lake and the country: no
  fault, the same triangles reached, the same 43,766 and 42,198 shots on the first build, the
  1,482 tiles meet. The land's tiles: the first build 38,128 bytes more packed (the bare
  land's 3,078,890 to 3,113,428, the pair's 2,908,670 to 2,912,260), the country 38,418 more
  (7,730,337 to 7,768,755), raw the same; the client holds the same vertices (17,671,216 bytes
  about the Gateway).
- Rejected: the noise in a frame along the line (fans of stripes beyond its bends); ridges
  with knife tops (the far ring's coarse cells drew them as teeth on the skyline). The first,
  lake and country pins move.
- *The faces' relief* (the same day, second part): on the skyline's ground, a buttress and
  its gully across the fall line every 200 m (warped by the noise drawn out three times down
  the face, so 100 to 300 m apart): a rounded buttress up to 80 m proud, a gully as deep with
  a V floor, the depth varied by 30 %; counted along x on the faces that look north or south
  and along y on those that look east or west, mixed by the bearing, so a gully runs down the
  fall line. It grows over the first 350 m of height over the foot (the nearest kept ground,
  blurred over 64 m), so that a gully's floor keeps at least two thirds of the face's slope:
  no gully is a way up. It fades to nothing where the face rolls over into the crest (the
  slope from 52 down to 32 degrees) and from 260 to 380 m beyond the line (the ridges behind
  the crest keep their skyline). Measured on the first build: 275,319 nodes of the sheet moved,
  none kept, the flood the same; 6,211 cells of the ring's box gentler than the mover's floor
  (snow-holding gully floors and ledges), none reached from a zone's ground; two tiles of the
  east wall's face to half units (37 on the first build). `land check` on the three builds: no
  fault, the same reach and shots. The tiles over the base: the first build 59,799 bytes more
  packed (the bare land's 3,124,829, the pair's 2,922,530), the country 60,092 more
  (7,790,429, 0.8 %), raw the same. Two check heights on the east wall's face, 16 and 20 m
  beyond the hollow fill under it, are the land's now (the test's comment lists them).
- Rejected for the relief: the noise of the skyline turned into knife gullies (on the
  plateau's ridges it drew creases, on the face nothing the far ring's 64 m normals keep);
  plain value noise across the fall line (runs of one sign a kilometre long); a frame along
  the line smoothed (its nearest point sticks at each bend's vertex: stripes); the relief
  faded in by the distance from the foot (the faces are 250 to 320 m deep and 700 m high: a
  fade by distance left their middles at half).
- *Not done: a foot of talus cones* (the brief's third part). The cones would stand on the
  valley's own ground at the walls' feet, where the woods, the Spring and the camps are: the
  valley's kinds would have to wear `bo_scree` on them (`kinds.rs`), its trees thin on them
  and the reference's tables of trees and strewn things change (`trees.csv`,
  `dressing-strewn.csv`), and the check heights of the Spring's and the eastern fill's
  transects move on ground a body walks on. Each is another seat's file or a rule this
  package keeps.

**Eleven views re-placed** (2026-12-27, package G12; the 42 taken again on the tree that holds the
heart's dressing, the valley's fog at 0.000007, a table kept outside the repository). Of G11's twelve
eyes to move, `views.csv` takes new ones for V02 (the Yard from its north-west corner: from the
north-east the butt filled the frame), V05 (the market from the Green's east edge, 32 m: the Green's
oak filled the old eye's third), V08 (47 m from the gate), V11 (6 m into the garth from the pier it
stood against), V12 (the herb garden from its south-west corner, the fishpond on the right and the
church beyond), V15 (the mill bridge from the bridge path, the mill beyond, 47 m), V16 and V17 (the
farms from beside their paths at 60 and 55 m), V22 and V24 (the watch posts from their roads at 70
m), V29 (the Spring from its path, 82 m); V07 keeps its eye, from which the tower now shows pale at
1.5 km in the thinner air. A body starts on the ground (a raised start falls to it), so every eye is
a walker's. Of the 42, 32 show what they promise, 8 partly and 2 not; the partly and the not are the
client's drawing (the air over the monastery at 600 to 900 m in V18, V26 and V37, which the thinner
fog did not cure; the forge's fire by day, the grown cover over a fire, the fall, the horizon), the
generator's quarry pit, and the first build's shut Narrows and bare Lake Country.

**The Yard's ground worn by use (2026-12-27, package G14).** The Training Yard was 106 by
84 m of one packed earth: two thirds of the arrival's first frame one dirt. The heart's
packed earth (`bo_yard`: the Yard, the rings' ground, the smith's plot, the banks) takes two
kinds more by a rule of `kinds.rs` (its numbers `[yard]` of `params.toml`), decided at each
cell's middle (a cell is 4 m):
- *Hard-trodden earth* (`bo_trodden`) within a half width of lines drawn from what the
  tables say happens there: the heart street from 6 m outside the Gateway's middle through it
  to the arch's (one or two cells across, its middle wandering by the land's noise so that it
  jogs between columns); from the first spawns to the rack's goal, the range's goal and up the
  range's lane to its farthest dummy; from the first spawns to the arrival's goal (the
  dummies' ground); from the north gap to each side ring and on to the arch (the rails'
  openings). And within 5 m of the point 2.5 m before each dummy, of the rack's and the
  range's goals, and within 13 m of each ring's middle round its sand (the rails at 11 m).
- *Thin worn turf* (`bo_yardturf`) inside the walls (the Yard's stretches in `boxes.csv`)
  where dx dy / (dx + dy) is under 6 m and the noise (dx, dy to the nearer wall either way):
  one or two cells along a wall, three or four deep in a corner; broken within 10 m of a gap
  in the walls and within 2 m of a box or a thing of the dressing standing in the Yard (not
  the weeds along the wall's foot, which it joins).
- *What a body does is the same*: kinds only, so no height, solid, goal, spawn or post moves
  (the walked-ground test above holds), and neither kind is a road's (`ROAD_KINDS`): the ways
  of minds and bots cost on them what they cost on the yard. Rejected: the trodden line a
  road's kind (the street's line to the arch would be right, a ring's floor and the ground
  before a dummy wrong, and the costs of the ways would move). The street's two short pieces
  between the level areas (north of the Yard's gap, south of the arch) stay its road.
- Measured on the first build: of the valley's 1,190 cells of packed earth, 171 trodden, 101
  turf, 918 the yard's; `land check` on the three builds: no fault, everything it reports the
  same but the bytes; the tiles' packed bytes 174 more on the first build (7,402,102 to
  7,402,276), 185 on the lake, 174 on the country, raw the same. The first, lake and country
  pins move, the pair's not. Not done: the mill's yard and the smith's plot (their lines
  from a door to a gate are a rule more each).

**The west wall joins the mountains' rule (2026-12-27, package G14, second part).** The
west wall's valley face is the valley's own ground (zone `mv`) between its border with
Quarry Hills and its floor, so the ring's rule, which moves only nodes outside every zone,
left it a smooth curtain. `[mountains] west` gives it the relief (not the skyline). Measured
first: the crest lies on the border in the north (600 to 640 m) and up to 70 m inside the
valley in the south (430 to 500 m), and where the face is steeper than the keep it is only 40
to 80 m across, a tenth of the ring's faces.
- *What moves*: the valley's nodes within 300 m of `border.qh_mv`, between its ends (growing
  over 300 m inside either), none within 8 m of the border (the crest where it lies there,
  and the seam with Quarry Hills' ground: no node of another zone moves), the relief growing
  over the next 40 m. The keep is the ring's (its seeds the zones' nodes but the face's,
  what another rule wrote, and the face's nodes within 12 m of a solid: the West Pass's walls
  run on into the steep ground), with a margin of 18 m and a fade of 12 (at 12 m the land
  check's flood came within three nodes of moved ground at the face's foot), and no growth by
  height over the foot (the nearest kept ground is as often the crest as the floor).
- *Its kinds, trees and strewn things stay*: a node of the face moves only where every cell
  it touches stays steeper than 45 degrees before and after; a node that would make one
  gentler goes back, until none does. Without it the face's new gentler cells took a tree
  and four rocks more (the counts of designer 1's tables would have moved).
- Measured on the first build: 52,891 nodes of the face looked at, 7,791 moved, by up to
  68 m; `land check` on the three builds reports what it reported but the bytes; the tiles'
  packed bytes 4,763 more on the first build (7,402,276 to 7,407,039), 4,775 on the lake,
  4,779 on the country, raw the same. Eight check heights on the face (1,660 to 1,740 m
  east, where no body walks) are the land's (the test's comment). The first, lake and
  country pins move.
- *Review RV10* (the same day): the walked-ground test keeps three nodes round a reached
  cell (the rule's 12 m; two before), and the same comparison on the country is an ignored
  test beside it (run: 3,638,711 cells reached, no kept node moved, no node of another
  zone, the flood the same). The skyline and the relief add: the rule moves the ground by up
  to 151.9 m up and 160.3 m down, not the 90 and 80 m of each part said above. The relief's
  two fades (30 m from the kept ground, 120 m to its reach) are numbers of `[mountains]
  relief` now.

**The pin** (`assets/land/valley/pin.txt`, `land build first --pin`): of the land with the
pieces whose maps are built; a piece's map that changes moves it, and the package that changes
it takes the pin again. Built twice from two places, the same bytes.

**Measured** (release, load 32, 2026-12-25 03:00; the shells came after, 65,173 bytes more,
and the fishpond's kerb step, 57 bytes fewer: 7,257,374 bytes, the pin 0x45ac7a5c868511ff):
the build 4.1 s; 1,491 files, 7,192,258 bytes; 41,006 solids (3,905 drawn as themselves), 47,587 instances, 508 places. By zone (the
tiles a node every 16 m of which lies in the zone, packed): Quarry Hills 167 tiles 1,050,320
bytes, the City 146 tiles 396,477, Monastery Valley 134 tiles 1,441,485 (1,689,676 raw), the
bare land 1,061 tiles 3,078,890. The valley's tiles are the pair's per tile twice over: its
trees and their trunks are most of them. With the dressing's placed things (2026-12-26):
41,005 solids (3,866 drawn as themselves), 47,658 instances, 494 places, 7,258,025 bytes, the
pin 0x49d0d55d431a1c7e; with its strewn things too: 41,729 solids, 75,980 instances, 7,632,689
bytes, the pin 0xddd4ad507222f30f; with the buildings and the decks: 76,004 instances,
7,633,235 bytes, the pin 0x73058abdac12e831 (the pair's, with its raised gate,
0x32c7d3f7ac3d53f3); with the church's light on top of them (2026-12-26, the pin taken on
the tree that holds both): the pin 0x410f31e464f1f9d4.

**Where the land differs from the tables** (each by the land as built): the six barriers the
rule raises (above); the 96 weirs' sills (not in the table); the two spawns moved out of
solids; the 38 solids and 14 props the dressing replaces; the goal beyond the Narrows left out; two trees by the tiles' half units and the
reference's rounding; the understorey at 150 a hectare where the table carries 40; the four
check heights and two fixed points of Lake Country (bare in the first build); the fishpond's 30
nodes raised at its kerb (the reference cuts them 0.70 to 1.04 m lower).

**The journey on land** (2026-12-26, package K9; study W6 1, 5, 7 and 8, its nine decisions
taken as it recommends). The newcomer's first half hour played in the valley, beside today's
Town, which keeps working on `main` untouched until the switch-over: the switch is which stack is
started. Nothing the Town plays by changed (`journey.toml`, `trials.toml`, the words).
- **The stack** (`scripts/dev/land-stack.sh start --journey`, BUILDING.md). The first build is
  served under the zone id the journey names, `town`, and under the map name `town`: a trial's
  `map` is read against the zone's map name (the hub's `zones.rs`, the zone's own), and a land's
  map name is its directory's, so the stack serves `target/land/town`, a link to the first
  build. W6's D8 (keep the id `town`) taken for the map name too; rejected: a flag for a land's
  map name (a second name for one directory, and the client finds a land by the name its zone
  gives), and the trials' `map` changed (rows the Town plays by). The Dungeon and the Arena stand
  beside it as map zones, started with play.sh's doors. A new character arrives at the
  Gateway's eight `first` spawns; the valley's people are its places (22 creatures stand: the
  masters, the dummies, the smith, the two camps; the Captain waits for his row); play.sh's
  five sellers are stood on the Green's stall grid and keep their stalls there. On land a
  keeper of a stall keeps it at the land's market nearest to where newcomers arrive (the
  Green's, not the City's 3 km off); a land's other bots walk or wander, as before.
- **The bots on land beside the bots in the Town** (2026-12-27, package K19). A stroller
  (`--behaviour stroll`) on a land walks its legs by the land's tiles as the minds do (a place
  picked near home is sought on the ground there), wary of the land's creature posts that fight,
  within the Town's leash (420 units); a keeper of a stall walks to its tile by the same tiles.
  `gm-bot --land DIR --market X,Y` names the market a keeper keeps its stall in: the stall grid
  nearest that point, from its tile nearest it on (the Fine Goods seller in the City's Great
  Market: `--market -15200,-11200`, its tile 15,15); without it the grid nearest where newcomers
  arrive, as before. The tests' own court (`gm_bot::court`): a land of four by four tiles of
  1,024 units carrying the valley's keys (the Gateway's first spawns, the Yard's dummies, rack and
  four masters, the Green's well and rest place `r1`, the market's grid, the smith at his forge,
  the altar, the Dungeon's door, four houses), so that a bot's, a zone's or a mind's test on land
  runs without the first build; on the first build the same tests run ignored, with `GM_LAND`.
  On the first build of 7db2c9fa: the newcomer's way from the Gateway to the Dungeon's door
  1,383 m (77,557 nodes looked at) and to the altar 1,934 m (1,028,946), both within
  `LONG_EXPANSIONS`; strollers from the walkers' four spots, Bojan's and two Gateway spawns walk
  three minutes each, keep their leash and never come within 220 units of a master. Rejected: a
  leash of its own for the land (the switch-over's spots keep the Town's "no master sees one"
  2,380 units off), and a market named by a key (a stall grid has none; a point needs no new
  field in the places' table).
- **The gates' land form, and the offline crowd on land** (2026-12-27, packages K19 and K23).
  `LAND=1` starts check-items, check-party, check-smithy, check-look, check-web and check-sound
  on the first build as the zone `town` (`target/land/town`, built when missing); without it
  every gate is the Town's, as before; `stage.sh journey` on a land stack takes
  `journey-land.conf`. The offline client's crowd (`--crowd N`) stands on a land's ground where
  the client stands on one, in front of `--crowd-at` or else the body's `--start` (a land's bare
  map has no floor: the crowd drew nobody); headless, a body on land is lit by the sun and the
  dome as in a window. Seen once at 1920x1080: 48 of 48 standing on the Green south of the
  well. Rejected: the land's first spawn as the crowd's place (the Gateway, where the look
  gate does not look).
- **The bot plays the journey on land** (`gm-bot --behaviour journey|home|yard|test` in a zone
  on a land). A newcomer reads the land's places as it reads a map's (its posts, goals and
  `first` spawns) and walks the land's tiles as the minds do (at the land's cost of an edge,
  roads at half), building its own tiles as a way asks for them. A goal farther than 2,048
  units is walked along a long way planned once, toward a point ten nodes on: from the Yard to
  the Dungeon's door 1,266 nodes, 926,506 expanded in 2.5 s (release), most of them inside the
  Yard's walls, where a heuristic that must allow for roads at half the cost is weak. Rejected:
  the far goal handed to the fighter's navigator (its search stops at 200,000 nodes; from inside
  the Yard it gave up and the bot ran into the wall for ten minutes) and the coarse graph (every
  tile of the land flooded first: minutes). Told where to go next (`--travel-to`), on land it
  walks to that zone's `gm_travel` and asks within 40 units of its middle; on a map it asks
  where it stands, as before. On land it walks to the rack itself: the valley's `rack` goal
  stands 144 units from its `gm_rack`, beyond the 120 units a rack reaches (the Town's stands 64
  off), so a player at the marker is not lent a weapon either: a fault of the valley's tables,
  left to their package. Run on the journey's stack (release, load about 1): the first blow
  4.5 s after the arrival, the Yard passed and booked, a sword lent at the rack, the walk from
  the Yard to the door 40,305 units in 2 minutes 20 s, the travel into the Dungeon asked there.
- **Where a character arrives on the land** (W6 5.1 and its E4). One that comes from a zone
  behind a door (the hub's record of its place is that zone's: the join now carries the zone a
  position of another zone belongs to, read from the claim, no change of the wire; the hub's
  claim names it since 2026-12-27, HUB.md 3.2: until then it cleared it, and the arrival at the
  door, tested in the zone alone, never came through a real hub) stands at
  that door: the spawns keyed `from:<zone>` (the valley's nine `from:dungeon` in the quarry,
  facing out), or for a zone whose id is a copy, `from:<its id to the first '-'>`; spread over
  them as arrivals are; the zone's log says `how="door"` (the journey's gate, below: back from
  the Dungeon 201 units from its door's middle, at a `from:dungeon` spawn). One with no place of its own here that
  comes from no door (a character that played elsewhere, or whose place is no place to stand
  and has no rest place near) arrives where newcomers do, at the land's `first` spawns, the
  Gateway; until then it stood round the land's first spawn, which in the first build is the
  pair's (Quarry Hills' West Pass). A zone told `--arrive-at` keeps its places; a body that
  joins with no hub, a bot on its own, arrives as before. One that left the land comes back
  where it left, as before (a return, section 5). 2026-12-27 (package K13; review RV8,
  finding 1, its second cure): "near" is 512 m on the ground's plane (`SAVED_PLACE_REACH`). A
  saved place that is no open ground and whose nearest rest place is farther counts as no place:
  the character arrives where those with no place do, not at a rest place across the country.
  The bound is what a body can have been pushed or have fallen from where it stood, with room:
  the valley's rest places lie at most 816 m from their nearest neighbour (r9), so no walked
  ground of the valley's middle is more than about 408 m from one. The first cure, clearing the
  saved place of every character whose `pos_zone` is `town` before the land is served as `town`,
  is the switch-over's. 2026-12-27 (package K15; review RV12, finding 2): the bound holds only
  outside every zone of the land. Inside a zone a saved place that is no open ground is put at
  the rest place nearest to it, however far: the "408 m" above did not follow from the gap
  between rest places (the Lower Farm lies whole up to 631 m from every rest place, 53 % of the
  Old Quarry, where the Dungeon's door stands, up to 802 m, and each outer zone has one rest
  place), and the Gateway is no place to send a character that lost its ground in the quarry.
  The Town map's coordinates lie inside the City's zone (it spans about 48,000 units each way
  round the land's origin), within 512 m of the Great Square's rest places for the most part,
  so the bound never kept them out of the City: clearing them at the switch-over is their cure.
  Rejected: a larger bound (an outer zone's single rest place is kilometres from its edges).
- **Travel into a map behind a door is taken at its door, on land** (W6's D6). The zone honours
  a travel into a zone the land has a `gm_travel` into (or into the zone a copy's id names) only
  from within that door's reach on the ground's plane, the rule the client's prompt reads;
  elsewhere it says "Walk up to the door of the Dungeon first." (a new row of the words,
  `said.travel_at_the_door`). On a map, and into a zone the land has no door to (the Arena, until
  the City's door stands), from anywhere, as before; the way home out of the Dungeon is the
  Dungeon's and stays as it is. Rejected: the refusal in the client's travel card alone (a
  client is not the rule). 2027-01-01 (TB-63): the City's door stands, so the Arena is gone to
  on foot (decision 10 of monastery/DECISIONS-2026-12-30.md), and the words say so wherever the
  land has a door to a place: the objective ("Its door is in the City: go there on foot.") and the
  Journey page, whose Travel button is off with that reason. The client reads the land's zone the
  `gm_travel` stands in (`HudMarks::foot`); on a map nothing changes.
- **Peace for the unbound, in the wild, on land** (W6's D4 and E15, the architect's yes of
  2026-12-27). Until it has performed the Rite, a character's body neither hurts nor is hurt by
  another player's body: no blow, bolt, area's pulse or harmful status lands between them, either
  way, its own party's included; a boon still does. It is gm-core's `Player::peaceful`, read in
  the one check of who spares whom (`Zone::spared`, which the switch "No friendly fire" of
  MATRIX.md 26 brought): two players' bodies, either at peace, are spared both ways, and nothing
  of it is told, as nothing is of a spared blow. A creature's blows land as always, and a
  creature's body (party 0) is at peace with nobody. The zone sets it from the journey's `bound`
  at the arrival and at every new reading, on land in a wild zone only; a map, or a zone of teams
  (the Arena), sets nothing. Rejected: a second path beside `spared` (two rules for one question,
  in the damage path another session works in). Rejected for now: bodies at peace walking through
  each other (W6's second rider). Who passes through whom is the movement pass's, which the client
  predicts; it would need the flag on the wire, a change of the protocol for a later package.
  Until then two bodies at peace block each other as any two do. 2026-12-27 (package K13, the
  architect's decision of that day: an untouchable body in the monastery's gate is the worse
  fault): taken. Two players' bodies, either at peace, walk through each other, as a commander
  and its companions do; the client is told by a free bit of the status mask (PROTOCOL.md 7.5).
  2026-12-27 (package K13; review RV8, finding 6): a companion follows its commander's peace. It
  is at peace while its commander is (`commander != 0`), read in the same check: no flag of its
  own to keep in step. Until now a bound player's blow on an unbound leader's companion landed,
  the squad's grievance followed, and the leader stood by untouched. 2026-12-27 (package K15;
  review RV12, finding 4): in who hurts whom, not in who walks through whom. Only players' own
  bodies walk through each other for peace; companions collide with each other (one squad's
  too, PROTOCOL.md 7.5) and with every body but their own commander, at peace or not, so a
  newcomer's lent squad stands as four bodies and not in one spot. Party mates' own bodies, one
  of them at peace, still walk through each other. Rejected: only one squad's companions
  colliding again (another newcomer's squad would then stand inside this one's).
  2026-12-27 (package K13; review RV8, finding 4): a cleanse is no harm. The one check is asked
  for a bane only (no boon and no cleanse), so a wash lands at peace, and under "No friendly
  fire" too, where until now Purify and Healing Spring washed nobody but the caster.
  2026-12-27 (package K13; review RV8, finding 2): a body at peace is no shield and no healer in
  others' fights. Where a blow, a bolt or a harmful area chooses its targets, a body at peace with
  its owner (or one not yet in) is passed over: it takes no place among a blow's targets or an
  area's `max_targets`, and a bolt flies on through it. No help (a boon or a cleanse) passes
  between a body at peace and one that hurt or was hurt by a person within `PVP_REST_MS` (five
  minutes), either way. A body that only spares its own side ("No friendly fire") is not passed
  over: a bolt still stops at the friend it meets (MATRIX.md 26). What a body threw goes with it
  when it leaves the zone, as its swings did (review RV11, finding 2): a bolt or an area whose
  owner is gone was asked of nobody's peace, and it kept hurting after its owner left; kept with
  the owner's flag remembered at the throw was rejected, as that leaves a leaver's damage going.
  What only helps is no harm (review RV11, second rank): a packet of amount 0 (Mend's bolt, which
  carries a Regen) is asked only the switch of "No friendly fire", not peace, and a bolt that only
  helps is not passed over, so Mend heals a mate at peace (each status it carries is asked again
  where it lands); a harmful area that also helps (the Briar Patch) gives a body it passes over
  its help all the same, outside its `max_targets`; and "fought lately" for the help rule is any
  hit between two players' bodies, companions included (`strife_at`), so a body at peace hardens
  no squad in its fight with a person. The rest's `pvp_at` (SKILLS.md 2.3) is not changed.
  The help rule asks the one who struck, not the one struck (`strife_at` is the striker's alone):
  one blow of a stranger on a newcomer's friend does not shut the newcomer's help for five
  minutes. And the look passes over what a bolt passes over (review RV11, finding 7): the eye's
  ray that aims a bolt and chooses whom a homing bolt follows, and the point an area that only
  harms is laid at, pass over a body at peace with the owner or not yet in, so one close in front
  does not turn a bolt from the foe behind; an area that also helps (the Briar Patch) is laid at
  the first body's feet as before. The client's own aim does the same since 2026-12-27 (K12):
  the camera's ray (`re_aim`) meets no body whose status mask carries `PASSES` (the bodies the
  zone says the own one walks through for peace), where it stopped at them while the zone's
  passed over. 2026-12-27 (package K15; review RV12, finding 3): a squad is
  one side in the help rule. A companion's hit on another player's body marks its commander too,
  and a companion counts as having fought lately when its commander has, so a body at peace
  heals neither the commander whose squad fights a person nor the squad of a commander who does.
  A bane that lands between two players' bodies marks who laid it, as a blow does, though it
  does no damage (a Taunt, a Weaken); the one it is laid on is not marked. Rejected: asking every
  companion of a commander at each help (a walk over the squad for every boon, where one mark at
  the hit does it).
- **Peace in the Dungeon, behind a switch** (2026-12-27, package K13; review RV8, finding 5). A
  wild zone that is a map keeps peace for the unbound too when it is started with
  `--peace-for-unbound`: the Dungeon on the land's journey stack (`land-stack.sh --journey`) is,
  so a bound player who passed the Yard cannot kill newcomers at its threshold. Today's Town stack
  (`play.sh`) starts its Dungeon without it until the switch-over. The gates that keep the unbound
  in the valley (W6 4.4) are still the switch-over's.
- **Not yet in** (2026-12-27, package K13; review RV10, finding 1). A session's body that has run
  no frame yet is not hurt, takes no bane of another body's (a boon still lands, and so does a
  bane the zone puts back, one it carried out of its last body), is nobody to a mind and is passed
  through by every body; all of it ends with the first frame its client sends (the first that
  comes, not the first that runs: one frame sent again and again stays the queue's reserve and
  never runs, and the body was out of harm for good, review RV11 finding 1). A browser's client
  sends no frame while it fetches its land, so the wait still covers it; one that sends nothing
  is put out at the first-input limit as before. From the Welcome to the first frame
  its player has not seen the world: natively 0.3 s, in a browser on land seconds to tens of
  seconds (the land is fetched first), and a bound character set down beside a camp was dead
  before it. The zone's keeper says it of every session's arriving body, on a map as on land
  (gm-core's `Player::waits`, `waiting()` while no frame has run); a test's or an offline game's
  body is in from the start. The wait stays bounded by the session's first-input limit, 120 s,
  after which the session ends as before; holding the first frame back gains nothing, the body
  cannot act either. The client is told as it is of a body at peace (PROTOCOL.md 7.5). Rejected: the client sending a frame
  before it has the world (it would then stand in a world it cannot see, the fault itself).
- **A gate that opens by the journey** (2026-12-27, K12; W6 4.4, its E5). A `gm_gate` of a
  land's places (`gm_land::gate`): `key`, `origin` and `size` (its bar, an upright box across
  the road, as a `gm_area` is written), `needs` (the trial whose pass opens it; none: being
  bound), `inside` (the land's zone it closes, `monastery_valley`; none: the one its bar's
  middle stands in). It opens to a bound character that has its trial: the Narrows with no `needs`, the
  West Pass with `needs "spring"`. While it is shut to a character its bar is a wall to that
  body alone (`collide::sweep_ward`, as a shut room's line was): the zone sets the bars from the
  journey the hub reads (`Zone::set_gates`, at the arrival and at every reading), and the client
  from the journey the zone told (`keep_gates`, every frame, as its prediction's wards), so the
  two agree to the bit (`gm-land/tests/gates.rs`; the zone's hold in gm-core's
  `a_gate_shut_to_a_body_holds_it_in_the_zone`). Its leaves are props of the places whose `when`
  names the gate (a `when` names a zone or a gate): `locked:<key>` the shut leaves at G11's
  shut yaws, `open:<key>` the open ones; the client counts an open gate's key among what is
  open to the character, as the Arena's. The leaves are no solids: the land's build makes none
  of a prop whose `when` names a gate (`things::Builder::props`; the Arena's portcullis and
  every other `when` keep their boxes), and `land check` faults a solid of the land that
  stands in a gate's bar (review RV13: the shut leaves were solids for every body, so the
  Narrows opened to nobody; on the test land since, bound, through the Narrows to 330 units
  past the bar and through the West Pass with `spring` passed, held there without it, and
  unbound held at the Narrows). **The net under the walls** (review RV13, second finding: a
  body with the Leap went round the bar over the Narrows' wall's west end, 41 of 1,125 ways
  tried): once a second the zone puts back a body found out of the zone that every gate of
  it keeps the body in (`gate::keeping`: an unbound one, outside Monastery Valley; a bound one
  without `spring` is not kept, the Narrows being open to it and the way round with them), at
  that zone's rest place nearest to it, and tells it the nearest gate's sentence; out of
  every zone (the world's edge) counts as outside; a map has no gate and asks nothing. The
  walls' ends themselves are the designer's. Within 5 m of a shut gate's bar the tracker says its
  sentence (`said.gate_narrows`, `said.gate_pass`: a `said` row is no family the words table
  finds by a key at run time, so the client names the two gates' keys, `narrows` and `pass`).
  **Today's stacks shut nobody**: no land's places hold a `gm_gate` until the switch-over's data adds the two rows, moves the open
  leaves from `dressing.csv` into the places with `when "open:<key>"` (a dressing row is drawn
  for everybody, and `land check`'s dressing faults a shut leaf that stands in an open one left
  there) and adds the shut ones with `when "locked:<key>"`; until then a gate is a test's
  table. Rejected: a clip with a prompt that sets the body on the far side (W6's cheaper
  answer: a gate that cannot be walked into reads as a wall, a prompt at it as a door that
  is not one); a solid of the land per character (the land's world is one for every body);
  the open leaves hidden per character among the tiles' instances (the trees' draw knows no
  character).
- **A place says its name** (2026-12-27, K12; W6 2.2, its E6; BUILDING.md's vocabulary
  promised it). The `gm_area` the own body comes into is named once in the banner lane, for
  the 3 s a zone's name stands ("You arrive at the Yard." in the log), and kept in the corner
  beside the zone's: "Monastery Valley · The Yard". The area is the first in the places'
  order that holds the body and has a `place.<key>` row (as the first box wins for fog, so
  the church inside the monastery); leaving one for none says nothing, and on arriving in a
  zone only the zone's banner speaks. On a map too (the Town's Yard and Range). The zone in
  the corner is the land's region the body stands in (`land::zone_said`, 2.4), as before:
  the switch-over's case 56 asked for that, and it keeps the last region outside every one.
  Rejected: the area in the arrival's banner beside the zone (two names at once for one who
  has just come).
- **A person who sits** (2027-01-02, TB-339). A `gm_creature` block may say `"pose" "sit"`
  (or `"pose" "kneel"`, which a creature's row says with `kneels = true` for every post of
  its kind): a word of the post, so that one pilgrim sits on a bench and another stands at
  the door (gm-server's `world.rs`, `poses_of`, read beside the posts; `Director::pose_posts`).
  The zone holds him in that stance from the first tick as a scene holds its cast
  (`anim::SIT`, the rest pose of LOOK.md 13.15), on whatever is under his post: his origin
  stands over the seat and the stance's drop sets him on it, so on a bench (its top 17 to 18
  units, solid) he sits on its top, neither floating nor sunk, and with no seat under him he
  sits on the floor. He turns to nobody and walks nowhere (a posed person's `stops` are left
  out); `E`, his name and his line are as for any person, at a seated head. Seen on the
  Training Yard's watchers' bench with a pilgrim posted for one run: one knee up and a hand
  on it, leaning back, his feet on the bench: a man sitting on a bench, beside a standing
  one. It is not a guest at a table, whose legs hang under it: that pose is no stance of
  ours and would need one drawn (a chair's sit). Rejected: turning him to a player (the
  whole seated pose would spin on its seat); standing him up (no one has drawn the rise from
  a seat); a word of the row alone (the same kind sits in one place and stands in another).
- **A person who walks** (2027-01-02, TB-295). A still `npc` may be given a round of stops
  (`Director::walk_rounds`, by his spawn's place; the first stop is his post). On the land
  they are the key `stops` of his `gm_creature` block: the stops after his post, apart by
  `;`, each `x y z`, `x y z yaw` or `x y z yaw secs` as the land's other keys are written
  (`"stops" "98620 110300 9040 180 30; 98700 110150 9040"`); his post, its origin and
  angle, is always the first and is not written again; a stop that reads as none of these is
  left out (gm-server's `world.rs`, `rounds_of`, read beside the posts, and handed to the
  director when the zone's minds are made). Three of the house's eight walk, each near his
  office so that a newcomer sent to him finds him: the gardener along his own gap between
  the planted rows, to the west walk and 15 m east, so that his post looks along the whole
  round (on the garden's north walk, his first round, the tall rows hid him 60% of it); the
  cook in the cloister's kitchen, its passage, 4 m outside the passage's south door and
  back to his hearth (within 11 m; the fishpond, 240 m off, is left out); the carpenter
  inside his dressed yard, between the scaffold, the timber, the cart and his bench, 7 m
  north and 8 m west of his post. The land's places are all that moves (the pins of the
  first build, the lake and the country; no tile and no count). He stands his
  time at a stop facing its way (his post's where it gives none), walks to the next at a
  man's walk, about 1.5 m/s (the mind's `amble` along the grid, round bodies in his way),
  and so round again. A stop's time is its own or drawn from the zone's seed, 20 to 40 s,
  counted in ticks; a stop he does not reach is given up after a minute of walking. A
  player before him stops him as he stops a person at his post (the same `people::faces`
  and pace of turn), and he walks on when she has gone; his walking time stands still while
  she keeps him. He stays a still `npc`: his encounter is quiet, nobody is told of him, no
  mind fights or chases him, no room's order counts him. On land the ground of his round is
  held for the minds, a circle round his post out to his farthest stop and 8 m more, and his
  stops are places of the grid. Measured with `land_minds_cost`'s valley (sixteen lent
  squads, 30 s a run, load 22 to 37, the same binary by turns), three brethren each given a
  square of stops 12 m a side: the held tiles 6 (7.2 MB) without them, 8 (9.7 MB) with them;
  the director's tick mean 692 and 645 us without, 651 and 693 with, the same within noise.
  *Found on the way:* on land the mover's friction is always the doubled one of a leading
  edge over a drop, because its probe starts in the ground and gm-land's trace answers a
  start in the ground with a fraction of 1 (the map's trace with 0). A walk's wish alone (48
  of a speed of 290) then never gets a body past 7 units a second; the walker wishes for
  twice a walk's speed while he is slower than a walk (`people::pace`). Whether the probe or
  the land's trace should change is not this package's (it touches every body's feel on
  land): it is card TB-335, and whoever mends it takes `people::pace`'s doubled wish out
  again (a walk's wish is then enough, and the doubled one overshoots a little). Rejected: a walker as a new kind of creature with a mind (his encounter would be a
  fight somebody is told of); the stops on the spawn itself (every post of every test and
  map would change for three people).
- **A person who stands at his post** (2027-01-01, TB-293). A still `npc` has no mind; the
  director gives him a yaw a tick (`director/people.rs`). He turns to the nearest living
  player within the reach `E` speaks at (160 units, `NPC_REACH`), at half a turn a second
  (the simulation takes a body's yaw from its frame as it is, so the pace is the director's;
  a mind turns at 720), and keeps the one he faces while that one stays within reach, so
  that a second player as near does not turn him to and fro; with nobody near he turns back
  to his post's way. Companions and creatures are nobody to turn to; a dummy, still and no
  person, faces its post. The turn is the zone's: every player sees the same, no message
  says it and the client pays nothing. Its cost: the players are collected once a tick and
  each person looks at those alone. Measured with `land_minds_cost`'s valley (sixteen lent
  squads, the valley's 29 posts, 93 bodies, 30 s a run, release, the build before and the
  build after run by turns at a load of 23 to 28, Ryzen 9 9950X): the director's tick mean
  790 and 801 us before, 761 and 852 after (medians 623, 652; 633, 675), the same within
  the machine's noise. Rejected: a turn each client draws for itself (bytes in the browser
  build, and two players would see a man face two ways); the mind's pace (720 a second
  reads as a needle).
  A person whose row says `kneels = true` (the sacristan, TB-291) turns to nobody: from the
  first tick the director holds him in the kneel as a scene holds its cast (`Zone::stage`
  with `anim::KNEEL`, once; the stance every client is sent), on the floor under his post
  and facing its way. Held so, he is still solid to every body, his name and `E` are as any
  person's (the client's), minds do not see him, and a scene takes only its own cast and
  lets go of its own alone; where one of its marks falls on him, that mark is taken for not
  free, as with anybody standing there. Rejected: seating him as the Sparring Master sits
  (SKILLS.md 2), which every client draws as the rest since 2026-12-26 (LOOK.md 13.15); the
  kneel at an altar drawn by each client, gone since that day. *(2027-01-02)* The name over a
  seated or kneeling body, the words said over it and the numbers over its head stand 28
  units lower than a standing man's, as a crouched one's stand 22 lower (`crouch_drop_of`):
  the sacristan's hung a head over him. Seen so, a kneeling man's name is drawn only where
  his head can be seen, as anybody's: from before the sacristan the pew before him hides it.
  The sacristan kneels in the church at his post (TB-291's, 385 units from the altar's
  point); the Rite's scene played at that altar takes its own cast and leaves him on his
  knees, through it and after.
  The brethren's look (`monk`) has an idle of its own: empty-handed, arms folded into the
  sleeves (`anims.toml`, a row of the look for `hold = "empty"`); one who holds a tool
  stands in the tool's stance as anybody does. A look's row cannot tell one brother from
  another who holds the same: the empty-handed stand alike.
- **A person who speaks** (2026-12-27, K12; W6 3, its E7). `E` at a creature of `npc` whose
  role has a line (`person.<role>.hello`, or a watchman's two) and keeps no shop (the smith
  stays his shop), within the smith's reach, shows its line over its head for as long as the
  Yard's teacher's stands (5 s); the prompt is `person.<role>.prompt` ("Talk to the
  watchman"). A watchman's line is by the gate nearest him: `hello_shut` while it is shut to
  the character, `hello_open` once it is open (on a land without a gate, open once bound).
  Seen on the test land at the Narrows: bound, "The road is open. Mind yourself out there.";
  unbound, "Nobody goes through until the gate opens for them." The miller, the farmer and the
  porter say their `hello`. Rejected: the line in the toast lane (it is the person's, and
  stands over the person as the teacher's does). *(2027-01-01, TB-294)* Beside an altar that
  would refuse the Rite (a stage before it not passed) the person comes first, so Sveti Ćiril
  greets a newcomer at the church's altar; the altar is offered once the Rite can be begun
  (START.md 3.2). *(2027-01-02, TB-326)* Of two or more in reach, the one the body faces
  (within 45 degrees of its way, the most faced of them), else the nearest, where the first
  in the list was taken before: with two in reach `E` often spoke to the one behind. The
  prompt, `E` and a click on a person go through the one choice (`speaker_in_reach`,
  `one_faced`), so they agree; a click asks for the one clicked. Rejected: the nearest alone
  (a player turned to a man 4 m off would hear the one at his elbow behind him).
- **The journey's gate on land** (`scripts/check-land-journey.sh`, BUILDING.md). One fresh
  Soldier, a newcomer's own account, from creation to the Rite on the journey's stack, fresh in a
  directory of the run's own, judged on the hub's books and on what the zone told the bot as the
  Town's gate judges, which is not changed: the starter kit, the Dungeon shut to a newcomer, the
  first blow at the Gateway, the rack, the Yard's master, the Dungeon Road to the door, the
  travel in, the Dungeon's four fights, the bind at its altar and the Signature, the Dungeon's
  clock taking it home, and the arrival at the Dungeon's door. The Town's 300 s for a try in the
  Town is not this one's: the valley may take 600 s (`LAND_LIMIT`), its walk being 1.3 km where
  the Town's was 88 m. Run once on the tree of main a2a1bc37 with this package (release, load 8
  to 27 from other work, Ryzen 9 9950X): 39 of 39 steps; 667 s in all, 1.54 km walked in the
  valley before the Dungeon, the Warden felled at the first go in 129 s of fight, back at the
  Dungeon's door 201 units from its middle.
  On a base before main's pull request 344 the Warden reset four times in 700 s; the Town's gate
  for the Soldier alone, on the same tree as the land's, passed every step (503 s).
- **The church's altar binds** (W6's D1; the Rite's pointer moves to it at the switch-over, not
  now). The zone and the hub read no map for an altar: a character with the journey to the
  Warden behind it, stood in the nave, walks to the church's `gm_altar`, is given a ready card
  and binds there (the Rite on the books, its Signature woken, the Arena opened). Not yet: a
  way into the church for the minds' navigation (and so for the bot) from outside; the tiles'
  flood finds no floor in the nave's west end, so from the Gateway the long way gives up at its
  2,000,000 nodes, though `land check`'s own flood reaches the altar. The switch-over needs it.
  2026-12-27 (package K11): found and cured. The nave had its floor all along (a probe set 68
  units over the floor finds no node, `nearest` looks 56 up or down); the fault was the
  search's estimate (section 7, COMPANIONS.md 7). A newcomer bot placed on the Green with the
  journey to the Warden behind it walks 1.66 km to the altar and binds there (the slot's stack,
  `--journey`; its long way 1,431 nodes, 756,531 looked at).
- **The valley's places held clear of its camps** (`land check`, W6's E19). Every spawn (a
  newcomer's, a rest place's, a door's), goal and the ground of a road's kind (the minds'
  `ROAD_KINDS`) must stand beyond the sight of every post of a creature that comes for whoever
  it sees (a sight above none: not a dummy, a person or a Sparring Master, who fight only who
  strikes them) and beyond its camp's leash and 256 units of the camp's anchor (the director's:
  the middle of its posts, or its boss's post; measured from the middle, which is the same for
  every camp placed today: men alone, or the Captain alone); a goal of the
  camp's own name is its stage's and stands by it. The other half of E19, every goal, rest place
  and spawn reached on foot from the first spawns, is the places' check (234 of 234). On the
  first build (release, load about 8): 2 camps, 6 posts, 155 spawns and 20 goals clear, no road's
  ground within reach (the paths to the woods end 117 m and 92 m off); the whole check 12.0 s.
  The Captain's post waits for his row, and with it his clearance. 2026-12-27 (package K11):
  with his row, 3 camps and 7 posts, every spawn, goal and road's ground clear of them.
- **The valley held against the order, and what its tables cured** (2026-12-27, package G18).
  The whole valley was held, item by item, against the owner's order and W6. The table has
  147 rows (109 stand, 35 in part, 3 not) and is kept outside the repository as "Monastery
  Valley held against the order". Pictures were taken from a walker's eye on the first build.
  The tables now hold five cures; nothing else moved.
  - The altar faces the nave (`angle 180` on the `gm_altar`). A character set before it stands
    up the nave facing it, as W6 1.1 means, not beside it facing north.
  - The Porter stands 6 m west of the gate's axis by his lodge, facing the gate. Before, he
    stood on the court's road, 1 m off its centre and 15 m inside the gate.
  - Two posts stand where a way forks and none stood:
    - **S12**, where the spring path (the way to the Captain) leaves the east path west of
      the footbridge: Spring, Upper Farm, Monastery.
    - **S13**, where path.lower leaves path.bridge 140 m east of S8: Lower Farm, Upper Farm,
      Orchard, The Green.
    Each arm follows its way's 30 m (W8's rule).
  - 2026-12-31 (board card TB-262): on a newcomer's first walk, from the training ground to
    the Dungeon's door, no post named the Dungeon its tracker names, and from about 250 to
    650 m the way ran in the forest with no post or landmark. S6 outside the gate and S7 in
    the court have an arm "Dungeon" (S6's down the cart track, S7's back along the church
    road to the gate), and **S14** stands halfway along the cart track in the wood, 4 m north
    of its line (1 m beyond the formation; the way has no fork there): Dungeon, Monastery.
  - 2027-01-01 (TB-262's follow-up, with TB-209): S4 at the quarry's mouth, the walk's last post
    87 m before the door, named the Old Quarry only; it has an arm "Dungeon" on the Old Quarry's
    bearing along the Dungeon Road (110.1 degrees), its fourth, over the three it had.
  - Two rest places for the parts of the valley that had none. Each is a campfire with two log
    seats and nine spawns, in W6 5.1's form:
    - **r12**, at the south wood's south edge. The south-east floor lay 1.0 to 1.4 km from any
      rest place.
    - **r13**, on the quarry's north-east rim. The north lay up to 1.1 km from one.
    Of the walkable ground (25 m apart, under 40 degrees and 400 m), 99% now lies within
    about 660 m of a rest place, where it was 1,110 m, and 14 ha lie beyond 600 m, where it
    was 116 ha.
  - The Dungeon's door is marked from the road by two of the Warden's people's standards
    (`war_banner` at 1.5, G11's path-end form). They stand either side of the Dungeon Road
    where its cutting begins, 5 m off its line. Before, the door showed only from inside its
    cutting; from the quarry's mouth only the top of its front showed, 137 m off.
  No model is new. `land check` is green on first, lake and country. The counts took the
  posts' 7 signs and 11 props, the 18 spawns, 4 log seats, 2 standards and their 6 colliders.
  `views.csv` adds V43 to V54, the landmarks it had no view of: the three shrines and three
  campfires beyond V26 to V28, the two new rest places' fires, the standards from the
  quarry's mouth, the two new posts, and the Rite's place before the altar. The review set
  is 54 views.
  Left to others:
  - the tower lost against the grey mountains (the client's far air);
  - the quarry's faint faces, and the court's bank that hides the church from the gate (the
    generator);
  - the `gm_sound` things that no code reads (sound);
  - the stages and gates that wait for E5 and E8.
  Rejected:
  - a larger crane: true scale, and 18 m would still be 12 px from the Green;
  - a rest place for every 500 m: few and meaningful (W6 9.1);
  - a "Cloister" arm on S7: its path leaves 8 m from the post.
- **Shapes of the valley that did not read** (2026-12-27, package G19; the generator's
  `valley/shapes.rs`, each rule from a table of its own in `params.toml`, skipped without it).
  - **The Old Quarry is a wound in a hill** (`[quarry_shape]`). The land gives the quarry a
    slope of 1 in 20, so its faces were 5 to 9 m and seen edge on: from the Dungeon Road
    520 m out the meadow before the pit hides everything under 284 m at the rim, and the rim's
    own ground stood at 288 to 297 m (a sightline over the ground, metre by metre). Now a hill
    is raised behind the arc of the rim that looks down the road to the Green (raise only,
    before the quarry's cut; full from 75 to 140 degrees about the pit's middle, nothing at 55
    and 160): level at 311 m out to 30 m from the rim, then down at 1 in 4 to the land. Its
    back wall is cut in two lifts of 14 m with a bench 6 m wide at 297 m, the brink 19.8 m out
    from the rim, 2.3 m before the crane (whose model now stands on it at 311 m). Every face of
    the pit stands steep (3 in 1) from where W5's toe ended, the toe cut away, so a face is one
    steep cell of the 4 m sheet and wears `bo_quarry`'s pale rock from foot to brink, the
    benches its pale scree; a natural node more than 2 m over a quarry node beside it is the
    quarry's too, so no face's top cell wears the dark `bo_rock`. From the road halfway the
    back wall shows as a pale stepped band up to 30 px high and 410 px wide under the north
    wood (1920 by 1080), where nothing showed; from the Green 20 by 200 px. What moved: 2,521 nodes raised (up to 21.5 m) and 523 lowered
    (up to 3.0 m, the toes), all within x 1,824 to 2,320 and y 3,492 to 3,884 m; 692 cells of
    another kind; the land 1,667 bytes smaller; wood.04 19 trees and 18 bushes fewer, 4
    strewn rocks fewer (their tables and the counts follow). No solid moved but the crane's
    model. The rest place r13 (at 50 degrees), the door, its spawns, the works and the floor's
    things are where they were; `land check` reaches every place on first, lake and country.
    Rejected: deepening the pit (from the road the meadow before it hides a deeper pit as
    much); a new ground tile (the land wears 31 of its 32); one face of 28 m (a cliff, not a
    quarry's benches).
  - **The Old Quarry's top, and its faces' feet** (2026-12-27, package G25; `[quarry_shape]
    crest_wave` and `talus`, `[scatter] quarry_top`, each skipped without its table). The
    hill's top was a ruler's line over the back wall and bare, and every steep face met its
    floor in a sawtooth. What holds now:
    - *The top line is broken.* Humps over the crest along the brink, by the length along the
      rim, from the land's integer noise: a slow wave of up to 7.0 m over 64 m and a roughness
      of up to 1.5 m over 16 m (raise only; a hump stands to 24 m from the rim, then falls 1
      in 2 to the hill's own top and back, which it meets 52 m out at the most). The amplitude
      is by the picture: from the Dungeon Road 520 m out a metre is 1.25 px and the wall of
      28 m 35 px, so a hump of 5 to 8 m is 6 to 10 px of it, and 11 to 18 px from 300 m. On
      bearings 58 to 134 degrees (full from 76 to 118): from 144 wood.04 stands on the top to
      the brink. Nothing within 8 m along the rim of the crane, whose stance stays 311.0 m.
    - *A thin stand on the top.* 76 trees (the woods' oaks and broadleaves) and 121 of scrub
      (bushes and young broadleaves) by the woods' draw and the trees' keep, on the hill
      outside the rim to 80 m from it and not in a wood nor within 6 m of one: 45 in 100 cells
      of 10 m by the brink to 80 in 100 at the back, where it meets wood.04; none within 7 m
      (scrub 3 m) of a node of the quarry's, so no trunk hangs over a brink. The valley's
      instances: 38,184 to 38,381 of the 65,536 a zone may hold.
    - *An apron at the faces' feet.* Against the foot of each drawn line's face, on that
      line's floor: 1.4 to 3.0 m high at the foot and 8 to 11 m out over the floor (two noises
      along the line, so its outer edge is no line), hollow towards its toe, under 40 degrees
      between any two of its nodes (a body walks it); raise only, after the faces and before the ways (a way or the
      door's cutting cuts through it). None where the face behind stands under 2 m (the pit's
      open south and east), and no corner of a cell of natural ground moves.
    What moved: 181 nodes of the hill raised (the most 6.7 m, its steepest natural cell 30
    degrees) and 673 of the floors (the most 2.8 m); none lowered; the country 7,848 bytes
    larger. No tree, rock or thing that stood moved (one on the hill rose with its ground),
    and no check height: the wave ends before the check
    heights behind the wall (from 61.8 m out), and the apron leaves a gap of about 15 m at the
    inner step's north-west foot, where the check heights' line across the quarry crosses it
    (`talus.clear_m`). Rejected: the apron in the spoil's kind (`bo_scree`: from 250 m and
    farther the client draws the ground at a coarser step and a darker apron 8 to 15 m wide
    becomes a row of dark teeth along the wall's foot; it wears the quarry's rock,
    `spoil_kind = false`); an apron narrower than two cells (single raised nodes, a row of
    pyramids); humps on the hill's back as well (they would move the check heights there and
    the wood's ground). The wave's seed is one of six in thirty that leave the strewn rocks'
    table as it is (a hump's back is 27 degrees, and the slopes' rocks are strewn from 20).
    Not cured: faces under about 4 m on the pit's east side keep their teeth (an apron a
    third of such a face's height does not hide them), and so does the gap above.
  - **The Dungeon's door reads from the quarry's mouth, and the way out from the door**
    (`[door_way]`, after the cutting's cut, cut only). The Dungeon Road climbed from 252.0 m at
    the quarry's mouth to a crest of 255.5 m where the cutting began and went down 3.5 m to the
    door's sill: from the road the crest hid the door's front but its top (from the mouth,
    137 m off, the top 3 m of its 9), and from the door (a character's eye at 254.2 m) it hid
    the way out and the valley. The crest is cut away: the floor of the road and the cutting is
    at most 252.5 m (at the door's spawns it was under that and stays), and the cutting opens
    towards the road: as it was within 15 m of the door (6 m either side of the axis, sides 3
    in 1, its front and spawns untouched), its floor widening to 14 m either side and its sides
    laying back to 1 in 1 by 60 m from the door. The cart track leaves the new floor at 252.5 m
    and climbs at 8% to its own profile (55 m on), W5's cut banks beside it. The door's whole
    front now stands at the end of the cutting from S4 and from the mouth; from the door the
    level floor runs out to the standards, and the slot over it, twice as wide (about 11
    degrees), shows the valley's far side and its mountains. The near valley floor stays
    under the floor's edge (500 m off it lies 20 m and more below the eye): seeing it would
    need the road's profile lowered by about 10 m for 300 m, rejected. Rejected too: raising
    the door's front (it does nothing for the view out of the door); a narrow head (6 m
    either side keeps S4 and the standards where they stood, but leaves a slot of 6 degrees).
    What moved: 356 nodes lowered (up to 6.4 m on the splayed east bank), none raised, all
    within x 2,256 to 2,348 and y 3,280 to 3,436 m; 230 cells of another kind; the land 61
    bytes larger; S4 (its post and three arms) and the two standards down with the ground to
    the floor (84 and 100 units), x and y as they were; a rock of the meadows fewer. The
    cutting's fixed point is 252.5 m, twenty check heights of the road into the cutting are
    the land's.
  - **The Dungeon's door: its portcullis drawn up, its top on what is drawn** (2026-12-31,
    board cards TB-57 and TB-159). The portcullis stood edge on, one bay at yaw 180 in an
    opening that runs along x: a bar down the middle of the arch. It is two bays across the
    opening now (at 72,208 and 72,272 units, yaw 90), drawn up 140 units over the sill (their
    foot at 8,204 units, as the Arena's raised grille stands over its lowered one), their teeth
    under the arch's head and the rest in the masonry, clear of a walking body. The door's model
    stood 50 units over its colliders (its crown at 8,402 units, the boxes at 8,352): the two
    piers, the block over the opening and the back built into the face reach 8,402 now, so a
    body on the door's top stands on what is drawn. `land check`: 0 faults on first, lake and
    country, and the flights' report as before (the whole range 20,524, 20,524 and 19,344
    cells beyond the line; on the mover the same ways out by kit); the land one prop and one
    collider more (the second bay).
  - **The church from the court: the infirmary moved, no cut** (the architect's decision). G18
    read "from the court the church is hidden by a grass bank". Measured, the land does not
    hide it. From every point of the court but its north edge, the ground hides 0.8 to 1.2 m
    of the west front's 18 m and 0.8 to 1.5 m of the tower's foot. Between the court and the
    pad the land rises evenly (about 3.5%). The court's 2.4 m north bank hides the church only
    from its own foot, where G18's picture was taken. What hid the tower from inside the gate
    (all but its spire), and the front from the gate itself, was the infirmary behind the
    guest hall. It now stands on the court's west side as W10 5.9 words it ("by the gate and
    west of the court"): turned along y at (2,872, 3,390), its door to the court, its floor
    the ground at its middle (279.76 m), clear of the precinct wall, the lodge and the barn.
    From inside the gate (N11) the west front with its door and the whole tower now stand over
    the court; from just inside the gate too, where neither showed. Nothing else moved: no
    node, no count; the bot's walk from the Green to the altar still passes. Rejected: a cut
    (a ramp, terraces, the court's level: under 1 m more of the church from the gate, and
    the infirmary would rise with the court); moving the infirmary 10 m east (from the gate
    itself the tower would stay behind it).
  - **The ways out hold a jump with every moving body skill** (`[barrier_moves]`, review
    RV13 finding 2). A newcomer Huntress jumped, pressed the Leap in the next frame and came
    down beyond the walls by both gates and over the piers beside their bars (tops 97 to
    154 u over the ground); a jump and the Leap rise about 218 u. The closing barriers' rule
    now also takes each move at its speed towards the barrier and its speed up as it leaves
    the ground (the numbers from the mover and `assets/content`): a running jump at the
    fastest body's 330 u/s and hasted at 413, a jump and the Leap at 730 and 590 (hasted 813),
    the Dash at 900 and the Bull Rush at 700, each with a jump before it (270 up). From every
    floor within 17 m (where a jump and the Leap reach the top of their flight) the top
    stands 32 u over the highest arrival: the floor's highest corner, the tuck's 14 u and the
    flight's height at the barrier, up to the top of the flight while the body still rises
    (it slides up the face). A walked slope adds one clip to a move given once (`up sin^2 +
    v sin cos`). A held move's slide up a slope is not counted. That is the mover's fault:
    the Dash's speed is set every frame and clipped into the ground every frame. Measured on
    the first build with gm-core's own movement, it rose up to 804 u from a slope of 25 to 30
    degrees and 1,886 u from a face of 60. No height stops that, so it went to a coder as the
    mover's own package. Once a dashing body follows the ground, the Dash may rise by no more
    than the jump before it, 45.6 u (59.6 tucked) over the floor it leaves, the number this
    rule holds it to. The rule holds the ways out: the passes' walls, piers, shut block and
    grille, and the two field walls. The precinct's wall and gates close nothing to the
    outside and keep the running jump's rule.
    What moved: no ground, only tops.
    - The passes' wall stretches: 338 raised (by 219 u on the mean, 311 u at most).
    - The field walls: 29 raised (206 u on the mean, 345 u at most).
    - The gates' piers: by 112 to 140 u, to 8,007 u at the West Pass (8.3 m over its sill) and
      6,050 to 6,054 u at the Narrows (9.2 m over their ground). By the gates the walls stand
      about 7 to 9 m, under the towers' 11 m and parapets.
    `land check`'s barrier shots now include a jump with the Leap in its next frame (at 80, 240
    and 400 u, standing and tucked, square and 20 degrees off) at every side that faces the
    valley; the probe's Leap is held to the content's by a test. Before: 112 faults on first,
    102 on lake and on country (1,227, 886 and 886 shots over a wall). After: none on any of
    the three. Since 2026-12-27 the shots run at the fastest bodies' speeds by gm-core's own
    formula (MATRIX.md 6), 379 u/s and with the Leap 356; until then at 330, which is only
    agility 25. The rule above and the walls are as they were, and still no shot crosses. The bar of each gate must now cover the opening up to the piers' tops (the
    switch-over's data). Rejected:
    - counting the floors up to 40 m: on the climbing parts it asked 15 to 33 m (a Leap from
      beside an upper stretch onto a lower one's top), where 17 m and the margin hold the
      Leap's shots;
    - an invisible wall;
    - a face cut before the walls' ends (the Dash would be launched harder from it).
  - **The rule against the mover's real numbers** (2026-12-27, package G22). The rule's slope
    term clipped the jump into the floor's plane (`up sin^2 + v sin cos`, only where that is
    more than its own up). At 37 degrees that is 256 u/s for a running jump, under its own
    270, so the rule counted 45.6 u (59.6 tucked), as on level ground. The mover does
    otherwise (`movement.rs`): on the ground it clips the walk into the floor, which gives it
    `v sin cos` up, and the jump adds its 270 to that. K18 measured this ramp jump at the
    Narrows' wall ends: 97.9 u over the floor left (144.5 tucked, with a skim up the slope
    the rule counts from the higher floors), the feet at most 100.9 u over the ground under
    them. Every move now leaves a floor rising towards the barrier at `up + g sin cos`, `g`
    the walk before it (330 u/s, 413 hasted, the Leap's too): 428.6 u/s and 114.8 u (128.8
    tucked) at 37 degrees. The Dash had been left out of the slope term (`held`): its slide
    up a slope could not be stopped by any height, so the rule asked of it only a jump's
    45.6 u. Since K18's cure (docs/SKILLS.md 3.1) a dashing body follows the ground, so the
    Dash and the Bull Rush ask what the jump before them asks. That is what the `held` case
    was for, and it is gone. The Leap asks more from every floor, so neither decides a top.
    A pass's barrier no longer counts the ground under its own line as a floor (the code had
    counted the ground under the stretches beside it). It counts the floors on both its
    sides: `land check` shoots into the valley as well as out of it. A first version counted
    the valley's side alone (W13's text: "on the zone's side and along it"). It held only
    because the table's old tops still stood over the outside's floors, so it was withdrawn
    the same day. The architect's decision (A), the same day: the valley's two ways out
    (its pass walls, piers, block and grille, and its field walls) hold a body LEAVING it
    only. Whoever stands outside them is bound and may walk in through the Narrows' gate at
    any time, so a jump over them into the valley takes nothing the gate would not give. A
    pass's barrier counts the floors on the valley's side again (beyond its inner face), and
    `land check` takes no shot that comes down in the valley from another zone for a fault
    (it counts them: 1,497 on lake and country with the glacis below, 0 without it). Every
    other barrier of every zone keeps both ways. Rejected (B), holding both ways: twice the
    earthworks, on the neighbours' side, for a wall nobody needs to be stopped by.
    The rule's speeds (2026-12-27, package G24, the architect's decision): no body's speed
    is written by hand in `[barrier_moves]`. A move names its body, the fastest or the
    fastest with the Leap, and the generator takes that body's run from gm-core as `land
    check`'s shots do (`probe::fastest`, MATRIX.md 6: the Whelp, 379 u/s; the Hunter and the
    Huntress, 356). So the running jump runs at 379, hasted (Quickening's 1.25) at 474; the
    jump and the Leap at 356 + 400 = 756, hasted at 845. A test goes over the content's
    bodies, each with every free point in agility, and over Quickening's haste, and fails
    when a body outruns a move. Against the 380 / 475 / 780 / 875 the branch had written by
    hand (agility 25 on the reverted (258 + 4 agility) line), nothing rises: 38 of the West
    Pass's 144 stretches and piers fall by 11 u on the mean (15 at most), 48 of the Narrows'
    233 by 12 u (15), and the tallest stay 23.5 m and 23.2 m over their ground. The piers
    stand at 8,143 u (the south one 8,108) at the West Pass and 6,184 u (the east one 6,172)
    at the Narrows. `land check` on first, lake and country: 0 faults. Rejected: agility 43
    (`Attributes::MAX`, 456 u/s), which no body of the content reaches (its floors and thirty
    points stop at 39); numbers kept in the params with a test beside them, a second source
    that a change of the formula leaves behind (#437 did).
    Measured (`land build country`, solids standing 3 m or more over their ground): the
    Narrows' tallest stretch stays 26.0 m. By the gates the walls and piers stand 3.5 to 4 m higher, from the
    raised road's banks (1 in 2, rising along the walls to the gateways). The piers now
    reach 8,133 u at the West Pass and 6,172 u at the Narrows, so the switch-over's bars
    must reach these. `land check` on first, lake and country: 0 faults, every barrier shot
    held. Rejected: keeping the clip (it is not the mover's sum); counting a ramp jump from
    a slope that falls towards the barrier (the walk's lift points away from it).
    2026-12-30 (board card TB-125; the cold review RV16, finding 7): the shots stopped at
    13 m and none ran hasted, while the hasted Leap is at the top of its flight 20 m off.
    `land check`'s barrier shots now launch a jump and the Leap, plain and hasted
    (Quickening's 1.25), from 2.5, 7.5 and 12.5 m and from where each flight is at its top
    at the side: about 17.9 m, hasted 20.0 m. They also launch a hasted running jump from its
    own top (5.5 m). Each distance is `probe::flight_top_u`: the run times gm-core's jump and
    the Leap's up over gm-core's gravity, and a body's half width. A test recomputes each
    from the content and gm-core, so a number written by hand fails it. On first, lake and
    country no shot crosses (74,168, 88,026 and 94,902 shots at 64 ticks a second). The
    country's check takes 25.1 s, against 23.4. The rule's own reach (`reach_m`) stays 17 m
    by hand. Derived the same way (20.0 m), it raises 263 of the ways out's barriers: the
    pass walls by 51 u on the mean and 108 at most, the field walls by 78 and 155. That is a
    change of the land, so it goes with the walls' own card (TB-86), after the ground beside
    them has moved. Rejected: counting the floors to 40 m (above).
  - **The valley shut** (2026-12-27, package G22, review RV14). `land check`'s flood runs
    through the open gateways and found no way round the walls. A newcomer on foot walked
    round the Narrows wall's west end in 209 s and off the south-west corner in 50 s, both
    bars set. `land check` now floods the valley with its gateways barred: each `gm_gate`'s
    bar, or, while a land has none, the box of each gateway's two piers. Cells are 32 units.
    The flood starts from every spawn inside the valley. A body stands where gm-core's
    player hull, let down onto the land, rests on a plane whose normal's z is 0.7 or more. It
    goes to the eight cells round it up a step (18 u) and a floor's rise. It drops any
    height. It slides down ground it cannot stand on, the steepest way, to where it stands.
    A cell more than 12 m past the valley's line is a fault. On first, lake and country it
    reaches 6.0 million cells and none beyond.
    The walker's two ways are the mover's air climb. Pressing into a face it cannot stand on,
    a body's 30 u/s of air control is clipped into the face. At 64 ticks a second that lifts
    it by `30 tan - 12.5 tan^2` u/s against gravity on every face under 67.4 degrees: 18 u/s
    at 50 degrees, as measured on its way. The check reports that flood too (a body gets onto
    any plane of normal z 0.385 or more): 3,655 cells beyond the line in 68 places, nearly
    all of the south edge among them. That flood is reported, not a fault: the cure is the
    mover's, as K18's was for the Dash (branch `world/no-air-climb`, 2026-12-27). It becomes
    a fault once that cure is on `main`. Rejected: closing it by land (every face of the ring
    cut over 67 degrees); the reviewer's flood (any step of 0.9 per cell, standing where the
    hull is not in a solid), which walks across faces no body stands on.
    2026-12-27, later (board card TB-79): the flood's slides that end in a low place between
    faces are put to gm-core's mover, and a cell where a body is held is a fault ("the
    valley's low places", 4): 1,375 cells, 9 held, behind the Dungeon's door; with the block
    behind the door 1,366 and none. The flood's count is 6,000,974 cells (23 fewer: the
    block's footprint).
    2026-12-28 (board card TB-125; the cold review RV16, finding 3): "the valley shut, 0
    beyond" was green while a stack shuts nobody in, and would have stayed green with the
    gates' rows written wrong. What the line is worth is now said and held. With no
    `gm_gate` row the check says **NOT SHUT BY GATES** (the piers' boxes stand in for the
    bars; no land of `main` has a row: they are the switch-over's data). A `gm_gate` row the
    zone would leave out without a word (no key, no origin, a size with no depth on an axis),
    a seventeenth row, and a gate whose `inside` is written and names no zone of the land
    (one with none takes the zone its bar stands in, as above) are faults; so are
    rows that are there and do not make the valley's two gates, no spawn in the valley to
    start from, and a flood that reaches under half of the cells inside the valley's line
    where a body stands (its spawns shut in a pocket; it reaches 6,000,689 of 6,085,256 on
    the country). A land with the valley's inputs and no zone `monastery_valley` is an error,
    no longer a row of zeros. Rejected: a fault for a land with no gate's row at all (every
    land of `main` would be red until the switch-over; the day its rows are written that
    line becomes a fault: a line of the card World 7); a higher floor than half (a terrace
    cut off on purpose would redden a rule that is about a pocket).
    2026-12-30 (board card TB-125; RV16, finding 6): a gate's bar is held to its piers. The
    bar is all that stands over the opening. A bar under its piers' tops is cleared by a jump
    or the Leap between them while the flood and the net call the gate shut. `land check`
    finds each bar's piers: at each end, the solids beside it that reach out past the end
    within a body's width, the one the end lies in or else the nearest. It faults a bar whose
    top is under a pier's top. A bar that meets no solid at an end is said, not faulted: the
    flood finds any way round it. On the switch-over's first rows (bars to 6,100 and 8,000 u)
    it faults both: today's piers stand at 6,184 and 6,172 u at the Narrows and 8,144 u at
    the West Pass. The flood now bars a cell with a gate's bar only where the bar's box meets
    the body standing there, not over its top or under its bottom. The piers' boxes that
    stand in for a land with no row still bar every height. No land of `main` has a row, so
    nothing changes on them (6,000,648 cells on first). Rejected: the rule's own top for the
    bar's footprint (the piers stand by it); a fault for a bar with no pier (review RV13's
    test land has none, and the flood judges the way round).
    2026-12-30 (board card TB-125; RV16, finding 5): the flood flies. It only walked, so a
    ledge from which a jump or the Leap clears a face or a wall was not seen. When the walk
    has reached all it can, a body jumps and presses the Leap, hasted. This is the fastest
    body with the Leap (845 u/s forward, 590 up, from gm-core and the content), which goes
    farther and as high as any other jump. It flies from the walk's reached cells to cells
    not reached where a body stands. The flight rises to its top (231.6 u over where it
    leaves, tucked) over any place within 20.0 m, where it is at its top (finding 7's
    `probe::flight_top_u`). Farther, it comes over a place falling, at full speed, out to
    40.1 m back at the height it left. A body leaves from reached cells in 16 headings at
    shares of the range, at most 32 to a cell, because a run-up starts back from the edge.
    The flight is traced in six pieces and down with gm-core's player hull, and a gate's
    bar stops it only where the bar stands in its way. The walk goes on from where it
    lands, for up to eight rounds. Each flight from inside the line to past it is put to
    gm-core's own mover (the jump, the Leap in the next frame, tucked), and the check says
    how many bring a body to stand more than 2 m and more than 12 m past the line.
    **What `land check` holds, and what it only says** (the orchestrator's decision, the
    same day). Two floods run on the same cells. The flights within 20.0 m are held: a cell
    more than 12 m past the line is a fault. The flights' whole range is only said, in a
    line headed NOT A FAULT YET that gives the count of cells, the places and the mover's
    count, and names the board card TB-86 (the valley's closing walls). TB-86 turns it into
    a fault with one line, `WHOLE_RANGE_FAULTS` in `land/check.rs`; a test holds both sides
    of that switch.
    Today, on first, lake and country, walking alone reaches 6,000,648 cells and none past
    the line. Within 20.0 m the flights find one way out: the Spring's shelf beyond the
    line, from the walked west rim of the Captain's hollow (1,254 cells beyond in 3 places
    of 64 m about (3,680 to 3,808, 4,064 m); 24 of the 26 crossing flights take the mover
    out). The land's cure is TB-232, below. On the whole range, 23,509 cells beyond the line
    in 30 places on first and lake, 22,329 on the country. 3,292 of the 3,307 crossing
    flights take the mover more than 2 m out. The places: the south-west corner (about
    1,312 to 1,504, 1,248 to 1,440 m), the West Pass (1,504 to 1,632, 2,784 to 3,040 m),
    the Narrows (2,528 to 2,784, 1,440 to 1,504 m) and the Spring's shelf. At the walls the
    flights start 19 to 38 m off, on ground that rises along a climbing wall, 3 to 20 m over
    the floor of the wall they cross (walls 4 to 23 m tall), and come down beyond a lower
    stretch: the case of the walls' rule that counts its floors to 17 m (finding 7, "counting
    the floors up to 40 m", rejected above). The country's check takes 26.5 s, against 23.4
    before this card.
    Not in the flight: the Dash and the Bull Rush (they follow the ground and rise no more
    than their jump), a knock, a body on another's head, a ramp jump's lift up a slope, tops
    of solids over 64 u as floors, drifting on past a face's top, and drops farther than the
    range. Rejected: flights from the edge's own cells only (beside a wall a flight is low at
    the wall; the made land's test found its way out only along a corner); flights within
    20 m alone (a place 30 m off at the height left is reached with 5 m to spare, and the
    mover does it); the mover for every cell (it judges what the flood calls out).
    2026-12-30 (board card TB-232): **the Spring's shelf stands over the Leap.** The shelf
    lies beyond the line, at 360 m, and a body leapt onto it from the walked west rim of the
    Captain's hollow (above). A rule of the generator now raises it (`[spring] shelf
    over_flight_m = 0.5`, `ground.rs` `shelf_over_flight`). Every node of the shelf stands
    0.5 m over every flight onto it from a floor of the valley within the flight's whole
    range: the hasted Leap of `check::Flight`, tucked, at its top within 20 m and falling
    out to 40.1 m. A floor here is any node of the valley on a triangle a body stands on,
    the cliff's top by the line among them, which a flight from the rims reaches. The rule
    raises 255 of the shelf's 317 nodes, by up to 11.23 m; on the land's rounded heights the
    least margin is 0.50 m (a test recounts it). Nothing a body walks on moves. Within 20 m
    no flight crosses the line any more, and the whole range's ways out lose the shelf's
    five places (20,611 cells beyond in 25 places on first and lake, 19,431 on the country).
    `land check` is 0 faults on first, lake and country. Moved with it: nine check heights on
    the shelf (+2.3 to +7.0 m), its fixed point (363.12 m), the pool's bank triangles that are
    no floor (58, from 49), and the pins of first, lake and country. Seen from V29, V35 and
    V40: the fall, the pool, the cliff, the hollow and its boulders all show as before; the
    skyline over the fall's lip stands higher and saw-toothed, and the fall is narrower at
    its top. Rejected: cutting the valley's floors down under the flights instead (34 nodes
    of the hollow's west and east rims, by up to 11.23 m). That is fewer nodes, but it cuts
    walked ground beside the valley's third fight and the rim that V40 shows, and the next
    cards reshape that ground.
    2026-12-31 (board card TB-233; the tester's cold read of TB-125): **the shut valley's
    flights are flown on gm-core's mover, with the kits a character really holds.** The flood
    flies one hasted Leap, with Quickening's 0.25, which no Leaper holds. A body does more: a
    run up a slope lifts its jump (669 u/s up after the Leap, where the flight has 590); Tail
    Wind hastes by 0.4; Blink works in the air; the Leap goes again once its cooldown has run.
    A Huntress with nothing but her Leap stood on the Spring's shelf, 24.3 m past the line,
    where the check said shut. What faults does not change in this card.
    *The kits* (`land/kits.rs`) are read from the content. Every character one can make is
    read: each body with every free point in agility, each control style, no element or each
    one, empty hands or each weapon with its Essence in it, every cell open. For each, the
    kit is its sheet as gm-core compiles it: the moves of its actives that carry a body
    (`MoveSelf`) and the haste it puts on itself. Beside them, the largest haste one character
    puts on another. A kit is flown unless another covers it: one that leaves the ground at
    least as high and as fast (or, faster, whose flight rises over it only lower than the land
    round the valley falls), with a Blink and a Leap wherever it has one. On the content of
    the day, 5,040 characters give 24 kits, and four are flown. Alone: the Huntress with a staff
    of air (Leap and Blink, 356 u/s); with a spear (Leap, her Tail Wind's 1.4); and the Whelp
    with a staff of air (Dash and Blink: the Dash's 900 u/s is faster than the unhasted Leap's
    756, so past a fall of 62 m it flies farther). With an ally's Tail Wind: the Huntress with
    a staff, hasted. A skill the content adds or changes moves the kits; no kit's number is in
    the tool.
    *The flights* (`land/flights.rs`, the tester's harness on these kits) leave from the cells
    the held flood reaches inside the line, in the 16 headings that point outward. A body runs
    from 2 m back at full speed, or leaves from rest as the held flight's aimed one (all, 0.6
    or 0.3 of its speed). It jumps and presses its Leap (else its Dash) in the next frame, and
    in half the flights again each time gm-core's cooldown has run. It presses Blink at half
    the rise, at its top, or not at all. It tucks from the second air frame and holds forward
    until it has stood half a second, on `crouch_step` and `keys_move` at 64 ticks a second; a
    kit with a Dash is flown on `step_mover` itself, whose dash frame is gm-core's alone. A
    way out is a body that stands more than 2 m past the line, not in deep water.
    *The report* gives, for each kit, its flights and its ways out by where they cross the line
    and where they stand (places of 64 m), the farthest, and how many cross within the held
    flights' 20.0 m of where they leave. Those would be faults by the held rule. They are said
    as NOT A FAULT YET until a card turns `MOVER_FAULTS` in `land/flights.rs`; a test holds
    both sides.
    *Two scans* (the orchestrator's decision, the same day). The everyday scan flies from within
    30 m of the line, a cell every 2 m to 20 m and every 4 m beyond, and its line says so. The
    long scan is `land check --band M`, every 2 m to M metres. A change that raises ground
    within 150 m of the valley's line, or touches a wall, a gateway or the Spring's shelf, runs
    `land check --band 150` on the country before it is handed over and gives its numbers:
    what holds a flight is the face it meets, not the distance.
    On the country, over 60 m, the tester's counts are the check's, flight for flight: a plain
    Leaper 143, Tail Wind 784, Tail Wind and Blink 1,033, all without a second Leap. With it
    the check counts 3,192 against the tester's 3,198. He pressed it once at a fixed frame
    (96); the check presses it when the cooldown has run (97), and again at each cooldown
    after. The everyday scan, on lake and country: the Huntress with a staff, alone, 950 ways
    out; the Whelp 194; the Huntress with a spear 1,307; with an ally's Tail Wind 1,784; on the
    first build 779, 108, 1,281 and 1,614 (its Lake Country is bare). They cross at the West
    Pass, the Narrows and the Spring's shelf: for every kit, the places of 64 m of the 60 m
    scan. 443, 194, 102 and 363 of them cross within 20 m of where they leave. The 150 m scan
    finds two places more for each Leap kit, at the south-west corner, (1,440, 1,312 m) and
    (1,440, 1,376 m); with it the counts are 1,170, 194, 2,637 and 3,220. These are 9
    flights from two cells 87 to 88 m inside the line, which
    press the Leap again in a long fall and cross 195 to 200 m from where they leave: the
    everyday scan does not prove that corner shut, and only the full long scan finds it (the
    two cells lie off a 4 m grid). Such a flight is no single arc: the Huntress goes down a
    long falling slope, touching it for a frame twice, presses the Leap again four times as
    its cooldown runs, and crosses at about 2,080 u/s, 6 s after the jump. That is why the
    everyday scan cannot be made equal to the long one. A flight ends when the body has stood
    half a second or after 8 s; a body that touches down can go on down a slope and Leap
    again, 400 u/s more each time, so only the 8 s limit bounds its reach, and a launch set
    cut by a bound on reach was rejected with the coarser grids. The chain itself is board
    card TB-241, for the mover's and the abilities' owners. `land check` takes 59, 63 and
    70 s on first, lake and country (18, 22 and 29 before this card); `--band 60` 295 s and
    `--band 150` 942 s on the country (load 8 to 12, eight threads).
    That the everyday scan's places are the long scan's cannot be held by a test (a test's
    build of gm-core takes hours over the long scan): it is the rule above, for people.
    Not modelled: stamina and focus (the Leap costs 2 stamina, Blink 3 focus; a flight spends
    none, and the chain above presses five Leaps); a knock or
    a launch by another; a body on another's head; the run-up's own ground (a body starts
    2 m back, already at speed); Blink and the Leap at other frames than these; flights from
    where a flight of the mover landed; the cells the ladder locks (every cell is open, so the
    signature is flown, though a character past the Rite is no longer shut in by the gates).
    Rejected: the held flood flown on the mover (it would change what faults); the 60 m scan
    every time (295 s on the country, against the check's 29 s before this card); more threads
    than the probe's eight (other sessions share the machine).
    2026-12-31, after the tester's read of TB-233 (it failed two claims: the covering rule
    lost ways out, and the speed a body gains by hopping was not flown). This replaces the
    covering rule, the four kits and the list of what is not modelled above.
    *Press sets.* A kit's flights are the press sets of its family: its Leap in the jump's
    next frame (and again at each cooldown, or not), else its Dash or Bull Rush there, else
    the plain jump; each with its Blink at one of two air ticks (24 and 48 after a Leap, 11
    and 22 after a jump) or none. Every kit also flies with its move unpressed: the plain
    jump's press sets at its run. A kit is left out only when a kit flown runs at least as
    fast, has the same Blink, and flies its press sets: the same Leap, the same rush, or the
    plain jump's, which a kit flown flies besides its own for the kits of them it covers. On
    the content of the day 7 kits are flown alone: the Huntress, the Whelp and the Brute,
    each with a staff of air and with a spear, and the Sorceress with a staff, whose own haste
    makes her the fastest plain jump with Blink (417.6 u/s). With an ally's Tail Wind 3 are
    flown: the Huntress, the Whelp and the Brute with a staff, the Whelp's flying the plain
    jump's press sets for every kit of them.
    *The proof* is `land check --every-kit`: every kit, and every kit with its move
    unpressed, flown, none left out. On the country's everyday scan that is 33 and 33 kits in
    24 sets of flights, 24,923 ways out, in 227 s. No launch cell and no 4 m crossing cell is
    found only by it: the covering rule is sound at the cell. It is not sound flight by
    flight, because a faster body does not fly every slower one's flight on the mover. 54
    flights of the every-kit build are not in the covering build. They are slower bodies'
    plain jump and Blink (318 to 490 u/s), at the West Pass and the Narrows. In 48 of them the
    faster coverer gets out of the same cell, in the same heading and with the same presses,
    at another way of leaving; the rest cross elsewhere in the same places. The check is for
    places, where a body leaves from and where it crosses, and that is what it claims.
    *Hopping.* gm-core's mover is QuakeWorld's, with the air wish cap: a body that hops and
    turns gains speed. At its start `land check` measures, on gm-core's own frame on level
    ground, the speed a body carries into a jump after hopping for 8 s, the flight's own limit
    (`hop_speed`). No number is written in the tool. Every kit flown that leaves without a
    rush (a rush sets its own speed) also comes into its jump at the cell at that speed. On
    the mover of the day: 356 u/s goes to 541.2 (541.0 already after 2 s, because each
    landing's frame of friction takes back what the air gave); 417.6 goes to 634.9, 498.4 to
    757.7, and 531.3 to 807.7. Whether a body should gain speed so is the mover's owners'
    question (card TB-241).
    *The hopped ways out are a floor, not the whole* (2026-12-31, the tester's second read).
    The launch speed is measured on level ground, and the land is not level. From the
    check's own 1,411 launch cells of the country (flown on the first build, whose valley
    is the same ground), a body alone that runs downhill for 8 s without a hop passes 541 u/s from 954 cells and reaches 1,011; hopping downhill with the
    turn it passes 541 from 1,091 cells, 635 from 917 and 758 from 583, and reaches 1,204
    (1,272 from a hasted run of 498.4). One cell's run: 430 u/s after 1 s, 784 after 2 s,
    1,155 after 4 s, over a drop of 48 m. A finer turn than the check's 72 a frame gives
    548.1 on level ground against 541.2. Flown with the launch set by hand, the Huntress
    with a staff, alone, has 5,357 ways out on the country at 800 u/s against 3,204, from
    337 more launch cells and across 49 more 4 m cells, with one more place beside the West
    Pass, (1,536, 2,880 m), and stands 179 m past the line against 131.5; at 1,200 u/s 540
    more launch cells, 101 more crossing cells and the places (1,536, 2,816),
    (1,536, 2,880) and (1,600, 2,816 m). These speeds are reached wherever the
    downhill leads (the cell of the example ends 139 m away and 48 m lower); no flight that
    carries such a speed to the line was flown, and the 800 and 1,200 u/s are launches set
    by hand at the cells. So the report undercounts the ways out of a body that may come to
    the line at speed off a slope, with or without hops; what holds such a body is the net
    under the walls, not a count of this check. The farthest stand is
    fragile too: a launch of exactly 541.2 u/s, in place of the measured speed that
    rounds to it, moves the Huntress's farthest stand from 131.5 m to 90.1 m (3,198 ways
    out against 3,204).
    *The rows hold no height at the crossing* (only where the body stood and how fast it
    rose off its Leap): they say where along the line a wall is crossed (every crossing
    the every-kit build finds lies within 0.8 m of one of the covering build's rows), and
    cannot say how tall a wall must be. The walls' card (TB-86) adds the height before it sizes a wall from them.
    *Stamina and focus are not the check's*: a body may come to the line rested and fed. The
    flights on `keys_move` spend none, and on `step_mover` the pools are filled before every
    frame.
    *The copy.* The Leap kits fly on `keys_move` with the moves as gm-core's `resolve_step`
    applies them, copied in `land/flights.rs`. A test flies the same flights on `step_mover`,
    with the kit's sheet pressing its abilities, on a small land, and holds that they get out
    and stand alike. A change of gm-core's moves turns it red.
    *Numbers* of the everyday scan, with the counts before this rework in brackets. On the
    country the Huntress with a staff, alone, has 3,204 ways out (950), 2,254 of them hopped;
    with a spear 3,363 (1,307), 2,056 hopped; with an ally's Tail Wind 5,707 (1,784), 3,923
    hopped. The Sorceress with a staff has 230 (not flown before), 67 hopped. The Whelp with
    a staff has 194 (194), and with an ally 409 (not flown before). The Brute's kits and the
    Whelp's with a spear have none. Without the hopped launches each count is the old one,
    flight for flight. The farthest stands 154.6 m past the line (113.6). They cross at the
    West Pass, the Narrows and the Spring's shelf, as before: no new place. On the first
    build, whose Lake Country is bare, the same kits have 2,963, 3,363, 5,509, 120, 108 and
    236 (779, 1,281, 1,614, not flown, 108, not flown), the farthest 223.0 m past.
    `--band 150` on the country has the Huntress with a staff 5,642 ways out (1,170 before),
    with a spear 9,128 (2,637), with an ally 12,358 (3,220); the other kits as in the
    everyday scan. Besides the everyday places it finds the south-west corner, as before. For
    the Huntress with an ally it also finds one place beside the West Pass, (1,568, 2,848 m):
    two hopped flights from a cell 37.5 m before where they cross, on the 2 m grid and not
    the 4 m one. So the everyday scan no longer finds every place of the 60 m scan, and the
    long scan before a hand-over carries it. `land
    check` takes 116, 120 and 128 s on first, lake and country (59, 63 and 70 before; load
    about 7, eight threads), of which the flights take 101 s; `--band 150` takes 2,559 s
    on the country (942 before; load about 8).
    *The switch.* `MOVER_FAULTS` faults only the ways out that cross the line within 20 m
    of where they leave, the held flights' reach. Of the Huntress with a staff's 3,204 that is
    583 (443 of 950 before); most of her ways out cross farther from where they leave.
    Which kit the walls are to hold was decided on 2026-12-31: one character alone, at a run,
    with a plain jump and one press of its body's movement skill. Hopping speed, a Blink, a
    second Leap and an ally's haste are left to the net under the walls. TB-86 turns a way out
    of that kit into a fault, and `land check` goes on reporting the others.
    *Three runs* (the orchestrator's decision, the same day). The everyday scan runs after
    every build of the land. `--band 150` runs on the country before a change at the valley's
    edge is handed over. `land check --every-kit --band 150` runs on the country once, before
    the walls are called shut and `MOVER_FAULTS` is turned (card TB-86), however long it
    takes. On the land of the day it took 5,466 s, at a load of 8 to 22. It found 53,371 ways
    out against the covering build's 27,961, and again no launch cell and no 4 m crossing cell
    that the covering build lacks; the flights only it has are the same 54.
    Not modelled: the facing apart from the keys (a Blink or a Leap sideways to the run,
    turning in the air); flights longer than 8 s; presses at other frames than the ones
    flown; a run or hops on other than level ground (running or hopping downhill a body
    reaches up to 2.8 and 3.4 times its run; whether it carries that to the line was not
    flown; see "a floor" above); a knock or a launch by another; a
    body on another's head; the run-up's own ground (a body starts 2 m back, already at
    speed, or hopped at the cell); flights from where a flight of the
    mover landed; the cells the ladder locks (every cell is open).
    Rejected: covering only kits that run as fast, which is exact flight by flight but takes
    the every-kit build's 227 s after every build; the hopped launches in the long scan only
    (the everyday scan stays at about two minutes on the country).
  - **The world's edge where it is the sea** (2026-12-27, package G22, for the water rule's
    package). The K18 harness walked out of every zone at four places on the world's edge.
    The shut valley's flood, started at each place: three of them are the sea. At Salt Marsh
    (-137485, -56286) and High Moor (-135809, 50194 and -136043, 46839), with water deeper
    than the waist closed as `land check` closes it, dry ground goes only 68 to 77 units past
    the zones (108 to 135 with the air climb). Beyond that lies the sea floor, which the flood
    walks for more than 6,000 units once the water is open. The water rule that carries a body
    back from deep water (the architect's answer 1 to W8, W8 2.4) is not in the mover yet, so
    today a body walks out on the sea floor. Salt Marsh's 98 u face only drops into it. The
    fourth, Quarry Hills (6373, 131950), is ground just outside the line: 786 units at most
    (993 with the air climb), within the 48 m that `land check` allows (EDGE_M). From where a
    body slides down there (118, 133024) it walks back into the zone. Rejected: a lip along the
    coast by the generator, which would cut the beaches and the wading strip.

## 17. The country: the six outer zones (2026-12-26, package K6)

**What it is (the architect's answers to W8 of 2026-12-24 and Josip's order of 2026-12-26).**
The six outer zones (High Moor, Old Forest, Lake Country, Salt Marsh, River Mouth, Sea Cliffs)
are generated from study W8, its tables corrected by W13, blocked out: the land's final shape,
flat water, roads, landmarks as plain volumes, places, words, air; no creatures, no dressing.
Two builds hold them: `gm-tools land build lake` (the first build and Lake Country, the fourth
zone) and `land build country` (all nine). `pair` and `first` are unchanged. As for them, the
land is not committed: the generator, its inputs and a pin are (`assets/land/six/pin-lake.txt`,
`pin.txt`).

**The inputs** (`assets/land/six/`, the designer's corrected tables copied byte for byte;
SHA-256): `params.toml` (every constant of W8 and W13's `[barrier]`, `b8e788cd…7f16e355`),
`boxes.csv` (293 rows, `455707e8…f5e5d1f8`), `entities.map.txt` (`7fe0e905…46b642d3`),
`palette.csv` (`3b6e8e6d…eec2a741`), `check-heights.csv` and `fixed-points.csv` (1,575 heights
and 32 points of the reference, for the tests: `368a9b55…58ab2457`, `79a2c4ae…76171aec`),
`east-gate.csv`, `south-gate.csv`, `west-gate.csv` (the three gates' pieces: `eb339952…fb3ec7d6`,
`5a83600c…bc22e038`, `5a689ab5…f292be82`), and `light.csv` (G3's table of each zone's sky, fog
and light; its line ends made LF, `b1aef282…ddbfe48e`); `areas.csv`, `signposts.csv`, `spawns.csv`, `views.csv`,
`walk-loop.csv`, `harbour-houses.csv` and `words-proposed.toml` are read by people.

**The ground** (`land/six/ground.rs`) is W8 section 2, its reference's `six.mjs` rule for rule,
each rule at its place in W8's order (2.16) between the pair's (`Ground::build_with`) and the
valley's (the hollow fill after the valley's water, before its own fill): the relief's fade at
the coast, the lake, the tarn and the gorge and on low ground; the peat cuts, the dry beck, the
ditch and its bank, the charcoal mounds, the wooded rise, the downs' edge; every road but the
City's streets by W5's template, nearest wins (the pair's three among them), with the gates'
pads, the Ferry House's pad and the harbour as area edges, five bridges' decks, the ways out's
decks, square ends at the four dead ends; the gorge, the cliffs, the cove, the shore, low
ground, the lake's and the tarn's shores; the river deep (2.5 m) outside the City but on the
City's reaches (W13); the stream and Forest Brook; the level areas, the quay, the pans, the East
Tunnel's notch; the streets pulled to the three new pads; the hollows filled. It is the whole
country's in every build that holds one of the six (the ground has no seam by zone); what a
build opens is the zones it names: their `ZONE` rows, their places (a place, a row of the
table, by the zone that holds its middle), their solids. Measured: all 1,575 check heights
within a quarter unit (a test); against a dump of the reference's whole country, 4,569,007 of
the 4,569,023 nodes outside Quarry Hills, the City and the valley to the quarter unit and of the
same tag; the 16 others are the river at the City's two water gates, where the pair's weir rule
(`WEIR_OUT_M`, the architect's of 2026-12-24) stands and the reference's does not.

**Kinds, water, air.** A cell of the six zones or outside every zone takes W8 3's kinds (the
reference's `render8.mjs` `kindAt`, its 14 new colours after the first build's palette).
The water: the sea, the lake and the river's reaches as the pair's; the tarn, the stream's
reaches below the Narrows, Forest Brook's reaches (each the band of its half width between its
weirs) and the six pans' brine, in every build. A zone's air is its row of `light.csv` (sky,
sun's colour and strength, dome, least light, fog), W8's ambience `wind`, `gm_music` "none" and
`gm_danger` "danger-8 D2 A2 C2" (the orchestrator's decision of 2026-12-26), then the one sun's
other keys.

**A zone's music is its table's** (2026-12-26, the composer's package MU3; MUSIC.md 11 and
17). A zone of the six names its piece and the round of its fights in `[air.<zone>]` of
`assets/land/six/params.toml` (`gm_music`, `gm_danger`), as the pair's zones do in theirs and
the valley in its `[zone]`; one whose table has no such line has "none" and "danger-8 D2 A2
C2" as before, to the byte (the four builds were their pins with the generator changed and no
line written; a test holds a zone without the lines to the air it had). Lake Country names
`lake` and `danger-6 F2 C2 D2`; Quarry Hills, in the pair's table, `quarry` and `danger-8 A2
E2 G2`. Only the land's own file moves, no tile and no piece: the pins are the pair
0x3aacf5ef6d3aba13, the first build 0x9a2626bebbec9ee3, `lake` 0x8b772f3cb3555f73, `country`
0xe1b9acc63f46d8c9. Rejected: the two words as constants of the generator (a zone's piece
is the composer's to name, and a table is where the valley's and the City's stand).

**The Narrows open.** In a build that holds Lake Country the valley's Narrows gateway stands
open (`[passes] states`): its shut block gives way to two leaves standing back square to the
wall, as the West Pass's stand by their piers, and the dressing's four leaves stand open along
them; the valley's goal `to:lake_country` is in a zone of the land and kept.

**The check** (`land check` knows a build of the country by its zones). The flood models the
water rule (2.3, "Deep water carries a body back", built 2026-12-27; until then the check
stood in its stead): it does not enter a triangle under water deeper
than the waist (30 units over its middle) unless a solid's top within the waist of the level
stands over it (a deck, a jetty). The zone asks the same of a body's feet with the same
waist (`gm_land::regions::WAIST`), and gives a body a second's wade the flood does not. A triangle reached in a zone of the country the build does not
hold yet is counted and not gone on from (the build `lake`: 803 of Sea Cliffs and River Mouth
across their open borders). A barrier's shot that ends in another zone is a crossing only into
or out of the City (more than 12 m past the line) or the valley away from its south-west tip
(400 m about the City's north-east corner tower, open ground by decision 11): the outer zones
meet over open borders. The City's two water gates count as gateways: their grilles stand off
the City's line, so the strip of river between line and grille is Lake Country's or River
Mouth's and reached from the City's side. Rejected: Lake Country opened with Sea Cliffs bare
behind a wall of its own (a wall to throw away with the next zone); every zone line closing (the
country's borders are open by design: W8 10).

**Measured** (release, 2026-12-26, load about 10): the build `lake` 8.0 s, 1,491 files,
6,974,184 bytes, the pin 0xaa2137a50b120961 (0x6774597d987492f1 with main of 2026-12-26 evening merged: the church's light); `land check` on it green in 16.3 s: 3,192,633
triangles reached in the zones, 2,854,957 closed under deep water, 253 places where a body walks,
1,840 sides of 678 solids, no shot out of the land or across a closed line (the pin after the
goals' rule below, 0x6774597d987492f1). Lake Country stands
24 solids of the table (the Ferry House, its mast, yard, flag, jetties, posts and boats; the East
Tunnel's piers, lintel, rockfall and dark; the Beacon road's bridge) and 31 places.

**The country** (2026-12-26, the same package's second part). `land build country` opens all
six; the test's edge goes, all of it (W8 1.3: the beck's, the moor road gate's and the
north-east corner's rows); the City's East, South and West Gates stand shut as the pair's
boxes until their pieces (W8 13; their areas and goals come with them). Two rules of the
land's own: a box longer than a solid holds (its corners within 8,192 units of its origin) is
cut into equal lengths of at most 128 m along its yaw (the Broken Bridge's and the Sea Bridge's
parapets, 428 and 738 m); a goal of the table inside a solid of it moves out square to the
box's nearer side, 2 m beyond it (the Dead Oak's, the Ferry House's, the Salt Works', the
Lighthouse's, the Beacon's: W8 set them at the landmarks' middles). **The check** on the
country: outside every zone the flood goes on where W8 15.1 lets a body stand (a deck, the
wading strip, within 48 m of a zone's line under the edge's faces) and finds a way out anywhere
else; a barrier's shots are fired at the City's wall and the valley's edge only (the world's
edge is falls into deep water and the mountains' slope, which the flood judges; the outer zones
meet over open borders), and a body that goes past the world's edge falls on until it stands:
into deep water it is carried back, dry it is out. Measured (release, load about 10): the build
9.0 s, 1,491 files, 7,020,373 bytes on disk, 395 MB at its peak, the pin 0xa9a8670c740f05b3; `land
check` green in 30.1 s (313 MB): 7,023,899 triangles reached in the nine zones, 14,053 outside
them where a body may stand, none elsewhere; 311 places where a body walks from Quarry Hills'
fork (every zone's arrival among them: each reaches every other on foot); 1,865 sides of 501
solids, no shot across the City's or the valley's line; every water's reached bed walked out
of. Not yet: the trees by rule (W8 4.5 to 9.5: 63,825, the Old Forest's 47,594; the drawing's
package measures them), the gates, the rest places.

**The country's three numbers** (release, 2026-12-26 21:55, load 10 to 13, Ryzen 9 9950X): the
build 9.0 s and 7,020,373 bytes (1,491 files); one zone process holding it (`gm-server --land`,
no players, 17 s in) resident 63.2 MB, the land loaded at 45.1 MB; by zone, what stands, what is
placed by rule and the places: Quarry Hills 13,751 solids, 13,433 instances, 28 places; the
City 2,533, 652, 67; Monastery Valley 24,926, 61,919, 353; High Moor 81, 0, 15; Old Forest 103,
0, 21; Lake Country 138, 0, 52; Salt Marsh 3, 0, 14; River Mouth 142, 0, 48; Sea Cliffs 7, 0,
17; outside every zone 153 solids (the gorge's crags, the ways out's decks). Against the lines:
instances 65,536 a zone by rule (W4; the valley's 61,919 the most), the country's places in one
list (55 areas of `MAX_AREAS` 64, 78 signs of 256, 29 goals of 64, 197 props of 1,024 posts),
no line for solids; `budgets.toml`'s `max_zone_scenery_instances` 400 is read by no gate and
passed by the valley, not by the six zones (none yet). `land build` prints the counts by zone.

**Rest places in every zone** (2026-12-26, the same package). A body gets up at the rest place
nearest in a straight line (W6 5.1; `gm-server` `rest_places_in`): once one spawn of a land
names a rest place (the valley's), a spawn that names none is no rest place, so in the first
build the pair's spawns were none and a body that fell in the City got up in the valley. In
every build with the valley each zone none of whose spawns names a rest place has its spawns
(not a newcomer's, not a door's arrivals) made rest places, a group of those within 48 m of one
another each, keyed by the zone and its number: Quarry Hills 4 (the fork's and W5's others),
the City 2, each outer zone 1 (its arrival point's four spawns). The pins: the first build
0x64e0f0964d193979, `lake` 0xa225ff78ec465e09, `country` 0x453cbdfb7ce755b4; `land check` green
on the first build and the country. Rejected: rest places of a design of their own in the six
zones (a campfire, a shrine: the dressing's, which this package does not do).

**The City's East, South and West Gates** (2026-12-26, the same package; W8 13). Each is W5's
North Gate turned (the designer's `east-gate.csv`, `south-gate.csv`, `west-gate.csv`, W13's
without stubs), a piece of the land as the valley's are: its table in the piece generator's form
(`east_gate.csv`, ...), written from the designer's by a rule and nothing else (the brushes as
they are, the block's underside named `(bottom)`; the torches' fire as the North Gate's, light
220, colour 255 170 90, size 1; a spawn on the passage's floor, which `map check` asks of every
map), `map gen-piece` into `assets/maps/src/<name>.map`, compiled by the pinned compiler into
`assets/maps/built/` (95 to 99 KB of map, 116 to 121 KB of light each; `map check` ok). In the
builds of the six zones the land holes the cells under them and carries their records, the
pair's twelve shut boxes go, the wall runs into their towers to 14 m from their axes as at the
North Gate, and their areas and goals are the land's places. The streets and the roads meet
their pads at the sills (26, 12, 24 m: the ground's rules above). The four corner towers are the
pair's (`wall.csv`). `budgets.toml` lists the three maps with the North Gate's among the maps
no first session loads. Measured: `land check` green on the country (pins: `country`
0x9abef06c420b9b99, `lake` 0x24bf63a633d865b7, 1,497 files each); no barrier shot crosses the
City's line, and a body walks through each gate.

**The woods by rule** (2026-12-26, the same package; the orchestrator's decision of that day: a
forest without trees is not blocked out). W8 4.5 to 9.5's `[scatter]` rules, its reference's
`trees8.mjs` rule for rule (`land/six/trees.rs`): the Old Forest's wood on a jittered grid of
12 m, its fringe in High Moor and Salt Marsh, the woods of Lake Country, River Mouth and Sea
Cliffs, the wooded rise's belt; each tree the placeholder broadleaf `bo_tree`, stood as the
pair's trees are (an instance at twice the rule's scale, its origin at the lowest ground under
its trunk, the trunk's box a solid, unseen), in the zones a build opens. Measured: 63,827 trees
(High Moor 77, Old Forest 47,596, Lake Country 8,365, Salt Marsh 88, River Mouth 1,911, Sea
Cliffs 5,790) against W8 16's 63,825 (two more in the forest, one fewer in Lake Country, one
more on the downs: the reference's boxes and rounding); every zone within its 65,536. The
country's build 11.2 s, 10,086,475 bytes (3.1 MB more), the pin 0x70a308c3189730df; `lake`
0x0a9e95fb5d831991; `land check` green on both (the country in 23.5 s). **The frame** of the Old
Forest's arrival view (F01) on the integrated GPU (Radeon of the Ryzen 9 9950X, RADV,
`WGPU_POWER_PREF=low`, 1920 by 1080, the headless bench's 299 frames; the client that holds the
land by where the eye is, `world/land-by-the-eye` at a84c0349; load 8 to 9), turn about: without
the woods 2.24 and 2.27 ms at the median, with them 3.07 and 3.09 ms (p99 2.40 and 2.52 against
3.70 and 4.13); the trees' triangles drawn 420,000 a frame.

**The pair's air** (2026-12-26, the orchestrator's inputs: the client blends each zone's own light
across a line). The City's and Quarry Hills' `[air]` carry their rows of G3's `light.csv` (the
sun's strength and colour, the dome, the least light; Quarry Hills' had still the bake's), and
the City's says `gm_air_band = 256` (metres over which the air and the light change across its
wall; a zone that says none has 400). A zone's own keys win over the one sun's: the bake's are
added only where the zone's air has none. Pins: the pair 0xb8910b0dc05a5d92, the first build
0x82d2a512ae58c2f2, `lake` 0xa0879e54529d86a2, `country` 0x6922f6dcc265b09b.

**The look's review** (2026-12-26, a designer's walk of the country in the real client; the
generator's share). Chalk is a steep face within 300 m of the cliffs' line (the cliffs and the
cove), rock elsewhere: the east mountains' foot inside Sea Cliffs was chalk by the old rule
("every cell of Sea Cliffs steeper than 40 degrees"), white patches under a grey mountain; the
cove's walls, partly outside the zone's line, were rock and are chalk. The tarn's water is
written (its body at 290 m over its outline; `land check` walks 365 reached triangles of its
bed under that level out of it): that it is not drawn is the client's to look at. The timber
panel a walker met going out through the East, South and West Gates was the pair's shut gate
boxes, which the gates' pieces replace. Pins: `lake` 0xc0d11b4504f64d18, `country`
0x8010eb0429e8105a.

**The country held against the order** (2026-12-27, package G15: a designer's table of the City
and the seven blocked-out zones against the owner's order, kept outside the repository as "The
country held against the order"; 108 rows, 87 stand, 21 in part, none missing). What the zones'
tables cure:

*The ways out's names, a post's arm.* A place of the six zones' table stands in a build when its
middle lies inside an open zone (a solid goes to the nearest): the Broken Bridge's, the Sea
Bridge's and the Old Causeway's areas, drawn over their whole decks, had their middles over the
void and were left out with the last two's goals, so a walker on a way out read no name. Each
area is now a box about its deck's foot whose middle lies inside the zone (the Broken Bridge's
120 m from the road's end along the deck; the Sea Bridge's 84 m over the road's last stretch and
the deck; the Old Causeway's 260 m, from inside Salt Marsh along the road over the flats, which
lie outside every zone, to the deck), and the three goals stand on the roads 12 m inside the
zones' lines (the Broken Bridge's had been moved off the deck's side, over the gorge). The Old
Forest's post where the moor road leaves the West Road points to High Moor at 101 degrees, along
the road; it said 195, the bearing of the join's short piece. Rejected: the generator keeping a
place by the nearest zone as it keeps a solid (its code, not a table's; it would keep a box
drawn over the void). The country's pin 0x057198a45ef65fdf; its areas 62, its goals 36.

*The ways out over the void read closed where a walker meets them.* The Broken Bridge ran its
deck 432 m out and the Sea Bridge 734 m, the Old Causeway 362 m, each breaking off at its far
end: from the road's end and from the deck a walker saw the deck run on into the gorge's far
wall or the sea's line, and the end showed only on the last metres. Each is now broken at its
second span (the order's "a bridge broken at its second span"), in the six zones' table: the
deck from 4 m back on its road to 60, 42 and 26 m out, a half-width stub 4 to 6 m past that,
the two parapets stopping short of it at different lengths; the second pier gone with the
fallen spans, so that the nearest standing thing is 28 to 67 m beyond the deck's end (out of a
jump's reach); every later pier left on the drawn line to the drawn deck's end, its top lowered
by a pattern (1 to 23 m), a row of stumps across the gorge or the water with nothing on them.
`params.toml` says the breaks; the ground's ramps to the decks are as they were. Rejected: the
Old Causeway under water (a deck a body may stand on below the surface, the water rule's edge);
a sign or a barrier at the break (dressing, and a wall the order does not ask for); keeping the
long decks with a marker at their ends (a walker still meets the deck running on).

*The landmarks given mass, within the plan.* Where the plan's landmark did not carry from where
a walker steers by it, its boxes grew in the six zones' table: the Dead Oak to 55 m (was 45),
its trunk 5 m thick, four limbs at four heights and four yaws with short tips (two long
upturned arms read as a cactus); the Standing Stones 3.5 by 1.9 m and 1.3 times taller (12 to
14 m); the Beacon's tower 8 m square and 28 m over its pad, its brazier 4 m, and on it a fire
of the lantern's flat light colour, 3 m (the flame and its light raised onto it); the Ferry
House's mast 35 m and 1 m thick, its yard 8 m, its flag 6 by 4 m. One broadleaf of the Old
Forest gives way to the oak's footprint (63,826 trees by rule). Seen: close and at a few hundred
metres each reads as what it is; from a kilometre the stones, the Beacon and the oak are still
small at true scale in the far air, the client's (its list). Rejected: a new model (none is
needed for boxes); a landmark taller than the plan's character (a 45 m oak is already twice the
canopy). Pins: `country` 0x91dc1fb52ccfdb24, `lake` 0x9b93916c7f667bc5.

*The Bell Tower taller, broader, dark at its top* (the orchestrator's decision of 2026-12-27:
the owner's "the tallest thing in the world and visible from every neighbouring zone", and 10
to 19 px of pale spire is not that). In the City's table the tower stands 121 m over the square
(was 81: one and a half times), its shaft 20 m square (was 14) with its middle 3 m south so that
its north face stays where the walk from the West Pass ends, 7 m north of the middle; its belfry
a dark core within four dark piers, its roof dark and its spire a dark red, both in paints of
their own drawn flat (`bo_tower_top`, `bo_spire_top`: no tile; the pair's palette), the bell
beam's row now the belfry's core. Measured, its visible height in px of a 1080 frame (the tower
painted flat in a scratch build and the frames compared): from Quarry Hills' North Road (2.2
km) 22 before, 37 after; Lake Country's fork (2.3 km) 13, 29; River Mouth's South Road (2.7 km)
12, 24; the Old Forest's West Road (2.0 km) 13, 30; High Moor's road (3.5 km) 15, 24; through
the South Gate's arch 29, 35; the valley's West Pass road (V34, 3.4 km) 14, 24; Sea Cliffs'
downs road (3.3 km) 24 after; from where the Narrows open (V33, 2.9 km) and from Salt Marsh's
forest road (3.1 km) none, the ground and the wood stand between. Seen: close (320 m) the dark
top reads as such; from 2 km on the far air brings the whole tower to its fog's colour, so that
there the height carries it and the dark does not (the client's far air, on its coder's list).
Rejected: more than one and a half times (the decision's bound); a lit or emissive top (the
client's). Pins: the pair 0xa171d1762448613d, the first build 0xe85f5c736fd338e7, `lake`
0xdfa27602db0604f0, `country` 0xa9bbd979adb7eca1.

*The country's postcards.* One frame a zone that says what the zone is, its landmark from its
arrival or its main road, nine with the valley's (its view V06): the eight eyes are rows P02 to
P09 of the pair's and the six zones' `views.csv` (read by people), so the set the owner is shown
can be taken again on any build.
**The verges where the ground is not grass** (2026-12-27, package G16). A road's shoulders (its
formation beyond its width, 1.5 to 2 m) wear the verge only where the ground they cross is the
open grass or a field (`params.toml [verge] on`); through the heather, the rough, the forest
floor, the clearing, the marsh, the flats and the downs they wear that ground. The verge is the
valley's meadow, and a shoulder falls on a 4 m cell's corner node only here and there, so along
every road through the moor and the marsh it came out as bright green blobs. Kinds only: no
height, solid or place moves, and the roads' own cells stay `bo_road`; the navigation loses the
shoulders off the grass as road (543 shoulder cells in the moor, 524 in the marsh; 1,943 verges
stay). Rejected: a drier verge tint for every zone (the verge is one row, and the valley turned a
drier one down). Test `a_road_s_shoulders_wear_the_ground_they_cross_off_the_grass`.

**The City's row houses** (2026-12-27, package G16; W13 6.1's alternative B, decided; the
orchestrator's word of that day). Every drawn part of a house is cut along its longer side
into row houses of equal width, 6 to 9 m by a hash of the house, sharing the part's frame so
that they meet exactly; each has the house's storeys or one fewer or one more by a hash (2 to
5), its eaves over the ground at its own middle, the house's foot, a gable of 50 degrees (0.6
of its width, at most 7 m) whose ridge runs square to the part's longer side so that each gable
faces the street, and one of the three red roofs by a hash (`[city.houses] row_houses`, the
pair's `params.toml`). The 1,552 parts become 8,654 row houses (G8's table of the same rule,
made from whole units, has 8,652: two parts lie on a half where the count rounds). The plan's
roof colour of a house (slate among them) gives way to the rows' three reds. Measured on the
country (load 9 to 12): solids 4,176 to 11,278; the land 9,858,823 to 10,027,322 bytes, the
City's 144 tiles 393,835 to 562,337 bytes packed; the client at North Street and at the Bell
Tower, 600 turning frames, on the integrated GPU at 1920 by 1080 4.73 to 4.81 and 2.63 to 2.70
ms at the median, on the software GPU at 1280 by 720 9.5 to 10.7 and 9.8 to 12.1 ms (p99 at most
18.7; the cap 40); the native client's peak memory 235 to 245 MB on the integrated GPU, 439 to
459 MB on the software GPU (over the desktop cap of 320 MiB already before: the country held
whole). `land check`: places 461 of 461 as before; 6 triangles fewer of 6,981,097 reached in the
City (a row's inner corners rounded to quarter units stand up to an eighth of a unit off the
part's side). Rejected: a table of the 8,652 boxes in the repository (the rule keeps the plan
the only source of the houses).

**The country's mountains** (2026-12-27, package G16). Beyond `edge.mountains` outside the
valley's stretch the world's-edge mountains were smooth plaster from every zone (the country
look's item 9). The valley's rule of G13 (section 16) now also runs, with its numbers, on two
more stretches of the line (the six zones' `params.toml [mountains]`): the east, from 600 m up
the line from the sea (the chalk cliffs' corner keeps its faces and kinds) to the valley's
corner with Lake Country, and the north-west, from the valley's corner with Quarry Hills to the
line's end over the gorge; each fades to nothing over its ends and meets the valley's at the
corners. Last of the country's rules, in `lake` and `country` only (`pair` and `first` do not
change). Two holds of its own: outside every zone within 60 m of a zone's node (W8 15.1's 48 m
where a body may stand under the faces, and three nodes round what it reaches) nothing moves,
and a node beyond by at most its distance from there; and a tile that holds a zone's ground or
another rule's never changes its height step (a tile rising over 512 m turns to half units and
every node of it, the walked ones among them, is rounded anew): the raise is capped under the
tile's lowest node and 511 m, the ceiling rising at 2 in 1 away from it, and where the tile was of
half units its highest node is not lowered, nor the ground round it under a cone at 2 in 1.
Without them the land check's flood changed on 5 cells along Quarry Hills' north edge. Measured:
357,391 nodes move (east up 89 m, down 68 m; north-west up 123 m, down 95 m); the walked-ground
test on the country (ignored, run by hand:
`nothing_a_body_walks_on_moves_with_the_country_s_mountains`) keeps every node of the 3,638,710
reached cells and three round them and the same flood; `land check` unchanged but the bytes
(the country 10,027,322 to 10,099,135). The faces' lower part stays smooth near (the hold and the
rule's growth over 350 m of height), as in the valley. Rejected: holding a whole turning tile as
kept ground (its flood ran up the gentle upper faces and kept nine tenths of the rule's nodes).

**The gorge's far wall** (2026-12-27, package G16). The far wall was one smooth ramp from the
gorge's floor to the sheet's edge, a curtain across the view from the Broken Bridge, the West
Road and the rim (the country look's item 5). Now (`[gorge] far_wall_relief`) gullies about
110 m apart cut back into it down its fall line, up to 45 m, between buttresses, fading out over
its upper part; ledges break its rise into bands of 36 m (each band's foot gentler, its face
steeper); and its top is broken by up to 50 m. Nothing moves at its foot (the floor, the water
and the Broken Bridge's piers keep theirs) or within 200 m of the gorge line's ends; outside
every zone, beyond deep water, no body comes to it. 50,392 nodes move, the most 133 m; the
mountains' ground beyond the gorge's north end moves by less than a metre with it (its relief
grows from the height of the ground it keeps). `land check` unchanged but the bytes, one tile
more of half units (the wall's, no zone's ground in it) and 4,504 more triangles under deep water
at the wall's foot. Seen from the rim at 500 m the wall now has a broken top; its face still
reads flat in the far air, which is the client's.

**The lake's and the tarn's strand** (2026-12-27, package G16). The lake had no shore: the grass
ran straight into the water (the country look's item 13). A cell outside the lake's or the
tarn's outline, within 8 m of it and under its level and 1.2 m, now wears the dry beck's pale
gravel (`[water] strand`; no new kind, no new tile), in front of the reed beds too, which stand
behind it. Kinds only: no height moves. Measured: 1,836 cells round the lake, 376 round the tarn
(the test `the_lake_and_the_tarn_have_a_strand`); `land check` unchanged but the bytes. Seen
from the shore it is a pale line along the water; from the Ferry House's pad, 60 m off, a thin one.
Rejected: the beaches' sand (`bo_flats`), a sea's kind, which the wet rule darkens by height over
the sea and which would read as a beach on a mountain lake.

**Each zone its own open land** (2026-12-27, package G16). Lake Country, Salt Marsh's dry land
and River Mouth wore one meadow (`bo_grass`, the valley's too), so the borders between them did
not read (the country look's item 6). The generator now writes each zone's open land from the
six zones' `params.toml [open_land]`: Lake Country `bo_lakegrass`, lusher, and Salt Marsh
`bo_saltgrass`, grey-green and salt-bitten; River Mouth and Old Forest keep the meadow. Their
wear and cover rows are in CONTENT.md 16 and 17 (the meadow's tile tinted, no tile more). Kinds
only: no height moves; `land check` unchanged but the bytes.

