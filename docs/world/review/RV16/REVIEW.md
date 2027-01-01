# Review RV16: the world walk gate (A) and the shut valley's flood (B), read cold

Reviewer seat, 2026-12-27, 16:55 to 17:24. Read cold in a worktree of the reviewer's own,
detached at `45422458` and left clean; line numbers are `45422458`'s. Nothing changed, nothing
committed, nothing pushed. **How each was shown.** "run": the gate's own cut code (the Python
of `check-world-walk.sh` 110-149, copied out and run under the memory cap on the loop at
`45422458`), and the review's harness `patches/rv16_walker.rs` (copied into `crates/gm-bot/tests/`
for one command and taken out by the same command; dev build, `-j 4`, 1.2 s; log
`01-walker.log`): gm-bot's own `Walker` on the gate's eight legs with a body that goes where the
walker faces at 306 u/s (no mover, no land, no network). "read": the code read, nothing run.

**Verdict.** A: green does not prove two of the owner's three clauses. A stall of up to 2.5 s
at every border passes, and so does a stall the zone makes of seconds (1); eight corrections of
any size a leg pass as "no loss of position" (2). The legs do not walk every point of the loop:
on each City visit the walker skips the Great Square and still reports its leg done (4: run).
B: today the check is green because its input is missing (3). Its body does no jump, no Leap and
stands on no solid (5). The bars it floods against are taller than any bar the zone will have
(6). The walls' rule stops counting floors before the hasted Leap is at its top (7).

## Rank 1

### 1. (A) "No stall at a border": a stop of 2.4 s at each line passes, and the gate cannot see a stall the zone makes
- **Where.** `scripts/check-world-walk.sh` 354 and 368 (the line: half of 5 s of running).
  `crates/gm-bot/src/bot.rs` 1034-1038 and 900-902 (ground is the bot's own prediction). That
  prediction steps every tick of the bot's own clock, snapshots or none: `gm-net/src/client.rs`
  441. The tick verdict reads only mean and p99 a 30 s window: script 383-394.
- **The case.** At 306 u/s the line is 765 u in 5 s; a body that stands 2.49 s and runs 2.51 s
  covers 768: green, at all 16 crossings. A zone that freezes (a navigation tile built on the
  tick: "a fifth of a second ... stalls the zone for everybody", WORLD.md 7) never shows in the
  bot's ground, whose clock does not wait. One long tick in a window of about 1,920 is not the
  p99, and adds a 1,920th of itself to the mean: a 1 s tick adds 0.5 ms to a worst mean
  measured at 0.46 ms, against 8 ms. The line's `tick_us_max`, `late_us_max`, `overruns` and
  `tiles_wait_ms` are not read; `max_gap_ticks` is printed only, and a late tick skips no tick
  number (`gm-server/src/tick.rs` 45-54). **How sure:** read, and arithmetic; not run.
- **Cure.** Judge `tick_us_max` / `late_us_max` in the walk's windows (WORLD.md 1's 50 ms), the
  bot's wall time between snapshots, and ground over a short window (say 1 s).

### 2. (A) "No loss of position": a rate over the whole leg, of any size
- **Where.** Script 369-371: corrections / (leg seconds / 60) <= 1. `max_correction` is in the
  `walked` line (`gm-bot/src/main.rs` 605), never read. A step of 32 u or more is not ground
  (`bot.rs` 1036), and the walker aims again from wherever the body is (`walk.rs` 208-214).
- **The case.** The legs take 511 to 552 s, so eight corrections a leg are green (8 / 8.8 a
  minute). With `WHOLE=1` (75 minutes), about seventy. Each one may set the body hundreds of
  metres back or aside: the bot walks on from there, and the leg is green. The budget's own
  line says the walk measured 0.
- **How sure.** Read; not run. **Cure.** A count per leg of 0 (or 1) and `max_correction` of a
  few units, beside or in place of the rate.

### 3. (B) Green because its input is missing: the flood bars the gateways that no land of main has
- **Where.** `crates/gm-tools/src/land/check.rs` 1552-1576. With no `gm_gate` it bars the box
  of each post's two piers (`boxes.csv`). The zone with no gate has no bar, and `keep_inside`
  returns at once (`gm-server/src/zone/order.rs` 165-167). No land on main has a `gm_gate` (none
  in `assets/`; nothing in `gm-tools` writes one). Also green: no zone `monastery_valley` (all
  zeros, check.rs 1536-1550); no spawn standing in the valley (0 seeds); gate rows that
  `gates_in` drops without a word (no key, a size of 0: `gate.rs` 37-53), then the piers again.
- **The case.** Today the check says "the valley shut ... 0 beyond" while a stack shuts nobody
  in. That state itself is known (WORLD.md 16, "Today's stacks shut nobody"; the hand-over 3;
  RV14 finding 1). What is new: the check that stands for the clause is green through it, and
  stays green after the switch-over if the rows come in malformed.
- **How sure.** Read.
- **Cure.** A fault, not a fallback: a land with the valley and fewer than two gates whose
  `inside` is the valley; 0 seeds; a reached count under a floor.

## Rank 2

### 4. (A) The legs skip the Great Square on each City visit, and are done
- **Where.** `crates/gm-bot/src/walk.rs` 210-214: progress is the nearest point of the next 40
  segments (`LOOK_ON`, about 480 m of the loop), never back. The loop comes in to the Square
  and goes out on the same avenue. Its points going out lie 0.0 to 0.3 u from those coming in,
  448 to 464 m on, within 40 points (run: the loop scanned). Legs 2, 4, 6 and 8 hold one such
  stretch each. No verdict reads the metres walked (script 366: `done` only).
- **Shown: run** (the log's 24 `leg` lines). On every offset tried (0, +1, -1 u), the walker's progress
  jumps by 398, 309, 418 and 263 m of way on legs 2, 4, 6 and 8, at the avenue into the Square.
  It turns back there and is done: leg 2 went 4,878 m of 5,278, leg 6 went 5,148 of 5,568. Set
  on the avenue 0.2 u to the right of the line, it jumps; on the line or left of it, it does not
  (the log's seven `off the line` lines). The commit's own run agrees. `a2bf148c` says "legs 4,884 to 5,282 m". Leg
  6 is 5,575 m of loop by the gate's own cuts (run), so it was walked short there too.
- **The case.** The script says the legs "together are every point of it" (14-17); they are
  not. Nothing the owner's clauses name was lost: no border lies in a skipped stretch.
- **Cure.** Progress only advances to a segment adjacent to the current one (or a few metres
  on). The gate then fails a leg whose metres walked fall short of its way by more than a few
  per cent.

### 5. (B) The flood's body: no jump, no Leap, nothing stood on above its ground
- **Where.** `check.rs` 1606-1614: one stand per 32 u cell, with gm-core's player hull let down
  from ground + 88. Its box spans ground + 64 to ground + 120, so a cell is lost under anything
  lower than that (a crouched body passes 29 u), and on any solid whose top is more than about
  64 u over the ground. 1654 and 1731: up a step (18) and a floor's rise across the cell; never
  up across a cell that is no floor.
- **What it leaves out.** A jump (45.6, tucked 59.6) over a band of face 32 u or more wide; the
  Leap, a newcomer Huntress's from the first second (590 u/s up, 231 u over the floor at the
  top, about 19 m on); the Dash; a knock (up to 320 before the multipliers, `gm-core`
  `sim/zone.rs` 3202-3206); a body on another's head (56 u more); rock tops, roofs. Only the
  walls' rule counts the Leap and the Dash, and only at closing barriers
  (`valley/things.rs` 530-562). The open hillsides are not barriers: past the walls' ends, and
  the south-west corner where RV14 walked out.
- **The case.** The air-climb flood finds 3,655 cells out in 68 places, most of the south
  edge, all over faces of 45 to 67 degrees (WORLD.md 16). Once the mover's cure lands, the floor
  flood is the only fault, and each of those faces under about 7 m is a candidate for a jump and
  the Leap that neither flood asks. **Not shown**: no place on the country was tried.
- **Cure.** A Leap edge in the flood: from a reached cell to a floor up to 231 u higher within
  19 m, the straight path clear. The ways it adds go to the mover (RV14's walker), as a test that
  judges.

### 6. (B) The flood's bars are columns of any height; nothing holds a gate's bar to its piers
- **Where.** `check.rs` 1600-1605 bars every height in the bar's footprint. The zone's bar is
  the box `origin` +/- `size`/2 (`gate.rs` 42-46). `gate_bars` (check.rs 503-527) asks only that
  no solid stands in it. The barrier shots trace `LandWorld`, which has no bar (`probe.rs` 698).
- **The case.** The tests' rows are 144 u tall (`gate.rs` 85-86, `zone/rest.rs` 930,
  `gm-land/tests/gates.rs` 27). The piers stand 200 u over the road in the table, 6,172 and
  8,133 u high on the built land (WORLD.md 16). A jump and the Leap clears 231 u; a bar copied
  from the tests is crossed while the flood says shut. The net (`keep_inside`) still puts the
  body back.
- **Cure.** `land check` faults a gate whose bar top is under its piers' tops or under the rule's
  top for its footprint. The flood bars a cell only where the bar stands over that cell's
  arrival.

### 7. (B) The moves' floors stop at 17 m; the hasted Leap is at its top at 19.5 m
- **Where.** `assets/land/valley/params.toml` 552, `reach_m = 17.0`: by hand, from "590 / 800 s
  at 730 u/s". `valley/things.rs` 435 counts floors only within it. The rule's own moves are
  faster: the Leap 356 + 400 = 756 u/s, at the top of its flight at 17.4 m; the hasted Leap 845
  u/s, at its top at 19.5 m (from a floor up to 20 m off it arrives 231 u over it, from 25 m
  216 u). The shots launch the Leap from 12.5 m at most and never hasted (`probe.rs` 655, 798-800).
  `the_barrier_moves_run_as_fast_as_the_content_s_fastest_bodies` ties no reach to a move.
- **The case.** On ground that rises away from a way-out barrier on the valley's side, a floor
  17 to 25 m off and more than the 32 u margin over the highest floor within 17 m gives an
  arrival over the top. **Not shown**: no barrier was measured.
- **Cure.** Count floors out to where the fastest move's arrival falls under the top (about 30
  m), as the running jump's 40 m does; or derive the reach from the moves and test it.

## Rank 3
- **8. (B) The grid.** 32 u cells for a 32 u body: a passage 32 to 64 u wide (a bar's end and
  its pier, two solids) is found only where a cell's middle falls in it (`check.rs` 1582-1605).
  Read.
- **9. Copies.** The flood: step 18 and floor 0.7 (`check.rs` 243, 1654), not `MoveVars::QUAKE`.
  The rule: jump 270, gravity 800, tuck 14 (`things.rs` 88-91, 408), crouch-jump 59.6 and run
  320 (params 529, 534). The test checks the Dash's 900 and the Rush's 700 against its own
  literals (`valley/tests.rs` 2300-2301). `zone_said` is written twice, in `gm-bot/src/walk.rs`
  20-34 and `gm-client/src/land.rs` 102-122, so the gate judges gm-bot's copy, not the client.
  A faster body moves the moves' speeds (`probe::fastest`, held to the content); a change of
  gm-core's step, jump or gravity moves neither the flood nor the rule (the shots would see the
  jump only within 12.5 m). Read.
- **10. The air-climb flood under-counts.** Its step is the same 18 + 1.02 across, so it does
  not go up faces of 58 to 67 degrees that the air climb climbs: its 3,655 is a floor. Read.
- **11. Red with nothing wrong.** The p99 of 12 ms is wall clock (WORLD.md 11 puts its 9.1 ms
  at load 4.6 to 6.8 down to "the machine's load"); the line's `own_us_max` is not read.
  `offline` waits 10 s for the hub's save (script 308-314). Script 21's "the zone's ticks" are
  the bot's own.
- **12. Not measured.** The velocity at a crossing (WORLD.md 1, point 1); frames only in
  `CROSSINGS=1` (6 of 16 crossings, inward, outside the pass). A leg is done within 16 m of its
  end after 64 ticks without a metre (`walk.rs` 225): harmless, cuts are 300 m from borders.

## What was asked and holds
- **The legs and the borders (run).** The gate's cut code gives 8 legs of 4,998 to 5,575 m. Each
  holds two crossings, 16 in all, each 300 m or more from a cut, and the legs share their ends.
  The set-down check (64 u) and the hub's record (1 u, 0.05 degrees) are sound (read).
- **A travel card or a handoff (read).** One zone process. A ticket, a refusal, a scene or a
  kick lands in `asked` (`bot.rs` 1212-1258), and a second session in `sessions`
  (`hub_flow.rs` 478, 499). Either is red.
- **A zone not named (read).** The column is the designer's table, read by people (WORLD.md 17);
  it is not drawn from the outlines, so the comparison is a real one, of gm-bot's copy (9).
- **The flood against the net (read).** The net puts a body back anywhere past the line; the
  flood allows 12 m, so the net is stricter. The net's put-back points are spawns
  (`gm-server/src/world.rs` 90), which are the flood's seeds.
- **Deep water (read).** `valley_shut_with` never closes deep water: it stands on the bed as on
  dry ground. A way out through water of any width would be in its count, and its maker's run
  reports none (not run by me). At the Narrows a grille (a clip from 32 u under the lowest bed
  to the stretches' tops: params 231, 533) closes the stream. The pool and the mill pond lie
  inside. So no way out of the shut valley leads through deep water, narrow or not, on the
  flood's own walking model. The known closing of deep water is in `reach_with` (the way-out
  flood) alone.

## What was not run
- The gate itself, any `scripts/check-*.sh`, a stack, a bot over the network, the mover.
- `land build`, `land check`, the flood, the shots, the net: B is read only.
- The harness's body is no mover: it shows how the walker reads its way, not where a body
  goes. The commit's own numbers agree with it to within 6 m on the shortest leg.

## Files
This page. `patches/rv16_walker.rs` (for `crates/gm-bot/tests/`; ignored, needs `RV16_LEGS`, a
directory of the gate's `leg-N.txt`). Log `01-walker.log`: the review's own, not in the
repository.
