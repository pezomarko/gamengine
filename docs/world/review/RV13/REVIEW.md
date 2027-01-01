# Review RV13: a gate that opens by the journey, the browser's wait, the City's row houses, the world's edge mountains

Reviewer seat, 2026-12-27, 11:10 to 12:00. Read cold in a
worktree of the reviewer's own (left clean, detached at `701bf52b`).
(A) `3313cdd9`, `2d400eca`, `2aea22e0` of `world/journey-on-land-client` at `701bf52b`.
(B) `5bdad123`, `3bcd1444` of `world/country-generator`; `92811314` skimmed. Line numbers are
those commits'. Nothing is changed on any branch, nothing committed, nothing pushed.

**Verdict.** Two findings of the first rank, both in A, both by a run, both sent to the
orchestrator: written as WORLD.md 16 tells the switch-over to write them, the shut leaves are
solids of the land for everybody, so the gate opens to nobody (1); and the walls and piers
beside both gates are lower than a jump with the Leap, so a newcomer Huntress is on the road
beyond either gate five seconds after standing at the rest place beside it (2). One of the
second rank (3: no check holds a land with a gate). The rest third. **The bar itself holds**
against a walk, a jump and the Dash. **B holds**: no new way onto ground the mountains moved,
by a run; the houses' walls stand where they stood, by reading. RV11's two cures hold by
reading.

**How each was shown.** "run": a test of mine in `patches/`, appended to a file of the
checkout for one command and taken out again by the same command; it prints and, but for a
harness check, judges nothing. "computed": a script over the repository's tables. "read":
the code read, nothing run. No client, hub, session, browser or Postgres was run; no picture
was taken (two of the package's own were looked at).

**Three things I got wrong on the way**, so that nobody trusts the wrong line: (a) my second
message to the orchestrator named the Leap where the active my harness pressed was the
preset's Dash; logs 04 to 08 carry that wrong name in their ways ("Leap", "JumpLeap"). It was
corrected by message once log 11 showed it, and the scan was run again for each skill (logs
12, 13). (b) My third message counted 42 places, 23 of them south of the West Pass, and 3 for
the Leap alone; the log says 38, 19 and 2. Corrected by message. (c) Run 02 failed on its own
harness check and the first try of run 16 failed in my shell loop; neither showed anything.

## Rank 1

### 1. (A) The shut leaves, written as the document says, are solids of the land: the gate opens to nobody

- **Where.** `crates/gm-tools/src/land/things.rs` 1285-1330 (at `701bf52b`): every `gm_prop`
  of a land's places whose model has a blocking box becomes a land solid; `when` is not read
  there. `when` is read in one place, `gm-bsp/src/scenery.rs` 69, for drawing. `docs/WORLD.md`
  16 ("A gate that opens by the journey") tells the switch-over to add the shut leaves as
  props `when "locked:<key>"` and to move the open ones into the places as `when "open:<key>"`.
- **Shown: run** (`patches/rv13_gate_probe.rs`, log `03-gate-probe.log`). A standing hull swept
  600 u across each gateway with nobody's bar set, at five places across the opening:

  | land | the Narrows | the West Pass |
  |---|---|---|
  | the package's own test land (K12's `town`, not in the repository: lake, two `gm_gate` rows, four `gate_leaf` props `locked:narrows`) | stops 20.2 to 20.8 u before the line at all five (a hull's half, 16 u, and half of the 8 u that G11's page gives a leaf's box; the model's box itself was not read) | clear (no locked props were added there) |
  | a country without the rows (RV10's build of `a6388583`) | clear | clear |

  The two lands differ in build and commit as well as in the rows; the mechanism is the code
  above, and the West Pass of the same land is the control.
- **The package's own evidence does not show otherwise.** Its bound run asserts no position
  (its script `k12-gate-bound.ui`, not in the repository: `towards 83473 48880 6`, 120
  frames of `W`, a picture). Its picture `k12-bound-at.png`, as I read it, shows the bound body still
  between the piers after those two seconds of walking, the leaves not drawn. "0
  corrections" fits a client that holds the same solids.
  `gm-land/tests/gates.rs` builds a land with no leaf.
- **The case.** After the switch-over no character walks from the valley to the City, the
  Arena, the Tavern or the Market, bound or not; nor back. The same at the West Pass once its
  shut leaves are added. The open leaves as `open:<key>` props are solid for everybody too
  (they stand aside).
- **Not checked.** The West Pass with its shut leaves (no such rows exist yet); a client.
- **Cure.** The land build makes no solid of a `gm_prop` whose `when` names a `gm_gate`'s key
  (the bar is the collider for whom the gate is shut; the Arena's portcullis keeps its box),
  with finding 3's check; or the rows are written with models that have no blocking box.

### 2. (A) A newcomer Huntress is beyond either gate in five seconds: the walls and piers beside the bar are lower than a jump with the Leap; the Whelp's Dash does it at the Narrows' ends

- **Where.** The valley's closing walls and gate piers (`assets/land/valley/boxes.csv`, the
  build's rule for "the valley's closing barriers", `land check`'s rule of 96 u,
  `gm-tools/src/land/check.rs` 1447-1453); the bar's box (the opening, not the piers);
  `gm-core/src/sim/mover.rs` 1631 (the Leap adds its speed in the air as on the ground);
  `gm-core/src/build.rs` 464, 693-695 (a body's skill is its first active from the first
  second); `assets/content/bodies.toml` 67-76, 130-139 (Huntress, Hunter: `leap`), 103-108
  (Whelp: `dash`).
- **Shown: run**, the zone's own mover (`Zone::step`, `Zone::set_gates` with both bars as
  for an unbound character), on the run's country land
  (`target/land/country` built from the run's tree `251ace9a`); `patches/rv13_gate_ways.rs`.
  - *Newcomers' bodies, each at its floors, its body skill the active 1* (log `16`):

    | body | from | at | result |
    |---|---|---|---|
    | Huntress | r3's spawn 83185,49058 | the Narrows' wall 190 u west of the gate's pier (83157,48896): a jump 153 u before its line, the Leap in the next frame | over at 3.4 s; on the road at 83384,48536 at 4.8 s |
    | Huntress | r10's spawn 50860,95725 | the West Pass's wall 500 u south of the gateway (50480,95503), the same | over at 3.1 s; on the road at 50034,95916 at 5.3 s |
    | Whelp (jump, Dash) | r3's spawn | the first place | held |
    | Soldier (jump, Overhead) | r3's spawn | the first place | held |
    | Whelp (Dash alone) | r3's spawn, on foot along the wall | the Narrows' wall's west end (79546,49102), up its 37 degree slope (log `14`) | over at 16.7 s; on the road beyond the gate at 27.8 s |

  - *How wide* (the preset `musketeer`; 125 places along both posts' walls not nearer than
    96 u to each other, nine ways each from 560 u off; 7 places across each opening):

    | skill (log) | walls: places with a way beyond | the gateways, bar set |
    |---|---|---|
    | the Leap (`13`) | 38: the West Pass 19 south of its gateway (to y 89749) and 3 north; the Narrows 16, four of them beside the gate; all with a jump before, but 2 at the Narrows' west end | 13 of 126 ways beyond (Narrows 9, West Pass 4): over the piers beside the bar |
    | the Dash (`12`) | 10, the Narrows' two ends only (7 west, x 78820 to 79546; 3 east, a jump before) | 0 of 126 |
    | none: a walk, a jump | 0 | 0 |

  - The older country of `a6388583` gives 36 of the Dash's 41 ways (log `07`): not B's doing.
- **Why.** A jump and the Leap rise about 217 u on level ground (270 and 320 u/s against 800
  u/s2: computed; the runs passed a top 183 u over the feet). The piers' tops stand 139 to
  154 u over the sills, the walls' tops by the gates 97 to 128 (`boxes.csv`). The Dash's 900 u/s up the
  walked slope at the wall's end is turned into height: the body rose 338 u (log `05`).
- **Not run.** The Hunter (the Huntress's skill and floors); a body with points spent; the
  Brute's Charge beyond the one place (held); a client. The east end was not walked to.
- **Cure.** The barriers' rule and the piers take a jump with each body skill that moves a
  body (Leap, Dash, Charge), not a jump alone, and the bar covers the piers; and, as the net
  under every such way, the zone puts back a body found outside the valley while the gates
  are shut to it (`LandWorld::zone_at`), as the director does for a room: `sweep_ward`'s
  comment says who put the ward up sees to it, and for a gate nobody does.

## Rank 2

### 3. (A) No test and no check holds a land that has a gate

- `gm-land/tests/gates.rs`: level ground, one bar, no leaf, no wall. `land check` floods the
  country through its open gateways, so nothing asks whether the valley is closed with both
  gates shut; its barrier shots are "a run-up, a jump and a crouch" at the sides of solids
  (`check.rs` 1447-1453), with no skill; the same shots, 59,120, before and after B's
  mountains (the package's logs). Its own line says a side stands 264 u under reached ground
  at (2730, 1518 m) and goes on. **Read**, and the package's logs.
- **Cure.** A check on the switch-over's land: with each gate shut, no solid of the land in
  its bar and a body that has the right passes; from the valley's first spawn, with the bars
  set, no shot with a jump and a body skill comes down outside the valley's zone.

## Rank 3

### 4. (A) A body more than a unit inside a bar walks on, and three ways put one there
`collide.rs` 174-200. An arrival "beside" a taken saved place (`rest.rs` 160-168) and a rest
place's overflow (`rest.rs` 94-105) look for a spot with `world.rs` 154 `free_spot`, which
knows no bar: a spot 48 u off a body saved at a bar's face lies in the bar. It takes five
bodies standing round the place. **Read.** Cure: finding 2's put-back.

### 5. (B) The row houses' draws are tied: a roof and the next house's storeys are one number
`things.rs` 643, 665; `params.toml` 142 (seeds 0x524f58, 0x524f59). `unit(roof_seed + k)` is
`unit(storey_seed + k + 1)`: after a red roof the next house's draw says a storey fewer in
nine of ten, after a light one a storey more in three of four, after a dark one never a
change (the range of 2 to 5 storeys may stop either). The hash's
input is `(seed + k) ^ house`, so for k under 8 house h's row k draws what house `h ^ k`'s
row 0 draws: eight neighbouring house numbers share eight numbers, and the parts of one L or
court house draw alike row for row. **Read** (exact); the look was not judged on a picture.
Cure: one hash of seed, house, part and row, with the next change that moves the pins.

### 6. (B) The mountains' loop ends without a word when its cure did not work
`six/ground.rs` 2115-2190: a tile holding a zone's node that still turns its height step
after it was capped (its low nodes lowered) or after its peak was kept (its low nodes
raised) sets no `more`, and the rule returns `Ok`. The test that runs
(`six/tests.rs` 308-341) compares heights before rounding; only the ignored one sees a
rounded node. Today both pass (my run, below). **Read.** Cure: an error at the loop's end
if a holding tile is still in the difference.

### 7. (B) New platform calls on heights
`six/ground.rs` 2135, 2148: two `hypot` of whole numbers; `(di * di + dj * dj).sqrt()` is
the same on every machine. `92811314` (not in this run) 2310: a `sin` on a node's height
(the ledges' stair); a polynomial of `t` would do, before others take its pins. Either sits
on a rounding edge only by chance. **Read.** The rest of `92811314` was not read.

### 8. Smaller, by reading
- (A) A body another player sees walk through leaves drawn shut for the looker: WORLD.md 16
  says the leaves are drawn "for the character who looks" and nothing of this; undecided.
- (A) A companion and a creature have no bar (`order.rs` 116-122 sets them for hub
  characters); a bot's prediction has none (`gm-bot/src/bot.rs` 1105). No squad walks a land
  today, and within 375 m of a gate the only creatures posted are the two Watchmen, 208
  and 214 u from the bars (computed): no chase, no leash was there to try.
- (A) `2aea22e0`: the reload sentence is said when the zone's words equal the page's own
  (`online.rs` 1814): a page of another build of the words reads "away too long".

## What was asked and holds

- **The bar** (A.1): 126 of 126 ways held for a walk, a jump, the Dash and a jump then the
  Dash; the opening is as wide as the bar (run).
- **Getting up** (A.1): no walked ground of the valley is nearer to a rest place outside it;
  960 of 426,059 points of its outline are, at its south-west corner 1.1 km from a gate
  (computed, log `01`; whether those are walked was not checked). r3 and r10 lie 424 and
  405 u inside the gates.
- **The right** (A.2, A.3): I found no code that unbinds or takes a pass back. The zone sets
  the bars from the hub's journey at the arrival and at each reading and tells the client in
  the same call (`gear.rs` 351-369); the client sets its own every frame from that
  (`online.rs` 2189); a client's own claim is asked nowhere. Read.
- **The other side** (A.2), read, none of it run: the server has no summons; an arrival
  stands where it left, at the door of the zone it came from, or at the `first` spawns
  (`rest.rs`, `arrivals.rs` 300-317), so nothing sets an unbound body down beyond a gate but
  its own way there (finding 2). Peace lets a body through players' bodies; the bar is of
  the world it is swept against (`zone.rs` 1531, 1579), not a body. A body pressed at the
  bar when its right comes waits one control message for its client's bar to go; the altar
  and the Spring are far from both gates. The navigation knows no bar (one land for all).
- **RV11's cures** (`2d400eca`, `2aea22e0`): hold by reading. After the 30 s line the body
  ticks again; a tile not held is a wall to a sweep and a start in solid
  (`gm-land/src/world.rs` 245-249), so its prediction stands still and it moves by the zone's
  corrections; it does not fall. Not run in a browser, as the commits say.
- **The same land on every machine** (B.1), read: `count`, `rise` (the gable is the number
  0.6, no `tan`), the storeys and roofs are IEEE operations and whole-number hashes; no map
  is walked. The platform calls are the old ones: `hypot` at `things.rs` 584 (an extra
  storey), `sin_cos` in `gm-land/src/make.rs` 288, whose products now round at about 7,100
  more cuts.
- **The houses as solids** (B.2), read: the row houses share the part's corners (`make.rs`
  297-300), so the outline of every part is what it was: no new gap, no door walled in.
  Memory and the navigation's cost were not measured.
- **The mountains' two holds** (B.3), run: the package's two tests pass at `3bcd1444` (log
  `09`: 357,391 nodes moved, none of a zone; 3,638,710 cells reached, the flood the same);
  and of 8,111 cells the rule makes a floor that no flood reaches, the nearest is 79.9 m
  from a reached cell and 278 m over it (`patches/rv13_mountains_near.rs`, log `10`): out of
  any skill's reach. `land check` shoots no jump at these faces (finding 3).
- **Earlier reviews.** RV10 9: the margin is three nodes and the country's comparison is
  there, ignored. RV12 1: `3af81c0c` moves the three numbers (22, 39, 56 in `251ace9a`).

## What was not run

- Any `scripts/check-*.sh`, clippy, the packages' own suites (`gm-land`, `gm-core`,
  `gm-tools` whole); `land check` by me (the makers' logs of it were read).
- A client, a browser, a hub, a session, a Postgres (none was started). No picture.
- The City's cost: the server's memory for 7,102 more solids, a mind's search across a
  quarter. `92811314` but for one line.

## The runs, in order

| log | what | gave |
|---|---|---|
| `01` | rest places against the valley's outline (script) | "Getting up" above |
| `02` | the ways, on the package's test land | **failed on its harness check** (an open gate not passed): nothing; led to finding 1 |
| `03` | the probe across both gateways, two lands | finding 1 |
| `04` to `08` | the ways, a path, the route on foot, the older land, the way out; the active pressed was the Dash, **named "Leap" in these logs** | the Dash's part of finding 2 |
| `09` | the package's two mountains tests at `3bcd1444` | 2 passed |
| `10` | how near the mountains' new floors lie to reached ground | B.3 above |
| `11` | each body's own skill at the Narrows' west end | showed the wrong name; Whelp beyond, Huntress held there |
| `12`, `13` | the ways again, the Dash and the Leap, named from the kit | finding 2's second table |
| `14`, `15` | the way out by the west end: Whelp; Huntress (Leap alone: held) | finding 2 |
| `16` | newcomers at the walls beside the gates (first try **failed in my shell loop**: nothing) | finding 2's first table |

## Files

- This page; `patches/rv13_gate_probe.rs`, `rv13_gate_ways.rs` (five test modules: the ways,
  the route, the way out, whose skill, a newcomer; appended to
  `crates/gm-server/src/zone/rest.rs` at `701bf52b`), `rv13_mountains_near.rs` (appended to
  `crates/gm-tools/src/land/valley/tests.rs` at `3bcd1444`), `rv13_rest_beyond_gate.py`.
- Logs `01` to `16`: the review's own, not in the repository.
