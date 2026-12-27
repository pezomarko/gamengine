# The switch-over: what has turned up since W6 8.2 was written

Kept by the orchestrator through 2026-12-27 and carried here as it stood, with the paths
of the machine it was written on taken out (`docs/world/README.md`). The checklist itself
is section 8.2 of the valley's design study W6 (`docs/world/W6-valley-design.md`, file by
file; `READY.md` beside this page repeats its lines one by one). This page collects what later
packages and reviews found that the switch-over's package must also do. The entries stand
in the order they were written in; later ones of the day were added at the end.

**The bars' size, read with care.** Three sets of figures stand below for the height a
gate's bar must reach (8,008 and 6,055 units; 8,133 and 6,174; 8,155 and 6,196): the
piers' tops on three states of the valley's walls on 2026-12-27, the last two on the
branch `world/valley-walls-and-small-cures`, which is not on `main`. The speed of the body
the walls are sized for moved twice on `main` that day and the walls are still being made
lighter (the card World 9). None of the three is the number to write: take the piers' tops
from the land the switch-over is built on.

Two notes these entries name were kept outside the repository; what the switch-over needs
of them is carried at the end of this page: "The gates' hinges and swings" and "The test
land's rows".

## 2026-12-27

- **The bars must cover the gateways up to the piers' tops** (RV13 finding 2, G19 part 4,
  branch `world/valley-shapes`). The piers beside each bar now stand by the closing
  barriers' rule against a jump with the Leap (in the land, not the switch-over's data):
  - the West Pass's two piers top out at 8,007 u (the sill about 7,735 u: 272 u over it);
  - the Narrows' two piers at 6,050 and 6,054 u (their ground about 5,750 to 5,766 u).

  A `gm_gate` bar in the opening must therefore reach at least those tops: from under the
  sill to **8,008 u at the West Pass and 6,055 u at the Narrows**. It must span the whole
  opening between the piers' inner faces (8 m), and overlap the piers by a body's half width
  (16 u) each side. The K12 test land's bars stood to 8,000 and 6,100 u (RV13's test). The
  West Pass's 8,000 is now 7 u under its piers. A body that jumps with the Leap rises about
  218 u: over a bar lower than the piers it goes through the opening as RV13's 13 of 126 ways
  went over the piers.
- **The Dash and the Bull Rush gain height from the ground** (G19 part 4, measured): a
  body dashing up a slope rises up to 804 u, one into a steep face up to 1,886 u. No wall
  stops it. It is the mover's own package (a dashing body follows the ground); RV13's Dash
  rerun and the ring of mountains wait for it.

- **Saved places of today's characters** (RV8, first rank, 06:29; the review's log is not in the
  repository): the valley's land keeps the
  zone id `town` (D8). The hub's rows of today's players are `pos_zone = 'town'` with the
  Town map's coordinates (within 2,000 units of 0,0); on the land 0,0 is the City's Great
  Square, so every such character, bound or not, a newcomer that passed nothing too,
  would stand at a rest place of the Great Square, 3.2 km from the Gateway
  (`net.rs` `placed_in`, `zone/arrivals.rs` 224-244, `zone/rest.rs` `land_return`: the
  nearest rest place with no bound on how far). **Decided: both cures.** (a) a hub
  migration in the switch-over's package: the saved place of every character whose
  `pos_zone` is `town` is cleared before the land is started as `town` (they arrive at
  the Gateway); (b) in the zone, a saved place that is no open ground and whose nearest
  rest place is farther than a bound counts as no place (WORLD.md 16 says "has no rest
  place near"; the code has no bound). The journey's gate plays a fresh database and
  cannot see it: the switch-over's proof needs a run with a database of Town places.
- **Peace for the unbound is a change to PLAN.md 4.4** (K9, b81c3c6d): on land only, so
  nothing a player meets changes before the switch-over; PLAN.md 4.4 and START.md are
  amended in the switch-over's package (dated, with what was rejected).
- **The Rite at the church's altar**: binds on land (K9); a bot walks from the Green to
  the altar and binds (K11, 1cc9abae, after the navigation's estimate was made a norm).
- **The Captain's row** is on its way (K11, aa636e96); the three stage rows and trials of
  W6 4.1 land with the switch-over.
- **The gates' leaves' hinges and swings** for the gate that shuts by the journey (E5):
  the section "The gates' hinges and swings" at the end of this page.
- **Still to build before it** (the client's, Coder 2's next package): a place says its
  name (E6), a person who speaks (E7), a gate by the journey (E5), stages in parts (E8),
  a stage's goal in its own zone (E9).
- **The browser builds**: a land page is in the web check (K10); the first-frame budget
  `[web] max_town_first_frame_ms` gets its land number at the switch-over.

- (K12, E5, 2026-12-27) The gates: two `gm_gate` rows in the valley's places (Narrows: needs none; West Pass: needs `spring`); the open leaves move from dressing.csv into places with `when "open:<key>"` (a dressing row is drawn for everybody); the shut leaves are added with `when "locked:<key>"`. Hinges and swings: the section at the end of this page.

- (K12, 2026-12-27) The two `gm_gate` rows give `"inside" "monastery_valley"` (the zone the gate keeps a body in; the net 9097a9db puts an unbound body found outside it back at the nearest rest place once a second). The leaves: props with `when "locked:<key>"` / `"open:<key>"` make no solid since 868184f7; `land check` faults a solid in a bar.

- (RV13, 2026-12-27) Gates: a body more than a unit inside a bar walks on and nobody puts it back; an arrival "beside" a taken place and a rest place's overflow pick spots without knowing the bar (it takes five bodies round the place): check r3 and r10 (424 and 405 units inside the gates). WORLD.md 16 says nothing of another player seen walking through leaves drawn shut; bots and companions have no bars.

- (K12 report, 2026-12-27) On `first` the Narrows' own shut block will trip the new land-check fault "a solid stands in a gate's bar" once the `gm_gate` row is added: the block must go with the row. The gate sentences are matched to the keys `narrows` and `pass` in the client and the zone (a `said` row cannot be looked up by key at run time): the rows' keys must be exactly these. "In order" applies only to the journey's own stages; the valley's stages wait for nothing (W6 4). The test land's recipe: the section "The test land's rows" at the end of this page.

- (G22 item 1, 2026-12-27, commit 41d002fb on `world/valley-walls-and-small-cures`) The bars' size again: the rule now counts the mover's ramp jump (a jump up a slope towards the barrier keeps the walk's lift), and the raised road's banks by the gates rise along the walls, so the piers stand higher: **the West Pass's piers top out at 8,154 units (8,116 the south one) and the Narrows' at 6,195 units (6,183 the east one)** (with main 7a47b676's faster body, 380 u/s). The bars must reach from under the sill to at least **8,155 u at the West Pass and 6,196 u at the Narrows** (1 u over the higher pier), spanning the opening and overlapping the piers by a body's half width. Item 2 of G22 may bring the gates' ground (and so the piers) down again; take the piers' tops from the land when the switch-over is built.
- (G19 part 4, 2026-12-27) The bars' size: from under the sill to at least 8,008 units at the West Pass and 6,055 units at the Narrows (the piers were raised; K12's test bar at the West Pass, 8,000, is 7 units under its piers).

- (G22 item 1, 2026-12-27) The bars must reach the piers as raised again: 8,133 units at the West Pass, 6,174 at the Narrows. (RV14) The net `keep_inside` returns at once on a land with no gates: the switch-over's land MUST carry the two `gm_gate` rows with `inside "monastery_valley"`, or there is neither bar nor net; build a land with the rows in the whole check from then on.

- (RV14, 2026-12-27) `--lend-most 32` is passed only by `scripts/dev/land-stack.sh`: the switch-over's launcher (`play.sh` on the land) must carry it, with `--squads --recruits ... --lend-in monastery_valley --lend-after rite`.
- (14:51, K19 item 2) on the land `gm_rack =` hits the City's rack first: journey part 31 must read `before {NAME} town gm_goal key=rack 56` (78881,68952,6473 yaw 90); `before NAME town gm_altar = 72` gives 105352,115008,9465 yaw 0 (stage.sh reads land.gmlm on a land-stack --journey slot: world/ahead-of-the-switch d4b61f2f).

## The gates' hinges and swings (G11, 2026-12-27)

Carried from the designer's note "The watch posts' gates: hinges and swing, for the shut
state", as it stood.

Units (32 to a metre), the valley's frame; +x east, +y north; yaw degrees from +x, counter-clockwise.
Each leaf is 128 u wide (two `gate_leaf` models of 64 u side by side, scale 1, 144 u high; the
leaf's box in boxes.csv is 128 x 8 x 128 u). Both gates open INTO the valley.

### West Pass (wall yaw -87.05, the valley east of it; open in every build)
- Piers (64 x 64): (50440, 96162) and (50456, 95843); opening between their inner faces ~255 u (8 m).
- North leaf: hinge (50461, 96128) at the north pier's inner face, on the wall's inner face.
  Open: runs east from the hinge, yaw 2.95 (box at 50525 96131). Shut: turned clockwise (seen from
  above) 90 degrees about the hinge to yaw -87.05, running south to the opening's middle
  (~50467, 96004).
- South leaf: hinge (50473, 95880) at the south pier's inner face. Open: runs east, yaw 2.95 (box at
  50537 95883). Shut: turned counter-clockwise 90 degrees to yaw 92.95, running north to the middle.
- Models: open rows at yaw 272.95 (dressing.csv, the leaf along the model's Y). Shut, as the
  Narrows' shut leaves stand: the four models in a row across the opening at yaw 182.95 (their
  iron bands, +X, to the outside, west), centres 32 and 96 u either side of the middle along the wall.

### The Narrows (wall yaw -5.53, the valley north of it; shut in `first`, open in `lake` and `country`)
- Piers: (83314, 48882) and (83632, 48852). Shut: one block 256 x 16 x 144 u at (83473, 48867), the
  closing barrier, unseen under four leaf models at yaw 264.47 (bands to the outside, south).
- Open (generated, `narrows_open_rows`): west leaf hinge (83352, 48897), its box centre (83358, 48961),
  yaw 84.47, running north; east leaf hinge (83598, 48874), box centre (83604, 48938), running north.
- Swing: the west leaf turns clockwise (north to east, yaw 84.47 to -5.53), the east leaf
  counter-clockwise (north to west, to 174.47), meeting at the block's middle.

### What a shut state by the journey needs (E5, the coder's)
The same models at the shut yaws above, drawn and solid for a character that lacks the trial;
the open leaves' own colliders (the models' boxes) for the others. Nothing of the tables changes.

## The test land's rows (K12, 2026-12-27)

The gate package (K12) tried the gates on a land `lake` built from a copy of the inputs
with the ten rows below appended to the valley's places
(`assets/land/valley/entities.map.txt`). They are carried as a start for the
switch-over's rows, **not as the rows to write**:

- they are the morning's: neither `gm_gate` has `inside` yet. Both take `"inside"
  "monastery_valley"`; without the key a gate closes the zone its bar's middle stands in
  (`docs/WORLD.md` 16);
- their bars top out at 6,100 units (the Narrows) and 8,000 (the West Pass), under the
  piers of every later state of the walls (the top of this page);
- they hold the shut leaves only. The open leaves are rows of `dressing.csv` today and
  move into the places with `when "open:<key>"`, at the hinges above;
- on `first` the Narrows' own shut block goes with its row (`land check`: "a solid stands
  in a gate's bar").

Written here one entity a line; the places' file writes a key a line.

```
{ "classname" "gm_gate" "key" "narrows" "origin" "83473 48867 5900" "size" "258 42 400" }
{ "classname" "gm_gate" "key" "pass" "needs" "spring" "origin" "50464 96003 7800" "size" "32 260 400" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "83377 48876 5755" "angle" "264.47" "when" "locked:narrows" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "83441 48870 5755" "angle" "264.47" "when" "locked:narrows" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "83505 48864 5755" "angle" "264.47" "when" "locked:narrows" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "83569 48858 5755" "angle" "264.47" "when" "locked:narrows" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "50462 96100 7694" "angle" "182.95" "when" "locked:pass" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "50465 96036 7694" "angle" "182.95" "when" "locked:pass" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "50469 95972 7694" "angle" "182.95" "when" "locked:pass" }
{ "classname" "gm_prop" "model" "gate_leaf" "origin" "50472 95908 7694" "angle" "182.95" "when" "locked:pass" }
```

The recipe, as K12's report gives it (not run again since): copy `assets/land` (again
after every merge: the generator's numbers change), append the rows to the copy's
`valley/entities.map.txt`, `gm-tools land build lake --inputs COPY/six --out DIR`, then
`gm-tools land check DIR --inputs COPY/pair`. On that land, in the package's runs: a bound
character walked through the Narrows to 330 units past the bar, and through the West Pass
with `spring` passed; without it the bar held it there, and an unbound one at the Narrows
(`docs/WORLD.md` 16, "A gate that opens by the journey").
