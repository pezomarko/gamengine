# Monastery Valley held against the order again, on main 84a6facc (TB-92, 2026-12-27 evening)

*The recount of `VALLEY-2026-12-27.md` (the morning's audit, 147 rows) on today's `main`. That
page stays as it was; this one says what changed. Card World 15 (TB-92,
`docs/HANDOVER-WORLD.md` 5).*

Base: `main` at 84a6facc, no change. Release client, gm-tools, gm-server, gm-hub and gm-bot of
that tree. Land: `gm-tools land build first --out DIR` (0x65e12ed4f8454d50, 1491 files);
`land check` exits 0: 396 of 396 spawns, posts, signs and goals reached from the fork; 47,794
and 46,226 jump shots, none out of the pair; the valley shut on gm-core's floors, 0 cells past
its line; 24 posts; 3 camps clear; 4,586 dressing things clear. (The same check's line "with
the air's climb" still finds 3,655 cells past the line in 68 places of the south-west and
west; it is the air-climb model that gm-core no longer has, and it is no fault of the check.)

Pictures (offline, headless, muted, 1920x1080, `--bench 2`): **none is in the repository**;
they are a review set kept outside it (the title "Valley Views Recounted"). A row names its
frame:

- `V01..V54`: the rows of `assets/land/valley/views.csv`, all 54 taken again as the
  morning's audit's head says.
- `N02..N14`, `M1..M6`, `W1..W4`: taken again from the eyes the audit's frames log gave
  (x, y, start z, yaw in units and degrees): N05 77952,75200,6504,93.7; N06 76640,92800,7328,100.4;
  N08 73600,106240,8131,108.1; N09 72384,109600,8114,351.7; N10 83200,106656,8484,357.6;
  N11 93376,107264,8984,39.5; M3 68800,113600,8568,122.0; W3 52480,97600,7608,114.0;
  W4 132320,43680,8719,296.6 (the rest as the audit's).
- `X4`, `T1..T6`: eyes of this recount (the X frames' eyes were not logged): X4 the court's
  middle to the church 94240,108640,8960,40; T2 the Green's north edge at the crane
  77760,76132,6504,100.7; T3 halfway up the Dungeon Road at the crane 76640,92800,7328,104;
  T4 the mill's race 95040,83900,6612,200; T5 from the Dungeon's door's spawns down the
  cutting 72240,110112,8106,289.4; T6 the same spawns as they face, yaw 270.
- `Z1..Z6`: **a running zone**: `scripts/dev/land-stack.sh start --journey` on a stage slot,
  the client under Xvfb (`scripts/dev/stage.sh run`, muted, software GPU) with a fresh
  Soldier set down offline before each sitting: Z1 the arrival, Z2 the Yard to the rings,
  Z3 the Smith, Z4 the Green's stalls, Z5 the Porter, Z6 Orchard Wood's camp.

**Whose** when a row does not stand: T the valley's tables, G the generator, C the client, Z
the zone or the hub, S sound, D a decision, W waits for the switch-over.

## Counts

| | Rows | Yes | Partly | No |
|---|---|---|---|---|
| The morning's audit, before its parts 2 and 3 | 147 | 109 | 35 | 3 |
| After parts 2 and 3 (the audit's last table) | 147 | 116 | 30 | 1 |
| **This recount, main 84a6facc** | **147** | **125** | **21** | **1** |

Nine rows went from partly to yes; none went back. 77 of the 116 rows that stood yes were
held again against a frame of today (every row of parts A, B, D, E, F, M and N that names a
view or frame, one each of C and P, six of H's posts, four of J's people, three of K's
places, two of L's): each
still stands. What looked worse than the audit's frames, with no row of its own, is listed at
the end.

## Partly and no, as they stood, held against today's main

### Now yes

| Row | Was | Now | Frame | What changed |
|---|---|---|---|---|
| A. The quarry reads as a pit with faces and benches | partly | yes | V20, M3 | pale cut faces and a bench stand before the raised hill (8e79584c); left for TB-89: a sawtooth along the faces' feet and a bare, straight top line |
| B. Monastery: the court and the way up it | partly | yes | N11, X4 | from inside the gate the church and its tower read past the court's bank (the infirmary moved west, 2c90fe8e) |
| B. Old Quarry: the pit and its works | partly | yes | V20, M3 | as A |
| B. Campfires (5) | partly | yes | V27, V28, V46 to V50 | each fire burns with a flame and a column of smoke by day (3d7f04ba): at 30 m it reads |
| C. A light is seen to burn | partly | yes | V21, V27, V38, V39, V54 | braziers, torches, campfires and the altar's four candles burn by day |
| F. The first dummy | partly | yes | Z1 | the stage card "Strike a training dummy", its marker on the dummies at 38 m, the dummies drawn |
| F. Inside the gate, the court | partly | yes | N11, X4, Z5 | the church reads from the court; the Porter stands by his lodge, off the court's road |
| J. Sellers | partly | yes | Z4 | on the journey's stack five sellers open their stalls on the Green's grid, Fine Goods (Lucija) among them; the City's Fine Goods still waits for a bot option (W, not the valley's) |
| L. The nearest rest place chosen where a body dies | partly | yes | (code) | `crates/gm-server/src/zone/rest.rs` (`rest_place_for`, test `on_land_a_body_gets_up_at_the_rest_place_nearest_to_where_it_fell`), and inside a zone however far (ba86e736) |

### Still partly or no (22 rows)

| Row | Now | Frame | Whose | What would make it yes |
|---|---|---|---|---|
| B. Church: the bell in its tower | partly | V13, V07 | C | the bell is a faint shape in the belfry close by and the tower washes out far off: a bell that reads in its opening, and far air that keeps the tower |
| B. Old Quarry: the crane, the mark the Dungeon Road runs at | partly | N05, T2, N06, T3, V27, M3 | D, C | not seen from the Green (1.45 km), halfway or at the road's campfire; a speck on the hill's top from the floor: the owner's word on its size (12 m at true scale), or far air |
| B. The Spring: hollow, pool, fall out of the face | partly | V29, V35, V40 | C, G | the fall now reads as falling water (streaks, foam), the hollow and its boulders read; the fall's sides are straight (TB-88) and no pool reads at its foot, only a narrow channel |
| E. The Spring's fall | partly | V35 | C | as above: straight sides, the face opaque geometry (TB-88) |
| E. "The tarn" | partly | — | D | there is no tarn in the valley (it is High Moor's): drop the word from the brief, or a decision to add still water |
| F. The Green to the Dungeon Road | partly | N05, T2 | D, C | the road runs north; the quarry is a pale smear at 1.4 km and the crane is not seen (as the crane row) |
| F. The road halfway | partly | N06, T3 | D | the quarry's raised hill now shows as a low pale mound on the horizon (the morning: nothing); the crane is not seen |
| F. Out of the door | partly | N09, T5, T6 | G | down the cutting the road out and the two standards read (T5); towards the monastery the cutting's spoil bank fills the view (N09): a gap or a lower bank where the cutting meets the cart track |
| F. The cart track to the gate | partly | N10, V37 | C | the precinct wall and roofs read at 315 m, the tower does not, against the grey: far air |
| G. `town` (the zone's words) | partly | Z1 | W | `place.town` is still "Town" and the roster says "Last seen in the Town", while the zone's corner on the land already says "Monastery Valley" (Z1): the switch-over's patch (`docs/world/switch-over/make-switch-over-patch.py`, on `main`, not applied) |
| G. `yard` | partly | Z1 | W | "The Yard" on the land today; "Training Yard" in the same patch |
| G. `yard_ring` | partly | — | W | the Town's line still; the patch's line |
| I. The valley's stages `orchard`, `spring`, `ridge` | partly | Z1 | W | goals placed; `journey.toml` has 7 stages and none of the valley's, Z1 shows "Stage 1 of 7"; `docs/world/switch-over/valley-part.toml` is on `main`, not applied |
| I. Way out `to:lake_country` | partly | land build log | D (by design) | left out of `first` ("the valley's places in no zone of the land, left out: gm_goal to:lake_country"), kept in `lake` and `country` |
| J. The leaders' and the boss's looks | partly | Z6 | D | Orchard Wood's Shield-bearer drawn with his two Cutthroats; three leaders still wear the shield-bearer's look: an art ask |
| K. The camps' marks where their paths meet the woods | partly | V41, V42 | D (accepted by G11) | a rust speck at 100 m, unchanged |
| K. Each stage a recognisable place ended by a trial | partly | V38, V39, V40 | W | the places stand; the stages and trials wait for `valley-part.toml` |
| M. Opened by the journey | partly | — | W | the gate by the journey is on `main` (3313cdd9); no land's places hold a `gm_gate` row (`assets/land/` has none): the switch-over's rows |
| N. The slot's field wall | partly | W4 | D | a grey end over the gully, unchanged |
| N. The pass walls' ends; 14 stretches under crags as unseen colliders | partly | W3, V22 | D (accepted by G11) | nothing a walker meets at the north end; the walls themselves are heavier now (below) |
| O. The stream heard along its banks | partly | — | S | not heard: water along an outline is not yet (`docs/SOUND.md` 3); not judged here (a headless client gives no sound) |
| O. The things that sound (5 `gm_sound`) | no | — | S, C | `assets/land/valley/entities.map.txt` holds 5 `gm_sound` points and nothing under `crates/gm-client/src` reads `gm_sound`: TB-87 |

(22 rows: 21 partly and the one no.)

## Seen today with no row of its own (baselines for the cards that hold them)

- **The pass walls' weight (TB-86)**: since the walls' rule raised them, the West Pass and
  Narrows walls stand as tall stepped faces; at the West Pass the wall hides most of the
  tower and the gateway is a narrow gap (V22); at both watch posts' fires the wall rises
  over the fire and hides the tower the views name (V46, V48); the Narrows (V24). The rows of
  B and M still stand; the views' "the tower beside" no longer shows at V46 and V48.
- **The Old Quarry's top (TB-89)**: a bare top with a straight top line, a sawtooth along
  the faces' feet (V20, M3).
- **The water (TB-88, TB-54)**: the Spring's steep reach runs in strips with upright faces
  over the bank by the sill and breaks into puddles in its upper part (V29); the Spring's
  fall has straight sides (V35); at the mill's race no dark slab shows (V14, T4).
- **The Dungeon's door (TB-57)**: the portcullis is a thin rod seen edge on (V21).
- **Views whose eye cannot show what they must** (T): V25 (the shut Narrows gate fills the
  frame: the gorge and the falls do not show while it is shut); V33 (the eye stands against
  the gorge's wall: no Bell Tower, no lake; a country view, as in the audit's frame); V34
  (the Bell Tower a speck at most).
- **Placing a character on the land**: a character set down with its body's origin at the
  ground's height is put at the nearest rest place on arrival (it cannot stand there); 40
  units over the ground it stands where it was set. A camp's posts came for the newcomer
  at 18 m (Z6): posts that come for whoever they see.

## It holds: the newcomer's journey on land

`scripts/check-land-journey.sh` (the Soldier bot from creation to the Rite on the journey's
stack, on this recount's slot's ports, once): **42 steps ok, 0 failed**, 600 s in all, 1.53 km
walked in the valley before the Dungeon; the Yard in 37 s of 300; it left the valley 11 units
from the door's middle; bound behind the Warden with 168 s of 180 left; back at the Dungeon's
door after it, lent the Dungeon's three; the hub's books sound. Load 12.2 at its start (a
whole check of another session had just ended).

## What was not run

Sound (no headless client renders it). The L row's test in `gm-server` was not run here (a
whole check was running); the row is held by the code and its commit. Nothing was measured
for frame time.
