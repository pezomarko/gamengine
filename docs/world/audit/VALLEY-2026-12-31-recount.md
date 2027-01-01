# Monastery Valley held against the order again, on main d12e6c0e (TB-225, 2026-12-31 night)

*The third count of `VALLEY-2026-12-27.md` (the morning audit's 147 rows), after
`VALLEY-2026-12-27-recount.md`. Both pages stay as they were; this one says what changed since,
and adds rows for what the owner ordered on 2026-12-30: the start moved into the monastery,
the new ground and its hills, the forest, the Glagolitic stones, the monastery's people and
brother Toma's questions. Card Monastery 36 (TB-225).*

Base: `main` at d12e6c0e (the merge of the forest's second card, pull request 560), no change.
Release client, gm-tools, gm-server, gm-hub and gm-bot of that tree.
- Land: `gm-tools land build first --out DIR` gives 0x8f2c94fef34c23c7 (1491 files), and
  `country` gives 0x61dc4ab56e3f103c. Each equals its pin (`assets/land/valley/pin.txt`,
  `assets/land/six/pin.txt`).
- `land check`: 0 faults on first, lake and country (125, 121 and 129 s). Not run again here: the
  forest's second card ran it on the same tree (6c972c21e, the commit under the merge).
- The repository's whole check (fmt, clippy, the tests, the maps, the land pins, budgets, words,
  art, the web builds) was green on that tree at 22:34: 2,347 tests passed, the one failure on
  `main` alone being the known red.
- The land journey gate on this land: 42 steps ok (below).

Pictures (1920x1080, muted): **none is in the repository**. They are a review set kept outside
it, titled "Valley Recounted, 2026-12-31". A row names its frame:

- **`V01..V54`**: the rows of `assets/land/valley/views.csv`, all 54 taken again offline and
  headless from their eyes (`--start eye_x_u,eye_y_u,start_z_u,yaw_deg`).
- **`N05..N13`, `M1..M6`, `W1`, `W3`, `W4`, `X4`, `T1..T5`**: the earlier recount's eyes, taken
  again offline. Their yaws are those it gave. The audit's log did not keep the rest, so this
  recount set them: M1 270, M2 180, M4 90, M5 0, M6 270, W1 225, N07 120.3, N12 0, N13 0.
- **`X1b`**: the east gate from the east path, 108960,115552,0,180 (units; z 0 sets the body on
  the ground).
- **The second look's eyes** (offline; metres east, north, yaw):
  - F04, a stand of old trees: 2409.7, 3403.5, 270
  - F05, a wood's edge from the east fields: 3300, 2450, 170
  - F06, the edge from the abbey meadows: 2700, 2900, 180
  - F07, the west glade: 2040, 2420, 0
  - F09, Oak Hill toward the heart: 2130, 2960, 294.9
  - F10, the Green's Oak from 120 m: 2540, 2390, 228.1
  - F11, the High Oak from 512 m: 3700, 3090, 72.8
  - F12, a giant with old and ordinary trees, 75 m: 3590.5, 1849.3, 160
  - F14, entering the gate: 2914, 3344, 45
  - F16, an old oak from 40 m: 2004.4, 3368.6, 210
  - F17, the Green's Oak from 200 m: 2593.1, 2449.2, 228.1
  - The nine tops' middles (hills.csv), each facing the valley's middle (2750, 2700 m): H1 Oak,
    H2 Stone, H3 Lookout, H4 North, H5 Shrine, H6 Field (6 m east of its middle, where an oak
    stands 1.1 m from it), H7 Bare, H8 Ridge, H9 Round.
  - A1, the cloister's letters: 3000, 3616, 0, at 9480 u (the cloister is a piece).
  - A2, the church's west door: 3200, 3594, 0.
- **`Z1`, `Z3..Z9`**: **a running zone**.
  - The stack: `scripts/dev/land-stack.sh start --journey --people 4` on a stage slot.
  - The client: on the machine's GPU under Xvfb, muted. The stage's software GPU draws trees only
    to 96 m, so it cannot show the forest.
  - One fresh Soldier, set down offline 40 u over the ground before each sitting.
  - The sittings: Z1 the arrival (the first frame through the hub), Z3 the smithy, Z4 the Green's
    stalls, Z5 the porter, Z6 Orchard Wood's camp, Z7 the mill, Z8 the Upper Farm, Z9 the West
    Pass's watch post.
- **`D1..D10`**: frames of the same day through the hub on a stage slot, on the commits before
  the forest (the land in the monastery is the same but for the forest behind the wall and the
  Court Lime):
  - D1 the rack, D2 the range, D3 a ring's trial, D4 a lesson won: 8c274a518.
  - D5 brother Toma asking his first question, D6 a monk in the cloister, D7 Sveti Ćiril beside the
    altar, D8 the Rite's first shot: f5c33aa16.
  - D9 the corner's line "Az is lit in the cloister." as Toma's first question is answered:
    the people's branch, before f5c33aa16.
  - D10 the cloister's six letters, none, one and all six lit for a character: World 3's frames
    of the same night on 87942ff7d (the lit letters' tip, before the training ground moved).

**Whose**, when a row does not stand:
- T: the valley's tables
- G: the generator
- C: the client
- Z: the zone or the hub
- S: sound
- D: a decision
- W: waits for the switch-over
- F: the forest's open cards: the understorey and what is drawn far off (Monastery 20 and 22,
  TB-209, TB-211), and what does not read after its second card (TB-261).

A row marked **"as of d12e6c0e"** will move with the coder's next tip (one view from each
hilltop and the giants' far drawing, TB-261; the Dungeon's door, TB-57) and is to be held again
then, not twice now.

## Counts

| | Rows | Yes | Partly | No |
|---|---|---|---|---|
| The morning's audit, before its parts 2 and 3 | 147 | 109 | 35 | 3 |
| After parts 2 and 3 | 147 | 116 | 30 | 1 |
| The first recount, main 84a6facc | 147 | 125 | 21 | 1 |
| **This recount, main d12e6c0e** | **147** | **126** | **21** | **0** |
| **New rows of 2026-12-30's order (below)** | **27** | **21** | **6** | **0** |

- Two rows went to yes, on code and its tests, and none went to no. One went from yes to partly:
  steering by landmarks, now that wood stands along the ways.
- Every row that names a view or a frame was held again against a frame of today. That is every
  row of parts A, B, D, E, F, K, M and N, H's posts in the views and L's rest places in the views.
  J's people were held where the running zone shows them (the sellers' and the porter's
  nameplates, the camp's leader and his cutthroats); the smith, the miller, the farmer and the
  watchmen stand by their posts and the land check: their places were framed, they were not
  picked out. Rows held by a table, the land check or a test say so.
- Eleven rows stand at a new place, or with new words, since the start moved into the monastery.
  They are listed as such and are not counted as changed.

## Rows that changed

| Row | Was | Now | Frame or ground | Why |
|---|---|---|---|---|
| O. The things that sound (the mill's wheel, the falls, the bell: `gm_sound`) | no | yes | code, test | the client reads a place's `gm_sound` since ec7bc90c8; test `the_valley_s_falls_wheel_and_bell_sound_where_they_stand` (gm-client, sound/air), run in the whole check on this tree (green). The client's log on this land: 269 `gm_sound` placed. Not listened to here: a headless client gives no sound |
| O. The stream heard along its banks | partly | yes | code, test | 9050bb46f; test `running_water_is_heard_along_its_banks_from_its_loudest_point`, run in the same whole check. Not listened to here |
| P. No minimap; signposts and landmarks to steer by | yes | partly | N10, V07, V26, V37 | the signposts stand. The cart track now runs in wood with neither the precinct nor the tower in sight (N10). From the abbey path's shrine the monastery is not seen (V26). From the Green the tower still does not read at 1.5 km (V07, far air). From the cart track at 162 m, the Court Lime is a blocky far crown where the gate's towers are (V37). Whose: C, F (TB-261) |

## Rows that stand at a new place or with new words (the start in the monastery, 2026-12-30)

| Row | Now | Frame | What it is now |
|---|---|---|---|
| F. Arrival | yes | Z1, V01 | eight first spawns in the training ground inside the monastery's wall, facing 48 degrees. The first frame shows: the lesson "Strike a training dummy"; the three dummies with their names, 19 to 23 m off; Prior Dobrovit by the braziers; the church and its tower ahead right; the hill behind the wall wooded |
| F. The first dummy | yes | Z1 | the stage card and its marker over the dummies. The land journey gate's soldier lands its first blow 3.8 s after arriving |
| F. The dummies to the rings | yes | V01, D3 | the Yard's north gap with its braziers, the rings' rails beyond; a ring's trial through the hub |
| F. The middle ring to the arch | yes | V02 | the arch is no longer on the newcomer's line: from the rings the line runs out through the training ground's Gateway (its two posts with banners) into the outer court |
| F. Under the arch to the Green | yes | V03 | stands as a place: the well, the signpost, the smithy, the stall grid. It is off the newcomer's line now |
| D. `heart_street` | yes | V03 | still the old Gateway to the Green; the Yard and the rings it ran through were cleared from the heart (1a7c1656a) |
| H. S2 by the old Gateway | yes | table, land check | its arms now read the Green, Ridge Wood and the Narrows (the Yard's arm is gone with the Yard) |
| H. S7 in the court | yes | X4, N11 | Church and Spring north-east; since the move also "The Yard" |
| H. S11 at the Narrows | yes | V24 | the Narrows, Lake Country and the Green (the Gateway's arm is gone) |
| I. Stage goals `arrival`, `yard`, `to:dungeon`, `rite` | yes | gate | at the new dummies, the new rings, before the door and at the altar: the gate passes each in turn |
| J. Sparring Masters ×3, sparring partner, training dummies ×6 | yes | D3, D4, Z1, D2 | at the new rings, the Yard and the range. The gate's soldier beats a master in 13 s (the Yard passed 32 s after arriving) |

## Partly and no, held against today's main (21 rows, all partly)

| Row | Frame | Whose | What would make it yes |
|---|---|---|---|
| B. Church: the bell in its tower | V13, V07 | C | as the first recount: the bell does not read in the belfry close by, and far off the tower washes out |
| B. Old Quarry: the crane, the mark the Dungeon Road runs at | N05, T2, N06, V27 | D, C | not seen from the Green, halfway or at the road's campfire; halfway the road now runs in wood (N06) |
| B. The Spring: hollow, pool, fall out of the face | V29, V35, V40 | C, G | the fall reads as water, its sides are straight; no pool reads at its foot (TB-88) |
| E. The Spring's fall | V35 | C | as above |
| E. "The tarn" | — | D | there is no tarn in the valley (High Moor's) |
| F. The Green to the Dungeon Road | N05, T2 | D, C | the road runs north from the Green; the quarry and the crane are not seen |
| F. The road halfway | N06, T3 | D, F | the road runs in wood now: only trunks ahead, nothing of the quarry |
| F. Out of the door | N09, T1, T5 | G | down the cutting the road out and the two standards read (T5); toward the monastery the cutting's spoil bank fills the view |
| F. The cart track to the gate | N10, V37 | C, F (as of d12e6c0e) | worse than the first recount: the track runs between trees and neither the precinct wall nor the tower is seen from its middle; at 125 m from the gate the wall reads, the Court Lime's far crown stands where the gate's towers are, the tower does not read |
| G. `town` (the zone's words) | Z1 | W | `place.town` is still "Town"; the zone's corner on the land says "Monastery Valley": the switch-over's patch |
| G. `yard` | Z1 | W | "The Yard" today, "Training Yard" in the patch |
| G. `yard_ring` | — | W | the Town's line still |
| I. The valley's stages `orchard`, `spring`, `ridge` | Z1 | W | goals placed; "Stage 1 of 7", none of the valley's: `valley-part.toml` not applied |
| I. Way out `to:lake_country` | land build log | D (by design) | left out of `first`, kept in `lake` and `country` |
| J. The leaders' and the boss's looks | Z6 | D | Orchard Wood's Shield-bearer and his Cutthroats seen and fighting; three leaders still wear one look |
| K. The camps' marks where their paths meet the woods | V41, V42 | D (accepted by G11) | a rust speck at the orchard path's end (V41); at Ridge Wood the path now runs into the forest and the standard is not picked out (V42) |
| K. Each stage a recognisable place ended by a trial | V38, V39, V40 | W | the places stand; the stages wait for `valley-part.toml` |
| M. Opened by the journey | — | W | no land's places hold a `gm_gate` row yet (`assets/land/` has none) |
| N. The slot's field wall | W4 | D | a grey end over the gully, unchanged |
| N. The pass walls' ends; 14 stretches under crags | W3, V22 | D (accepted by G11) | nothing a walker meets |
| P. No minimap; landmarks to steer by | N10, V07, V26, V37 | C, F (as of d12e6c0e) | above: one view of the tower kept from the cart track and the abbey path; far air; the giants' own far band (TB-261, TB-211) |

Held yes, as of d12e6c0e, changes with TB-57: **B. The Dungeon's door** (V21): the mouth, the
braziers and the torches read; the portcullis is a thin rod seen edge on.

## New rows: what the order of 2026-12-30 asks

The owner's words where there are any. 21 yes, 6 partly.

| What the order or a decision asks | Stands | Frame | Note; whose when it does not stand |
|---|---|---|---|
| The start moves into the monastery, with the whole training ground inside its wall | yes | Z1, V01, V02 | the arrival, the Yard, the rack, the range, the rings and the Gateway stand inside the precinct; the gate's soldier passes the Yard 32 s after arriving |
| A newcomer's first frame | yes | Z1 | the lesson, the three dummies with their names, Prior Dobrovit, the church and its tower; the grey mountain face fills the upper half (the walls' look: TB-86, TB-76) |
| The training ground's parts at the new site: the rack, the range, the rings, the Gateway | yes | D1, D2, D3, D4, V02 | the rack's window lends any weapon; an arrow on the range's dummy; a ring's trial; a lesson won |
| The old site cleared from the heart | yes | V03, M1 | the heart's Green from the arch with no Yard; the old Gateway's post points to the Green |
| Rolling ground everywhere ("it feels big and it doesnt have enough hills") | yes | E07, H1, H7 | the floor rolls between the hills; WORLD.md 16 gives the relief's numbers |
| The nine hills, strong (the owner on 2026-12-31: "1. recommended") | yes | H1..H9, F09 | each top 55 to 110 m over its floor, walked up one side, rock on the others |
| A view from each hilltop | partly | H1..H9 | facing the valley's middle: seen from Oak, Bare, Ridge and North Hill; half from Shrine and Lookout (a row of firs closes Lookout's middle); not from Stone, Field and Round, which stand in wood. All round, the valley's ground seen from Oak, Stone, Lookout, Field and Round fell from 265 to 336 ha to 11 to 68 ha. F (TB-261, as of d12e6c0e) |
| Foothills at the mountains' feet | yes | E14, W1 | the walls rise behind low ground; 57.7 ha of foothills (WORLD.md 16) |
| Forest by default | yes | F05, F06, E03, E06 | wood is every point of the valley not a clearing, a margin, a ride or rock: 394.9 ha of 682, its edge 44.5 km |
| Three sizes of tree | partly | F12, F04, F16 | the counts stand (22,731 ordinary of 12 to 20 m, 3,554 old of 25 to 35 m, 10 giants of 42 to 50 m); side by side they read as one taller tree over the wood, not three sizes. F (TB-261, as of d12e6c0e) |
| Kinds by site | yes | H3, H4, H5, F06, E06, F04 | pines and firs on the high ground; birches and leaning trees at the edges and by the water; oaks and broadleaves on the floor; dead trunks |
| Really big trees ("not enough ... really big trees") | partly | F10, F17, F11 | the Green's Oak reads as one big lone tree from 120 m (F10). At 200 m it is a small stack of dark blocks, its far crown (F17), and at 512 m the High Oak cannot be picked out (F11). Every tree gives way to its far crown at 150 m at the most. F (TB-261, TB-211, as of d12e6c0e) |
| Randomized, a proper forest ("the trees are all the same, I want them more randomized") | yes | F07, F05, F06, F09 | clumps and glades in place of the even grid; kinds, leans, dead trunks; edges that read as a forest's |
| The forest at eye height | partly | F04, F02, F03 | thick boles over a bare floor; two places that were inside a wood now stand in grassy openings. The understorey the client is to grow is not built. F (TB-209) |
| The forest's frame (decision 15.3: no measured view worse than today) | yes | measure | at the first look's fourteen places the forest draws 2.9 to 9.0 ms under this morning's main at the 99th percentile (integrated GPU, the coder's measure before the merge; a script, not a test) |
| The ten giants by the table; the Court Lime in the court | yes | F10, F14, N11 | all ten placed; the Court Lime stands 22.5 m off the way across the court and 34 m or more from every spawn and post; entering the gate it covers half of the guest hall, the church and the tower stay clear |
| The Court Lime reads as the court's landmark | partly | V02, V37, N11 | close it is a broad lime (N11, F14); from the Yard's north-west corner (158 m, V02) and the cart track (162 m, V37) it is a blocky far crown over the court's roofs. F (TB-261, as of d12e6c0e) |
| The kept lines (rides) keep the tower in sight | partly | V07, E04 | the ride from the Green stays open between the woods; the tower itself does not read at 1.5 km against the grey (C, far air) |
| The Glagolitic stones: the cloister's plaques, the lintel, the slab, the altar's front | yes | A1, N12, N13, V54 | one letter on each pier of the cloister; the lintel's line over the west door; the slab; the altar's inscribed front |
| The lit letters | yes | D10, D9 | each of the six letters is lit for a character when it answers its question: none, one and all six seen lit; the line in the corner as one is answered |
| Sveti Ćiril heads the monastery | yes | D7, D8 | beside the altar, in the Rite's first shot |
| Prior Dobrovit | yes | Z1 | by the arrival, facing it, a plain nameplate |
| Brother Toma at the training ground | yes | D5 | north-east of the Sparring Master; he asks his question |
| The brethren | yes | D6 | three monks: the court, the west door, the cloister's garth |
| Toma's six questions teach the kit | yes | D5, gate, tests | Toma asks (D5). The gate's soldier answers four of the six on this land: the attack, the guard, the body skill, the weapon skill. The second move and the signature rest on tests `a_second_move_answers_by_its_kind` (gm-server, zone/questions) and `the_signature_answers_after_the_rite` (gm-server tests/practice), run in the whole check on this tree |
| The words table takes č ć đ š ž | yes | D7, words | "Sveti Ćiril" on his nameplate; `gm-tools words check` in the whole check (green) |
| The looks of Ćiril, Toma and the monks | yes | D5, D6, D7 | each drawn with a look of his own |

## The views table brought to the new land

All 54 views taken again. In this commit the texts of six views are changed to what their eyes
show on the new land (`assets/land/valley/views.csv`; no eye moves). No code reads the table
(`git grep views.csv -- '*.rs'` is empty), so no pin moves. The inputs' table in `docs/WORLD.md`
still names its SHA-256 of 37 views, an older count that this change does not make worse.

| View | What its eye shows now | Changed in this commit |
|---|---|---|
| V11 | the garth, its well, the arcades and roofs; the tower stands behind the east range and is not seen from the garth | the text: the letters on the piers; the tower said not seen |
| V26 | the shrine and its post beside the path; the monastery is not seen from here | the text: the path running on up the slope |
| V31 | the eye stands on Orchard Wood's camp clearing (45 m since the forest's first card), the camp's standards ahead, the wood at the right; "trunks 11 m apart, the canopy closed" was the five woods' rule | the name and the text |
| V36 | the footbridge; the forest's trees now stand between it and the east gate (the gate itself: X1b); the tower over the trees | the text |
| V47 | the fire and its seats in the wood; the hollow's mouth up the stream is hidden by trees | the text |
| V49 | the fire and its seats stand among the south wood's trees, not on a meadow at its edge | the name and the text |
| V07, V13, V18 | the tower and the bell do not read far off; the monastery at the terraces' far end is not seen | no: far air (C) |
| V25, V33, V34 | the shut gate fills V25; V33's eye is against the gorge's wall; no Bell Tower from V34 | no: as the first recount (T) |
| V02, V37 | the Court Lime past 150 m is a blocky far crown over the court | no: TB-261, as of d12e6c0e |
| V46, V48 | the pass walls hide the tower beside the watch posts' fires | no: TB-86 |
| V27, V41, V42 | the crane; the camps' standards at the woods' edges | no: as above (D) |
| V29, V35 | the Spring's fall reads as water, its sides straight | no: TB-88 |
| the other 33 | what they must show | — |

## Seen today with no row of its own

- **The forest along the ways**: the Dungeon Road halfway (N06) and the cart track (N10) run
  between trees. From the gate to the Dungeon's door half of a walker's lines of sight end
  within 128 m (1,488 m before the forest; the second look's measure on this land).
- **Field Hill**: an oak stands 1.1 m from the hill's middle; a walker set down on the middle
  stands against its trunk.
- **A stage's software GPU** draws trees only to 96 m (a CPU adapter's distances): its pictures
  cannot show the forest. The running zone's frames here were taken with the GPU client.
- **The pass walls (TB-86)** still hide the tower at both watch posts' fires (V46, V48).

## It holds: the newcomer's journey on land

`scripts/check-land-journey.sh` on this land, the forest's second card's tip with the same tree,
once, on the night of 2026-12-31: **42 steps ok, 0 failed**. First blow 3.8 s after arrival;
the Yard passed in 32 s of 300; the valley from the arrival to the door 136.8 s of 600, 34,798
units walked; the Dungeon 432.7 s of 900; bound behind the Warden with 168 s of 180 left; back at
the Dungeon's door after it, lent the Dungeon's three; the hub's books sound. Load 5.9 at its
start, 0.4 at its end.

## What was not run

- Sound: no headless client renders it. The two sound rows rest on code and its tests.
- `land check` and the frame times were not taken by this recount; both are the forest's second
  card's, on the same tree.
- The camps' fights and the sellers were seen once each, in one sitting (Z4, Z6).

## Held again on the coder's next tip (691403b0e, 2026-12-31 23:35)

The tip 691403b0e holds d12e6c0e and pull request 561. What it changes:
- a view from every hill's top: no forest tree within 35 m of a hill's middle, and a ride from
  each top toward the valley's middle;
- a ring round each giant;
- the Dungeon's portcullis drawn up, and the door's top boxed to the model's crown.

Its land is 0xbfbbfbb52b3f06da, equal to its pin. The land journey gate passes: 42 steps ok; the
bot leaves the valley 11 u from the door's middle. New eyes:
- DR1, the door from 25 m: 2257.5, 3425, 90 (metres, yaw)
- DR2, the door turned 25 degrees: 2249.9, 3433.7, 65
- DR3, the door close: 2257.5, 3446, 90

| Row | Was | Now | Frame |
|---|---|---|---|
| New: a view from each hilltop | partly | yes | H1..H9: toward the valley's middle the valley is seen from all nine tops. Within 35 m of each hill's middle stand only rocks and the top's giant, 10 to 18 m off |
| B. The Dungeon's door | yes, as of d12e6c0e | yes | DR1..DR3: the rod down the arch is gone, and the portcullis's teeth show under the arch's head. A body set on the door's top stands on the drawn paving (its feet at 8402 u) |
| New: really big trees; three sizes; the Court Lime from afar | partly | partly | F11, F17, F12: from far nothing changed, because past 150 m a giant is still drawn as its far crown (the client's; the coder's next change, TB-261) |

Counts on 691403b0e: **the 147 rows 126 yes, 21 partly, 0 no** (no change); **the new rows 22
yes, 5 partly, 0 no**.

## Held again on main d1b87f7b (the giants from far and the Dungeon's posts, 2027-01-01 01:00)

Main d1b87f7b holds pull request 564, the coder's tip 3cfea2c55 (board cards TB-261 and TB-262).
What it changes:
- a giant keeps its full model to seven of its heights (about 315 m for a giant of 45 m), where
  every tree gave way to its far crown at 150 m (the client's `land/trees.rs`);
- the Dungeon on the first walk's posts: a board "Dungeon" on S6 outside the gate and on S7 in
  the court, and a new post S14 halfway along the cart track in the wood, at (2600.2, 3342.0),
  with "Dungeon" on and "Monastery" back.

Its land is 0xd0bd02bc3d84132b, equal to its pin. Against the land before it: nine entities added
(S14's post, its two arms and signs, S6's and S7's Dungeon arm and sign), none gone; the trees
and the ways' cells unchanged. S14 stands 4.0 m north of the cart track's centre, 1 m past its
formation, on the verge before the wood, 310 m from the next post. Each Dungeon board points along
the way to within 1 to 7 degrees. The land journey gate passes once on 3cfea2c55: 42 steps ok;
the valley 136.8 s of 600 with 35,174 units walked; the Dungeon 857.7 s of 900, with the
repository's whole check running beside it and the Warden reset three times before the bot beat
him. New eyes (metres, yaw):
- G120, G200, G300, G400: the Green's Oak from 120, 200, 300 and 400 m on one line clear of trees
  (bearing 75 degrees from the oak): 2490.6, 2416.3; 2511.3, 2493.6; 2537.1, 2590.2; 2563.0,
  2686.8; all facing 255. F10 and F17's line enters a wood at about 250 m.
- P7, P6, P14, P4: the four posts through the hub with the tracker, from 7 to 9 m: 2950.0,
  3409.5, 261; 2912.0, 3321.0, 323; 2608.0, 3338.5, 155.8; 2297.0, 3341.0, 110.

| Row | Was | Now | Frame |
|---|---|---|---|
| New: the Court Lime reads as the court's landmark | partly | yes | V02, V37, P7: from the Yard's corner (158 m) and the cart track (162 m) it is a tree over the roofs and the wall now, no longer a blocky far crown; close it is a broad lime (F14) |
| V02, V37 (the views table) | no | yes | the same two frames |
| New: really big trees | partly | partly | G120 to G400, F17, F11: on one clear line the Green's Oak is a really big tree at 120 m, a whole tree taller than the wood behind it at 200 m (a stack of dark blocks before), a tree just over the far tree line at 300 m, and its far crown again at 400 m. No giant on a hill comes within seven of its heights from any place on a newcomer's walk (the nearest is 487 m off), so from the floor they are as before (F11) |
| New: three sizes of tree | partly | partly | F12: unchanged; a giant among old and ordinary trees reads as one taller tree |
| P. No minimap; signposts and landmarks to steer by | partly | partly | P7, P6, P14, P4: S7, S6 and S14 name the Dungeon, and from S4, which does not, the door shows between the standards 90 m on: a newcomer who reads only the posts reaches the door. The tower is still not seen from the cart track's middle (N10) |
| F. The cart track to the gate | partly | partly | V37, W04: the Court Lime over the wall is a tree now, and S14 stands halfway; neither the precinct wall nor the tower is seen from the track's middle |

Counts on d1b87f7b: **the 147 rows 126 yes, 21 partly, 0 no** (no change); **the new rows 23
yes, 4 partly, 0 no**. Not run: the frame times of this tip were measured apart (board card
TB-212); sound is not rendered headless.

## Held again on main ae14854e (the three ages of wood, the woods' rocks, S4's Dungeon board, the ferns, the master's rest; 2027-01-01 05:34)

Main ae14854e holds pull requests 567, 568, 571 and 573 since the last section (board cards TB-259,
TB-209 and TB-261). What they change:
- ferns on the woods' floor, grown by the client inside the wood (main 1eb8b8a6, TB-209);
- the first ring's master gets up within about a second of his rest's end (main 1eb8b8a6, TB-259);
- the woods' rocks thinned to the forest's count: 1,973 (5.0 a hectare; 2,219 before);
- S4 at the quarry's mouth has a fourth board, "Dungeon", on its Old Quarry board's bearing;
- the forest's far canopy shells are in the land's files, not yet drawn by the client;
- every place of the forest has an age: young stands (about a quarter: no old tree, the ordinary
  trees low and close, 8.2 m on average), old groves (about a fifth: the old trees gathered, 30.6 a
  hectare against the forest's 9.0) and grown wood as before; the old and the ordinary trees unchanged in number.

The rocks and S4 (main aeb6155e, land 0x859112a06b00cb56, equal to its pin), against main
1eb8b8a6's land: two entities added (S4's arm and sign), none gone; 246 plants gone, all rocks of the woods (106 rock_b, 140
rock_small), none added, none within 216 m of the monastery's gate or 249 m of the start's spawns;
the ways' cells unchanged. S4's Dungeon board points 2.5 degrees off the door, 107 m on. The land
journey gate passes once on this land: 42 steps ok; the valley 136.8 s of 600 with 34,810 units
walked; the Dungeon 472.6 s of 900 with no reset. Frames of a wood and an edge are drawn as on main
1eb8b8a6 but for the rocks (F02, F05).

The ages (land 0xe0b2737c4afa6ff4, equal to its pin), against main aeb6155e's land: the old trees
(3,554) and the ordinary trees unchanged in number, their kinds moved with the sites; no entity
and no way cell changed; nothing new inside the wall, in the court, the Yard, its ring or the
cloister; no new plant within 6 m of the 188 posts, spawns and goals; the nine tops' 35 m and
the giants' rings as before. In cells of 40 m the tiles hold 439 young and 334 old-grove cells
(12 and 114 on the land before), and 71 places on the ways see all three ages within 110 m (2
before). The land journey gate passes once: 42 steps ok; the valley 137.2 s of 600; the Dungeon
436.6 s of 900 with no reset. New eyes (metres, yaw): C1 2021, 2705, 0; M2 2040, 2660, 306; Z1
2615, 3342, 178; A2 2326, 3254, 195; A3 2242, 2398, 225.

| Row | Was | Now | Frame |
|---|---|---|---|
| P. No minimap; signposts and landmarks to steer by | partly | partly | P7, P6, P14, P4: every post on the first walk names the Dungeon now, S4 too; through the hub its four boards read Dungeon, Old Quarry, The Green and Monastery, and from it the door shows straight ahead between the standards. The landmarks part stands as it was: the tower is not seen from the cart track's middle (N10) |
| New: three sizes of tree | partly | partly | C1, M2, Z1, A2, A3: young wood reads, where it stands beside grown wood: lower and thinner, with the valley's wall or the hills over it. An old grove does not read as a third age: its old trees rise no higher over the ordinary trees round them than elsewhere, and from a way it looks like the wood beside it. H2 and E04 as before |
| New: really big trees | partly | partly | G120 to G400, F17, F11: unchanged by the ages; a giant reads as a really big tree to about 200 m and as a tree to about 300 m, and no hill giant comes within its band from a newcomer's walk |
| The forest at eye height | partly | partly | F02, F03, F04: the floor is green with ferns now, knee to hip high and spread out, and one still sees far between the boles; F02 and F03 stand inside the wood again. Lines clear at 60 m: 15 to 22% |
| J. Sparring Masters ×3, sparring partner, training dummies ×6 | yes | yes | the first ring's master gets up within about a second of his rest's end; a blow from 60 u then begins his trial (TB-259) |

Counts on ae14854e: **the 147 rows 126 yes, 21 partly, 0 no** (no change); **the new rows 23 yes,
4 partly, 0 no** (no change). Not run: frame times (measured apart, TB-212); sound is not
rendered headless.
