# Review RV15: the air-climb cure on land (A); the walk gate (B) and the land check's flood (C) NOT read

Reviewer seat, 2026-12-27, 14:50 to about 15:25, cut short by the owner's order to wrap up.
Read cold in a worktree of the reviewer's own (left clean, detached at `95a52a18`). Line
numbers are `95a52a18`'s unless said. Nothing changed on any branch, nothing committed,
nothing pushed. **Only A was reviewed, and only in part. B and C were not opened.**

**Verdict on A.** On planes the cure does what it says: no climb. No finding of the first rank
is shown. Two of the second rank come with the cure and are shown by a run on made lands only
(not on the country's land): a body in a fold of faces can no longer get out (1), and a body
that holds forward into a face hangs on it instead of sliding (2), which the contract's own
sentence denies. One more of the second rank by reading (3).

**How each was shown.** "run": my file `patches/rv15_walk.rs`, copied into
`crates/gm-land/tests/` for one command and taken out by the same command, at `95a52a18`, one
run, 5 tests, log `01-synthetic.log` (`-j 4`, dev build, 3 s). It prints and judges nothing. Lands of its own making (128 u cells, faces as
planes). "as a map": the same ground through a wrapper that does not answer
`slide_steps_off`, so the mover takes the old path (the old path but for the slide's step off
a face), in the same build. "read": the code read, nothing run.

## Rank 1

None shown.

## Rank 2

### 1. (A.2) A body in a fold between faces steeper than a floor cannot leave it; in a pit it stays for good
- **Where.** `crates/gm-core/src/sim/mover.rs` 944-948 (every frame through `Held`), with
  `crates/gm-core/src/movement.rs` 169-187 (a face under a body is no ground) and 189-200 (no
  jump off the ground). Until the cure the air climb was the way out.
- **Shown: run** (log lines 68-152; 16 ways tried for 10 s each: eight directions, forward
  held, with and without a jump every 20 frames).

  | made land | now | as a map |
  |---|---|---|
  | a pit, four faces of 50 degrees to a point | rests in the air; best way rose 27 u, never on ground | rose 202 u, stood on ground: out |
  | the same, 56 and 62 degrees | rose 0 u, 0 u away | rose 166 and 146 u in 10 s |
  | a gully of two faces, level bed, 50 / 56 / 62 | along the bed 125 / 104 / 58 u in 10 s; up 28 / 0 / 0 | along 291 / 258 / 206 u; up 180 / 169 / 121 |
  | a gully whose bed falls 10 degrees | 308 / 89 / 71 u down the bed in 10 s | 790 / 279 / 223 u |

  The body is never on ground there, so it cannot jump; its air control (30 u/s) is all it has.
- **Not shown.** Whether the country's land has such a fold within a body's reach. The scan
  for it is written (`rv15_5_where_a_body_rests_on_no_floor`, needs `GM_TEST_LAND`) and was
  not run. `assets/words/en.toml` has no word for an unstuck command (grep); what a login does
  with a body in a pit was not read.
- **Cure.** Run that scan on the country's land first (minutes). If it finds places: make it a
  rule of `land check` (a place where a body let down rests on no floor and reaches none is a
  fault), and let the zone put back a body that has rested on no floor for some seconds, as
  `keep_inside` puts one back. Not a jump from a rest on a face: that climbs 43 u a jump.

### 2. (A.2) A body that holds forward into a face of 50 to 67 degrees stops and hangs on it; WORLD.md 4 says it slides
- **Where.** `mover.rs` 637-650 (`Held::trace` lays the normal level) with `movement.rs`
  341-365 (the slide between the laid-level wall and the true face ends at speed nothing).
  `docs/WORLD.md` 4, the new paragraph: "so a body slides down or along it".
- **Shown: run** (log lines 9-55, 11, 15). Let fall from 150 u over the face with forward
  held into it (or facing along it and strafing into it): at 50 degrees it stops 36 u below
  where it met the face and stays 6 s (creeping up 0.5 u/s); at 60 it stops 55 u below and
  stays; at 67 it stops and stays (speed 0); at 70 it slides at 12 u/s. Nothing pressed, or
  forward at 60 or 80 degrees to the face: it slides to the foot as before. A walker that
  jumps into the foot with forward held hangs 15 u up (50 degrees) and 21 to 25 u up (60
  degrees, creeping up 2.4 u/s over the 2 s watched; the package's minute-long test bounds it
  at 64); let go, it is on the floor within half a second. As a map it climbs (18 and 14 u/s).
- **The case.** Any body can stand still on a cliff out of reach of what fights on foot; a mind
  that steers into a face (minds are moved by the same `step_mover`: RV14 read it, I did not
  again) hangs there instead of coming down.
- **Cure.** After a laid-level bump give the next bump its true plane with the frame's own
  downward speed kept (the body then slides under gravity while its push is spent on the
  wall); or keep it and correct the sentence in WORLD.md 4. The architect's call.

### 3. (A.5 and C, read) The land tools' own walkers still move by the bare `player_move`, without the cure
- **Where.** `crates/gm-tools/src/land/check.rs` 1887, `land/nav.rs` 382, `land/probe.rs`
  62-77 (its comment: "as `step_mover` runs it"). None goes through `Held`. **Read at
  `95a52a18` only**: C's branch may have changed them; I did not open it.
- **The case.** These walkers still climb every face under 67 degrees. Where they look for a
  way out they over-reach (the safe side: a way no body has). Where they say ground is walked
  (a route of `land nav`, the check's walk to a place) they can pass where a body now stops.
- **Cure.** gm-core gives one public function that moves a body on a land as `step_mover`
  does, and the three call it.

## Rank 3

### 4. (A.4, `ce764251`) The fastest body leaves the ground on floors of 37 to 44 degrees and gets up them slower than a slower body
Run at `95a52a18` through the old path (log lines 87-112), which is the path `ce764251` gives
a runner under 1.1 times its run; `ce764251` itself was read, not run. 200 frames from 400 u
before the foot, a jump at frame 110: at 350 u/s the body ends at x 658 (37 degrees) and 632
(44), 32 and 34 frames in the air; at 379.5 u/s at 584 and 504, 100 frames in the air; at 474
at 662 and 568, 121 frames. Cure: the owner's call; one way is that a ground frame with no
jump pressed gives no lift on a land whatever the speed.

### 5. (A.1, read, a guess) A ridge between two floors can meet a walker as a wall
`crates/gm-land/src/trace.rs` 130-143, 166-177: a prism's edge bevel can be steeper than its
top (the diagonal's `[-c, 0, s]` against the top's `[-b, b-c, s]`: with b = c/2 the top is a
floor up to c = 1.44 s, the bevel a face from c = 1.02 s), and `Held` lays every such plane
level. Whether a walker on the country's ground is turned aside by it was not run:
`rv15_4_the_links_of_the_nav_walked` is written for it (every link gm-nav's rule makes from a
sample of the valley, walked by the mover, now and as a map) and was not run.

## What was asked of A and holds
- **No climb on a plane: run.** Walking and jumping into faces of 50 and 60 degrees: the
  highest 27 u (the jump), then the hang of finding 2; as a map 66 and 51 u in 3 s. RV14
  finding 1's cure holds on planes. **On the country's land (the Narrows' wall end, the
  south-west corner) it was not run.**
- **An old client against a new zone (A.3): run** (log lines 118-138). No frame over 4 u on
  floors of 0 to 45 degrees, walking, at a slant or jumping. Against a face of 50 or 60
  degrees: 4 to 6 frames over 4 u in 3 s, the farthest 16.6 u. Corrections only.
- **Wall time (A.4): read.** Nothing in the cure counts time: it is a test of one sweep's
  geometry (`mover.rs` 642-647), per tick. Main's pace changes how often a tick comes.
- **The map side (A.5): read.** `holds_to_ground` is false on a map and the old call is taken
  (`mover.rs` 949-951). The package's pins (`held_move.rs`) were not run by me.
- **Steps (A.1): read.** A step's side is upright (normal z of 0), which `Held` leaves alone
  (`mover.rs` 642 asks z over 0). Not run on the church's steps, a bridge or a gate's sill.

## What I got wrong on the way
By reading I expected a runner over 360 u/s along a face to keep an air climb of about 7 u/s.
The run does not show it: the highest 1.4 u in 8.5 s at 379.5 and 474 u/s (log lines 92-107).

## NOT read, NOT run
- **A**: the three probes on the country's land (`rv15_4`, `rv15_5`, `rv15_8`: written, never
  run); the valley's two ways out of RV14 with the cure; a knock or a pull onto a face; the
  pieces' steps; gm-nav against the mover beyond its rule (`gm-nav/src/lib.rs` 170-183);
  `1ee671df` and the merge `eb579ffa`; `ce764251`'s tests; the package's own tests; clippy.
- **B (the walk gate)**: nothing. Not `scripts/check-world-walk.sh`, not gm-bot, not
  `budgets.toml`, none of `a2bf148c`, `1fd659e9`, `2bbd984e`, `b5b3125b`.
- **C (the flood)**: nothing of `14619682`, `41d002fb`, `8f0ec274`, `186fca6a`. Finding 3 is
  from A's tree.
- RV13's and RV14's other cures were not looked at again.

## Files
- This page. `patches/rv15_walk.rs` (a file of its own for `crates/gm-land/tests/`; tests 1,
  2, 3, 6, 7 need nothing; 4, 5, 8 are ignored and need `GM_TEST_LAND`, grid by `RV15_STEP`).
- Log `01-synthetic.log`: the review's own, not in the repository.
