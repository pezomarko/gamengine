# The switch-over: is each line ready? (G17, 2026-12-27; states as of that day's wrap-up)

For every line of the switch-over's checklist (section 8.2 of the valley's design study
W6, `docs/world/W6-valley-design.md`; `docs/HANDOVER.md` 1.4 is the list it grew from) and
of `NOTES.md` beside this page, and what the package found besides. "W6 wrote" in a row is
that study.

**Written in the morning of 2026-12-27** on the branch `world/switch-over-data` (9dc9ec8b,
on `main` 30c6c7c5; local, never merged, not on the remote). **The states below are those
of the wrap-up of the same day, 15:30, `main` 36b9bde8**: brought up from the report of the
package that built ahead of the switch (K19) and from the wrap-up's count. A row that
changed since the morning says so; the last section lists them. The cards that go on from
here are World 6 (TB-83: the code still missing) and World 7 (TB-84: the switch-over
itself), `docs/HANDOVER-WORLD.md` 5.

Files of this folder:

- `make-switch-over-patch.py`: writes the data change on any tree (journey.toml,
  trials.toml, en.toml, the gm-core fixture mirror `test_content.rs` and the raid lines'
  test, gm-words `raid.rs`: 5 files, +41 -34 in the morning), each old text asserted once,
  so it fails loudly when `main` has drifted. In the morning the change was applied in
  place and put back in the same command: words check, content check, fmt, `cargo test -p
  gm-words -p gm-content` and `-p gm-tools` (whole, before the raid line; its words tests
  after) were green. Run again on 2026-12-27 against `main` a4d26e88: every old text found
  once; the checks were not run again on its output. The patch file itself is not carried:
  it is made again by the script. "patch" in the tables below is this change.
- `valley-part.toml`: the three stages (with `part`), their trials and their words, to
  paste. Its header says what was tried and when.
- `PEOPLE-AND-COORDINATES.md`: play.sh's people and every coordinate the gates name, old
  and new, from the land's tables.
- `NOTES.md`: what turned up after the checklist was written, and the gates' rows.

Status words: **ready** (data written and checked; applies today), **on main** (done
already), **unchanged** (nothing to do: the id `town` is kept, or the text stays true),
**decided** (was a question; answered, and done where it needed doing), **on the branch**
(code built on `world/ahead-of-the-switch`, local on 2026-12-27: `docs/HANDOVER-WORLD.md`
4), **half** (begun on that branch, not run), **code** (not data; not started), **measure**
(a number taken once at the switch-over), **doc** (contract text of the switch-over's
package).

E5 to E9 are the client's and the zone's five pieces the valley's design asked for: a gate
by the journey (E5), a place says its name (E6), a person who speaks (E7), stages in parts
(E8), a stage's goal in its own zone (E9). All five are on `main`: E8, E9 and E5 with pull
request 424, E6 and E7 with 427 (`docs/WORLD.md` 16).

## A. The checklist: data

| # | Line | Status | Where, or what it waits for |
|---|---|---|---|
| 1 | journey.toml: the two `place` texts | ready | patch |
| 2 | journey.toml: the Rite's `zone` to `town` | ready | patch, with trials.toml `rite` map `town` (the content's rule: a stage's zone is its trial's map; the act is taken from either altar, hub/rite.rs) and its fixture mirror. Its pointer out of the Dungeon is right with E9 (on main) |
| 3 | journey.toml: `[[after]] hire` to the City | unchanged | the City is in the zone `town` (one land); `hire_at` "Tavern" stays |
| 4 | journey.toml: three `[[stage]]` with `part = "valley"`, and the header | ready | `valley-part.toml` section 1. Was "waits" for E8, which is on main; the paste was not tried on today's main |
| 5 | journey.toml: Arrival's and the Yard's `zone` [id] | unchanged | |
| 6 | trials.toml: `orchard`, `spring`, `ridge` | ready | `valley-part.toml` section 2 (they go with the stages), with three fixture rows written in its header. Was "waits", as row 4 |
| 7 | trials.toml: `map` of `yard`, `arrival` [id] | unchanged | the land's map name is `town` (target/land/town) |
| 8 | creatures.toml: `captain` | on main | 1000 health, might 1.5, stagger 400 (pull request 413; read in `assets/content/creatures.toml` on a4d26e88). In the morning it stood at 500 / 1.0 / 250 |
| 9 | creatures.toml: `watchman`, `miller`, `farmer`, `porter` and their mirror | on main | G6 ba08bbc3 |
| 10 | en.toml: the place rows | on main | all 23 rows; the land's every area, sign and goal has its words (the package's log 01; one goal, `ridge`, got it in 9dc9ec8b: see row 12) |
| 11 | en.toml: the re-sited lines (`town` renamed, `yard` "Training Yard", `yard_ring`, `well`, `dungeon_road`) | ready | patch |
| 12 | en.toml: the stage rows, squad words | ready | **not on main**: committed in the morning as 9dc9ec8b on the local branch, which never reached main. The thirty lines are `valley-part.toml` section 3 (nothing reads them yet) |
| 13 | en.toml: the person rows | on main | read with E7 (a person who speaks: on main) |
| 14 | en.toml: the creature row | on main | true of the row as it is (tower shield, crossbow) |
| 15 | en.toml: the signposts' keys | on main | the package's log 01 |
| 16 | en.toml: `said.gate_narrows`, `said.gate_pass` | on main | E5 reads them (on main; was "waits"). Said once the land has the two `gm_gate` rows (row 53) |
| 17 | en.toml: `stage.rite.do` (and its `away`) | ready | patch: in the valley "Go to the monastery's altar and begin the Rite."; in the Dungeon "Begin the Rite behind the Warden, or at the monastery's altar." |
| 18 | en.toml: `stage.after.do` | ready | patch; true only once `valley-part.toml` is in (the West Pass) |
| 19 | en.toml: `journey.part_valley` | on main | "Monastery Valley" (W6 wrote "The valley"; a heading names the place); reached main with E8 (c8302cca) |
| 20 | en.toml: the two route lines | ready | patch |
| 21 | en.toml: `use.door_town` | ready | patch: "Back to the valley" (keeps today's form; W6 wrote "Return to the valley") |
| 22 | en.toml: `creature.shieldbearer.line`, `creature.cutthroat.line` | ready | patch; the cutthroat's `tip` ("Three at once") too |
| 23 | en.toml: `place.square`, `tavern`, `arena_road`, `arena_gate` to the City | unchanged | `tavern` and `arena_gate` are named by the City's places and their lines hold; `square` and `arena_road` are named only by `town.map` and stay while it does (the words test reads `assets/maps/src`) |
| 24 | docs/ECONOMY.md 12.1: the three rows of the valley's stages | doc | not started; the switch-over package (the architect's numbers: the Captain's coin) |

## B. The checklist: the play stack and the bots

| # | Line | Status | Where, or what it waits for |
|---|---|---|---|
| 25 | play.sh: the keeper, quartermaster and sellers on the Green's tiles | ready | PEOPLE 1; land-stack.sh `--journey` does it on main already |
| 26 | play.sh: the Fine Goods seller to the City | on the branch | `gm-bot --market X,Y` names a keeper's market (4a2a00e4); seen on the land stack: the City's keeper opened its stall on tile 15,15. The launcher starts the seller with `--market -15200,-11200`. Was "waits" |
| 27 | play.sh: the walkers' four spots and Bojan's on the Green | ready | PEOPLE 1 (spawns of the Green's rest place) |
| 28 | play.sh: the sparring partners into the Yard | ready | PEOPLE 1; to be seen once |
| 29 | play.sh: the zone started on the land; `--zone`/`--start-zone town` [id] | ready | PEOPLE 1 (`--land target/land/town`, as land-stack `--journey`); the id lines unchanged. The launcher must also carry the lending's flags (NOTES, RV14) |
| 30 | gm-bot `stroll.rs`: leash and its two tests on the Green and rings, land nav | on the branch | 4a2a00e4: strollers walk a land by its tiles; a stroller was seen walking on the land stack. The spots of 27 keep its "no master sees one" (2,380 units off). Was "code, not started" |
| 31 | gm-bot `brain.rs`: walks re-checked on open ground | on the branch | 4a2a00e4. A keeper asks for its stall only once it stands (asked on the way in, the zone refused it). Was "code, not started" |
| 32 | gm-bot `journey.rs`: the walks to the door and the altar on land nav; `newcomer("town")` [id] | on the branch | 4a2a00e4: `gm_bot::court`, a small test land with the valley's keys; `cargo test -p gm-bot` green there; the ignored first-build forms green (Gateway to the Dungeon's door 1,383 m, to the altar 1,934 m). Was "code, partly on main" |

## C. The checklist: gates and scripts that name coordinates

| # | Line | Status | Where, or what it waits for |
|---|---|---|---|
| 33 | `journey/*.ui` and `journey.conf`: parts 20, 30, 45, 48, 50, 54, 60, 70 | half | PEOPLE 2; the 16 `#game.zone says "Town"` lines and 20-panels' "Last seen" with them. On the branch `journey-land.conf` is picked on land stacks (161e5893): written, never run **Run 2026-12-28** on the land's journey stack: ten parts green (10, 15, 20, 30, 40, 45, 48, 49, 60, 65), five red (31, 35, 50, 54, 70): the last section. |
| 34 | `journey.conf`: the `before` lines 31, 35, 49, 65 | on the branch | d4b61f2f: `stage.sh` `before` reads the land's places on a land stack; it put the altar's spot at 105352,115008,9465, yaw 0. Found: on the land `gm_rack =` finds the City's rack first, so part 31 must read `before {NAME} town gm_goal key=rack 56`. Was "waits" |
| 35 | `check-items`, `check-party`, `check-smithy`, `check-look`, `check-web`: the land started, the spots | ready | PEOPLE 3; AT_FORGE to be seen once. On the branch each has a `LAND=1` switch (161e5893): written, never run **Run 2026-12-28**, each once with `LAND=1`: green (check-web: all but the pointer, red in the Town's form on that machine too); the spot by the smith stood in the ground and is corrected: the last section. |
| 36 | `check-look.sh` 3: the offline crowd | on main | 5cda1f5c (a work-in-progress commit): the crowd stands on the land's ground and step 3 has a `LAND=1` form. Not run: the picture, the two wasm clippy lines, the four browser sizes. Was "waits" **2026-12-28:** run with `LAND=1` (check-look 76 OK) and the picture seen: 48 armed bodies of the offline crowd stand on the Green's ground; the two wasm clippy lines and the browser sizes are green in every whole check. |
| 37 | `check-web.sh`: the land page and the first frame | measure | the land page is on main (K10); `max_town_first_frame_ms` measured once on the land |
| 38 | `check-sound.sh`: the offline walk on the Green; the windows re-read | ready | PEOPLE 3 (the start); the thresholds: measure. `LAND=1` on the branch, never run **Run 2026-12-28** with `LAND=1`: 15 OK. |
| 39 | `check-journey.sh`: `map=town` [id]; `town_limit_s`; the altar part | measure | the id unchanged; the limit measured again with the walks to the door and the church |
| 40 | `creation-steps.sh`: `wait screen game` with the land streaming in | measure | one run at the switch-over |
| 41 | gm-server tests `items.rs`, `journey.rs`, `party.rs` on the land | on main | 2026-12-27, package K25, with the commit that carries this row. Every test that stands at a place of the Town has a second form, `on_the_land_*`, with the same body: the zone `town` on the court (`gm_bot::court`, read from a directory called `town`), the Town's form beside it unchanged in what it asserts. items 7 (the stall: weapon, kit, kit once offered; before a Yard dummy: no build in a fight, the squad's fight, the musket's two), journey 6 (the joiner, the Yard by a bot twice, the Rite twice, the newborn bot), party 1 (its town half; the Dungeon's half is a map's under either). All 14 green on the court; none is ignored. Two things a land form states of its own, both the land's written rules (`docs/WORLD.md` 16): one with no place of its own arrives at the `first` spawns (the Town: at an ordinary spawn), and the one who goes on into the Dungeon stands at its door. Not run on the first build: these forms need only the court |
| 42 | gm-ai `tests/maps.rs`: the Town's two tests become the valley's | on main | 2026-12-27, package K25, the same commit. The Town's two stay; beside them `the_court_floods_too` and `the_court_is_walkable_from_the_gateway_to_everything_in_it` (always), and `the_valley_*` of the same bodies on the first build (ignored; `GM_TEST_LAND`): from the Gateway's first spawn a way on the land's tiles, as its minds walk them, to the first dummy, the Yard, the rack, the market, the smith, the well, the Rite's goal and the Dungeon's door, and room at every tile of the Green's market. Run once on a first build of that day: all eight ways, the longest to the altar 61,891 units (1,028,946 nodes looked at). No form for the Town's shut gates (the land's `gm_gate` rows are row 53's) nor for the sound gate's walk (row 38) |

## D. The checklist: outside HANDOVER.md 1.4's list

| # | Line | Status | Where, or what it waits for |
|---|---|---|---|
| 43 | budgets.toml: `town_limit_s`, `[web] max_town_first_frame_ms` | measure | rows 37, 39 |
| 44 | `.github/workflows/ci.yml`: the maps' loops | code | not started, and named by no card. GitHub checks nothing today, so what matters is that whoever runs the whole check (`docs/HANDOVER-WORLD.md` 7) builds the land with its gates |
| 45 | the Dungeon's goal `to:town` [id] | unchanged | |
| 46 | client and hub literals [id] | unchanged | the id is kept. Not run: the client's, hub's and server's tests against the renamed `place.town` (gm-words, gm-content, gm-tools pass with it) |
| 47 | Docs: START.md 2, 3.2, 4, 8.3; BUILDING.md "The town"; WORDS.md 1, 2.9; COMPANIONS.md 15; SOUND.md 3; PLAN.md 4.4; HANDOVER.md 1.4 | doc | not started; the switch-over package |
| 48 | the Town's files: `town.rs`, `town/`, `town.map`, `.bsp`, `.lit` | decided | kept as a test map, with row 23's words (the architect, 2026-12-27) |

## E. The notes (2026-12-27) and what this package found

| # | Line | Status | Where, or what it waits for |
|---|---|---|---|
| 49 | saved places of today's characters: (a) the hub's clearing of them, (b) the zone's bound on a far rest place | on the branch | (a) a666e0e0: `gm-hub --retire-places town`, run once with the stack stopped, marked in a new table (migration 0031), a second run does nothing; its hub test clears the Yard's newcomer, the tavern-bound and the playing character and keeps the Dungeon's and another land's; gm-hub tests 105 passed. (b) on main (`docs/WORLD.md` 16, "Where a character arrives on the land": `SAVED_PLACE_REACH`, holding only outside every zone, so (a) is the cure for Town places). Still to prove: a run with a database of Town places (World 7, step 4). Was "code, not started" |
| 50 | peace for the unbound: PLAN.md 4.4 and START.md amended | doc | code on main (K9, completed by pull request 421); the text with the package |
| 51 | the Rite at the church's altar binds on land; a bot walks there | on main | K9, K11 |
| 52 | the land's `gm_altar` has no `angle` | decided | `angle 180` is in the valley's places on main (read in `assets/land/valley/entities.map.txt` on a4d26e88); part 65's `before ... gm_altar = 72` gives `105352,115008,9465 0` |
| 53 | the gates' hinges and swings (E5) | ready | `NOTES.md`, "The gates' hinges and swings" and "The test land's rows"; E5 is on main. The rows themselves are the switch-over's data (World 7, step 2). Was "waits" |
| 54 | still to build: E5, E6, E7, E8, E9 | on main | pull requests 424 and 427. Was "code" |
| 55 | the browser builds: the land page; the first-frame number | measure | row 37 |
| 56 | the corner names the zone: with the City in the zone `town`, it reads "Monastery Valley" in the City too | decided | the corner names the land's region the body stands in, with E6 (on main: `docs/WORLD.md` 16, "A place says its name") |

## Counts

56 lines, at the wrap-up of 2026-12-27 (after it, the same evening, rows 41 and 42 went from
"code" to "on main" with package K25: 40 done or ready, on main 12, code not started 1, row 44):

- **38 done or ready to apply**: ready 19 (1, 2, 4, 6, 11, 12, 17, 18, 20, 21, 22, 25, 27,
  28, 29, 33, 35, 38, 53), on main 10 (8, 9, 10, 13, 14, 15, 16, 19, 51, 54), unchanged 6
  (3, 5, 7, 23, 45, 46), decided 3 (48, 52, 56);
- **6 built on the branch** `world/ahead-of-the-switch` (26, 30, 31, 32, 34, 49);
- **1 half** (36);
- **3 code not started** (41, 42, 44);
- **8 only possible at the switch**: measure 5 (37, 39, 40, 43, 55), doc 3 (24, 47, 50).

The wrap-up's breakdown gives the same five numbers (38, 6, 1, 3, 8); which rows make each
is this page's reading of the reports, row by row.

In the morning the same 56 stood: ready 17, waits 7, on main 7, unchanged 6, code 8,
measure 5, doc 3, decide 3 (37 of 56 ready as data or done).

On 2026-12-28 the land forms were run for the first time (the last section): row 36 went from
"half" to "on main" and row 33 from "ready" to "half", and two things were found that no row
held: the site must carry the land `town`, and a browser could not enter a zone on a land
named as a map is.

## The order the switch-over applies and proves them

The card World 7 (TB-84) holds this as eight steps, and they are these. **On main before
it (code):** `world/ahead-of-the-switch` landed (World 0); the offline crowd finished, the
server's and the minds' tests on the land, each gate run once with `LAND=1` (World 6).

1. **The data:** make the patch on the then main (`make-switch-over-patch.py CHECKOUT
   OUT`), apply it; paste `valley-part.toml`'s three sections and its three fixture rows.
   Prove: `gm-tools words check`, `content check`, fmt, `cargo test -p gm-tools -p
   gm-content -p gm-words -p gm-core`.
2. **The land's gate rows** (NOTES): two `gm_gate` rows with `inside "monastery_valley"`,
   the leaves as props, the bars up to the piers' tops as the land then has them. Without
   the rows there is neither bar nor net.
3. **The play stack:** play.sh's lines (PEOPLE 1) with the lending's flags; one `play.sh
   start --fresh` and `people`; the people looked at once on the Green and in the Yard.
4. **With the stack stopped:** `gm-hub --retire-places town` once; then a run with a
   database of Town places (49): a character saved in the Town arrives where it should.
5. **The gates:** `journey-land.conf` becomes the journey's conf and `LAND=1` the default;
   the `.ui` texts (PEOPLE 2, 3); the journey recorded again once per control style;
   check-items, check-smithy, check-party, check-look, check-sound, check-web and
   check-journey once each.
6. **The measurements** into budgets.toml: `town_limit_s` and the first-frame number, the
   creation steps' wait (rows 37 to 40, 43, 55).
7. **The docs** (24, 47, 50) dated, with what was rejected.
8. **The whole check** once on a land with gates. The Town's files stay as a test map (48).

## What changed since the morning

From the report of K19 (the package "what the switch-over needs ahead of it", ended
2026-12-27 about 15:30), the day's runs to `main` and this tree (a4d26e88):

- 4, 6: waits → ready (E8 on main). 16: waits → on main (E5). 53: waits → ready (E5; the
  hinges are in NOTES). 54: code → on main (424, 427).
- 8: the Captain's row took its final numbers (413). 19: on main with E8's words.
- 12: found while this page was carried: the stage rows' words are on no branch of the
  remote; they are carried in `valley-part.toml` section 3.
- 26, 30, 31, 32, 34, 49: built on `world/ahead-of-the-switch` (K19's items 1, 2 and 5).
- 36: half (K19's item 3). 33, 35, 38: their `LAND=1` forms written on the branch, never
  run (item 6). 41, 42: not done (item 4).
- 48, 52, 56: decided by the architect in the owner's place on 2026-12-27; 52 and 56 are
  on main.
- 41, 42: done the same evening (package K25): the land forms of the server's tests and the
  valley's forms of the minds' two, on the tests' court; the rows say what holds.
- Not run on the branch, by K19's own word: the full `cargo test -p gm-bot -p gm-server -p
  gm-hub -p gm-ai` (gm-bot and gm-hub whole, three gm-server tests, no gm-ai), and every
  `LAND=1` gate. The Town's forms of the six gates are textually unchanged and were not
  run again.

## The land forms run for the first time (2026-12-28, board cards TB-83 and TB-138)

On `main` 3f0e6914 with the branch `world/gates-on-the-land`, the first build's land as its
pin (`0x32a7b51bccf489ca`), each gate once with `LAND=1`:

| Gate | What it showed |
|---|---|
| `check-items.sh --desktop` | 21 OK |
| `check-party.sh --desktop` | 30 OK |
| `check-smithy.sh --desktop` | 7 OK, after the spot by the smith was lifted: at z 6505 it lay 13.7 units in the ground (the ground before the smithy is at 6493.5), and the zone set the character down at the Green's rest place |
| `check-look.sh --desktop` | 76 OK; the offline crowd's picture taken and seen (row 36) |
| `check-sound.sh` | 15 OK |
| `check-web.sh --browser --software --hub` | 99 OK, 1 FAIL: the pointer after a click, which is red in the Town's form on that machine too (98 OK, 2 FAIL there; headless Chrome). On the machine's own GPU the WebGPU verdicts are red there as well: no adapter |

**Found, and cured on that branch.**
- *A browser could not enter the zone `town` on a land* ("This page is out of date"): the
  site holds the Town's map under that name (row 48: it stays, as a test map), and the
  browser client took a map of the zone's name of another build for the end, where the native
  client asks for the land of that name. Now the browser asks too.
- *The site must carry the land the zone runs on, under its name.* `scripts/build-web.sh`
  copies the country alone. The gate's land form links the first build into its own site as
  `town`; **the site that is deployed at the switch-over must carry it** (9.2 MB in 1,491
  files on that day): a line of the card World 7.
- `check-web.sh --hub` did not build the hub's ingest worker (every upload was refused on a
  tree that had not built it), and its failure branch died on `tail -8` of two files before
  its FAIL line. On a land the Arena is entered at its gate in the City alone, so the gate's
  land form travels on a third visit, from before the gate.

**The journey's parts on the land's journey stack** (`land-stack.sh start --journey`, then
`stage.sh journey`; action, the Soldier). Green: 10, 15, 20, 30, 40, 45, 48, 49, 60, 65.
What it took, for the land's stack alone: the corner's 16 lines read `{TOWN}`, which
`stage.sh` fills ("Town" on a map's stack, "Monastery Valley" on the land's), and part 48's
reads `{CITY}` ("City": its place is before the Arena's gate); part 15 walks to a dummy
first (`@land go to "Training Dummy" 160`: a newcomer arrives at the Gateway some thirty
metres from the Yard's dummies, and the first blow's lesson comes when one stands within a
few steps); part 49's spot before the Dungeon's door is given 8 units up (`stage.sh before`
puts a spot 1 unit over the thing's own height, which there is in the ground).
Red, and left for step 5 of the order above (the journey recorded again):
- 31 (the rack): the bow's shot at a dummy. From where the Town's steps leave the body, the
  nearest dummy is the range's, straight behind the rack (rack 78881,69072; the range's
  dummies 78977,69793 and north of it; the Yard's row 60 m west).
- 35 (the master): three swings and no hit: the Town's Yard's steps.
- 50, 54, 70 (the Dungeon twice, the Arena): they open the Travel card on the Green. On a
  land a door is entered where it stands; part 49 stands at the Dungeon's door and is green.
The Town's form of the whole journey, run after these changes on a map's stack: 15 parts
green, 83 pictures.
Rejected: making the five red parts green here (a red step in a land form is a finding for
the switch-over, and their steps are the journey's recording, which step 5 does once per
control style); `{TOWN}` written as the land's words in the parts themselves (the Town's
stack plays the same files until the switch-over).
