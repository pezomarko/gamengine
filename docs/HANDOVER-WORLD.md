# The world: one country of nine zones. A handover (2026-12-27)

> **Since 2026-12-30** the starting valley's open work is carried on under new orders of
> Josip's: the start and the training ground move into the monastery, the valley gets hills
> and a forest, and a monk asks questions that teach the kit. `docs/world/monastery/` has
> the decisions and their review, and the cards are TB-190 to TB-230 ("Monastery 1" to
> "41"). Of this page's cards, World 7, 9, 11, 17, 18 and 19 (TB-84, 86, 88, 94, 95, 96) are
> taken into that work, some of them changed: each card's note of 2026-12-30 says how.
> Sections 1 to 4 and 6 to 9 stand as the record of 2026-12-27; section 7 is still how the
> land is worked on.

For whoever goes on with the open country: nine zones of about 3 km walked on foot with no
loading screen, a walled city in their middle, a starting valley finished in full. The team
that built it from 2026-12-24 wrapped up on 2026-12-27 on the owner's order and wrote the
open work as twenty cards on the team's board (World 0 to World 19, TB-77 to TB-96). This
page is the way into those cards: where the goal stands, what is on `main` and by which
runs, what exists only on the team's machine, each open card with what it needs first, the
files it touches and its checks, the decisions taken, and how the land is worked on. The
contracts stay where they are and win over this page: `docs/WORLD.md` (the land: its
section numbers are named below), `docs/START.md` (the start phase), `docs/COMPANIONS.md`
3.4 and 14 (lent squads), `docs/SKILLS.md` 3.1 (the Dash), `docs/HUB.md` 3.11 (a character
on land), `docs/BUILDING.md` "Land" (every command). The team's working documents are in
`docs/world/` (section 10).

**State of main on the day.** `main` was 36b9bde8 after the team's sixteenth run (pull
request 445, 2026-12-27 15:20) and a4d26e88 when this page was written (one pull request
of another session on top, 446: the land check's barrier shots run as fast as the fastest
body). All nine zones and the City stand on `main` and are walked in one piece, served by
one zone process; the valley's land, places, people, fights, journey on land, peace, gates
and lent squads are there. The team's own estimate at the wrap-up: about 80% of the goal.
Not on `main`: five branches that exist only on the team's machine (section 4), and the
nineteen cards of section 5.

**Nobody has walked it.** Every judgement below was made by agents, from pictures, traces,
bots and tests. The owner has not walked or played the land; feel is judged by people
(`PLAN.md` 11.6), and that judgement may send finished things back. The card World 17
prepares the session.

**What this page is made from.** The cards' texts, the wrap-up's breakdown of 2026-12-27
15:30, the orchestrator's log of the runs, the last reports of the packages, and this tree
(a4d26e88). Percentages are the architect's estimates from the counts beside them; the
counted things are not of equal weight. What was not checked is said where it stands. The
branches of section 4 were not read for this page: what is said of them is their makers'
word.

---

## 1. What was ordered

The order (2026-12-24, by the admin who ran this team: "the owner" below) asks for one
country of nine zones of about 3 km, walked from one into the next with no loading screen;
the City in the middle with a gate in each of its four sides; Monastery Valley, the
starting zone, finished in full; and, last, new characters arriving in the valley while
today's Town is retired. Its reference for the world is vanilla World of Warcraft (the
game of 2004), for qualities: a world walked on foot with no loading screen, zones of
several kilometres, a safe valley to begin in, a city one walks into. The qualities are
taken; every place, name and map is made here.

It is ordered in five steps, and section 2 reports by them:

1. a prototype (two test zones) and the contract, `docs/WORLD.md`;
2. the engine work (land, collision, drawing, interest, navigation, the border, the hub);
3. nine zones blocked out, the City working, and the walk proven by a gate of its own;
4. the starting valley finished;
5. the switch-over from today's Town.

The sentences of the order the open cards hang on, as the cards quote them:

- **The world is closed by what is seen.** "Mountains, a gorge and the sea close the world
  ... No invisible walls."
- **The proof.** "The proof is a gate of its own: a bot walks a loop through all nine
  zones, in and out of each of the City's four gates, over real network transport with no
  travel card, no stall at a border and no loss of position, and the same walk is captured
  at 1080p." Of a crossing: "no frame is longer than 50 ms because of the crossing, on the
  integrated GPU the repo measures against".
- **A blocked-out zone** has the final shape of its land, water as a flat surface, roads,
  its landmark as plain volumes at true scale, a joined border on every side or a closed
  edge of the world, its names, an arrival point, signposts at the road crossings, sky and
  fog.
- **The City** has the wall, four gates, streets, river and bridge, quarters, the Bell
  Tower seen from outside, the places the game needs. "It is where everybody gathers, and
  a zone holds 64 players today: say how the City holds more. It is the densest thing to
  draw: say what a street view costs on an integrated GPU, and whether walls and houses
  are used to cut what is drawn and sent."
- **The valley is finished** when nine conditions are true: land, landmarks, the start
  phase re-placed, places, people, things to do after the rite, life and death, sound, and
  "it holds": "With 64 bodies in the zone the server's tick and the bytes per player stay
  inside budgets.toml. The frame budgets of the contract hold in the native client and in
  both browser builds." And: "A set of standard 1080p views of every landmark exists for
  review."
- **The switch-over.** "New characters arrive in the starting valley, which takes over the
  start phase from today's Town; the City takes over the rest. The journey's stages and
  numbers do not change, only where they happen."
- **Checkpoint D**: "The starting zone is finished ... and the switch-over is ready. ... A
  play session is prepared for me: one command, and a page of what to look and listen
  for." **Checkpoint E**: "everything rebased onto the newest main and green, the packages
  in the order they should be merged, what is not done, and what you would do next."

## 2. Where the goal stands, step by step

From the wrap-up's breakdown (2026-12-27 15:30, `main` 36b9bde8).

| Step of the order | State | Counted |
|---|---|---|
| 1. Prototype and `docs/WORLD.md` | done | 9 of 9 contract questions answered; two test zones (Quarry Hills and the City: "the pair"), a one-command build, captures |
| 2. Engine work | on `main`, two known defects | 7 of 7 areas on `main` (land, collision, drawing, interest, navigation, the border, the hub's part). Open: deep water does not carry a body back (World 1); the air climb (World 0, World 2) |
| 3. Nine zones, the City, the walk gate | about 85% | 9 of 9 zones on `main`, walked in one piece, one zone process. The City: 12 of 12 required things on `main` (wall, four gates, streets, river, bridge, quarters, Bell Tower, market grid, forge, tavern, Arena's door, arrival points); 1 of its 3 design answers backed by a current number. 5 of 5 closed ways out stand as landmarks. The audit of the morning: 94 of 108 rows stand, 14 partly, 0 missing, not recounted. The walk gate: built, green twice (8 bots, all nine zones, the City's four gates in and out, 0 corrections), captured (218 frames), **not on `main`**. The world closed by the land: 1 of 3 (the walls hold against a jump, the Leap and the Dash; the air climb's cure is held back; the sea is open) |
| 4. The starting valley | about 80% | The audit of the morning: 116 of 147 rows stood; about 12 more cured on `main` since, not recounted. The nine conditions: 2 done (places; life and death); 2 done but for a remainder (land: the final water is on a branch; landmarks: the quarry's top, lighter walls); 3 built and waiting for the switch-over (the start phase re-placed; people; things to do after the rite); 1 partly ("it holds": 2 of 5 proofs done, 2 partly, 1 missing); 1 not done (sound) |
| 5. The switch-over | 68% prepared, nothing applied | 56 lines: 38 done or ready to apply, 6 built on a branch, 1 half built, 3 code not started, 8 only possible at the switch (5 measurements, 3 documents): `docs/world/switch-over/READY.md` |

In all: 109 pull requests of the team's on `main` (both of its goals: the abilities' and
the music's are among them) in 16 checked runs; 5 branches with 27 commits on the team's
machine only.

What the wrap-up counts as missing, and the card that holds each:

| Missing | Card |
|---|---|
| Deep water does not carry a body back: the sea, the lake and the river are open | World 1 |
| The air climb's cure is not on `main`; its two side effects (stuck in a pit, hanging on a face) are not tried on the real land | World 0, World 2 |
| The measurements the order asks, 0 of 5 taken: one bot's whole walk and the frame at six crossings; the valley with 64 bodies and its frames in three clients; the City at 64, 128 and 200 | World 3, 4, 5 |
| Sound in the valley: the mill's wheel, the falls and the bell are silent, the stream is not heard | World 10 |
| Lighter valley walls, the quarry's top, two ledge places on the southern ridge | World 9, 12 |
| Three small cures of the generator and three of the lending, 0 of 6 started | World 13, 8 |
| A cold review of the walk gate and the valley's flood: not opened | World 14 |
| The switch-over itself: 0 of 8 steps | World 6, 7 |

## 3. What is on main, and by which runs and pull requests

**Before the runs (2026-12-24 and 25)** the work went to `main` one pull request at a
time. The world's, as the report of the pause of 2026-12-25 lists them: 201 (placeholder
trees), 206 (what land is made of: its contract, its collision, its files), 209 (the
generator of the first two zones with its check), 212 and 219 (the download budget), 213
(thirteen ground tiles), 220 (a body's facing the same on every machine), 223 (the land is
drawn and a body walks it), 227 (creatures and bots find their way on land), 232 (nine
faults of a second reader in the land's foundation), 233 (the server runs a zone on
land), 236 (the two zones closed), 239 (the City's gate, the water and the trees drawn),
249 (the valley's real trees), 252 (the valley's church, cloister and smithy as pieces),
240, 243 and 251 (the size caps, machine paths out of a document, a test pinned again).

**From 2026-12-26 18:15** one team worked the World goal and sent it to `main` in runs. A
run is the repository's whole check (7.4) on `main` merged with several branches; from
the third run the merged tree itself is pushed as a branch `run/DATE-N` and merged as one
pull request, and the pull requests in it then show as merged. So a commit of a
`world/...` branch named in a working document is in `main` inside a run's merge.

| Run | Merged | Pull request, `main` after it | Tests passed in its whole check | What it brought |
|---|---|---|---|---|
| 1 | 12-26 19:18 | 294 to 299, each by itself; 37d9c515 | 1,757 | the valley's land (294) and things (295), the trunks (298), the play stack on land (296), minds on land (299), the client online on land (297) |
| 2 | 12-26 19:53 | 301, 303, 305, 306; f2bc6de5 | not in what was read | the valley's buildings as eight models (301), four faults in the land's drawing (303), snow and water (305), the valley's 71 placed things and "drawn near, drawn far" (306) |
| 3 | 12-26 20:29 | 319; 17250ad6 | 1,767 | the valley's strewn things (308); heather, marsh, reeds, chalk (309) |
| 4 | 12-26 21:29 | 331; aa28bfb6 | 1,850 | six more buildings (311), the land wears its tiles (314), the church's light (316), the houses' table, the West Pass gate, the decks (318), `docs/LOOK.md` 14.9 (313); and four of the abilities' and the music's (235, 300, 302, 304) |
| 5 | 12-26 22:37 | 336; bcb2d86d | 1,871 | **the nine zones**: `gm-tools land build country` (333), the country's table (330), the client holds the land near the eye (335), the monastery's six models (328), the valley's look cured (332), music on land (334) |
| 6 | 12-26 23:45 | 348; 484fa057 | 1,881 | **the blocked-out country whole** (337, the six outer zones, to 341) |
| 7 | 12-27 00:37 | 361; c5868da3 | 1,907 | the land's server after its second review (349), flame and fall (350), `land-stack.sh start --journey` (351), the ground cover on (352), two zones' music (353) |
| 8 | 12-27 05:23 | 383; 493b58ff | 1,963 | the land in both browser builds, the bot's journey to the Dungeon's door with the door rules, the two zones playing their pieces (378 to 380) |
| 9 | 12-27 06:10 | 390; c5fa6764 | no second whole check; a recheck of what was cured | the City's places, the valley's goals within reach, the walls' wear, the fog, the meadow's and the downs' tiles, the cover that keeps its budget, the land's code 38 KB smaller, `land check` against the camps (384 to 387) |
| 10 | 12-27 07:05 | 397; 279c77bb | 1,995 | the browser land's cures, a land page in the web check, **the journey's gate on land**, **peace for the unbound**, the camps, the Spring and the passes dressed (392 to 395) |
| 11 | 12-27 07:55 | 402; e707df16 | 2,003 | a way into the church (every search's estimate a norm), the Captain's first row, the Yard and the Green dressed, the mountains' skyline with the walked-ground test (398 to 401) |
| 12 | 12-27 09:53 | 410; 3d4a2486 | 2,004 | the arrival framed (403), the valley's faces (404), the yards' ground (405), a browser plays online on land (406) |
| 13 | 12-27 10:51 | 420; 2e58ff5f | 2,054 | the browser's wait made honest, the valley's fights (the Captain at 1000, 1.5, 400), peace's first three items, the Yard's west wall, the country's tables after its audit, the mountains' shoulders (412 to 417); the abilities' hand-over (418); the WebGL2 packed line moved |
| 14 | 12-27 11:52 | 425; 7cd93cf5 | 2,076 | peace completed, the door rule (421); **the journey on land in the client**: stages in parts, a stage's goal in its own zone, a gate that opens by the journey (424); the valley's tables after its audit (422); **the City's row houses**, the world's edge mountains (423) |
| 15 | 12-27 13:46 | 436; 7db2c9fa | 2,100 and the one known red | **a squad lent in the valley** (426); a place says its name, a person who speaks, the gates' cures, the net under the walls (427); the gorge's wall, a strand, two greens (428); the quarry, the Dungeon's door, the infirmary, the ways out raised (429); the far faces of rock (435); the WebGPU raw line moved |
| 16 | 12-27 15:20 | 445; 36b9bde8 | 2,115, 47 ignored, the one known red | **navigation tiles built off the tick**, `--lend-most` (440); **the Dash follows the ground on land** (441); fire by day, falling water (442); the generator's small cures (443) |

Three things to know about what is on `main`:

- **Today's stacks shut nobody in the valley.** The gate that opens by the journey, its
  bar and the net under the walls are on `main`, and no land's places hold a `gm_gate`
  row: the rows are the switch-over's data (`docs/WORLD.md` 16, "A gate that opens by the
  journey"; World 7). Without the rows there is neither bar nor net, and no check fails.
- **Today's Town is untouched.** Everything of the land is beside it, behind `--land` and
  the land stack; `play.sh` and every gate of the Town run as before. The switch is the
  last step.
- **A lend is bounded only where the launcher says so.** `--lend-in`, `--lend-after` and
  `--lend-most` are passed by `scripts/dev/land-stack.sh` alone; a zone started without
  them lends without a bound (review RV14, finding 5).

## 4. The branches that are not on main

Five branches of the team's work exist **only on its machine**: none was on the remote
on 2026-12-27 at 16:00, so a reader elsewhere cannot fetch them. They are the card World 0
(TB-77), which is the World lead's own and not for pickup (the World lead is the session
that ran the team, decided as its architect and filed the cards): the lead merges `main`
into each and lands them in its next runs. **Until a branch is on `main`, do not change the
files it names**; a card of section 5 says "needs first" where it stands on one of them.
The heads are those of the wrap-up; they move as `main` is merged in.

| Branch | Head, commits | What it is | The files it names | State at the wrap-up |
|---|---|---|---|---|
| `world/valley-water` | bf429271, 5 | the valley's water reads as water: banks seen through, running and still water, the stream's steps | `crates/gm-client/src/land.wgsl`, `land.rs`, `land/water.rs`, `fx/fire.rs` | green by its maker (fmt, clippy on three targets, gm-client's tests); ready for the next run. Not run: the land's page in both browser builds. With it the WebGPU packed build is 1,044,927 of 1,048,576 bytes |
| `world/valley-walls-and-small-cures` | ef9762f8, 6 | the walls' rule on the mover's real numbers; the valley's ways out hold a body leaving only; `land check` floods the valley with its gateways barred | `crates/gm-tools/src/land/valley/**`, `land/check.rs`, `assets/land/valley/params.toml`, the pins | `land check` 0 faults on first, lake and country; `cargo test -p gm-tools` not run again on the head. Its speeds followed a faster body that `main` has since taken back; pull request 446 on `main` now reads the check's speeds from gm-core. The glacis is not in it (`docs/world/patches/`) |
| `world/walk-gate` | d986e601, 7 | `scripts/check-world-walk.sh` (bots through all nine zones and the City's four gates over UDP), its 1080p capture, `budgets.toml` `[net] max_walk_corrections_per_min`; the valley's case in `scripts/check-land-swarm.sh`, the Green's and the Great Square's pages in `scripts/check-web.sh` | those | green twice, 0 corrections on every leg. Its last commit made the gate follow a pace of the zone that `main` has since taken back: never run |
| `world/no-air-climb` | ce764251, 3 | on a land no face steeper than a floor is climbed, on foot or in the air | `crates/gm-core/src/sim/mover.rs`, `docs/WORLD.md` 4, `docs/SKILLS.md` 3.1, `crates/gm-land/tests/held_move.rs` | its tests green (614 in four crates), the arena line match for match, sizes inside their lines. **Held back** until the reviewer's scan for pits has run on the country (World 2). Merged with today's `main`, twenty pins it took again in `held_move.rs` go back to their earlier values |
| `world/ahead-of-the-switch` | 5cda1f5c, 6 | what the switch-over needs that can land before it: bots stroll, keep stalls and walk the journey on a land (`gm-bot --land --market`), `scripts/dev/stage.sh` `before` on a land, `gm-hub --retire-places town` (migration 0031), `LAND=1` forms of six gates, the offline crowd on a land | `crates/gm-bot`, `crates/gm-hub`, `scripts/dev/stage.sh`, the six gates' scripts, `scripts/dev/journey/` | green where run; two of its commits are work in progress. Not run: the full tests of the four crates, every `LAND=1` form, the offline crowd's picture and sizes (`docs/world/switch-over/READY.md`) |

The card names a sixth, `world/handover-2026-12-27`: this page and `docs/world/`. And one
more local branch is in no list: `world/switch-over-data` (9dc9ec8b) holds the three
valley stages' words and was never merged; its thirty lines are carried in
`docs/world/switch-over/valley-part.toml`.

## 5. The open work: nineteen cards

World 1 to World 19 are the cards TB-78 to TB-96 of the board, in the same order and with
the same substance; the card is the fuller text where the two differ in length, and this
page is where its files and its working documents are. None was assigned or started on
2026-12-27, unless said. P1 to P3 is the card's priority.

**What can start today, and what waits.**

| Waits for | Cards |
|---|---|
| nothing | World 1, 5, 8, 10, 15 and 16 (a recount is worth more after World 0's branches), 18 |
| nothing by the card, but its files are a World 0 branch's (the generator of the valley, the pins): agree with the World lead first | World 12, 13 |
| `world/no-air-climb` on `main` | World 2; World 9 (with the walls' branch) |
| `world/walk-gate` on `main` | World 3, 4; World 14 (with the walls' branch) |
| `world/valley-water` on `main` | World 11 |
| `world/ahead-of-the-switch` on `main` | World 6 |
| World 6 (better also World 1, 3, 4 and 9) | World 7 |
| World 7 for its final form | World 17 |
| the cards above | World 19 |

**Rules that bite in every card** (the cards' own): the land is generated
(`crates/gm-tools/src/land/**`, numbers in `assets/land/*/params.toml`), never edited by
hand; after a change of the land the pins are taken again and `land check` runs on first,
lake and country with 0 faults (7.1, 7.2); the contract document is amended in the same
package, dated, with what was rejected; `budgets.toml` holds, and a cap moves only by the
owner; a visual change is judged on a 1920x1080 frame of the real client (headless,
muted); zone and client prediction agree to the bit (gm-core's mover is shared); on a map
nothing of the mover may change: the arena's pinned duels are the balance record (`cargo
test -p gm-bot --release --test arena`).

### World 1 (TB-78, P1): deep water carries a body back

The sea, the lake and the river are open to a walker today. `docs/WORLD.md` promises the
rule (the architect's answer 1 to W8, and section 17's check: "Until the water rule is
built ... the flood does not enter a triangle under water deeper than the waist"); it was
never built. `gm-tools land check` closes deep water in its stead and is green, while a
body walks out along the sea floor at River Mouth, Sea Cliffs and Salt Marsh and into the
deep of the lake and of the river through the City. Three of the four places on the
world's edge a designer's flood reached are the sea.

- **Decided** (2026-12-27; to be written into the contract with what was rejected): the
  rule is the zone's, not the mover's. A body whose feet are more than the waist under
  the level of the water that holds its place (gm-land `water_at`; the waist is `[water]
  waist_u` of the six zones' params), with no solid's top under it within the waist of
  the level (a deck, a jetty, a bridge), is deep. The zone remembers for every body the
  last place it stood on ground and was not deep. A body deep for longer than a short
  wade (about a second of the game's time, counted in ticks) is set down at that dry
  place, facing as it faced, with no velocity, and is told one sentence. No damage,
  nothing taken. Rejected: the shared mover treating the deep line as a face (an
  invisible wall; prediction and the pinned duels would follow); swimming; a lip raised
  along the coast (it cuts the beaches, and a jump clears it); drowning.
- **Needs first**: nothing.
- **To do**: the contract first (`docs/WORLD.md`: the rule, and the check's "until the
  water rule is built" clause reworded: the check then models a built rule). The rule in
  the zone, on a land only (a map asks nothing). Tests on the suite's small land and
  ignored ones on the country (`GM_TEST_LAND`): carried back from the sea, from a fall
  off the Sea Cliffs into deep sea, the lake's deep, the river in the City; not carried
  back on the Great Bridge, on a jetty, wading a ford or the valley's stream, in the
  pond's edge. A dry place is never one a gate shuts to the body. To rule on and test: a
  body knocked into the deep in a fight (its pursuers, its squad), one that dies deep,
  one that logs out deep, a dry place across a zone's border; minds, companions and
  recruits (does navigation walk deep water today?). The client: the zone's setting down
  is a correction it already takes; no wire number moves. One case over real UDP: a bot
  walks into the sea at River Mouth and into the lake and stands on the strand again; the
  hub's record holds the dry place.
- **Files**: `docs/WORLD.md`; `crates/gm-server/src/zone/` (the precedent is commit
  9097a9db in `rest.rs` and `order.rs`: once a second a body found beyond a gate shut to
  it is put back inside and told the gate's sentence); `crates/gm-land` (`water_at`);
  `assets/land/six/params.toml` (`[water] waist_u`); `assets/words/en.toml` (one plain
  sentence, as the gates' are); `crates/gm-bot` (the case over UDP).
- **Checks**: `cargo test -p gm-server -p gm-land -p gm-bot`; clippy with `-D warnings`;
  `gm-tools words check`; `gm-tools content check`.

### World 2 (TB-79, P1): after the air-climb cure: a body in a pit stays there, a body hangs on a face

Until the cure a body in the air holding forward into a face under 67.4 degrees climbed
it (30 u/s of air control clipped into the face at 64 Hz): two ways out of the shut
valley on foot. The cure: on a land no face steeper than a floor (45 degrees) turns a
sweep upward, on foot or in the air; maps untouched to the bit. A cold review of the cure
(`docs/world/review/RV15/REVIEW.md`, harness `patches/rv15_walk.rs`) found, on made
lands:

1. (rank 2, run) a body in a fold between faces steeper than a floor cannot get out; in a
   pit of four 50 degree faces the best of 16 ways rose 27 u in 10 s and never stood on
   ground; at 56 and 62 degrees 0 u. In a gully it only crawls along the bed, with no
   jump, because it is never "on ground";
2. (rank 2, run) a body that holds forward into a face of 50 to 67 degrees stops and
   hangs on it, where `docs/WORLD.md` 4 says it "slides down or along it"; at 70 degrees
   it slides;
3. (rank 2, read) the land tools' own walkers still call the bare `player_move` without
   the cure: "walked" can pass where a body now stops;
4. (rank 3) the fastest body hops up floors of 37 to 44 degrees and climbs them slower
   than a slower body;
5. (rank 3, a guess) a ridge between two floors can meet a walker as a wall (a prism's
   edge bevel steeper than its top).

- **Needs first**: `world/no-air-climb` on `main` (World 0).
- **To do**: run the review's `rv15_5` and `rv15_4` on the built country (`GM_TEST_LAND`;
  grid by `RV15_STEP`): both are written and were never run. If the country has pits or
  folds where a body can come to stand, make it a rule of `land check` (no walkable cell
  from which no walk or jump leads out) and say what the zone does with a body there.
  Cure 2 (after a bump laid level, the next gets its true plane) or correct the
  contract's sentence. Do 3: one public gm-core function that moves a body on a land as
  `step_mover` does, used by all three walkers.
- **Files**: `crates/gm-core/src/sim/mover.rs`, `crates/gm-core/src/movement.rs`;
  `crates/gm-tools/src/land/check.rs` (about line 1887), `land/nav.rs` (382),
  `land/probe.rs` (62 to 77); `crates/gm-land/src/trace.rs` (130 to 177, for 5);
  `docs/WORLD.md` 4.
- **Checks**: zone and prediction equal frame by frame
  (`crates/gm-land/tests/held_move.rs`); the arena line match for match; the pins and
  `land check` if a rule of the check changes.

### World 3 (TB-80, P1): the world's walk proven whole

- **Needs first**: `world/walk-gate` on `main` (World 0).
- **Done on that branch**: `scripts/check-world-walk.sh` walks the designer's loop
  (`assets/land/six/walk-loop.csv`, 3,535 points, about 42 km) in 8 legs by 8 bots at once
  over UDP through the hub: green twice, 0 corrections on every leg, the hub's record
  within 1 unit of where each bot stood, the zones named in the loop's order; 218 frames
  at 1920x1080 captured.
- **To do**: `WHOLE=1 scripts/check-world-walk.sh` once (one bot, the whole loop, about
  75 minutes): never finished. `CROSSINGS=1 SKIP_BUILD=1 scripts/check-world-walk.sh` on
  a quiet machine: the longest frame within 2 s of the line at each of the City's four
  gates and two outdoor borders, on the integrated GPU (`WGPU_POWER_PREF=low`) and the
  software GPU beside it, against 50 ms. One try on a loaded machine gave 5.7 ms at the
  East Gate: not a measure. The numbers into `docs/WORLD.md` 11 (dated, the command, the
  machine's load); the gate's line in `docs/BUILDING.md`; the gate added to the whole
  check's list if it is not there.
- **Files**: `scripts/check-world-walk.sh`, `docs/WORLD.md` 11, `docs/BUILDING.md`.
- **Checks**: the gate itself, twice green. A long gate never runs beside a test run;
  every number has the load beside it.

### World 4 (TB-81, P1): the valley holds: 64 bodies in the zone, the frame in three clients

None of the order's numbers for "it holds" has been taken on the finished valley.

- **Needs first**: `world/walk-gate` on `main` (World 0): it adds the valley's case to
  `scripts/check-land-swarm.sh` and the Green's and the Great Square's pages to
  `scripts/check-web.sh`.
- **To do**, on a quiet machine (nothing else compiling or testing), each number into
  `docs/WORLD.md` 11 with its command and the load:
  - `LAND=target/land/country CASE=valley BOTS=64 scripts/check-land-swarm.sh`: the tick
    (mean, median, p99), bytes a player a second, the zone's peak memory, against
    `budgets.toml` `[server]` and `[net]`. A first try with 8 bots: tick 0.35 ms mean,
    3.7 ms p99, 8,521 bytes a player a second, 98 MB;
  - the native client at the valley's standard views V01, V03 and V06
    (`assets/land/valley/views.csv`): `WGPU_POWER_PREF=low gm-client --offline --headless
    --size 1920x1080 --bench 600 --land target/land/country --start X,Y,Z,YAW`, p50 and
    p99, the integrated GPU at 1080p and the software GPU at 720p (its line is 40 ms);
  - both browser builds: `scripts/build-web.sh`, then `LAND_ONLY=1 SKIP_BUILD=1
    scripts/check-web.sh --browser` (headless, muted): the frame at the Green and at the
    Great Square, and the wasm memory at the Great Square on WebGL2 after the City's
    8,654 row houses (the line is 64 MiB; never measured since they landed).
- **Files**: `docs/WORLD.md` 11; nothing else unless a number is over its line.
- **Checks**: the three commands above. A number over its line is reported with the
  measurement before anything is changed; no cap moves without the owner.

### World 5 (TB-82, P1): the City holds: a street view's cost, the Great Square with 64, 128 and 200 bodies

`docs/WORLD.md` 5 says how the City holds more than 64 (the process's cap, the nearest K
bodies sent, more copies), but its numbers are those of the two test zones of 2026-12-25.
gm-server's default cap is 64; `scripts/dev/land-stack.sh` passes 256. No street view has
been measured since the row houses landed.

- **Needs first**: nothing named.
- **To do**, on a quiet machine: the native client at North Street and at the Great
  Square (the City's view rows): 600 turning frames, p50 and p99, the integrated GPU at
  1080p, the software GPU at 720p. `LAND=target/land/country CASE=square BOTS=64
  scripts/check-land-swarm.sh`, then 128, then 200: where the tick and the bytes a player
  cross their lines of `budgets.toml`. A dated paragraph in `docs/WORLD.md` 5 and 11 with
  these numbers and the options (raise the cap to what the numbers bear; copies of the
  City; what walls and houses cut), and the one decision it needs put to the owner
  (World 18, item 6). **The answer is not built in this card.**
- **Files**: `docs/WORLD.md` 5 and 11.
- **Checks**: the commands above, each number with the load beside it.

### World 6 (TB-83, P1): the code the switch-over still needs

The switch-over should only apply data and turn switches; this card is the code that must
be on `main` before it, with today's Town working exactly as today. Read
`docs/world/switch-over/READY.md` (56 lines with their state),
`PEOPLE-AND-COORDINATES.md` and `NOTES.md`.

- **Needs first**: `world/ahead-of-the-switch` on `main` (World 0). Done on that branch:
  bots on a land (rows 26, 30, 31, 32); `scripts/dev/stage.sh` `before` on a land (34);
  `gm-hub --retire-places town` (49); `LAND=1` switches in six gates and the journey's
  `journey-land.conf` (33, 35, 38: written, never run).
- **To do**:
  - row 36, the offline crowd on a land: half done (the crowd stands on the land's
    ground; `scripts/check-look.sh` step 3 has a `LAND=1` form). Not run: the picture,
    the two wasm clippy lines, the four browser sizes (`env SIZES_ONLY=1
    scripts/check-web.sh`);
  - rows 41, 42: `crates/gm-server/tests/items.rs`, `journey.rs`, `party.rs` and
    `crates/gm-ai/tests/maps.rs` (the Town's two tests) each get a form on the land (the
    valley's Green, Yard, smithy, market) beside the Town's form; gm-bot has a small test
    land with the valley's keys (`gm_bot::court`) to build them on;
  - each gate run once with `LAND=1` (check-items, check-party, check-smithy, check-look,
    check-web, check-sound, the journey's parts 20, 30, 45, 48, 50, 54, 60, 70), with
    what each shows written down. A red step in a land form is a finding for World 7,
    not a reason to bend the gate. Known: on the land `gm_rack =` finds the City's rack
    first; part 31 must read `before {NAME} town gm_goal key=rack 56`;
  - the Town's forms of every gate touched run once more, green as before.
- **Files**: those above; `scripts/check-*.sh` and `scripts/dev/journey/` only in their
  `LAND=1` forms.
- **Checks**: `cargo test -p gm-bot -p gm-server -p gm-hub -p gm-ai` (one test is red on
  `main` alone: 7.5).

### World 7 (TB-84, P1): the switch-over

New characters arrive in Monastery Valley and today's Town is retired. It changes
everything `docs/HANDOVER.md` 1.4 lists, and it amends `docs/START.md` and `PLAN.md` 4.4:
the owner's standing word is to go ahead and write the decision down, dated.

- **Needs first**: World 6. Better with World 1 (the sea closed) and World 3 and 4 (the
  proofs) done; the valley's gates must be shut to those who have not earned them from
  this day on (the walls: World 9; the Leap over them: the card TB-76 of another team).
- **Read**: `docs/world/switch-over/` whole. `READY.md`: of 56 lines 38 are done or ready
  to apply, 7 are on World 0's branch (one of them half), 3 are code not started, 8 are
  only possible here.
- **To do, in order**:
  1. *The data.* Make the patch on the then `main` (`python3 -I
     docs/world/switch-over/make-switch-over-patch.py CHECKOUT OUT`: journey.toml,
     trials.toml, en.toml, the gm-core fixture mirror, the raid lines' test; it fails
     loudly on drift) and apply it; paste `valley-part.toml` (the valley's three stages
     `orchard`, `spring`, `ridge` with `part = "valley"`, their trials, their words and
     three fixture rows). Prove: `gm-tools words check`, `content check`, `cargo test -p
     gm-tools -p gm-content -p gm-words -p gm-core`.
  2. *The land's gate rows.* `gm_gate` rows with `inside "monastery_valley"`, keys
     `narrows` (opened by the Rite) and `pass` (opened by the Spring's trial), the leaves
     as props `when "locked:<key>"` and `"open:<key>"`; the bars must reach the piers
     (`NOTES.md`: the sizes change with the walls, and the hinges and a test land's rows
     are there). Without the rows there is neither bar nor net.
  3. *The play stack.* `scripts/dev/play.sh` starts the zone on the land (`--land`, the
     lending's flags `--lend-in`, `--lend-after rite`, `--lend-most 32`), its people on
     the Green's tiles and in the Yard (PEOPLE 1), the Fine Goods seller with `--market
     -15200,-11200` in the City. One `play.sh start --fresh`, the people looked at once.
  4. *With the stack stopped*: `gm-hub --retire-places town` once (it clears every place
     saved in today's Town; safe to run twice). Prove with a database of Town places: a
     newcomer mid-journey, a bound character at the tavern and one in the Dungeon each
     arrive where they should.
  5. *The gates.* `journey-land.conf` becomes the journey's conf, `LAND=1` the default;
     the 16 `.ui` lines that say "Town"; the journey recorded again once per control
     style; check-items, check-smithy, check-party, check-look, check-sound, check-web
     and check-journey once each.
  6. *The measurements into `budgets.toml`*: `town_limit_s` with the walks to the
     Dungeon's door and the church, `[web] max_town_first_frame_ms` on the land, the
     creation steps' wait with the land streaming in.
  7. *The documents*, dated, with what was rejected: `docs/START.md` 2, 3.2, 4, 8.3;
     `PLAN.md` 4.4 (peace for the unbound); `docs/BUILDING.md` "The town";
     `docs/WORDS.md` 1, 2.9; `docs/COMPANIONS.md` 15; `docs/SOUND.md` 3;
     `docs/ECONOMY.md` 12.1 (the three rows of the valley's stages); `docs/HANDOVER.md`
     1.4.
  8. *The whole check* once on a land with gates; then today's Town kept as a test map
     (decided: its files and words stay).
- **One line of the checklist no card names** (`READY.md` row 44): the maps' loops of
  `.github/workflows/ci.yml` still build and check today's Town alone. GitHub checks
  nothing today; the whole check's script is what matters; the loops follow when CI is
  switched on again.
- **Files**: `assets/content/journey.toml`, `trials.toml`, `assets/words/en.toml`,
  `crates/gm-core/src/sim/test_content.rs`, `crates/gm-words/src/raid.rs`;
  `assets/land/valley/entities.map.txt` and `dressing.csv` (the gates' rows and leaves),
  the pins; `scripts/dev/play.sh`, `scripts/dev/journey/`, the six gates' scripts;
  `budgets.toml`; the documents of step 7.
- **Checks**: those of each step; `land check` with 0 faults on a land that has the
  gates' rows; the whole check (7.4).

### World 8 (TB-85, P2): lent squads: three small faults

The valley lends a bound character a squad of recruits, at most 32 squads at once
(`--lend-most 32`); the next commander waits in a line
(`crates/gm-server/src/zone/lend.rs`; `docs/COMPANIONS.md` 14). A cold review left three
faults (`docs/world/review/RV14/REVIEW.md`, findings 2, 3, 4; harness
`patches/rv14_lend_line.rs`):

- **2 (rank 2, read)**: a squad is held as long as its commander's client sends frames.
  `lend.rs` 180 to 191 lets recruits go only past the margin outside; the idle kick
  (`zone/step.rs` 128 to 152) asks for 120 s without an input datagram, and a client
  makes one every tick, keys or none. Thirty-two bound players standing in the valley
  with the window open hold all 32 squads; the thirty-third reads "Every recruit here is
  out with a squad" and none comes back. Cure: while somebody waits in the line, a
  commander whose session has not played for a few minutes (`played_at`, the clock the
  raid's idle rule reads: `zone/raid.rs` 656 to 690) is let go of its recruits when no
  fight holds them, is told so, and joins the line's end when it plays again. The minutes
  in the tuning or beside `--lend-most`.
- **3 (rank 3, run)**: `lend_or_wait` (`lend.rs` 87 to 107) does not ask whether a slot
  is free: a commander with three hires came to a full valley, was put in the line, asked
  first when a squad freed, lent nothing, put in the line again and told again: five
  times in three rounds. Cure: a commander with no slot free is not asked.
- **4 (rank 3, run)**: a body whose client has gone on to another zone (a ghost, kept up
  to 10 s) is lent the squad that frees while the commander behind it stands there
  (`lend.rs` 151 to 176). Cure: `lend_by_place` and `still_waits` pass a ghost over.

- **Needs first**: nothing. The line numbers are those of the review's commit.
- **Files**: `crates/gm-server/src/zone/lend.rs`; `docs/COMPANIONS.md` 14;
  `assets/words/en.toml` for the sentence of 2; the review's harness as tests.
- **Checks**: `cargo test -p gm-server`; clippy; `gm-tools words check`.

### World 9 (TB-86, P2): the valley's closing walls: lighter, held against the Leap, two ledge places

The valley is closed towards Lake Country (the Narrows) and Quarry Hills (the West Pass)
by walls with a gate each; after the switch-over they are shut to a character that has
not performed the Rite or passed the Spring's trial. The rule that sizes them is
`[barrier_moves]` in `assets/land/valley/params.toml` and
`crates/gm-tools/src/land/valley/things.rs` (`docs/WORLD.md` 16): the top stands over the
highest arrival of a running jump, a hasted one and a jump with the Leap, from every
floor within 40 m. Decided: the ways out hold a body **leaving** only (shots from outside
into the valley are no faults).

- **Needs first**: `world/valley-walls-and-small-cures` and `world/no-air-climb` on
  `main` (World 0). See also the cards of another team: TB-76 (a denser grid of shots
  finds many Leaps over these walls: sort the real ones first; its places are listed
  there) and TB-75 (the check's speeds now come from gm-core: 379 running, 356 with the
  Leap; on `main` as pull request 446).
- **Open**:
  - the climbing parts of the pass walls stand 15 to 25 m tall and look heavy. A glacis
    (the valley side falls steeply into a ditch before the wall, the wall 4 m over the
    ground) brings the Narrows' west climb to 4 to 10 m: saved as
    `docs/world/patches/glacis-2026-12-27.patch`. With it 30 shots still got out at the
    Narrows' west climb (x 2,522 to 2,536 m) and one at the West Pass (1612, 2797): a
    jump and the Leap at the glacis's foot, launched by the steep face. Rebuild on the
    air-climb cure, run `land check` and the valley-shut flood again;
  - the gates' own walls are 12.5 to 14 m because the raised road's banks give a ramp
    lift: level the banks near each gate on the valley side, so that walls and piers come
    back to the towers' shoulder;
  - the rule's speeds must be those of every legal body, read from gm-core (as TB-75 did
    for the check), not written into `params.toml`;
  - two places on the southern ridge where a walker by ledge jumps (no face climbed)
    stands 453 and 442 u past the line (77906,48655 z 9070; 73477,48710 z 9679): the
    land's (a ledge under a jump's height) or the flood's margin: decide and cure;
  - frames of both gates close and wide, before and after.
- **Files**: `crates/gm-tools/src/land/valley/**` (`things.rs`, `shapes.rs`,
  `ground.rs`), `crates/gm-tools/src/land/check.rs`, `assets/land/valley/params.toml`,
  the pins, `docs/WORLD.md` 16; `docs/world/switch-over/NOTES.md` says what the bars'
  size then is.
- **Checks**: the pins taken again; `land check` with 0 faults on first, lake and
  country; `cargo test -p gm-tools`; the frames.

### World 10 (TB-87, P2): the valley is silent where it should sound

The land's places carry five `gm_sound` points in the valley (the mill's wheel, three
falls, the church's bell) and no code reads `gm_sound` (`docs/SOUND.md` 3: "not yet");
water along an outline is not heard either. It is the valley audit's one row that is
wholly missing (`docs/world/audit/VALLEY-2026-12-27.md`, part O). In a browser the open
land has no air of its own at all: the card TB-60.

- **Needs first**: nothing.
- **To do**: read `gm_sound` on a land in the client and play a point sound with distance
  (patches synthesised like the others, pinned by hash, the same bytes in both builds;
  propose the memory and code bytes with what was measured); the stream heard along its
  banks; the bell's rule (when it rings). The zone's music is the abilities hand-over's
  (`docs/HANDOVER-ABILITIES.md`). `docs/world/W6-valley-design.md` 6 describes the
  patches the valley's designer asked for.
- **Files**: `crates/gm-client/src` (the sound and the land), `docs/SOUND.md` 3,
  `budgets.toml` if a line is proposed.
- **Checks**: judged from rendered WAV files (`--sound-dump`), never from speakers (the
  card). By the game's rules besides: `scripts/check-sound.sh`, and the bytes the change
  adds to the native client and to both browser builds.

### World 11 (TB-88, P2): the valley's water, what is left

- **Needs first**: `world/valley-water` on `main` (World 0): water is drawn seen through
  by the bed's depth, running water runs (about 2 m/s in the Spring's channel, 0.8 m/s by
  the mill), still water ripples and takes the sky's colour by the viewing angle, steps
  of 3 m or less follow the bed in strips. Frame time unchanged within noise (12.5 ms on
  the integrated GPU at 1080p, 14.8 ms on the software GPU at 720p).
- **Left**:
  - in the Spring's steep reach (the view V29) upright single-face falls of the old kind
    still run on over the bank beside a sill: clip those faces to the channel as the
    strips are (`crates/gm-client/src/land/water.rs`, `falls_in`);
  - the Spring's fall (V35) has straight sides: the face is opaque geometry;
  - in the steep part reaches break into puddles: the 4 m cells barely resolve a 4 m
    channel;
  - never run: the land's page in both browser builds after the water (`env LAND_ONLY=1
    scripts/check-web.sh --browser --software`), and frame times after the last two
    commits;
  - the card TB-54 (slabs of dark water hang from the mill's race over its bank): look at
    it again on the new water and close it or cure it here.
- **Files**: `crates/gm-client/src/land/water.rs`, `land.wgsl`, `land.rs`.
- **Checks**: frames of V29 and V35; the four browser sizes before and after (`env
  SIZES_ONLY=1 scripts/check-web.sh`): the WebGPU packed size stands at 1,044,927 of
  1,048,576 with the water.

### World 12 (TB-89, P2): the Old Quarry's top

The hill raised behind the Old Quarry's rim (the Dungeon's door is in the quarry; the
Dungeon Road runs at it from the Green) has a bare top with a straight top line, and the
steep faces show a sawtooth along their feet on the 4 m grid.

- **Needs first**: nothing by the card; its files are those of
  `world/valley-walls-and-small-cures` (World 0).
- **To do**, in the generator: trees and scrub on the top by the rules the valley's woods
  use (no new model), the top line broken, a talus of spoil at the faces' feet. See the
  card TB-57 (the Dungeon's door: the portcullis stands edge on) for the door itself.
- **Files**: `crates/gm-tools/src/land/valley/**`, `assets/land/valley/params.toml`, the
  pins.
- **Checks**: frames from N05, N06, V20 and M3 before and after (V20 is a row of
  `assets/land/valley/views.csv`; N05, N06 and M3 were frames of the valley audit's own,
  on the Dungeon Road and from the quarry's floor: their eyes are in no table); the pins;
  `land check`.

### World 13 (TB-90, P3): three small cures of the land's generator

From a cold review (`docs/world/review/RV13/REVIEW.md`, finding 7) and the designers'
list:

- a platform `sin` decides a height in the gorge's far wall
  (`crates/gm-tools/src/land/six/ground.rs`, the rule of commit 92811314, about line
  2310): it can differ in its last bit between machines, and the pins are checked byte
  for byte. Replace it by what the land's other rules use for a wave (the integer noise,
  or a polynomial); take the lake and country pins again; the gorge's frames before and
  after (the look must hold);
- places by the nearest zone: an area or goal whose middle lies outside every zone is
  left out of the land; it should go to the nearest zone's line, as solids do (with a
  test);
- the beck's bed on the High Moor to Quarry Hills border does not read from the road:
  with the walked-ground test before and after (it cuts walked ground; `cargo test -p
  gm-tools -- --ignored` on the country, about 4 minutes).

- **Needs first**: nothing by the card; it moves the pins, which a World 0 branch moves
  too.
- **Files**: `crates/gm-tools/src/land/six/ground.rs`, `crates/gm-tools/src/land/` (the
  places), `assets/land/six/`, the pins.
- **Checks**: the pins; `land check`; `cargo test -p gm-tools`; the frames.

### World 14 (TB-91, P2): read cold: the walk gate and the valley's flood

A review was begun and cut short (`docs/world/review/RV15/REVIEW.md`: only the air-climb
cure was read); these two were not opened.

- **Needs first**: `world/walk-gate` and `world/valley-walls-and-small-cures` on `main`
  (World 0).
- **The walk gate** (`scripts/check-world-walk.sh`, `crates/gm-bot`): for each of the
  owner's clauses say what in the gate would turn red: a travel card or a handoff; a
  stall at a border; a loss of position; every border between two zones and each of the
  City's four gates in **and** out (do the legs together cover every point of the loop,
  or can a leg's start skip a border); a zone not named as entered; the zone's tick over
  its line. And the other way: what turns it red on a loaded machine with nothing wrong.
- **The flood** (`crates/gm-tools/src/land/check.rs`: the valley flooded from its spawns
  with its gateways barred, a cell beyond the line a fault): what its model of the mover
  leaves out that a body has (a jump: two places were found by ledge jumps; the Leap; a
  Dash; a knock by another body); the line it floods to against the gates' real bars;
  whether a change of the mover or of a body's speed can make the check pass while a body
  gets out.
- **Deliver**: the ranked findings (file and line, the case, how sure: a test, a run or
  read, the cure) as `docs/world/review/RV16/REVIEW.md`. A review holds no merge.
- **Files**: it reads the two above and changes nothing; it writes the review and its
  harness files beside it, as RV13 to RV15 did.
- **Checks**: none of its own; every finding says how it was shown.

### World 15 (TB-92, P2): the valley held against the order again

`docs/world/audit/VALLEY-2026-12-27.md` holds the order's sentences as 147 rows with the
view that shows each: 116 stood on the morning of 2026-12-27, 30 partly, 1 not (sound:
World 10). About 12 more were cured on `main` since (the quarry's faces, the court's
bank, flames by day, the falls, the Dungeon's door's mark, the nearest rest place, gates
by the journey): not recounted. 54 standard views (V01 to V54) are rows of
`assets/land/valley/views.csv`.

- **Needs first**: nothing; better after World 0's branches.
- **To do**: recount every row against `main`, with the frame that shows it; take the 54
  views again as a review set a person can page through; list what is still partly, each
  with whose it is. Known to remain: the monastery's tower washes out against the grey
  mountains from the cart track (far air); the crane at true scale (12 m) does not read
  from the Green (the owner decides: accept or enlarge); three leaders (the Sentinel, the
  Captain, Orchard Wood's leader) wear one look (an art ask); the slot's field wall reads
  as a grey end.
- **Files**: the card names none; a new dated table beside the old one in
  `docs/world/audit/` keeps both.
- **Checks**: every row names its frame; the views are taken as the audit's head says.

### World 16 (TB-93, P3): the City and the seven blocked-out zones held against the order again

`docs/world/audit/COUNTRY-2026-12-27.md`, 108 rows: 94 stand, 14 partly, none missing
(the morning of 2026-12-27; the City's row houses, the edge mountains and the far faces
of rock landed since). All five closed ways out stand.

- **Needs first**: nothing.
- **To do**: recount on `main`; cure or hand on what is partly. Known: the Bell Tower
  beyond 2 km goes to the fog's colour (only its height carries it; from where the
  Narrows open and from Salt Marsh the ground hides it); landmarks are small from 0.5 to
  1 km at true scale (larger than the plan's sizes would be the owner's decision); High
  Moor's tarn draws no water; bright verge patches along the roads. See the cards TB-64
  (the Arena's door in the City: no opening under the raised grille) and TB-63 (the
  objective says Travel goes to the Arena; its only door is in the City).
- **Files**: as World 15; `docs/world/audit/COUNTRY-views.csv` has the eye of every view
  the old table's first part names.
- **Checks**: as World 15.

### World 17 (TB-94, P2): the play session for the owner

Checkpoint D asks for one command and a page of what to look and listen for. Nobody has
walked or played the land yet.

- **Needs first**: World 7 for the final form; a first form on today's land stack can be
  written at once (`scripts/dev/land-stack.sh start --journey` starts the valley with the
  journey on land).
- **To do**: the one command (muted by default); a page: the walk from the Gateway to the
  Rite and out through a pass, the road to the City and in through a gate, what to look
  at in each place, what is known to be unfinished (so that it is not reported twice),
  and the questions only a player can answer (how 3 km feels in minutes; the Dash on
  slopes; the crossing; the valley's walls).
- **Files**: the card names none.
- **Checks**: the command run once from a fresh checkout, muted; every place the page
  names looked at once on a 1920x1080 frame.

### World 18 (TB-95, P2): decisions that are the owner's

Not work for an agent: a list for the owner (and the project's first owner where said),
each taken on a default until he says otherwise. His answer goes into the contract
document named, dated, with what was rejected. Section 6 has what was decided in his
place.

1. A dashing body follows the ground **on land only** (`docs/SKILLS.md` 3.1,
   `docs/WORLD.md` 4). The same on maps is a proposal: 8 of 12 pinned arena matches would
   end otherwise (the arena has 20.6 degree ramps), so it is a balance decision.
2. Size limits moved by the World lead, each once, with its measurement in `PLAN.md` 2.6
   and `docs/WEB.md` 9: the WebGL2 build's packed line 1,572,864 to 1,703,936; the WebGPU
   build's raw line 3,145,728 to 3,407,872 (2026-12-27); and on 2026-12-25 the native
   client 12 to 14 MiB and the WebGL2 build 4 to 5 MiB raw. They go back if he says so.
   The WebGPU packed line (1,048,576) has under 4 KB left once the valley's water is on
   `main`.
3. The story (`docs/STORY.md`, written by another session) puts the starting valley south
   of the City; the order and the land have it in the north-east corner. One has to
   follow the other.
4. The City's houses were taken as row houses with gables to the street (variant B); the
   valley's ways out hold a body leaving only; today's Town's files stay as a test map.
5. Crowds on today's maps (for both owners): on a map a client with more than about 80
   new bodies in view is sent none of them; fixed on land only (the nearest 96 are sent).
6. How the City holds more than 64 players: the decision World 5 prepares.
7. The phone tier for the first version of the world: never decided.
8. The access token of the GitHub user the team pushes as has nearly every permission and
   no expiry: narrow or revoke it when the work is done.

### World 19 (TB-96, P3): the hand-over at the end

Checkpoint E.

- **Needs first**: the cards above.
- **To do**: this page brought up to date (the state per step of the order, the known
  reds of `main` that are not the world's, the tools and how to run a whole check), and
  what a next stretch of work would be (dressing the seven zones, creatures beyond the
  valley, the five ways out).
- **Files**: `docs/HANDOVER-WORLD.md`, `docs/world/README.md`.
- **Checks**: the whole check green on `main` (7.4); no path of a machine in either.

## 6. Decisions taken in the owner's place, and decisions still his

The owner handed his decisions to the team's architect on 2026-12-24 ("no checkpoints, do
per your recommendation"); each is written, dated, with its measurement and what was
rejected, in the contract named. He reads them at the end and may turn any of them back.
Those that shape the open work, all of 2026-12-27 unless said:

- **Size caps moved** (`PLAN.md` 2.6, `docs/WEB.md` 9, `budgets.toml`). 2026-12-25: the
  native client 12 to 14 MiB, the WebGL2 build 4 to 5 MiB raw and 1.25 to 1.5 MiB packed
  (pull request 240 has the measurements). 2026-12-27, by a rule of that morning (a
  packed line moves by 131,072 bytes only in a run whose merged tree crosses it with
  nothing cheap left to cut; the land costs about 130 KB packed in each browser build):
  the WebGL2 packed line to 1,703,936 in run 13 (the tree measured 1,579,854, 6,990
  over); the WebGPU raw line to 3,407,872 in run 15 (3,146,913, 1,185 over). Rejected:
  `opt-level = "z"` for gm-land in the web profile (the tracer runs every tick; not
  measured; *2027-01-01: measured, and `z` taken for the whole web profile, WEB.md 9*);
  cutting what the land draws. No cap moved in run 16.
- **The client's memory line stays** at 320 MiB and is a desktop with a GPU's (the
  country measures 245 MiB there); the software adapter's numbers (176 MiB for the client
  alone on a map, 445 MiB for the country to 3 km) are written beside it with no line.
  Rejected: a second line for the software tier; raising 320.
- **The City's houses are row houses** with their gables to the street (the designer's
  alternative B): 8,654 houses by a rule; the country's solids 4,176 to 11,278.
  `docs/WORLD.md` 17, "The City's row houses", has the measure. Open with it: the wasm
  memory at the Great Square on WebGL2 (World 4).
- **The valley's three fights are a commander's with a lent squad.** Measured with the
  Captain at 1000 health, might 1.5, stagger 400: with the squad every starter body
  fells him in 7 or 8 of 8 tries, alone in 0 of 8. Rejected: fights made for one newcomer
  alone (the design study's D5). `docs/COMPANIONS.md` 11.
- **The valley lends to a bound character only** (`--lend-after rite`). Rejected: after
  the Yard; from the Gateway. **And at most 32 squads at once** (`--lend-most`): with 64
  commanders (279 bodies) the tick's p99 was 4,705 µs against a line of 4,000, with or
  without tiles; with 32 it holds. Rejected: no bound; moving the tick's line.
  `docs/COMPANIONS.md` 3.4 and 14.
- **Navigation tiles are built off the tick's thread** (`docs/WORLD.md` 7). Squads in the
  valley built tiles inside the tick, 12 builds of 158 to 388 ms in 120 s; after it the
  worst tick fell from 429 to 9.3 ms. Rejected: holding the valley's about 120 tiles
  (250 MB); a smaller hold alone.
- **The Dash is cured on land only.** A dashing body follows the ground on a land; on a
  map a held move moves as before, to the bit: the arena has 20.6 degree ramps and
  pinned duels with the Dash on them, and its record is frozen (`docs/START.md` 1). The
  same on maps is a proposal with its numbers in `docs/SKILLS.md` 3.1 (World 18, item 1).
- **The air climb is cured in the mover, on a land only**; built on `world/no-air-climb`
  and held back (World 2).
- **The valley's ways out hold a body leaving only**: shots from outside into the valley
  over its pass and field walls are no faults. Rejected: earthworks on the neighbours'
  side too. Written on the walls' branch (its `docs/WORLD.md` 16), not on `main`.
- **The water rule is the zone's**, not the mover's (World 1 has it whole, with what was
  rejected). Not built, not yet in the contract.
- **Saved places of today's characters: both cures**: the zone's bound on a far rest
  place (on `main`) and the hub's clearing of Town places at the switch
  (`gm-hub --retire-places town`, on a branch).
- **Today's Town's files stay as a test map** after the switch-over; **the altar faces
  the nave** (`angle 180`, on `main`); **the corner names the land's region** the body
  stands in (on `main`).

Still the owner's: the eight points of World 18. Still a person's: to walk it (World 17).

## 7. How to work on the land

`docs/BUILDING.md`, "Land", has every command with what it prints; `docs/WORLD.md` 15 to
17 are the generator's contract. In short:

### 7.1 The generator and the pins

The land is written by `gm-tools land` (`crates/gm-tools/src/land/**`) from the inputs in
`assets/land/`: `pair/` (Quarry Hills and the City), `valley/` (Monastery Valley), `six/`
(the six outer zones); the numbers are in each folder's `params.toml`. Nothing of it is
edited by hand. The land itself is not committed; its **pin** is (its hash and each
file's), and the check reproduces it byte for byte. Four builds, each with its pin:

| Build | What | Pin |
|---|---|---|
| `pair` | Quarry Hills and the City | `assets/land/pair/pin.txt` |
| `first` | the pair and Monastery Valley | `assets/land/valley/pin.txt` |
| `lake` | the first build and Lake Country | `assets/land/six/pin-lake.txt` |
| `country` | all nine zones | `assets/land/six/pin.txt` |

```
cargo run --release -p gm-tools -- land build country --out target/land/country
cargo run --release -p gm-tools -- land check target/land/country
cargo run --release -p gm-tools -- land build country --check     # is it its pin?
cargo run --release -p gm-tools -- land build country --pin       # after a change, looked at
```

- After any change of the land: all four pins taken again, `--check` on all four, `land
  check` on first, lake and country.
- 2026-12-31 (TB-233): `land check` flies the shut valley's ways out on gm-core's mover
  with the content's kits, everyday from within 30 m of the valley's line only, and says
  so. A change that raises ground within 150 m of the valley's line, or touches a wall, a
  gateway or the Spring's shelf, also runs the long scan on the country before it is handed
  over, and gives its numbers: `land check target/land/country --band 150` (what holds a
  flight is the face it meets, not the distance; `docs/WORLD.md` 16). On the land of that
  day the long scan finds the south-west corner, which the everyday scan does not (then 16
  min on the country and the everyday check 70 s; since the rework of the next line 43 min
  and about 2 min).
- 2026-12-31, after the tester's read of TB-233: three runs, each in its turn. (1) The
  everyday `land check` after every build of the land; it now flies hopped launches too
  (about 2 min on the country). (2) `--band 150` on the country before a change at the
  valley's edge is handed over (43 min); it alone finds the south-west corner and a place
  beside the West Pass. (3) `land check target/land/country --every-kit --band 150`
  once, before the valley's walls are called shut and `MOVER_FAULTS` is turned (card TB-86),
  however long it takes (91 min on the country, 2026-12-31). It flies every kit, none left out as covered, and is the proof of
  the covering rule, which holds at the cell, not flight by flight (`docs/WORLD.md` 16).
  The hopped ways out of every run are a floor: the launch speed is measured on level
  ground, and running or hopping downhill from the check's own launch cells a body reaches
  up to 1,011 and 1,204 u/s (2.8 and 3.4 times a run of 356); whether that speed is carried
  to the line was not flown (`docs/WORLD.md` 16, "a floor, not the whole").
- A pin is never merged by hand. Two branches that both move the land conflict in the
  pin files at every merge: take either side and take the pins again on the merged tree.
- The land's pieces (the valley's church, cloister and smithy, the City's four gates) are
  maps of their own, each written from a table (`gm-tools map gen-piece
  assets/land/valley/church.csv`, then `gm-tools map build`). A rebuilt piece moves the
  pins of the lands that place it, and a rebuilt committed map moves its pin in
  `crates/gm-land/tests/map_movement.rs`: run `cargo test -p gm-land --test
  map_movement` and take that map's first hash again (the second, the walks', must not
  move unless what a body walks on changed).
- `gm-tools map build` without `--out` overwrites the committed `.bsp` and `.lit`: build
  into a scratch directory unless the map's source changed.

### 7.2 What `land check` holds, and what it does not

It holds a built land to the contract's own checks: seams, holes under a piece, no way
out for a body that walks, crouches, drops off a ledge or runs, jumps and crouches at a
barrier (shots at every side, at 64 and 20 ticks a second), spawns a body stands at,
every post, sign and goal reached on foot, a body walked out of every water's bed,
grades, counts, the camps clear of paths and rest places. "0 faults on first, lake and
country" is the bar of every package that touches the land.

What the reviews found it does not hold (each is a card):

- it floods the country through its open gateways and no land in any check has a gate's
  row, so nothing asks whether the valley is closed with both gates shut (RV13 finding 3,
  RV14 finding 1). The flood of the shut valley is on the walls' branch (World 0);
  whether it sees every way out is World 14;
- it closes deep water in the stead of a rule that is not built (World 1);
- its walkers move by the bare `player_move`, without the air-climb cure (World 2);
- its barrier shots ran at a speed of their own until pull request 446 read the fastest
  body's from gm-core; the walls' own rule still reads `params.toml` (World 9).

### 7.3 Looking at it

```
scripts/dev/land.sh                                   # the land built if missing, the client on it, muted
target/release/gm-client --offline --headless --size 1920x1080 --bench 2 \
    --land target/land/country --start X,Y,Z,YAW --screenshot F.ppm
```

The standard views are tables read by people: `assets/land/valley/views.csv` (V01 to
V54), `assets/land/six/views.csv`, `assets/land/pair/views.csv`; a row's `eye_x_u`,
`eye_y_u`, `start_z_u` and `yaw_deg` are the `--start`. A headless body falls from its
start until it stands; a start under the ground is brought up to it. Offline no creature
is drawn and no stall is open: people, dummies and camps are seen only in a zone.
`gm-tools land picture DIR --out F.png` draws a land as a plan.

### 7.4 The whole check

What a run was held to before it went to `main`, every step on the merged tree. The
team's script for it is kept outside the repository; its steps are the repository's own
commands, the fast lane of `.github/workflows/ci.yml` with all four land pins and the
land's pages added:

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings -D clippy::ignore_without_reason
cargo clippy -p gm-client --target wasm32-unknown-unknown --locked -- -D warnings
cargo clippy -p gm-client --target wasm32-unknown-unknown --features webgl --locked -- -D warnings
cargo machete
cargo build -p gm-ingest --locked && cargo test --workspace --locked --no-fail-fast
scripts/check-words-debt.sh
gm-tools map gen-arena --check          # and gen-town, gen-dungeon, gen-title, gen-vocab, gen-north-gate
gm-tools map gen-piece TABLE --check    # the valley's church, cloister, smithy; the six's east, south, west gate
gm-tools map build SRC --out DIR ; gm-tools map same --light-drift BUILT NEW      # every committed map
gm-tools map check assets/maps/built/*.bsp
gm-tools land build pair --check        # and first, lake, country
gm-tools music check
scripts/check-budgets.sh ; scripts/check-budgets.sh --self-test
gm-tools content check --built assets/built/content
gm-tools words check
gm-tools art check --built assets/built/content/world
cargo build --release -p gm-client --locked ; env SKIP_BUILD=1 scripts/check-binary-size.sh
env SIZES_ONLY=1 scripts/check-web.sh
env LAND_ONLY=1 scripts/check-web.sh --browser --software     # the land's pages, both browser builds
python3 scripts/art/build.py check ; python3 scripts/art/build.py check --self-test
```

- The tests need `GM_TEST_DATABASE_URL` at a throwaway Postgres: they wipe the database
  they are given, and without it the hub's tests are skipped. All test binaries run
  (`--no-fail-fast`): a test red on `main` alone once hid every binary after it.
- The whole suite takes about ten minutes; a package runs the tests of the crates it
  touched and leaves the whole check to the one who merges.
- The long gates (`scripts/check-journey.sh`, `check-land-journey.sh`, `check-look.sh`,
  `check-sound.sh`, the swarms) are not in it: a package that changes what one of them
  holds runs that one. Never a long gate beside a test run on one machine.
- GitHub ran none of this on 2026-12-27 (the project's first owner turned its checks off
  for speed), so a green pull request there says nothing.

### 7.5 The known red of main (cured 2027-01-01, TB-250)

`cargo test -p gm-ai --test dungeon`, `two_people_who_fight_stay_until_the_warden_falls`:
red on `main` from pull request 431 (2026-12-27 about 12:50; "both had all four rooms in 2
of 4 raids", the test asks 3 of 4) and green again later with no cure: four seeds are too
few to tell. On 200 seeds it was pull request 285 (2026-12-26, the doors that one person
opens) that took it from 191 raids to 163; 431 changed nothing (172 before, 170 after). The
raid bot that stands for a person rested while its mate won the next room. It gets up with
its mate now (COMPANIONS.md 14, "Resting"): 191 of 200, from 166 on `main` at 21abc2a9.

### 7.6 Sizes as they stood

The last measure of the four browser sizes on a run's tree (run 16's, 48954503, before
its whole check): WebGPU 3,164,210 raw of 3,407,872 and 1,040,059 packed of 1,048,576
(8,517 left); WebGL2 5,125,828 raw of 5,242,880 and 1,596,930 packed of 1,703,936. **The
WebGPU packed line is the next to be met**: the valley's water alone brings it to
1,044,927. Every package that changes the client says the bytes it adds to the native
client (built alone: `cargo build --release -p gm-client --locked`) and to both browser
builds.

## 8. Tools

| Tool | What it is for |
|---|---|
| `gm-tools land build`, `check`, `picture`, `nav` | 7.1 to 7.3; `nav` shows what the navigation costs on a land and walks its long ways |
| `scripts/dev/land.sh` | the client on a land offline, or `online` against a lone zone with bots; muted unless `--sound` |
| `scripts/dev/land-stack.sh` | the play stack on a land: a private Postgres, the hub and one zone holding the country, with people. `start --journey` serves the first build as the journey's `town` beside the Dungeon and the Arena; it is the only launcher that passes the lending's flags. `bot`, `play`, `status`, `stop` |
| `scripts/check-land-stack.sh` | a return to land through the hub over UDP: a bot leaves and is found where it left |
| `scripts/check-land-journey.sh` | the journey's gate on land: one fresh character from creation to the Rite and back out, judged on the hub's books; about 10 to 15 minutes |
| `scripts/check-land-camps.sh` | minds on land over the wire: `CASE=fight`, `CASE=awake` |
| `scripts/check-land-swarm.sh` | the ceiling of one zone on land: N bots over UDP, the tick, bytes a player, memory, against `budgets.toml`. `CASE=square` and `roads` on `main`; `CASE=valley` comes with `world/walk-gate` |
| `scripts/check-web.sh` | `SIZES_ONLY=1`: the four browser sizes; `LAND_ONLY=1 ... --browser`: the land's pages in both builds |
| `scripts/check-world-walk.sh` | the world's walk gate (World 3). **Not on `main` yet**: it comes with `world/walk-gate`. `WHOLE=1` one bot the whole loop; `CROSSINGS=1` the frame at six crossings |
| `scripts/dev/stage.sh` | a stage per slot: the whole game with the real client driven by a script (`docs/BUILDING.md`); its `before` on a land comes with `world/ahead-of-the-switch` |
| `GM_TEST_LAND=DIR cargo test ... -- --ignored` | the ignored tests that need a built land (its directory as an absolute path): gm-server's `on_the_pair`, gm-land's `ways_out.rs`, the reviews' harness files |

## 9. Pitfalls paid for

- **A check that passes because its input is missing.** Every trial of the valley's walls
  ran on lands without a gate's row, and `land check` flooded through open gateways: the
  valley was open on foot at two places while every check was green (RV14). The gate's
  first test built a land with no leaf, and the leaves, once written as the contract
  said, shut the gate to everybody (RV13). Build the land the switch-over will serve, in
  the check.
- **Trials that judge nothing.** Several harnesses and ignored tests print and assert
  nothing; "0 corrections" fitted a client that held the same wrong solids. A card that
  takes a harness over turns it into a test that fails.
- **`main` moves under a branch, and back.** On 2026-12-27 another session changed the
  zone's pace and a body's speed, and reverted both within hours; three of the team's
  branches had followed the change (the walls' speeds, the walk gate's rules, twenty
  pins of the mover). Read a number of gm-core from gm-core, not from a copy; merge
  `main` often; when a change of the other side cannot be told, ask its author.
- **The pins conflict at every merge** of two land branches (7.1).
- **Reviews find real faults in every package**, and the reviewer's own first messages
  were wrong in part at least three times in two reviews (a skill named wrongly; a zone
  read on an older branch; a land built before a cure): the pages in `docs/world/review/` say what
  was corrected. Check on which tree and which land a finding was made before acting.
- **The client's sources take the time from `web_time`**, tests included: the web check
  refuses `std::time` anywhere in `crates/gm-client/src`. **A test never asserts on the
  wall clock** (six agents built beside it): a run of the whole check failed on each.
- **Frame times are worth something only by difference, on a quiet machine**: every
  number of World 3 to 5 goes with the load and the GPU beside it. The one crossing
  measured (5.7 ms) was taken under load and is not a measure.
- **A headless client gives pictures, not sound**: sound is judged from a stage's dump
  (`--sound-dump`), and every client and browser page of a gate is started muted.
- **A script of one's own that loops over floats ends on a count**: one seat's loop that
  never ended took the team's machine down for an hour on 2026-12-27.
- **What was tried and dropped** is in the contract beside each rule: a gate as a clip
  with a prompt; lending after the Yard; holding the valley's
  navigation tiles; the Dash cured on maps; earthworks on both sides of the valley's
  walls; swimming, a lip along the coast and drowning for deep water.

## 10. The working documents

`docs/world/` holds the team's working documents as they stood, with the paths of the
machine they were written on taken out; its `README.md` lists every file and says how a
path or a package's key in them reads now. In the order somebody new should read them:

1. `switch-over/READY.md`, then `NOTES.md`, `PEOPLE-AND-COORDINATES.md`,
   `valley-part.toml` and `make-switch-over-patch.py`: for World 6 and 7.
2. `review/RV13`, `RV14`, `RV15`: what a cold reader found, with the harness each finding
   was shown by. Read one before writing a package of the same kind: the faults repeat.
   For World 2, 8, 13 and 14.
3. `audit/VALLEY-2026-12-27.md` and `audit/COUNTRY-2026-12-27.md` (with
   `COUNTRY-views.csv`): the order row by row. For World 10, 15 and 16.
4. `W6-valley-design.md`: the valley's design study, a proposal of 2026-12-24 whose
   checklist the switch-over answers; its head says what was decided otherwise.
5. `patches/glacis-2026-12-27.patch`: for World 9.

Not carried: the packages' reports and briefs, the orchestrator's log, every picture and
every log. What of them matters is in this page; a picture is made again by 7.3.
