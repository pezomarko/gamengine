# Review RV14: a dash that follows the ground on land, navigation tiles built off the tick's thread, a squad lent in the valley

Reviewer seat, 2026-12-27, 13:25 to 14:35. Read cold in a
worktree of the reviewer's own (left clean, detached at `8d3d5ac6`).
(A) `92f4d20d`, `867f02f8` of `world/dash-follows-the-ground`, and its later `95d5c505` (the
ways out, used as a harness). (B) `00cebcd5`, `b920fbfa`, `015570be`, `8ebdf8fa`, `a9fcd327`,
`8d3d5ac6` of `world/tiles-off-the-tick`, with `zone/lend.rs` as it stands there. Line numbers
are those commits'. Nothing is changed on any branch, nothing committed, nothing pushed.

**Verdict.** Both packages hold: nothing of the first rank in the mover's cure (A), in the
tiles' worker or in the line of `--lend-most` (B). **No finding of the first rank stands.** Two
of the second: the valley's land is open to a body on foot at two places that K18's trials and
the raised walls miss, and what holds an unbound body there is `main`'s net alone, which works
only on a land with the gates' rows (1); a squad is held for as long as its commander's client
sends frames (2). The rest third. RV13's three findings: 1 and 2 are cured (2 three times
over), 3 is open.

**Four messages went to the orchestrator, and two of them were wrong in part**; this page is
what stands. The first two called finding 1 first rank and said the zone has no rule that puts
an unbound body back. It has: `Run::keep_inside` (`zone/order.rs`, `9097a9db`, 11:44 today),
in `origin/main`, in both runs' trees and in K18's branch. I had read the zone at `8d3d5ac6`,
the tiles' branch, which is older, and did not look for it. The third message corrected that
and said the Leap still gets over the walls beside the gates (13 of 16 stretches): that was run
on a land built before `f13481ef`; on the three lands that carry it the same probe gives 0 of
258 ways. The fourth corrected that.

**How each was shown.** "run": a test of mine in `patches/`, copied into the checkout for one
command and taken out by the same command (a new file under `crates/gm-land/tests/`, or, for
the lending, lines put inside `zone/lend.rs`'s tests module and the file put back); it prints,
and judges only where said. "read": the code read, nothing run. No client, hub, session,
browser or Postgres was run (none was started); no picture was taken; no gate.

**"As a map"** in the tables below: the same ground through a wrapper that does not answer
`slide_steps_off`, so that the mover takes the old path on it. It is the old path but for the
slide's step off a face (WORLD.md 4), in the same build: a comparison of before and after on
the same ground, not the old commit.

**The four lands.** None was built by me. `K18/country` (the coder's, 13:15, `main` before run
8) and `K18/country-valley-shapes` (13:18, with `f13481ef`), both the coder's own builds;
run 8's (the country built from that run's tree, 13:44: `main` since `7db2c9fa`); run 9's
(the same, 14:12, the tree `a3e2e34c` with both packages in it). None is in the
repository: a land is built again by `gm-tools land build country`. **None has a gate's
row** (`land.gates()` is empty on all four): the bars in my runs are RV13's two boxes, as
in K18's `ways_out.rs`.

**Smaller things I got wrong on the way**: (a) my first message says "at most 10 frames over
4 u a dash on a floor" for an old client: that is the Dash (7 to 9); the Charge is 23 frames at
45 degrees (log `04`). (b) The first wider ring (24 s a run) showed the Dash and the Leap
leaving at the south-west corner and no walker; at 60 s the walker leaves too (log `06`): it is
no skill's way. (c) The flood's first run (log `07`) called a body 64 u past the valley's line
"out": that body stood on the inner hillside. From log `08` on, out is 1,024, 3,000 or 4,000 u
past the line, and what is claimed is where the mover stood. (d) In log `19` "ARRIVED" is a
body within 56 u of a cell 3,000 u past the line (2,950 to 2,994 u): counted apart from "OUT".
(e) The first build of the lending probe failed to compile; log `14` is the second.

## Rank 1

None.

## Rank 2

### 1. (A.3, the land) The valley is open on foot at two places; the net alone holds an unbound body there, and only on a land with the gates' rows

- **Where.** The Narrows' wall ends at 78820,49128 (`assets/land/valley/boxes.csv`, `Narrows
  watch post,wall stretch`, the westmost of 220; top 8070) on a hillside a body still walks. At
  the valley's south-west corner (about 50800,46700) there is no wall and no face. The net:
  `zone/order.rs` 154-210 at `a3e2e34c` (`keep_inside`): it returns at once on a land with no
  gate (`gates.is_empty()`).
- **Shown: run**, the zone's own mover (`gm_core::sim::Zone::step`; the bars set with
  `set_gates` as for an unbound character), the walker of K18's `ways_out.rs` (the Whelp's
  body, no skill pressed): forward held, the view turned to the next cell of a way, a jump when
  it stood still. The ways come from a flood of where a body stands (32 u cells; a step up of
  at most 0.9 of the way across; any step down; the bars shut), from r3's spawn 83185,49058.
  The flood alone over-reaches (it went through the walls' two ends, where the mover is held),
  so only what the mover walked is claimed. `patches/rv14_flood_addition.rs`.

  | from r3's spawn, on foot, both bars set | where the mover stood | after |
  |---|---|---|
  | round the wall's west end: along its inner side to 79616,49152 (z 7431), by 78592,49664 > 78080,49664 > 77952,49312 > 78464,48800 (z 8573, the highest: about 2,800 u over the gate), down the outer side along y 48640 | **the road beyond the Narrows' gate, 83357,48586** (z 5778; RV13 named 83384,48536 "the road") | **209 s**, 1 jump, 11,104 u |
  | the same way, on into Lake Country | 81975,45931 (z 5651), 3,001 u past the valley's line | 607 s |
  | to the south-west corner (the flood's way, a traverse of the southern hillside: not a player's) | 50853,46757 (z 5760), 1,561 u inside the line | 1,156 s, 53 jumps |
  | from there at its face, on foot | **45137,39301 in Lake Country** (z 1797, about 4,000 u lower), 3,003 u past the line | 50 s more |
  | by the corner, west | Quarry Hills' low ground: 42504,49739 (z 2872), 41095,45063 (z 2134); 2,983 and 2,974 u past the line | 2,138 and 1,978 s |

  The first row is the same to the unit on all four lands; the corner's two rows on
  `K18/country` and on both runs' lands (logs `11`, `12`, `13`, `23`; on the runs' lands the
  body was 4,003 u past the line at 45614,38417 after 56 s). Neither way touches a gateway.
  From the corner's place itself every body leaves (a walker in 31 s; log `06`).
- **Where the net would find it** (log `24`, run 9's land; the net's rule is where the body
  stands, so the mover's track tells): 41 s into the first way, at 78290,49097 (z 8282), just
  past the wall's end, 168 s before the road; below the corner at the valley's line,
  44022,42087 (z 1844), 31 s after the corner's place. The net itself: **read**, and its own
  test passes at `95d5c505` (`one_found_beyond_a_gate_shut_to_it_is_put_back_inside`, log
  `25`); its maker ran it on a test land with the rows (the commit's message).
- **How wide** (log `19`, `K18/country`): the flood finds a way more than 3,000 u past the line
  in 36 stretches of 4,096 u; given to the mover, 2 ended out and 19 arrived within 56 u of such
  a cell, 12 were held on the way (a face or a solid), 3 ran out of time. Sixteen of the 21
  stand high on the southern mountains (z 11,004 to 14,490: the mountain is ground a body
  walks, to 3,000 u past the line); whether those come down the far side was not tried. The
  five on low ground are the two ways above.
- **Why K18's trials miss it.** The ring runs straight at the steepest walked approach of
  twelve stretches for 60 s; the Narrows' test tries the wall's ends only between x 78,700 and
  79,600; both are ignored tests that print and judge nothing. My wider ring (24 stretches, the
  steepest approach and the one under the lowest face, straight and 35 degrees either side, 420
  runs) found the corner; only the flood found the wall's end.
- **The case.** The switch-over's land comes without the gates' rows, or with a gate whose
  `inside` is not the valley: no bar and no net, and no test fails (RV13 finding 3: nothing in
  the whole check builds or walks a land with a gate; `land check`'s gate rule,
  `gm-tools/src/land/check.rs` 504, has nothing to ask on these lands). With the rows: a
  newcomer who walks round the wall is put back at r3 with the gate's sentence, a second after
  he is past it.
- **Not shown.** The West Pass: the flood finds no way to the road beyond it (50034,95916) once
  its one leak at the wall (51707,98402) is shut out; no mover walked there. The net in a
  running zone on the country's land. A client.
- **Cure.** The check first: the switch-over's land is built with its gates' rows in the whole
  check, `gates()` is not empty and each names the valley; and this flood from the valley's
  first spawn with the bars shut, each way out given to the mover, as a test that judges
  (against the net: no body more than a second outside). Then, if the land is to hold by
  itself (the architect's call: the net may be enough): the wall goes on up the hillside to a
  face or a crag, and the corner is closed.

### 2. (B.4) A squad is held for as long as its commander's client sends frames: nothing lets go of an idle commander's squad

- **Where.** `zone/lend.rs` 180-191: recruits go only past the margin outside (`Lending::Out`).
  `zone/step.rs` 128-152: the idle kick asks for 120 s without an input datagram
  (`session.rs` 226), and `gm-net/src/client.rs` 441 (`local_tick`) makes one every tick, keys
  or none. The session's own clock of play (`session.rs` 347-356 `plays`, `played_at`: the last
  frame that differed) is what the raid's idle rule reads (`raid.rs` 656-690); the lending does
  not.
- **The case.** With `--lend-most 32`: thirty-two bound players stand in the valley, or within
  1,024 u outside its line, with the window open and do nothing. The thirty-third reads "Every
  recruit here is out with a squad. Yours join you when one comes back." and none comes back.
  A hidden tab is kicked after two minutes; an open one never. **Read**; no session was run.
- **Cure.** While somebody waits in the line, a commander whose `played_at` is older than a few
  minutes is let go of its recruits (no fight holding them) and told so; it joins the line's end
  when it plays again.

## Rank 3

### 3. (B.4) A commander whose slots are all its hires' waits in the line and is told again each time a squad frees
`lend.rs` 87-107: `lend_or_wait` does not ask whether a slot is free. **Run**
(`patches/rv14_lend_line.rs`, log `14`; `--lend-most 1`): a commander with three hires came to a
full valley: in the line, told. When the squad freed it was asked first, taken out of the line,
lent nothing, and at the next check put in the line again (told again): five times in three
rounds. It blocks nobody (the next in the line was lent in the same check). Cure: a commander
with no slot free is not asked.

### 4. (B.4) A body whose client has gone on to another zone is lent the squad that frees
`lend.rs` 151-176 lists every living body a client drives; a ghost (`hub_slots[..].ghost_since`,
kept up to `GHOST_TIMEOUT`, 10 s) is one. **Run** (log `14`): the ghost, first in the line, was
lent the freed squad while the commander behind it stood there. At most ten seconds and three
bodies made and removed. Cure: `lend_by_place` and `still_waits` pass a ghost over.

### 5. (B.4) The bound of 32 lives in one script
`scripts/dev/land-stack.sh` 321 is the only place that passes `--lend-in`, `--lend-after`,
`--lend-most` (`git grep` at `8d3d5ac6`). Whatever starts the country's zone after the
switch-over must carry them, or the valley lends without a bound and 64 commanders pass
`max_tick_p99_us` (COMPANIONS.md 14). **Read.**

### 6. (A.2) A blow's knock over 360 u/s goes no farther up a slope than on level land; on a map it is thrown
**Run** (`patches/rv14_held.rs`, log `01`): a standing body given a speed across the ground, up
a slope, nothing pressed.

| slope | knock | on land now: along, frames in the air | as a map: along, frames in the air |
|---|---|---|---|
| any | 320 u/s | 30 u, 0 | 30 u, 0 |
| 30 degrees | 500 | 50 u, 0 | 141 u, 19 |
| 30 degrees | 640 | 65 u, 0 | 296 u, 40 |
| 45 degrees | 640 | 65 u, 0 | 203 u, 39 |

The content's knocks are 320 u/s and less before the multipliers, so this is a body knocked
the way it runs, or a multiplier over 1.1. A blow's own lift (`Launched`, a knock's z) is kept:
it is in the speed the frame starts with. SKILLS.md 3.1 names the Leap and Haste under "any
body that fast", not a knock. Cure: a line there; nothing in the code.

### 7. (A.1) An old client against a new zone: corrections only
No wire number moved. **Run** (`patches/rv14_more.rs`, log `04`): the old path's prediction
started six frames back from the zone's own mover and run forward, every frame of 2 s.

| ground | move | frames over 4 u from the zone's body | the farthest |
|---|---|---|---|
| level, 10 degrees | any | 0 | 0 |
| 20, 30 degrees | Dash | 7, 8 | 22 u, 19 u |
| 45 degrees | Dash; Charge | 9; 23 | 11 u; 9 u |
| a 60 degree face | Dash | 10 | 95 u (83 of it upward) |

A page loaded before the deploy rubber-bands for a sixth of a second a dash on a slope, until
it is loaded again. The orchestrator's call whether the wire number moves with it.

### 8. Smaller
- (A) K18's two trials in `ways_out.rs` are ignored and judge nothing; `held_move.rs` holds
  planes. Nothing in the whole check walks real ground with the cure.
- (B) One tile a renewal for the whole country (`BUILDS_A_RENEWAL` 1, `director/land.rs` 53),
  commanders before the bodies a creature chases (`director.rs` 1625: their key is 0): as
  before K16, now a second later. Not this package's.
- Red on `main` alone, met on the way: `cargo test -p gm-ai --test skirmish`,
  `other_squads_and_other_leaders` ("no healer seed 1" clears the Warden), the same at
  `93a58c45`, `a9fcd327` and `8d3d5ac6` (logs `16`, `17`, `22`). The run's `06-tests` stops at
  `dungeon`'s failure before it.

## What was asked and holds

**A. The dash.**
- **Zone and prediction** (A.1): the same branch in every world. `LandWorld` answers for the
  ground, the solids and the pieces together (`gm-land/src/world.rs` 354-472), and every
  wrapper passes the answer on (`collide.rs` 258, 434; `fixture.rs` 630; `mover.rs` 655): a
  piece's floor and stair take the land's rule. **Run** (log `04`): the zone and a client's
  prediction (through `Composite` over `FixtureWorld`) the same to the bit on 62,370 frames of
  594 runs: Dash, Charge and Leap, six ways each, from the four sides of all seven pieces (the
  church, the cloister, the smithy, the four gates) and seven places of the valley's ground. At
  the pieces a held move is what it is as a map (level floors, no stair met).
- **What else is fast** (A.2), read: the mover's velocity is written by the Leap (`mover.rs`
  1730), a knock (`zone.rs` 3203), `Launched` (2925). No pull, no mount. Minds are moved by the
  same `step_mover` (`zone.rs` 1662): a creature's Charge and a companion take the rule. Haste
  moves `max_speed`. A body sliding down a face is not changed (the cap is at zero and above).
- **New ways** (A.3), run (logs `01`, `02`). On the valley's real ground, 741 places, 2,679
  ways a walker makes 300 u in 2 s: the Dash ends 60 u behind the walker 5 times (as a map 9),
  the Charge 4 (8); 100 u higher than the walker 3 (36) and 9 (22). The four worst, looked at
  frame by frame: a wall ahead that the walker's line missed, the same as a map, and the body
  walks away in every other way. Shapes: a ditch or a brook's banks 24 to 64 u deep, a bank up
  16 to 40 u, rough ground of 20 and 52 degree cells: the Dash covers its level reach (721 u),
  nothing sticks. Over a crest it no longer flies (721 u against 1,654). **Down a slope it
  flies as before**: 1,493 u at 10 degrees, 1,852 at 30 (level: 721), most of 2 s in the air;
  the contract says so; there is no fall damage in the game. Water is nothing to the mover.
- **The map side** (A.4): on a map both calls are the old call (`mover.rs` 923-927, 941-945:
  the test of the world comes first), no wrapper, no early return; the package's pins pass
  (`held_move.rs`, 6 of 6, log `03`).

**B. The tiles.**
- **The copy** (B.1), read: the job holds the store's tiles and entries (`tiles.rs` `job`), the
  open solids of the renewal (`fixture_boxes`: `solids_ways`, every door open, the same list
  every renewal: a door's state is in no tile, as before), the places and the ground behind
  `Arc`s (`add_place` copies on write). The worker's world is the renewal's: `LandCollider`
  passes every question to `ZoneWorld::collision`, with the job's boxes. The land is shared and
  never written; no lock is on the collider's path (none in gm-land, gm-bsp, `collide.rs`,
  `fixture.rs`). A gate's bar is a body's ward, in no tile (RV13).
- **The join** (B.2), read: one job a renewal is one tile and its rebuilds whatever the crowd
  (64 commanders: still one), so the longest wait is that job less a second; never longer than
  the stall it replaced. Dropped, the worker finishes the job in hand (and one queued) and is
  joined. A panic in the worker ends the zone at the next renewal (`worker.rs` `wait`: the
  channel is closed), and the release profile aborts on any panic: as a panic in the build on
  the tick did. Two zones have a worker each.
- **Determinism** (B.3), read: one job out at a time (posted only after the take-in, in the
  same call); `drop_idle` reads a tile's count of holders, and the job's copy is gone before
  its results are sent (`TileJob::run` owns it), so no count hangs on the thread; squads are a
  `BTreeMap`; `drop_idle` sorts with ties by place. The clock is in `LandStats` only (`waits`,
  `wait_*_ms`, `renew_max_ms`), which no test compares. **Run**: `a_slow_worker_changes_no_
  tick_of_the_zone` passes (log `15`).
- **The line** (B.4), run and read: a commander that falls keeps its squad and gets up by
  itself (`RESPAWN_MS`), and is asked where it gets up; one down in the line is passed over and
  keeps its place; one that leaves takes its squad with it (`human_gone`) and comes back to the
  line's end; a recruit down does not free a squad (`has_recruits`: standing or down); the
  journey cannot be undone (RV13); a body is lent once by its id.
- **The packages' tests** at `8d3d5ac6`: `gm-nav` 18 passed, `gm-server --lib` 92 passed (the
  worker's test among them), `gm-ai` all but the one that is red on `main` (finding 8); at
  `867f02f8` `held_move.rs` 6 of 6. `gm-core`'s own and the rest of `gm-land`'s were not run.

**Earlier reviews' cures.**
- **RV13 1** (the shut leaves as solids): `868184f7`, in `main` ("a gate's leaves make no
  solid; land check faults one in a bar"; `gm-tools/src/land/things.rs` 1331). Its subject and
  that comment were read, no more; nothing run: none of the four lands has a gate.
- **RV13 2** (beyond the gates with a skill): cured three times. The Dash: K18 (its own test,
  0 of 594 ways at the wall's ends; in my wider ring the Dash left the valley only where a
  walker does). The Leap: the walls, `f13481ef`: **run** (`patches/rv14_leap_addition.rs`): a
  Huntress from 560 u inside each wall stretch and pier within 700 u of a gate, a jump 100 to
  260 u before it and the Leap in the next frame, gets over 123 of 258 ways on `K18/country`
  (13 of 16 places at the Narrows, 11 of 27 at the West Pass; log `18`) and **0 of 258** on each
  of the three lands that carry `f13481ef` (log `26`). And the net (`9097a9db`, finding 1).
- **RV13 3** (no check holds a land with a gate): open (finding 1's case).
- **RV11, RV12**: not looked at again; RV13 did.

## What was not run

- Any `scripts/check-*.sh`, clippy; a client, a browser, a hub, a session, Postgres.
- The tiles' cost and waits (the package's measure was read, not run again); a zone under load.
- The West Pass by the mover; the southern mountains' far side; the net in a running zone.
- The Hunter, a body with points spent, the Brute's Charge at the walls.

## The runs, in order

| log | what | gave |
|---|---|---|
| `01` | shapes, a knock on a slope, the valley's real ground (867f02f8) | A.3, finding 6 |
| `02` | the four places a held move stood still | walls ahead, the same as a map |
| `03` | the package's `held_move.rs` | 6 passed |
| `04` | an old client; zone and prediction on real ground; the pieces (95d5c505) | finding 7, A.1 |
| `05` | the ring wider and at a slant, 420 runs of 24 s | the south-west corner |
| `06` | that corner, every body, 60 s, two lands | the walker leaves too |
| `07` | the flood, out at 64 u | **nothing: a body on the inner hillside** (c above) |
| `08` to `10` | the flood at 1,024 and 3,000 u, the mover on its ways | the mountain is walked; the walls' ends hold the mover |
| `11`, `12` | the flood kept out of the walls' ends; to the road beyond the Narrows; the coder's two lands | finding 1 |
| `13` | to the corner and out | finding 1 |
| `14` | the line's probes in `lend.rs` (8d3d5ac6); the first build **failed to compile** | findings 3, 4 |
| `15` | `cargo test -p gm-nav -p gm-ai` (8d3d5ac6) | stopped at `skirmish`, red on main |
| `16`, `17` | `skirmish` at `93a58c45` and `a9fcd327` | the same failure: main's |
| `18` | the Leap at the walls beside the gates, `K18/country` (95d5c505) | 123 of 258 ways over: the land before `f13481ef` |
| `19` | the flood's 36 stretches given to the mover | finding 1, how wide |
| `20` to `22` | `gm-nav`, `gm-server --lib`, `gm-ai --no-fail-fast` (8d3d5ac6) | 18, 92 passed; `gm-ai` 1 failed (`skirmish`, main's) |
| `23` | finding 1's ways on the lands of runs 9 and 8 | the same: 209 s to the road; out by the corner |
| `24` | the same on run 9's land, where the body first stands outside the valley's zone | where the net would find it |
| `25` | the net's own test in `gm-server --lib` (95d5c505) | 1 passed |
| `26` | the Leap at the walls on the three lands with `f13481ef` | 0 of 258 on each: RV13 2 cured |

## Files

- This page. `patches/rv14_held.rs`, `rv14_stuck.rs`, `rv14_more.rs` (files of their own in
  `crates/gm-land/tests/`, at `867f02f8` or `95d5c505`); `rv14_ring_addition.rs`,
  `rv14_corner_addition.rs`, `rv14_flood_addition.rs`, `rv14_leap_addition.rs` (appended in
  that order to a copy of `crates/gm-land/tests/ways_out.rs` of `95d5c505`; `GM_TEST_LAND`,
  `RV14_AT`, `RV14_OUT`, `RV14_BLOCK`, `RV14_TRIES`); `rv14_lend_line.rs` (inside the tests
  module of `crates/gm-server/src/zone/lend.rs` at `8d3d5ac6`).
- Logs `01` to `26`: the review's own, not in the repository.
